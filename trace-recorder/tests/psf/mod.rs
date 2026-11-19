//! Minimal decoder for the TraceRecorder streaming format (PSF), version 14.
//!
//! Decodes the little-endian layout written by `trcStreamingRecorder.c`: the
//! header, the timestamp info, the entry table, and the event records. Panics
//! on anything it doesn't understand.

#![allow(dead_code, reason = "each test checks only some of it")]

use std::collections::HashMap;

use trace_recorder::sys;

/// A print without format arguments.
pub const PRINT: u32 = sys::PSF_EVENT_USER_EVENT + 1;

const PSF_MAGIC: u32 = 0x5053_4600;
const FORMAT_VERSION: u16 = 0x000E;
const OPTION_64_BIT: u32 = 1 << 3;

pub struct Trace {
    pub header: Header,
    pub timestamp: TimestampInfo,
    pub entries: Vec<Entry>,
    pub events: Vec<Event>,
}

impl Trace {
    pub fn find_entry(&self, symbol: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.symbol == symbol)
    }

    pub fn entry(&self, symbol: &str) -> &Entry {
        self.find_entry(symbol)
            .unwrap_or_else(|| panic!("no entry named {symbol:?}"))
    }

    pub fn events(&self, codes: &[u32]) -> Vec<&Event> {
        let events = self.events.iter();
        events
            .filter(|event| codes.contains(&u32::from(event.code)))
            .collect()
    }

    pub fn scheduling<'a>(&'a self) -> Vec<Scheduling<'a>> {
        let mut names: HashMap<u64, &str> = self
            .entries
            .iter()
            .map(|entry| (entry.address, entry.symbol.as_str()))
            .collect();
        let mut scheduling = Vec::new();
        for event in &self.events {
            let kind: fn(&'a str) -> Scheduling<'a> = match u32::from(event.code) {
                sys::PSF_EVENT_OBJ_NAME => {
                    names.insert(event.word(0), event.string(1));
                    continue;
                }
                sys::PSF_EVENT_DEFINE_ISR => {
                    names.insert(event.word(0), event.string(2));
                    continue;
                }
                sys::PSF_EVENT_TASK_READY => Scheduling::Ready,
                sys::PSF_EVENT_TASK_ACTIVATE => Scheduling::Activate,
                sys::PSF_EVENT_ISR_BEGIN => Scheduling::IsrBegin,
                sys::PSF_EVENT_ISR_RESUME => Scheduling::IsrResume,
                _ => continue,
            };
            let handle = event.word(0);
            let name = names
                .get(&handle)
                .unwrap_or_else(|| panic!("no name for handle {handle:#x}"));
            scheduling.push(kind(name));
        }
        scheduling
    }

    /// `value` as a parameter word, sign-extended to the word size.
    pub fn word(&self, value: i32) -> u64 {
        match self.header.word_size {
            8 => value as i64 as u64,
            _ => u64::from(value as u32),
        }
    }
}

/// A task or ISR event, with the task's or ISR's name.
#[derive(Debug, PartialEq, Eq)]
pub enum Scheduling<'a> {
    Ready(&'a str),
    Activate(&'a str),
    IsrBegin(&'a str),
    IsrResume(&'a str),
}

/// `TraceHeader_t`.
pub struct Header {
    pub platform: u16,
    pub platform_cfg: String,
    pub word_size: usize,
}

/// `TraceTimestampData_t`.
pub struct TimestampInfo {
    pub kind: u32,
    pub frequency: u64,
}

pub struct Entry {
    pub address: u64,
    pub states: Vec<u64>,
    pub options: u32,
    pub symbol: String,
}

pub struct Event {
    pub code: u16,
    pub count: u16,
    pub timestamp: u32,
    params: Vec<u8>,
    word_size: usize,
}

impl Event {
    pub fn word(&self, index: usize) -> u64 {
        let start = index * self.word_size;
        word(&self.params[start..start + self.word_size])
    }

    /// NUL-terminated string starting at parameter word `index`.
    pub fn string(&self, index: usize) -> &str {
        c_str(&self.params[index * self.word_size..])
    }
}

pub fn decode(stream: &[u8]) -> Trace {
    let mut r = Reader {
        data: stream,
        word_size: 4,
    };

    assert_eq!(r.u32(), PSF_MAGIC, "not a little-endian PSF stream");
    assert_eq!(r.u16(), FORMAT_VERSION, "unsupported format version");
    let platform = r.u16();
    let options = r.u32();
    let _num_cores = r.u32();
    let _isr_tailchaining_threshold = r.u32();
    let _platform_cfg_version = r.u32();
    let platform_cfg = c_str(r.bytes(8)).to_owned();
    r.word_size = if options & OPTION_64_BIT != 0 { 8 } else { 4 };
    let header = Header {
        platform,
        platform_cfg,
        word_size: r.word_size,
    };

    let kind = r.u32();
    let _period = r.u32();
    let frequency = r.word();
    let _wraparounds = r.u32();
    let _os_tick_hz = r.u32();
    let _latest_timestamp = r.u32();
    let _os_tick_count = r.u32();
    let timestamp = TimestampInfo { kind, frequency };

    let entry_count = r.word();
    let symbol_size = r.word() as usize;
    let state_count = r.word() as usize;
    let entries = (0..entry_count)
        .map(|_| {
            let address = r.word();
            let states = (0..state_count).map(|_| r.word()).collect();
            let options = r.u32();
            let symbol = c_str(r.bytes(symbol_size)).to_owned();
            Entry {
                address,
                states,
                options,
                symbol,
            }
        })
        .collect();

    let mut events = Vec::new();
    while !r.data.is_empty() {
        let id = r.u16();
        let count = r.u16();
        let timestamp = r.u32();
        let params = r.bytes(usize::from(id >> 12) * r.word_size).to_vec();
        events.push(Event {
            code: id & 0x0FFF,
            count,
            timestamp,
            params,
            word_size: r.word_size,
        });
    }

    Trace {
        header,
        timestamp,
        entries,
        events,
    }
}

struct Reader<'a> {
    data: &'a [u8],
    word_size: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, len: usize) -> &'a [u8] {
        assert!(self.data.len() >= len, "truncated stream");
        let (head, tail) = self.data.split_at(len);
        self.data = tail;
        head
    }

    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.bytes(2).try_into().unwrap())
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }

    fn word(&mut self) -> u64 {
        word(self.bytes(self.word_size))
    }
}

fn word(bytes: &[u8]) -> u64 {
    match bytes.len() {
        4 => u32::from_le_bytes(bytes.try_into().unwrap()).into(),
        8 => u64::from_le_bytes(bytes.try_into().unwrap()),
        len => panic!("unsupported word size {len}"),
    }
}

fn c_str(bytes: &[u8]) -> &str {
    let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..len]).expect("symbol is not UTF-8")
}

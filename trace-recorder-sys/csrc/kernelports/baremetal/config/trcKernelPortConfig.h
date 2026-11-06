#ifndef TRC_RS_KERNEL_PORT_CONFIG_H
#define TRC_RS_KERNEL_PORT_CONFIG_H

#ifndef TRC_CFG_USE_TRACEALYZER_RECORDER
#define TRC_CFG_USE_TRACEALYZER_RECORDER 1
#endif

/* Required to be non-zero by the BareMetal kernel port. Only the C hardware
 * port presets read it; timestamps come from TRC_HWTC_FREQ_HZ. */
#ifndef TRC_CFG_CPU_CLOCK_HZ
#define TRC_CFG_CPU_CLOCK_HZ 1
#endif

#endif /* TRC_RS_KERNEL_PORT_CONFIG_H */

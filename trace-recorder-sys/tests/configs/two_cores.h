/* Two cores, of which the host tests select the current one. */

#include <stdint.h>

uint32_t test_current_core(void);

#define TRC_CFG_CORE_COUNT 2
#define TRC_CFG_GET_CURRENT_CORE() test_current_core()
#define TRC_STREAM_PORT_MULTISTREAM_SUPPORT

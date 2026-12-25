#include <stdint.h>
void *sb_open(const char *);
void sb_close(void *);
void sb_reload(void *);
const uint8_t *sb_draw(void *, int32_t, int32_t, float, float, int32_t *);

/**
 * IntuitionLab embedding C API.
 *
 * `intuitionlab_backend_open` opens one backend instance and returns an opaque
 * handle for subsequent interaction. Internally, the backend may bring up the
 * HTTP interface as part of startup, so after it returns:
 * - direct FFI calls are available through the returned handle
 * - the formal HTTP API may be available on the configured port
 *
 * The caller owns one opaque backend handle and stops everything through
 * `intuitionlab_backend_close`.
 *
 * `intuitionlab_start` / `intuitionlab_stop` remain available as legacy aliases.
 * The current C API is intentionally minimal: it exposes a backend context and
 * a small set of host-facing functions, not a full mirror of the HTTP contract.
 *
 * Example:
 *   intuitionlab_backend* backend = intuitionlab_backend_open(8080, "./data");
 *   char* json = intuitionlab_list_insights_json(backend);
 *   // use json...
 *   intuitionlab_string_free(json);
 *   intuitionlab_backend_close(backend);
 */

#ifndef INTUITIONLAB_H
#define INTUITIONLAB_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>

typedef struct intuitionlab_backend intuitionlab_backend;

intuitionlab_backend *intuitionlab_backend_open(uint16_t port, const char *data_dir);

void intuitionlab_backend_close(intuitionlab_backend *backend);

/** Legacy alias of `intuitionlab_backend_open`. */
intuitionlab_backend *intuitionlab_start(uint16_t port, const char *data_dir);

/** Legacy alias of `intuitionlab_backend_close`. */
void intuitionlab_stop(intuitionlab_backend *backend);

char *intuitionlab_list_insights_json(intuitionlab_backend *backend);

char *intuitionlab_get_insight_json(intuitionlab_backend *backend, const char *id);

/** Last startup error message. Do not free the returned pointer. */
const char *intuitionlab_last_error_message(void);

void intuitionlab_string_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* INTUITIONLAB_H */

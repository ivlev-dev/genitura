#ifndef GENITURA_H
#define GENITURA_H

#ifdef __cplusplus
extern "C" {
#endif

/*
 * genitura C ABI (schema_version = 1).
 *
 * Ownership and lifetime:
 * - genitura_version() and genitura_natal_chart_json() return a heap-allocated,
 *   NUL-terminated UTF-8 string owned by the caller.
 * - Free every returned pointer exactly once with genitura_string_free().
 * - genitura_string_free(NULL) is a safe no-op.
 * - Never free a pointer twice or pass a pointer that was not returned by this
 *   library. The library does not keep references to returned strings.
 *
 * Error handling:
 * - genitura_natal_chart_json() never returns NULL for a normal call. Invalid
 *   input, calculation errors, and caught panics are reported as a JSON
 *   response with "ok": false.
 * - Passing NULL as request_json is safe and returns a JSON error with
 *   "kind": "null_pointer".
 * - Panics are caught when built with the default panic=unwind strategy. With
 *   panic=abort the process aborts instead.
 *
 * Thread safety:
 * - There is no mutable global state; calls are independent and may run on
 *   different threads concurrently. Each returned string must be freed by the
 *   caller that owns it.
 *
 * Request JSON (schema_version = 1):
 * {
 *   "schema_version": 1,
 *   "birth": <BirthData JSON, schema_version = 1>,
 *   "data_dir": "/path/to/octant/data",        // required for calculation
 *   "options": <ChartOptions JSON>,            // optional, default options
 *   "use_vsop87_for_all_planets": false,       // optional, default false
 *   "exclude_bodies": ["Pluto"],               // optional, Body names
 *   "planet_theories": {                       // optional, overrides
 *     "Mercury": "vsop87",                     // vsop87|vsop2010|vsop2013|top2013
 *     "Jupiter": "top2013"
 *   },
 *   "moon_theory": "elpmpp02_llr"              // optional, default elpmpp02_llr;
 *                                              // elpmpp02_llr|elpmpp02_de405|elp2000
 * }
 *
 * Unknown top-level fields are rejected. Configuration order:
 * 1) default OctantConfig (Moon: ELP/MPP02 LLR; planets: VSOP2013/TOP2013);
 * 2) use_vsop87_for_all_planets sets VSOP87 for Mercury..Neptune;
 * 3) planet_theories applies explicit overrides;
 * 4) moon_theory selects the lunar theory (default elpmpp02_llr);
 * 5) exclude_bodies excludes planets (wins over earlier settings).
 * Unknown moon_theory values are rejected as invalid_request.
 *
 * data_dir must be a trusted, immutable directory containing Octant containers.
 * The library never reads data from the network or environment variables.
 * Errors do not echo the data_dir path.
 *
 * Response JSON:
 * Success:
 * {
 *   "schema_version": 1,
 *   "ok": true,
 *   "chart": <NatalChart JSON, schema_version = 1>,
 *   "warnings": [<Warning JSON>, ...]
 * }
 *
 * Error:
 * {
 *   "schema_version": 1,
 *   "ok": false,
 *   "error": {"kind": "<kind>", "message": "<human-readable message>"}
 * }
 *
 * Error kinds: null_pointer, invalid_utf8, invalid_json, invalid_request,
 * unsupported_schema_version, missing_data_dir, octant_unavailable,
 * data_error, calculation_error, serialization_error, panic, internal_error.
 *
 * Build features:
 * - Default build includes the "octant" feature and can calculate charts.
 * - Without the "octant" feature, genitura_version() works and chart requests
 *   return "octant_unavailable" (after validation of data_dir presence).
 */

/* Returns the genitura-ffi version string. Caller must free with
 * genitura_string_free(). */
char *genitura_version(void);

/* Calculates a natal chart from a JSON request and returns a JSON response.
 * Caller must free with genitura_string_free(). request_json must be NULL or a
 * valid NUL-terminated UTF-8 JSON string valid for the duration of the call. */
char *genitura_natal_chart_json(const char *request_json);

/* Frees a string returned by genitura_version() or
 * genitura_natal_chart_json(). NULL is accepted and ignored. */
void genitura_string_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* GENITURA_H */

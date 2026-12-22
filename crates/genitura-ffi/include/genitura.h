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
 *     "Mercury": "vsop87",                     // vsop87|vsop2010|vsop2013|top2013|top2010
 *     "Jupiter": "top2013"
 *   },
 *   "moon_theory": "elpmpp02_llr",             // optional, default elpmpp02_llr;
 *                                              // elpmpp02_llr|elpmpp02_de405|elp2000
 *   "theories": {                              // optional, per-body (Octant mode)
 *     "Sun": "vsop87",                         // Body -> theory name (see below)
 *     "Moon": "elpmpp02_de405",
 *     "Mercury": "vsop2010",
 *     "Venus": "vsop2013",
 *     "Mars": "vsop87",
 *     "Jupiter": "top2010",
 *     "Saturn": "top2013",
 *     "Uranus": "vsop2013",
 *     "Neptune": "top2013",
 *     "Pluto": "top2010"
 *   },
 *   "numerical": {                             // optional, selects a numerical
 *     "source": "de440s",                      // ephemeris instead of Octant
 *     "file": "de440s.octant"                  // required only for "named"
 *   }
 * }
 *
 * Unknown top-level fields, unknown fields inside "numerical", and unknown
 * bodies/theories/wrong types inside "theories" are rejected as
 * invalid_request with stable messages that do not echo request input or paths.
 *
 * "theories" (optional object; works only in Octant mode, i.e. without a
 * top-level "numerical"):
 * - Keys are exact Body names: Sun, Moon, Mercury, Venus, Mars, Jupiter,
 *   Saturn, Uranus, Neptune, Pluto. Values are theory strings:
 *   * analytical planetary/solar: vsop87, vsop2010, vsop2013, top2010, top2013;
 *   * lunar: elpmpp02_llr, elpmpp02_de405, elp2000;
 *   * numerical: jpl_de, de440s, de440, de441, de442s, de442, inpop21a,
 *     epm2021, epm2021h, and named:<file.octant> (single .octant file name
 *     inside data_dir; non-empty, without /, \, NUL, . or .. components).
 * - Allowed theories per body (any numerical value is allowed for every body):
 *     Sun                          -> vsop87
 *     Moon                         -> elpmpp02_llr, elpmpp02_de405, elp2000
 *     Mercury, Venus, Mars         -> vsop87, vsop2010, vsop2013
 *     Jupiter, Saturn, Uranus, Neptune
 *                                  -> vsop87, vsop2010, vsop2013, top2010, top2013
 *     Pluto                        -> vsop2010, vsop2013, top2010, top2013
 *   An incompatible body/theory pair -> invalid_request. Invalid named: names
 *   (for example named:../evil) -> invalid_request; a syntactically valid
 *   named: file that is missing from data_dir -> data_error (no path echo).
 * - "theories" may be an empty object {} (treated as absent).
 * - With a top-level "numerical" present, a non-empty "theories" is rejected
 *   as invalid_request (like the other Octant-specific fields).
 * - Malformed/incompatible entries are rejected as invalid_request even when
 *   the "octant" feature is disabled. A valid non-empty "theories" requires the
 *   "octant" feature; otherwise chart calculation returns octant_unavailable.
 * - Feature note: numerical values in "theories" (including named:) are opened
 *   by OctantEphemeris, which always includes genitura-jpl, so they work when
 *   the FFI "octant" feature is enabled even if the FFI "jpl" feature is
 *   disabled. The top-level "numerical" request still requires the FFI "jpl"
 *   feature (otherwise jpl_unavailable).
 *
 * Ephemeris selection:
 * - Without "numerical": Octant backend. Configuration order:
 *   1) default OctantConfig (Sun: VSOP87E; Moon: ELP/MPP02 LLR;
 *      Mercury..Mars: VSOP2013; Jupiter..Pluto: TOP2013);
 *   2) use_vsop87_for_all_planets sets VSOP87 for Mercury..Neptune;
 *   3) planet_theories applies explicit overrides;
 *   4) moon_theory selects the lunar theory (default elpmpp02_llr);
 *   5) exclude_bodies excludes planets;
 *   6) theories (last) overrides the selection for the listed bodies. If a
 *      planet was excluded by exclude_bodies and is then listed in "theories",
 *      it is re-enabled with the specified theory.
 *   Only containers needed by the final configuration are opened: always
 *   vsop87e.octant; the selected lunar container when the Moon uses an
 *   analytical theory; vsop2010/vsop2013/top2010/top2013 only when at least
 *   one body selects them; one JplEphemeris per unique numerical file name.
 *   Unknown moon_theory values are rejected as invalid_request.
 * - With "numerical": numerical backend (genitura-jpl) opened from data_dir.
 *   "source" is one of:
 *     "jpl_de"   -> jpl_de.octant (allowlisted loader)
 *     "de440s"   -> de440s.octant
 *     "de440"    -> de440.octant
 *     "de441"    -> de441.octant
 *     "de442s"   -> de442s.octant
 *     "de442"    -> de442.octant
 *     "inpop21a" -> inpop21a.octant
 *     "epm2021"  -> epm2021.octant
 *     "epm2021h" -> epm2021h.octant
 *     "named"    -> arbitrary file from "numerical.file" (single .octant file
 *                   name inside data_dir; validated by JplEphemeris::open_named)
 *   "file" is required for "named" (missing/empty or invalid name such as
 *   "../evil" -> invalid_request) and forbidden for all other sources
 *   (invalid_request). Unknown source -> invalid_request. Numerical containers
 *   are read from data_dir only; no environment variables are consulted.
 *   The Octant-specific fields (use_vsop87_for_all_planets, exclude_bodies,
 *   planet_theories, moon_theory, non-empty theories) must be absent or
 *   empty/false when "numerical" is present; otherwise the request is rejected
 *   as invalid_request. "options", "birth" and "data_dir" work as usual.
 *   With the "jpl" feature disabled, any request with "numerical" returns
 *   "jpl_unavailable" (after validation of conflicting Octant fields). With
 *   the "octant" feature disabled, requests without "numerical" return
 *   "octant_unavailable" (after JSON/theories validation and data_dir check).
 *
 * data_dir must be a trusted, immutable directory containing Octant containers
 * (Octant files or numerical .octant containers, depending on the request).
 * The library never reads data from the network or environment variables.
 * Errors do not echo the data_dir path or raw Octant/named file paths.
 *
 * Example (mixed per-body theories, Octant mode):
 * {
 *   "schema_version": 1,
 *   "birth": { ... },
 *   "data_dir": "/path/to/local-data/octant",
 *   "theories": {
 *     "Sun": "vsop87",
 *     "Moon": "elpmpp02_de405",
 *     "Mercury": "vsop2010",
 *     "Mars": "vsop87",
 *     "Jupiter": "top2010",
 *     "Pluto": "top2013"
 *   }
 * }
 *
 * Example (per-body numerical DE440s + named file, Octant mode):
 * {
 *   "schema_version": 1,
 *   "birth": { ... },
 *   "data_dir": "/path/to/local-data/octant",
 *   "theories": {
 *     "Sun": "de440s",
 *     "Moon": "de440s",
 *     "Mars": "named:de440s.octant",
 *     "Mercury": "vsop2013",
 *     "Jupiter": "top2013"
 *   }
 * }
 *
 * Note: when the Moon is numerical via "theories", earth_state and
 * moon_geocentric_state are delegated to that numerical source; otherwise
 * earth_state uses VSOP87E and moon_geocentric_state uses the selected lunar
 * analytical theory.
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
 * jpl_unavailable, data_error, calculation_error, serialization_error, panic,
 * internal_error.
 *
 * Build features (Cargo):
 * - Default build includes "octant" and "jpl" and can calculate charts with
 *   either backend. "octant" includes numerical per-body support through
 *   OctantEphemeris (genitura-jpl).
 * - Without "octant": requests without "numerical" (including valid non-empty
 *   "theories") return "octant_unavailable" after JSON/theories validation and
 *   data_dir presence check. Requests with "numerical" and conflicting Octant
 *   fields (including non-empty "theories") return "invalid_request".
 * - Without "jpl": top-level "numerical" requests return "jpl_unavailable";
 *   per-body numerical values in "theories" still work under "octant".
 * - Without both features: "numerical" requests return "jpl_unavailable"
 *   (unless they conflict with Octant fields -> invalid_request); requests
 *   without "numerical" return "octant_unavailable".
 * - genitura_version() and request validation always work.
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

//! Runtime-dispatch вычислительные ядра `genitura`.
//!
//! На этапе M0 крейт содержит только каркас; вычислительные ядра и
//! runtime-dispatch AVX2+FMA → SSE2/SSE4.1 → Scalar добавляются на этапе
//! M3. Единственный допустимый файл с `unsafe` в нашем коде —
//! `genitura-kernels/src/x86_64.rs` (с явным `#[allow(unsafe_code)]`), и он
//! появляется только вместе с SIMD-реализацией. На уровне workspace
//! действует `unsafe_code = "deny"`; все остальные крейты дополнительно
//! используют `#![forbid(unsafe_code)]`.

#[cfg(not(feature = "std"))]
compile_error!("genitura-kernels requires the `std` feature; no_std is not supported in v0.1");

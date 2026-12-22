#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura_astro::apparent_position;
use genitura_chart::{BirthData, ChartOptions, NatalChart};
use genitura_core::{
    Body, EphemerisError, Error, GeographicLatitude, GeographicLongitude, JulianDate, Observer,
    PointSet, Utc,
};
use genitura_octant::{MoonTheory, OctantConfig, OctantEphemeris, PlanetTheory};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};

pub struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    pub fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-predictive-test-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temporary data directory");
        let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let files = [
            (
                "vendor/octant/data/vsop87/octant/vsop87e.octant",
                "vsop87e.octant",
            ),
            (
                "vendor/octant/data/elp82b/octant/elp82b.octant",
                "elp82b.octant",
            ),
        ];
        for (source, target) in files {
            fs::copy(workspace_root.join(source), path.join(target))
                .expect("copy vendor Octant data file");
        }
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn vsop87_config_without_pluto() -> OctantConfig {
    let mut config = OctantConfig::default();
    for body in [
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ] {
        config
            .set_theory(body, PlanetTheory::Vsop87)
            .expect("VSOP87 theory is available for planet");
    }
    config
        .set_without_body(Body::Pluto)
        .expect("Pluto can be excluded");
    config.set_moon_theory(MoonTheory::Elp2000);
    config
}

pub fn open_vendor() -> (TempDataDir, OctantEphemeris) {
    let directory = TempDataDir::vendor_octant();
    let ephemeris =
        OctantEphemeris::open_with_config(directory.path(), &vsop87_config_without_pluto())
            .expect("open Octant with VSOP87-only configuration");
    (directory, ephemeris)
}

pub fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
        0.0,
    )
    .expect("observer")
}

pub fn moment_utc(civil_text: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

pub fn birth_utc(civil_text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

pub fn build_natal(
    ephemeris: &OctantEphemeris,
    civil_text: &str,
    latitude_deg: f64,
    longitude_deg: f64,
    options: ChartOptions,
) -> NatalChart {
    let birth = birth_utc(civil_text, latitude_deg, longitude_deg);
    NatalChart::compute(ephemeris, &birth, &options).expect("natal chart")
}

pub fn normalize_360(degrees: f64) -> f64 {
    let remainder = degrees.rem_euclid(360.0);
    if remainder == 0.0 { 0.0 } else { remainder }
}

pub fn angular_difference_arcsec(actual: f64, expected: f64) -> f64 {
    let diff = (actual - expected + 180.0).rem_euclid(360.0) - 180.0;
    diff * 3600.0
}

pub fn assert_within_arcsec(actual: f64, expected: f64, tolerance_arcsec: f64, context: &str) {
    let diff = angular_difference_arcsec(actual, expected).abs();
    assert!(
        diff <= tolerance_arcsec,
        "{context}: actual {actual:.10}°, expected {expected:.10}°, diff {diff:.4}\" > {tolerance_arcsec}\""
    );
}

pub fn assert_close(actual: f64, expected: f64, tolerance: f64, context: &str) {
    let diff = (actual - expected).abs();
    assert!(
        diff <= tolerance,
        "{context}: actual {actual:.15}, expected {expected:.15}, diff {diff:.3e} > {tolerance:.3e}"
    );
}

pub fn default_body_points() -> PointSet {
    PointSet::all_bodies().without(genitura_core::EphemerisPoint::Body(Body::Pluto))
}

pub fn bodies_with_both_lilith() -> PointSet {
    default_body_points()
        .with(genitura_core::EphemerisPoint::Lilith(
            genitura_core::LilithKind::Mean,
        ))
        .with(genitura_core::EphemerisPoint::Lilith(
            genitura_core::LilithKind::True,
        ))
}

pub fn utc_target(text: &str) -> JulianDate<Utc> {
    moment_utc(text).utc()
}

// Небольшая проверка, что тестовый движок поддерживает нужные тела и
// ошибки типизированы; используется в отчётах тестов.
pub fn _assert_apparent_available(
    ephemeris: &OctantEphemeris,
    moment: &Moment,
    body: Body,
) -> Result<(), Error> {
    match apparent_position(ephemeris, moment, None, body) {
        Ok(_) => Ok(()),
        Err(error) => Err(error),
    }
}

pub fn _assert_unsupported_body_error(error: &Error) -> bool {
    matches!(
        error,
        Error::Ephemeris(EphemerisError::UnsupportedBody { .. })
    )
}

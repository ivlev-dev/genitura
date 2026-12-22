#![cfg(feature = "octant")]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::prelude::*;
use genitura::{
    DEFAULT_ORB_BIQUINTILE_DEG, DEFAULT_ORB_CONJUNCTION_DEG, DEFAULT_ORB_OPPOSITION_DEG,
    DEFAULT_ORB_QUINCUNX_DEG, DEFAULT_ORB_QUINTILE_DEG, DEFAULT_ORB_SEMISEXTILE_DEG,
    DEFAULT_ORB_SEMISQUARE_DEG, DEFAULT_ORB_SESQUIQUADRATE_DEG, DEFAULT_ORB_SEXTILE_DEG,
    DEFAULT_ORB_SQUARE_DEG, DEFAULT_ORB_TRINE_DEG,
};

const MAJOR_KINDS: [AspectKind; 5] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
];

const MINOR_KINDS: [AspectKind; 6] = [
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

const ALL_KINDS: [AspectKind; 11] = [
    AspectKind::Conjunction,
    AspectKind::Sextile,
    AspectKind::Square,
    AspectKind::Trine,
    AspectKind::Opposition,
    AspectKind::Semisextile,
    AspectKind::Semisquare,
    AspectKind::Quintile,
    AspectKind::Sesquiquadrate,
    AspectKind::Biquintile,
    AspectKind::Quincunx,
];

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-minor-aspects-test-{}-{id}",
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

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDataDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn vsop87_config_without_pluto() -> OctantConfig {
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

fn open_vendor() -> (TempDataDir, OctantEphemeris) {
    let directory = TempDataDir::vendor_octant();
    let ephemeris =
        OctantEphemeris::open_with_config(directory.path(), &vsop87_config_without_pluto())
            .expect("open Octant with VSOP87-only configuration");
    (directory, ephemeris)
}

fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
        0.0,
    )
    .expect("observer")
}

fn greenwich_birth() -> BirthData {
    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(51.5, 0.0))
        .build()
        .expect("birth data")
}

fn default_orbs() -> [(AspectKind, f64); 11] {
    [
        (AspectKind::Conjunction, DEFAULT_ORB_CONJUNCTION_DEG),
        (AspectKind::Sextile, DEFAULT_ORB_SEXTILE_DEG),
        (AspectKind::Square, DEFAULT_ORB_SQUARE_DEG),
        (AspectKind::Trine, DEFAULT_ORB_TRINE_DEG),
        (AspectKind::Opposition, DEFAULT_ORB_OPPOSITION_DEG),
        (AspectKind::Semisextile, DEFAULT_ORB_SEMISEXTILE_DEG),
        (AspectKind::Semisquare, DEFAULT_ORB_SEMISQUARE_DEG),
        (AspectKind::Quintile, DEFAULT_ORB_QUINTILE_DEG),
        (AspectKind::Sesquiquadrate, DEFAULT_ORB_SESQUIQUADRATE_DEG),
        (AspectKind::Biquintile, DEFAULT_ORB_BIQUINTILE_DEG),
        (AspectKind::Quincunx, DEFAULT_ORB_QUINCUNX_DEG),
    ]
}

fn chart_with(
    ephemeris: &OctantEphemeris,
    birth: &BirthData,
    aspects: AspectOptions,
) -> NatalChart {
    NatalChart::builder(ephemeris, birth)
        .aspects(aspects)
        .build()
        .expect("chart")
}

fn assert_aspects_valid(chart: &NatalChart, options: &AspectOptions) {
    let expected_exact = |kind: AspectKind| match kind {
        AspectKind::Conjunction => 0.0,
        AspectKind::Sextile => 60.0,
        AspectKind::Square => 90.0,
        AspectKind::Trine => 120.0,
        AspectKind::Opposition => 180.0,
        AspectKind::Semisextile => 30.0,
        AspectKind::Semisquare => 45.0,
        AspectKind::Quintile => 72.0,
        AspectKind::Sesquiquadrate => 135.0,
        AspectKind::Biquintile => 144.0,
        AspectKind::Quincunx => 150.0,
        _ => panic!("unexpected aspect kind"),
    };

    for aspect in chart.aspects() {
        assert!(
            aspect.first() < aspect.second(),
            "pair must be canonical: {:?} {:?}",
            aspect.first(),
            aspect.second()
        );
        assert!(
            (0.0..=180.0).contains(&aspect.separation_degrees()),
            "separation out of range: {}",
            aspect.separation_degrees()
        );
        assert_eq!(
            aspect.kind().exact_degrees(),
            expected_exact(aspect.kind()),
            "{:?}",
            aspect.kind()
        );
        assert_eq!(
            aspect.exact_degrees(),
            aspect.kind().exact_degrees(),
            "{:?}",
            aspect.kind()
        );
        let expected_orb = (aspect.separation_degrees() - aspect.exact_degrees()).abs();
        assert!(
            (aspect.orb_degrees() - expected_orb).abs() < 1e-12,
            "{:?} orb {} vs {}",
            aspect.kind(),
            aspect.orb_degrees(),
            expected_orb
        );
        let limit = options
            .orb_degrees(aspect.kind())
            .expect("aspect kind must be enabled");
        assert!(
            aspect.orb_degrees() <= limit + 1e-12,
            "{:?} orb {} exceeds {}",
            aspect.kind(),
            aspect.orb_degrees(),
            limit
        );
    }
}

#[test]
fn vendor_chart_major_minor_and_all_profiles() {
    let (_directory, ephemeris) = open_vendor();
    let birth = greenwich_birth();

    let major_options = AspectOptions::major();
    let major_chart = chart_with(&ephemeris, &birth, major_options.clone());
    assert!(!major_chart.aspects().is_empty());
    for aspect in major_chart.aspects() {
        assert!(
            MAJOR_KINDS.contains(&aspect.kind()),
            "unexpected non-major aspect: {:?}",
            aspect.kind()
        );
    }
    assert_aspects_valid(&major_chart, &major_options);

    assert_eq!(ChartOptions::default().aspects_options(), &major_options);

    let minor_options = AspectOptions::minor();
    let minor_chart = chart_with(&ephemeris, &birth, minor_options.clone());
    assert!(!minor_chart.aspects().is_empty());
    for aspect in minor_chart.aspects() {
        assert!(
            MINOR_KINDS.contains(&aspect.kind()),
            "unexpected non-minor aspect: {:?}",
            aspect.kind()
        );
    }
    assert_aspects_valid(&minor_chart, &minor_options);

    let all_options = AspectOptions::all();
    let all_chart = chart_with(&ephemeris, &birth, all_options.clone());
    assert!(
        all_chart
            .aspects()
            .iter()
            .any(|aspect| { MINOR_KINDS.contains(&aspect.kind()) })
    );
    assert!(
        all_chart
            .aspects()
            .iter()
            .any(|aspect| { MAJOR_KINDS.contains(&aspect.kind()) })
    );
    for aspect in all_chart.aspects() {
        assert!(ALL_KINDS.contains(&aspect.kind()));
    }
    assert_aspects_valid(&all_chart, &all_options);

    // all() включает все 11 видов с орбисами major()/minor();
    // minor() содержит ровно 6 минорных видов и ни одного мажорного.
    let mut seen_major = HashSet::new();
    let mut seen_minor = HashSet::new();
    for (kind, orb) in default_orbs() {
        assert_eq!(all_options.orb_degrees(kind), Some(orb), "{kind:?}");
        if MAJOR_KINDS.contains(&kind) {
            assert_eq!(major_options.orb_degrees(kind), Some(orb), "{kind:?}");
            assert_eq!(minor_options.orb_degrees(kind), None, "{kind:?}");
            seen_major.insert(kind);
        } else {
            assert_eq!(minor_options.orb_degrees(kind), Some(orb), "{kind:?}");
            assert_eq!(major_options.orb_degrees(kind), None, "{kind:?}");
            seen_minor.insert(kind);
        }
    }
    assert_eq!(seen_major.len(), 5);
    assert_eq!(seen_minor.len(), 6);

    let none_options = AspectOptions::none();
    let none_chart = chart_with(&ephemeris, &birth, none_options);
    assert!(none_chart.aspects().is_empty());
}

#[test]
fn vendor_chart_complete_profile_includes_harmonics() {
    let (_directory, ephemeris) = open_vendor();
    let birth = greenwich_birth();

    let complete_options = AspectOptions::complete()
        .include_angles(true)
        .include_nodes(true)
        .include_lots(true);
    let complete_chart = chart_with(&ephemeris, &birth, complete_options.clone());
    assert!(!complete_chart.aspects().is_empty());
    for aspect in complete_chart.aspects() {
        assert!(
            complete_options.orb_degrees(aspect.kind()).is_some(),
            "unexpected aspect kind in complete profile: {:?}",
            aspect.kind()
        );
        assert!(aspect.orb_degrees() >= 0.0);
        assert!((0.0..=180.0).contains(&aspect.separation_degrees()));
        assert_eq!(aspect.exact_degrees(), aspect.kind().exact_degrees());
        if aspect.kind() == AspectKind::Septile {
            assert!((aspect.exact_degrees() - 360.0 / 7.0).abs() < 1e-12);
            assert!(aspect.orb_degrees() <= 1.5 + 1e-12);
        }
        if aspect.kind() == AspectKind::Novile {
            assert_eq!(aspect.exact_degrees(), 40.0);
            assert!(aspect.orb_degrees() <= 1.5 + 1e-12);
        }
    }
    let kinds: HashSet<_> = complete_chart
        .aspects()
        .iter()
        .map(|aspect| aspect.kind())
        .collect();
    assert!(
        kinds.contains(&AspectKind::Septile),
        "complete natal chart profile must contain a septile"
    );
    assert!(
        kinds.contains(&AspectKind::Novile),
        "complete natal chart profile must contain a novile"
    );

    let harmonics_options = AspectOptions::harmonics();
    let harmonics_chart = chart_with(&ephemeris, &birth, harmonics_options);
    assert!(!harmonics_chart.aspects().is_empty());
    for aspect in harmonics_chart.aspects() {
        assert!(matches!(
            aspect.kind(),
            AspectKind::Septile | AspectKind::Novile
        ));
    }
    for aspect in chart_with(&ephemeris, &birth, AspectOptions::all()).aspects() {
        assert!(
            !matches!(aspect.kind(), AspectKind::Septile | AspectKind::Novile),
            "all() must preserve the classical 11-aspect profile"
        );
    }
}

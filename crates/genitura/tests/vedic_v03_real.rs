#![cfg(feature = "octant")]

//! Интеграционные тесты прогнозного слоя v0.3 на реальной сидерической
//! карте из вендоренных данных Octant.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::prelude::*;
use genitura::vedic::{
    AshtakavargaPlanet, CharaDashaOptions, GocharaOptions, VimshottariOptions, YoginiOptions,
    ashtakavarga, chara_dasha, gochara, gochara_with_ashtakavarga, vimshottari_dasha, yogini_dasha,
};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-vedic-v03-{}-{id}", std::process::id()));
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

fn birth_utc(civil_text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    let observer = Observer::new(
        GeographicLatitude::from_degrees(latitude_deg).expect("latitude"),
        GeographicLongitude::from_degrees(longitude_deg).expect("longitude"),
        0.0,
    )
    .expect("observer");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer)
        .build()
        .expect("birth data")
}

fn build_chart(ephemeris: &OctantEphemeris, birth: &BirthData) -> NatalChart {
    NatalChart::builder(ephemeris, birth)
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .house_system(HouseSystem::WholeSign)
        .build()
        .expect("natal chart")
}

#[test]
fn real_chart_dasha_gochara_and_ashtakavarga_invariants() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2024-07-15T12:30:00", 55.7558, 37.6173);
    let natal = build_chart(&ephemeris, &birth);
    let vedic = VedicChart::from_natal(&natal, VedicOptions::default()).expect("vedic chart");
    assert_eq!(vedic.moment().utc(), natal.moment().utc());

    // Вимшоттари: дерево непрерывно, рождение внутри первого MD, 120 лет.
    let vim =
        vimshottari_dasha(&vedic, &VimshottariOptions::new().with_levels(2)).expect("vimshottari");
    assert!(vim.checks().valid(), "{:?}", vim.checks());
    assert_eq!(vim.roots().len(), 9);
    assert_eq!(vim.active_periods_at(vedic.moment().utc()).len(), 2);
    assert!(vim.roots()[0].start() <= vedic.moment().utc());
    assert!(vim.roots()[8].end() > vedic.moment().utc());
    assert!((vim.checks().root_total_days() - 120.0 * 365.25).abs() < 1e-6);

    // Йогини: 36 лет.
    let yogini = yogini_dasha(&vedic, &YoginiOptions::new().with_levels(2)).expect("yogini");
    assert!(yogini.checks().valid(), "{:?}", yogini.checks());
    assert_eq!(yogini.roots().len(), 8);
    assert!((yogini.checks().root_total_days() - 36.0 * 365.25).abs() < 1e-6);

    // Чара: 12 знаков от Лагны, цикл 12..144 лет.
    let chara = chara_dasha(&vedic, &CharaDashaOptions::new().with_levels(2)).expect("chara");
    assert!(chara.checks().valid(), "{:?}", chara.checks());
    assert_eq!(chara.roots().len(), 12);
    assert_eq!(chara.roots()[0].sign(), Some(vedic.lagna_sign()));
    let total_years = chara.checks().root_total_days() / 365.25;
    assert!((12.0..=144.0).contains(&total_years));

    // Аштакаварга: контрольные суммы и SAV = 337.
    let av = ashtakavarga(&vedic).expect("ashtakavarga");
    assert!(av.checks().valid(), "{:?}", av.checks());
    assert_eq!(av.checks().sav_total(), 337);
    assert_eq!(av.checks().bav_totals().len(), 8);
    assert_eq!(
        av.bav(AshtakavargaPlanet::Sun)
            .iter()
            .map(|v| u16::from(*v))
            .sum::<u16>(),
        48
    );

    // Гочара на дату в будущем.
    let later_birth = birth_utc("2025-01-01T00:00:00", 55.7558, 37.6173);
    let later_natal = build_chart(&ephemeris, &later_birth);
    let transit =
        VedicChart::from_natal(&later_natal, VedicOptions::default()).expect("transit chart");
    let options = GocharaOptions::new();
    let result = gochara(&transit, &vedic, &options).expect("gochara");
    assert_eq!(result.transits().len(), 9);
    for entry in result.transits() {
        assert!((1..=12).contains(&entry.house_from_moon().get()));
        assert!(entry.bindus().is_none());
        assert!(entry.sav_bindus().is_none());
    }
    let with_av =
        gochara_with_ashtakavarga(&transit, &vedic, &options, &av).expect("gochara with av");
    for entry in with_av.transits() {
        let expected_sav = Some(av.sav_bindus(entry.transit_sign()));
        assert_eq!(entry.sav_bindus(), expected_sav);
        match AshtakavargaPlanet::from_graha(entry.graha()) {
            Some(planet) => assert_eq!(
                entry.bindus(),
                Some(av.bindus(planet, entry.transit_sign()))
            ),
            None => assert_eq!(entry.bindus(), None),
        }
    }
}

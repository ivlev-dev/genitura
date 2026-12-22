#![cfg(feature = "octant")]

//! Интеграционные тесты v0.2-B на реальной сидерической карте с Octant:
//! арудха-пады, упаграхи (включая восход/закат и полярные случаи) и
//! Сударшана-карта.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::{
    ArudhaOptions, PolarFallback, SudarshanaChart, SudarshanaWheel, Upagraha, UpagrahaOptions,
    UpagrahaUnavailable, Vara, WeekdayBoundary, arudha_padas, solar_upagrahas, sudarshana_chart,
    upagrahas,
};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "genitura-vedic-upagraha-{}-{id}",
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

fn birth_utc(civil_text: &str, latitude_deg: f64, longitude_deg: f64) -> BirthData {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn birth_local(
    civil_text: &str,
    zone_id: &str,
    latitude_deg: f64,
    longitude_deg: f64,
) -> BirthData {
    let civil = CivilDateTime::parse_iso(civil_text).expect("civil datetime");
    let zone = TimeZone::Iana(TzId::new(zone_id).expect("tz id"));
    BirthData::builder()
        .local(civil, zone)
        .observer(observer(latitude_deg, longitude_deg))
        .build()
        .expect("birth data")
}

fn build_chart(ephemeris: &OctantEphemeris, birth: &BirthData, zodiac: Zodiac) -> NatalChart {
    NatalChart::builder(ephemeris, birth)
        .zodiac(zodiac)
        .house_system(HouseSystem::WholeSign)
        .build()
        .expect("natal chart")
}

#[test]
fn real_chart_arudha_and_sudarshana_invariants() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2024-07-15T12:30:00", 55.7558, 37.6173);
    let natal = build_chart(&ephemeris, &birth, Zodiac::Sidereal(Ayanamsha::Lahiri));
    let vedic = VedicChart::from_natal(&natal, VedicOptions::default()).expect("vedic chart");

    let options = ArudhaOptions::new();
    let padas = arudha_padas(&vedic, &options).expect("arudhas");
    for house_number in 1..=12_u8 {
        let house = HouseNumber::new(house_number).expect("house");
        let pada = padas.get(house);
        let source = vedic.sign_of_house(house);
        let a = u16::from(u8::from(source));
        let p = u16::from(u8::from(pada));
        assert_ne!(p, a, "house {house_number}: pada equals source sign");
        assert_ne!(p, (a + 6) % 12, "house {house_number}: pada is 7th sign");
        let is_co_lord_sign = matches!(source, Sign::Scorpio | Sign::Aquarius);
        assert_eq!(padas.lord_used(house).is_some(), is_co_lord_sign);
        assert!(padas.pada_of_sign(pada).is_some());
    }
    // Точки карты согласованы с ручным поиском знака планеты.
    let lagna = vedic.lagna_sign();
    let mercury_sign = vedic
        .point(ChartPoint::Body(Body::Mercury))
        .expect("Mercury")
        .sign();
    assert!(vedic.points().iter().any(|p| p.sign() == mercury_sign));
    let _ = lagna;

    let sudarshana = SudarshanaChart::from_vedic(&vedic).expect("sudarshana");
    assert_eq!(sudarshana, sudarshana_chart(&vedic).expect("wrapper"));
    assert_eq!(sudarshana.lagna_sign(), vedic.lagna_sign());
    assert_eq!(sudarshana.moon_sign(), vedic.moon().expect("Moon").sign());
    assert_eq!(
        sudarshana.sun_sign(),
        vedic
            .point(ChartPoint::Body(Body::Sun))
            .expect("Sun")
            .sign()
    );
    for wheel in SudarshanaWheel::ALL {
        assert_eq!(
            sudarshana.sign_in_house(wheel, HouseNumber::new(1).unwrap()),
            sudarshana.reference_sign(wheel)
        );
        for house_number in 1..=12_u8 {
            let house = HouseNumber::new(house_number).unwrap();
            let source = sudarshana.reference_sign(wheel);
            let expected_index = (u8::from(source) + house_number - 1) % 12;
            assert_eq!(
                u8::from(sudarshana.sign_in_house(wheel, house)),
                expected_index
            );
            assert_eq!(
                sudarshana.house_of_sign(wheel, sudarshana.sign_in_house(wheel, house)),
                house
            );
        }
    }
    assert_eq!(sudarshana.points().len(), vedic.points().len());
    for vp in vedic.points() {
        let sp = sudarshana.point(vp.point()).expect("point in sudarshana");
        assert_eq!(sp.sign(), vp.sign());
        assert_eq!(sp.house_from_lagna(), vp.house());
        assert_eq!(sp.house(SudarshanaWheel::Lagna), vp.house());
        let moon_house = (u8::from(vp.sign()) + 12 - u8::from(sudarshana.moon_sign())) % 12 + 1;
        let sun_house = (u8::from(vp.sign()) + 12 - u8::from(sudarshana.sun_sign())) % 12 + 1;
        assert_eq!(sp.house_from_moon().get(), moon_house);
        assert_eq!(sp.house_from_sun().get(), sun_house);
    }
    for house_number in 1..=12_u8 {
        let house = HouseNumber::new(house_number).unwrap();
        let signs = sudarshana.house_signs(house);
        for (index, wheel) in SudarshanaWheel::ALL.into_iter().enumerate() {
            assert_eq!(signs[index], sudarshana.sign_in_house(wheel, house));
        }
    }

    let from_natal = SudarshanaChart::from_natal(&natal).expect("from natal");
    assert_eq!(from_natal, sudarshana);

    // Тропическая карта отклоняется.
    let tropical = build_chart(&ephemeris, &birth, Zodiac::Tropical);
    let error = SudarshanaChart::from_natal(&tropical).expect_err("tropical rejected");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => assert_eq!(field, "zodiac"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn real_chart_upagrahas_moscow_day_full_invariants() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2024-07-15T12:30:00", 55.7558, 37.6173);
    let natal = build_chart(&ephemeris, &birth, Zodiac::Sidereal(Ayanamsha::Lahiri));
    let vedic = VedicChart::from_natal(&natal, VedicOptions::default()).expect("vedic");
    let options = UpagrahaOptions::new();
    let result = upagrahas(&natal, &ephemeris, &options).expect("upagrahas");
    assert_eq!(result.options(), options);
    assert!(result.has_temporal());
    assert_eq!(result.temporal_unavailable(), None);

    let sun = vedic
        .point(ChartPoint::Body(Body::Sun))
        .expect("Sun")
        .longitude();
    let solar = solar_upagrahas(sun);
    assert_eq!(result.solar(), solar);
    for upagraha in Upagraha::ALL {
        let position = result.get(upagraha).expect("all 11 upagrahas");
        assert_eq!(position.upagraha(), upagraha);
        assert_eq!(position.longitude(), result.longitude(upagraha).unwrap());
        assert_eq!(position.sign(), position.longitude().sign());
        assert!((0.0..30.0).contains(&position.degree_in_sign()));
        let expected_house =
            (u8::from(position.sign()) + 12 - u8::from(vedic.lagna_sign())) % 12 + 1;
        assert_eq!(position.house().get(), expected_house);
        if upagraha.is_solar() {
            assert_eq!(position.moment(), None);
            assert_eq!(position.part_index(), None);
            assert_eq!(position.part_lord(), None);
            assert_eq!(position.longitude(), solar.get(upagraha).unwrap());
        } else {
            assert!(position.moment().is_some());
            assert!(position.part_index().unwrap() < 8);
            assert!(position.part_lord().is_some());
        }
    }
    assert_eq!(result.positions().count(), 11);
    assert_eq!(result.iter().count(), 11);

    let window = result.day_window().expect("day window");
    // 2024-07-15 — понедельник; рождение днём в Москве.
    assert_eq!(window.vara(), Vara::Monday);
    let sunrise = window.sunrise().utc().to_jd();
    let sunset = window.sunset().utc().to_jd();
    let next_sunrise = window.next_sunrise().utc().to_jd();
    let birth_jd = natal.moment().utc().to_jd();
    assert!(sunrise < sunset && sunset < next_sunrise);
    assert!(birth_jd >= sunrise && birth_jd < sunset);
    // День около 17 часов в Москве в июле, ночь короче.
    assert!(sunset - sunrise > 0.65 && sunset - sunrise < 0.78);
    assert!(next_sunrise - sunset > 0.25 && next_sunrise - sunset < 0.35);
    // Кала-велы дня понедельника: Kaala — часть 8 (Sun), Gulika — 6 (Saturn).
    assert_eq!(result.get(Upagraha::Kaala).unwrap().part_index(), Some(7));
    assert_eq!(
        result.get(Upagraha::Kaala).unwrap().part_lord(),
        Some(Graha::Sun)
    );
    assert_eq!(result.get(Upagraha::Gulika).unwrap().part_index(), Some(5));
    assert_eq!(
        result.get(Upagraha::Gulika).unwrap().part_lord(),
        Some(Graha::Saturn)
    );
    assert_eq!(result.get(Upagraha::Mandi).unwrap().part_index(), Some(5));
    // Манди — середина части Сатурна, позже Гулики (начала части).
    assert!(
        result
            .get(Upagraha::Mandi)
            .unwrap()
            .moment()
            .unwrap()
            .utc()
            .to_jd()
            > result
                .get(Upagraha::Gulika)
                .unwrap()
                .moment()
                .unwrap()
                .utc()
                .to_jd()
    );
}

#[test]
fn real_chart_var_day_before_sunrise_is_previous_weekday() {
    let (_directory, ephemeris) = open_vendor();
    // Среда 17.07.2024, 03:00 по Москве — до восхода (~04:05 MSK).
    let birth = birth_local("2024-07-17T03:00:00", "Europe/Moscow", 55.7558, 37.6173);
    let natal = build_chart(&ephemeris, &birth, Zodiac::Sidereal(Ayanamsha::Lahiri));
    let result = upagrahas(&natal, &ephemeris, &UpagrahaOptions::new()).expect("upagrahas");
    let window = result.day_window().expect("window");
    assert_eq!(window.vara(), Vara::Tuesday);
    let sunrise = window.sunrise().utc().to_jd();
    let sunset = window.sunset().utc().to_jd();
    let next_sunrise = window.next_sunrise().utc().to_jd();
    let birth_jd = natal.moment().utc().to_jd();
    // Ночь вторника: рождение после заката и до следующего восхода.
    assert!(birth_jd >= sunset && birth_jd < next_sunrise);
    assert!(sunrise < sunset && sunset < next_sunrise);
    // Ночные управители вторника: Sat, —, Sun, Moon, Mars, Merc, Jup, Ven.
    assert_eq!(result.get(Upagraha::Kaala).unwrap().part_index(), Some(2));
    assert_eq!(
        result.get(Upagraha::Kaala).unwrap().part_lord(),
        Some(Graha::Sun)
    );
    assert_eq!(result.get(Upagraha::Gulika).unwrap().part_index(), Some(0));
    assert_eq!(
        result.get(Upagraha::Gulika).unwrap().part_lord(),
        Some(Graha::Saturn)
    );

    // Граница вар-дня в полночь даёт среду.
    let midnight = UpagrahaOptions::new().with_weekday_boundary(WeekdayBoundary::AtMidnight);
    let result = upagrahas(&natal, &ephemeris, &midnight).expect("midnight boundary");
    assert_eq!(result.day_window().unwrap().vara(), Vara::Wednesday);
}

#[test]
fn real_chart_polar_day_and_night_are_unavailable_or_explicit_fallback() {
    let (_directory, ephemeris) = open_vendor();
    for (iso, expected_vara) in [
        ("2024-06-21T12:00:00", Vara::Friday),
        ("2024-12-21T12:00:00", Vara::Saturday),
    ] {
        // Тромсё: полярный день 21.06 и полярная ночь 21.12.
        let birth = birth_utc(iso, 69.6492, 18.9553);
        let natal = build_chart(&ephemeris, &birth, Zodiac::Sidereal(Ayanamsha::Lahiri));
        let vedic = VedicChart::from_natal(&natal, VedicOptions::default()).expect("vedic");

        let result = upagrahas(&natal, &ephemeris, &UpagrahaOptions::new()).expect("polar result");
        assert_eq!(
            result.temporal_unavailable(),
            Some(UpagrahaUnavailable::NoSunriseOrSunset)
        );
        assert!(!result.has_temporal());
        assert!(result.day_window().is_none());
        assert_eq!(result.positions().count(), 5);
        for upagraha in Upagraha::ALL {
            if upagraha.is_solar() {
                assert!(result.get(upagraha).is_some());
            } else {
                assert!(result.get(upagraha).is_none());
            }
        }
        let sun = vedic
            .point(ChartPoint::Body(Body::Sun))
            .expect("Sun")
            .longitude();
        assert_eq!(result.solar(), solar_upagrahas(sun));

        // Явный неклассический fallback: 12-часовой день/ночь.
        let fallback = UpagrahaOptions::new().with_polar_fallback(PolarFallback::EqualDayNight);
        let result = upagrahas(&natal, &ephemeris, &fallback).expect("polar fallback");
        assert_eq!(result.temporal_unavailable(), None);
        assert!(result.has_temporal());
        assert_eq!(result.positions().count(), 11);
        let window = result.day_window().expect("fallback window");
        assert_eq!(window.vara(), expected_vara);
        let sunrise = window.sunrise().utc().to_jd();
        let sunset = window.sunset().utc().to_jd();
        let next_sunrise = window.next_sunrise().utc().to_jd();
        assert!((sunset - sunrise - 0.5).abs() < 1e-9);
        assert!((next_sunrise - sunrise - 1.0).abs() < 1e-9);
        let expected_gulika_part = match expected_vara {
            Vara::Friday => 1,
            Vara::Saturday => 0,
            _ => panic!("unexpected fallback weekday"),
        };
        assert_eq!(
            result.get(Upagraha::Gulika).unwrap().part_index(),
            Some(expected_gulika_part)
        );
    }
}

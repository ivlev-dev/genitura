#![cfg(feature = "octant")]

//! Интеграционные тесты [`genitura::vedic::VedicChart`] на реальной
//! сидерической натальной карте из вендоренных данных Octant.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use genitura::InputError;
use genitura::prelude::*;
use genitura::vedic::{
    Graha, NodeAspectScheme, Varga, VargaOptions, VedicAspectOptions, VedicChart, VedicOptions,
    graha_drishti_signs_for_graha, nakshatra_position, rashi_drishti_signs, varga_sign,
};

struct TempDataDir {
    path: PathBuf,
}

impl TempDataDir {
    fn vendor_octant() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("genitura-vedic-test-{}-{id}", std::process::id()));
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

fn build_chart(ephemeris: &OctantEphemeris, birth: &BirthData, zodiac: Zodiac) -> NatalChart {
    NatalChart::builder(ephemeris, birth)
        .zodiac(zodiac)
        .house_system(HouseSystem::WholeSign)
        .build()
        .expect("natal chart")
}

#[test]
fn vedic_chart_from_sidereal_natal_chart() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2024-07-15T12:30:00", 55.7558, 37.6173);
    let natal = build_chart(&ephemeris, &birth, Zodiac::Sidereal(Ayanamsha::Lahiri));

    let options = VedicOptions::default();
    let vedic = VedicChart::from_natal(&natal, options).expect("sidereal vedic chart");
    assert_eq!(vedic.options(), options);
    assert_eq!(vedic.lagna_longitude(), natal.ascendant());
    assert_eq!(vedic.lagna_sign(), natal.ascendant().sign());
    assert_eq!(
        vedic.lagna_nakshatra(),
        nakshatra_position(natal.ascendant())
    );

    // Дома — целознаковые от знака Лагны.
    let lagna = vedic.lagna_sign();
    let lagna_index = u8::from(lagna);
    for house_number in 1..=12_u8 {
        let house = HouseNumber::new(house_number).expect("house");
        let sign = vedic.sign_of_house(house);
        assert_eq!(u8::from(sign), (lagna_index + house_number - 1) % 12);
        assert_eq!(vedic.house_of_sign(sign), house);
    }

    // Все точки из NatalChart присутствуют и согласованы с чистыми функциями.
    assert_eq!(vedic.points().len(), natal.positions().len());
    for position in natal.positions().iter() {
        let point = vedic
            .point(position.point())
            .expect("point present in vedic chart");
        let long = position.longitude();
        assert_eq!(point.longitude(), long);
        assert_eq!(point.sign(), long.sign());
        let expected_house =
            HouseNumber::new((u8::from(long.sign()) + 12 - lagna_index) % 12 + 1).expect("house");
        assert_eq!(point.house(), expected_house);
        assert_eq!(point.nakshatra(), nakshatra_position(long));

        for varga in Varga::ALL {
            assert_eq!(
                point.varga_sign(varga),
                varga_sign(varga, long),
                "{:?} {varga:?}",
                position.point()
            );
            let varga_pos = point.varga_position(varga);
            assert_eq!(varga_pos.sign(), point.varga_sign(varga));
            assert_eq!(varga_pos.varga(), varga);
        }

        // Граха-дришти для планет и узлов; для углов/жребиев/Лилит — пусто.
        match position.point() {
            ChartPoint::Body(Body::Sun) => {
                assert_eq!(point.graha(), Some(Graha::Sun));
                assert_eq!(
                    point.graha_drishti_signs(),
                    graha_drishti_signs_for_graha(Graha::Sun, long.sign(), options.aspects())
                );
            }
            ChartPoint::Body(Body::Mars) => {
                assert_eq!(point.graha(), Some(Graha::Mars));
                let mask =
                    graha_drishti_signs_for_graha(Graha::Mars, long.sign(), options.aspects());
                assert_eq!(point.graha_drishti_signs(), mask);
                let expected_4th = vedic.sign_of_house(HouseNumber::new(4).expect("house"));
                let mars_from = u8::from(long.sign());
                assert_eq!(
                    point.aspects_sign(vedic.sign_of_house(HouseNumber::new(4).expect("house"))),
                    (u8::from(expected_4th) + 12 - mars_from) % 12 == 3
                );
            }
            ChartPoint::Node(Node::MeanNorth) => {
                assert_eq!(point.graha(), Some(Graha::Rahu));
                assert_eq!(
                    point.graha_drishti_signs(),
                    graha_drishti_signs_for_graha(Graha::Rahu, long.sign(), options.aspects())
                );
            }
            ChartPoint::Node(Node::MeanSouth) => {
                assert_eq!(point.graha(), Some(Graha::Ketu));
            }
            ChartPoint::Angle(_) | ChartPoint::Lot(_) => {
                assert_eq!(point.graha(), None);
                assert_eq!(point.graha_drishti_signs(), [false; 12]);
            }
            _ => {}
        }
        // Раши-дришти по умолчанию выключены.
        assert_eq!(point.rashi_drishti_signs(), None);
        assert_eq!(point.rashi_aspects_sign(Sign::Aries), None);
    }

    // Луна: накшатра, пада, управитель.
    let moon = vedic.moon().expect("Moon present");
    assert_eq!(vedic.moon_nakshatra(), Some(moon.nakshatra()));
    assert_eq!(moon.point(), ChartPoint::Body(Body::Moon));
    assert_eq!(
        moon.nakshatra().pada_sign(),
        varga_sign(Varga::D9Navamsa, moon.longitude())
    );

    // Настройки по умолчанию эквивалентны with_default_options.
    let defaulted = VedicChart::with_default_options(&natal).expect("default vedic chart");
    assert_eq!(defaulted, vedic);
}

#[test]
fn vedic_chart_options_varga_nodes_and_rashi() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("1990-03-21T06:15:00", 51.5, 0.0);
    let natal = build_chart(&ephemeris, &birth, Zodiac::Sidereal(Ayanamsha::Lahiri));

    let options = VedicOptions::default()
        .with_varga(
            VargaOptions::new().with_shashtiamsa(genitura::vedic::ShashtiamsaScheme::FromAries),
        )
        .with_aspects(
            VedicAspectOptions::default()
                .with_node_aspects(NodeAspectScheme::JupiterLike5_7_9)
                .with_rashi_aspects(true),
        );
    let vedic = VedicChart::from_natal(&natal, options).expect("vedic chart");
    assert_eq!(vedic.options(), options);

    let lagna_sign = vedic.lagna_sign();
    let lagna_point = vedic
        .point(ChartPoint::Angle(ChartAngle::Ascendant))
        .expect("ascendant point");
    assert_eq!(lagna_point.longitude(), natal.ascendant());
    assert_eq!(
        lagna_point.rashi_drishti_signs(),
        Some(rashi_drishti_signs(lagna_sign))
    );
    assert_eq!(
        lagna_point.rashi_aspects_sign(Sign::Leo),
        Some(rashi_drishti_signs(lagna_sign)[4])
    );

    // Узлы в схеме JupiterLike_5_7_9.
    let a_node = natal
        .positions()
        .iter()
        .find(|position| matches!(position.point(), ChartPoint::Node(_)))
        .expect("node present");
    let point = vedic.point(a_node.point()).expect("node in vedic chart");
    let expected_graha = match a_node.point() {
        ChartPoint::Node(Node::MeanNorth | Node::TrueNorth) => Graha::Rahu,
        ChartPoint::Node(Node::MeanSouth | Node::TrueSouth) => Graha::Ketu,
        _ => panic!("expected node"),
    };
    assert_eq!(point.graha(), Some(expected_graha));
    assert_eq!(
        point.graha_drishti_signs(),
        graha_drishti_signs_for_graha(expected_graha, a_node.longitude().sign(), options.aspects())
    );

    // D60 с опцией FromAries применяется ко всем точкам.
    let from_aries =
        VargaOptions::new().with_shashtiamsa(genitura::vedic::ShashtiamsaScheme::FromAries);
    for vp in vedic.iter() {
        assert_eq!(
            vp.varga_sign(Varga::D60Shashtiamsa),
            genitura::vedic::varga_sign_with_options(
                Varga::D60Shashtiamsa,
                vp.longitude(),
                from_aries
            )
        );
    }
}

#[test]
fn vedic_chart_rejects_tropical_natal_chart() {
    let (_directory, ephemeris) = open_vendor();
    let birth = birth_utc("2024-07-15T12:30:00", 55.7558, 37.6173);
    let tropical = build_chart(&ephemeris, &birth, Zodiac::Tropical);
    let error = VedicChart::from_natal(&tropical, VedicOptions::default())
        .expect_err("tropical chart must be rejected");
    match error {
        Error::Input(InputError::InvalidValue { field, message }) => {
            assert_eq!(field, "zodiac");
            assert!(message.contains("sidereal"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

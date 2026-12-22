//! Интеграционные тесты фасада `genitura` для расширений прогнозного слоя:
//! профекции, первичные дирекции и истинная Лилит в транзитах, прогрессиях и
//! соляре. Тесты с реальной картой используют вендорные данные Octant во
//! временном каталоге и не зависят от `GENITURA_TEST_DATA_DIR`.

use genitura::prelude::*;

fn assert_type<T>() {}

#[test]
fn predictive_advanced_exports_are_available_through_root_prelude_and_module() {
    assert_type::<genitura::Profection>();
    assert_type::<genitura::prelude::Profection>();
    assert_type::<genitura::predictive::Profection>();
    assert_type::<genitura::ProfectionPeriod>();
    assert_type::<genitura::prelude::ProfectionPeriod>();
    assert_type::<genitura::predictive::ProfectionPeriod>();
    assert_type::<genitura::ProfectionOptions>();
    assert_type::<genitura::prelude::ProfectionOptions>();
    assert_type::<genitura::predictive::ProfectionOptions>();
    assert_type::<genitura::ProfectionLevel>();
    assert_type::<genitura::prelude::ProfectionLevel>();
    assert_type::<genitura::predictive::ProfectionLevel>();
    assert_type::<genitura::PrimaryDirection>();
    assert_type::<genitura::prelude::PrimaryDirection>();
    assert_type::<genitura::predictive::PrimaryDirection>();
    assert_type::<genitura::PrimaryDirectionOptions>();
    assert_type::<genitura::prelude::PrimaryDirectionOptions>();
    assert_type::<genitura::predictive::PrimaryDirectionOptions>();
    assert_type::<genitura::PrimaryDirectionMethod>();
    assert_type::<genitura::prelude::PrimaryDirectionMethod>();
    assert_type::<genitura::predictive::PrimaryDirectionMethod>();
    assert_type::<genitura::DirectionKey>();
    assert_type::<genitura::prelude::DirectionKey>();
    assert_type::<genitura::predictive::DirectionKey>();

    let _ = (
        genitura::annual_profection,
        genitura::monthly_profection,
        genitura::sign_lord,
        genitura::primary_directions,
        annual_profection,
        monthly_profection,
        sign_lord,
        primary_directions,
        genitura::predictive::annual_profection,
        genitura::predictive::monthly_profection,
        genitura::predictive::sign_lord,
        genitura::predictive::primary_directions,
    );
    assert_eq!(genitura::PTOLEMY_DEGREES_PER_YEAR, 1.0);
    assert_eq!(genitura::predictive::PTOLEMY_DEGREES_PER_YEAR, 1.0);

    // Истинная Лилит уже экспортирована в корень и prelude.
    let _: fn(&dyn Ephemeris, &Moment) -> Result<DerivedPosition, Error> = genitura::true_lilith;
    let _: fn(&dyn Ephemeris, &Moment, LilithKind) -> Result<DerivedPosition, Error> =
        genitura::lilith_position;
    let _: fn(&dyn Ephemeris, &Moment) -> Result<DerivedPosition, Error> = true_lilith;
    let _: fn(&dyn Ephemeris, &Moment, LilithKind) -> Result<DerivedPosition, Error> =
        lilith_position;

    // Селена и Сабианские индексы доступны в корне/prelude.
    assert_type::<genitura::SelenaConvention>();
    assert_type::<genitura::prelude::SelenaConvention>();
    assert_type::<genitura::SabianDegree>();
    assert_type::<genitura::prelude::SabianDegree>();
    let _: fn(&Moment, &SelenaConvention) -> Result<DerivedPosition, Error> =
        genitura::selena_position;
    let _: fn(EclipticLongitude) -> SabianDegree = genitura::sabian_degree;
    struct NoSymbols;
    impl SabianSymbolSource for NoSymbols {
        fn symbol(&self, _degree: &SabianDegree) -> Option<&str> {
            None
        }
    }
    let longitude = EclipticLongitude::from_degrees(0.5).expect("longitude");
    assert_eq!(genitura::sabian_symbol(longitude, &NoSymbols), None);
    assert_eq!(sabian_symbol(longitude, &NoSymbols), None);
    let _ = selena_position;
    let _ = sabian_degree;
}

#[cfg(feature = "serde")]
mod serde_point_tests {
    use super::*;
    use serde::Serialize;
    use serde::de::DeserializeOwned;

    fn assert_roundtrip<T>(value: &T)
    where
        T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let text = serde_json::to_string(value).expect("serialize");
        let restored: T = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(&restored, value);
    }

    #[test]
    fn selena_convention_and_sabian_degree_roundtrip() {
        assert_roundtrip(&SelenaConvention::default());
        let custom = SelenaConvention::uniform(2_451_545.0, 10.0, 2556.75).expect("uniform");
        assert_roundtrip(&custom);
        let sabian = sabian_degree(EclipticLongitude::from_degrees(359.5).expect("longitude"));
        assert_eq!(sabian.index(), 360);
        assert_roundtrip(&sabian);
    }
}

#[cfg(feature = "octant")]
mod vendor_scenario {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use genitura::prelude::*;
    use genitura::{
        InputError, NAIBOD_DEGREES_PER_YEAR, OctantConfig, OctantEphemeris, PlanetTheory,
        TROPICAL_PROGRESSION_YEAR_DAYS, julian_date_from_civil,
    };

    struct TempDataDir {
        path: PathBuf,
    }

    impl TempDataDir {
        fn vendor_octant() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "genitura-predictive-advanced-test-{}-{id}",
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

    fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
        let civil = CivilDateTime::new(year, month, day, hour, minute, second).expect("civil");
        Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
    }

    fn utc_date_jd(year: i32, month: u8, day: u8) -> JulianDate<Utc> {
        let civil = CivilDateTime::new(year, month, day, 0, 0, 0).expect("civil date");
        JulianDate::from_jd(julian_date_from_civil(&civil)).expect("julian date")
    }

    fn normalize_360(degrees: f64) -> f64 {
        let remainder = degrees.rem_euclid(360.0);
        if remainder == 0.0 { 0.0 } else { remainder }
    }

    fn angular_difference_deg(actual: f64, expected: f64) -> f64 {
        ((actual - expected + 180.0).rem_euclid(360.0) - 180.0).abs()
    }

    fn expected_sign(natal: &NatalChart, house_number: u8) -> Sign {
        EclipticLongitude::from_degrees(
            natal.ascendant().degrees() + 30.0 * f64::from(house_number - 1),
        )
        .expect("longitude")
        .sign()
    }

    fn build_natal_1990(ephemeris: &OctantEphemeris, options: ChartOptions) -> NatalChart {
        let civil = CivilDateTime::parse_iso("1990-06-15T12:00:00").expect("civil");
        let birth = BirthData::builder()
            .local(civil, TimeZone::Utc)
            .observer(observer(51.5, 0.0))
            .build()
            .expect("birth data");
        NatalChart::compute(ephemeris, &birth, &options).expect("natal chart")
    }

    #[test]
    fn annual_and_monthly_profections_match_utc_rules() {
        let (_dir, ephemeris) = open_vendor();
        let natal = build_natal_1990(&ephemeris, ChartOptions::new());
        let options = ProfectionOptions::default();
        let asc_sign = natal.ascendant().sign();

        // День рождения: возраст 0, 1-й дом, знак ASC, период [birthday, +1 год).
        let p0 = annual_profection(&natal, utc_date_jd(1990, 6, 15), &options).expect("age 0");
        assert_eq!(p0.level(), ProfectionLevel::Annual);
        assert_eq!(p0.age_years(), 0);
        assert_eq!(p0.month_index(), None);
        assert_eq!(p0.house().get(), 1);
        assert_eq!(p0.sign(), asc_sign);
        assert_eq!(p0.lord(), sign_lord(asc_sign));
        assert_eq!(p0.period().start_utc(), utc_date_jd(1990, 6, 15));
        assert_eq!(p0.period().end_utc(), utc_date_jd(1991, 6, 15));

        // За секунду до дня рождения 2020 — ещё 29 лет, 6-й дом.
        let before = moment_utc(2020, 6, 14, 23, 59, 59).utc();
        let p29 = annual_profection(&natal, before, &options).expect("age 29");
        assert_eq!(p29.age_years(), 29);
        assert_eq!(p29.house().get(), 6);
        assert_eq!(p29.sign(), expected_sign(&natal, 6));

        // 30 полных лет: (30 mod 12) + 1 = 7-й дом, знак ASC + 180°.
        let birthday_30 = utc_date_jd(2020, 6, 15);
        let p30 = annual_profection(&natal, birthday_30, &options).expect("age 30");
        assert_eq!(p30.age_years(), 30);
        assert_eq!(p30.house().get(), 7);
        assert_eq!(p30.sign(), expected_sign(&natal, 7));
        assert_eq!(p30.lord(), sign_lord(expected_sign(&natal, 7)));
        assert_eq!(p30.period().start_utc(), utc_date_jd(2020, 6, 15));
        assert_eq!(p30.period().end_utc(), utc_date_jd(2021, 6, 15));

        // 12 лет — снова 1-й дом.
        let p12 = annual_profection(&natal, utc_date_jd(2002, 6, 15), &options).expect("age 12");
        assert_eq!(p12.age_years(), 12);
        assert_eq!(p12.house().get(), 1);
        assert_eq!(p12.sign(), asc_sign);

        // Месячные профекции: месяц 0 — годовой дом, далее по одному дому.
        for month_index in 0..12_u8 {
            let total_month = 6 + i32::from(month_index);
            let year = 2020 + (total_month - 1) / 12;
            let month = u8::try_from((total_month - 1) % 12 + 1).expect("month");
            let target = moment_utc(year, month, 15, 12, 0, 0).utc();
            let monthly = monthly_profection(&natal, target, &options).expect("monthly profection");
            assert_eq!(monthly.level(), ProfectionLevel::Monthly);
            assert_eq!(monthly.age_years(), 30);
            assert_eq!(monthly.month_index(), Some(month_index));
            let expected_house = ((7_u8 - 1 + month_index) % 12) + 1;
            assert_eq!(monthly.house().get(), expected_house);
            assert_eq!(monthly.sign(), expected_sign(&natal, expected_house));
            assert_eq!(monthly.lord(), sign_lord(monthly.sign()));
            assert_eq!(monthly.period().start_utc(), utc_date_jd(year, month, 15));
            let next_total = total_month + 1;
            let next_year = 2020 + (next_total - 1) / 12;
            let next_month = u8::try_from((next_total - 1) % 12 + 1).expect("next month");
            assert_eq!(
                monthly.period().end_utc(),
                utc_date_jd(next_year, next_month, 15)
            );
            assert!(monthly.period().start_utc().to_jd() < monthly.period().end_utc().to_jd());
        }

        // Цель раньше даты рождения — типизированная ошибка.
        let error = annual_profection(&natal, utc_date_jd(1990, 6, 14), &options)
            .expect_err("target before birth");
        assert!(matches!(
            error,
            Error::Input(InputError::InvalidValue {
                field: "profections.target",
                ..
            })
        ));
    }

    #[test]
    fn primary_directions_are_sorted_dated_and_keyed() {
        let (_dir, ephemeris) = open_vendor();
        let natal = build_natal_1990(&ephemeris, ChartOptions::new());
        let birth_jd = natal.moment().utc().to_jd();
        let options = PrimaryDirectionOptions::default();
        assert_eq!(
            options.get_method(),
            PrimaryDirectionMethod::PlacidusSemiArc
        );
        assert_eq!(options.get_key(), DirectionKey::Naibod);
        let directions = primary_directions(&natal, &options).expect("default directions");
        assert!(
            directions.len() >= 2,
            "expected several directions, got {}",
            directions.len()
        );

        for direction in &directions {
            assert_ne!(direction.promissor(), direction.significator());
            assert!(matches!(
                direction.significator(),
                ChartPoint::Angle(ChartAngle::Ascendant) | ChartPoint::Angle(ChartAngle::Midheaven)
            ));
            assert!(matches!(direction.promissor(), ChartPoint::Body(_)));
            assert_eq!(direction.method(), PrimaryDirectionMethod::PlacidusSemiArc);
            assert_eq!(direction.key(), DirectionKey::Naibod);
            assert!(direction.arc_degrees().is_finite());
            assert!((0.0..360.0).contains(&direction.arc_degrees()));
            assert!(direction.years().is_finite());
            assert!(direction.years() >= 0.0);
            assert!(direction.years() <= 100.0 + 1e-9);
            assert!(
                (direction.years() - direction.arc_degrees() / NAIBOD_DEGREES_PER_YEAR).abs()
                    < 1e-12
            );
            assert!(
                (direction.date_utc().to_jd()
                    - (birth_jd + direction.years() * TROPICAL_PROGRESSION_YEAR_DAYS))
                    .abs()
                    < 1e-9
            );
            assert!(direction.date_utc().to_jd().is_finite());
        }
        for pair in directions.windows(2) {
            let left = &pair[0];
            let right = &pair[1];
            let left_key = (
                left.date_utc().to_jd(),
                left.promissor(),
                left.significator(),
            );
            let right_key = (
                right.date_utc().to_jd(),
                right.promissor(),
                right.significator(),
            );
            assert!(
                left_key <= right_key,
                "directions must be sorted by date/promissor/significator"
            );
        }

        // Ключ Птолемея (1°/год) с пределом 361° даёт все 2 × 7 пар.
        let ptolemy = PrimaryDirectionOptions::default()
            .key(DirectionKey::Ptolemy)
            .max_age_years(361.0)
            .expect("max age");
        let all = primary_directions(&natal, &ptolemy).expect("Ptolemy directions");
        assert_eq!(all.len(), 14);
        let mut pairs = std::collections::BTreeSet::new();
        for direction in &all {
            assert_eq!(direction.key(), DirectionKey::Ptolemy);
            assert!((direction.years() - direction.arc_degrees()).abs() < 1e-12);
            assert!(pairs.insert((direction.promissor(), direction.significator())));
        }

        // Явные списки точек: только Солнце/Луна к ASC.
        let custom = PrimaryDirectionOptions::default()
            .max_age_years(361.0)
            .expect("max age")
            .significators(vec![ChartPoint::Angle(ChartAngle::Ascendant)])
            .expect("significators")
            .promissors(vec![
                ChartPoint::Body(Body::Sun),
                ChartPoint::Body(Body::Moon),
            ])
            .expect("promissors");
        let custom_directions = primary_directions(&natal, &custom).expect("custom directions");
        assert_eq!(custom_directions.len(), 2);
        for direction in &custom_directions {
            assert_eq!(
                direction.significator(),
                ChartPoint::Angle(ChartAngle::Ascendant)
            );
            assert!(matches!(
                direction.promissor(),
                ChartPoint::Body(Body::Sun) | ChartPoint::Body(Body::Moon)
            ));
        }
    }

    #[test]
    fn true_lilith_is_supported_in_transit_progression_and_solar_return() {
        let (_dir, ephemeris) = open_vendor();
        let natal = build_natal_1990(&ephemeris, ChartOptions::new());
        let points = PointSet::default_chart().with(EphemerisPoint::Lilith(LilithKind::True));
        assert!(points.contains(EphemerisPoint::Lilith(LilithKind::True)));
        assert!(points.contains(EphemerisPoint::Lilith(LilithKind::Mean)));

        let check_true_lilith =
            |chart_positions: &dyn Fn(ChartPoint) -> Option<f64>, moment: &Moment, label: &str| {
                let mean = chart_positions(ChartPoint::Lilith(LilithKind::Mean))
                    .unwrap_or_else(|| panic!("{label}: mean Lilith must be present"));
                let true_lilith = chart_positions(ChartPoint::Lilith(LilithKind::True))
                    .unwrap_or_else(|| panic!("{label}: true Lilith must be present"));
                let expected = lilith_position(&ephemeris, moment, LilithKind::True)
                    .expect("lilith_position")
                    .longitude()
                    .degrees();
                assert!(
                    angular_difference_deg(true_lilith, expected) < 1e-6,
                    "{label}: true Lilith {true_lilith}° vs expected {expected}°"
                );
                assert!(
                    angular_difference_deg(true_lilith, mean) > 1e-6,
                    "{label}: true Lilith must differ from mean Lilith"
                );
                assert!(true_lilith.is_finite());
            };

        // Транзит.
        let transit_moment = moment_utc(2024, 1, 1, 0, 0, 0);
        let transit_options = TransitOptions::new().points(points);
        let transit = transit_chart(&ephemeris, &natal, &transit_moment, None, &transit_options)
            .expect("transit with true Lilith");
        let true_position = transit
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("transit true Lilith");
        assert_eq!(true_position.origin(), PositionOrigin::Derived);
        assert!(true_position.latitude().degrees().is_finite());
        assert!(
            true_position
                .longitude_speed_deg_per_day()
                .expect("speed")
                .is_finite()
        );
        assert!(true_position.motion().is_some());
        check_true_lilith(
            &|point| transit.position(point).map(|p| p.longitude().degrees()),
            &transit_moment,
            "transit",
        );

        // Вторичная прогрессия.
        let target_jd = natal.moment().utc().to_jd() + 10.0 * TROPICAL_PROGRESSION_YEAR_DAYS;
        let target = JulianDate::<Utc>::from_jd(target_jd).expect("progression target");
        let progression_options = ProgressionOptions::new().points(points);
        let progressed = secondary_progressions(&natal, &ephemeris, target, &progression_options)
            .expect("progression with true Lilith");
        let progressed_true = progressed
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("progressed true Lilith");
        assert_eq!(progressed_true.origin(), PositionOrigin::Derived);
        check_true_lilith(
            &|point| progressed.position(point).map(|p| p.longitude().degrees()),
            progressed.moment(),
            "progression",
        );

        // Соляр: PointSet передаётся через ChartOptions в карту возврата.
        let return_options =
            ReturnOptions::default().chart_options(ChartOptions::new().points(points));
        let solar = solar_return(&natal, &ephemeris, 2024, &return_options)
            .expect("solar return with true Lilith");
        let return_chart = solar.chart();
        let return_true = return_chart
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("solar return true Lilith");
        assert_eq!(return_true.origin(), PositionOrigin::Derived);
        assert!((1..=12).contains(&return_true.house().get()));
        check_true_lilith(
            &|point| {
                return_chart
                    .position(point)
                    .map(|p| p.longitude().degrees())
            },
            return_chart.moment(),
            "solar return",
        );

        // Солнечные дуги сдвигают истинную Лилит вместе со всеми позициями.
        let natal_with_true = build_natal_1990(&ephemeris, ChartOptions::new().points(points));
        let directed = solar_arc_directions(
            &natal_with_true,
            &ephemeris,
            target,
            &SolarArcOptions::default(),
        )
        .expect("solar arc with true Lilith");
        let original_true = natal_with_true
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("natal true Lilith");
        let shifted_true = directed
            .position(ChartPoint::Lilith(LilithKind::True))
            .expect("directed true Lilith");
        let expected_shifted =
            normalize_360(original_true.longitude().degrees() + directed.arc_degrees());
        assert!(
            angular_difference_deg(shifted_true.longitude().degrees(), expected_shifted) < 1e-9
        );
        assert_eq!(shifted_true.latitude(), original_true.latitude());
        assert_eq!(shifted_true.origin(), PositionOrigin::Derived);
    }

    #[cfg(feature = "serde")]
    mod serde_tests {
        use super::*;
        use serde::Serialize;
        use serde::de::DeserializeOwned;

        fn assert_roundtrip<T>(value: &T)
        where
            T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
        {
            let text = serde_json::to_string(value).expect("serialize");
            let restored: T = serde_json::from_str(&text).expect("deserialize");
            assert_eq!(&restored, value);
        }

        #[test]
        fn profection_and_primary_direction_roundtrip() {
            let (_dir, ephemeris) = open_vendor();
            let natal = build_natal_1990(&ephemeris, ChartOptions::new());
            let options = ProfectionOptions::default();
            assert_roundtrip(&options);
            assert_roundtrip(&ProfectionLevel::Annual);
            assert_roundtrip(&ProfectionLevel::Monthly);

            let annual = annual_profection(&natal, utc_date_jd(2020, 6, 15), &options)
                .expect("annual profection");
            assert_roundtrip(&annual);
            assert_roundtrip(&annual.period());
            let monthly =
                monthly_profection(&natal, utc_date_jd(2020, 7, 15), &options).expect("monthly");
            assert_roundtrip(&monthly);

            let direction_options = PrimaryDirectionOptions::default();
            assert_roundtrip(&direction_options);
            assert_roundtrip(&PrimaryDirectionMethod::PlacidusSemiArc);
            assert_roundtrip(&DirectionKey::Naibod);
            assert_roundtrip(&DirectionKey::Ptolemy);
            let directions =
                primary_directions(&natal, &direction_options).expect("primary directions");
            let first = directions.first().expect("at least one direction");
            assert_roundtrip(first);
        }
    }
}

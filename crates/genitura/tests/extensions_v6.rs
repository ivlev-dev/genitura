//! Интеграционные тесты фасада расширений v0.6: DE440-калибровка (документы),
//! Vedic-Remaining (переменная длина года, точнодолготные арудхи, Ишта/Каштха,
//! сожжение, Балади-авастха, варга-Аштакаварга, `FixedSixEighteenLmt`) и
//! Western-Remaining (септиль/новиль, профили аспектов, планетарные возвраты,
//! converse/аспектные первичные дирекции).
//!
//! Синтетическая часть не зависит от `GENITURA_TEST_DATA_DIR`; сценарная
//! часть копирует вендорные контейнеры Octant во временный каталог.

#![forbid(unsafe_code)]

use genitura::prelude::*;
use genitura::{
    ArudhaMode, CheshtaSource, EphemerisError, EphemerisInfo, Error, InputError, VIRUPAS_PER_RUPA,
};

type CharaFromSignsWithCalendarFn = fn(
    Sign,
    &[(Graha, Sign)],
    JulianDate<Utc>,
    &CharaDashaOptions,
    &dyn YearArithmetic,
) -> Result<DashaTree, Error>;

type SudarshanaFromSignsWithCalendarFn = fn(
    Sign,
    Sign,
    Sign,
    JulianDate<Utc>,
    &SudarshanaDashaOptions,
    &dyn YearArithmetic,
) -> Result<SudarshanaDasha, Error>;

fn longitude(degrees: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(degrees).expect("valid longitude")
}

fn moment_utc(text: &str) -> Moment {
    let civil = CivilDateTime::parse_iso(text).expect("civil datetime");
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
}

fn point_for(graha: Graha) -> ChartPoint {
    match graha {
        Graha::Sun => ChartPoint::Body(Body::Sun),
        Graha::Moon => ChartPoint::Body(Body::Moon),
        Graha::Mercury => ChartPoint::Body(Body::Mercury),
        Graha::Venus => ChartPoint::Body(Body::Venus),
        Graha::Mars => ChartPoint::Body(Body::Mars),
        Graha::Jupiter => ChartPoint::Body(Body::Jupiter),
        Graha::Saturn => ChartPoint::Body(Body::Saturn),
        Graha::Rahu => ChartPoint::Node(Node::MeanNorth),
        Graha::Ketu => ChartPoint::Node(Node::MeanSouth),
        _ => panic!("unknown graha"),
    }
}

/// Синтетическая карта: Лагна 0° Овна, Луна 0° Овна (начало Ашвини),
/// остальные грахи в заданных долготах.
fn synthetic_chart() -> VedicChart {
    let placements: Vec<(ChartPoint, EclipticLongitude)> = [
        (Graha::Sun, 10.0),
        (Graha::Moon, 0.0),
        (Graha::Mars, 40.0),
        (Graha::Mercury, 70.0),
        (Graha::Jupiter, 100.0),
        (Graha::Venus, 130.0),
        (Graha::Saturn, 160.0),
        (Graha::Rahu, 190.0),
        (Graha::Ketu, 220.0),
    ]
    .into_iter()
    .map(|(graha, degrees)| (point_for(graha), longitude(degrees)))
    .collect();
    VedicChart::from_placements(
        moment_utc("2000-01-01T12:00:00"),
        longitude(0.0),
        &placements,
        VedicOptions::default(),
    )
    .expect("synthetic chart")
}

/// Тривиальный линейный провайдер долгот: Солнце проходит 360° за 366 суток,
/// Луна — 13.176396°/сут.
struct LinearProvider;

impl YearLongitudeProvider for LinearProvider {
    fn tropical_longitude(&self, jd_utc: f64, body: Body) -> Result<f64, Error> {
        let t = jd_utc - 2_451_545.0;
        let value = match body {
            Body::Sun => 360.0 / 366.0 * t,
            Body::Moon => 13.176_396 * t,
            _ => {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "test.provider",
                    message: "only Sun and Moon are supported",
                }));
            }
        };
        Ok(value.rem_euclid(360.0))
    }
}

#[test]
fn aspect_harmonics_profiles_and_angles_are_exported() {
    // Точные углы и константы орбисов доступны из корня, prelude и core.
    assert_eq!(AspectKind::Septile.exact_degrees(), 360.0 / 7.0);
    assert_eq!(AspectKind::Novile.exact_degrees(), 40.0);
    assert_eq!(genitura::DEFAULT_ORB_SEPTILE_DEG, 1.5);
    assert_eq!(genitura::DEFAULT_ORB_NOVILE_DEG, 1.5);
    assert_eq!(genitura::core::DEFAULT_ORB_SEPTILE_DEG, 1.5);
    assert_eq!(genitura::core::DEFAULT_ORB_NOVILE_DEG, 1.5);
    assert_eq!(DEFAULT_ORB_SEPTILE_DEG, 1.5);
    assert_eq!(DEFAULT_ORB_NOVILE_DEG, 1.5);

    let harmonics = AspectOptions::harmonics();
    assert_eq!(
        harmonics.orb_degrees(AspectKind::Septile),
        Some(DEFAULT_ORB_SEPTILE_DEG)
    );
    assert_eq!(
        harmonics.orb_degrees(AspectKind::Novile),
        Some(DEFAULT_ORB_NOVILE_DEG)
    );
    for kind in [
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
    ] {
        assert_eq!(harmonics.orb_degrees(kind), None, "{kind:?}");
    }

    let all = AspectOptions::all();
    let complete = AspectOptions::complete();
    let classic = [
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
    assert_eq!(
        classic
            .iter()
            .filter(|&&kind| all.orb_degrees(kind).is_some())
            .count(),
        11
    );
    assert_eq!(all.orb_degrees(AspectKind::Septile), None);
    assert_eq!(all.orb_degrees(AspectKind::Novile), None);
    let complete_kinds = [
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
        AspectKind::Septile,
        AspectKind::Novile,
    ];
    assert_eq!(
        complete_kinds
            .iter()
            .filter(|&&kind| complete.orb_degrees(kind).is_some())
            .count(),
        13
    );
    for kind in classic {
        assert_eq!(
            complete.orb_degrees(kind),
            all.orb_degrees(kind),
            "{kind:?}"
        );
    }
    assert_eq!(
        complete.orb_degrees(AspectKind::Septile),
        Some(DEFAULT_ORB_SEPTILE_DEG)
    );
    assert_eq!(
        complete.orb_degrees(AspectKind::Novile),
        Some(DEFAULT_ORB_NOVILE_DEG)
    );
    assert_eq!(AspectOptions::default(), AspectOptions::major());
}

#[test]
fn directional_predictive_types_are_exported() {
    // Доступность через корень, prelude и модуль predictive.
    let root_mode: genitura::DirectionMode = genitura::predictive::DirectionMode::Both;
    let prelude_mode: DirectionMode = DirectionMode::Converse;
    assert_ne!(root_mode, prelude_mode);
    let root_aspect: genitura::DirectionAspect = genitura::predictive::DirectionAspect::Square;
    let prelude_aspect: DirectionAspect = DirectionAspect::Trine;
    assert_eq!(root_aspect.exact_degrees(), 90.0);
    assert_eq!(prelude_aspect.exact_degrees(), 120.0);
    assert_eq!(DirectionAspect::default(), DirectionAspect::Conjunction);
    assert_eq!(DirectionMode::default(), DirectionMode::Direct);

    let options = PrimaryDirectionOptions::default()
        .direction_mode(DirectionMode::Both)
        .aspects(vec![DirectionAspect::Conjunction, DirectionAspect::Square])
        .expect("aspects")
        .max_orb_degrees(Some(0.5))
        .expect("orb");
    assert_eq!(options.get_direction_mode(), DirectionMode::Both);
    assert_eq!(
        options.get_aspects(),
        &[DirectionAspect::Conjunction, DirectionAspect::Square]
    );
    assert_eq!(options.get_max_orb_degrees(), Some(0.5));
}

#[test]
fn variable_year_calendar_and_dasha_with_calendar() {
    let chart = synthetic_chart();
    let model = YearLength::SolarLongitude360;
    let calendar = VariableYearCalendar::from_provider(&chart, &LinearProvider, model)
        .expect("variable year calendar");
    assert_eq!(calendar.year_length(), model);
    assert_eq!(
        calendar.year_length(),
        YearArithmetic::year_length(&calendar)
    );

    let anchor = chart.moment().utc();
    let first_year = calendar.year_start(anchor, 1).expect("year start");
    assert!((first_year - anchor.to_jd() - 366.0).abs() < 1e-6);

    let options = VimshottariOptions::new()
        .with_levels(2)
        .with_year_length(model);
    let tree = vimshottari_dasha_with_calendar(&chart, &options, &calendar)
        .expect("vimshottari with calendar");
    assert!(tree.checks().valid());
    assert_eq!(tree.roots().len(), 9);
    assert!((tree.year_days() - 366.0).abs() < 1e-6);
    assert!((tree.roots()[0].duration_days() - 7.0 * 366.0).abs() < 1e-4);
    assert!((tree.roots()[0].start().to_jd() - anchor.to_jd()).abs() < 1e-9);

    // DashaOptions-обёртка через prelude/корень.
    let wrapper = DashaOptions::new()
        .with_year_length(model)
        .with_vimshottari(options);
    let via_wrapper = wrapper
        .vimshottari_dasha_with_calendar(&chart, &calendar)
        .expect("wrapper calendar");
    assert_eq!(via_wrapper, tree);

    // Без календаря переменная модель возвращает явную ошибку `year_length`.
    let error = vimshottari_dasha(&chart, &wrapper.vimshottari())
        .expect_err("variable model requires calendar");
    match error {
        Error::Input(InputError::InvalidValue { field, .. }) => assert_eq!(field, "year_length"),
        other => panic!("expected year_length error, got {other:?}"),
    }

    // Сигнатуры прочих функций с календарём доступны из корня и prelude.
    let _: fn(&VedicChart, &YoginiOptions, &dyn YearArithmetic) -> Result<DashaTree, Error> =
        genitura::yogini_dasha_with_calendar;
    let _: fn(&VedicChart, &CharaDashaOptions, &dyn YearArithmetic) -> Result<DashaTree, Error> =
        chara_dasha_with_calendar;
    let _: CharaFromSignsWithCalendarFn = genitura::chara_dasha_from_signs_with_calendar;
    let _: fn(
        &VedicChart,
        &SudarshanaDashaOptions,
        &dyn YearArithmetic,
    ) -> Result<SudarshanaDasha, Error> = sudarshana_dasha_with_calendar;
    let _: SudarshanaFromSignsWithCalendarFn = genitura::sudarshana_dasha_from_signs_with_calendar;
}

#[test]
fn exact_longitude_arudha_padas_follow_mod360_rule() {
    let chart = synthetic_chart();
    let options = ArudhaOptions::new().with_mode(ArudhaMode::ExactLongitude);
    let exact = arudha_longitude_padas(&chart, &options).expect("exact arudhas");
    assert_eq!(
        exact.signs(),
        arudha_padas(&chart, &options).expect("signs").signs()
    );

    // Дом 1: A_1 = 0°, управитель Овна Марс в 40° -> P = (2·40 − 0) = 80°.
    let first = HouseNumber::new(1).expect("house 1");
    assert!((exact.get(first).degrees() - 80.0).abs() < 1e-9);
    // Дом 2: A_2 = 30°, управитель Тельца Венера в 130° -> P = 230° (знак
    // дома или 7-й от него: Телец -> Скорпион), исключение +270° -> 140°.
    let second = HouseNumber::new(2).expect("house 2");
    assert!((exact.get(second).degrees() - 140.0).abs() < 1e-9);
    assert_eq!(exact.sign(second), Sign::Leo);

    // Чистое ядро по явным долготам даёт тот же результат.
    let graha_longitudes = [
        (Graha::Sun, longitude(10.0)),
        (Graha::Moon, longitude(0.0)),
        (Graha::Mars, longitude(40.0)),
        (Graha::Mercury, longitude(70.0)),
        (Graha::Jupiter, longitude(100.0)),
        (Graha::Venus, longitude(130.0)),
        (Graha::Saturn, longitude(160.0)),
        (Graha::Rahu, longitude(190.0)),
        (Graha::Ketu, longitude(220.0)),
    ];
    let raw =
        arudha_longitude_padas_from_graha_longitudes(longitude(0.0), &graha_longitudes, options)
            .expect("raw exact arudhas");
    assert_eq!(raw, exact);
}

#[test]
fn shadbala_extensions_and_varga_ashtakavarga() {
    let chart = synthetic_chart();
    let options = ShadbalaOptions::new()
        .with_combustion_policy(CombustionPolicy::Standard)
        .with_baladi_rule(BaladiAvasthaRule::OddForwardEvenReverse)
        .with_mean_longitude_and_sighrochcha(Graha::Mars, 100.0, 40.0);
    let result = shadbala(&chart, &options).expect("shadbala");

    let mars = result.planet(Graha::Mars).expect("Mars shadbala");
    assert_eq!(mars.cheshta().source(), CheshtaSource::Kendra);
    assert!((mars.cheshta().virupas() - 20.0).abs() < 1e-9);

    let ishta: IshtaKashtaPhala = mars.ishta_kashta();
    assert!(ishta.ishta_virupas().is_finite());
    assert!(ishta.kashta_virupas().is_finite());
    assert!((ishta.ishta_virupas() - ishta.ishta_rupas() * VIRUPAS_PER_RUPA).abs() < 1e-9);

    let moon = result.planet(Graha::Moon).expect("Moon shadbala");
    let combustion: CombustionInfo = moon.combustion().expect("Moon combustion info");
    assert!(combustion.separation_deg().is_finite());
    assert_eq!(combustion.orb_deg(), 12.0);
    assert!(result.planet(Graha::Sun).unwrap().combustion().is_none());

    // Солнце 10° Овна при прямом правиле (нечётный знак) — Kumara.
    let avastha: BaladiAvastha = result.planet(Graha::Sun).unwrap().baladi_avastha();
    assert_eq!(avastha, BaladiAvastha::Kumara);
    assert_eq!(avastha.name(), "Kumara");

    let disabled = shadbala(
        &chart,
        &options.with_combustion_policy(CombustionPolicy::Disabled),
    )
    .expect("disabled combustion");
    for planet in disabled.iter() {
        assert!(planet.combustion().is_none(), "{:?}", planet.graha());
    }

    // Варга-Аштакаварга по D9 согласована с опциями по умолчанию.
    let d9 = ashtakavarga_for_varga(&chart, Varga::D9Navamsa).expect("D9 ashtakavarga");
    let d9_options = ashtakavarga_for_varga_with_options(
        &chart,
        Varga::D9Navamsa,
        &AshtakavargaOptions::default(),
    )
    .expect("D9 ashtakavarga with options");
    assert_eq!(d9, d9_options);
    assert!(d9.checks().valid());
    assert_eq!(d9.checks().sav_total(), 337);
    let d1 = ashtakavarga(&chart).expect("D1 ashtakavarga");
    assert_ne!(d1.sav(), d9.sav());
}

fn assert_type<T>() {}

#[test]
fn exported_vedic_functions_have_expected_signatures() {
    assert_type::<genitura::ArudhaLongitudePadas>();
    assert_type::<genitura::prelude::ArudhaLongitudePadas>();
    assert_type::<genitura::vedic::ArudhaLongitudePadas>();
    assert_type::<genitura::IshtaKashtaPhala>();
    assert_type::<genitura::prelude::IshtaKashtaPhala>();
    assert_type::<genitura::vedic::IshtaKashtaPhala>();
    assert_type::<genitura::CombustionInfo>();
    assert_type::<genitura::prelude::CombustionInfo>();
    assert_type::<genitura::CombustionPolicy>();
    assert_type::<genitura::prelude::CombustionPolicy>();
    assert_type::<genitura::BaladiAvastha>();
    assert_type::<genitura::prelude::BaladiAvastha>();
    assert_type::<genitura::BaladiAvasthaRule>();
    assert_type::<genitura::prelude::BaladiAvasthaRule>();
    assert_type::<genitura::VariableYearCalendar<'static>>();
    assert_type::<genitura::prelude::VariableYearCalendar<'static>>();
    assert_type::<genitura::vedic::VariableYearCalendar<'static>>();

    let root_arudha: fn(&VedicChart, &ArudhaOptions) -> Result<ArudhaLongitudePadas, Error> =
        genitura::arudha_longitude_padas;
    let prelude_arudha: fn(&VedicChart, &ArudhaOptions) -> Result<ArudhaLongitudePadas, Error> =
        arudha_longitude_padas;
    let module_arudha: fn(&VedicChart, &ArudhaOptions) -> Result<ArudhaLongitudePadas, Error> =
        genitura::vedic::arudha_longitude_padas;
    assert!(std::ptr::fn_addr_eq(root_arudha, prelude_arudha));
    assert!(std::ptr::fn_addr_eq(root_arudha, module_arudha));

    let root_shadbala: fn(&VedicChart, &ShadbalaOptions) -> Result<Shadbala, Error> =
        genitura::shadbala;
    let prelude_shadbala: fn(&VedicChart, &ShadbalaOptions) -> Result<Shadbala, Error> = shadbala;
    let module_shadbala: fn(&VedicChart, &ShadbalaOptions) -> Result<Shadbala, Error> =
        genitura::vedic::shadbala;
    assert!(std::ptr::fn_addr_eq(root_shadbala, prelude_shadbala));
    assert!(std::ptr::fn_addr_eq(root_shadbala, module_shadbala));

    let root_varga: fn(&VedicChart, Varga) -> Result<Ashtakavarga, Error> =
        genitura::ashtakavarga_for_varga;
    let prelude_varga: fn(&VedicChart, Varga) -> Result<Ashtakavarga, Error> =
        ashtakavarga_for_varga;
    let module_varga: fn(&VedicChart, Varga) -> Result<Ashtakavarga, Error> =
        genitura::vedic::ashtakavarga_for_varga;
    assert!(std::ptr::fn_addr_eq(root_varga, prelude_varga));
    assert!(std::ptr::fn_addr_eq(root_varga, module_varga));

    let _: fn(&VedicChart, Varga, &AshtakavargaOptions) -> Result<Ashtakavarga, Error> =
        ashtakavarga_for_varga_with_options;
    let _: fn(&VedicChart, &VimshottariOptions, &dyn YearArithmetic) -> Result<DashaTree, Error> =
        vimshottari_dasha_with_calendar;
    let _: Option<CombustionPolicy> = Some(CombustionPolicy::default());
    let _: Option<BaladiAvasthaRule> = Some(BaladiAvasthaRule::default());
    let _: Option<YearLength> = Some(YearLength::Tithi360);
}

/// Синтетическая круговая эфемерида для быстрой проверки планетарных
/// возвратов без вендорных контейнеров.
struct CircularEphemeris {
    info: EphemerisInfo,
    bodies: Vec<BodyInfo>,
}

impl CircularEphemeris {
    const J2000_JD: f64 = 2_451_545.0;

    fn new() -> Self {
        let validity = ValidityWindow::new(
            JulianDate::<Tdb>::from_jd(Self::J2000_JD - 20_000.0).expect("valid start"),
            JulianDate::<Tdb>::from_jd(Self::J2000_JD + 30_000.0).expect("valid end"),
        )
        .expect("valid window");
        let bodies = [
            Body::Sun,
            Body::Moon,
            Body::Mercury,
            Body::Venus,
            Body::Mars,
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
        ]
        .into_iter()
        .map(|body| {
            BodyInfo::new(body, "SYNTHETIC", validity, Accuracy::unspecified())
                .expect("valid body info")
        })
        .collect();
        let info = EphemerisInfo::new(
            "synthetic",
            "circular-orbits",
            None,
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("valid ephemeris info");
        Self { info, bodies }
    }

    fn orbit(radius: f64, period_days: f64, jd: f64) -> ([f64; 3], [f64; 3]) {
        let angular_speed = std::f64::consts::TAU / period_days;
        let angle = angular_speed * (jd - Self::J2000_JD);
        let (sin, cos) = angle.sin_cos();
        (
            [radius * cos, radius * sin, 0.0],
            [
                -radius * angular_speed * sin,
                radius * angular_speed * cos,
                0.0,
            ],
        )
    }

    fn state_for(&self, body: Body, time: JulianDate<Tdb>) -> BarycentricState {
        let jd = time.to_jd();
        let (position, velocity) = match body {
            Body::Sun => ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
            Body::Moon => {
                let earth = Self::orbit(1.0, 365.256, jd);
                let moon = Self::orbit(0.00257, 27.321_66, jd);
                (
                    [
                        earth.0[0] + moon.0[0],
                        earth.0[1] + moon.0[1],
                        earth.0[2] + moon.0[2],
                    ],
                    [
                        earth.1[0] + moon.1[0],
                        earth.1[1] + moon.1[1],
                        earth.1[2] + moon.1[2],
                    ],
                )
            }
            Body::Mercury => Self::orbit(0.387, 87.969, jd),
            Body::Venus => Self::orbit(0.723, 224.701, jd),
            Body::Mars => Self::orbit(1.524, 686.98, jd),
            Body::Jupiter => Self::orbit(5.203, 4_332.59, jd),
            Body::Saturn => Self::orbit(9.537, 10_759.22, jd),
            Body::Uranus => Self::orbit(19.191, 30_688.5, jd),
            Body::Neptune => Self::orbit(30.069, 60_182.0, jd),
            _ => unreachable!("unsupported body must not reach state construction"),
        };
        BarycentricState::new(position, velocity).expect("finite synthetic state")
    }
}

impl Ephemeris for CircularEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.bodies.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let state = Self::orbit(1.0, 365.256, time.to_jd());
        BarycentricState::new(state.0, state.1).map_err(|_| EphemerisError::InvalidOutput {
            body: Body::Sun,
            engine: self.info.engine().to_owned(),
        })
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let Some(info) = self.body_info(body) else {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        };
        let validity = info.validity();
        if !validity.contains(time) {
            return Err(EphemerisError::OutOfValidity {
                body,
                requested_tdb: time,
                valid_start_tdb: validity.start_tdb(),
                valid_end_tdb: validity.end_tdb(),
            });
        }
        Ok(self.state_for(body, time))
    }

    fn states_into(
        &self,
        body: Body,
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        if out.len() != times.len() {
            return Err(EphemerisError::LengthMismatch {
                expected: times.len(),
                found: out.len(),
            });
        }
        if self.body_info(body).is_none() {
            return Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            });
        }
        for (slot, &time) in out.iter_mut().zip(times) {
            *slot = self.state(body, time)?;
        }
        Ok(())
    }

    fn states_for_bodies_into(
        &self,
        bodies: &[Body],
        times: &[JulianDate<Tdb>],
        out: &mut [BarycentricState],
    ) -> Result<(), EphemerisError> {
        let expected =
            times
                .len()
                .checked_mul(bodies.len())
                .ok_or(EphemerisError::LengthMismatch {
                    expected: usize::MAX,
                    found: out.len(),
                })?;
        if out.len() != expected {
            return Err(EphemerisError::LengthMismatch {
                expected,
                found: out.len(),
            });
        }
        for &body in bodies {
            if self.body_info(body).is_none() {
                return Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: self.info.engine().to_owned(),
                });
            }
        }
        for (time_index, &time) in times.iter().enumerate() {
            for (body_index, &body) in bodies.iter().enumerate() {
                out[time_index * bodies.len() + body_index] = self.state(body, time)?;
            }
        }
        Ok(())
    }
}

#[test]
fn planetary_return_delegation_and_planet_crossing() {
    let ephemeris = CircularEphemeris::new();
    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil");
    let observer = Observer::new(
        GeographicLatitude::from_degrees(51.5).expect("latitude"),
        GeographicLongitude::from_degrees(0.0).expect("longitude"),
        0.0,
    )
    .expect("observer");
    let birth = BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer)
        .build()
        .expect("birth data");
    let natal = NatalChart::builder(&ephemeris, &birth)
        .build()
        .expect("natal chart");
    let target = moment_utc("2021-01-01T00:00:00").utc();
    let options = ReturnOptions::default();

    let sun = planetary_return(&natal, &ephemeris, Body::Sun, target, &options)
        .expect("Sun return via planetary_return");
    let direct_sun =
        solar_return_after(&natal, &ephemeris, target, &options).expect("solar_return_after");
    assert_eq!(sun.kind(), ReturnKind::Solar);
    assert_eq!(sun, direct_sun);

    let mars_target = moment_utc("2001-01-01T00:00:00").utc();
    let mars = planetary_return(&natal, &ephemeris, Body::Mars, mars_target, &options)
        .expect("Mars return");
    assert_eq!(mars.kind(), ReturnKind::Planetary(Body::Mars));
    assert!(mars.moment().utc().to_jd() >= mars_target.to_jd() - 1e-9);
    assert!(mars.deviation_arcsec().abs() < 1.0);
    let alias = planetary_return_after(&natal, &ephemeris, Body::Mars, mars_target, &options)
        .expect("Mars return alias");
    assert_eq!(alias, mars);

    // Pluto отсутствует в синтетическом движке.
    let error = planetary_return(&natal, &ephemeris, Body::Pluto, target, &options)
        .expect_err("Pluto must be unavailable");
    assert!(matches!(
        error,
        Error::Ephemeris(EphemerisError::UnsupportedBody { .. })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn serde_roundtrip_new_options_and_results() {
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

    assert_roundtrip(&AspectKind::Septile);
    assert_roundtrip(&AspectKind::Novile);
    assert_roundtrip(&AspectOptions::harmonics());
    assert_roundtrip(&AspectOptions::complete());
    assert_roundtrip(&DirectionMode::Converse);
    assert_roundtrip(&DirectionMode::Both);
    assert_roundtrip(&DirectionAspect::Sextile);
    assert_roundtrip(&DirectionAspect::Opposition);
    assert_roundtrip(&ReturnKind::Planetary(Body::Mars));
    assert_roundtrip(&ReturnKind::Solar);

    let direction_options = PrimaryDirectionOptions::default()
        .direction_mode(DirectionMode::Both)
        .aspects(vec![DirectionAspect::Conjunction, DirectionAspect::Square])
        .expect("aspects")
        .max_orb_degrees(Some(1.0))
        .expect("orb");
    assert_roundtrip(&direction_options);

    let dasha_options = DashaOptions::new()
        .with_year_length(YearLength::SolarLongitude360)
        .with_vimshottari(VimshottariOptions::new().with_levels(2))
        .with_yogini(YoginiOptions::new().with_levels(2))
        .with_chara(CharaDashaOptions::new().with_levels(2));
    assert_roundtrip(&dasha_options);

    let arudha_options = ArudhaOptions::new()
        .with_mode(ArudhaMode::ExactLongitude)
        .with_co_lord_policy(CoLordPolicy::PrimaryOnly);
    assert_roundtrip(&arudha_options);
    assert_roundtrip(&ArudhaMode::ExactLongitude);

    let shadbala_options = ShadbalaOptions::new()
        .with_combustion_policy(CombustionPolicy::Disabled)
        .with_baladi_rule(BaladiAvasthaRule::OddForwardEvenReverse)
        .with_mean_longitude_and_sighrochcha(Graha::Mars, 100.0, 40.0);
    assert_roundtrip(&shadbala_options);
    assert_roundtrip(&CombustionPolicy::Standard);
    assert_roundtrip(&BaladiAvasthaRule::Direct);
    assert_roundtrip(&BaladiAvastha::Mrita);

    let chart = synthetic_chart();
    let result = shadbala(&chart, &ShadbalaOptions::new()).expect("shadbala");
    let mars = result.planet(Graha::Mars).expect("Mars");
    assert_roundtrip(&mars.ishta_kashta());
    let combustion = result
        .planet(Graha::Moon)
        .and_then(|planet| planet.combustion())
        .expect("Moon combustion");
    assert_roundtrip(&combustion);
    assert_roundtrip(&mars.baladi_avastha());

    let exact = arudha_longitude_padas(
        &chart,
        &ArudhaOptions::new().with_mode(ArudhaMode::ExactLongitude),
    )
    .expect("exact arudhas");
    assert_roundtrip(&exact);
}

#[cfg(feature = "octant")]
mod vendor_scenarios {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use genitura::prelude::*;
    use genitura::{OctantConfig, OctantEphemeris, PlanetTheory};

    struct TempDataDir {
        path: PathBuf,
    }

    impl TempDataDir {
        fn vendor_octant() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "genitura-extensions-v6-test-{}-{id}",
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

    fn moment_utc(text: &str) -> Moment {
        let civil = CivilDateTime::parse_iso(text).expect("civil datetime");
        Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
    }

    fn greenwich_natal(ephemeris: &OctantEphemeris, zodiac: Zodiac) -> NatalChart {
        let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00").expect("civil");
        let birth = BirthData::builder()
            .local(civil, TimeZone::Utc)
            .observer(observer(51.5, 0.0))
            .build()
            .expect("birth data");
        NatalChart::builder(ephemeris, &birth)
            .zodiac(zodiac)
            .house_system(HouseSystem::WholeSign)
            .build()
            .expect("natal chart")
    }

    #[test]
    fn fixed_six_eighteen_lmt_window_and_endpoints() {
        let (_dir, ephemeris) = open_vendor();
        let natal = greenwich_natal(&ephemeris, Zodiac::Sidereal(Ayanamsha::Lahiri));
        let options =
            UpagrahaOptions::new().with_sunrise_definition(SunriseDefinition::FixedSixEighteenLmt);
        assert_eq!(
            options.sunrise_definition(),
            SunriseDefinition::FixedSixEighteenLmt
        );
        let result = upagrahas(&natal, &ephemeris, &options).expect("upagrahas fixed LMT");
        assert!(result.has_temporal());
        assert_eq!(result.temporal_unavailable(), None);
        let window = result.day_window().expect("day window");
        // Гринвич: LMT = UTC, окно 06:00/18:00 UTC.
        let expected_sunrise = moment_utc("2000-01-01T06:00:00").utc().to_jd();
        let expected_sunset = moment_utc("2000-01-01T18:00:00").utc().to_jd();
        let expected_next = moment_utc("2000-01-02T06:00:00").utc().to_jd();
        assert!((window.sunrise().utc().to_jd() - expected_sunrise).abs() < 1e-9);
        assert!((window.sunset().utc().to_jd() - expected_sunset).abs() < 1e-9);
        assert!((window.next_sunrise().utc().to_jd() - expected_next).abs() < 1e-9);
        assert!(result.get(Upagraha::Gulika).is_some());
        assert!(result.get(Upagraha::Mandi).is_some());
    }

    #[test]
    fn primary_directions_converse_and_aspect_rays() {
        let (_dir, ephemeris) = open_vendor();
        let natal = greenwich_natal(&ephemeris, Zodiac::Tropical);
        let options = PrimaryDirectionOptions::default()
            .key(DirectionKey::Ptolemy)
            .max_age_years(30.0)
            .expect("max age")
            .direction_mode(DirectionMode::Both)
            .aspects(vec![DirectionAspect::Conjunction, DirectionAspect::Square])
            .expect("aspects");
        let directions = primary_directions(&natal, &options).expect("directions");
        assert!(!directions.is_empty());
        let mut saw_direct = false;
        let mut saw_converse = false;
        let mut saw_square = false;
        for direction in &directions {
            assert!(direction.years() <= 30.0 + 1e-9);
            assert!(direction.arc_degrees().is_finite());
            match direction.direction_mode() {
                DirectionMode::Direct => saw_direct = true,
                DirectionMode::Converse => saw_converse = true,
                _ => panic!("unexpected direction mode"),
            }
            match direction.aspect() {
                DirectionAspect::Conjunction => {
                    assert_eq!(direction.ray_degrees(), 0.0);
                }
                DirectionAspect::Square => {
                    assert!((direction.ray_degrees().abs() - 90.0).abs() < 1e-9);
                    saw_square = true;
                }
                _ => panic!("unexpected direction aspect"),
            }
        }
        assert!(saw_direct && saw_converse && saw_square);
    }
}

// ===========================================================================
// Тесты части B этапа M3: обёртки с `Moment`, узлы, средняя Лилит,
// горизонтные события.
//
// Числовые оракулы — Swiss Ephemeris 2.10.03 (Moshier fallback), 2026-12-16:
// `swe.calc_ut(jd_ut, MEAN_NODE/TRUE_NODE/MEAN_APOG, FLG_SWIEPH|FLG_SPEED)`
// (тропическая истинная эклиптика даты, с нутацией в долготе) и
// `swe.rise_trans`/`swe.CALC_*` для 2000-01-01, Гринвич (51.5° с.ш., 0°),
// а также состояния Луны `FLG_XYZ|FLG_J2000|FLG_TRUEPOS|FLG_NOABERR|
// FLG_NONUT|FLG_SPEED` в эклиптике J2000.
// ===========================================================================

use crate::tests::FixtureEphemeris;
use crate::{
    ApparentPosition, DerivedPosition, Epoch, HorizonEvent, HorizonEventKind, HorizonOptions,
    HorizontalPosition, WithWarnings, apparent_position, apparent_position_at, armc,
    horizon_events, horizontal_position, horizontal_position_at, lilith_position,
    local_sidereal_time, mean_lilith, node_position, sidereal_time, sidereal_time_at, true_lilith,
};
use genitura_core::{
    Body, EphemerisError, EphemerisInfo, Error, GeographicLatitude, GeographicLongitude,
    JulianDate, LilithKind, Motion, Node, Observer, Tdb, Utc,
};
use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
use genitura_time::{AmbiguityPolicy, CivilDateTime, Moment, TimeZone};

fn moment_utc(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Moment {
    let civil = CivilDateTime::new(year, month, day, hour, minute, second).unwrap();
    Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).unwrap()
}

fn longitude_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

fn observer(latitude_deg: f64, longitude_deg: f64) -> Observer {
    let latitude = GeographicLatitude::from_degrees(latitude_deg).unwrap();
    let longitude = GeographicLongitude::from_degrees(longitude_deg).unwrap();
    Observer::new(latitude, longitude, 0.0).unwrap()
}

#[test]
fn moment_wrappers_for_sidereal_apparent_and_horizontal() {
    let engine = FixtureEphemeris::new(0);
    let moment = moment_utc(2000, 1, 1, 12, 0, 0);
    let epoch = Epoch::from_moment(&moment).unwrap();

    let sid = sidereal_time(&moment).unwrap();
    let sid_at = sidereal_time_at(moment.ut1(), moment.tt()).unwrap();
    assert_eq!(sid, sid_at);
    assert!(sid.gast_degrees().is_finite());
    assert!((0.0..360.0).contains(&sid.gast_degrees()));
    // Swiss Ephemeris `swe.sidtime` на том же UT1 = UTC + DUT1
    // (IERS EOP, DUT1 = +0.355097651 с на 2000-01-01 12:00 UTC):
    // GAST = 280.458_556_062_5…° (старое значение 280.457_072_444…° было
    // при UT1 = UTC и отличается на +5.34″).
    let swiss_gast = 280.458_556_062_519_5;
    let sid_gast_diff = longitude_difference_arcsec(sid.gast_degrees(), swiss_gast);
    eprintln!("sidereal_time(moment) vs Swiss GAST(UT1) diff={sid_gast_diff:.3}\"");
    assert!(sid_gast_diff < 0.1);

    let lst = local_sidereal_time(&moment, 151.209_3).unwrap();
    let expected_lst = sid.local_sidereal_degrees(151.209_3).unwrap();
    assert!((lst - expected_lst).abs() < 1e-12);
    let sydney_observer = observer(-33.868_8, 151.209_3);
    let sydney_armc = armc(&moment, &sydney_observer).unwrap();
    assert!((sydney_armc - expected_lst).abs() < 1e-12);

    let geo = apparent_position(&engine, &moment, None, Body::Sun).unwrap();
    let geo_at = apparent_position_at(&engine, epoch, None, Body::Sun).unwrap();
    assert_eq!(geo, geo_at);
    let expected_sun_lon = 280.368_919_675_343_25;
    let sun_diff = longitude_difference_arcsec(geo.longitude().degrees(), expected_sun_lon);
    eprintln!("apparent_position(moment) Sun vs Swiss diff={sun_diff:.4}\"");
    assert!(sun_diff < 0.25);

    let topo = apparent_position(&engine, &moment, Some(&observer(51.5, 0.0)), Body::Sun).unwrap();
    let topo_at =
        apparent_position_at(&engine, epoch, Some(&observer(51.5, 0.0)), Body::Sun).unwrap();
    assert_eq!(topo, topo_at);

    let horizontal =
        horizontal_position(&engine, &moment, &observer(51.5, 0.0), Body::Sun).unwrap();
    let horizontal_at =
        horizontal_position_at(&engine, epoch, &observer(51.5, 0.0), Body::Sun).unwrap();
    assert_eq!(horizontal, horizontal_at);
    assert!(horizontal.azimuth_deg().is_finite());
    assert!(horizontal.altitude_deg().is_finite());
    // Swiss azalt для 2000-01-01 12:00 UTC при фактическом UT1 = UTC + DUT1
    // (DUT1 = +0.355097651 с), Гринвич, 51.5° с.ш., 0 м:
    // азимут от севера по часовой = 179.217_124_428_6…°, высота =
    // 15.461_701_058_7…° (с UT1 = UTC было 179.215_712…°, 15.461_688…°).
    let horizontal_az_diff =
        longitude_difference_arcsec(horizontal.azimuth_deg(), 179.217_124_428_559_37);
    let horizontal_alt_diff = (horizontal.altitude_deg() - 15.461_701_058_729_1).abs() * 3600.0;
    eprintln!(
        "horizontal(moment) vs Swiss azalt(UT1): daz={horizontal_az_diff:.4}\" dalt={horizontal_alt_diff:.4}\""
    );
    assert!(horizontal_az_diff < 0.5);
    assert!(horizontal_alt_diff < 0.5);

    // WithWarnings и публичные геттеры событий проверяются ниже; здесь
    // фиксируем, что обёртки возвращают типизированные значения.
    let _: ApparentPosition = geo;
    let _: HorizontalPosition = horizontal;
}

// ===========================================================================
// Узлы и средняя Лилит
// ===========================================================================

/// Состояния Луны (геоцентрические, эклиптика J2000, AU и AU/сутки) из
/// Swiss Ephemeris на моменты `t0 − 0.01`, `t0`, `t0 + 0.01` суток для пяти
/// контрольных дат.
struct MoonStateCase {
    label: &'static str,
    moment: Moment,
    states: [[[f64; 3]; 2]; 3],
    mean_node_lon_deg: f64,
    true_node_lon_deg: f64,
    true_node_speed_deg_per_day: f64,
    lilith_lon_deg: f64,
    lilith_lat_deg: f64,
    lilith_speed_deg_per_day: f64,
    true_lilith_lon_deg: f64,
    true_lilith_lat_deg: f64,
    true_lilith_speed_deg_per_day: f64,
}

fn moon_cases() -> [MoonStateCase; 5] {
    [
        MoonStateCase {
            label: "2000-01-01",
            moment: moment_utc(2000, 1, 1, 0, 0, 0),
            states: [
                [
                    [
                        -0.002_126_341_642_035_998_5,
                        -0.001_612_601_353_541_600_5,
                        0.000_244_371_476_825_987_67,
                    ],
                    [
                        0.000_322_949_204_877_996_4,
                        -0.000_462_684_045_510_076_4,
                        -8.412_898_151_688_265e-7,
                    ],
                ],
                [
                    [
                        -0.002_123_107_184_474_338_5,
                        -0.001_617_224_497_911_882_5,
                        0.000_244_362_494_751_227_05,
                    ],
                    [
                        0.000_323_950_947_718_650_1,
                        -0.000_461_935_471_664_109_53,
                        -9.562_867_289_574_892e-7,
                    ],
                ],
                [
                    [
                        -0.002_119_862_718_171_040_6,
                        -0.001_621_840_146_905_360_3,
                        0.000_244_352_362_868_117_97,
                    ],
                    [
                        0.000_324_950_931_714_437_33,
                        -0.000_461_184_953_840_488_75,
                        -1.071_250_743_438_845_8e-6,
                    ],
                ],
            ],
            mean_node_lon_deg: 125.067_123_069_415_05,
            true_node_lon_deg: 123.978_795_999_259_15,
            true_node_speed_deg_per_day: -0.048_910_038_608_384_18,
            lilith_lon_deg: 263.408_669_511_639_3,
            lilith_lat_deg: 3.425_224_849_615_229,
            lilith_speed_deg_per_day: 0.111_325_159_047_631_75,
            true_lilith_lon_deg: 252.212_593_320_891,
            true_lilith_lat_deg: 4.120_454_221_324,
            true_lilith_speed_deg_per_day: 1.409_919_579_603,
        },
        MoonStateCase {
            label: "1990-06-15",
            moment: moment_utc(1990, 6, 15, 0, 0, 0),
            states: [
                [
                    [
                        0.002_382_708_455_959_521,
                        -0.000_928_074_515_548_03,
                        0.000_117_162_599_959_306,
                    ],
                    [
                        0.000_182_216_180_670_403_46,
                        0.000_560_532_673_401_921_2,
                        4.428_928_330_558_077e-5,
                    ],
                ],
                [
                    [
                        0.002_384_524_255_344_317_6,
                        -0.000_922_466_734_444_465_2,
                        0.000_117_605_180_446_115_65,
                    ],
                    [
                        0.000_180_929_986_787_957_26,
                        0.000_561_026_142_004_002,
                        4.422_597_676_765_314e-5,
                    ],
                ],
                [
                    [
                        0.002_386_327_185_709_607_6,
                        -0.000_916_854_032_209_787_6,
                        0.000_118_047_126_591_867_38,
                    ],
                    [
                        0.000_179_642_349_550_592_2,
                        0.000_561_516_814_943_422_5,
                        4.416_240_846_983_313e-5,
                    ],
                ],
            ],
            mean_node_lon_deg: 309.724_368_020_887_37,
            true_node_lon_deg: 308.111_400_803_565_3,
            true_node_speed_deg_per_day: 0.019_587_459_640_984_992,
            lilith_lon_deg: 234.895_347_260_696_78,
            lilith_lat_deg: -4.966_988_210_246_249_5,
            lilith_speed_deg_per_day: 0.111_964_850_065_993_48,
            true_lilith_lon_deg: 258.311_325_539_331,
            true_lilith_lat_deg: -3.947_605_790_117,
            true_lilith_speed_deg_per_day: 1.735_858_049_994,
        },
        MoonStateCase {
            label: "2024-01-01",
            moment: moment_utc(2024, 1, 1, 0, 0, 0),
            states: [
                [
                    [
                        -0.002_457_423_083_460_53,
                        0.001_117_858_106_714_497,
                        0.000_168_619_771_174_666_58,
                    ],
                    [
                        -0.000_237_692_136_456_315_96,
                        -0.000_505_255_154_820_566_3,
                        -3.415_707_480_850_255e-5,
                    ],
                ],
                [
                    [
                        -0.002_459_794_451_901_673,
                        0.001_112_803_086_995_901,
                        0.000_168_277_818_013_502_27,
                    ],
                    [
                        -0.000_236_569_372_161_792_92,
                        -0.000_505_751_709_597_008,
                        -3.423_417_277_560_321e-5,
                    ],
                ],
                [
                    [
                        -0.002_462_154_587_601_383_6,
                        0.001_107_743_113_115_098_2,
                        0.000_167_935_094_670_550_88,
                    ],
                    [
                        -0.000_235_445_569_414_152_5,
                        -0.000_506_245_933_264_987_3,
                        -3.431_110_947_137_182e-5,
                    ],
                ],
            ],
            mean_node_lon_deg: 20.876_904_558_385_75,
            true_node_lon_deg: 21.078_106_642_805_775,
            true_node_speed_deg_per_day: -0.100_897_831_373_595_86,
            lilith_lon_deg: 159.973_333_642_200_43,
            lilith_lat_deg: 3.374_323_274_965_676,
            lilith_speed_deg_per_day: 0.111_305_221_934_650_92,
            true_lilith_lon_deg: 163.962_833_780_883,
            true_lilith_lat_deg: 3.041_021_849_480,
            true_lilith_speed_deg_per_day: -0.606_985_454_072,
        },
        MoonStateCase {
            label: "1900-01-01",
            moment: moment_utc(1900, 1, 1, 0, 0, 0),
            states: [
                [
                    [
                        0.000_157_402_622_711_621_75,
                        -0.002_457_321_614_417_371_7,
                        4.653_327_016_483_173e-5,
                    ],
                    [
                        0.000_612_386_661_573_288,
                        6.655_913_618_625_422e-5,
                        5.484_278_399_260_216e-5,
                    ],
                ],
                [
                    [
                        0.000_163_526_044_264_573_17,
                        -0.002_456_648_768_415_852,
                        4.708_155_899_230_959e-5,
                    ],
                    [
                        0.000_612_294_009_373_213,
                        6.802_449_356_108_83e-5,
                        5.481_441_880_398_087e-5,
                    ],
                ],
                [
                    [
                        0.000_169_648_521_912_975_16,
                        -0.002_455_961_268_505_978_3,
                        4.762_956_249_853_701e-5,
                    ],
                    [
                        0.000_612_197_645_973_188,
                        6.948_989_773_563e-5,
                        5.478_570_952_742_294_5e-5,
                    ],
                ],
            ],
            mean_node_lon_deg: 259.161_307_112_582_1,
            true_node_lon_deg: 260.267_272_794_278_8,
            true_node_speed_deg_per_day: -0.015_560_583_942_846_226,
            lilith_lon_deg: 154.332_767_061_131_42,
            lilith_lat_deg: -4.974_908_936_752_167,
            lilith_speed_deg_per_day: 0.112_030_140_512_885_62,
            true_lilith_lon_deg: 136.768_570_702_642,
            true_lilith_lat_deg: -4.383_857_153_763,
            true_lilith_speed_deg_per_day: -2.287_502_598_460,
        },
        MoonStateCase {
            label: "2100-01-01",
            moment: moment_utc(2100, 1, 1, 0, 0, 0),
            states: [
                [
                    [
                        -0.002_267_402_552_601_919_5,
                        0.001_015_322_485_886_846,
                        4.766_678_263_600_212e-5,
                    ],
                    [
                        -0.000_241_937_165_065_429_52,
                        -0.000_557_333_366_659_597_3,
                        -5.252_330_208_638_253e-5,
                    ],
                ],
                [
                    [
                        -0.002_269_815_319_123_464,
                        0.001_009_746_247_293_974_7,
                        4.714_140_994_521_261e-5,
                    ],
                    [
                        -0.000_240_601_700_488_942_47,
                        -0.000_557_917_769_957_661_9,
                        -5.255_128_020_320_505e-5,
                    ],
                ],
                [
                    [
                        -0.002_272_214_723_383_325,
                        0.001_004_164_180_349_837_2,
                        4.661_575_915_927_202_6e-5,
                    ],
                    [
                        -0.000_239_264_717_296_562,
                        -0.000_558_499_035_005_390_6,
                        -5.257_892_084_899_694e-5,
                    ],
                ],
            ],
            mean_node_lon_deg: 350.937_646_216_674_07,
            true_node_lon_deg: 349.835_422_453_852_5,
            true_node_speed_deg_per_day: -0.024_288_597_652_757_56,
            lilith_lon_deg: 12.223_457_069_011_127,
            lilith_lat_deg: 1.872_255_248_401_289_3,
            lilith_speed_deg_per_day: 0.110_908_687_862_592_86,
            true_lilith_lon_deg: 3.664_406_448_740,
            true_lilith_lat_deg: 1.212_807_978_983,
            true_lilith_speed_deg_per_day: 3.174_437_527_042,
        },
    ]
}

struct MoonFixtureEphemeris {
    base_tdb: f64,
    info: EphemerisInfo,
    body_infos: Vec<BodyInfo>,
    states: [BarycentricState; 3],
}

impl MoonFixtureEphemeris {
    fn new(moment: &Moment, raw_states: &[[[f64; 3]; 2]; 3]) -> Self {
        let validity =
            ValidityWindow::new(moment.tdb(), moment.tdb()).expect("valid fixture window");
        let body_infos = vec![
            BodyInfo::new(
                Body::Moon,
                "SWISS_MOSEPH_TEST_FIXTURE",
                validity,
                Accuracy::unspecified(),
            )
            .expect("valid body info"),
        ];
        let info = EphemerisInfo::new(
            "swiss-test-fixture",
            "Swiss Ephemeris 2.10.03 Moshier numeric fixture",
            Some("2026-12-16"),
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("valid info");
        let states = [
            BarycentricState::new(raw_states[0][0], raw_states[0][1]).unwrap(),
            BarycentricState::new(raw_states[1][0], raw_states[1][1]).unwrap(),
            BarycentricState::new(raw_states[2][0], raw_states[2][1]).unwrap(),
        ];
        Self {
            base_tdb: moment.tdb().to_jd(),
            info,
            body_infos,
            states,
        }
    }

    fn interpolate(&self, time: JulianDate<Tdb>) -> BarycentricState {
        let dt = time.to_jd() - self.base_tdb;
        let step = 0.01;
        if dt <= -step {
            return self.states[0];
        }
        if dt >= step {
            return self.states[2];
        }
        if dt < 0.0 {
            let fraction = (dt + step) / step;
            return lerp_state(self.states[0], self.states[1], fraction);
        }
        let fraction = dt / step;
        lerp_state(self.states[1], self.states[2], fraction)
    }
}

fn lerp_state(a: BarycentricState, b: BarycentricState, t: f64) -> BarycentricState {
    let mut position = [0.0; 3];
    let mut velocity = [0.0; 3];
    for i in 0..3 {
        position[i] = a.position_au()[i] + (b.position_au()[i] - a.position_au()[i]) * t;
        velocity[i] = a.velocity_au_per_day()[i]
            + (b.velocity_au_per_day()[i] - a.velocity_au_per_day()[i]) * t;
    }
    BarycentricState::new(position, velocity).unwrap()
}

impl Ephemeris for MoonFixtureEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.body_infos.iter().find(|info| info.body() == body)
    }

    fn earth_state(&self, _time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        Err(EphemerisError::UnsupportedBody {
            body: Body::Moon,
            engine: self.info.engine().to_owned(),
        })
    }

    fn moon_geocentric_state(
        &self,
        time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        Ok(self.interpolate(time))
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        if body == Body::Moon {
            Ok(self.interpolate(time))
        } else {
            Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine().to_owned(),
            })
        }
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
        for (time_index, &time) in times.iter().enumerate() {
            for (body_index, &body) in bodies.iter().enumerate() {
                out[time_index * bodies.len() + body_index] = self.state(body, time)?;
            }
        }
        Ok(())
    }
}

#[test]
fn nodes_and_mean_lilith_match_swiss_oracle() {
    let mut max_mean_arcsec = 0.0_f64;
    let mut max_true_arcsec = 0.0_f64;
    let mut max_lilith_arcsec = 0.0_f64;
    let mut max_lilith_lat_arcsec = 0.0_f64;
    let mut max_true_speed_diff = 0.0_f64;
    for case in moon_cases() {
        let fixture = MoonFixtureEphemeris::new(&case.moment, &case.states);
        let mean_north = node_position(&fixture, &case.moment, Node::MeanNorth).unwrap();
        let mean_south = node_position(&fixture, &case.moment, Node::MeanSouth).unwrap();
        let true_north = node_position(&fixture, &case.moment, Node::TrueNorth).unwrap();
        let true_south = node_position(&fixture, &case.moment, Node::TrueSouth).unwrap();
        let lilith = mean_lilith(&case.moment).unwrap();

        let mean_diff =
            longitude_difference_arcsec(mean_north.longitude().degrees(), case.mean_node_lon_deg);
        max_mean_arcsec = max_mean_arcsec.max(mean_diff);
        // Средний узел в средней эклиптике + Δψ; ожидаемое отличие от Swiss
        // <1″ на всём диапазоне 1900–2100.
        assert!(
            mean_diff < 1.0,
            "{} mean node diff={mean_diff:.3}\"",
            case.label
        );
        assert_eq!(mean_north.latitude().degrees(), 0.0);
        let mean_speed = mean_north.longitude_speed_deg_per_day().unwrap();
        assert!(mean_speed.is_finite() && mean_speed < 0.0);
        assert_eq!(mean_north.motion(), Some(Motion::Retrograde));

        // Южный узел = северный + 180°, скорость и широта те же.
        assert!(
            longitude_difference_arcsec(
                mean_south.longitude().degrees(),
                mean_north.longitude().degrees() + 180.0
            ) < 1.0e-6
        );
        assert_eq!(mean_south.latitude(), mean_north.latitude());
        assert_eq!(mean_south.motion(), mean_north.motion());
        assert!((mean_south.longitude_speed_deg_per_day().unwrap() - mean_speed).abs() < 1.0e-12);

        let true_diff =
            longitude_difference_arcsec(true_north.longitude().degrees(), case.true_node_lon_deg);
        max_true_arcsec = max_true_arcsec.max(true_diff);
        // Оракул Swiss; фикстура состояния Луны тоже Swiss, поэтому проверяется
        // согласованность определения (оскулирующий узел + истинная эклиптика
        // даты). С реальной ELP2000-82B Octant отклонение от Swiss до
        // калибровки ~2–8″ (зафиксировано в отчёте M3-B).
        assert!(
            true_diff < 0.1,
            "{} true node diff={true_diff:.3}\"",
            case.label
        );
        assert_eq!(true_north.latitude().degrees(), 0.0);
        let true_speed = true_north.longitude_speed_deg_per_day().unwrap();
        let true_speed_diff = (true_speed - case.true_node_speed_deg_per_day).abs();
        max_true_speed_diff = max_true_speed_diff.max(true_speed_diff);
        assert!(
            true_speed_diff < 1.0e-3,
            "{} true node speed diff={true_speed_diff}",
            case.label
        );
        let expected_true_motion = if case.true_node_speed_deg_per_day < 0.0 {
            Motion::Retrograde
        } else {
            Motion::Direct
        };
        assert_eq!(true_north.motion(), Some(expected_true_motion));
        assert!(
            longitude_difference_arcsec(
                true_south.longitude().degrees(),
                true_north.longitude().degrees() + 180.0
            ) < 1.0e-6
        );
        assert_eq!(true_south.latitude(), true_north.latitude());
        assert_eq!(true_south.motion(), true_north.motion());
        assert!((true_south.longitude_speed_deg_per_day().unwrap() - true_speed).abs() < 1.0e-12);

        let lilith_diff =
            longitude_difference_arcsec(lilith.longitude().degrees(), case.lilith_lon_deg);
        max_lilith_arcsec = max_lilith_arcsec.max(lilith_diff);
        let lilith_lat_diff = (lilith.latitude().degrees() - case.lilith_lat_deg).abs() * 3600.0;
        max_lilith_lat_arcsec = max_lilith_lat_arcsec.max(lilith_lat_diff);
        // Средняя Лилит (проекция среднего апогея на среднюю орбиту + Δψ):
        // отклонение от Swiss <2″ по долготе и <0.1″ по широте.
        assert!(
            lilith_diff < 2.0,
            "{} mean lilith lon diff={lilith_diff:.3}\"",
            case.label
        );
        assert!(
            lilith_lat_diff < 0.1,
            "{} mean lilith lat diff={lilith_lat_diff:.3}\"",
            case.label
        );
        assert_eq!(lilith.motion(), Some(Motion::Direct));
        let lilith_speed = lilith.longitude_speed_deg_per_day().unwrap();
        assert!(
            (lilith_speed - case.lilith_speed_deg_per_day).abs() < 1.0e-4,
            "{} mean lilith speed diff={}",
            case.label,
            lilith_speed - case.lilith_speed_deg_per_day
        );
        eprintln!(
            "{}: mean dlon={mean_diff:.3}\" true dlon={true_diff:.3}\" true dspeed={true_speed_diff:.3e} lilith dlon={lilith_diff:.3}\" dlat={lilith_lat_diff:.3}\"",
            case.label
        );
    }
    eprintln!(
        "max deviations: mean={max_mean_arcsec:.3}\" true={max_true_arcsec:.3}\" lilith={max_lilith_arcsec:.3}\" lilith_lat={max_lilith_lat_arcsec:.3}\" true_speed={max_true_speed_diff:.3e}"
    );
}

#[test]
fn true_lilith_matches_swiss_oracle_and_differs_from_mean() {
    let mut max_lon_diff = 0.0_f64;
    let mut max_lat_diff = 0.0_f64;
    let mut max_speed_diff = 0.0_f64;
    let mut max_mean_true_diff = 0.0_f64;
    for case in moon_cases() {
        let fixture = MoonFixtureEphemeris::new(&case.moment, &case.states);
        let mean = mean_lilith(&case.moment).unwrap();
        let true_pos = true_lilith(&fixture, &case.moment).unwrap();
        let via_kind = lilith_position(&fixture, &case.moment, LilithKind::True).unwrap();
        assert_eq!(true_pos, via_kind);
        assert_eq!(
            lilith_position(&fixture, &case.moment, LilithKind::Mean).unwrap(),
            mean
        );

        let lon_diff =
            longitude_difference_arcsec(true_pos.longitude().degrees(), case.true_lilith_lon_deg);
        let lat_diff = (true_pos.latitude().degrees() - case.true_lilith_lat_deg).abs() * 3600.0;
        let speed = true_pos.longitude_speed_deg_per_day().unwrap();
        let speed_diff = (speed - case.true_lilith_speed_deg_per_day).abs();
        max_lon_diff = max_lon_diff.max(lon_diff);
        max_lat_diff = max_lat_diff.max(lat_diff);
        max_speed_diff = max_speed_diff.max(speed_diff);

        // Оракул Swiss OSCU_APOG на тех же состояниях Луны; наша матрица
        // J2000 → истинная эклиптика даты согласована с Swiss в пределах
        // долей угловой секунды.
        assert!(
            lon_diff < 0.5,
            "{} true lilith lon diff={lon_diff:.3}\"",
            case.label
        );
        assert!(
            lat_diff < 0.5,
            "{} true lilith lat diff={lat_diff:.3}\"",
            case.label
        );
        // Swiss скорость — собственный аналитический/сглаженный derivative;
        // наша — центральная разность 0.01 суток, поэтому допускаем
        // расхождение до 0.05°/сутки (знак/движение совпадают).
        assert!(
            speed_diff < 0.05,
            "{} true lilith speed diff={speed_diff}",
            case.label
        );
        let expected_motion = if case.true_lilith_speed_deg_per_day < 0.0 {
            Motion::Retrograde
        } else {
            Motion::Direct
        };
        assert_eq!(true_pos.motion(), Some(expected_motion));
        assert!(true_pos.longitude().degrees().is_finite());
        assert!((0.0..360.0).contains(&true_pos.longitude().degrees()));
        assert!(true_pos.latitude().degrees().is_finite());

        // Оскулирующая Лилит колеблется вокруг средней (а не равна ей).
        let mean_true_diff =
            longitude_difference_arcsec(true_pos.longitude().degrees(), mean.longitude().degrees())
                / 3600.0;
        max_mean_true_diff = max_mean_true_diff.max(mean_true_diff);
        assert!(
            mean_true_diff > 0.5,
            "{} mean/true Lilith diff unexpectedly small: {mean_true_diff:.3}°",
            case.label
        );
        eprintln!(
            "{}: true lilith dlon={lon_diff:.3}\" dlat={lat_diff:.3}\" dspeed={speed_diff:.4}°/d mean_true={mean_true_diff:.3}°",
            case.label
        );
    }
    // Амплитуда осцилляции оскулирующего апогея — единицы–десятки градусов.
    assert!(
        max_mean_true_diff > 5.0,
        "expected mean/true Lilith amplitude > 5°, got {max_mean_true_diff:.3}°"
    );
    eprintln!(
        "max true lilith deviations: lon={max_lon_diff:.3}\" lat={max_lat_diff:.3}\" speed={max_speed_diff:.4}°/d mean_true={max_mean_true_diff:.3}°"
    );
}

#[test]
fn true_lilith_invalid_moon_state_errors() {
    let case = moon_cases().into_iter().next().unwrap();
    // Нулевая позиция/скорость Луны — вырожденное состояние: ошибка
    // InvalidOutput, а не NaN/мусор.
    let zero_fixture = MoonFixtureEphemeris::new(
        &case.moment,
        &[
            [[0.0; 3], [0.0; 3]],
            [[0.0; 3], [0.0; 3]],
            [[0.0; 3], [0.0; 3]],
        ],
    );
    assert!(matches!(
        true_lilith(&zero_fixture, &case.moment),
        Err(Error::Ephemeris(EphemerisError::InvalidOutput {
            body: Body::Moon,
            ..
        }))
    ));
    // Средняя Лилит эфемериду не использует — работает и с вырожденным
    // состоянием.
    assert!(mean_lilith(&case.moment).is_ok());
}

#[test]
fn derived_position_invariants_and_errors() {
    // Средние/истинные точки — конечные значения с корректными диапазонами.
    let case = moon_cases().into_iter().next().unwrap();
    let fixture = MoonFixtureEphemeris::new(&case.moment, &case.states);
    for node in [
        Node::MeanNorth,
        Node::MeanSouth,
        Node::TrueNorth,
        Node::TrueSouth,
    ] {
        let position = node_position(&fixture, &case.moment, node).unwrap();
        let longitude = position.longitude().degrees();
        assert!(longitude.is_finite() && (0.0..360.0).contains(&longitude));
        assert!(!longitude.is_sign_negative() || longitude != 0.0);
        assert!(position.latitude().degrees().is_finite());
        assert!(position.longitude_speed_deg_per_day().unwrap().is_finite());
        assert!(position.motion().is_some());
    }
    let lilith = mean_lilith(&case.moment).unwrap();
    assert!(lilith.latitude().degrees().abs() <= 5.2);
    assert!(lilith.longitude_speed_deg_per_day().unwrap() > 0.0);

    // Конструктор DerivedPosition отклоняет несогласованный Motion и NaN.
    let lon = genitura_core::EclipticLongitude::from_degrees(-0.0).unwrap();
    let lat = genitura_core::EclipticLatitude::from_degrees(-0.0).unwrap();
    let zero = DerivedPosition::new(lon, lat, Some(-0.0), None).unwrap();
    assert_eq!(zero.longitude().degrees(), 0.0);
    assert!(zero.longitude().degrees().is_sign_positive());
    assert_eq!(zero.latitude().degrees(), 0.0);
    assert_eq!(zero.longitude_speed_deg_per_day(), Some(0.0));
    assert_eq!(zero.motion(), Some(Motion::Direct));
    assert!(DerivedPosition::new(lon, lat, Some(f64::NAN), None).is_err());
    assert!(DerivedPosition::new(lon, lat, Some(f64::INFINITY), None).is_err());
    assert_eq!(
        DerivedPosition::new(
            genitura_core::EclipticLongitude::from_degrees(1.0).unwrap(),
            genitura_core::EclipticLatitude::from_degrees(0.0).unwrap(),
            Some(-0.5),
            Some(Motion::Direct)
        )
        .unwrap_err(),
        Error::Input(genitura_core::InputError::InvalidValue {
            field: "derived_position.motion",
            message: "motion must match the sign of longitude speed",
        })
    );
}

// ===========================================================================
// Горизонтные события
// ===========================================================================

fn expected_event_times(events: &[HorizonEvent]) -> Vec<(HorizonEventKind, f64)> {
    events
        .iter()
        .map(|event| (event.kind(), event.utc().to_jd()))
        .collect()
}

#[test]
fn horizon_events_sun_and_moon_match_swiss_2000() {
    let engine = FixtureEphemeris::new(0);
    let greenwich = observer(51.5, 0.0);
    let start = JulianDate::<Utc>::from_jd(2_451_544.5).unwrap();
    let end = JulianDate::<Utc>::from_jd(2_451_545.5).unwrap();
    let options = HorizonOptions::default();

    // Swiss rise_trans, 2000-01-01 00:00..2000-01-02 00:00 UT, Гринвич.
    // Swiss `rise_trans` принимает и возвращает UT1; для перевода в UTC
    // вычитаем DUT1 (IERS EOP, +0.3551 с на 2000-01-01). Изменение DUT1 за
    // сутки <0.001 с, что пренебрежимо для допусков ниже.
    const DUT1_2000_01_01_DAYS: f64 = 0.355_097_651 / 86_400.0;
    let expected_sun = [
        (
            HorizonEventKind::LowerTransit,
            2_451_544.502_116_65 - DUT1_2000_01_01_DAYS,
        ),
        (
            HorizonEventKind::Rise,
            2_451_544.837_029_67 - DUT1_2000_01_01_DAYS,
        ),
        (
            HorizonEventKind::UpperTransit,
            2_451_545.002_282_35 - DUT1_2000_01_01_DAYS,
        ),
        (
            HorizonEventKind::Set,
            2_451_545.167_659_30 - DUT1_2000_01_01_DAYS,
        ),
    ];
    let expected_moon = [
        (
            HorizonEventKind::Rise,
            2_451_544.611_133_38 - DUT1_2000_01_01_DAYS,
        ),
        (
            HorizonEventKind::UpperTransit,
            2_451_544.833_987_38 - DUT1_2000_01_01_DAYS,
        ),
        (
            HorizonEventKind::Set,
            2_451_545.050_533_45 - DUT1_2000_01_01_DAYS,
        ),
        (
            HorizonEventKind::LowerTransit,
            2_451_545.349_194_87 - DUT1_2000_01_01_DAYS,
        ),
    ];

    let sun = horizon_events(&engine, &greenwich, Body::Sun, start, end, &options).unwrap();
    let moon = horizon_events(&engine, &greenwich, Body::Moon, start, end, &options).unwrap();
    assert!(sun.warnings.is_empty());
    assert!(moon.warnings.is_empty());

    let sun_events = expected_event_times(&sun.value);
    let moon_events = expected_event_times(&moon.value);
    assert_eq!(
        sun_events.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(),
        expected_sun
            .iter()
            .map(|(kind, _)| *kind)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        moon_events
            .iter()
            .map(|(kind, _)| *kind)
            .collect::<Vec<_>>(),
        expected_moon
            .iter()
            .map(|(kind, _)| *kind)
            .collect::<Vec<_>>()
    );

    let mut max_sun_transit_sec = 0.0_f64;
    let mut max_moon_transit_sec = 0.0_f64;
    for (actual, expected) in sun_events.iter().zip(&expected_sun) {
        let diff_sec = (actual.1 - expected.1).abs() * 86_400.0;
        eprintln!("Sun {:?}: diff={diff_sec:.3}s", actual.0);
        match actual.0 {
            HorizonEventKind::Rise | HorizonEventKind::Set => {
                // Отклонение ~24 с связано с конвенциональным порогом
                // −0.833_3° против эффективного −0.883° Swiss (рефракция +
                // фактический полудиаметр). Для линейной фикстуры добавляется
                // малая ошибка распространения.
                assert!(diff_sec < 45.0, "Sun {:?} diff={diff_sec}s", actual.0);
            }
            _ => {
                max_sun_transit_sec = max_sun_transit_sec.max(diff_sec);
                assert!(diff_sec < 2.0, "Sun transit diff={diff_sec}s");
            }
        }
    }
    for (actual, expected) in moon_events.iter().zip(&expected_moon) {
        let diff_sec = (actual.1 - expected.1).abs() * 86_400.0;
        eprintln!("Moon {:?}: diff={diff_sec:.3}s", actual.0);
        match actual.0 {
            HorizonEventKind::Rise | HorizonEventKind::Set => {
                assert!(diff_sec < 45.0, "Moon {:?} diff={diff_sec}s", actual.0);
            }
            _ => {
                max_moon_transit_sec = max_moon_transit_sec.max(diff_sec);
                assert!(diff_sec < 3.0, "Moon transit diff={diff_sec}s");
            }
        }
    }
    eprintln!(
        "max transit deviations: Sun={max_sun_transit_sec:.3}s Moon={max_moon_transit_sec:.3}s"
    );

    for result in [&sun, &moon] {
        let events = &result.value;
        for window in events.windows(2) {
            assert!(window[0].utc().to_jd() <= window[1].utc().to_jd());
        }
        for event in events {
            let jd = event.utc().to_jd();
            assert!(jd > start.to_jd() && jd <= end.to_jd());
        }
    }
}

#[test]
fn horizon_events_polar_day_and_night() {
    struct StaticSunEphemeris {
        info: EphemerisInfo,
        body_infos: Vec<BodyInfo>,
        sun: BarycentricState,
    }

    impl StaticSunEphemeris {
        fn new(sun_position_au: [f64; 3]) -> Self {
            let validity = ValidityWindow::new(
                JulianDate::from_jd(2_305_447.5).unwrap(),
                JulianDate::from_jd(2_598_007.5).unwrap(),
            )
            .unwrap();
            let body_infos = vec![
                BodyInfo::new(
                    Body::Sun,
                    "STATIC_SUN_TEST",
                    validity,
                    Accuracy::unspecified(),
                )
                .unwrap(),
            ];
            let info = EphemerisInfo::new(
                "static-sun",
                "static synthetic",
                None,
                "BarycentricEclipticJ2000",
                "TDB",
            )
            .unwrap();
            Self {
                info,
                body_infos,
                sun: BarycentricState::new(sun_position_au, [0.0; 3]).unwrap(),
            }
        }
    }

    impl Ephemeris for StaticSunEphemeris {
        fn info(&self) -> &EphemerisInfo {
            &self.info
        }
        fn body_info(&self, body: Body) -> Option<&BodyInfo> {
            self.body_infos.iter().find(|info| info.body() == body)
        }
        fn earth_state(&self, _time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
            Ok(BarycentricState::new([0.0; 3], [0.0; 3]).unwrap())
        }
        fn moon_geocentric_state(
            &self,
            _time: JulianDate<Tdb>,
        ) -> Result<BarycentricState, EphemerisError> {
            Err(EphemerisError::UnsupportedBody {
                body: Body::Moon,
                engine: self.info.engine().to_owned(),
            })
        }
        fn state(
            &self,
            body: Body,
            _time: JulianDate<Tdb>,
        ) -> Result<BarycentricState, EphemerisError> {
            if body == Body::Sun {
                Ok(self.sun)
            } else {
                Err(EphemerisError::UnsupportedBody {
                    body,
                    engine: self.info.engine().to_owned(),
                })
            }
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
            for slot in out.iter_mut() {
                *slot = self.state(
                    body,
                    times
                        .first()
                        .copied()
                        .unwrap_or_else(|| JulianDate::from_jd(2_451_545.0).unwrap()),
                )?;
            }
            if times.is_empty() {
                return Ok(());
            }
            let state = self.state(body, times[0])?;
            out.fill(state);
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
            for (time_index, &time) in times.iter().enumerate() {
                for (body_index, &body) in bodies.iter().enumerate() {
                    out[time_index * bodies.len() + body_index] = self.state(body, time)?;
                }
            }
            Ok(())
        }
    }

    let tromso = observer(69.649_2, 18.955_3);
    let options = HorizonOptions::default();

    // Июньское солнцестояние: полярный день (декларация Солнца +23.44°).
    let summer = StaticSunEphemeris::new([0.0, 1.0, 0.0]);
    let start = moment_utc(2024, 6, 21, 0, 0, 0).utc();
    let end = JulianDate::<Utc>::from_jd(start.to_jd() + 1.0).unwrap();
    let summer_events = horizon_events(&summer, &tromso, Body::Sun, start, end, &options).unwrap();
    assert!(
        summer_events
            .value
            .iter()
            .all(|event| !matches!(event.kind(), HorizonEventKind::Rise | HorizonEventKind::Set))
    );
    assert!(
        summer_events
            .value
            .iter()
            .any(|event| event.kind() == HorizonEventKind::UpperTransit)
    );
    assert!(
        summer_events
            .value
            .iter()
            .any(|event| event.kind() == HorizonEventKind::LowerTransit)
    );
    for event in &summer_events.value {
        let jd = event.utc().to_jd();
        assert!(jd > start.to_jd() && jd <= end.to_jd());
    }

    // Декабрьское солнцестояние: полярная ночь (склонение −23.44°).
    let winter = StaticSunEphemeris::new([0.0, -1.0, 0.0]);
    let start = moment_utc(2024, 12, 21, 0, 0, 0).utc();
    let end = JulianDate::<Utc>::from_jd(start.to_jd() + 1.0).unwrap();
    let winter_events = horizon_events(&winter, &tromso, Body::Sun, start, end, &options).unwrap();
    assert!(
        winter_events
            .value
            .iter()
            .all(|event| !matches!(event.kind(), HorizonEventKind::Rise | HorizonEventKind::Set))
    );
    assert!(
        winter_events
            .value
            .iter()
            .any(|event| event.kind() == HorizonEventKind::UpperTransit)
    );
    assert!(
        winter_events
            .value
            .iter()
            .any(|event| event.kind() == HorizonEventKind::LowerTransit)
    );
    for event in &winter_events.value {
        let jd = event.utc().to_jd();
        assert!(jd > start.to_jd() && jd <= end.to_jd());
    }
}

#[test]
fn horizon_options_threshold_and_interval_validation() {
    assert_eq!(HorizonOptions::new(), HorizonOptions::default());
    assert_eq!(HorizonOptions::new().explicit_altitude_degrees(), None);
    assert!(
        HorizonOptions::new()
            .horizon_altitude_degrees(f64::NAN)
            .is_err()
    );
    assert!(
        HorizonOptions::new()
            .horizon_altitude_degrees(f64::INFINITY)
            .is_err()
    );
    assert!(
        HorizonOptions::new()
            .horizon_altitude_degrees(90.1)
            .is_err()
    );
    assert!(
        HorizonOptions::new()
            .horizon_altitude_degrees(-90.1)
            .is_err()
    );
    let explicit = HorizonOptions::new()
        .horizon_altitude_degrees(-0.0)
        .unwrap();
    assert_eq!(explicit.explicit_altitude_degrees(), Some(0.0));
    assert!(
        explicit
            .explicit_altitude_degrees()
            .unwrap()
            .is_sign_positive()
    );

    let engine = FixtureEphemeris::new(0);
    let greenwich = observer(51.5, 0.0);
    let start = JulianDate::<Utc>::from_jd(2_451_544.5).unwrap();
    let same = horizon_events(
        &engine,
        &greenwich,
        Body::Sun,
        start,
        start,
        &HorizonOptions::default(),
    );
    assert!(matches!(same, Err(Error::Input(_))));

    let reversed = horizon_events(
        &engine,
        &greenwich,
        Body::Sun,
        JulianDate::<Utc>::from_jd(2_451_545.5).unwrap(),
        start,
        &HorizonOptions::default(),
    );
    assert!(matches!(reversed, Err(Error::Input(_))));

    let too_long_end = JulianDate::<Utc>::from_jd(start.to_jd() + 366.5).unwrap();
    let too_long = horizon_events(
        &engine,
        &greenwich,
        Body::Sun,
        start,
        too_long_end,
        &HorizonOptions::default(),
    );
    assert!(matches!(too_long, Err(Error::Input(_))));
}

#[test]
fn horizon_events_explicit_threshold_and_start_exclusion() {
    let engine = FixtureEphemeris::new(0);
    let greenwich = observer(51.5, 0.0);
    let start = JulianDate::<Utc>::from_jd(2_451_544.5).unwrap();
    let end = JulianDate::<Utc>::from_jd(2_451_545.5).unwrap();

    let default_result = horizon_events(
        &engine,
        &greenwich,
        Body::Sun,
        start,
        end,
        &HorizonOptions::default(),
    )
    .unwrap();
    let explicit_options = HorizonOptions::new().horizon_altitude_degrees(0.0).unwrap();
    let explicit_result = horizon_events(
        &engine,
        &greenwich,
        Body::Sun,
        start,
        end,
        &explicit_options,
    )
    .unwrap();

    let default_rise = default_result
        .value
        .iter()
        .find(|event| event.kind() == HorizonEventKind::Rise)
        .unwrap()
        .utc()
        .to_jd();
    let default_set = default_result
        .value
        .iter()
        .find(|event| event.kind() == HorizonEventKind::Set)
        .unwrap()
        .utc()
        .to_jd();
    let explicit_rise = explicit_result
        .value
        .iter()
        .find(|event| event.kind() == HorizonEventKind::Rise)
        .unwrap()
        .utc()
        .to_jd();
    let explicit_set = explicit_result
        .value
        .iter()
        .find(|event| event.kind() == HorizonEventKind::Set)
        .unwrap()
        .utc()
        .to_jd();
    // Явный порог 0° без рефракции/полудиаметра: восход позже, закат раньше.
    assert!(explicit_rise > default_rise);
    assert!(explicit_set < default_set);
    assert!((explicit_rise - default_rise) * 86_400.0 > 60.0);
    assert!((default_set - explicit_set) * 86_400.0 > 60.0);

    // Полуинтервал (start, end]: начинаем сразу после восхода — события
    // восхода в результате быть не должно, а все события строго позже start.
    let after_rise = JulianDate::<Utc>::from_jd(default_rise + 1.0e-5).unwrap();
    let late_end = JulianDate::<Utc>::from_jd(default_rise + 0.5).unwrap();
    let after = horizon_events(
        &engine,
        &greenwich,
        Body::Sun,
        after_rise,
        late_end,
        &HorizonOptions::default(),
    )
    .unwrap();
    assert!(
        after
            .value
            .iter()
            .all(|event| event.kind() != HorizonEventKind::Rise)
    );
    for event in &after.value {
        let jd = event.utc().to_jd();
        assert!(jd > after_rise.to_jd() && jd <= late_end.to_jd());
    }

    // Публичная структура WithWarnings и геттеры HorizonEvent.
    let WithWarnings { value, warnings } = after;
    assert!(warnings.is_empty());
    for event in value {
        let copy = event;
        assert_eq!(copy.kind(), event.kind());
        assert_eq!(copy.utc(), event.utc());
    }
}

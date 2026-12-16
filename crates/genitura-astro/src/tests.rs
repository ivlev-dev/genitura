// ===========================================================================
// Тестовые фикстуры с provenance:
// * Swiss Ephemeris 2.10.03 (pyswisseph, Moshier fallback), 2026-12-16:
//   геометрические геоцентрические состояния в эклиптике J2000
//   (`SEFLG_XYZ|SEFLG_J2000|SEFLG_TRUEPOS|SEFLG_NOABERR|SEFLG_NONUT|SEFLG_SPEED`)
//   и видимые тропические положения даты (`swe.calc_ut`, `FLG_SWIEPH|FLG_SPEED`).
// * ERFA 2.0.1.5 (pyerfa): матрицы frame bias+прецессии, прецессии–нутации
//   (P03 + IAU 2000B), GMST/GAST, наклонность, нутация.
// Числа ниже — компактные числовые ожидания для тестов, а не таблицы
// эфемерид; исходные данные и скрипты в репозиторий не включены.
// ===========================================================================

use genitura_core::{
    Body, EclipticLatitude, EclipticLongitude, EphemerisError, EphemerisInfo, GeographicLatitude,
    GeographicLongitude, JulianDate, Motion, Observer, Tdb, Tt, Ut1,
};
use genitura_ephemeris::{Accuracy, BarycentricState, BodyInfo, Ephemeris, ValidityWindow};
use genitura_kernels::{Kernels, Tier};

use crate::apparent::{
    SolarSystemEphemeris, apparent_position_geocentric, apparent_position_topocentric,
    apparent_positions_at, apparent_positions_at_into, apparent_positions_at_with_kernels,
};
use crate::epoch::Epoch;
use crate::frames::{cartesian_to_spherical_degrees, ecliptic_j2000_to_ecliptic_of_date_matrix};
use crate::horizontal::horizontal_position_at;
use crate::math::{ARCSEC_TO_RAD, RAD_TO_DEG, dot_product, vector_length};
use crate::nutation::nutation_iau2000b;
use crate::precession::{
    bias_precession_matrix, mean_obliquity_iau2006, precession_nutation_matrices,
    precession_nutation_matrix, true_obliquity_iau2006,
};
use crate::sidereal::{gast_iau2006, gmst_iau2006, sidereal_time_at};
use crate::topocentric::{earth_from_emb, emb_from_earth};

#[derive(Clone, Copy, Debug)]
pub(crate) struct OracleDate {
    pub(crate) label: &'static str,
    pub(crate) jd_ut1: f64,
    pub(crate) delta_t_seconds: f64,
    pub(crate) jd_tt: f64,
    pub(crate) dpsi_arcsec: f64,
    pub(crate) deps_arcsec: f64,
    pub(crate) eps_mean_deg: f64,
    pub(crate) eps_true_deg: f64,
    pub(crate) gmst_deg: f64,
    pub(crate) gast_erfa_deg: f64,
    pub(crate) gast_simple_deg: f64,
    pub(crate) bias_precession: [[f64; 3]; 3],
    pub(crate) precession_nutation: [[f64; 3]; 3],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PipelineBody {
    pub(crate) body: Body,
    pub(crate) geo_position_au: [f64; 3],
    pub(crate) geo_velocity_au_per_day: [f64; 3],
    pub(crate) expected_longitude_deg: f64,
    pub(crate) expected_latitude_deg: f64,
    pub(crate) expected_distance_au: f64,
    pub(crate) expected_speed_deg_per_day: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PipelineCase {
    pub(crate) label: &'static str,
    pub(crate) jd_ut1: f64,
    pub(crate) delta_t_seconds: f64,
    pub(crate) earth_velocity_au_per_day: [f64; 3],
    pub(crate) bodies: [PipelineBody; 5],
}

fn tdb(jd: f64) -> JulianDate<Tdb> {
    JulianDate::from_jd(jd).expect("finite TDB")
}

fn jd_tt(jd: f64) -> JulianDate<Tt> {
    JulianDate::from_jd(jd).expect("finite TT")
}

fn jd_ut1(jd: f64) -> JulianDate<Ut1> {
    JulianDate::from_jd(jd).expect("finite UT1")
}

fn angular_separation_deg(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    let v1 = [
        lat1.to_radians().cos() * lon1.to_radians().cos(),
        lat1.to_radians().cos() * lon1.to_radians().sin(),
        lat1.to_radians().sin(),
    ];
    let v2 = [
        lat2.to_radians().cos() * lon2.to_radians().cos(),
        lat2.to_radians().cos() * lon2.to_radians().sin(),
        lat2.to_radians().sin(),
    ];
    let dot = dot_product(v1, v2).unwrap().clamp(-1.0, 1.0);
    dot.acos() * RAD_TO_DEG
}

fn longitude_difference_arcsec(actual_deg: f64, expected_deg: f64) -> f64 {
    let diff = (actual_deg - expected_deg + 180.0).rem_euclid(360.0) - 180.0;
    diff.abs() * 3600.0
}

fn assert_matrix_close(actual: [[f64; 3]; 3], expected: [[f64; 3]; 3], tol: f64, label: &str) {
    for i in 0..3 {
        for j in 0..3 {
            assert!(
                (actual[i][j] - expected[i][j]).abs() <= tol,
                "{label} matrix[{i}][{j}]: actual={} expected={}",
                actual[i][j],
                expected[i][j]
            );
        }
    }
}

// ===== oracle dates =====
pub(crate) const ORACLE_DATES: [OracleDate; 6] = [
    OracleDate {
        label: "D2000",
        jd_ut1: 2451545.0,
        delta_t_seconds: 63.82891493222457,
        jd_tt: 2451545.0007387605,
        dpsi_arcsec: -13.931658647127442,
        deps_arcsec: -5.769432255226878,
        eps_mean_deg: 23.4392794441813,
        eps_true_deg: 23.437676824110405,
        gmst_deg: 280.4606224303973,
        gast_erfa_deg: 280.4570723603848,
        gast_simple_deg: 280.45707181844347,
        bias_precession: [
            [
                0.9999999999999941,
                -7.123595429787246e-08,
                8.036561033490089e-08,
            ],
            [
                7.12359516410306e-08,
                0.9999999999999969,
                3.3059440018856634e-08,
            ],
            [
                -8.03656126899214e-08,
                -3.305943435671921e-08,
                0.9999999999999962,
            ],
        ],
        precession_nutation: [
            [
                0.9999999977212489,
                6.189788069589124e-05,
                2.694725323140755e-05,
            ],
            [
                -6.189863530392477e-05,
                0.9999999976921894,
                2.8003218882965975e-05,
            ],
            [
                -2.694551982931687e-05,
                -2.800488681742319e-05,
                0.9999999992448326,
            ],
        ],
    },
    OracleDate {
        label: "D1900",
        jd_ut1: 2415020.5,
        delta_t_seconds: -1.9907640925827463,
        jd_tt: 2415020.4999769586,
        dpsi_arcsec: 17.433229833515878,
        deps_arcsec: -2.2901901006240224,
        eps_mean_deg: 23.452288872478842,
        eps_true_deg: 23.451652708562005,
        gmst_deg: 100.18385562463901,
        gast_erfa_deg: 100.18829755631182,
        gast_simple_deg: 100.18829817440368,
        bias_precession: [
            [
                0.9997029547121613,
                0.022351048368757377,
                0.009717663124009466,
            ],
            [
                -0.022351047647360366,
                0.9997501782222771,
                -0.00010869034334509697,
            ],
            [
                -0.009717664783253836,
                -0.0001085418941150218,
                0.9999527764898789,
            ],
        ],
        precession_nutation: [
            [
                0.9997050110439993,
                0.02227353456332788,
                0.009684035913473988,
            ],
            [
                -0.022273641374412297,
                0.9997519069863297,
                -9.683553679806778e-05,
            ],
            [
                -0.009683790241495554,
                -0.00011889177160956388,
                0.9999531039360323,
            ],
        ],
    },
    OracleDate {
        label: "D1600",
        jd_ut1: 2305447.5,
        delta_t_seconds: 88.80658182758718,
        jd_tt: 2305447.501027854,
        dpsi_arcsec: 15.10768981569075,
        deps_arcsec: 4.206223828824962,
        eps_mean_deg: 23.491282951487957,
        eps_true_deg: 23.492451346995963,
        gmst_deg: 99.8510153637178,
        gast_erfa_deg: 99.85486217606906,
        gast_simple_deg: 99.85486410058013,
        bias_precession: [
            [
                0.9952570786795867,
                0.08919074076337877,
                0.038837599053683294,
            ],
            [
                -0.08919076898640976,
                0.9960130497264319,
                -0.001735368048865038,
            ],
            [
                -0.03883753423928686,
                -0.0017368179904365122,
                0.9992440289526279,
            ],
        ],
        precession_nutation: [
            [0.9952642011796989, 0.08912388532464428, 0.03880854177594433],
            [
                -0.08912312220666004,
                0.9960190739129429,
                -0.0017531371138896357,
            ],
            [
                -0.03881029423068451,
                -0.0017139038021459774,
                0.9992451268810294,
            ],
        ],
    },
    OracleDate {
        label: "D2026",
        jd_ut1: 2461206.75,
        delta_t_seconds: 68.84745358150809,
        jd_tt: 2461206.7507968456,
        dpsi_arcsec: 7.301394476907324,
        deps_arcsec: 7.500040262700984,
        eps_mean_deg: 23.43583793327364,
        eps_true_deg: 23.43792127779106,
        gmst_deg: 353.53907043085536,
        gast_erfa_deg: 353.5409308712352,
        gast_simple_deg: 353.54093125527083,
        bias_precession: [
            [
                0.9999792014656939,
                -0.005915367275436547,
                -0.0025700323013615077,
            ],
            [
                0.005915367445261096,
                0.9999825040325487,
                -7.535342987974314e-06,
            ],
            [
                0.0025700319104813344,
                -7.667499144825562e-06,
                0.9999966974331407,
            ],
        ],
        precession_nutation: [
            [
                0.9999789725372344,
                -0.005947844620330285,
                -0.0025841106302625936,
            ],
            [
                0.005947750825504382,
                0.9999823110064823,
                -4.3980141043564736e-05,
            ],
            [
                0.0025843265069917126,
                2.8609570118520722e-05,
                0.9999966602134218,
            ],
        ],
    },
    OracleDate {
        label: "D2100",
        jd_ut1: 2488069.5,
        delta_t_seconds: 93.18204620799999,
        jd_tt: 2488069.5010784958,
        dpsi_arcsec: 3.2898109545799477,
        deps_arcsec: 8.563867740058146,
        eps_mean_deg: 23.426269913994723,
        eps_true_deg: 23.428648766144736,
        gmst_deg: 100.73816228451201,
        gast_erfa_deg: 100.73900030634779,
        gast_simple_deg: 100.73900078049898,
        bias_precession: [
            [
                0.9997026918892663,
                -0.02236467875167788,
                -0.009713339986279629,
            ],
            [
                0.02236468011719646,
                0.9997498733745502,
                -0.00010849343792090904,
            ],
            [
                0.009713336842212782,
                -0.00010877455972091443,
                0.9999528185146962,
            ],
        ],
        precession_nutation: [
            [
                0.9997023028676669,
                -0.022379309177565695,
                -0.00971967910059984,
            ],
            [
                0.02237890697373776,
                0.9997495496257521,
                -0.0001501524777444141,
            ],
            [
                0.009720605112054742,
                -6.740801662452611e-05,
                0.9999527515299984,
            ],
        ],
    },
    OracleDate {
        label: "D2400",
        jd_ut1: 2597641.5,
        delta_t_seconds: 519.5774158493434,
        jd_tt: 2597641.5060136276,
        dpsi_arcsec: 13.924753084075869,
        deps_arcsec: 5.281393245557092,
        eps_mean_deg: 23.387274580965208,
        eps_true_deg: 23.38874163464453,
        gmst_deg: 100.09694717555493,
        gast_erfa_deg: 100.10049503025087,
        gast_simple_deg: 100.10049734026734,
        bias_precession: [
            [
                0.9952404502114763,
                -0.08940527179129996,
                -0.03877039642280774,
            ],
            [
                0.0894052462871087,
                0.9959938160117737,
                -0.001737930564388257,
            ],
            [
                0.03877045523590503,
                -0.0017366180434919554,
                0.9992466341992711,
            ],
        ],
        precession_nutation: [
            [
                0.9952338692037033,
                -0.08946693956598925,
                -0.038797065797836996,
            ],
            [
                0.08946592049134433,
                0.9959883185056058,
                -0.0017659193109544336,
            ],
            [
                0.038799415723210585,
                -0.0017135124954240077,
                0.999245550009839,
            ],
        ],
    },
];

// ===== pipeline fixture =====
pub(crate) const PIPELINE_CASES: [PipelineCase; 3] = [
    PipelineCase {
        label: "2000",
        jd_ut1: 2451545.0,
        delta_t_seconds: 63.82891493222457,
        earth_velocity_au_per_day: [
            -0.017207553486981837,
            -0.0031589889125445535,
            1.1169965421652901e-07,
        ],
        bodies: [
            PipelineBody {
                body: Body::Sun,
                geo_position_au: [
                    0.17714785734073013,
                    -0.9672393156253218,
                    3.9866333832549795e-06,
                ],
                geo_velocity_au_per_day: [
                    0.017207553486981837,
                    0.0031589889125445535,
                    -1.1169965421652901e-07,
                ],
                expected_longitude_deg: 280.36891967534325,
                expected_latitude_deg: 0.00023232651435007193,
                expected_distance_au: 0.9833276448202024,
                expected_speed_deg_per_day: 1.0194320944202486,
            },
            PipelineBody {
                body: Body::Moon,
                geo_position_au: [
                    -0.0019489973150003488,
                    -0.001838430453035168,
                    0.00024245537761174673,
                ],
                geo_velocity_au_per_day: [
                    0.00037173281863418545,
                    -0.00042210963191469325,
                    -6.655085127365253e-06,
                ],
                expected_longitude_deg: 223.3237754384098,
                expected_latitude_deg: 5.170815468995209,
                expected_distance_au: 0.002689977241670801,
                expected_speed_deg_per_day: 12.021182719928827,
            },
            PipelineBody {
                body: Body::Venus,
                geo_position_au: [
                    -0.5411537357250914,
                    -0.9999089086630848,
                    0.04101789504039926,
                ],
                geo_velocity_au_per_day: [
                    0.018006063650114684,
                    -0.01713617984912132,
                    -0.0003235788257105966,
                ],
                expected_longitude_deg: 241.5657983261686,
                expected_latitude_deg: 2.0663479908647866,
                expected_distance_au: 1.1375793793412237,
                expected_speed_deg_per_day: 1.2090397277421991,
            },
            PipelineBody {
                body: Body::Mars,
                geo_position_au: [1.5678640130497292, -0.980643842667668, -0.03446359454421726],
                geo_velocity_au_per_day: [
                    0.017878936768974056,
                    0.01834622632903897,
                    0.0003015454494799392,
                ],
                expected_longitude_deg: 327.9633133185202,
                expected_latitude_deg: -1.0677829482741734,
                expected_distance_au: 1.8496874333073436,
                expected_speed_deg_per_day: 0.7756727778542343,
            },
            PipelineBody {
                body: Body::Jupiter,
                geo_position_au: [4.178329127190281, 1.9713401849574315, -0.10178014894614683],
                geo_velocity_au_per_day: [
                    0.012639260445385794,
                    0.009602206970184103,
                    7.546948120123644e-05,
                ],
                expected_longitude_deg: 25.253030309419174,
                expected_latitude_deg: -1.2621728355205948,
                expected_distance_au: 4.621181337617529,
                expected_speed_deg_per_day: 0.040761314567781655,
            },
        ],
    },
    PipelineCase {
        label: "2016",
        jd_ut1: 2457496.0,
        delta_t_seconds: 68.25054092540154,
        earth_velocity_au_per_day: [
            0.007715082489705701,
            -0.015293508565211902,
            -8.20775586099028e-08,
        ],
        bodies: [
            PipelineBody {
                body: Body::Sun,
                geo_position_au: [
                    0.8890488024797017,
                    0.466433831173472,
                    -2.2311138821323794e-05,
                ],
                geo_velocity_au_per_day: [
                    -0.007715082489705701,
                    0.015293508565211902,
                    8.20775586099028e-08,
                ],
                expected_longitude_deg: 27.90433050740561,
                expected_latitude_deg: -0.0001198370565974421,
                expected_distance_au: 1.0039762410294086,
                expected_speed_deg_per_day: 0.9774384583092081,
            },
            PipelineBody {
                body: Body::Moon,
                geo_position_au: [
                    -0.0024450447626571076,
                    0.0010803923633460747,
                    -6.320903665136063e-05,
                ],
                geo_velocity_au_per_day: [
                    -0.0002486334260991298,
                    -0.0005069648491872875,
                    4.918664271206147e-05,
                ],
                expected_longitude_deg: 156.38709224145617,
                expected_latitude_deg: -1.3539159819000763,
                expected_distance_au: 0.002674056504201126,
                expected_speed_deg_per_day: 12.093291677931424,
            },
            PipelineBody {
                body: Body::Venus,
                geo_position_au: [
                    1.6126207608066807,
                    0.41250572451952455,
                    -0.042516323151362265,
                ],
                geo_velocity_au_per_day: [
                    -0.006302374992190487,
                    0.035371685759414406,
                    0.00019385421675747623,
                ],
                expected_longitude_deg: 14.563211754611826,
                expected_latitude_deg: -1.4625262494397044,
                expected_distance_au: 1.6650259484383985,
                expected_speed_deg_per_day: 1.233314406852267,
            },
            PipelineBody {
                body: Body::Mars,
                geo_position_au: [
                    -0.24112651659919737,
                    -0.6176336020521326,
                    0.0049978803152200746,
                ],
                geo_velocity_au_per_day: [
                    0.002496392957243735,
                    0.0063924403690965425,
                    -0.0004370721442089361,
                ],
                expected_longitude_deg: 248.90067293269064,
                expected_latitude_deg: 0.429966477620166,
                expected_distance_au: 0.6630347005458086,
                expected_speed_deg_per_day: 0.00011729049538241816,
            },
            PipelineBody {
                body: Body::Jupiter,
                geo_position_au: [-4.478741120909696, 1.3043427837425188, 0.11660954233658824],
                geo_velocity_au_per_day: [
                    -0.00897012760658291,
                    0.008187252748345421,
                    5.766897316266233e-05,
                ],
                expected_longitude_deg: 163.99122393348136,
                expected_latitude_deg: 1.4324448519616229,
                expected_distance_au: 4.6662861263801485,
                expected_speed_deg_per_day: -0.06580378388060462,
            },
        ],
    },
    PipelineCase {
        label: "2026",
        jd_ut1: 2461206.75,
        delta_t_seconds: 68.84745358150809,
        earth_velocity_au_per_day: [
            0.01683261210951426,
            -0.0019208322686697316,
            2.704241859174438e-07,
        ],
        bodies: [
            PipelineBody {
                body: Body::Sun,
                geo_position_au: [
                    0.10956407459921434,
                    1.0098034626226062,
                    -5.8631694668490504e-05,
                ],
                geo_velocity_au_per_day: [
                    -0.01683261210951426,
                    0.0019208322686697316,
                    -2.704241859174438e-07,
                ],
                expected_longitude_deg: 84.17356339436002,
                expected_latitude_deg: 0.0001449988120757008,
                expected_distance_au: 1.0157299459034685,
                expected_speed_deg_per_day: 0.9557526255947084,
            },
            PipelineBody {
                body: Body::Moon,
                geo_position_au: [
                    0.00018038730108241554,
                    0.002373640176403049,
                    0.0001919431197094796,
                ],
                geo_velocity_au_per_day: [
                    -0.000633590228121469,
                    5.35980719477925e-05,
                    -2.2154683793915342e-05,
                ],
                expected_longitude_deg: 86.02545357940342,
                expected_latitude_deg: 4.613357077279788,
                expected_distance_au: 0.002388219263308809,
                expected_speed_deg_per_day: 15.303933447777773,
            },
            PipelineBody {
                body: Body::Venus,
                geo_position_au: [-0.6090140401681822, 0.9848499891816109, 0.04105994604624842],
                geo_velocity_au_per_day: [
                    -0.01625160948807449,
                    -0.018382641335331514,
                    -0.0003127509012924104,
                ],
                expected_longitude_deg: 122.09577987873551,
                expected_latitude_deg: 2.033606494467542,
                expected_distance_au: 1.1587864638188985,
                expected_speed_deg_per_day: 1.1624926677510599,
            },
            PipelineBody {
                body: Body::Mars,
                geo_position_au: [
                    1.3859288856447491,
                    1.6437953519039459,
                    -0.018069947359003545,
                ],
                geo_velocity_au_per_day: [
                    -0.022521894942700592,
                    0.015649211698300216,
                    0.0004269443555470755,
                ],
                expected_longitude_deg: 50.22738379665461,
                expected_latitude_deg: -0.4788237215276108,
                expected_distance_au: 2.1500753801913146,
                expected_speed_deg_per_day: 0.7277788299095855,
            },
            PipelineBody {
                body: Body::Jupiter,
                geo_position_au: [-2.7205402930986025, 5.456083331218299, 0.044793572529016196],
                geo_velocity_au_per_day: [
                    -0.02329179679393961,
                    -0.001782074753649291,
                    0.00015962401099624198,
                ],
                expected_longitude_deg: 116.86641319914345,
                expected_latitude_deg: 0.4238593113193133,
                expected_distance_au: 6.096915294996212,
                expected_speed_deg_per_day: 0.20342494565562447,
            },
        ],
    },
];

// topocentric expected 2000-01-01 12:00 UT Greenwich 51.5,0,0
// Sun topo lon=280.368811427077 lat=-0.002153330076 dist=0.983316167351 speed=1.009700519319
// Moon topo lon=223.084836011722 lat=4.308890582044 dist=0.002682748193 speed=10.066612877893
// Venus topo lon=241.565369208888 lat=2.064301029522 dist=1.137570725882 speed=1.202214231171

#[test]
fn oracle_nutation_obliquity_sidereal_and_matrices() {
    for case in ORACLE_DATES {
        assert!(
            (case.jd_tt - (case.jd_ut1 + case.delta_t_seconds / 86_400.0)).abs() < 1.0e-9,
            "{} inconsistent oracle date",
            case.label
        );
        let tt = jd_tt(case.jd_tt);
        let ut1 = jd_ut1(case.jd_ut1);
        let nutation = nutation_iau2000b(tt).unwrap();
        assert!(
            (nutation.delta_psi_arcsec() - case.dpsi_arcsec).abs() < 0.001,
            "{} dpsi: actual={} expected={}",
            case.label,
            nutation.delta_psi_arcsec(),
            case.dpsi_arcsec
        );
        assert!(
            (nutation.delta_eps_arcsec() - case.deps_arcsec).abs() < 0.001,
            "{} deps: actual={} expected={}",
            case.label,
            nutation.delta_eps_arcsec(),
            case.deps_arcsec
        );

        let eps_mean = mean_obliquity_iau2006(tt).unwrap() / ARCSEC_TO_RAD;
        let expected_mean = case.eps_mean_deg * 3600.0;
        assert!(
            (eps_mean - expected_mean).abs() < 0.001,
            "{} eps_mean: actual={eps_mean}\" expected={expected_mean}\"",
            case.label
        );
        let eps_true = true_obliquity_iau2006(tt).unwrap() / ARCSEC_TO_RAD;
        let expected_true = case.eps_true_deg * 3600.0;
        assert!(
            (eps_true - expected_true).abs() < 0.001,
            "{} eps_true: actual={eps_true}\" expected={expected_true}\"",
            case.label
        );

        let gmst = gmst_iau2006(ut1, tt).unwrap() * RAD_TO_DEG;
        let gmst_diff = longitude_difference_arcsec(gmst, case.gmst_deg);
        assert!(gmst_diff < 0.001, "{} gmst diff={gmst_diff}\"", case.label);

        let gast = gast_iau2006(ut1, tt).unwrap() * RAD_TO_DEG;
        let gast_simple_diff = longitude_difference_arcsec(gast, case.gast_simple_deg);
        assert!(
            gast_simple_diff < 0.001,
            "{} gast(simple formula) diff={gast_simple_diff}\"",
            case.label
        );
        let gast_erfa_diff = longitude_difference_arcsec(gast, case.gast_erfa_deg);
        assert!(
            gast_erfa_diff < 0.1,
            "{} gast vs ERFA gst06a diff={gast_erfa_diff}\"",
            case.label
        );
        let sid = sidereal_time_at(ut1, tt).unwrap();
        assert!(longitude_difference_arcsec(sid.gast_degrees(), case.gast_simple_deg) < 0.001);

        let bp = bias_precession_matrix(tt).unwrap().rows();
        assert_matrix_close(bp, case.bias_precession, 1.0e-11, case.label);
        let pn = precession_nutation_matrix(tt).unwrap().rows();
        assert_matrix_close(pn, case.precession_nutation, 1.0e-11, case.label);

        // Матрицы ортогональны с точностью double.
        let product = precession_nutation_matrix(tt)
            .unwrap()
            .mul_mat(precession_nutation_matrix(tt).unwrap().transpose())
            .rows();
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_matrix_close(product, identity, 1.0e-13, case.label);
    }
}

#[test]
fn oracle_batch_precession_nutation_matches_single() {
    let times: Vec<JulianDate<Tt>> = ORACLE_DATES.iter().map(|case| jd_tt(case.jd_tt)).collect();
    let mut batch = [crate::Matrix3::identity(); 6];
    precession_nutation_matrices(&times, &mut batch).unwrap();
    for (matrix, case) in batch.iter().zip(ORACLE_DATES) {
        let single = precession_nutation_matrix(jd_tt(case.jd_tt)).unwrap();
        assert_matrix_close(matrix.rows(), single.rows(), 1.0e-14, case.label);
        assert_matrix_close(matrix.rows(), case.precession_nutation, 1.0e-11, case.label);
    }
}

/// Синтетический движок по компактной таблице числовых состояний Swiss.
/// Состояния линейно распространяются от базового момента (достаточно для
/// светового времени в пределах долей суток). Центр Земли движется
/// равномерно со скоростью `earth_velocity`; начало координат произвольно.
pub(crate) struct FixtureEphemeris {
    case_index: usize,
    info: EphemerisInfo,
    body_infos: Vec<BodyInfo>,
}

impl FixtureEphemeris {
    pub(crate) fn new(case_index: usize) -> Self {
        let validity =
            ValidityWindow::new(tdb(2_305_447.5), tdb(2_598_007.0)).expect("valid window");
        let case = &PIPELINE_CASES[case_index];
        let body_infos = case
            .bodies
            .iter()
            .map(|entry| {
                BodyInfo::new(
                    entry.body,
                    "SWISS_MOSEPH_TEST_FIXTURE",
                    validity,
                    Accuracy::unspecified(),
                )
                .expect("valid body info")
            })
            .collect();
        let info = EphemerisInfo::new(
            "swiss-test-fixture",
            "Swiss Ephemeris 2.10.03 Moshier numeric fixture",
            Some("2026-12-16"),
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("valid info");
        Self {
            case_index,
            info,
            body_infos,
        }
    }

    fn case(&self) -> &PipelineCase {
        &PIPELINE_CASES[self.case_index]
    }

    fn base_jd_tt(&self) -> f64 {
        let case = self.case();
        case.jd_ut1 + case.delta_t_seconds / 86_400.0
    }

    fn entry(&self, body: Body) -> Option<&PipelineBody> {
        self.case().bodies.iter().find(|entry| entry.body == body)
    }

    fn check_supported(&self, body: Body) -> Result<(), EphemerisError> {
        if self.entry(body).is_some() {
            Ok(())
        } else {
            Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine(),
            })
        }
    }

    fn check_time(&self, body: Body, time: JulianDate<Tdb>) -> Result<(), EphemerisError> {
        let info = self
            .body_info(body)
            .ok_or(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine(),
            })?;
        let validity = info.validity();
        if validity.contains(time) {
            Ok(())
        } else {
            Err(EphemerisError::OutOfValidity {
                body,
                requested_tdb: time,
                valid_start_tdb: validity.start_tdb(),
                valid_end_tdb: validity.end_tdb(),
            })
        }
    }

    fn earth_parts(&self, time: JulianDate<Tdb>) -> ([f64; 3], [f64; 3]) {
        let case = self.case();
        let dt = time.to_jd() - self.base_jd_tt();
        let velocity = case.earth_velocity_au_per_day;
        let position = [velocity[0] * dt, velocity[1] * dt, velocity[2] * dt];
        (position, velocity)
    }
}

impl Ephemeris for FixtureEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.body_infos.iter().find(|info| info.body() == body)
    }

    fn state(&self, body: Body, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        self.check_supported(body)?;
        self.check_time(body, time)?;
        let entry = self.entry(body).expect("checked supported");
        let dt = time.to_jd() - self.base_jd_tt();
        let (earth_pos, earth_vel) = self.earth_parts(time);
        let geo_pos = [
            entry.geo_position_au[0] + entry.geo_velocity_au_per_day[0] * dt,
            entry.geo_position_au[1] + entry.geo_velocity_au_per_day[1] * dt,
            entry.geo_position_au[2] + entry.geo_velocity_au_per_day[2] * dt,
        ];
        let position = [
            earth_pos[0] + geo_pos[0],
            earth_pos[1] + geo_pos[1],
            earth_pos[2] + geo_pos[2],
        ];
        let velocity = [
            earth_vel[0] + entry.geo_velocity_au_per_day[0],
            earth_vel[1] + entry.geo_velocity_au_per_day[1],
            earth_vel[2] + entry.geo_velocity_au_per_day[2],
        ];
        BarycentricState::new(position, velocity).map_err(|_| EphemerisError::InvalidOutput {
            body,
            engine: self.info.engine(),
        })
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
        self.check_supported(body)?;
        for &time in times {
            self.check_time(body, time)?;
        }
        let mut temp = Vec::with_capacity(times.len());
        for &time in times {
            temp.push(self.state(body, time)?);
        }
        out.copy_from_slice(&temp);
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
        if times.is_empty() || bodies.is_empty() {
            return Ok(());
        }
        for &body in bodies {
            self.check_supported(body)?;
            for &time in times {
                self.check_time(body, time)?;
            }
        }
        let mut temp = Vec::with_capacity(expected);
        for &time in times {
            for &body in bodies {
                temp.push(self.state(body, time)?);
            }
        }
        out.copy_from_slice(&temp);
        Ok(())
    }
}

impl SolarSystemEphemeris for FixtureEphemeris {
    fn earth_state(&self, time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        let (position, velocity) = self.earth_parts(time);
        BarycentricState::new(position, velocity).map_err(|_| EphemerisError::InvalidOutput {
            body: Body::Sun,
            engine: self.info.engine(),
        })
    }

    fn moon_geocentric_state(
        &self,
        time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        self.check_supported(Body::Moon)?;
        self.check_time(Body::Moon, time)?;
        let entry = self.entry(Body::Moon).expect("checked supplied");
        let dt = time.to_jd() - self.base_jd_tt();
        let position = [
            entry.geo_position_au[0] + entry.geo_velocity_au_per_day[0] * dt,
            entry.geo_position_au[1] + entry.geo_velocity_au_per_day[1] * dt,
            entry.geo_position_au[2] + entry.geo_velocity_au_per_day[2] * dt,
        ];
        BarycentricState::new(position, entry.geo_velocity_au_per_day).map_err(|_| {
            EphemerisError::InvalidOutput {
                body: Body::Moon,
                engine: self.info.engine(),
            }
        })
    }
}

#[test]
fn pipeline_matches_swiss_fixture_geocentric() {
    let mut max_lon_arcsec = 0.0_f64;
    let mut max_lat_arcsec = 0.0_f64;
    let mut max_dist_rel = 0.0_f64;
    let mut max_speed_diff = 0.0_f64;
    for (case_index, case) in PIPELINE_CASES.iter().enumerate() {
        let tt_jd = case.jd_ut1 + case.delta_t_seconds / 86_400.0;
        let epoch = Epoch::from_jds(tt_jd, tt_jd, case.jd_ut1).unwrap();
        let engine = FixtureEphemeris::new(case_index);
        let bodies: Vec<Body> = case.bodies.iter().map(|entry| entry.body).collect();
        let results = apparent_positions_at(&engine, &[epoch], &bodies, None).unwrap();
        assert_eq!(results.len(), case.bodies.len());
        for (result, expected) in results.iter().zip(&case.bodies) {
            let lon_diff = longitude_difference_arcsec(
                result.longitude().degrees(),
                expected.expected_longitude_deg,
            );
            let lat_diff =
                (result.latitude().degrees() - expected.expected_latitude_deg).abs() * 3600.0;
            let dist_rel = (result.distance_au() - expected.expected_distance_au).abs()
                / expected.expected_distance_au;
            let speed_diff =
                (result.longitude_speed_deg_per_day() - expected.expected_speed_deg_per_day).abs();
            max_lon_arcsec = max_lon_arcsec.max(lon_diff);
            max_lat_arcsec = max_lat_arcsec.max(lat_diff);
            max_dist_rel = max_dist_rel.max(dist_rel);
            max_speed_diff = max_speed_diff.max(speed_diff);
            eprintln!(
                "oracle {} {:?}: dlon={lon_diff:.6}\" dlat={lat_diff:.6}\" ddist_rel={dist_rel:.3e} dspeed={speed_diff:.3e} deg/day",
                case.label, expected.body
            );
            assert!(
                lon_diff < 0.25,
                "{} {:?} dlon={lon_diff}\"",
                case.label,
                expected.body
            );
            assert!(
                lat_diff < 0.25,
                "{} {:?} dlat={lat_diff}\"",
                case.label,
                expected.body
            );
            assert!(
                dist_rel < 5.0e-6,
                "{} {:?} ddist_rel={dist_rel}",
                case.label,
                expected.body
            );
            assert!(
                speed_diff < 0.02,
                "{} {:?} dspeed={speed_diff} deg/day",
                case.label,
                expected.body
            );
            let expected_motion = if expected.expected_speed_deg_per_day < 0.0 {
                Motion::Retrograde
            } else {
                Motion::Direct
            };
            assert_eq!(result.motion(), expected_motion);
        }
    }
    eprintln!(
        "max pipeline deviations: dlon={max_lon_arcsec:.6}\" dlat={max_lat_arcsec:.6}\" ddist_rel={max_dist_rel:.3e} dspeed={max_speed_diff:.3e} deg/day"
    );
    // Фиксируем фактические отклонения как временные широкие допуски до калибровки.
    assert!(max_lon_arcsec < 0.25);
    assert!(max_lat_arcsec < 0.25);
}

#[test]
fn pipeline_topocentric_moon_parallax_and_swiss_reference() {
    let case = &PIPELINE_CASES[0];
    let tt_jd = case.jd_ut1 + case.delta_t_seconds / 86_400.0;
    let epoch = Epoch::from_jds(tt_jd, tt_jd, case.jd_ut1).unwrap();
    let engine = FixtureEphemeris::new(0);
    let lat = GeographicLatitude::from_degrees(51.5).unwrap();
    let lon = GeographicLongitude::from_degrees(0.0).unwrap();
    let observer = Observer::new(lat, lon, 0.0).unwrap();

    // Swiss Ephemeris 2.10.03, 2000-01-01 12:00 UT, topocentric
    // (geopos lon=0, lat=51.5, alt=0): FLG_TOPOCTR.
    for (body, exp_lon, exp_lat, exp_dist) in [
        (
            Body::Sun,
            280.368_811_427_077,
            -0.002_153_330_076,
            0.983_316_167_351,
        ),
        (
            Body::Moon,
            223.084_836_011_722,
            4.308_890_582_044,
            0.002_682_748_193,
        ),
        (
            Body::Venus,
            241.565_369_208_888,
            2.064_301_029_522,
            1.137_570_725_882,
        ),
    ] {
        let topo = apparent_position_topocentric(&engine, epoch, &observer, body).unwrap();
        let geo = apparent_position_geocentric(&engine, epoch, body).unwrap();
        let lon_diff = longitude_difference_arcsec(topo.longitude().degrees(), exp_lon);
        let lat_diff = (topo.latitude().degrees() - exp_lat).abs() * 3600.0;
        let dist_rel = (topo.distance_au() - exp_dist).abs() / exp_dist;
        eprintln!(
            "topocentric {body:?}: dlon={lon_diff:.6}\" dlat={lat_diff:.6}\" ddist_rel={dist_rel:.3e}"
        );
        assert!(lon_diff < 0.2, "{body:?} topo dlon={lon_diff}\"");
        assert!(lat_diff < 0.2, "{body:?} topo dlat={lat_diff}\"");
        assert!(dist_rel < 1.0e-5, "{body:?} topo ddist={dist_rel}");

        let separation = angular_separation_deg(
            geo.longitude().degrees(),
            geo.latitude().degrees(),
            topo.longitude().degrees(),
            topo.latitude().degrees(),
        );
        if body == Body::Moon {
            assert!(
                (0.5..1.2).contains(&separation),
                "Moon parallax separation={separation} deg (expected ~0.9 deg)"
            );
        } else if body == Body::Sun {
            assert!(
                separation * 3600.0 > 3.0 && separation * 3600.0 < 15.0,
                "Sun parallax={} arcsec (expected ~8.8\" at horizon scale)",
                separation * 3600.0
            );
        }
    }

    // Горизонтальные координаты (Swiss azalt: азимут от юга к западу;
    // переведён в азимут от севера по часовой стрелке +180°).
    for (body, exp_az, exp_alt) in [
        (Body::Sun, 179.215_712_185_132_6, 15.461_688_141_337_804),
        (Body::Moon, 237.779_587_323_622_2, 9.236_308_444_057_604),
        (Body::Venus, 219.029_708_566_245_63, 11.589_944_070_821_746),
    ] {
        let horizontal = horizontal_position_at(&engine, epoch, &observer, body).unwrap();
        let az_diff = longitude_difference_arcsec(horizontal.azimuth_deg(), exp_az);
        let alt_diff = (horizontal.altitude_deg() - exp_alt).abs() * 3600.0;
        eprintln!("horizontal {body:?}: daz={az_diff:.6}\" dalt={alt_diff:.6}\"");
        assert!(az_diff < 0.5, "{body:?} daz={az_diff}\"");
        assert!(alt_diff < 0.5, "{body:?} dalt={alt_diff}\"");
    }
}

/// Движок с постоянными состояниями для синтетических проверок EMB/Earth.
struct StaticEphemeris {
    info: EphemerisInfo,
    body_infos: Vec<BodyInfo>,
    earth: BarycentricState,
    moon_geo: BarycentricState,
    sun: BarycentricState,
}

impl StaticEphemeris {
    fn new(earth: BarycentricState, moon_geo: BarycentricState, sun: BarycentricState) -> Self {
        let validity =
            ValidityWindow::new(tdb(2_305_447.5), tdb(2_598_007.0)).expect("valid window");
        let body_infos = [Body::Sun, Body::Moon]
            .into_iter()
            .map(|body| {
                BodyInfo::new(body, "STATIC_TEST", validity, Accuracy::unspecified())
                    .expect("valid body info")
            })
            .collect();
        let info = EphemerisInfo::new(
            "static",
            "static synthetic",
            None,
            "BarycentricEclipticJ2000",
            "TDB",
        )
        .expect("valid info");
        Self {
            info,
            body_infos,
            earth,
            moon_geo,
            sun,
        }
    }
}

impl Ephemeris for StaticEphemeris {
    fn info(&self) -> &EphemerisInfo {
        &self.info
    }

    fn body_info(&self, body: Body) -> Option<&BodyInfo> {
        self.body_infos.iter().find(|info| info.body() == body)
    }

    fn state(
        &self,
        body: Body,
        _time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        match body {
            Body::Sun => Ok(self.sun),
            Body::Moon => {
                crate::topocentric::moon_barycentric(self.earth, self.moon_geo).map_err(|_| {
                    EphemerisError::InvalidOutput {
                        body,
                        engine: self.info.engine(),
                    }
                })
            }
            _ => Err(EphemerisError::UnsupportedBody {
                body,
                engine: self.info.engine(),
            }),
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
        for &time in times {
            out[0] = self.state(body, time)?;
        }
        if times.len() > 1 {
            let state = self.state(body, times[0])?;
            out.fill(state);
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

impl SolarSystemEphemeris for StaticEphemeris {
    fn earth_state(&self, _time: JulianDate<Tdb>) -> Result<BarycentricState, EphemerisError> {
        Ok(self.earth)
    }

    fn moon_geocentric_state(
        &self,
        _time: JulianDate<Tdb>,
    ) -> Result<BarycentricState, EphemerisError> {
        Ok(self.moon_geo)
    }
}

#[test]
fn synthetic_pipeline_uses_earth_center_not_emb() {
    let zero_vel = [0.0, 0.0, 0.0];
    let earth = BarycentricState::new([0.0, 0.0, 0.0], zero_vel).unwrap();
    // Геоцентрическая Луна на ~1 а.е. расстояния Луны по +Y.
    let moon_geo = BarycentricState::new([0.0, 0.002_57, 0.0], zero_vel).unwrap();
    let emb = emb_from_earth(earth, moon_geo).unwrap();
    let reconstructed = earth_from_emb(emb, moon_geo).unwrap();
    for i in 0..3 {
        assert!((reconstructed.position_au()[i] - earth.position_au()[i]).abs() < 1e-15);
    }
    // EMB смещён от центра Земли на μ·r_Moon ≈ 3.12e-5 а.е. (~4670 км).
    let emb_offset_au = vector_length(emb.position_au()).unwrap();
    assert!((emb_offset_au * 149_597_870_700.0 - 4_674_000.0).abs() < 50_000.0);

    let sun = BarycentricState::new([1.0, 0.0, 0.0], zero_vel).unwrap();
    let earth_engine = StaticEphemeris::new(earth, moon_geo, sun);
    let emb_engine = StaticEphemeris::new(emb, moon_geo, sun);

    let jd_ut1 = 2_451_545.0;
    let delta_t = 63.828_915;
    let base_tt = jd_ut1 + delta_t / 86_400.0;
    let epoch = Epoch::from_jds(base_tt, base_tt, jd_ut1).unwrap();

    let from_earth = apparent_position_geocentric(&earth_engine, epoch, Body::Sun).unwrap();
    let from_emb = apparent_position_geocentric(&emb_engine, epoch, Body::Sun).unwrap();
    let separation = angular_separation_deg(
        from_earth.longitude().degrees(),
        from_earth.latitude().degrees(),
        from_emb.longitude().degrees(),
        from_emb.latitude().degrees(),
    ) * 3600.0;
    eprintln!("synthetic Earth vs EMB Sun separation = {separation:.6}\"");
    assert!(
        (5.5..7.0).contains(&separation),
        "expected ~6.4\" shift if EMB were used, got {separation}\""
    );

    // Центр Земли: направление на Солнце [1,0,0] должно точно совпасть с
    // ручным преобразованием эклиптики J2000 → истинную эклиптику даты
    // (скорости нулевые, аберрация тождественна, световое время не меняет
    // постоянное состояние).
    let matrix = ecliptic_j2000_to_ecliptic_of_date_matrix(jd_tt(base_tt)).unwrap();
    let expected_vec = matrix.mul_vec([1.0, 0.0, 0.0]).unwrap();
    let expected = cartesian_to_spherical_degrees(expected_vec).unwrap();
    let lon_diff =
        longitude_difference_arcsec(from_earth.longitude().degrees(), expected.longitude_deg());
    let lat_diff = (from_earth.latitude().degrees() - expected.latitude_deg()).abs() * 3600.0;
    assert!(lon_diff < 1.0e-6, "earth pipeline lon diff={lon_diff}\"");
    assert!(lat_diff < 1.0e-6, "earth pipeline lat diff={lat_diff}\"");
}

#[test]
fn batch_matches_single_and_scalar_simd_parity() {
    let case = &PIPELINE_CASES[0];
    let tt_jd = case.jd_ut1 + case.delta_t_seconds / 86_400.0;
    let epoch = Epoch::from_jds(tt_jd, tt_jd, case.jd_ut1).unwrap();
    let engine = FixtureEphemeris::new(0);
    let bodies = [
        Body::Sun,
        Body::Moon,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
    ];

    let scalar = apparent_positions_at_with_kernels(
        &engine,
        &[epoch],
        &bodies,
        None,
        Kernels::with_tier(Tier::Scalar),
    )
    .unwrap();
    let simd =
        apparent_positions_at_with_kernels(&engine, &[epoch], &bodies, None, Kernels::detect())
            .unwrap();
    assert_eq!(scalar.len(), bodies.len());
    assert_eq!(simd.len(), bodies.len());
    let mut max_lon_parity = 0.0_f64;
    for (index, (a, b)) in scalar.iter().zip(&simd).enumerate() {
        let lon_diff =
            longitude_difference_arcsec(a.longitude().degrees(), b.longitude().degrees());
        let lat_diff = (a.latitude().degrees() - b.latitude().degrees()).abs() * 3600.0;
        let dist_rel = (a.distance_au() - b.distance_au()).abs() / a.distance_au();
        let speed_diff = (a.longitude_speed_deg_per_day() - b.longitude_speed_deg_per_day()).abs();
        max_lon_parity = max_lon_parity.max(lon_diff);
        eprintln!(
            "scalar/SIMD body[{}]: dlon={lon_diff:.3e}\" dlat={lat_diff:.3e}\" ddist_rel={dist_rel:.3e} dspeed={speed_diff:.3e}",
            index
        );
        assert!(lon_diff < 1.0e-7, "parity lon diff={lon_diff}\"");
        assert!(lat_diff < 1.0e-7, "parity lat diff={lat_diff}\"");
        assert!(dist_rel < 1.0e-10, "parity dist rel={dist_rel}");
        assert!(speed_diff < 1.0e-6, "parity speed diff={speed_diff}");
    }
    eprintln!("max scalar/SIMD longitude parity diff = {max_lon_parity:.3e}\"");

    // Дата-мажорный батч: epochs × bodies.
    let epochs = [epoch, epoch.shifted(0.25).unwrap()];
    let batch_bodies = [Body::Sun, Body::Moon];
    let batch = apparent_positions_at(&engine, &epochs, &batch_bodies, None).unwrap();
    assert_eq!(batch.len(), epochs.len() * batch_bodies.len());
    for (epoch_index, &e) in epochs.iter().enumerate() {
        for (body_index, &body) in batch_bodies.iter().enumerate() {
            let single = apparent_positions_at(&engine, &[e], &[body], None).unwrap();
            let item = &batch[epoch_index * batch_bodies.len() + body_index];
            assert!(
                longitude_difference_arcsec(
                    item.longitude().degrees(),
                    single[0].longitude().degrees()
                ) < 1.0e-10
            );
            assert!((item.latitude().degrees() - single[0].latitude().degrees()).abs() < 1.0e-10);
            assert!((item.distance_au() - single[0].distance_au()).abs() <= 1.0e-15);
            assert!(
                (item.longitude_speed_deg_per_day() - single[0].longitude_speed_deg_per_day())
                    .abs()
                    < 1.0e-10
            );
        }
    }

    // into-буфер: проверка длины до записи и пустые батчи.
    let sentinel = crate::ApparentPosition::new(
        EclipticLongitude::from_degrees(12.0).unwrap(),
        EclipticLatitude::from_degrees(3.0).unwrap(),
        1.0,
        0.1,
    )
    .unwrap();
    let mut small = [sentinel; 1];
    let error =
        apparent_positions_at_into(&engine, &epochs, &batch_bodies, None, &mut small).unwrap_err();
    assert!(matches!(error, genitura_core::Error::Input(_)));
    assert_eq!(small[0], sentinel);

    let empty_batch = apparent_positions_at(&engine, &[], &batch_bodies, None).unwrap();
    assert!(empty_batch.is_empty());
    let empty_bodies = apparent_positions_at(&engine, &epochs, &[], None).unwrap();
    assert!(empty_bodies.is_empty());
    let mut empty_out: [crate::ApparentPosition; 0] = [];
    apparent_positions_at_into(&engine, &epochs, &[], None, &mut empty_out).unwrap();
}

#[test]
fn zero_separation_and_pole_observers_are_rejected() {
    let zero = BarycentricState::new([0.0; 3], [0.0; 3]).unwrap();
    let engine = StaticEphemeris::new(zero, zero, zero);
    let jd_ut1 = 2_451_545.0;
    let jd_tt = jd_ut1 + 63.828_915 / 86_400.0;
    let epoch = Epoch::from_jds(jd_tt, jd_tt, jd_ut1).unwrap();
    let error = apparent_position_geocentric(&engine, epoch, Body::Sun).unwrap_err();
    assert!(matches!(
        error,
        genitura_core::Error::Ephemeris(EphemerisError::InvalidOutput { .. })
    ));
}

#[test]
fn observer_pole_is_rejected() {
    assert!(matches!(
        GeographicLatitude::from_degrees(90.0),
        Err(genitura_core::Error::Observer(_))
    ));
    assert!(matches!(
        GeographicLatitude::from_degrees(-90.0),
        Err(genitura_core::Error::Observer(_))
    ));
    let equator = GeographicLatitude::from_degrees(0.0).unwrap();
    let lon = GeographicLongitude::from_degrees(0.0).unwrap();
    assert!(Observer::new(equator, lon, 1_000_001.0).is_err());
    assert!(Observer::new(equator, lon, f64::NAN).is_err());
}

#[test]
fn angle_units_and_swiss_sun_example() {
    // Проверка единиц: 280.368919675° = 280°22′08.111″ (Swiss 2.10.03,
    // 2000-01-01 12:00 UT, геоцентрическое видимое Солнце).
    let expected = 280.0 + 22.0 / 60.0 + 8.1108 / 3600.0;
    let case = &PIPELINE_CASES[0];
    let tt_jd = case.jd_ut1 + case.delta_t_seconds / 86_400.0;
    let epoch = Epoch::from_jds(tt_jd, tt_jd, case.jd_ut1).unwrap();
    let engine = FixtureEphemeris::new(0);
    let sun = apparent_position_geocentric(&engine, epoch, Body::Sun).unwrap();
    assert!(longitude_difference_arcsec(sun.longitude().degrees(), expected) < 0.25);
}

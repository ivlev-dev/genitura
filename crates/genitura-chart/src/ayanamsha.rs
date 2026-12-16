//! Айанамши: среднее и истинное значения по моделям v0.1.
//!
//! # Семантика
//!
//! * [`mean_ayanamsha_value`] возвращает **среднюю** айанамшу (без нутации):
//!   якорь модели на J2000.0 TT (`JD 2451545.0 TT`, данные из
//!   `genitura-data`) плюс накопленная прецессия в долготе от J2000 к дате
//!   по IAU 2006 (P03, [`genitura_astro::precession_matrix`], без нутации).
//! * [`ayanamsha_value`] возвращает **истинную** айанамшу:
//!   `mean + Δψ`, где `Δψ` — нутация в долготе IAU 2000B
//!   ([`genitura_astro::nutation_iau2000b`]). Именно истинную айанамшу
//!   следует вычитать из видимых (истинных) тропических долгот: нутация в
//!   долготе при этом сокращается (см. `docs/conventions/astronomy.md`
//!   §4.1–4.2, Swiss `swe_calc(..., SEFL_SIDEREAL)`).
//!
//! # Традиционный метод и прецессия
//!
//! Используется традиционный метод Swiss: точка весеннего равноденствия
//! даты прецессируется назад к J2000 матрицей P03 (`P^T`), проецируется на
//! среднюю эклиптику J2000 (наклонность IAU 2006, 84381.406″), и её
//! долгота берётся с обратным знаком:
//! `P_deg = -atan2(y_ecl, x_ecl)`.
//! Это не линейная скорость 50.3″/год, а полная матрица прецессии P03;
//! на J2000.0 TT прецессия равна нулю, и средняя айанамша точно равна
//! якорю.
//!
//! Для дат 1600–2400 средняя айанамша расходится с Swiss Ephemeris 2.10.x
//! не более чем на ~0.014″ (максимум на краю 1600 г.; на 1700–2400 —
//! единицы тысячных долей угловой секунды), а истинная — на единицы
//! тысячных-сотых угловой секунды, в основном из-за различий модели
//! нутации IAU 2000B и используемой Swiss (см. тесты).
//!
//! # Модели v0.1 и их особенности
//!
//! * [`Ayanamsha::Lahiri`] — Swiss ID 1 (стандартная Лахири/Chitrapaksha,
//!   ICRC 1955/1956, IAE 1985), не ICRC ID 46 и не True Chitra ID 27.
//! * [`Ayanamsha::FaganBradley`] — Swiss ID 0, Synetic Vernal Point
//!   (якорь B1950.0 24°02′31.36″ в Swiss; здесь — эквивалентный якорь на
//!   J2000.0 TT из `docs/conventions/astronomy.md` §4.2).
//! * [`Ayanamsha::Raman`] — Swiss ID 3 (`t0 = J1900`, 21°00′52″,
//!   `prec_offset` Newcomb). Swiss не гарантирует точное воспроизведение
//!   таблиц Рамана; реализация воспроизводит семантику Swiss ID 3.
//! * [`Ayanamsha::Krishnamurti`] — Swiss ID 5 (`t0 = J1900`, 22°21′50″),
//!   не альтернативная реализация VP291 (Swiss ID 45), отличающаяся на
//!   ~1′13″ на J2000.
//! * [`Ayanamsha::Yukteshwar`] — Swiss ID 7 (`t0 = J1900`, 21°04′56″).
//!   Swiss сам помечает эту реализацию как «seems wrong»: она не совпадает
//!   с популярными таблицами Юктешвара (~22°37′ против 22°28′44″ на
//!   J2000). Здесь зафиксирована именно Swiss-совместимая семантика ID 7,
//!   как в `docs/conventions/astronomy.md` §4.2–4.3.
//!
//! Все якорные значения хранятся в `genitura-data::ayanamsha` с
//! происхождением; бизнес-логика не содержит зашитых таблиц.

use genitura_astro::{EPS0_J2000_IAU2006_RAD, nutation_iau2000b, precession_matrix};
use genitura_core::{Ayanamsha, AyanamshaValue, Error, InputError, JulianDate, Tt};
use genitura_data::ayanamsha_anchor;

/// Якорь модели на J2000.0 TT; ошибка входных данных для неизвестной модели.
fn anchor_degrees(model: Ayanamsha) -> Result<f64, Error> {
    ayanamsha_anchor(model)
        .map(|anchor| anchor.mean_degrees)
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "ayanamsha",
            message: "unsupported ayanamsha model",
        }))
}

/// Накопленная прецессия в долготе от J2000 к дате, градусы.
///
/// Традиционный метод: равноденствие даты прецессируется назад к J2000
/// (`P^T e_x`), переводится в среднюю эклиптику J2000 и берётся обратная
/// долгота.
fn precession_in_longitude_degrees(tt: JulianDate<Tt>) -> Result<f64, Error> {
    let matrix = precession_matrix(tt)?;
    let rows = matrix.rows();
    // P^T * [1, 0, 0] — первая строка матрицы P.
    let (vx, vy, vz) = (rows[0][0], rows[0][1], rows[0][2]);
    let (sin_eps0, cos_eps0) = EPS0_J2000_IAU2006_RAD.sin_cos();
    let y_ecl = vy * cos_eps0 + vz * sin_eps0;
    let longitude_rad = y_ecl.atan2(vx);
    let degrees = -longitude_rad.to_degrees();
    if !degrees.is_finite() {
        return Err(Error::Input(InputError::NonFinite {
            field: "ayanamsha_precession_degrees",
        }));
    }
    Ok(degrees)
}

/// Средняя айанамша (без нутации) для модели и момента TT.
///
/// Значение — якорь модели на J2000.0 TT из `genitura-data` плюс
/// накопленная прецессия в долготе по IAU 2006 (P03, традиционный метод,
/// без нутации). Результат нормирован в `[0, 360)`, `-0.0` устранён.
///
/// Момент TT вне гарантированного диапазона
/// `[1600-01-01T00:00:00 TT, 2401-01-01T00:00:00 TT)` даёт
/// [`Error::Range`].
pub fn mean_ayanamsha_value(model: Ayanamsha, tt: JulianDate<Tt>) -> Result<AyanamshaValue, Error> {
    let anchor = anchor_degrees(model)?;
    let precession = precession_in_longitude_degrees(tt)?;
    AyanamshaValue::new(model, anchor + precession)
}

/// Истинная айанамша (с нутацией в долготе) для модели и момента TT.
///
/// Возвращает `mean_ayanamsha_value(model, tt) + Δψ`, где `Δψ` — нутация в
/// долготе IAU 2000B ([`genitura_astro::nutation_iau2000b`]). Это значение
/// рекомендуется вычитать из видимых (истинных) тропических долгот, чтобы
/// нутация в долготе сокращалась; для проекции зодиака используйте именно
/// эту функцию.
///
/// Результат нормирован в `[0, 360)`, `-0.0` устранён. Момент TT вне
/// гарантированного диапазона даёт [`Error::Range`].
pub fn ayanamsha_value(model: Ayanamsha, tt: JulianDate<Tt>) -> Result<AyanamshaValue, Error> {
    let mean = mean_ayanamsha_value(model, tt)?;
    let nutation = nutation_iau2000b(tt)?;
    AyanamshaValue::new(
        model,
        mean.degrees() + nutation.delta_psi_rad().to_degrees(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_core::RangeError;

    const J2000_TT: f64 = 2_451_545.0;
    /// 2000-01-01 00:00:00 UT при ΔT = 63.82876 с (docs §4.2).
    const UT_2000_01_01_TT: f64 = 2_451_544.500_738_76;

    fn tt(jd: f64) -> JulianDate<Tt> {
        JulianDate::from_jd(jd).expect("valid TT JD")
    }

    fn dms(degrees: i32, minutes: i32, seconds: f64) -> f64 {
        f64::from(degrees) + f64::from(minutes) / 60.0 + seconds / 3600.0
    }

    fn angular_diff_arcsec(a: f64, b: f64) -> f64 {
        let mut diff = (a - b) % 360.0;
        if diff > 180.0 {
            diff -= 360.0;
        } else if diff < -180.0 {
            diff += 360.0;
        }
        diff * 3600.0
    }

    const MODELS: [Ayanamsha; 5] = [
        Ayanamsha::Lahiri,
        Ayanamsha::FaganBradley,
        Ayanamsha::Raman,
        Ayanamsha::Krishnamurti,
        Ayanamsha::Yukteshwar,
    ];

    #[test]
    fn j2000_tt_matches_documented_table() {
        // docs/conventions/astronomy.md §4.2, J2000 TT mean и true.
        let expected = [
            (
                Ayanamsha::Lahiri,
                dms(23, 51, 25.5324),
                dms(23, 51, 11.6008),
            ),
            (
                Ayanamsha::FaganBradley,
                dms(24, 44, 25.0799),
                dms(24, 44, 11.1483),
            ),
            (Ayanamsha::Raman, dms(22, 24, 38.8476), dms(22, 24, 24.9161)),
            (
                Ayanamsha::Krishnamurti,
                dms(23, 45, 36.8640),
                dms(23, 45, 22.9325),
            ),
            (
                Ayanamsha::Yukteshwar,
                dms(22, 28, 43.6908),
                dms(22, 28, 29.7593),
            ),
        ];
        for (model, mean_expected, true_expected) in expected {
            let mean = mean_ayanamsha_value(model, tt(J2000_TT)).expect("in range");
            assert_eq!(mean.model(), model);
            assert!(
                angular_diff_arcsec(mean.degrees(), mean_expected).abs() < 1e-6,
                "{model:?} mean: {} vs {mean_expected}",
                mean.degrees()
            );
            let true_value = ayanamsha_value(model, tt(J2000_TT)).expect("in range");
            assert_eq!(true_value.model(), model);
            assert!(
                angular_diff_arcsec(true_value.degrees(), true_expected).abs() < 0.05,
                "{model:?} true: {} vs {true_expected} (diff {})\u{2033}",
                true_value.degrees(),
                angular_diff_arcsec(true_value.degrees(), true_expected)
            );
        }
    }

    #[test]
    fn ut_2000_01_01_matches_documented_table() {
        // docs/conventions/astronomy.md §4.2, 2000-01-01 00:00 UT
        // (TT = JD 2451544.50073876).
        let expected = [
            (
                Ayanamsha::Lahiri,
                dms(23, 51, 25.4636),
                dms(23, 51, 11.5326),
            ),
            (
                Ayanamsha::FaganBradley,
                dms(24, 44, 25.0111),
                dms(24, 44, 11.0801),
            ),
            (Ayanamsha::Raman, dms(22, 24, 38.7789), dms(22, 24, 24.8478)),
            (
                Ayanamsha::Krishnamurti,
                dms(23, 45, 36.7953),
                dms(23, 45, 22.8642),
            ),
            (
                Ayanamsha::Yukteshwar,
                dms(22, 28, 43.6221),
                dms(22, 28, 29.6910),
            ),
        ];
        for (model, mean_expected, true_expected) in expected {
            let mean = mean_ayanamsha_value(model, tt(UT_2000_01_01_TT)).expect("in range");
            let true_value = ayanamsha_value(model, tt(UT_2000_01_01_TT)).expect("in range");
            assert!(
                angular_diff_arcsec(mean.degrees(), mean_expected).abs() < 0.01,
                "{model:?} mean: {} vs {mean_expected}",
                mean.degrees()
            );
            assert!(
                angular_diff_arcsec(true_value.degrees(), true_expected).abs() < 0.05,
                "{model:?} true: {} vs {true_expected} (diff {})\u{2033}",
                true_value.degrees(),
                angular_diff_arcsec(true_value.degrees(), true_expected)
            );
        }
    }

    #[test]
    fn true_minus_mean_equals_nutation_in_longitude() {
        for jd in [J2000_TT, UT_2000_01_01_TT, 2_592_057.5, 2_305_448.0] {
            let nutation = nutation_iau2000b(tt(jd)).expect("in range");
            for model in MODELS {
                let mean = mean_ayanamsha_value(model, tt(jd)).expect("in range");
                let true_value = ayanamsha_value(model, tt(jd)).expect("in range");
                let diff = angular_diff_arcsec(true_value.degrees(), mean.degrees());
                let expected = nutation.delta_psi_rad().to_degrees() * 3600.0;
                assert!(
                    (diff - expected).abs() < 1e-9,
                    "{model:?} at {jd}: true-mean {diff} vs dpsi {expected}"
                );
            }
        }
    }

    #[test]
    fn values_are_normalized_and_finite() {
        for jd in [2_305_447.5, 2_451_545.0, 2_598_007.499_999] {
            for model in MODELS {
                for value in [
                    mean_ayanamsha_value(model, tt(jd)).expect("in range"),
                    ayanamsha_value(model, tt(jd)).expect("in range"),
                ] {
                    let degrees = value.degrees();
                    assert!(degrees.is_finite());
                    assert!((0.0..360.0).contains(&degrees));
                    if degrees == 0.0 {
                        assert!(degrees.is_sign_positive());
                    }
                }
            }
        }
    }

    #[test]
    fn mean_advances_with_precession_not_linear_rate() {
        let at_2000 = mean_ayanamsha_value(Ayanamsha::Lahiri, tt(2_451_544.5)).expect("in range");
        let at_2100 = mean_ayanamsha_value(Ayanamsha::Lahiri, tt(2_488_069.5)).expect("in range");
        // За век (2000-01-01 -> 2100-01-01 TT) общая прецессия ~5029″.
        let advance_arcsec = angular_diff_arcsec(at_2100.degrees(), at_2000.degrees());
        assert!(
            (advance_arcsec - 5_029.0).abs() < 5.0,
            "advance {advance_arcsec}"
        );
        // Нелинейность: прирост за 1600–1700 и 2300–2400 различается.
        let at_1600 = mean_ayanamsha_value(Ayanamsha::Lahiri, tt(2_305_447.5)).expect("in range");
        let at_1700 = mean_ayanamsha_value(Ayanamsha::Lahiri, tt(2_341_972.5)).expect("in range");
        let at_2300 = mean_ayanamsha_value(Ayanamsha::Lahiri, tt(2_561_117.5)).expect("in range");
        let at_2400 = mean_ayanamsha_value(Ayanamsha::Lahiri, tt(2_597_641.5)).expect("in range");
        let first_century = angular_diff_arcsec(at_1700.degrees(), at_1600.degrees());
        let last_century = angular_diff_arcsec(at_2400.degrees(), at_2300.degrees());
        assert!(
            (first_century - last_century).abs() > 1.0,
            "{first_century} vs {last_century}"
        );
    }

    #[test]
    fn matches_swiss_ephemeris_1600_to_2400() {
        // Внешний численный оракул: Swiss Ephemeris 2.10.03 (pyswisseph,
        // `get_ayanamsa_ex(jd_tt)` / `get_ayanamsa_ex(jd_tt, FLG_NONUT)`),
        // снято 2026-12-17. Эталон — числовые значения (не таблицы/код Swiss).
        // Колонки: год (1 января 00:00 TT), JD TT, mean, true (градусы) для
        // Lahiri; остальные модели отличаются постоянным сдвигом якоря.
        let fixtures: [((i32, f64), [f64; 2]); 10] = [
            (
                (1600, 2_305_447.5),
                [18.274_547_801_164, 18.278_742_889_553],
            ),
            (
                (1700, 2_341_972.5),
                [19.669_287_305_866, 19.668_286_341_488],
            ),
            (
                (1800, 2_378_496.5),
                [21.064_602_043_638, 21.062_233_135_971],
            ),
            (
                (1900, 2_415_020.5),
                [22.460_530_593_269, 22.465_373_225_565],
            ),
            (
                (2000, 2_451_544.5),
                [23.857_073_203_102, 23.853_203_466_617],
            ),
            (
                (2026, 2_461_041.5),
                [24.220_303_949_410, 24.221_809_831_373],
            ),
            (
                (2100, 2_488_069.5),
                [25.254_268_231_547, 25.255_181_953_739],
            ),
            (
                (2200, 2_524_593.5),
                [26.652_039_119_316, 26.655_117_864_912],
            ),
            (
                (2300, 2_561_117.5),
                [28.050_423_909_627, 28.045_750_143_631],
            ),
            (
                (2400, 2_597_641.5),
                [29.449_422_254_066, 29.453_288_552_446],
            ),
        ];
        // Значения выше приведены для Lahiri; остальные модели отличаются
        // от Лахири постоянным сдвигом якоря (одинаковая прецессия/нутация).
        let lahiri_anchor = ayanamsha_anchor(Ayanamsha::Lahiri)
            .expect("anchor")
            .mean_degrees;
        for ((_year, jd), [swiss_mean_lahiri, swiss_true_lahiri]) in fixtures {
            for model in MODELS {
                let anchor = ayanamsha_anchor(model).expect("anchor").mean_degrees;
                let shift = anchor - lahiri_anchor;
                let mean_expected = swiss_mean_lahiri + shift;
                let true_expected = swiss_true_lahiri + shift;

                let mean = mean_ayanamsha_value(model, tt(jd)).expect("in range");
                let true_value = ayanamsha_value(model, tt(jd)).expect("in range");

                let mean_dev = angular_diff_arcsec(mean.degrees(), mean_expected);
                let true_dev = angular_diff_arcsec(true_value.degrees(), true_expected);
                assert!(
                    mean_dev.abs() < 0.02,
                    "{model:?} mean at JD {jd}: deviation {mean_dev:.4}\u{2033}"
                );
                assert!(
                    true_dev.abs() < 0.03,
                    "{model:?} true at JD {jd}: deviation {true_dev:.4}\u{2033}"
                );
            }
        }
    }

    #[test]
    fn out_of_guaranteed_range_is_rejected() {
        for bad_jd in [2_305_447.499, 2_598_007.5, 0.0] {
            for model in MODELS {
                assert!(matches!(
                    mean_ayanamsha_value(model, tt(bad_jd)),
                    Err(Error::Range(RangeError::OutsideGuaranteedRange { .. }))
                ));
                assert!(matches!(
                    ayanamsha_value(model, tt(bad_jd)),
                    Err(Error::Range(RangeError::OutsideGuaranteedRange { .. }))
                ));
            }
        }
    }
}

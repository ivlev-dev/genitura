//! Нутация IAU 2000B (77 членов) и связанные величины.
//!
//! Коэффициенты — публичный стандарт IAU 2000B (McCarthy & Luzum, 2003,
//! «An abridged model of the precession-nutation of the celestial pole»,
//! Cel. Mech. Dyn. Astron. 85, 37–49; реализация MHB_2000_SHORT, Luzum 2001).
//! Формат и значения массива сверены с эталонной реализацией ERFA
//! (`nut00b.c`, BSD-подобная лицензия; код не копировался — только
//! опубликованные IAU коэффициенты). Аргументы — фундаментальные аргументы
//! Делонe (Simon et al., 1994) в угловых секундах/веках; единицы
//! коэффициентов — 0.1 микросекунды дуги (для долготы/наклонности).
//!
//! Точность модели: около 1 mas в 1900–2100 гг. (вне этого интервала
//! расхождение с IAU 2000A/2000B-эталоном контролируется калибровкой).
//! Планетарные bias-поправки: Δψ = −0.135 mas, Δε = +0.388 mas (значения
//! Luzum 2001, оптимизированные для раздельного применения frame bias,
//! прецессии и нутации — так, как это делает ERFA `nut00b`).

use genitura_core::{Error, InputError, JulianDate, Tt};
use genitura_kernels::Kernels;

use crate::epoch::validate_tt_range;
use crate::math::{ARCSEC_TO_RAD, DEG_TO_RAD};
use crate::{kernel_error, require_finite_value};

/// Нутация в долготе и наклонности (радианы), относительно средних
/// экватора/эклиптики даты.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nutation {
    delta_psi_rad: f64,
    delta_eps_rad: f64,
}

impl Nutation {
    /// Создаёт значения нутации, проверяя конечность.
    pub fn new(delta_psi_rad: f64, delta_eps_rad: f64) -> Result<Self, Error> {
        require_finite_value(delta_psi_rad, "nutation.delta_psi_rad")?;
        require_finite_value(delta_eps_rad, "nutation.delta_eps_rad")?;
        Ok(Self {
            delta_psi_rad,
            delta_eps_rad,
        })
    }

    /// Нутация в долготе, радианы.
    #[must_use]
    pub fn delta_psi_rad(self) -> f64 {
        self.delta_psi_rad
    }

    /// Нутация в наклонности, радианы.
    #[must_use]
    pub fn delta_eps_rad(self) -> f64 {
        self.delta_eps_rad
    }

    /// Нутация в долготе, угловые секунды.
    #[must_use]
    pub fn delta_psi_arcsec(self) -> f64 {
        self.delta_psi_rad / ARCSEC_TO_RAD
    }

    /// Нутация в наклонности, угловые секунды.
    #[must_use]
    pub fn delta_eps_arcsec(self) -> f64 {
        self.delta_eps_rad / ARCSEC_TO_RAD
    }
}

#[derive(Clone, Copy, Debug)]
struct Term {
    n: [i8; 5],
    ps: f64,
    pst: f64,
    pc: f64,
    ec: f64,
    ect: f64,
    es: f64,
}

/// IAU 2000B luni-solar nutation series (77 terms), coefficients in
/// 0.1 microarcsecond and 0.1 microarcsecond per Julian century.
const NUTATION_TERMS: [Term; 77] = [
    Term {
        n: [0, 0, 0, 0, 1],
        ps: -172064161.0,
        pst: -174666.0,
        pc: 33386.0,
        ec: 92052331.0,
        ect: 9086.0,
        es: 15377.0,
    },
    Term {
        n: [0, 0, 2, -2, 2],
        ps: -13170906.0,
        pst: -1675.0,
        pc: -13696.0,
        ec: 5730336.0,
        ect: -3015.0,
        es: -4587.0,
    },
    Term {
        n: [0, 0, 2, 0, 2],
        ps: -2276413.0,
        pst: -234.0,
        pc: 2796.0,
        ec: 978459.0,
        ect: -485.0,
        es: 1374.0,
    },
    Term {
        n: [0, 0, 0, 0, 2],
        ps: 2074554.0,
        pst: 207.0,
        pc: -698.0,
        ec: -897492.0,
        ect: 470.0,
        es: -291.0,
    },
    Term {
        n: [0, 1, 0, 0, 0],
        ps: 1475877.0,
        pst: -3633.0,
        pc: 11817.0,
        ec: 73871.0,
        ect: -184.0,
        es: -1924.0,
    },
    Term {
        n: [0, 1, 2, -2, 2],
        ps: -516821.0,
        pst: 1226.0,
        pc: -524.0,
        ec: 224386.0,
        ect: -677.0,
        es: -174.0,
    },
    Term {
        n: [1, 0, 0, 0, 0],
        ps: 711159.0,
        pst: 73.0,
        pc: -872.0,
        ec: -6750.0,
        ect: 0.0,
        es: 358.0,
    },
    Term {
        n: [0, 0, 2, 0, 1],
        ps: -387298.0,
        pst: -367.0,
        pc: 380.0,
        ec: 200728.0,
        ect: 18.0,
        es: 318.0,
    },
    Term {
        n: [1, 0, 2, 0, 2],
        ps: -301461.0,
        pst: -36.0,
        pc: 816.0,
        ec: 129025.0,
        ect: -63.0,
        es: 367.0,
    },
    Term {
        n: [0, -1, 2, -2, 2],
        ps: 215829.0,
        pst: -494.0,
        pc: 111.0,
        ec: -95929.0,
        ect: 299.0,
        es: 132.0,
    },
    Term {
        n: [0, 0, 2, -2, 1],
        ps: 128227.0,
        pst: 137.0,
        pc: 181.0,
        ec: -68982.0,
        ect: -9.0,
        es: 39.0,
    },
    Term {
        n: [-1, 0, 2, 0, 2],
        ps: 123457.0,
        pst: 11.0,
        pc: 19.0,
        ec: -53311.0,
        ect: 32.0,
        es: -4.0,
    },
    Term {
        n: [-1, 0, 0, 2, 0],
        ps: 156994.0,
        pst: 10.0,
        pc: -168.0,
        ec: -1235.0,
        ect: 0.0,
        es: 82.0,
    },
    Term {
        n: [1, 0, 0, 0, 1],
        ps: 63110.0,
        pst: 63.0,
        pc: 27.0,
        ec: -33228.0,
        ect: 0.0,
        es: -9.0,
    },
    Term {
        n: [-1, 0, 0, 0, 1],
        ps: -57976.0,
        pst: -63.0,
        pc: -189.0,
        ec: 31429.0,
        ect: 0.0,
        es: -75.0,
    },
    Term {
        n: [-1, 0, 2, 2, 2],
        ps: -59641.0,
        pst: -11.0,
        pc: 149.0,
        ec: 25543.0,
        ect: -11.0,
        es: 66.0,
    },
    Term {
        n: [1, 0, 2, 0, 1],
        ps: -51613.0,
        pst: -42.0,
        pc: 129.0,
        ec: 26366.0,
        ect: 0.0,
        es: 78.0,
    },
    Term {
        n: [-2, 0, 2, 0, 1],
        ps: 45893.0,
        pst: 50.0,
        pc: 31.0,
        ec: -24236.0,
        ect: -10.0,
        es: 20.0,
    },
    Term {
        n: [0, 0, 0, 2, 0],
        ps: 63384.0,
        pst: 11.0,
        pc: -150.0,
        ec: -1220.0,
        ect: 0.0,
        es: 29.0,
    },
    Term {
        n: [0, 0, 2, 2, 2],
        ps: -38571.0,
        pst: -1.0,
        pc: 158.0,
        ec: 16452.0,
        ect: -11.0,
        es: 68.0,
    },
    Term {
        n: [0, -2, 2, -2, 2],
        ps: 32481.0,
        pst: 0.0,
        pc: 0.0,
        ec: -13870.0,
        ect: 0.0,
        es: 0.0,
    },
    Term {
        n: [-2, 0, 0, 2, 0],
        ps: -47722.0,
        pst: 0.0,
        pc: -18.0,
        ec: 477.0,
        ect: 0.0,
        es: -25.0,
    },
    Term {
        n: [2, 0, 2, 0, 2],
        ps: -31046.0,
        pst: -1.0,
        pc: 131.0,
        ec: 13238.0,
        ect: -11.0,
        es: 59.0,
    },
    Term {
        n: [1, 0, 2, -2, 2],
        ps: 28593.0,
        pst: 0.0,
        pc: -1.0,
        ec: -12338.0,
        ect: 10.0,
        es: -3.0,
    },
    Term {
        n: [-1, 0, 2, 0, 1],
        ps: 20441.0,
        pst: 21.0,
        pc: 10.0,
        ec: -10758.0,
        ect: 0.0,
        es: -3.0,
    },
    Term {
        n: [2, 0, 0, 0, 0],
        ps: 29243.0,
        pst: 0.0,
        pc: -74.0,
        ec: -609.0,
        ect: 0.0,
        es: 13.0,
    },
    Term {
        n: [0, 0, 2, 0, 0],
        ps: 25887.0,
        pst: 0.0,
        pc: -66.0,
        ec: -550.0,
        ect: 0.0,
        es: 11.0,
    },
    Term {
        n: [0, 1, 0, 0, 1],
        ps: -14053.0,
        pst: -25.0,
        pc: 79.0,
        ec: 8551.0,
        ect: -2.0,
        es: -45.0,
    },
    Term {
        n: [-1, 0, 0, 2, 1],
        ps: 15164.0,
        pst: 10.0,
        pc: 11.0,
        ec: -8001.0,
        ect: 0.0,
        es: -1.0,
    },
    Term {
        n: [0, 2, 2, -2, 2],
        ps: -15794.0,
        pst: 72.0,
        pc: -16.0,
        ec: 6850.0,
        ect: -42.0,
        es: -5.0,
    },
    Term {
        n: [0, 0, -2, 2, 0],
        ps: 21783.0,
        pst: 0.0,
        pc: 13.0,
        ec: -167.0,
        ect: 0.0,
        es: 13.0,
    },
    Term {
        n: [1, 0, 0, -2, 1],
        ps: -12873.0,
        pst: -10.0,
        pc: -37.0,
        ec: 6953.0,
        ect: 0.0,
        es: -14.0,
    },
    Term {
        n: [0, -1, 0, 0, 1],
        ps: -12654.0,
        pst: 11.0,
        pc: 63.0,
        ec: 6415.0,
        ect: 0.0,
        es: 26.0,
    },
    Term {
        n: [-1, 0, 2, 2, 1],
        ps: -10204.0,
        pst: 0.0,
        pc: 25.0,
        ec: 5222.0,
        ect: 0.0,
        es: 15.0,
    },
    Term {
        n: [0, 2, 0, 0, 0],
        ps: 16707.0,
        pst: -85.0,
        pc: -10.0,
        ec: 168.0,
        ect: -1.0,
        es: 10.0,
    },
    Term {
        n: [1, 0, 2, 2, 2],
        ps: -7691.0,
        pst: 0.0,
        pc: 44.0,
        ec: 3268.0,
        ect: 0.0,
        es: 19.0,
    },
    Term {
        n: [-2, 0, 2, 0, 0],
        ps: -11024.0,
        pst: 0.0,
        pc: -14.0,
        ec: 104.0,
        ect: 0.0,
        es: 2.0,
    },
    Term {
        n: [0, 1, 2, 0, 2],
        ps: 7566.0,
        pst: -21.0,
        pc: -11.0,
        ec: -3250.0,
        ect: 0.0,
        es: -5.0,
    },
    Term {
        n: [0, 0, 2, 2, 1],
        ps: -6637.0,
        pst: -11.0,
        pc: 25.0,
        ec: 3353.0,
        ect: 0.0,
        es: 14.0,
    },
    Term {
        n: [0, -1, 2, 0, 2],
        ps: -7141.0,
        pst: 21.0,
        pc: 8.0,
        ec: 3070.0,
        ect: 0.0,
        es: 4.0,
    },
    Term {
        n: [0, 0, 0, 2, 1],
        ps: -6302.0,
        pst: -11.0,
        pc: 2.0,
        ec: 3272.0,
        ect: 0.0,
        es: 4.0,
    },
    Term {
        n: [1, 0, 2, -2, 1],
        ps: 5800.0,
        pst: 10.0,
        pc: 2.0,
        ec: -3045.0,
        ect: 0.0,
        es: -1.0,
    },
    Term {
        n: [2, 0, 2, -2, 2],
        ps: 6443.0,
        pst: 0.0,
        pc: -7.0,
        ec: -2768.0,
        ect: 0.0,
        es: -4.0,
    },
    Term {
        n: [-2, 0, 0, 2, 1],
        ps: -5774.0,
        pst: -11.0,
        pc: -15.0,
        ec: 3041.0,
        ect: 0.0,
        es: -5.0,
    },
    Term {
        n: [2, 0, 2, 0, 1],
        ps: -5350.0,
        pst: 0.0,
        pc: 21.0,
        ec: 2695.0,
        ect: 0.0,
        es: 12.0,
    },
    Term {
        n: [0, -1, 2, -2, 1],
        ps: -4752.0,
        pst: -11.0,
        pc: -3.0,
        ec: 2719.0,
        ect: 0.0,
        es: -3.0,
    },
    Term {
        n: [0, 0, 0, -2, 1],
        ps: -4940.0,
        pst: -11.0,
        pc: -21.0,
        ec: 2720.0,
        ect: 0.0,
        es: -9.0,
    },
    Term {
        n: [-1, -1, 0, 2, 0],
        ps: 7350.0,
        pst: 0.0,
        pc: -8.0,
        ec: -51.0,
        ect: 0.0,
        es: 4.0,
    },
    Term {
        n: [2, 0, 0, -2, 1],
        ps: 4065.0,
        pst: 0.0,
        pc: 6.0,
        ec: -2206.0,
        ect: 0.0,
        es: 1.0,
    },
    Term {
        n: [1, 0, 0, 2, 0],
        ps: 6579.0,
        pst: 0.0,
        pc: -24.0,
        ec: -199.0,
        ect: 0.0,
        es: 2.0,
    },
    Term {
        n: [0, 1, 2, -2, 1],
        ps: 3579.0,
        pst: 0.0,
        pc: 5.0,
        ec: -1900.0,
        ect: 0.0,
        es: 1.0,
    },
    Term {
        n: [1, -1, 0, 0, 0],
        ps: 4725.0,
        pst: 0.0,
        pc: -6.0,
        ec: -41.0,
        ect: 0.0,
        es: 3.0,
    },
    Term {
        n: [-2, 0, 2, 0, 2],
        ps: -3075.0,
        pst: 0.0,
        pc: -2.0,
        ec: 1313.0,
        ect: 0.0,
        es: -1.0,
    },
    Term {
        n: [3, 0, 2, 0, 2],
        ps: -2904.0,
        pst: 0.0,
        pc: 15.0,
        ec: 1233.0,
        ect: 0.0,
        es: 7.0,
    },
    Term {
        n: [0, -1, 0, 2, 0],
        ps: 4348.0,
        pst: 0.0,
        pc: -10.0,
        ec: -81.0,
        ect: 0.0,
        es: 2.0,
    },
    Term {
        n: [1, -1, 2, 0, 2],
        ps: -2878.0,
        pst: 0.0,
        pc: 8.0,
        ec: 1232.0,
        ect: 0.0,
        es: 4.0,
    },
    Term {
        n: [0, 0, 0, 1, 0],
        ps: -4230.0,
        pst: 0.0,
        pc: 5.0,
        ec: -20.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [-1, -1, 2, 2, 2],
        ps: -2819.0,
        pst: 0.0,
        pc: 7.0,
        ec: 1207.0,
        ect: 0.0,
        es: 3.0,
    },
    Term {
        n: [-1, 0, 2, 0, 0],
        ps: -4056.0,
        pst: 0.0,
        pc: 5.0,
        ec: 40.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [0, -1, 2, 2, 2],
        ps: -2647.0,
        pst: 0.0,
        pc: 11.0,
        ec: 1129.0,
        ect: 0.0,
        es: 5.0,
    },
    Term {
        n: [-2, 0, 0, 0, 1],
        ps: -2294.0,
        pst: 0.0,
        pc: -10.0,
        ec: 1266.0,
        ect: 0.0,
        es: -4.0,
    },
    Term {
        n: [1, 1, 2, 0, 2],
        ps: 2481.0,
        pst: 0.0,
        pc: -7.0,
        ec: -1062.0,
        ect: 0.0,
        es: -3.0,
    },
    Term {
        n: [2, 0, 0, 0, 1],
        ps: 2179.0,
        pst: 0.0,
        pc: -2.0,
        ec: -1129.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [-1, 1, 0, 1, 0],
        ps: 3276.0,
        pst: 0.0,
        pc: 1.0,
        ec: -9.0,
        ect: 0.0,
        es: 0.0,
    },
    Term {
        n: [1, 1, 0, 0, 0],
        ps: -3389.0,
        pst: 0.0,
        pc: 5.0,
        ec: 35.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [1, 0, 2, 0, 0],
        ps: 3339.0,
        pst: 0.0,
        pc: -13.0,
        ec: -107.0,
        ect: 0.0,
        es: 1.0,
    },
    Term {
        n: [-1, 0, 2, -2, 1],
        ps: -1987.0,
        pst: 0.0,
        pc: -6.0,
        ec: 1073.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [1, 0, 0, 0, 2],
        ps: -1981.0,
        pst: 0.0,
        pc: 0.0,
        ec: 854.0,
        ect: 0.0,
        es: 0.0,
    },
    Term {
        n: [-1, 0, 0, 1, 0],
        ps: 4026.0,
        pst: 0.0,
        pc: -353.0,
        ec: -553.0,
        ect: 0.0,
        es: -139.0,
    },
    Term {
        n: [0, 0, 2, 1, 2],
        ps: 1660.0,
        pst: 0.0,
        pc: -5.0,
        ec: -710.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [-1, 0, 2, 4, 2],
        ps: -1521.0,
        pst: 0.0,
        pc: 9.0,
        ec: 647.0,
        ect: 0.0,
        es: 4.0,
    },
    Term {
        n: [-1, 1, 0, 1, 1],
        ps: 1314.0,
        pst: 0.0,
        pc: 0.0,
        ec: -700.0,
        ect: 0.0,
        es: 0.0,
    },
    Term {
        n: [0, -2, 2, -2, 1],
        ps: -1283.0,
        pst: 0.0,
        pc: 0.0,
        ec: 672.0,
        ect: 0.0,
        es: 0.0,
    },
    Term {
        n: [1, 0, 2, 2, 1],
        ps: -1331.0,
        pst: 0.0,
        pc: 8.0,
        ec: 663.0,
        ect: 0.0,
        es: 4.0,
    },
    Term {
        n: [-2, 0, 2, 2, 2],
        ps: 1383.0,
        pst: 0.0,
        pc: -2.0,
        ec: -594.0,
        ect: 0.0,
        es: -2.0,
    },
    Term {
        n: [-1, 0, 0, 0, 2],
        ps: 1405.0,
        pst: 0.0,
        pc: 4.0,
        ec: -610.0,
        ect: 0.0,
        es: 2.0,
    },
    Term {
        n: [1, 1, 2, -2, 2],
        ps: 1290.0,
        pst: 0.0,
        pc: 0.0,
        ec: -556.0,
        ect: 0.0,
        es: 0.0,
    },
];

/// Вычисляет нутацию IAU 2000B для момента TT (одиночный вызов).
pub fn nutation_iau2000b(tt: JulianDate<Tt>) -> Result<Nutation, Error> {
    let mut out = [Nutation::new(0.0, 0.0)?; 1];
    nutations_iau2000b(&[tt], &mut out)?;
    Ok(out[0])
}

/// Пакетно вычисляет нутацию IAU 2000B для последовательности моментов TT.
///
/// Использует SIMD-ядра `genitura-kernels` для нормализации градусов и
/// вычисления `sin`/`cos` аргументов; результат совпадает со скалярным
/// путём в пределах тестового допуска.
pub fn nutations_iau2000b(times: &[JulianDate<Tt>], out: &mut [Nutation]) -> Result<(), Error> {
    if times.len() != out.len() {
        return Err(Error::Input(InputError::InvalidValue {
            field: "nutations_iau2000b",
            message: "times and out must have equal length",
        }));
    }
    if times.is_empty() {
        return Ok(());
    }
    let mut jd_tt = Vec::with_capacity(times.len());
    for &tt in times {
        validate_tt_range(tt)?;
        jd_tt.push(tt.to_jd());
    }

    let n = times.len();
    let kernels = Kernels::detect();
    let mut t_cent = vec![0.0_f64; n];
    let mut el = vec![0.0_f64; n];
    let mut elp = vec![0.0_f64; n];
    let mut f = vec![0.0_f64; n];
    let mut d = vec![0.0_f64; n];
    let mut om = vec![0.0_f64; n];
    for index in 0..n {
        let t = (jd_tt[index] - 2_451_545.0) / 36_525.0;
        t_cent[index] = t;
        el[index] = fundamental_argument_degrees(485_868.249_036, 1_717_915_923.217_8, t)?;
        elp[index] = fundamental_argument_degrees(1_287_104.793_05, 129_596_581.048_1, t)?;
        f[index] = fundamental_argument_degrees(335_779.526_232, 1_739_527_262.847_8, t)?;
        d[index] = fundamental_argument_degrees(1_072_260.703_69, 1_602_961_601.209, t)?;
        om[index] = fundamental_argument_degrees(450_160.398_036, -6_962_890.543_1, t)?;
    }

    let mut dp = vec![0.0_f64; n];
    let mut de = vec![0.0_f64; n];
    let mut arg_deg = vec![0.0_f64; n];
    let mut arg_norm = vec![0.0_f64; n];
    let mut arg_rad = vec![0.0_f64; n];
    let mut sin_values = vec![0.0_f64; n];
    let mut cos_values = vec![0.0_f64; n];

    for term in &NUTATION_TERMS {
        for index in 0..n {
            arg_deg[index] = f64::from(term.n[0]) * el[index]
                + f64::from(term.n[1]) * elp[index]
                + f64::from(term.n[2]) * f[index]
                + f64::from(term.n[3]) * d[index]
                + f64::from(term.n[4]) * om[index];
        }
        kernels
            .normalize_degrees_360(&arg_deg, &mut arg_norm)
            .map_err(kernel_error)?;
        for index in 0..n {
            arg_rad[index] = arg_norm[index] * DEG_TO_RAD;
        }
        kernels
            .sin_cos_radians(&arg_rad, &mut sin_values, &mut cos_values)
            .map_err(kernel_error)?;
        for index in 0..n {
            let t = t_cent[index];
            dp[index] += (term.ps + term.pst * t) * sin_values[index] + term.pc * cos_values[index];
            de[index] += (term.ec + term.ect * t) * cos_values[index] + term.es * sin_values[index];
        }
    }

    // Единицы коэффициентов: 0.1 микросекунды дуги = 1e-7 угловой секунды.
    let unit_to_rad = ARCSEC_TO_RAD / 1.0e7;
    // Планетарные bias-поправки IAU 2000B (Luzum 2001), mas -> rad.
    let dpsi_planetary = -0.135 * ARCSEC_TO_RAD / 1000.0;
    let deps_planetary = 0.388 * ARCSEC_TO_RAD / 1000.0;

    for index in 0..n {
        out[index] = Nutation::new(
            dp[index] * unit_to_rad + dpsi_planetary,
            de[index] * unit_to_rad + deps_planetary,
        )?;
    }
    Ok(())
}

fn fundamental_argument_degrees(
    a0_arcsec: f64,
    rate_arcsec_per_century: f64,
    t: f64,
) -> Result<f64, Error> {
    let arcsec = (a0_arcsec + rate_arcsec_per_century * t).rem_euclid(1_296_000.0);
    let degrees = arcsec / 3600.0;
    crate::math::normalize_degrees_360(degrees)
}

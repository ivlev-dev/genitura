//! Сударшана-чакра: три колеса домов от Лагны, Луны и Солнца
//! (`docs/conventions/vedic.md` §7.1).
//!
//! Сударшана-карта строится по сидерической D-1 карте: для каждой из трёх
//! опор (Лагна — тело, Луна — ум, Солнце — душа) дома `1..=12` считаются
//! целознаково:
//! `sign_from_reference(h) = (reference_sign + h − 1) mod 12`.
//! Один и тот же знак получает разные номера домов в трёх колёсах; каждая
//! точка D-1 карты хранит знак и три номера дома.
//!
//! Сударшана-даша в v0.2-B не реализуется: это прогнозный слой с
//! неоднозначным выбором опоры (`vedic.md` §7.2, §12.13), отложенный на
//! последующий этап.

use genitura_chart::NatalChart;
use genitura_core::{ChartPoint, Error, HouseNumber, InputError, Sign};

use crate::chart::{VedicChart, VedicOptions};
use crate::{sign_from_index, sign_index};

/// Опорное колесо Сударшана-карты.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SudarshanaWheel {
    /// Внутреннее колесо от знака Лагны (тело).
    Lagna,
    /// Среднее колесо от знака Луны (ум).
    Moon,
    /// Внешнее колесо от знака Солнца (душа).
    Sun,
}

impl SudarshanaWheel {
    /// Все три колеса в каноническом порядке `[Lagna, Moon, Sun]`.
    pub const ALL: [SudarshanaWheel; 3] = [Self::Lagna, Self::Moon, Self::Sun];

    /// Индекс колеса `0..3`.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Lagna => 0,
            Self::Moon => 1,
            Self::Sun => 2,
        }
    }

    /// Каноническое имя колеса.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Lagna => "Lagna",
            Self::Moon => "Moon",
            Self::Sun => "Sun",
        }
    }
}

/// Положение точки D-1 карты в трёх колёсах Сударшана-карты.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SudarshanaPoint {
    point: ChartPoint,
    sign: Sign,
    houses: [HouseNumber; 3],
}

impl SudarshanaPoint {
    /// Исходная точка карты.
    #[must_use]
    pub fn point(&self) -> ChartPoint {
        self.point
    }

    /// Сидерический знак D-1.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Номер дома в указанном колесе (`1..=12`).
    #[must_use]
    pub fn house(&self, wheel: SudarshanaWheel) -> HouseNumber {
        self.houses[wheel.index()]
    }

    /// Три номера дома в порядке `[Lagna, Moon, Sun]`.
    #[must_use]
    pub fn houses(&self) -> [HouseNumber; 3] {
        self.houses
    }

    /// Дом от Лагны.
    #[must_use]
    pub fn house_from_lagna(&self) -> HouseNumber {
        self.houses[0]
    }

    /// Дом от Луны.
    #[must_use]
    pub fn house_from_moon(&self) -> HouseNumber {
        self.houses[1]
    }

    /// Дом от Солнца.
    #[must_use]
    pub fn house_from_sun(&self) -> HouseNumber {
        self.houses[2]
    }
}

/// Сударшана-карта: три колеса домов и положения всех точек D-1.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SudarshanaChartRaw", into = "SudarshanaChartRaw")
)]
pub struct SudarshanaChart {
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    wheels: [[Sign; 12]; 3],
    points: Vec<SudarshanaPoint>,
}

fn reference_sign(
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    wheel: SudarshanaWheel,
) -> Sign {
    match wheel {
        SudarshanaWheel::Lagna => lagna_sign,
        SudarshanaWheel::Moon => moon_sign,
        SudarshanaWheel::Sun => sun_sign,
    }
}

fn wheel_for(reference: Sign) -> [Sign; 12] {
    let start = sign_index(reference);
    std::array::from_fn(|index| {
        sign_from_index((start + u8::try_from(index).expect("index fits in u8")) % 12)
    })
}

fn house_of(sign: Sign, reference: Sign) -> HouseNumber {
    let distance = (sign_index(sign) + 12 - sign_index(reference)) % 12;
    HouseNumber::new(distance + 1).expect("whole-sign house is in 1..=12")
}

impl SudarshanaChart {
    /// Строит Сударшана-карту из явных знаков Лагны/Луны/Солнца и точек
    /// (чистое ядро без астрономии).
    #[must_use]
    pub fn from_signs(
        lagna_sign: Sign,
        moon_sign: Sign,
        sun_sign: Sign,
        points: &[(ChartPoint, Sign)],
    ) -> Self {
        let lagna_wheel = wheel_for(lagna_sign);
        let moon_wheel = wheel_for(moon_sign);
        let sun_wheel = wheel_for(sun_sign);
        let sudarshana_points = points
            .iter()
            .map(|&(point, sign)| SudarshanaPoint {
                point,
                sign,
                houses: [
                    house_of(sign, lagna_sign),
                    house_of(sign, moon_sign),
                    house_of(sign, sun_sign),
                ],
            })
            .collect();
        Self {
            lagna_sign,
            moon_sign,
            sun_sign,
            wheels: [lagna_wheel, moon_wheel, sun_wheel],
            points: sudarshana_points,
        }
    }

    /// Строит Сударшана-карту из сидерической D-1 [`VedicChart`].
    ///
    /// # Ошибки
    ///
    /// Если в карте отсутствует Луна или Солнце, возвращается
    /// [`Error::Input`] с полем `moon`/`sun`.
    pub fn from_vedic(chart: &VedicChart) -> Result<Self, Error> {
        let moon = chart
            .point(ChartPoint::Body(genitura_core::Body::Moon))
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "moon",
                message: "Moon position is required for Sudarshana chart",
            }))?;
        let sun = chart
            .point(ChartPoint::Body(genitura_core::Body::Sun))
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "sun",
                message: "Sun position is required for Sudarshana chart",
            }))?;
        let points: Vec<(ChartPoint, Sign)> = chart
            .points()
            .iter()
            .map(|point| (point.point(), point.sign()))
            .collect();
        Ok(Self::from_signs(
            chart.lagna_sign(),
            moon.sign(),
            sun.sign(),
            &points,
        ))
    }

    /// Строит Сударшана-карту из натальной карты.
    ///
    /// Тропическая карта отклоняется через [`VedicChart::from_natal`] с
    /// [`Error::Input`] и полем `zodiac`: Сударшана-карта требует
    /// сидерических D-1 знаков.
    pub fn from_natal(chart: &NatalChart) -> Result<Self, Error> {
        let vedic = VedicChart::from_natal(chart, VedicOptions::default())?;
        Self::from_vedic(&vedic)
    }

    /// Знак Лагны (опора колеса `Lagna`).
    #[must_use]
    pub fn lagna_sign(&self) -> Sign {
        self.lagna_sign
    }

    /// Знак Луны (опора колеса `Moon`).
    #[must_use]
    pub fn moon_sign(&self) -> Sign {
        self.moon_sign
    }

    /// Знак Солнца (опора колеса `Sun`).
    #[must_use]
    pub fn sun_sign(&self) -> Sign {
        self.sun_sign
    }

    /// Опора (знак 1-го дома) указанного колеса.
    #[must_use]
    pub fn reference_sign(&self, wheel: SudarshanaWheel) -> Sign {
        reference_sign(self.lagna_sign, self.moon_sign, self.sun_sign, wheel)
    }

    /// Знаки домов `1..=12` указанного колеса.
    #[must_use]
    pub fn wheel(&self, wheel: SudarshanaWheel) -> [Sign; 12] {
        self.wheels[wheel.index()]
    }

    /// Все три колеса в порядке `[Lagna, Moon, Sun]`.
    #[must_use]
    pub fn wheels(&self) -> &[[Sign; 12]; 3] {
        &self.wheels
    }

    /// Знак дома `house` в указанном колесе.
    #[must_use]
    pub fn sign_in_house(&self, wheel: SudarshanaWheel, house: HouseNumber) -> Sign {
        self.wheels[wheel.index()][usize::from(house.get()) - 1]
    }

    /// Номер дома знака `sign` в указанном колесе.
    #[must_use]
    pub fn house_of_sign(&self, wheel: SudarshanaWheel, sign: Sign) -> HouseNumber {
        house_of(sign, self.reference_sign(wheel))
    }

    /// Три знака, объединённые домом `house`: `[от Лагны, от Луны, от Солнца]`.
    #[must_use]
    pub fn house_signs(&self, house: HouseNumber) -> [Sign; 3] {
        let index = usize::from(house.get()) - 1;
        [
            self.wheels[0][index],
            self.wheels[1][index],
            self.wheels[2][index],
        ]
    }

    /// Все точки D-1 карты в порядке [`VedicChart::points`].
    #[must_use]
    pub fn points(&self) -> &[SudarshanaPoint] {
        &self.points
    }

    /// Положение точки в трёх колёсах.
    #[must_use]
    pub fn point(&self, point: ChartPoint) -> Option<&SudarshanaPoint> {
        self.points.iter().find(|item| item.point == point)
    }

    /// Итерирует точки Сударшана-карты.
    pub fn iter(&self) -> impl Iterator<Item = &SudarshanaPoint> {
        self.points.iter()
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SudarshanaChartRaw {
    lagna_sign: Sign,
    moon_sign: Sign,
    sun_sign: Sign,
    wheels: [[Sign; 12]; 3],
    points: Vec<SudarshanaPoint>,
}

#[cfg(feature = "serde")]
impl From<SudarshanaChart> for SudarshanaChartRaw {
    fn from(chart: SudarshanaChart) -> Self {
        Self {
            lagna_sign: chart.lagna_sign,
            moon_sign: chart.moon_sign,
            sun_sign: chart.sun_sign,
            wheels: chart.wheels,
            points: chart.points,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SudarshanaChartRaw> for SudarshanaChart {
    type Error = Error;

    fn try_from(raw: SudarshanaChartRaw) -> Result<Self, Self::Error> {
        let expected_wheels = [
            wheel_for(raw.lagna_sign),
            wheel_for(raw.moon_sign),
            wheel_for(raw.sun_sign),
        ];
        if raw.wheels != expected_wheels {
            return Err(Error::Input(InputError::InvalidValue {
                field: "sudarshana_chart",
                message: "wheels do not match reference signs",
            }));
        }
        let mut seen: Vec<ChartPoint> = Vec::with_capacity(raw.points.len());
        for point in &raw.points {
            let expected_houses = [
                house_of(point.sign, raw.lagna_sign),
                house_of(point.sign, raw.moon_sign),
                house_of(point.sign, raw.sun_sign),
            ];
            if point.houses != expected_houses {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "sudarshana_chart",
                    message: "point houses do not match point sign and wheels",
                }));
            }
            if seen.contains(&point.point) {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "sudarshana_chart",
                    message: "duplicate chart point",
                }));
            }
            seen.push(point.point);
        }
        Ok(SudarshanaChart {
            lagna_sign: raw.lagna_sign,
            moon_sign: raw.moon_sign,
            sun_sign: raw.sun_sign,
            wheels: raw.wheels,
            points: raw.points,
        })
    }
}

/// Синоним [`SudarshanaChart::from_vedic`].
pub fn sudarshana_chart(chart: &VedicChart) -> Result<SudarshanaChart, Error> {
    SudarshanaChart::from_vedic(chart)
}

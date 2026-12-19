//! [`VedicChart`] — удобное статическое ведическое представление над
//! сидерической [`NatalChart`] (`docs/conventions/vedic.md` §11).
//!
//! Слой не дублирует астрономию: сидерические долготы, узлы, углы и жребии
//! берутся из готовой `NatalChart`. Требуется сидерический зодиак
//! (`Zodiac::Sidereal(_)`); тропическая карта даёт [`Error::Input`] с полем
//! `zodiac`.
//!
//! Дома — целознаковые (Whole Sign): знак Лагны (сидерический ASC) — 1-й дом,
//! дом знака `S` равен `((S − Lagna) mod 12) + 1`. Дома дробных систем из
//! `NatalChart` здесь не используются.
//!
//! # Приватность
//!
//! [`VedicChart`] и [`VedicPoint`] содержат результат карты (сидерические
//! долготы, накшатры, варги) и могут рассматриваться как персональные данные
//! при логировании или сериализации.

use genitura_chart::NatalChart;
use genitura_core::{
    Body, ChartPoint, EclipticLatitude, EclipticLongitude, Error, HouseNumber, InputError, Motion,
    Node, Sign, Zodiac,
};
use genitura_time::Moment;

#[cfg(feature = "serde")]
use crate::drishti::NodeAspectScheme;
use crate::drishti::{
    Graha, VedicAspectOptions, graha_drishti_signs_for_graha, rashi_drishti_signs,
};
use crate::nakshatra::{NakshatraPosition, NakshatraScheme, nakshatra_position_with_scheme};
use crate::sign_from_index;
use crate::varga::{Varga, VargaOptions, VargaPosition, varga_position_with_options};

/// Настройки ведического представления карты.
///
/// Поля приватные; используйте [`Default`] и `with_*`-сеттеры. Структура
/// расширяема: новые школьные опции v0.2-B/v0.3 будут добавляться сюда без
/// ломки существующих вызовов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VedicOptions {
    nakshatra: NakshatraScheme,
    varga: VargaOptions,
    aspects: VedicAspectOptions,
}

impl Default for VedicOptions {
    fn default() -> Self {
        Self {
            nakshatra: NakshatraScheme::Nakshatra27,
            varga: VargaOptions::default(),
            aspects: VedicAspectOptions::default(),
        }
    }
}

impl From<&VedicOptions> for VedicOptions {
    fn from(value: &VedicOptions) -> Self {
        *value
    }
}

impl VedicOptions {
    /// Опции по умолчанию: накшатры 27, стандарт Парашары для варг, узлы
    /// `SeventhOnly`, раши-дришти выключены.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Схема накшатр.
    #[must_use]
    pub fn nakshatra(self) -> NakshatraScheme {
        self.nakshatra
    }

    /// Заменяет схему накшатр.
    #[must_use]
    pub fn with_nakshatra(mut self, scheme: NakshatraScheme) -> Self {
        self.nakshatra = scheme;
        self
    }

    /// Настройки варг.
    #[must_use]
    pub fn varga(self) -> VargaOptions {
        self.varga
    }

    /// Заменяет настройки варг.
    #[must_use]
    pub fn with_varga(mut self, options: impl Into<VargaOptions>) -> Self {
        self.varga = options.into();
        self
    }

    /// Настройки дришти.
    #[must_use]
    pub fn aspects(self) -> VedicAspectOptions {
        self.aspects
    }

    /// Заменяет настройки дришти.
    #[must_use]
    pub fn with_aspects(mut self, options: impl Into<VedicAspectOptions>) -> Self {
        self.aspects = options.into();
        self
    }
}

/// Дополнительные эфемеридные сведения о точке карты, которые нужны
/// численным слоям (Шадбала): широта, расстояние, скорость по долготе и
/// направление движения.
///
/// `VedicChart::from_natal` заполняет эти поля из [`genitura_core::PointPosition`],
/// если они там присутствуют. Синтетические карты
/// ([`VedicChart::from_placements`]) по умолчанию их не имеют; их можно
/// задать явно через [`VedicChart::with_point_ephemeris`].
///
/// Поля приватные; используйте `with_*`-сеттеры. `distance_au` должно быть
/// конечным и `>= 0`, `speed_deg_per_day` — конечной скоростью долготы в
/// градусах в сутки (отрицательная — ретроградное движение).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PointEphemeris {
    latitude: Option<EclipticLatitude>,
    distance_au: Option<f64>,
    speed_deg_per_day: Option<f64>,
    motion: Option<Motion>,
}

impl PointEphemeris {
    /// Пустые эфемеридные сведения.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Задаёт эклиптическую широту.
    #[must_use]
    pub fn with_latitude(mut self, latitude: Option<EclipticLatitude>) -> Self {
        self.latitude = latitude;
        self
    }

    /// Задаёт расстояние в астрономических единицах.
    #[must_use]
    pub fn with_distance_au(mut self, distance_au: Option<f64>) -> Self {
        self.distance_au = distance_au;
        self
    }

    /// Задаёт скорость изменения долготы в градусах в сутки.
    #[must_use]
    pub fn with_speed_deg_per_day(mut self, speed_deg_per_day: Option<f64>) -> Self {
        self.speed_deg_per_day = speed_deg_per_day;
        self
    }

    /// Задаёт направление движения.
    #[must_use]
    pub fn with_motion(mut self, motion: Option<Motion>) -> Self {
        self.motion = motion;
        self
    }

    /// Эклиптическая широта, если известна.
    #[must_use]
    pub fn latitude(self) -> Option<EclipticLatitude> {
        self.latitude
    }

    /// Расстояние в астрономических единицах, если известно.
    #[must_use]
    pub fn distance_au(self) -> Option<f64> {
        self.distance_au
    }

    /// Скорость изменения долготы в градусах в сутки, если известна.
    #[must_use]
    pub fn speed_deg_per_day(self) -> Option<f64> {
        self.speed_deg_per_day
    }

    /// Направление движения, если известно.
    #[must_use]
    pub fn motion(self) -> Option<Motion> {
        self.motion
    }

    fn validated(self) -> Result<Self, Error> {
        let distance_au = match self.distance_au {
            Some(distance) => {
                if !distance.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "vedic_point.distance_au",
                    }));
                }
                if distance < 0.0 {
                    return Err(Error::Input(InputError::OutOfRange {
                        field: "vedic_point.distance_au",
                    }));
                }
                Some(if distance == 0.0 { 0.0 } else { distance })
            }
            None => None,
        };
        let speed_deg_per_day = match self.speed_deg_per_day {
            Some(speed) => {
                if !speed.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "vedic_point.speed_deg_per_day",
                    }));
                }
                Some(if speed == 0.0 { 0.0 } else { speed })
            }
            None => None,
        };
        Ok(Self {
            latitude: self.latitude,
            distance_au,
            speed_deg_per_day,
            motion: self.motion,
        })
    }
}

/// Ведическая точка карты: D1-долгота/знак/дом, накшатра, все 16 варг и
/// вычисленные дришти (плюс, если доступны, эфемеридные сведения).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VedicPointRaw", into = "VedicPointRaw")
)]
pub struct VedicPoint {
    point: ChartPoint,
    longitude: EclipticLongitude,
    sign: Sign,
    house: HouseNumber,
    nakshatra: NakshatraPosition,
    vargas: [VargaPosition; 16],
    graha: Option<Graha>,
    graha_drishti: [bool; 12],
    rashi_drishti: Option<[bool; 12]>,
    latitude: Option<EclipticLatitude>,
    distance_au: Option<f64>,
    speed_deg_per_day: Option<f64>,
    motion: Option<Motion>,
}

impl VedicPoint {
    /// Исходная точка [`ChartPoint`].
    #[must_use]
    pub fn point(&self) -> ChartPoint {
        self.point
    }

    /// Сидерическая долгота D1.
    #[must_use]
    pub fn longitude(&self) -> EclipticLongitude {
        self.longitude
    }

    /// Сидерический знак D1.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Номер дома в целознаковой (Whole Sign) модели `1..=12`.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Накшатра и пада точки.
    #[must_use]
    pub fn nakshatra(&self) -> NakshatraPosition {
        self.nakshatra
    }

    /// Положение во всех 16 варгах (индексы соответствуют [`Varga::ALL`]).
    #[must_use]
    pub fn vargas(&self) -> &[VargaPosition; 16] {
        &self.vargas
    }

    /// Положение в указанной варге.
    #[must_use]
    pub fn varga_position(&self, varga: Varga) -> VargaPosition {
        self.vargas[varga.index()]
    }

    /// Знак в указанной варге.
    #[must_use]
    pub fn varga_sign(&self, varga: Varga) -> Sign {
        self.varga_position(varga).sign()
    }

    /// Граха, соответствующая точке (7 планет и узлы); для углов, жребиев,
    /// Лилит и внешних планет — `None`.
    #[must_use]
    pub fn graha(&self) -> Option<Graha> {
        self.graha
    }

    /// Знаки, аспектируемые точкой по граха-дришти (массив по знакам
    /// `0..12`); для не-грах — все `false`.
    #[must_use]
    pub fn graha_drishti_signs(&self) -> [bool; 12] {
        self.graha_drishti
    }

    /// Аспектирует ли точка граха-дришти указанный знак.
    #[must_use]
    pub fn aspects_sign(&self, to_sign: Sign) -> bool {
        self.graha_drishti[usize::from(u8::from(to_sign))]
    }

    /// Знаки, аспектируемые знаком точки по джаймини-раши-дришти, если
    /// раши-дришти были включены в [`VedicOptions`].
    #[must_use]
    pub fn rashi_drishti_signs(&self) -> Option<[bool; 12]> {
        self.rashi_drishti
    }

    /// Аспектирует ли знак точки целевой знак по раши-дришти (если включено).
    #[must_use]
    pub fn rashi_aspects_sign(&self, to_sign: Sign) -> Option<bool> {
        self.rashi_drishti
            .map(|mask| mask[usize::from(u8::from(to_sign))])
    }

    /// Эклиптическая широта точки, если была доступна в исходной карте.
    #[must_use]
    pub fn latitude(&self) -> Option<EclipticLatitude> {
        self.latitude
    }

    /// Расстояние точки от Земли в астрономических единицах, если известно.
    #[must_use]
    pub fn distance_au(&self) -> Option<f64> {
        self.distance_au
    }

    /// Скорость изменения долготы в градусах в сутки, если известна.
    #[must_use]
    pub fn speed_deg_per_day(&self) -> Option<f64> {
        self.speed_deg_per_day
    }

    /// Направление движения по долготе, если известно.
    #[must_use]
    pub fn motion(&self) -> Option<Motion> {
        self.motion
    }

    /// Все эфемеридные сведения точки одним значением.
    #[must_use]
    pub fn ephemeris(&self) -> PointEphemeris {
        PointEphemeris {
            latitude: self.latitude,
            distance_au: self.distance_au,
            speed_deg_per_day: self.speed_deg_per_day,
            motion: self.motion,
        }
    }
}

/// Ведическое представление сидерической натальной карты.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "VedicChartRaw", into = "VedicChartRaw")
)]
pub struct VedicChart {
    options: VedicOptions,
    moment: Moment,
    zodiac_offset_deg: Option<f64>,
    lagna_longitude: EclipticLongitude,
    lagna_sign: Sign,
    lagna_nakshatra: NakshatraPosition,
    lagna_vargas: [VargaPosition; 16],
    points: Vec<VedicPoint>,
}

impl VedicChart {
    /// Строит ведическое представление из сидерической [`NatalChart`].
    ///
    /// # Ошибки
    ///
    /// Тропическая карта (`Zodiac::Tropical`) даёт [`Error::Input`] с
    /// [`InputError::InvalidValue`] и полем `zodiac`: ведические расчёты
    /// требуют сидерических долгот.
    pub fn from_natal(chart: &NatalChart, options: impl Into<VedicOptions>) -> Result<Self, Error> {
        let options = options.into();
        match chart.zodiac() {
            Zodiac::Sidereal(_) => {}
            _ => {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "zodiac",
                    message: "vedic chart requires a sidereal zodiac",
                }));
            }
        }

        let lagna_longitude = chart.ascendant();
        let lagna_sign = lagna_longitude.sign();
        let lagna_nakshatra = nakshatra_position_with_scheme(lagna_longitude, options.nakshatra());
        let lagna_vargas = compute_vargas(lagna_longitude, options.varga());

        let mut points = Vec::with_capacity(chart.positions().len());
        for position in chart.positions().iter() {
            let ephemeris = PointEphemeris {
                latitude: Some(position.latitude()),
                distance_au: position.distance_au(),
                speed_deg_per_day: position.longitude_speed_deg_per_day(),
                motion: position.motion(),
            };
            points.push(build_point(
                position.point(),
                position.longitude(),
                ephemeris,
                lagna_sign,
                options,
            )?);
        }

        Ok(Self {
            options,
            moment: chart.moment().clone(),
            zodiac_offset_deg: normalize_offset(chart.zodiac_offset_degrees())?,
            lagna_longitude,
            lagna_sign,
            lagna_nakshatra,
            lagna_vargas,
            points,
        })
    }

    /// Синоним [`Self::from_natal`].
    pub fn new(chart: &NatalChart, options: impl Into<VedicOptions>) -> Result<Self, Error> {
        Self::from_natal(chart, options)
    }

    /// Строит ведическое представление с настройками по умолчанию.
    pub fn with_default_options(chart: &NatalChart) -> Result<Self, Error> {
        Self::from_natal(chart, VedicOptions::default())
    }

    /// Строит ведическое представление из уже готовых сидерических долгот
    /// (без астрономического расчёта).
    ///
    /// Полезно для синтетических карт и тестов: долготы Лагны и точек
    /// задаются явно, а `moment` становится якорем даш. Дубликаты
    /// [`ChartPoint`] отклоняются с [`Error::Input`].
    pub fn from_placements(
        moment: Moment,
        ascendant: EclipticLongitude,
        placements: &[(ChartPoint, EclipticLongitude)],
        options: impl Into<VedicOptions>,
    ) -> Result<Self, Error> {
        let options = options.into();
        let lagna_longitude = ascendant;
        let lagna_sign = lagna_longitude.sign();
        let lagna_nakshatra = nakshatra_position_with_scheme(lagna_longitude, options.nakshatra());
        let lagna_vargas = compute_vargas(lagna_longitude, options.varga());

        let mut seen = Vec::with_capacity(placements.len());
        let mut points = Vec::with_capacity(placements.len());
        for &(point, longitude) in placements {
            if seen.contains(&point) {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "placements",
                    message: "duplicate chart point",
                }));
            }
            seen.push(point);
            points.push(build_point(
                point,
                longitude,
                PointEphemeris::default(),
                lagna_sign,
                options,
            )?);
        }
        points.sort_by_key(|point| point.point);

        Ok(Self {
            options,
            moment,
            zodiac_offset_deg: None,
            lagna_longitude,
            lagna_sign,
            lagna_nakshatra,
            lagna_vargas,
            points,
        })
    }

    /// Задаёт явный сдвиг сидерического зодиака (айанамшу) в градусах для
    /// синтетических карт; `from_natal` берёт его из `NatalChart`.
    ///
    /// # Ошибки
    ///
    /// [`Error::Input`] с полем `vedic_chart.zodiac_offset_deg`, если значение
    /// не конечно.
    pub fn with_zodiac_offset_degrees(self, offset_deg: Option<f64>) -> Result<Self, Error> {
        Ok(Self {
            zodiac_offset_deg: normalize_offset(offset_deg)?,
            ..self
        })
    }

    /// Прикрепляет эфемеридные сведения (скорость, движение, широту,
    /// расстояние) к уже имеющейся точке карты. Полезно для синтетических
    /// карт и тестов Шадбалы.
    ///
    /// # Ошибки
    ///
    /// [`Error::Input`] с полем `vedic_chart.point`, если точки нет в карте,
    /// либо с полями `vedic_point.*` при некорректных значениях.
    pub fn with_point_ephemeris(
        mut self,
        point: ChartPoint,
        ephemeris: PointEphemeris,
    ) -> Result<Self, Error> {
        let ephemeris = ephemeris.validated()?;
        let target = self
            .points
            .iter_mut()
            .find(|item| item.point == point)
            .ok_or(Error::Input(InputError::InvalidValue {
                field: "vedic_chart.point",
                message: "point is missing in chart",
            }))?;
        target.latitude = ephemeris.latitude;
        target.distance_au = ephemeris.distance_au;
        target.speed_deg_per_day = ephemeris.speed_deg_per_day;
        target.motion = ephemeris.motion;
        Ok(self)
    }

    /// Сдвиг сидерического зодиака (айанамша) в градусах, если карта была
    /// построена из `NatalChart` с сидерическим зодиаком.
    #[must_use]
    pub fn zodiac_offset_degrees(&self) -> Option<f64> {
        self.zodiac_offset_deg
    }

    /// Использованные настройки.
    #[must_use]
    pub fn options(&self) -> VedicOptions {
        self.options
    }

    /// Момент карты (якорь для даш и транзитных расчётов).
    #[must_use]
    pub fn moment(&self) -> &Moment {
        &self.moment
    }

    /// Знак грахи D-1: первый подходящий пункт в каноническом порядке
    /// точек (если присутствуют средние и истинные узлы, выбираются средние).
    #[must_use]
    pub fn graha_sign(&self, graha: Graha) -> Option<Sign> {
        self.points
            .iter()
            .find(|point| point.graha() == Some(graha))
            .map(VedicPoint::sign)
    }

    /// Сидерическая долгота Лагны (ASC).
    #[must_use]
    pub fn lagna_longitude(&self) -> EclipticLongitude {
        self.lagna_longitude
    }

    /// Знак Лагны (знак 1-го дома и стартовый знак отсчёта домов).
    #[must_use]
    pub fn lagna_sign(&self) -> Sign {
        self.lagna_sign
    }

    /// Накшатра и пада Лагны.
    #[must_use]
    pub fn lagna_nakshatra(&self) -> NakshatraPosition {
        self.lagna_nakshatra
    }

    /// Положение Лагны в указанной варге.
    #[must_use]
    pub fn lagna_varga_position(&self, varga: Varga) -> VargaPosition {
        self.lagna_vargas[varga.index()]
    }

    /// Знак Лагны в указанной варге.
    #[must_use]
    pub fn lagna_varga_sign(&self, varga: Varga) -> Sign {
        self.lagna_varga_position(varga).sign()
    }

    /// Все точки карты в каноническом порядке [`ChartPoint`].
    #[must_use]
    pub fn points(&self) -> &[VedicPoint] {
        &self.points
    }

    /// Синоним [`Self::points`] (имя из [`NatalChart::positions`]).
    #[must_use]
    pub fn positions(&self) -> &[VedicPoint] {
        &self.points
    }

    /// Итерирует ведические точки карты.
    pub fn iter(&self) -> impl Iterator<Item = &VedicPoint> {
        self.points.iter()
    }

    /// Ведическая точка по исходному [`ChartPoint`].
    #[must_use]
    pub fn point(&self, point: ChartPoint) -> Option<&VedicPoint> {
        self.points.iter().find(|item| item.point == point)
    }

    /// Синоним [`Self::point`] (имя из [`NatalChart::position`]).
    #[must_use]
    pub fn position(&self, point: ChartPoint) -> Option<&VedicPoint> {
        self.point(point)
    }

    /// Ведическая точка Луны, если Луна присутствует в карте.
    #[must_use]
    pub fn moon(&self) -> Option<&VedicPoint> {
        self.point(ChartPoint::Body(Body::Moon))
    }

    /// Накшатра/пада/управитель Луны, если Луна присутствует в карте.
    #[must_use]
    pub fn moon_nakshatra(&self) -> Option<NakshatraPosition> {
        self.moon().map(VedicPoint::nakshatra)
    }

    /// Номер целознакового дома для знака (`1..=12`).
    #[must_use]
    pub fn house_of_sign(&self, sign: Sign) -> HouseNumber {
        let lagna = u8::from(self.lagna_sign);
        let target = u8::from(sign);
        let distance = (target + 12 - lagna) % 12;
        HouseNumber::new(distance + 1).expect("whole-sign house is always in 1..=12")
    }

    /// Знак целознакового дома `house`.
    #[must_use]
    pub fn sign_of_house(&self, house: HouseNumber) -> Sign {
        let lagna = u8::from(self.lagna_sign);
        let offset = house.get() - 1;
        sign_from_index((lagna + offset) % 12)
    }
}

fn compute_vargas(longitude: EclipticLongitude, options: VargaOptions) -> [VargaPosition; 16] {
    Varga::ALL.map(|varga| varga_position_with_options(varga, longitude, options))
}

fn graha_for_point(point: ChartPoint) -> Option<Graha> {
    match point {
        ChartPoint::Body(body) => Graha::from_body(body),
        ChartPoint::Node(Node::MeanNorth | Node::TrueNorth) => Some(Graha::Rahu),
        ChartPoint::Node(Node::MeanSouth | Node::TrueSouth) => Some(Graha::Ketu),
        _ => None,
    }
}

fn normalize_offset(offset: Option<f64>) -> Result<Option<f64>, Error> {
    match offset {
        Some(value) => {
            if !value.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "vedic_chart.zodiac_offset_deg",
                }));
            }
            let normalized = value.rem_euclid(360.0);
            Ok(Some(if normalized == 0.0 { 0.0 } else { normalized }))
        }
        None => Ok(None),
    }
}

fn build_point(
    point: ChartPoint,
    longitude: EclipticLongitude,
    ephemeris: PointEphemeris,
    lagna_sign: Sign,
    options: VedicOptions,
) -> Result<VedicPoint, Error> {
    let ephemeris = ephemeris.validated()?;
    let sign = longitude.sign();
    let lagna = u8::from(lagna_sign);
    let target = u8::from(sign);
    let house = HouseNumber::new((target + 12 - lagna) % 12 + 1)
        .expect("whole-sign house is always in 1..=12");
    let nakshatra = nakshatra_position_with_scheme(longitude, options.nakshatra());
    let vargas = compute_vargas(longitude, options.varga());
    let graha = graha_for_point(point);
    let graha_drishti = match graha {
        Some(graha) => graha_drishti_signs_for_graha(graha, sign, options.aspects()),
        None => [false; 12],
    };
    let rashi_drishti = if options.aspects().include_rashi() {
        Some(rashi_drishti_signs(sign))
    } else {
        None
    };

    Ok(VedicPoint {
        point,
        longitude,
        sign,
        house,
        nakshatra,
        vargas,
        graha,
        graha_drishti,
        rashi_drishti,
        latitude: ephemeris.latitude,
        distance_au: ephemeris.distance_au,
        speed_deg_per_day: ephemeris.speed_deg_per_day,
        motion: ephemeris.motion,
    })
}

#[cfg(feature = "serde")]
const VEDIC_CHART_SCHEMA_VERSION: u32 = 1;
#[cfg(feature = "serde")]
const MAX_VEDIC_POINTS: usize = 30;

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VedicPointRaw {
    point: ChartPoint,
    longitude: EclipticLongitude,
    sign: Sign,
    house: HouseNumber,
    nakshatra: NakshatraPosition,
    vargas: [VargaPosition; 16],
    graha: genitura_core::serde_helpers::RequiredOption<Graha>,
    graha_drishti: [bool; 12],
    rashi_drishti: genitura_core::serde_helpers::RequiredOption<[bool; 12]>,
    #[serde(default)]
    latitude: Option<EclipticLatitude>,
    #[serde(default)]
    distance_au: Option<f64>,
    #[serde(default)]
    speed_deg_per_day: Option<f64>,
    #[serde(default)]
    motion: Option<Motion>,
}

#[cfg(feature = "serde")]
impl From<VedicPoint> for VedicPointRaw {
    fn from(point: VedicPoint) -> Self {
        Self {
            point: point.point,
            longitude: point.longitude,
            sign: point.sign,
            house: point.house,
            nakshatra: point.nakshatra,
            vargas: point.vargas,
            graha: genitura_core::serde_helpers::RequiredOption(point.graha),
            graha_drishti: point.graha_drishti,
            rashi_drishti: genitura_core::serde_helpers::RequiredOption(point.rashi_drishti),
            latitude: point.latitude,
            distance_au: point.distance_au,
            speed_deg_per_day: point.speed_deg_per_day,
            motion: point.motion,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<VedicPointRaw> for VedicPoint {
    type Error = Error;

    fn try_from(raw: VedicPointRaw) -> Result<Self, Self::Error> {
        let vargas = raw.vargas;
        for (index, position) in vargas.iter().enumerate() {
            let expected_varga = Varga::ALL[index];
            if position.varga() != expected_varga
                || varga_position_with_options(expected_varga, raw.longitude, position.options())
                    != *position
            {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "vedic_point.vargas",
                    message: "varga position does not match longitude and options",
                }));
            }
        }
        let nakshatra = raw.nakshatra;
        if nakshatra_position_with_scheme(raw.longitude, nakshatra.scheme()) != nakshatra {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_point.nakshatra",
                message: "nakshatra does not match longitude and scheme",
            }));
        }
        let graha = raw.graha.0;
        if graha != graha_for_point(raw.point) {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_point.graha",
                message: "graha does not match chart point",
            }));
        }
        let graha_drishti = raw.graha_drishti;
        match graha {
            None => {
                if graha_drishti != [false; 12] {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "vedic_point.graha_drishti",
                        message: "non-graha point must not have graha aspects",
                    }));
                }
            }
            Some(graha) => {
                let possible = [
                    NodeAspectScheme::None,
                    NodeAspectScheme::SeventhOnly,
                    NodeAspectScheme::JupiterLike5_7_9,
                    NodeAspectScheme::JupiterLike5_7_9_12,
                    NodeAspectScheme::SaturnLike3_7_10,
                ]
                .iter()
                .any(|scheme| {
                    let options = VedicAspectOptions::new().with_node_aspects(*scheme);
                    graha_drishti_signs_for_graha(graha, raw.sign, options) == graha_drishti
                });
                if !possible {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "vedic_point.graha_drishti",
                        message: "graha aspects do not match graha and sign",
                    }));
                }
            }
        }
        let rashi_drishti = raw.rashi_drishti.0;
        if let Some(mask) = rashi_drishti {
            if mask != rashi_drishti_signs(raw.sign) {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "vedic_point.rashi_drishti",
                    message: "rashi aspects do not match sign",
                }));
            }
        }
        let ephemeris = PointEphemeris {
            latitude: raw.latitude,
            distance_au: raw.distance_au,
            speed_deg_per_day: raw.speed_deg_per_day,
            motion: raw.motion,
        }
        .validated()?;
        Ok(VedicPoint {
            point: raw.point,
            longitude: raw.longitude,
            sign: raw.sign,
            house: raw.house,
            nakshatra: raw.nakshatra,
            vargas,
            graha,
            graha_drishti,
            rashi_drishti,
            latitude: ephemeris.latitude,
            distance_au: ephemeris.distance_au,
            speed_deg_per_day: ephemeris.speed_deg_per_day,
            motion: ephemeris.motion,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct VedicChartRaw {
    schema_version: u32,
    options: VedicOptions,
    moment: Moment,
    #[serde(default)]
    zodiac_offset_deg: Option<f64>,
    lagna_longitude: EclipticLongitude,
    lagna_sign: Sign,
    lagna_nakshatra: NakshatraPosition,
    lagna_vargas: [VargaPosition; 16],
    points: Vec<VedicPoint>,
}

#[cfg(feature = "serde")]
impl From<VedicChart> for VedicChartRaw {
    fn from(chart: VedicChart) -> Self {
        Self {
            schema_version: VEDIC_CHART_SCHEMA_VERSION,
            options: chart.options,
            moment: chart.moment,
            zodiac_offset_deg: chart.zodiac_offset_deg,
            lagna_longitude: chart.lagna_longitude,
            lagna_sign: chart.lagna_sign,
            lagna_nakshatra: chart.lagna_nakshatra,
            lagna_vargas: chart.lagna_vargas,
            points: chart.points,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<VedicChartRaw> for VedicChart {
    type Error = Error;

    fn try_from(raw: VedicChartRaw) -> Result<Self, Self::Error> {
        if raw.schema_version != VEDIC_CHART_SCHEMA_VERSION {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_chart",
                message: "unsupported schema_version",
            }));
        }
        if raw.points.len() > MAX_VEDIC_POINTS {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_chart.points",
                message: "too many points",
            }));
        }
        if raw.lagna_sign != raw.lagna_longitude.sign() {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_chart.lagna_sign",
                message: "lagna sign does not match lagna longitude",
            }));
        }
        let expected_lagna_nakshatra =
            nakshatra_position_with_scheme(raw.lagna_longitude, raw.options.nakshatra());
        if raw.lagna_nakshatra != expected_lagna_nakshatra {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_chart.lagna_nakshatra",
                message: "lagna nakshatra does not match longitude and options",
            }));
        }
        if raw.lagna_vargas != compute_vargas(raw.lagna_longitude, raw.options.varga()) {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_chart.lagna_vargas",
                message: "lagna vargas do not match longitude and options",
            }));
        }
        if raw
            .points
            .windows(2)
            .any(|pair| pair[0].point() >= pair[1].point())
        {
            return Err(Error::Input(InputError::InvalidValue {
                field: "vedic_chart.points",
                message: "points must be in canonical order without duplicates",
            }));
        }
        for point in &raw.points {
            let expected = build_point(
                point.point(),
                point.longitude(),
                point.ephemeris(),
                raw.lagna_sign,
                raw.options,
            )?;
            if expected != *point {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "vedic_chart.points",
                    message: "point does not match chart options and lagna",
                }));
            }
            if point.rashi_drishti_signs().is_some() != raw.options.aspects().include_rashi() {
                return Err(Error::Input(InputError::InvalidValue {
                    field: "vedic_chart.points",
                    message: "rashi aspects presence does not match options",
                }));
            }
        }
        Ok(VedicChart {
            options: raw.options,
            moment: raw.moment,
            zodiac_offset_deg: normalize_offset(raw.zodiac_offset_deg)?,
            lagna_longitude: raw.lagna_longitude,
            lagna_sign: raw.lagna_sign,
            lagna_nakshatra: raw.lagna_nakshatra,
            lagna_vargas: raw.lagna_vargas,
            points: raw.points,
        })
    }
}

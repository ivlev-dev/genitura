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
    Body, ChartPoint, EclipticLongitude, Error, HouseNumber, InputError, Node, Sign, Zodiac,
};
use genitura_time::Moment;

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

/// Ведическая точка карты: D1-долгота/знак/дом, накшатра, все 16 варг и
/// вычисленные дришти.
#[derive(Clone, Copy, Debug, PartialEq)]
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
}

/// Ведическое представление сидерической натальной карты.
#[derive(Clone, Debug, PartialEq)]
pub struct VedicChart {
    options: VedicOptions,
    moment: Moment,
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
            points.push(build_point(
                position.point(),
                position.longitude(),
                lagna_sign,
                options,
            ));
        }

        Ok(Self {
            options,
            moment: chart.moment().clone(),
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
            points.push(build_point(point, longitude, lagna_sign, options));
        }
        points.sort_by_key(|point| point.point);

        Ok(Self {
            options,
            moment,
            lagna_longitude,
            lagna_sign,
            lagna_nakshatra,
            lagna_vargas,
            points,
        })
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

fn build_point(
    point: ChartPoint,
    longitude: EclipticLongitude,
    lagna_sign: Sign,
    options: VedicOptions,
) -> VedicPoint {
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

    VedicPoint {
        point,
        longitude,
        sign,
        house,
        nakshatra,
        vargas,
        graha,
        graha_drishti,
        rashi_drishti,
    }
}

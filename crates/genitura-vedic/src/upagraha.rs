//! Упаграхи: 5 солнечных и 6 временных (кала-вела) точек
//! (`docs/conventions/vedic.md` §3).
//!
//! # Солнечные упаграхи
//!
//! Dhuma, Vyatipata, Parivesha, Indrachapa и Upaketu — чистые функции
//! сидерической долготы Солнца (§3.2). Они не зависят от времени суток и
//! места.
//!
//! # Временные упаграхи
//!
//! Kaala, Mrityu, ArthaPraharaka, YamaGhantaka, Gulika и Mandi вычисляются по
//! окну дня или ночи: восход → закат (день) или закат → следующий восход
//! (ночь), разбитому на 8 равных частей (§3.3–3.4). Долгота каждой точки —
//! сидерическая долгота Лагны (ASC) в выбранный момент внутри части
//! (начало/середина/конец по опциям), а дом — целознаковый от натальной
//! Лагны.
//!
//! # Соглашения v0.2-B
//!
//! * **Вар-день** начинается с восхода (по умолчанию
//!   [`WeekdayBoundary::AtSunrise`]): вар-день рождения — день недели
//!   последнего восхода до рождения в местном времени места рождения.
//!   Местное время берётся по смещению IANA/fixed-зоны из
//!   [`Moment::resolution`], а для `Utc`/`Lmt` — по долготе наблюдателя
//!   (LMT). Явный вар-день можно задать через
//!   [`UpagrahaOptions::with_vara`].
//! * **Восход** по умолчанию — видимый верхний край диска
//!   (`horizon_events` с топоцентрическим порогом −0.8333°). Другие
//!   определения — явные варианты [`SunriseDefinition`];
//!   [`SunriseDefinition::FixedSixEighteenLmt`] — неклассическая опция
//!   JHora (`06:00`/`18:00` LMT без эфемеридного восхода/заката).
//! * **6:00/18:00 LMT**: окно дня/ночи строится от последних 06:00 LMT до
//!   18:00 LMT и до следующих 06:00 LMT по долготе наблюдателя (LMT =
//!   `долгота/15` часов); дата берётся локальная. Это соглашение явно
//!   неклассическое и включается только `with_sunrise_definition`.
//! * **Полярные случаи**: если в окне ±7 суток вокруг рождения нет полного
//!   цикла восход/закат/следующий восход, временные упаграхи недоступны:
//!   результат содержит солнечные упаграхи и
//!   [`UpagrahaUnavailable::NoSunriseOrSunset`]. Явный
//!   [`PolarFallback::EqualDayNight`] подставляет неклассические 12-часовые
//!   день/ночь от 06:00/18:00 местного времени.
//! * **Нирша (часть без управителя)**: в 8-слотовом цикле управителей одна
//!   позиция не имеет планеты; она вращается вместе с вар-днём (см.
//!   таблицу 3.1 `vedic.md`). `PartForGulika::EighthPart` выбирает именно эту
//!   часть.

use genitura_astro::{HorizonEventKind, HorizonOptions, horizon_events};
use genitura_chart::{NatalChart, angles};
use genitura_core::{
    Body, ChartPoint, EclipticLongitude, Error, HouseNumber, InputError, JulianDate, Observer,
    Sign, Utc,
};
use genitura_ephemeris::Ephemeris;
use genitura_time::{
    CivilDateTime, Moment, ResolutionKind, civil_from_julian_date, julian_date_from_civil,
};

use crate::chart::{VedicChart, VedicOptions};
use crate::drishti::Graha;

/// Окно поиска восхода/заката вокруг рождения, суток.
///
/// Покрывает сутки и запас на изменение длины дня; если полного цикла
/// восход → закат → восход нет в этих пределах, точка считается полярной
/// (см. [`UpagrahaUnavailable::NoSunriseOrSunset`]).
const HORIZON_SEARCH_DAYS: f64 = 1.05;
const DEGREES_PER_GHATI: f64 = 1.0 / 30.0;

/// Вар-день (день недели, отсчёт с воскресенья).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Vara {
    /// Воскресенье (Солнце).
    Sunday,
    /// Понедельник (Луна).
    Monday,
    /// Вторник (Марс).
    Tuesday,
    /// Среда (Меркурий).
    Wednesday,
    /// Четверг (Юпитер).
    Thursday,
    /// Пятница (Венера).
    Friday,
    /// Суббота (Сатурн).
    Saturday,
}

impl Vara {
    /// Все семь вар-дней в порядке от воскресенья.
    pub const ALL: [Vara; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    /// Индекс `0..7` (воскресенье = 0).
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Sunday => 0,
            Self::Monday => 1,
            Self::Tuesday => 2,
            Self::Wednesday => 3,
            Self::Thursday => 4,
            Self::Friday => 5,
            Self::Saturday => 6,
        }
    }

    /// Вар-день по индексу `0..7`.
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// Каноническое латинское имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Sunday => "Sunday",
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
        }
    }

    /// Управитель вар-дня (Солнце … Сатурн).
    #[must_use]
    pub fn lord(self) -> Graha {
        weekday_lord(self.index())
    }
}

fn weekday_lord(index: u8) -> Graha {
    match index % 7 {
        0 => Graha::Sun,
        1 => Graha::Moon,
        2 => Graha::Mars,
        3 => Graha::Mercury,
        4 => Graha::Jupiter,
        5 => Graha::Venus,
        _ => Graha::Saturn,
    }
}

/// Одна из 11 упаграх (`vedic.md` §3.1).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Upagraha {
    /// Дхума (солнечная).
    Dhuma,
    /// Вьятипата (солнечная).
    Vyatipata,
    /// Паривеша (солнечная).
    Parivesha,
    /// Индрачапа / Индра-дханус (солнечная).
    Indrachapa,
    /// Упакету (солнечная).
    Upaketu,
    /// Каала (временная, часть Солнца).
    Kaala,
    /// Мритью (временная, часть Марса).
    Mrityu,
    /// Артха-прахарака (временная, часть Меркурия).
    ArthaPraharaka,
    /// Яма-гхантака (временная, часть Юпитера).
    YamaGhantaka,
    /// Гулика (временная, часть Сатурна/нирша).
    Gulika,
    /// Манди (временная, часть Сатурна/нирша или гхати).
    Mandi,
}

impl Upagraha {
    /// Все 11 упаграх в порядке `vedic.md` §3.1.
    pub const ALL: [Upagraha; 11] = [
        Self::Dhuma,
        Self::Vyatipata,
        Self::Parivesha,
        Self::Indrachapa,
        Self::Upaketu,
        Self::Kaala,
        Self::Mrityu,
        Self::ArthaPraharaka,
        Self::YamaGhantaka,
        Self::Gulika,
        Self::Mandi,
    ];

    /// Индекс `0..11` в [`Upagraha::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Dhuma => 0,
            Self::Vyatipata => 1,
            Self::Parivesha => 2,
            Self::Indrachapa => 3,
            Self::Upaketu => 4,
            Self::Kaala => 5,
            Self::Mrityu => 6,
            Self::ArthaPraharaka => 7,
            Self::YamaGhantaka => 8,
            Self::Gulika => 9,
            Self::Mandi => 10,
        }
    }

    /// Каноническое латинское имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Dhuma => "Dhuma",
            Self::Vyatipata => "Vyatipata",
            Self::Parivesha => "Parivesha",
            Self::Indrachapa => "Indrachapa",
            Self::Upaketu => "Upaketu",
            Self::Kaala => "Kaala",
            Self::Mrityu => "Mrityu",
            Self::ArthaPraharaka => "ArthaPraharaka",
            Self::YamaGhantaka => "YamaGhantaka",
            Self::Gulika => "Gulika",
            Self::Mandi => "Mandi",
        }
    }

    /// Является ли упаграха солнечной (Dhuma … Upaketu).
    #[must_use]
    pub fn is_solar(self) -> bool {
        matches!(
            self,
            Self::Dhuma | Self::Vyatipata | Self::Parivesha | Self::Indrachapa | Self::Upaketu
        )
    }

    /// Является ли упаграха временной (кала-вела).
    #[must_use]
    pub fn is_temporal(self) -> bool {
        !self.is_solar()
    }
}

/// Пять солнечных упаграх, вычисленных из сидерической долготы Солнца.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SolarUpagrahasRaw", into = "SolarUpagrahasRaw")
)]
pub struct SolarUpagrahas {
    dhuma: EclipticLongitude,
    vyatipata: EclipticLongitude,
    parivesha: EclipticLongitude,
    indrachapa: EclipticLongitude,
    upaketu: EclipticLongitude,
}

impl SolarUpagrahas {
    /// Долгота Dhuma.
    #[must_use]
    pub fn dhuma(&self) -> EclipticLongitude {
        self.dhuma
    }

    /// Долгота Vyatipata.
    #[must_use]
    pub fn vyatipata(&self) -> EclipticLongitude {
        self.vyatipata
    }

    /// Долгота Parivesha.
    #[must_use]
    pub fn parivesha(&self) -> EclipticLongitude {
        self.parivesha
    }

    /// Долгота Indrachapa.
    #[must_use]
    pub fn indrachapa(&self) -> EclipticLongitude {
        self.indrachapa
    }

    /// Долгота Upaketu.
    #[must_use]
    pub fn upaketu(&self) -> EclipticLongitude {
        self.upaketu
    }

    /// Долгота солнечной упаграхи; для временной — `None`.
    #[must_use]
    pub fn get(&self, upagraha: Upagraha) -> Option<EclipticLongitude> {
        match upagraha {
            Upagraha::Dhuma => Some(self.dhuma),
            Upagraha::Vyatipata => Some(self.vyatipata),
            Upagraha::Parivesha => Some(self.parivesha),
            Upagraha::Indrachapa => Some(self.indrachapa),
            Upagraha::Upaketu => Some(self.upaketu),
            _ => None,
        }
    }

    /// Массив долгот `[Dhuma, Vyatipata, Parivesha, Indrachapa, Upaketu]`.
    #[must_use]
    pub fn longitudes(&self) -> [EclipticLongitude; 5] {
        [
            self.dhuma,
            self.vyatipata,
            self.parivesha,
            self.indrachapa,
            self.upaketu,
        ]
    }

    /// Итерирует солнечные упаграхи и их долготы.
    pub fn iter(&self) -> impl Iterator<Item = (Upagraha, EclipticLongitude)> + '_ {
        [
            (Upagraha::Dhuma, self.dhuma),
            (Upagraha::Vyatipata, self.vyatipata),
            (Upagraha::Parivesha, self.parivesha),
            (Upagraha::Indrachapa, self.indrachapa),
            (Upagraha::Upaketu, self.upaketu),
        ]
        .into_iter()
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SolarUpagrahasRaw {
    dhuma: EclipticLongitude,
    vyatipata: EclipticLongitude,
    parivesha: EclipticLongitude,
    indrachapa: EclipticLongitude,
    upaketu: EclipticLongitude,
}

#[cfg(feature = "serde")]
fn invalid_upagraha(message: &'static str) -> Error {
    Error::Input(InputError::InvalidValue {
        field: "upagraha",
        message,
    })
}

#[cfg(feature = "serde")]
fn circular_degrees_diff(left: f64, right: f64) -> f64 {
    ((left - right).rem_euclid(360.0)).min(360.0 - (left - right).rem_euclid(360.0))
}

#[cfg(feature = "serde")]
fn normalize_angle(angle: f64) -> f64 {
    let value = angle.rem_euclid(360.0);
    if value == 0.0 { 0.0 } else { value }
}

#[cfg(feature = "serde")]
impl From<SolarUpagrahas> for SolarUpagrahasRaw {
    fn from(solar: SolarUpagrahas) -> Self {
        Self {
            dhuma: solar.dhuma,
            vyatipata: solar.vyatipata,
            parivesha: solar.parivesha,
            indrachapa: solar.indrachapa,
            upaketu: solar.upaketu,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SolarUpagrahasRaw> for SolarUpagrahas {
    type Error = Error;

    fn try_from(raw: SolarUpagrahasRaw) -> Result<Self, Self::Error> {
        let d = raw.dhuma.degrees();
        let v = raw.vyatipata.degrees();
        let p = raw.parivesha.degrees();
        let i = raw.indrachapa.degrees();
        let u = raw.upaketu.degrees();
        let tolerance = 1e-7;
        if circular_degrees_diff(v, normalize_angle(-d)) > tolerance
            || circular_degrees_diff(p, normalize_angle(v + 180.0)) > tolerance
            || circular_degrees_diff(i, normalize_angle(-p)) > tolerance
            || circular_degrees_diff(u, normalize_angle(d + 196.0 + 40.0 / 60.0)) > tolerance
        {
            return Err(invalid_upagraha(
                "solar upagraha longitudes do not satisfy classical formulas",
            ));
        }
        Ok(SolarUpagrahas {
            dhuma: raw.dhuma,
            vyatipata: raw.vyatipata,
            parivesha: raw.parivesha,
            indrachapa: raw.indrachapa,
            upaketu: raw.upaketu,
        })
    }
}

fn add_degrees(longitude: EclipticLongitude, offset_deg: f64) -> EclipticLongitude {
    EclipticLongitude::from_degrees(longitude.degrees() + offset_deg)
        .expect("sum of finite angles is a valid longitude")
}

/// Солнечные упаграхи по сидерической долготе Солнца (`vedic.md` §3.2).
///
/// Формулы (по модулю 360°):
/// * Dhuma = `λ_Sun + 133°20′`;
/// * Vyatipata = `360° − Dhuma`;
/// * Parivesha = `Vyatipata + 180°`;
/// * Indrachapa = `360° − Parivesha`;
/// * Upaketu = `Indrachapa + 16°40′` = `λ_Sun − 30°`.
#[must_use]
pub fn solar_upagrahas(sun_sidereal_longitude: EclipticLongitude) -> SolarUpagrahas {
    let dhuma = add_degrees(sun_sidereal_longitude, 133.0 + 20.0 / 60.0);
    let vyatipata = EclipticLongitude::from_degrees(-dhuma.degrees())
        .expect("negated finite angle is a valid longitude");
    let parivesha = add_degrees(vyatipata, 180.0);
    let indrachapa = EclipticLongitude::from_degrees(-parivesha.degrees())
        .expect("negated finite angle is a valid longitude");
    // Эквивалентно Indrachapa + 16°40′; прямая формула λ_Sun − 30° избегает
    // накопления ошибки округления.
    let upaketu = add_degrees(sun_sidereal_longitude, 330.0);
    SolarUpagrahas {
        dhuma,
        vyatipata,
        parivesha,
        indrachapa,
        upaketu,
    }
}

/// Определение восхода/заката (`vedic.md` §3.5).
///
/// Астрономический слой `horizon_events` использует топоцентрическую
/// геометрическую высоту центра тела. Явный порог задаёт пересечение этой
/// высоты без рефракции.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SunriseDefinition {
    /// Видимый верхний край диска: стандартный порог `horizon_events`
    /// (−0.8333°: рефракция ~34′ + полудиаметр ~16′). По умолчанию.
    #[default]
    VisibleUpperLimb,
    /// Истинный верхний край без рефракции (порог −16′).
    UpperLimbWithoutRefraction,
    /// Истинный центр диска без рефракции (порог 0°, «Hindu sunrise» в
    /// некоторых настройках JHora).
    CenterWithoutRefraction,
    /// Кажущийся центр диска (рефракция ~34′, без полудиаметра; порог −34′).
    ApparentCenter,
    /// Неклассическая опция JHora (`vedic.md` §3.5): день/ночь всегда
    /// разграничены `06:00`/`18:00` местного среднего времени (LMT) по
    /// долготе наблюдателя; восход/закат не запрашиваются у эфемерид.
    FixedSixEighteenLmt,
}

impl SunriseDefinition {
    /// Явный порог высоты центра Солнца, градусы; `None` — стандартный
    /// порог `horizon_events` (−0.8333°) или фиксированное окно LMT.
    #[must_use]
    pub fn horizon_altitude_degrees(self) -> Option<f64> {
        match self {
            Self::VisibleUpperLimb | Self::FixedSixEighteenLmt => None,
            Self::UpperLimbWithoutRefraction => Some(-16.0 / 60.0),
            Self::CenterWithoutRefraction => Some(0.0),
            Self::ApparentCenter => Some(-34.0 / 60.0),
        }
    }
}

/// Граница смены вар-дня (`vedic.md` §3.3, §3.6).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WeekdayBoundary {
    /// Вар-день начинается с восхода (классическое правило, по умолчанию).
    #[default]
    AtSunrise,
    /// Вар-день определяется по местной гражданской дате рождения (смена в
    /// полночь). Меняет только выбор управителя вар-дня; окна дня/ночи
    /// по-прежнему считаются от восхода/заката.
    AtMidnight,
}

/// Какую часть окна выбрать для Гулики/Манди (`vedic.md` §3.3–3.4).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PartForGulika {
    /// Часть Сатурна в таблице управителей (по умолчанию).
    #[default]
    SaturnPart,
    /// Часть без управителя (нирша, «восьмой слот» цикла таблицы 3.1).
    EighthPart,
}

/// Момент внутри части для кала-велы (`vedic.md` §3.4).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VelaMoment {
    /// Начало части (BPHS 3.70, по умолчанию для всех кала-вел и Гулики).
    #[default]
    Start,
    /// Середина части (PVR 2000; по умолчанию для Манди).
    Middle,
    /// Конец части.
    End,
}

/// Схема расчёта Манди (`vedic.md` §3.4, §3.6).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MandiScheme {
    /// Отдельная точка: та же часть Сатурна/нирши, но момент задаётся
    /// `mandi_moment` (по умолчанию середина части). По умолчанию.
    #[default]
    SeparateMiddle,
    /// Манди совпадает с Гуликой (классический синоним BPHS).
    SameAsGulika,
    /// Фиксированные гхати традиции Прашна-марги/Кералы (вторичный
    /// источник, `vedic.md` §3.4): момент масштабируется на фактическую
    /// длину дня/ночи.
    FixedGhati,
}

/// Поведение при полярном дне/ночи (`vedic.md` §3.5).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PolarFallback {
    /// Классическое поведение: временные упаграхи недоступны; солнечные
    /// считаются. По умолчанию.
    #[default]
    Unavailable,
    /// Неклассическая явная подстановка: 12-часовой день (06:00–18:00) и
    /// 12-часовая ночь (18:00–06:00) по местному времени.
    EqualDayNight,
}

/// Опции расчёта упаграх (`vedic.md` §3.6, §13).
///
/// Поля приватные; используйте [`Default`]/[`UpagrahaOptions::new`] и
/// `with_*`-сеттеры.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "UpagrahaOptionsRaw", into = "UpagrahaOptionsRaw")
)]
pub struct UpagrahaOptions {
    sunrise_definition: SunriseDefinition,
    weekday_boundary: WeekdayBoundary,
    vara_override: Option<Vara>,
    part_for_gulika: PartForGulika,
    other_velas_moment: VelaMoment,
    gulika_moment: VelaMoment,
    mandi_moment: VelaMoment,
    mandi_scheme: MandiScheme,
    polar_fallback: PolarFallback,
}

impl Default for UpagrahaOptions {
    fn default() -> Self {
        Self {
            sunrise_definition: SunriseDefinition::VisibleUpperLimb,
            weekday_boundary: WeekdayBoundary::AtSunrise,
            vara_override: None,
            part_for_gulika: PartForGulika::SaturnPart,
            other_velas_moment: VelaMoment::Start,
            gulika_moment: VelaMoment::Start,
            mandi_moment: VelaMoment::Middle,
            mandi_scheme: MandiScheme::SeparateMiddle,
            polar_fallback: PolarFallback::Unavailable,
        }
    }
}

impl From<&UpagrahaOptions> for UpagrahaOptions {
    fn from(value: &UpagrahaOptions) -> Self {
        *value
    }
}

impl UpagrahaOptions {
    /// Опции по умолчанию: видимый восход, вар-день с восхода, Гулика и
    /// кала-велы в начале части, Манди в середине части, нирша не
    /// используется, полярный fallback выключен.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Определение восхода/заката.
    #[must_use]
    pub fn sunrise_definition(self) -> SunriseDefinition {
        self.sunrise_definition
    }

    /// Заменяет определение восхода.
    #[must_use]
    pub fn with_sunrise_definition(mut self, definition: SunriseDefinition) -> Self {
        self.sunrise_definition = definition;
        self
    }

    /// Граница смены вар-дня.
    #[must_use]
    pub fn weekday_boundary(self) -> WeekdayBoundary {
        self.weekday_boundary
    }

    /// Заменяет границу смены вар-дня.
    #[must_use]
    pub fn with_weekday_boundary(mut self, boundary: WeekdayBoundary) -> Self {
        self.weekday_boundary = boundary;
        self
    }

    /// Явно заданный вар-день (если `Some`, переопределяет вычисление по
    /// местной дате).
    #[must_use]
    pub fn vara_override(self) -> Option<Vara> {
        self.vara_override
    }

    /// Задаёт явный вар-день.
    #[must_use]
    pub fn with_vara(mut self, vara: Option<Vara>) -> Self {
        self.vara_override = vara;
        self
    }

    /// Часть, используемая для Гулики и Манди.
    #[must_use]
    pub fn part_for_gulika(self) -> PartForGulika {
        self.part_for_gulika
    }

    /// Заменяет часть для Гулики/Манди.
    #[must_use]
    pub fn with_part_for_gulika(mut self, part: PartForGulika) -> Self {
        self.part_for_gulika = part;
        self
    }

    /// Момент внутри части для Kaala, Mrityu, ArthaPraharaka и YamaGhantaka.
    #[must_use]
    pub fn other_velas_moment(self) -> VelaMoment {
        self.other_velas_moment
    }

    /// Заменяет момент для остальных кала-вел.
    #[must_use]
    pub fn with_other_velas_moment(mut self, moment: VelaMoment) -> Self {
        self.other_velas_moment = moment;
        self
    }

    /// Момент внутри части для Гулики.
    #[must_use]
    pub fn gulika_moment(self) -> VelaMoment {
        self.gulika_moment
    }

    /// Заменяет момент Гулики.
    #[must_use]
    pub fn with_gulika_moment(mut self, moment: VelaMoment) -> Self {
        self.gulika_moment = moment;
        self
    }

    /// Момент внутри части для Манди (в схеме `SeparateMiddle`).
    #[must_use]
    pub fn mandi_moment(self) -> VelaMoment {
        self.mandi_moment
    }

    /// Заменяет момент Манди.
    #[must_use]
    pub fn with_mandi_moment(mut self, moment: VelaMoment) -> Self {
        self.mandi_moment = moment;
        self
    }

    /// Схема расчёта Манди.
    #[must_use]
    pub fn mandi_scheme(self) -> MandiScheme {
        self.mandi_scheme
    }

    /// Заменяет схему Манди.
    #[must_use]
    pub fn with_mandi_scheme(mut self, scheme: MandiScheme) -> Self {
        self.mandi_scheme = scheme;
        self
    }

    /// Поведение при полярном дне/ночи.
    #[must_use]
    pub fn polar_fallback(self) -> PolarFallback {
        self.polar_fallback
    }

    /// Заменяет полярный fallback.
    #[must_use]
    pub fn with_polar_fallback(mut self, fallback: PolarFallback) -> Self {
        self.polar_fallback = fallback;
        self
    }
}

/// Причина недоступности временных упаграх (`vedic.md` §3.5, §11.3).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UpagrahaUnavailable {
    /// В месте рождения нет восхода/заката (полярный день/ночь) или
    /// не удалось найти полный цикл восход → закат → следующий восход.
    NoSunriseOrSunset,
}

impl UpagrahaUnavailable {
    /// Каноническое описание причины.
    #[must_use]
    pub fn message(self) -> &'static str {
        match self {
            Self::NoSunriseOrSunset => "no sunrise or sunset at birth location",
        }
    }
}

/// Положение одной упаграхи.
///
/// Поля приватные; доступны геттеры. Для солнечных упаграх `moment`,
/// `part_index` и `part_lord` равны `None`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "UpagrahaPositionRaw", into = "UpagrahaPositionRaw")
)]
pub struct UpagrahaPosition {
    upagraha: Upagraha,
    longitude: EclipticLongitude,
    sign: Sign,
    degree_in_sign: f64,
    house: HouseNumber,
    moment: Option<Moment>,
    part_index: Option<u8>,
    part_lord: Option<Graha>,
}

impl UpagrahaPosition {
    /// Какая это упаграха.
    #[must_use]
    pub fn upagraha(&self) -> Upagraha {
        self.upagraha
    }

    /// Сидерическая долгота.
    #[must_use]
    pub fn longitude(&self) -> EclipticLongitude {
        self.longitude
    }

    /// Сидерический знак.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Градус внутри знака `[0, 30)`.
    #[must_use]
    pub fn degree_in_sign(&self) -> f64 {
        self.degree_in_sign
    }

    /// Целознаковый дом от натальной Лагны `1..=12`.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Момент, для которого взята Лагна (для временных упаграх — выбранный
    /// момент внутри части; для солнечных — `None`).
    #[must_use]
    pub fn moment(&self) -> Option<&Moment> {
        self.moment.as_ref()
    }

    /// Номер части окна `0..7` (для временных упаграх).
    #[must_use]
    pub fn part_index(&self) -> Option<u8> {
        self.part_index
    }

    /// Управитель части (для временных упаграх; `None` для нирши).
    #[must_use]
    pub fn part_lord(&self) -> Option<Graha> {
        self.part_lord
    }
}

/// Результат расчёта временных упаграх для явного окна дня/ночи.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "TemporalUpagrahasRaw", into = "TemporalUpagrahasRaw")
)]
pub struct TemporalUpagrahas {
    positions: [UpagrahaPosition; 6],
}

const TEMPORAL_ORDER: [Upagraha; 6] = [
    Upagraha::Kaala,
    Upagraha::Mrityu,
    Upagraha::ArthaPraharaka,
    Upagraha::YamaGhantaka,
    Upagraha::Gulika,
    Upagraha::Mandi,
];

impl TemporalUpagrahas {
    /// Положение временной упаграхи; для солнечной — `None`.
    #[must_use]
    pub fn get(&self, upagraha: Upagraha) -> Option<&UpagrahaPosition> {
        let index = TEMPORAL_ORDER
            .iter()
            .position(|candidate| *candidate == upagraha)?;
        Some(&self.positions[index])
    }

    /// Шесть временных упаграх в порядке `[Kaala, Mrityu, ArthaPraharaka,
    /// YamaGhantaka, Gulika, Mandi]`.
    #[must_use]
    pub fn positions(&self) -> &[UpagrahaPosition; 6] {
        &self.positions
    }

    /// Итерирует временные упаграхи.
    pub fn iter(&self) -> impl Iterator<Item = &UpagrahaPosition> {
        self.positions.iter()
    }

    /// Kaala.
    #[must_use]
    pub fn kaala(&self) -> &UpagrahaPosition {
        &self.positions[0]
    }

    /// Mrityu.
    #[must_use]
    pub fn mrityu(&self) -> &UpagrahaPosition {
        &self.positions[1]
    }

    /// Artha Praharaka.
    #[must_use]
    pub fn artha_praharaka(&self) -> &UpagrahaPosition {
        &self.positions[2]
    }

    /// Yama Ghantaka.
    #[must_use]
    pub fn yama_ghantaka(&self) -> &UpagrahaPosition {
        &self.positions[3]
    }

    /// Gulika.
    #[must_use]
    pub fn gulika(&self) -> &UpagrahaPosition {
        &self.positions[4]
    }

    /// Mandi.
    #[must_use]
    pub fn mandi(&self) -> &UpagrahaPosition {
        &self.positions[5]
    }
}

/// Окно солнечного дня вокруг рождения (определение вар-дня).
///
/// `sunrise` — восход, начавший вар-день рождения, `sunset` — закат этого
/// дня, `next_sunrise` — следующий восход; `vara` — эффективный вар-день
/// (с учётом [`WeekdayBoundary`] и `vara_override`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "DayWindowRaw", into = "DayWindowRaw")
)]
pub struct DayWindow {
    sunrise: Moment,
    sunset: Moment,
    next_sunrise: Moment,
    vara: Vara,
}

impl DayWindow {
    /// Создаёт окно солнечного дня и проверяет порядок
    /// `sunrise < sunset < next_sunrise`.
    pub fn new(
        sunrise: Moment,
        sunset: Moment,
        next_sunrise: Moment,
        vara: Vara,
    ) -> Result<Self, Error> {
        let rise_jd = sunrise.utc().to_jd();
        let set_jd = sunset.utc().to_jd();
        let next_jd = next_sunrise.utc().to_jd();
        if !(rise_jd < set_jd && set_jd < next_jd) {
            return Err(Error::Input(InputError::InvalidValue {
                field: "upagraha.window",
                message: "require sunrise < sunset < next_sunrise",
            }));
        }
        Ok(Self {
            sunrise,
            sunset,
            next_sunrise,
            vara,
        })
    }

    /// Восход, начавший вар-день.
    #[must_use]
    pub fn sunrise(&self) -> &Moment {
        &self.sunrise
    }

    /// Закат этого дня.
    #[must_use]
    pub fn sunset(&self) -> &Moment {
        &self.sunset
    }

    /// Следующий восход (конец ночи).
    #[must_use]
    pub fn next_sunrise(&self) -> &Moment {
        &self.next_sunrise
    }

    /// Эффективный вар-день.
    #[must_use]
    pub fn vara(&self) -> Vara {
        self.vara
    }
}

/// Результат расчёта упаграх по карте.
///
/// Солнечные упаграхи присутствуют всегда; временные — если доступно окно
/// восход/закат или включён полярный fallback. Для полярного случая
/// `temporal_unavailable()` возвращает причину.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "UpagrahasRaw", into = "UpagrahasRaw")
)]
pub struct Upagrahas {
    positions: [Option<UpagrahaPosition>; 11],
    solar: SolarUpagrahas,
    day_window: Option<DayWindow>,
    unavailable: Option<UpagrahaUnavailable>,
    options: UpagrahaOptions,
}

impl Upagrahas {
    fn empty(
        solar: SolarUpagrahas,
        positions: [Option<UpagrahaPosition>; 11],
        options: UpagrahaOptions,
    ) -> Self {
        Self {
            positions,
            solar,
            day_window: None,
            unavailable: None,
            options,
        }
    }

    /// Солнечные упаграхи (долготы).
    #[must_use]
    pub fn solar(&self) -> SolarUpagrahas {
        self.solar
    }

    /// Положение упаграхи, если она вычислена.
    #[must_use]
    pub fn get(&self, upagraha: Upagraha) -> Option<&UpagrahaPosition> {
        self.positions[upagraha.index()].as_ref()
    }

    /// Долгота упаграхи, если она вычислена.
    #[must_use]
    pub fn longitude(&self, upagraha: Upagraha) -> Option<EclipticLongitude> {
        self.get(upagraha).map(UpagrahaPosition::longitude)
    }

    /// Итерирует все вычисленные позиции (солнечные, затем временные).
    pub fn positions(&self) -> impl Iterator<Item = &UpagrahaPosition> {
        self.positions.iter().filter_map(Option::as_ref)
    }

    /// Синоним [`Self::positions`].
    pub fn iter(&self) -> impl Iterator<Item = &UpagrahaPosition> {
        self.positions()
    }

    /// Окно солнечного дня и вар-день; `None`, если восход/закат
    /// недоступны.
    #[must_use]
    pub fn day_window(&self) -> Option<&DayWindow> {
        self.day_window.as_ref()
    }

    /// Причина недоступности временных упаграх (полярный случай).
    #[must_use]
    pub fn temporal_unavailable(&self) -> Option<UpagrahaUnavailable> {
        self.unavailable
    }

    /// Доступны ли временные упаграхи.
    #[must_use]
    pub fn has_temporal(&self) -> bool {
        self.unavailable.is_none()
    }

    /// Опции, использованные для расчёта.
    #[must_use]
    pub fn options(&self) -> UpagrahaOptions {
        self.options
    }
}

fn make_position(
    upagraha: Upagraha,
    longitude: EclipticLongitude,
    lagna_sign: Sign,
    moment: Option<Moment>,
    part_index: Option<u8>,
    part_lord: Option<Graha>,
) -> UpagrahaPosition {
    let sign = longitude.sign();
    let distance = (u8::from(sign) + 12 - u8::from(lagna_sign)) % 12;
    let house = HouseNumber::new(distance + 1).expect("whole-sign house is in 1..=12");
    UpagrahaPosition {
        upagraha,
        longitude,
        sign,
        degree_in_sign: longitude.degree_in_sign(),
        house,
        moment,
        part_index,
        part_lord,
    }
}

fn solar_positions(solar: SolarUpagrahas, lagna_sign: Sign) -> [Option<UpagrahaPosition>; 11] {
    let mut positions: [Option<UpagrahaPosition>; 11] = std::array::from_fn(|_| None);
    for (upagraha, longitude) in solar.iter() {
        positions[upagraha.index()] = Some(make_position(
            upagraha, longitude, lagna_sign, None, None, None,
        ));
    }
    positions
}

fn slot_lord(start_index: u8, part: u8) -> Option<Graha> {
    let slot = (start_index + part) % 8;
    if slot == 7 {
        None
    } else {
        Some(weekday_lord(slot))
    }
}

fn find_part(lords: &[Option<Graha>; 8], target: Graha) -> Result<u8, Error> {
    lords
        .iter()
        .position(|lord| *lord == Some(target))
        .map(|index| u8::try_from(index).expect("part index fits in u8"))
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "upagraha.part",
            message: "ruler not found among eight parts",
        }))
}

fn find_nirisha_part(lords: &[Option<Graha>; 8]) -> Result<u8, Error> {
    lords
        .iter()
        .position(Option::is_none)
        .map(|index| u8::try_from(index).expect("part index fits in u8"))
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "upagraha.part",
            message: "lordless part not found among eight parts",
        }))
}

fn moment_from_jd(jd: f64) -> Result<Moment, Error> {
    Moment::from_utc(JulianDate::<Utc>::from_jd(jd)?)
}

fn part_moment(
    start_jd: f64,
    end_jd: f64,
    part_index: u8,
    moment: VelaMoment,
) -> Result<Moment, Error> {
    let span = end_jd - start_jd;
    let index = f64::from(part_index);
    let fraction = match moment {
        VelaMoment::Start => index / 8.0,
        VelaMoment::Middle => (index + 0.5) / 8.0,
        VelaMoment::End => (index + 1.0) / 8.0,
    };
    moment_from_jd(start_jd + fraction * span)
}

fn ghati_for(vara: Vara, is_day: bool) -> f64 {
    const DAY_GHATIS: [f64; 7] = [26.0, 22.0, 18.0, 14.0, 10.0, 6.0, 2.0];
    const NIGHT_GHATIS: [f64; 7] = [10.0, 6.0, 2.0, 26.0, 22.0, 18.0, 14.0];
    if is_day {
        DAY_GHATIS[usize::from(vara.index())]
    } else {
        NIGHT_GHATIS[usize::from(vara.index())]
    }
}

/// Временные упаграхи для явного окна дня/ночи (чистое ядро).
///
/// Параметры:
/// * `window` — окно солнечного дня (`sunrise`, `sunset`, `next_sunrise` и
///   эффективный `vara`); рождение в `[sunrise, sunset)` относится к дню, в
///   `[sunset, next_sunrise)` — к ночи;
/// * `birth` — момент рождения;
/// * `lagna_sign` — сидерический знак натальной Лагны для целознаковых
///   домов;
/// * `options` — моменты внутри частей, Гулика/Манди;
/// * `ascendant_at` — функция сидерической Лагны на произвольный момент
///   (в высокоуровневом [`upagrahas`] это `genitura_chart::angles`).
pub fn temporal_upagrahas<F>(
    window: &DayWindow,
    birth: &Moment,
    lagna_sign: Sign,
    options: &UpagrahaOptions,
    mut ascendant_at: F,
) -> Result<TemporalUpagrahas, Error>
where
    F: FnMut(&Moment) -> Result<EclipticLongitude, Error>,
{
    let vara = window.vara;
    let sunrise = &window.sunrise;
    let sunset = &window.sunset;
    let next_sunrise = &window.next_sunrise;
    let rise_jd = sunrise.utc().to_jd();
    let set_jd = sunset.utc().to_jd();
    let next_jd = next_sunrise.utc().to_jd();
    if !(rise_jd < set_jd && set_jd < next_jd) {
        return Err(Error::Input(InputError::InvalidValue {
            field: "upagraha.window",
            message: "require sunrise < sunset < next_sunrise",
        }));
    }
    let birth_jd = birth.utc().to_jd();
    if !(birth_jd >= rise_jd && birth_jd < next_jd) {
        return Err(Error::Input(InputError::InvalidValue {
            field: "upagraha.birth",
            message: "birth must lie in [sunrise, next_sunrise)",
        }));
    }
    let is_day = birth_jd < set_jd;
    let (start_jd, end_jd) = if is_day {
        (rise_jd, set_jd)
    } else {
        (set_jd, next_jd)
    };

    let start_index = if is_day {
        vara.index()
    } else {
        (vara.index() + 4) % 7
    };
    let mut lords = [None; 8];
    for (index, lord) in lords.iter_mut().enumerate() {
        *lord = slot_lord(
            start_index,
            u8::try_from(index).expect("part index fits in u8"),
        );
    }

    let build = |upagraha: Upagraha,
                 part_index: u8,
                 part_lord: Option<Graha>,
                 moment: Moment,
                 ascendant_at: &mut F| {
        let longitude = ascendant_at(&moment)?;
        Ok::<UpagrahaPosition, Error>(make_position(
            upagraha,
            longitude,
            lagna_sign,
            Some(moment),
            Some(part_index),
            part_lord,
        ))
    };

    let kaala_part = find_part(&lords, Graha::Sun)?;
    let kaala_moment = part_moment(start_jd, end_jd, kaala_part, options.other_velas_moment)?;
    let kaala = build(
        Upagraha::Kaala,
        kaala_part,
        lords[usize::from(kaala_part)],
        kaala_moment,
        &mut ascendant_at,
    )?;

    let mrityu_part = find_part(&lords, Graha::Mars)?;
    let mrityu_moment = part_moment(start_jd, end_jd, mrityu_part, options.other_velas_moment)?;
    let mrityu = build(
        Upagraha::Mrityu,
        mrityu_part,
        lords[usize::from(mrityu_part)],
        mrityu_moment,
        &mut ascendant_at,
    )?;

    let artha_part = find_part(&lords, Graha::Mercury)?;
    let artha_moment = part_moment(start_jd, end_jd, artha_part, options.other_velas_moment)?;
    let artha_praharaka = build(
        Upagraha::ArthaPraharaka,
        artha_part,
        lords[usize::from(artha_part)],
        artha_moment,
        &mut ascendant_at,
    )?;

    let yama_part = find_part(&lords, Graha::Jupiter)?;
    let yama_moment = part_moment(start_jd, end_jd, yama_part, options.other_velas_moment)?;
    let yama_ghantaka = build(
        Upagraha::YamaGhantaka,
        yama_part,
        lords[usize::from(yama_part)],
        yama_moment,
        &mut ascendant_at,
    )?;

    let gulika_part = match options.part_for_gulika {
        PartForGulika::SaturnPart => find_part(&lords, Graha::Saturn)?,
        PartForGulika::EighthPart => find_nirisha_part(&lords)?,
    };
    let gulika_moment = part_moment(start_jd, end_jd, gulika_part, options.gulika_moment)?;
    let gulika = build(
        Upagraha::Gulika,
        gulika_part,
        lords[usize::from(gulika_part)],
        gulika_moment,
        &mut ascendant_at,
    )?;

    let mandi = match options.mandi_scheme {
        MandiScheme::SameAsGulika => {
            let mut position = gulika.clone();
            position.upagraha = Upagraha::Mandi;
            position
        }
        MandiScheme::FixedGhati => {
            let ghati = ghati_for(vara, is_day);
            let fraction = ghati * DEGREES_PER_GHATI;
            let moment = moment_from_jd(start_jd + fraction * (end_jd - start_jd))?;
            let part_index = (fraction * 8.0).floor().clamp(0.0, 7.0) as u8;
            build(
                Upagraha::Mandi,
                part_index,
                lords[usize::from(part_index)],
                moment,
                &mut ascendant_at,
            )?
        }
        MandiScheme::SeparateMiddle => {
            let mandi_part = match options.part_for_gulika {
                PartForGulika::SaturnPart => find_part(&lords, Graha::Saturn)?,
                PartForGulika::EighthPart => find_nirisha_part(&lords)?,
            };
            let mandi_moment = part_moment(start_jd, end_jd, mandi_part, options.mandi_moment)?;
            build(
                Upagraha::Mandi,
                mandi_part,
                lords[usize::from(mandi_part)],
                mandi_moment,
                &mut ascendant_at,
            )?
        }
    };

    Ok(TemporalUpagrahas {
        positions: [kaala, mrityu, artha_praharaka, yama_ghantaka, gulika, mandi],
    })
}

fn horizon_options(definition: SunriseDefinition) -> Result<HorizonOptions, Error> {
    let base = HorizonOptions::new();
    match definition.horizon_altitude_degrees() {
        Some(altitude) => base.horizon_altitude_degrees(altitude),
        None => Ok(base),
    }
}

fn local_offset_hours(moment: &Moment, observer: &Observer) -> f64 {
    match moment.resolution().kind() {
        ResolutionKind::Unambiguous
        | ResolutionKind::FoldEarlier
        | ResolutionKind::FoldLater
        | ResolutionKind::GapShiftedForward
        | ResolutionKind::FixedOffset => moment
            .resolution()
            .utc_offset_seconds()
            .map_or(observer.longitude().degrees() / 15.0, |seconds| {
                f64::from(seconds) / 3600.0
            }),
        // Для UTC-входа и LMT используем местное среднее время по долготе.
        _ => observer.longitude().degrees() / 15.0,
    }
}

fn weekday_from_local_jd(local_jd: f64) -> Result<Vara, Error> {
    let civil = civil_from_julian_date(local_jd)?;
    let noon = CivilDateTime::new(civil.year(), civil.month(), civil.day(), 12, 0, 0)?;
    let jdn = (julian_date_from_civil(&noon) + 0.5).floor() as i64;
    let index = (jdn + 1).rem_euclid(7) as u8;
    Vara::from_index(index).ok_or(Error::Input(InputError::InvalidValue {
        field: "upagraha.vara",
        message: "weekday index is out of range",
    }))
}

fn effective_vara(
    options: &UpagrahaOptions,
    var_day_sunrise_jd: f64,
    birth_jd: f64,
    offset_hours: f64,
) -> Result<Vara, Error> {
    if let Some(vara) = options.vara_override {
        return Ok(vara);
    }
    match options.weekday_boundary {
        WeekdayBoundary::AtSunrise => {
            weekday_from_local_jd(var_day_sunrise_jd + offset_hours / 24.0)
        }
        WeekdayBoundary::AtMidnight => weekday_from_local_jd(birth_jd + offset_hours / 24.0),
    }
}

struct RawWindow {
    sunrise: JulianDate<Utc>,
    sunset: JulianDate<Utc>,
    next_sunrise: JulianDate<Utc>,
}

fn sun_events_between(
    ephemeris: &dyn Ephemeris,
    observer: &Observer,
    start_jd: f64,
    horizon: &HorizonOptions,
) -> Result<Vec<genitura_astro::HorizonEvent>, Error> {
    let start = JulianDate::<Utc>::from_jd(start_jd)?;
    let end = JulianDate::<Utc>::from_jd(start_jd + HORIZON_SEARCH_DAYS)?;
    Ok(horizon_events(ephemeris, observer, Body::Sun, start, end, horizon)?.value)
}

fn find_raw_window(
    ephemeris: &dyn Ephemeris,
    observer: &Observer,
    birth: &Moment,
    options: &UpagrahaOptions,
) -> Result<Option<RawWindow>, Error> {
    let birth_jd = birth.utc().to_jd();
    let horizon = horizon_options(options.sunrise_definition)?;

    // 1. Последний восход не позже рождения: ищем в предыдущем окне и
    //    берём самый поздний Rise.
    let past = sun_events_between(
        ephemeris,
        observer,
        birth_jd - HORIZON_SEARCH_DAYS,
        &horizon,
    )?;
    let Some(sunrise) = past
        .into_iter()
        .filter(|event| event.kind() == HorizonEventKind::Rise)
        .filter(|event| event.utc().to_jd() <= birth_jd)
        .max_by(|left, right| left.utc().to_jd().total_cmp(&right.utc().to_jd()))
        .map(|event| event.utc())
    else {
        return Ok(None);
    };
    let sunrise_jd = sunrise.to_jd();

    // 2. Закат после этого восхода и следующий восход после заката. Для
    //    обычных широт полный солнечный цикл укладывается в окно с запасом.
    let events = sun_events_between(ephemeris, observer, sunrise_jd, &horizon)?;
    let Some(sunset) = events
        .iter()
        .filter(|event| event.kind() == HorizonEventKind::Set)
        .filter(|event| event.utc().to_jd() > sunrise_jd)
        .min_by(|left, right| left.utc().to_jd().total_cmp(&right.utc().to_jd()))
        .map(|event| event.utc())
    else {
        return Ok(None);
    };
    let sunset_jd = sunset.to_jd();
    let Some(next_sunrise) = events
        .iter()
        .filter(|event| event.kind() == HorizonEventKind::Rise)
        .filter(|event| event.utc().to_jd() > sunset_jd)
        .min_by(|left, right| left.utc().to_jd().total_cmp(&right.utc().to_jd()))
        .map(|event| event.utc())
    else {
        return Ok(None);
    };
    let next_jd = next_sunrise.to_jd();
    if birth_jd >= next_jd {
        return Ok(None);
    }
    Ok(Some(RawWindow {
        sunrise,
        sunset,
        next_sunrise,
    }))
}

fn fallback_raw_window(birth: &Moment, offset_hours: f64) -> Result<RawWindow, Error> {
    let birth_jd = birth.utc().to_jd();
    let local_birth_jd = birth_jd + offset_hours / 24.0;
    let civil = civil_from_julian_date(local_birth_jd)?;
    let noon = CivilDateTime::new(civil.year(), civil.month(), civil.day(), 12, 0, 0)?;
    let local_midnight_jd = julian_date_from_civil(&noon) - 0.5;
    let local_six_jd = local_midnight_jd + 6.0 / 24.0;
    let local_sunrise_jd = if local_birth_jd < local_six_jd {
        local_six_jd - 1.0
    } else {
        local_six_jd
    };
    let local_sunset_jd = local_sunrise_jd + 0.5;
    let local_next_jd = local_sunrise_jd + 1.0;
    let to_utc = |local_jd: f64| -> Result<JulianDate<Utc>, Error> {
        JulianDate::<Utc>::from_jd(local_jd - offset_hours / 24.0)
    };
    Ok(RawWindow {
        sunrise: to_utc(local_sunrise_jd)?,
        sunset: to_utc(local_sunset_jd)?,
        next_sunrise: to_utc(local_next_jd)?,
    })
}

/// Окно `06:00–18:00` LMT (неклассическая опция JHora): день от последних
/// 06:00 LMT до 18:00, ночь до следующих 06:00.
fn fixed_six_eighteen_window(birth: &Moment, offset_hours: f64) -> Result<RawWindow, Error> {
    let birth_jd = birth.utc().to_jd();
    let local_birth_jd = birth_jd + offset_hours / 24.0;
    let civil = civil_from_julian_date(local_birth_jd)?;
    let noon = CivilDateTime::new(civil.year(), civil.month(), civil.day(), 12, 0, 0)?;
    let local_midnight_jd = julian_date_from_civil(&noon) - 0.5;
    let local_six_jd = local_midnight_jd + 6.0 / 24.0;
    let local_start_jd = if local_birth_jd < local_six_jd {
        local_six_jd - 1.0
    } else {
        local_six_jd
    };
    let to_utc = |local_jd: f64| -> Result<JulianDate<Utc>, Error> {
        JulianDate::<Utc>::from_jd(local_jd - offset_hours / 24.0)
    };
    Ok(RawWindow {
        sunrise: to_utc(local_start_jd)?,
        sunset: to_utc(local_start_jd + 0.5)?,
        next_sunrise: to_utc(local_start_jd + 1.0)?,
    })
}

fn fill_temporal(positions: &mut [Option<UpagrahaPosition>; 11], temporal: TemporalUpagrahas) {
    for position in temporal.positions {
        let index = position.upagraha.index();
        positions[index] = Some(position);
    }
}

/// Высокоуровневый расчёт всех 11 упаграх по сидерической натальной карте.
///
/// Солнечные упаграхи считаются всегда. Временные вычисляются по восходу,
/// закату и следующему восходу Солнца в месте рождения (поиск вокруг
/// рождения ±7 суток через `genitura_astro::horizon_events`), с Лагной на
/// выбранный момент внутри части.
///
/// # Ошибки
///
/// * [`Error::Input`] с полем `zodiac` — тропическая карта (нужна
///   сидерическая [`NatalChart`]).
/// * [`Error::Input`] с полем `sun` — в карте нет Солнца.
/// * Ошибки эфемерид/времени/координат пробрасываются из
///   `horizon_events` и `Moment`.
///
/// Полярный день/ночь не является ошибкой: результат возвращается с
/// `temporal_unavailable() == Some(NoSunriseOrSunset)`, если не включён
/// [`PolarFallback::EqualDayNight`].
pub fn upagrahas(
    natal: &NatalChart,
    ephemeris: &dyn Ephemeris,
    options: &UpagrahaOptions,
) -> Result<Upagrahas, Error> {
    let vedic = VedicChart::from_natal(natal, VedicOptions::default())?;
    let sun = vedic
        .point(ChartPoint::Body(Body::Sun))
        .ok_or(Error::Input(InputError::InvalidValue {
            field: "sun",
            message: "Sun position is required for upagrahas",
        }))?;
    let lagna_sign = vedic.lagna_sign();
    let solar = solar_upagrahas(sun.longitude());
    let mut positions = solar_positions(solar, lagna_sign);

    let moment = natal.moment();
    let observer = natal.birth().observer();
    let zodiac = natal.zodiac();
    let birth_jd = moment.utc().to_jd();
    let offset_hours = local_offset_hours(moment, observer);

    let raw_window = if options.sunrise_definition == SunriseDefinition::FixedSixEighteenLmt {
        Some(fixed_six_eighteen_window(moment, offset_hours)?)
    } else {
        match find_raw_window(ephemeris, observer, moment, options)? {
            Some(window) => Some(window),
            None => match options.polar_fallback {
                PolarFallback::Unavailable => None,
                PolarFallback::EqualDayNight => Some(fallback_raw_window(moment, offset_hours)?),
            },
        }
    };

    let Some(raw) = raw_window else {
        let mut result = Upagrahas::empty(solar, positions, *options);
        result.unavailable = Some(UpagrahaUnavailable::NoSunriseOrSunset);
        return Ok(result);
    };

    let sunrise_jd = raw.sunrise.to_jd();
    let vara = effective_vara(options, sunrise_jd, birth_jd, offset_hours)?;
    let sunrise = Moment::from_utc(raw.sunrise)?;
    let sunset = Moment::from_utc(raw.sunset)?;
    let next_sunrise = Moment::from_utc(raw.next_sunrise)?;
    let window = DayWindow::new(sunrise, sunset, next_sunrise, vara)?;
    let temporal = temporal_upagrahas(&window, moment, lagna_sign, options, |selected| {
        Ok(angles(selected, observer, zodiac)?.ascendant())
    })?;
    fill_temporal(&mut positions, temporal);

    let mut result = Upagrahas::empty(solar, positions, *options);
    result.day_window = Some(window);
    Ok(result)
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct UpagrahaOptionsRaw {
    sunrise_definition: SunriseDefinition,
    weekday_boundary: WeekdayBoundary,
    vara_override: genitura_core::serde_helpers::RequiredOption<Vara>,
    part_for_gulika: PartForGulika,
    other_velas_moment: VelaMoment,
    gulika_moment: VelaMoment,
    mandi_moment: VelaMoment,
    mandi_scheme: MandiScheme,
    polar_fallback: PolarFallback,
}

#[cfg(feature = "serde")]
impl From<UpagrahaOptions> for UpagrahaOptionsRaw {
    fn from(options: UpagrahaOptions) -> Self {
        Self {
            sunrise_definition: options.sunrise_definition,
            weekday_boundary: options.weekday_boundary,
            vara_override: genitura_core::serde_helpers::RequiredOption(options.vara_override),
            part_for_gulika: options.part_for_gulika,
            other_velas_moment: options.other_velas_moment,
            gulika_moment: options.gulika_moment,
            mandi_moment: options.mandi_moment,
            mandi_scheme: options.mandi_scheme,
            polar_fallback: options.polar_fallback,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<UpagrahaOptionsRaw> for UpagrahaOptions {
    type Error = Error;

    fn try_from(raw: UpagrahaOptionsRaw) -> Result<Self, Self::Error> {
        Ok(UpagrahaOptions {
            sunrise_definition: raw.sunrise_definition,
            weekday_boundary: raw.weekday_boundary,
            vara_override: raw.vara_override.0,
            part_for_gulika: raw.part_for_gulika,
            other_velas_moment: raw.other_velas_moment,
            gulika_moment: raw.gulika_moment,
            mandi_moment: raw.mandi_moment,
            mandi_scheme: raw.mandi_scheme,
            polar_fallback: raw.polar_fallback,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct UpagrahaPositionRaw {
    upagraha: Upagraha,
    longitude: EclipticLongitude,
    sign: Sign,
    degree_in_sign: f64,
    house: HouseNumber,
    moment: genitura_core::serde_helpers::RequiredOption<Moment>,
    part_index: genitura_core::serde_helpers::RequiredOption<u8>,
    part_lord: genitura_core::serde_helpers::RequiredOption<Graha>,
}

#[cfg(feature = "serde")]
impl From<UpagrahaPosition> for UpagrahaPositionRaw {
    fn from(position: UpagrahaPosition) -> Self {
        Self {
            upagraha: position.upagraha,
            longitude: position.longitude,
            sign: position.sign,
            degree_in_sign: position.degree_in_sign,
            house: position.house,
            moment: genitura_core::serde_helpers::RequiredOption(position.moment),
            part_index: genitura_core::serde_helpers::RequiredOption(position.part_index),
            part_lord: genitura_core::serde_helpers::RequiredOption(position.part_lord),
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<UpagrahaPositionRaw> for UpagrahaPosition {
    type Error = Error;

    fn try_from(raw: UpagrahaPositionRaw) -> Result<Self, Self::Error> {
        if raw.sign != raw.longitude.sign() {
            return Err(invalid_upagraha("position sign does not match longitude"));
        }
        let degree = raw.degree_in_sign;
        if !degree.is_finite() || !(0.0..30.0).contains(&degree) {
            return Err(invalid_upagraha("degree_in_sign is out of range"));
        }
        if (degree - raw.longitude.degree_in_sign()).abs() > 1e-9 {
            return Err(invalid_upagraha("position degree does not match longitude"));
        }
        let moment = raw.moment.0;
        let part_index = raw.part_index.0;
        let part_lord = raw.part_lord.0;
        if raw.upagraha.is_solar() {
            if moment.is_some() || part_index.is_some() || part_lord.is_some() {
                return Err(invalid_upagraha(
                    "solar upagraha must not have temporal fields",
                ));
            }
        } else {
            let Some(part_index) = part_index else {
                return Err(invalid_upagraha("temporal upagraha requires part_index"));
            };
            if part_index >= 8 {
                return Err(invalid_upagraha("temporal part_index must be in 0..8"));
            }
            if moment.is_none() {
                return Err(invalid_upagraha("temporal upagraha requires moment"));
            }
        }
        Ok(UpagrahaPosition {
            upagraha: raw.upagraha,
            longitude: raw.longitude,
            sign: raw.sign,
            degree_in_sign: if degree == 0.0 { 0.0 } else { degree },
            house: raw.house,
            moment,
            part_index,
            part_lord,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TemporalUpagrahasRaw {
    positions: [UpagrahaPosition; 6],
}

#[cfg(feature = "serde")]
impl From<TemporalUpagrahas> for TemporalUpagrahasRaw {
    fn from(temporal: TemporalUpagrahas) -> Self {
        Self {
            positions: temporal.positions,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<TemporalUpagrahasRaw> for TemporalUpagrahas {
    type Error = Error;

    fn try_from(raw: TemporalUpagrahasRaw) -> Result<Self, Self::Error> {
        for (index, position) in raw.positions.iter().enumerate() {
            if position.upagraha != TEMPORAL_ORDER[index] {
                return Err(invalid_upagraha(
                    "temporal upagrahas are not in canonical order",
                ));
            }
        }
        Ok(TemporalUpagrahas {
            positions: raw.positions,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DayWindowRaw {
    sunrise: Moment,
    sunset: Moment,
    next_sunrise: Moment,
    vara: Vara,
}

#[cfg(feature = "serde")]
impl From<DayWindow> for DayWindowRaw {
    fn from(window: DayWindow) -> Self {
        Self {
            sunrise: window.sunrise,
            sunset: window.sunset,
            next_sunrise: window.next_sunrise,
            vara: window.vara,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<DayWindowRaw> for DayWindow {
    type Error = Error;

    fn try_from(raw: DayWindowRaw) -> Result<Self, Self::Error> {
        DayWindow::new(raw.sunrise, raw.sunset, raw.next_sunrise, raw.vara)
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct UpagrahasRaw {
    positions: [Option<UpagrahaPosition>; 11],
    solar: SolarUpagrahas,
    day_window: genitura_core::serde_helpers::RequiredOption<DayWindow>,
    unavailable: genitura_core::serde_helpers::RequiredOption<UpagrahaUnavailable>,
    options: UpagrahaOptions,
}

#[cfg(feature = "serde")]
impl From<Upagrahas> for UpagrahasRaw {
    fn from(upagrahas: Upagrahas) -> Self {
        Self {
            positions: upagrahas.positions,
            solar: upagrahas.solar,
            day_window: genitura_core::serde_helpers::RequiredOption(upagrahas.day_window),
            unavailable: genitura_core::serde_helpers::RequiredOption(upagrahas.unavailable),
            options: upagrahas.options,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<UpagrahasRaw> for Upagrahas {
    type Error = Error;

    fn try_from(raw: UpagrahasRaw) -> Result<Self, Self::Error> {
        let solar_values = raw.solar.longitudes();
        for index in 0..5 {
            let Some(position) = raw.positions[index].as_ref() else {
                return Err(invalid_upagraha("solar upagraha position is missing"));
            };
            if position.upagraha != Upagraha::ALL[index]
                || position.longitude != solar_values[index]
            {
                return Err(invalid_upagraha(
                    "solar upagraha position does not match solar longitudes",
                ));
            }
        }
        let day_window = raw.day_window.0;
        let unavailable = raw.unavailable.0;
        match (&day_window, unavailable) {
            (None, Some(UpagrahaUnavailable::NoSunriseOrSunset)) => {
                if raw.positions.iter().skip(5).any(Option::is_some) {
                    return Err(invalid_upagraha(
                        "temporal upagrahas must be absent when unavailable",
                    ));
                }
            }
            (Some(window), None) => {
                let rise_jd = window.sunrise.utc().to_jd();
                let next_jd = window.next_sunrise.utc().to_jd();
                for (index, slot) in raw.positions.iter().enumerate().skip(5) {
                    let Some(position) = slot.as_ref() else {
                        return Err(invalid_upagraha("temporal upagraha position is missing"));
                    };
                    if position.upagraha != Upagraha::ALL[index] {
                        return Err(invalid_upagraha(
                            "temporal upagraha position does not match canonical order",
                        ));
                    }
                    let moment_jd = position
                        .moment
                        .as_ref()
                        .map(|moment| moment.utc().to_jd())
                        .ok_or_else(|| invalid_upagraha("temporal upagraha requires moment"))?;
                    if !(rise_jd..next_jd).contains(&moment_jd) {
                        return Err(invalid_upagraha(
                            "temporal upagraha moment is outside day window",
                        ));
                    }
                }
            }
            _ => {
                return Err(invalid_upagraha(
                    "day window and temporal availability are inconsistent",
                ));
            }
        }
        Ok(Upagrahas {
            positions: raw.positions,
            solar: raw.solar,
            day_window,
            unavailable,
            options: raw.options,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use genitura_time::{AmbiguityPolicy, TimeZone};

    fn utc_moment(iso: &str) -> Moment {
        let civil = CivilDateTime::parse_iso(iso).expect("civil");
        Moment::from_local(civil, TimeZone::Utc, None, AmbiguityPolicy::default()).expect("moment")
    }

    #[test]
    fn utc_input_uses_observer_longitude_lmt_for_vara_weekday() {
        let observer = Observer::new(
            genitura_core::GeographicLatitude::from_degrees(-33.87).unwrap(),
            genitura_core::GeographicLongitude::from_degrees(151.21).unwrap(),
            0.0,
        )
        .unwrap();
        // Понедельник 21:30 UTC в Сиднее (LMT ~+10ч05м) — уже вторник.
        let moment = utc_moment("2024-07-15T21:30:00");
        let offset = local_offset_hours(&moment, &observer);
        assert!((offset - 151.21 / 15.0).abs() < 1e-12);
        let local_jd = moment.utc().to_jd() + offset / 24.0;
        assert_eq!(weekday_from_local_jd(local_jd).unwrap(), Vara::Tuesday);
        // Для UTC-входа без долготы (нулевой меридиан) это понедельник.
        let greenwich = Observer::new(
            genitura_core::GeographicLatitude::from_degrees(51.48).unwrap(),
            genitura_core::GeographicLongitude::from_degrees(0.0).unwrap(),
            0.0,
        )
        .unwrap();
        let offset = local_offset_hours(&moment, &greenwich);
        assert_eq!(offset, 0.0);
        assert_eq!(
            weekday_from_local_jd(moment.utc().to_jd() + offset / 24.0).unwrap(),
            Vara::Monday
        );
    }

    #[test]
    fn iana_resolution_uses_stored_utc_offset() {
        let observer = Observer::new(
            genitura_core::GeographicLatitude::from_degrees(55.7558).unwrap(),
            genitura_core::GeographicLongitude::from_degrees(37.6173).unwrap(),
            0.0,
        )
        .unwrap();
        let civil = CivilDateTime::parse_iso("2024-07-17T03:00:00").unwrap();
        let zone = TimeZone::Iana(genitura_time::TzId::new("Europe/Moscow").unwrap());
        let moment =
            Moment::from_local(civil, zone, Some(&observer), AmbiguityPolicy::default()).unwrap();
        let offset = local_offset_hours(&moment, &observer);
        assert_eq!(offset, 3.0);
        let local_jd = moment.utc().to_jd() + offset / 24.0;
        assert_eq!(weekday_from_local_jd(local_jd).unwrap(), Vara::Wednesday);
        let noon = CivilDateTime::new(2024, 7, 17, 12, 0, 0).unwrap();
        assert_eq!(
            weekday_from_local_jd(noon.julian_date()).unwrap(),
            Vara::Wednesday
        );
    }

    #[test]
    fn fixed_six_eighteen_lmt_window_handles_day_and_pre_dawn() {
        let noon = utc_moment("2000-01-01T12:00:00");
        let window = fixed_six_eighteen_window(&noon, 0.0).unwrap();
        assert!((window.sunrise.to_jd() - (noon.utc().to_jd() - 0.25)).abs() < 1e-9);
        assert!((window.sunset.to_jd() - (noon.utc().to_jd() + 0.25)).abs() < 1e-9);
        assert!((window.next_sunrise.to_jd() - (noon.utc().to_jd() + 0.75)).abs() < 1e-9);

        // 03:00 UTC: ночь предыдущего дня (начало в 06:00 вчера).
        let pre_dawn = utc_moment("2000-01-01T03:00:00");
        let window = fixed_six_eighteen_window(&pre_dawn, 0.0).unwrap();
        assert!((pre_dawn.utc().to_jd() - window.sunrise.to_jd() - 0.875).abs() < 1e-9);
        assert!((pre_dawn.utc().to_jd() - window.sunset.to_jd() - 0.375).abs() < 1e-9);
        assert!((window.next_sunrise.to_jd() - pre_dawn.utc().to_jd() - 0.125).abs() < 1e-9);

        // Смещение LMT +3 ч сдвигает границы в UTC на 3 часа назад.
        let window = fixed_six_eighteen_window(&noon, 3.0).unwrap();
        assert!((noon.utc().to_jd() - window.sunrise.to_jd() - 0.375).abs() < 1e-9);
        assert!((window.sunset.to_jd() - noon.utc().to_jd() - 0.125).abs() < 1e-9);
    }
}

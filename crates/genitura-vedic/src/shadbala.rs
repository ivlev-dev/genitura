//! Шадбала (шесть сил) и Дрик-бала для семи грах по классическим правилам
//! БПХШ (гл. 27, 26, 79) и традиции Шрипати / Б. В. Рамана.
//!
//! Слой работает поверх [`VedicChart`] (сидерические долготы D-1, знаки,
//! целознаковые дома, все 16 варг, момент карты) и, если они есть, эфемеридных
//! сведений точки ([`crate::chart::PointEphemeris`]: скорость, направление,
//! широта, расстояние). Раху и Кету в классическую Шадбалу не входят:
//! [`Shadbala::planet`] возвращает для них `None`, а [`shadbala`] требует
//! наличие всех семи грах от Солнца до Сатурна.
//!
//! # Единицы
//!
//! Все численные компоненты хранятся в **вирупах** (шаштиамшах): `1 рупа =
//! 60 вируп`. У каждого компонента есть методы `*_virupas`/`*_rupas` или
//! `total_virupas`/`total_rupas`; деление на [`VIRUPAS_PER_RUPA`] выполняется
//! только при преобразовании в рупы. Суммы компонентов не округляются до
//! вывода.
//!
//! # Что реализовано и с какими соглашениями
//!
//! ## Стхана-бала (BPHS 27.1–6)
//!
//! Пять подкомпонентов (в БПХШ их пять; [`SthanaBala`] содержит все):
//!
//! * **Учча-бала** (27.1): дуга от точки глубокой дебитации (эквивалентно —
//!   от точки экзальтации), свёрнутая в `0..=180°`, делённая на 3 (0…60).
//!   Точки экзальтации: Солнце 10° Овна, Луна 3° Тельца, Марс 28° Козерога,
//!   Меркурий 15° Девы, Юпитер 5° Рака, Венера 27° Рыб, Сатурн 20° Весов.
//! * **Саптаваргаджа-бала** (27.2–4): D1, D2, D3, D7, D9, D12, D30 из
//!   [`VedicPoint::vargas`] (с учётом [`crate::VedicOptions::varga`]). Отношение к
//!   управителю знака — **составное (панчадха)**: естественная дружба по
//!   BPHS 3 и временная по домам D-1 (2,3,4,10,11,12 — друзья; 1,5,6,7,8,9 —
//!   враги). Сама таблица баллов — параметр
//!   [`SaptavargajaScheme`]: по умолчанию буквальная таблица БПХШ в переводе
//!   Сантханама `45/30/20/15/10/4/2` (`BphsSanthanam`); альтернатива —
//!   шкала Шрипати/Б. В. Рамана `45/30/22.5/15/7.5/3.75/1.875` (`Sripati`).
//!   Мулатрикона по умолчанию учитывается только в D-1
//!   ([`MoolatrikonaScope::D1Only`]); в остальных варгах знак мулатриконы
//!   оценивается как собственный знак (30). Это соглашение Б. В. Рамана;
//!   переключается на [`MoolatrikonaScope::AllVargas`]. Экзальтация в
//!   саптаваргадже отдельно не премируется (она входит только в учча-балу).
//! * **Оджа-югма-рашьянша-бала** (27.4½): по 15 вируп за нечётный знак
//!   D-1 и нечётный знак D-9 для Солнца, Марса, Юпитера, Меркурия и Сатурна;
//!   по 15 за чётный знак и чётную навамшу для Луны и Венеры. Максимум 30.
//! * **Кендради-бала** (27.5): кендра (1,4,7,10) — 60, панапхара
//!   (2,5,8,11) — 30, апоклима (3,6,9,12) — 15.
//! * **Дреккана-бала** (27.5): 15 вируп мужским планетам (Солнце, Марс,
//!   Юпитер) в первой дреккане знака (0–10°), нейтральным (Меркурий, Сатурн)
//!   во второй (10–20°), женским (Луна, Венера) в третьей (20–30°).
//!   Это распространённая редакция; в англ. переводе Сантханама порядок
//!   женской/нейтральной дрекканы местами переставлен, здесь взят порядок
//!   Шрипати и большинства программ.
//!
//! ## Диг-бала (BPHS 27.7–8)
//!
//! Направления максимальной силы: Солнце и Марс — юг (10-й дом), Юпитер и
//! Меркурий — восток (1-й), Луна и Венера — север (4-й), Сатурн — запад
//! (7-й). Так как [`VedicChart`] использует целознаковые дома, «слабейшая
//! точка» — середина знака противоположного дома (`знак*30° + 15°`),
//! диг-бала = свёрнутая в `0..=180°` дуга от неё, делённая на 3 (0…60).
//! Это целознаковое соглашение; при дробных бхавах использовались бы их
//! середины.
//!
//! ## Кала-бала (BPHS 27.8–17)
//!
//! * **Натхоннатха** (27.8–9): непрерывно, 5 вируп на час от полуночи к
//!   полудню. Солнце, Юпитер, Венера получают `5·d`, Луна, Марс, Сатурн —
//!   `60 − 5·d`, где `d` — часы от ближайшей полуночи (0…12); Меркурий
//!   всегда 60.
//! * **Пакша** (27.10–11): элонгация Луна−Солнце, свёрнутая в `0..=180°`,
//!   делённая на 3 — доля благотворных (Луна, Меркурий, Венера, Юпитер);
//!   вредительные (Солнце, Марс, Сатурн) получают `60 − доля`. Пакша-бала
//!   Луны удваивается (0…120). Это редакция БПХШ 27.11 (Меркурий входит в
//!   благотворную группу независимо от соединений).
//! * **Трибхага** (27.12): день делится на три равные части (от восхода до
//!   заката): первая — Меркурий, вторая — Солнце, третья — Сатурн; ночь
//!   (закат–следующий восход): первая — Луна, вторая — Венера, третья —
//!   Марс. Управитель части получает 60; Юпитер всегда получает 60.
//! * **Варша-маса-дина-хора** (27.13): управитель года — 15, месяца — 30,
//!   дня (вар-дня от восхода) — 45, хоры (1/24 суток от восхода; порядок
//!   халдейский от управителя вар-дня) — 60. Варша- и маса-управители
//!   требуют знания санкранти/ахарганы и задаются явно в
//!   [`ShadbalaOptions`]; по умолчанию они не заданы и дают 0 (в результат
//!   попадает только фактически начисленное). Вар-день и хора по умолчанию
//!   выводятся из локального гражданского времени момента карты (до восхода
//!   — предыдущий вар-день).
//! * **Аяна** (27.15–17): по сидерической долготе + айанамша считается
//!   тропическая долгота, бхуджа (расстояние до ближайшего равноденствия
//!   0…90°), линейная шкала кханд `45/33/12` даёт `k` (0…90); при
//!   благоприятном полушарии берётся `(90 + k)/3`, при неблагоприятном —
//!   `(90 − k)/3` (0…60). Благоприятно северное склонение (долгота 0…180°)
//!   для Солнца, Марса, Юпитера, Венеры; южное — для Луны и Сатурна;
//!   Меркурий всегда плюс. Аяна-бала Солнца удваивается (0…120) по
//!   примечанию Сантханама к 27.17. Если айанамша неизвестна, берётся сдвиг
//!   зодиака из карты ([`VedicChart::zodiac_offset_degrees`]) либо 0
//!   (сидерическая долгота трактуется как тропическая) — это явное
//!   допущение, задавайте [`ShadbalaOptions::with_ayanamsa_deg`].
//! * **Юддха** (27.20, 79.9): если две из пяти «звёздных» грах (Марс,
//!   Меркурий, Юпитер, Венера, Сатурн) стоят в одном знаке и в пределах 1°
//!   по долготе, разница их предварительных Шадбал (без юддхи) прибавляется
//!   победителю и вычитается из побеждённого. Победитель по
//!   [`YuddhaRule::NorthernLatitudeWithVenus`] (по умолчанию): Венера, если
//!   она участвует; иначе планета с большей северной эклиптической широтой
//!   (при равенстве — с меньшей долготой; если широты нет у одной из пары,
//!   пара пропускается). Альтернатива — `LowerLongitude` (меньшая долгота).
//!   `Disabled` отключает юддху.
//!
//! ## Чешта-бала (BPHS 27.18, 21–25)
//!
//! * Солнце: чешта равна его аяна-бале (27.18).
//! * Луна: чешта равна её пакша-бале (27.18).
//! * Марс–Сатурн: если в опциях задана `cheshta_kendra_deg` (дуга от
//!   сигхроччи до средней долготы, свёрнутая в `0..=180°`), применяется
//!   точная формула БПХШ 27.24–25: `кендра / 3` (0…60).
//! * Иначе, если у точки есть скорость/направление, применяется **явно
//!   упрощённая** шкала движения [`CheshtaMotion`] по БПХШ 27.21–23
//!   (60/30/15/30/15/7.5/45/30): ретроградность (скорость < 0 или
//!   `Motion::Retrograde`) — `Vakra` 60; стоянка (`|скорость| ≤ 0.01°/сут`)
//!   — `Vikala` 15; прямое движение классифицируется по отношению к средней
//!   видимой суточной скорости (`<0.25` — `Mandatara` 15, `<0.75` — `Manda`
//!   30, `≤1.25` — `Sama` 7.5, иначе `Chara` 45). Порог стоянки и границы
//!   отношения — соглашение реализации, а не текст БПХШ; `Anuvakra` и
//!   `Atichara` без знания предыдущей позиции не определяются. Точное
//!   правило 27.24–25 требует средней долготы и сигхроччи, которых в
//!   [`VedicChart`] нет; поэтому шкала скорости — замена, а не полная
//!   формула.
//! * Если данных нет вовсе, [`MissingCheshtaPolicy::Zero`] (по умолчанию)
//!   даёт 0 вируп с [`CheshtaSource::Missing`], а
//!   [`MissingCheshtaPolicy::Error`] возвращает [`Error::Input`] с полем
//!   `shadbala.cheshta`.
//!
//! ## Найсаргика-бала (BPHS 27.14)
//!
//! Фиксированные значения: Солнце 60, Луна 60·6/7 ≈ 51.43, Венера 60·5/7 ≈
//! 42.86, Юпитер 60·4/7 ≈ 34.29, Меркурий 60·3/7 ≈ 25.71, Марс 60·2/7 ≈
//! 17.14, Сатурн 60/7 ≈ 8.57.
//!
//! ## Дрик-бала (BPHS 26.6–12, 27.19)
//!
//! Сначала для каждой пары «аспектор → цель» считается **спхута-дришти**
//! (точный градусный аспект) по дуге `DK = (долгота цели − долгота
//! аспектора) mod 360°`:
//!
//! * `0..30°` — 0, `30..60°` — `(DK−30)/2`, `60..90°` — `15+(DK−60)`,
//!   `90..120°` — `(120−DK)/2+30`, `120..150°` — `150−DK`,
//!   `150..180°` — `2·(DK−150)`, `180..300°` — `(300−DK)/2`,
//!   `300..360°` — 0;
//! * специальные добавки: Марс `+15` на `[90,120)` и `[210,240)`, Юпитер
//!   `+30` на `[120,150)` и `[240,270)`, Сатурн `+45` на `[60,90)` и
//!   `[270,300)`; сумма ограничивается 60.
//!
//! Затем по 27.19: четверть аспекта благотворной грахи прибавляется,
//! четверть вредительной — вычитается; полный аспект Меркурия и Юпитера
//! добавляется сверх этого («super add»). В [`DrikBalaScheme::Bphs27_19`]
//! (по умолчанию) это именно добавка к четверти (итого 1.25 аспекта для
//! благотворного Меркурия/Юпитера); в [`DrikBalaScheme::QuarterOnly`] —
//! только четверти. Благотворность: Юпитер и Венера — всегда; Луна — в
//! Шукла-пакше (элонгация ≤ 180°), в Кришна-пакше вредительна; Меркурий —
//! по [`ShadbalaOptions::with_mercury_benefic`] (по умолчанию благотворный,
//! соединения/сожжение не оцениваются); Солнце, Марс, Сатурн — вредительные.
//! Дрик-бала может быть отрицательной.
//!
//! ## Ишта/Каштха-пхала, сожжение и Балади-авастха (расширения)
//!
//! * **Ишта/Каштха-пхала**: `Ishta = sqrt(Uchcha × Cheshta)`, `Kashta =
//!   sqrt((60 − Uchcha) × (60 − Cheshta))`, где `Uchcha` — учча-бала `[0,
//!   60]`, `Cheshta` — чешта-бала, ограниченная `[0, 60]` (у Солнца/Луны
//!   чешта может достигать 120; для формулы берётся `min(cheshta, 60)`).
//!   Формула распространённой традиции (BPHS/Phaladeepika); явного вывода
//!   в проверенных главах BPHS 27 нет — это помеченное расширение.
//! * **Сожжение**: угловое расстояние `d = min((λ − λ_Sun) mod 360, 360 −
//!   …)` сравнивается с орбисом: Луна 12°, Марс 17°, Меркурий 14° (12° при
//!   ретроградности), Юпитер 11°, Венера 10° (8° при ретроградности),
//!   Сатурн 15° (стандартные орбисы BPHS/Phaladeepika). Для Солнца —
//!   `None`; отключается [`CombustionPolicy::Disabled`].
//! * **Балади-авастха**: по градусу внутри знака `[0, 30)`: `Bala` `[0, 6)`,
//!   `Kumara` `[6, 12)`, `Yuva` `[12, 18)`, `Vriddha` `[18, 24)`, `Mrita`
//!   `[24, 30)`. По умолчанию прямой отсчёт (`Direct`);
//!   [`BaladiAvasthaRule::OddForwardEvenReverse`] отсчитывает от конца знака
//!   в чётных знаках (`30° − градус`). Деептади и прочие школы авастх не
//!   реализованы.
//!
//! ## Минимальные требования (BPHS 27.32–33)
//!
//! Солнце 390, Луна 360, Марс 300, Меркурий 420, Юпитер 390, Венера 330,
//! Сатурн 300 вируп (6.5, 6.0, 5.0, 7.0, 6.5, 5.5, 5.0 рупы). `ratio = total
//! / required`; [`PlanetShadbala::is_strong`] истинно при `total ≥ required`
//! (с допуском `1e-9`).
//!
//! # Входные данные времени
//!
//! [`VedicChart`] хранит момент, но не место и не восход/закат. По умолчанию
//! часы от полуночи и гражданская дата берутся из локального гражданского
//! времени момента карты (`Moment::resolution().civil()`), а восход/закат
//! предполагаются в 06:00/18:00. Это **не** местное видимое солнечное время:
//! для точного расчёта задайте `with_hours_from_midnight`, `with_day_window`
//! и `with_vara`. Варша- и маса-управители задаются явно
//! (`with_varsha_lord`, `with_masa_lord`).

use genitura_core::{EclipticLongitude, Error, HouseNumber, InputError, Sign};
use genitura_time::julian_date_from_civil;

use crate::chart::{VedicChart, VedicPoint};
use crate::drishti::Graha;
use crate::sign_index;
use crate::upagraha::Vara;
use crate::varga::Varga;

/// Число вируп (шаштиамш) в одной рупе.
pub const VIRUPAS_PER_RUPA: f64 = 60.0;

/// Семь грах, для которых считается Шадбала, в каноническом порядке БПХШ:
/// Солнце, Луна, Марс, Меркурий, Юпитер, Венера, Сатурн.
pub const SHADBALA_GRAHAS: [Graha; 7] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
];

/// Минимальные требования Шадбалы в вирупах (BPHS 27.32–33).
///
/// Порядок соответствует [`SHADBALA_GRAHAS`]: 390, 360, 300, 420, 390, 330,
/// 300 вируп (6.5, 6.0, 5.0, 7.0, 6.5, 5.5, 5.0 рупы).
pub const SHADBALA_REQUIRED_MINIMUM_VIRUPAS: [f64; 7] =
    [390.0, 360.0, 300.0, 420.0, 390.0, 330.0, 300.0];

const EPSILON: f64 = 1e-9;
/// Порог «стояния» по скорости долготы (градусы в сутки) для упрощённой
/// шкалы чешта-балы. Это соглашение реализации, а не число из БПХШ.
const STATIONARY_SPEED_EPSILON_DEG_PER_DAY: f64 = 0.01;

const EXALTATION_LONGITUDE_DEG: [f64; 7] = [
    10.0,  // Sun: 10° Aries
    33.0,  // Moon: 3° Taurus
    298.0, // Mars: 28° Capricorn
    165.0, // Mercury: 15° Virgo
    95.0,  // Jupiter: 5° Cancer
    357.0, // Venus: 27° Pisces
    200.0, // Saturn: 20° Libra
];

const NAISARGIKA_VIRUPAS: [f64; 7] = [
    420.0 / 7.0, // Sun = 60
    360.0 / 7.0, // Moon
    120.0 / 7.0, // Mars
    180.0 / 7.0, // Mercury
    240.0 / 7.0, // Jupiter
    300.0 / 7.0, // Venus
    60.0 / 7.0,  // Saturn
];

const AYANA_KHANDAS: [f64; 3] = [45.0, 33.0, 12.0];

/// Средняя видимая геоцентрическая суточная скорость (градусы/сутки) для
/// упрощённой шкалы чешта-балы. Для Меркурия и Венеры долгосрочное среднее
/// геоцентрическое движение равно солнечному.
const MEAN_APPARENT_DAILY_MOTION: [f64; 7] = [
    0.985_647,  // Sun (не используется)
    13.176_396, // Moon (не используется)
    0.524_033,  // Mars
    0.985_647,  // Mercury (geocentric mean equals Sun's mean)
    0.083_091,  // Jupiter
    0.985_647,  // Venus (geocentric mean equals Sun's mean)
    0.033_459,  // Saturn
];

const SAPTAVARGAS: [Varga; 7] = [
    Varga::D1,
    Varga::D2,
    Varga::D3,
    Varga::D7,
    Varga::D9,
    Varga::D12,
    Varga::D30,
];

fn shadbala_index(graha: Graha) -> Option<usize> {
    match graha {
        Graha::Sun => Some(0),
        Graha::Moon => Some(1),
        Graha::Mars => Some(2),
        Graha::Mercury => Some(3),
        Graha::Jupiter => Some(4),
        Graha::Venus => Some(5),
        Graha::Saturn => Some(6),
        Graha::Rahu | Graha::Ketu => None,
    }
}

fn graha_all_index(graha: Graha) -> usize {
    match graha {
        Graha::Sun => 0,
        Graha::Moon => 1,
        Graha::Mercury => 2,
        Graha::Venus => 3,
        Graha::Mars => 4,
        Graha::Jupiter => 5,
        Graha::Saturn => 6,
        Graha::Rahu => 7,
        Graha::Ketu => 8,
    }
}

fn graha_from_all_index(index: usize) -> Option<Graha> {
    Graha::ALL.get(index).copied()
}

/// Минимальное требование Шадбалы для грахи в вирупах; для узлов — `None`.
#[must_use]
pub fn required_minimum_virupas(graha: Graha) -> Option<f64> {
    shadbala_index(graha).map(|index| SHADBALA_REQUIRED_MINIMUM_VIRUPAS[index])
}

/// Шкала баллов саптаваргаджи (BPHS 27.2–4).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SaptavargajaScheme {
    /// Буквальная таблица перевода БПХШ Р. Сантханама: 45, 30, 20, 15, 10,
    /// 4, 2 вирупы.
    #[default]
    BphsSanthanam,
    /// Шкала Шрипати / Б. В. Рамана: 45, 30, 22.5, 15, 7.5, 3.75, 1.875.
    Sripati,
}

/// Достоинство планеты в одном из семи варг (саптаваргаджа).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SaptavargajaDignity {
    /// Мулатрикона (в D-1; либо во всех варгах при
    /// [`MoolatrikonaScope::AllVargas`]).
    Moolatrikona,
    /// Собственный знак.
    OwnSign,
    /// Большой друг (адхимитра).
    GreatFriend,
    /// Друг (митра).
    Friend,
    /// Нейтрал (сама).
    Neutral,
    /// Враг (шатру).
    Enemy,
    /// Большой враг (адхишатру).
    GreatEnemy,
}

impl SaptavargajaDignity {
    /// Баллы достоинства в вирупах по выбранной шкале.
    #[must_use]
    pub fn virupas(self, scheme: SaptavargajaScheme) -> f64 {
        match scheme {
            SaptavargajaScheme::BphsSanthanam => match self {
                Self::Moolatrikona => 45.0,
                Self::OwnSign => 30.0,
                Self::GreatFriend => 20.0,
                Self::Friend => 15.0,
                Self::Neutral => 10.0,
                Self::Enemy => 4.0,
                Self::GreatEnemy => 2.0,
            },
            SaptavargajaScheme::Sripati => match self {
                Self::Moolatrikona => 45.0,
                Self::OwnSign => 30.0,
                Self::GreatFriend => 22.5,
                Self::Friend => 15.0,
                Self::Neutral => 7.5,
                Self::Enemy => 3.75,
                Self::GreatEnemy => 1.875,
            },
        }
    }

    /// Каноническое имя достоинства.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Moolatrikona => "Moolatrikona",
            Self::OwnSign => "OwnSign",
            Self::GreatFriend => "GreatFriend",
            Self::Friend => "Friend",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
            Self::GreatEnemy => "GreatEnemy",
        }
    }
}

/// Область применения мулатриконы в саптаваргаджа-бале.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MoolatrikonaScope {
    /// Мулатрикона учитывается только в D-1 (по умолчанию; соглашение
    /// Б. В. Рамана). В остальных варгах знак мулатриконы — собственный.
    #[default]
    D1Only,
    /// Знак мулатриконы даёт 45 вируп в любой из семи варг.
    AllVargas,
}

/// Поведение при отсутствии данных для чешта-балы Марса–Сатурна.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MissingCheshtaPolicy {
    /// Явный ноль с [`CheshtaSource::Missing`] (по умолчанию).
    #[default]
    Zero,
    /// Ошибка [`Error::Input`] с полем `shadbala.cheshta`.
    Error,
}

/// Восемь состояний движения грахи (BPHS 27.21–23).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CheshtaMotion {
    /// Вакра — ретроградность (60).
    Vakra,
    /// Анувакра — ретроградный вход в предыдущий знак (30).
    Anuvakra,
    /// Викала — стоянка, отсутствие движения (15).
    Vikala,
    /// Манда — замедленное движение (30).
    Manda,
    /// Мандатара — ещё более медленное (15).
    Mandatara,
    /// Сама — обычное/умеренное движение (7.5).
    Sama,
    /// Чара — ускоренное движение (45).
    Chara,
    /// Атичара — ускоренный вход в следующий знак (30).
    Atichara,
}

impl CheshtaMotion {
    /// Баллы движения в вирупах по БПХШ 27.21–23.
    #[must_use]
    pub fn virupas(self) -> f64 {
        match self {
            Self::Vakra => 60.0,
            Self::Anuvakra => 30.0,
            Self::Vikala => 15.0,
            Self::Manda => 30.0,
            Self::Mandatara => 15.0,
            Self::Sama => 7.5,
            Self::Chara => 45.0,
            Self::Atichara => 30.0,
        }
    }

    /// Каноническое имя состояния.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Vakra => "Vakra",
            Self::Anuvakra => "Anuvakra",
            Self::Vikala => "Vikala",
            Self::Manda => "Manda",
            Self::Mandatara => "Mandatara",
            Self::Sama => "Sama",
            Self::Chara => "Chara",
            Self::Atichara => "Atichara",
        }
    }
}

/// Источник значения чешта-балы.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CheshtaSource {
    /// Солнце: чешта равна аяна-бале (BPHS 27.18).
    SunAyana,
    /// Луна: чешта равна пакша-бале (BPHS 27.18).
    MoonPaksha,
    /// Точная формула БПХШ 27.24–25 по заданной чешта-кендре.
    Kendra,
    /// Упрощённая шкала движения по скорости/направлению.
    SpeedGrade,
    /// Данных нет; возвращён явный ноль.
    Missing,
}

/// Правило определения победителя в планетарной войне (юддхе).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum YuddhaRule {
    /// Юддха не рассчитывается (все поправки равны 0).
    Disabled,
    /// БПХШ 79.9 / Сурья-сиддханта: Венера побеждает, если участвует;
    /// иначе побеждает планета с большей северной эклиптической широтой.
    /// Если широта неизвестна хотя бы у одной планеты пары, пара
    /// пропускается.
    #[default]
    NorthernLatitudeWithVenus,
    /// Распространённое упрощение: побеждает планета с меньшей долготой
    /// внутри знака (широта не нужна).
    LowerLongitude,
}

/// Схема расчёта Дрик-балы по BPHS 27.19.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DrikBalaScheme {
    /// Четверть благотворного аспекта прибавляется, четверть вредительного
    /// вычитается, и полный аспект Меркурия и Юпитера добавляется сверх
    /// этого (буквальное «super add» 27.19; по умолчанию).
    #[default]
    Bphs27_19,
    /// Только четверти аспектов (без дополнительного полного аспекта
    /// Меркурия и Юпитера).
    QuarterOnly,
}

/// Политка расчёта сожжения (combustion) в [`PlanetShadbala`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CombustionPolicy {
    /// Не рассчитывать сожжение (`combustion()` — `None`).
    Disabled,
    /// Стандартные орбисы: Луна 12°, Марс 17°, Меркурий 14°/12° (ретро),
    /// Юпитер 11°, Венера 10°/8° (ретро), Сатурн 15° (по умолчанию).
    #[default]
    Standard,
}

/// Правило Балади-авастхи от градуса в знаке.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BaladiAvasthaRule {
    /// Прямой отсчёт от начала знака (по умолчанию).
    #[default]
    Direct,
    /// В нечётных (мужских) знаках прямой отсчёт, в чётных (женских) —
    /// обратный (`30° − градус`).
    OddForwardEvenReverse,
}

/// Балади-авастха планеты (BPHS-традиция; состояние «возраста»).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BaladiAvastha {
    /// Младенчество `[0°, 6°)`.
    Bala,
    /// Детство `[6°, 12°)`.
    Kumara,
    /// Юность/зрелость `[12°, 18°)`.
    Yuva,
    /// Старость `[18°, 24°)`.
    Vriddha,
    /// Смерть/исчерпание `[24°, 30°)`.
    Mrita,
}

impl BaladiAvastha {
    /// Каноническое имя.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bala => "Bala",
            Self::Kumara => "Kumara",
            Self::Yuva => "Yuva",
            Self::Vriddha => "Vriddha",
            Self::Mrita => "Mrita",
        }
    }
}

/// Ишта- и Каштха-пхала планеты в вирупах.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct IshtaKashtaPhala {
    ishta_virupas: f64,
    kashta_virupas: f64,
}

impl IshtaKashtaPhala {
    /// Ишта-пхала (благотворный результат) в вирупах.
    #[must_use]
    pub fn ishta_virupas(self) -> f64 {
        self.ishta_virupas
    }

    /// Ишта-пхала в рупах.
    #[must_use]
    pub fn ishta_rupas(self) -> f64 {
        self.ishta_virupas / VIRUPAS_PER_RUPA
    }

    /// Каштха-пхала (вредоносный результат) в вирупах.
    #[must_use]
    pub fn kashta_virupas(self) -> f64 {
        self.kashta_virupas
    }

    /// Каштха-пхала в рупах.
    #[must_use]
    pub fn kashta_rupas(self) -> f64 {
        self.kashta_virupas / VIRUPAS_PER_RUPA
    }

    /// Разность `Ishta − Kashta` в вирупах.
    #[must_use]
    pub fn difference_virupas(self) -> f64 {
        self.ishta_virupas - self.kashta_virupas
    }
}

/// Сведения о сожжении планеты (combustion).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CombustionInfo {
    combust: bool,
    separation_deg: f64,
    orb_deg: f64,
}

impl CombustionInfo {
    /// Находится ли планета в орбисе сожжения.
    #[must_use]
    pub fn is_combust(self) -> bool {
        self.combust
    }

    /// Угловое расстояние от Солнца `[0, 180]`, градусы.
    #[must_use]
    pub fn separation_deg(self) -> f64 {
        self.separation_deg
    }

    /// Использованный орбис, градусы.
    #[must_use]
    pub fn orb_deg(self) -> f64 {
        self.orb_deg
    }
}

/// Опции и явный контекст для расчёта Шадбалы.
///
/// Поля приватные; используйте [`Default`]/[`ShadbalaOptions::new`] и
/// `with_*`-сеттеры. Значения проверяются при вызове [`shadbala`] (и при
/// десериализации).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "ShadbalaOptionsRaw", into = "ShadbalaOptionsRaw")
)]
pub struct ShadbalaOptions {
    hours_from_midnight: Option<f64>,
    sunrise_hour: f64,
    sunset_hour: f64,
    vara: Option<Vara>,
    varsha_lord: Option<Graha>,
    masa_lord: Option<Graha>,
    ayanamsa_deg: Option<f64>,
    cheshta_kendra_deg: [Option<f64>; 9],
    mercury_benefic: bool,
    saptavargaja_scheme: SaptavargajaScheme,
    moolatrikona_scope: MoolatrikonaScope,
    missing_cheshta: MissingCheshtaPolicy,
    yuddha_rule: YuddhaRule,
    drik_scheme: DrikBalaScheme,
    combustion_policy: CombustionPolicy,
    baladi_rule: BaladiAvasthaRule,
}

impl Default for ShadbalaOptions {
    fn default() -> Self {
        Self {
            hours_from_midnight: None,
            sunrise_hour: 6.0,
            sunset_hour: 18.0,
            vara: None,
            varsha_lord: None,
            masa_lord: None,
            ayanamsa_deg: None,
            cheshta_kendra_deg: [None; 9],
            mercury_benefic: true,
            saptavargaja_scheme: SaptavargajaScheme::BphsSanthanam,
            moolatrikona_scope: MoolatrikonaScope::D1Only,
            missing_cheshta: MissingCheshtaPolicy::Zero,
            yuddha_rule: YuddhaRule::NorthernLatitudeWithVenus,
            drik_scheme: DrikBalaScheme::Bphs27_19,
            combustion_policy: CombustionPolicy::Standard,
            baladi_rule: BaladiAvasthaRule::Direct,
        }
    }
}

impl From<&ShadbalaOptions> for ShadbalaOptions {
    fn from(value: &ShadbalaOptions) -> Self {
        *value
    }
}

impl ShadbalaOptions {
    /// Опции по умолчанию (см. документацию модуля и [`Default`]).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Явные часы от полуночи в местном видимом солнечном времени `[0, 24)`;
    /// `None` — взять локальное гражданское время момента карты.
    #[must_use]
    pub fn hours_from_midnight(self) -> Option<f64> {
        self.hours_from_midnight
    }

    /// Задаёт часы от полуночи.
    #[must_use]
    pub fn with_hours_from_midnight(mut self, hours: f64) -> Self {
        self.hours_from_midnight = Some(hours);
        self
    }

    /// Час восхода (по умолчанию 6.0).
    #[must_use]
    pub fn sunrise_hour(self) -> f64 {
        self.sunrise_hour
    }

    /// Час заката (по умолчанию 18.0).
    #[must_use]
    pub fn sunset_hour(self) -> f64 {
        self.sunset_hour
    }

    /// Задаёт окно дня: восход и закат в часах от полуночи `[0, 24)`.
    /// Ночь считается от заката до следующего восхода.
    #[must_use]
    pub fn with_day_window(mut self, sunrise_hour: f64, sunset_hour: f64) -> Self {
        self.sunrise_hour = sunrise_hour;
        self.sunset_hour = sunset_hour;
        self
    }

    /// Явный вар-день (от восхода); `None` — выводить из даты момента карты.
    #[must_use]
    pub fn vara(self) -> Option<Vara> {
        self.vara
    }

    /// Задаёт вар-день.
    #[must_use]
    pub fn with_vara(mut self, vara: Vara) -> Self {
        self.vara = Some(vara);
        self
    }

    /// Сбрасывает явный вар-день.
    #[must_use]
    pub fn without_vara(mut self) -> Self {
        self.vara = None;
        self
    }

    /// Управитель года (варша) для Варша-балы; `None` — 0 вируп.
    #[must_use]
    pub fn varsha_lord(self) -> Option<Graha> {
        self.varsha_lord
    }

    /// Задаёт управителя года.
    #[must_use]
    pub fn with_varsha_lord(mut self, lord: Option<Graha>) -> Self {
        self.varsha_lord = lord;
        self
    }

    /// Управитель месяца (маса) для Маса-балы; `None` — 0 вируп.
    #[must_use]
    pub fn masa_lord(self) -> Option<Graha> {
        self.masa_lord
    }

    /// Задаёт управителя месяца.
    #[must_use]
    pub fn with_masa_lord(mut self, lord: Option<Graha>) -> Self {
        self.masa_lord = lord;
        self
    }

    /// Явная айанамша для аяна-балы; `None` — сдвиг зодиака из карты или 0.
    #[must_use]
    pub fn ayanamsa_deg(self) -> Option<f64> {
        self.ayanamsa_deg
    }

    /// Задаёт айанамшу в градусах для аяна-балы.
    #[must_use]
    pub fn with_ayanamsa_deg(mut self, degrees: f64) -> Self {
        self.ayanamsa_deg = Some(degrees);
        self
    }

    /// Сбрасывает явную айанамшу (использовать сдвиг зодиака карты).
    #[must_use]
    pub fn without_ayanamsa_deg(mut self) -> Self {
        self.ayanamsa_deg = None;
        self
    }

    /// Заданная чешта-кендра (дуга от сигхроччи до средней долготы, 0…360°)
    /// для грахи, если она есть.
    #[must_use]
    pub fn cheshta_kendra_deg(self, graha: Graha) -> Option<f64> {
        self.cheshta_kendra_deg[graha_all_index(graha)]
    }

    /// Задаёт чешта-кендру для одной из семи грах (BPHS 27.24–25).
    #[must_use]
    pub fn with_cheshta_kendra(mut self, graha: Graha, kendra_deg: f64) -> Self {
        self.cheshta_kendra_deg[graha_all_index(graha)] = Some(kendra_deg);
        self
    }

    /// Считается ли Меркурий благотворным в Дрик-бале (по умолчанию да).
    #[must_use]
    pub fn mercury_benefic(self) -> bool {
        self.mercury_benefic
    }

    /// Задаёт благотворность Меркурия для Дрик-балы.
    #[must_use]
    pub fn with_mercury_benefic(mut self, benefic: bool) -> Self {
        self.mercury_benefic = benefic;
        self
    }

    /// Шкала саптаваргаджи.
    #[must_use]
    pub fn saptavargaja_scheme(self) -> SaptavargajaScheme {
        self.saptavargaja_scheme
    }

    /// Задаёт шкалу саптаваргаджи.
    #[must_use]
    pub fn with_saptavargaja_scheme(mut self, scheme: SaptavargajaScheme) -> Self {
        self.saptavargaja_scheme = scheme;
        self
    }

    /// Область учёта мулатриконы в саптаваргадже.
    #[must_use]
    pub fn moolatrikona_scope(self) -> MoolatrikonaScope {
        self.moolatrikona_scope
    }

    /// Задаёт область учёта мулатриконы.
    #[must_use]
    pub fn with_moolatrikona_scope(mut self, scope: MoolatrikonaScope) -> Self {
        self.moolatrikona_scope = scope;
        self
    }

    /// Поведение при отсутствии данных чешта-балы.
    #[must_use]
    pub fn missing_cheshta(self) -> MissingCheshtaPolicy {
        self.missing_cheshta
    }

    /// Задаёт поведение при отсутствии данных чешта-балы.
    #[must_use]
    pub fn with_missing_cheshta(mut self, policy: MissingCheshtaPolicy) -> Self {
        self.missing_cheshta = policy;
        self
    }

    /// Правило победителя в юддхе.
    #[must_use]
    pub fn yuddha_rule(self) -> YuddhaRule {
        self.yuddha_rule
    }

    /// Задаёт правило победителя в юддхе.
    #[must_use]
    pub fn with_yuddha_rule(mut self, rule: YuddhaRule) -> Self {
        self.yuddha_rule = rule;
        self
    }

    /// Схема Дрик-балы.
    #[must_use]
    pub fn drik_scheme(self) -> DrikBalaScheme {
        self.drik_scheme
    }

    /// Задаёт схему Дрик-балы.
    #[must_use]
    pub fn with_drik_scheme(mut self, scheme: DrikBalaScheme) -> Self {
        self.drik_scheme = scheme;
        self
    }

    /// Политика расчёта сожжения.
    #[must_use]
    pub fn combustion_policy(self) -> CombustionPolicy {
        self.combustion_policy
    }

    /// Задаёт политику сожжения.
    #[must_use]
    pub fn with_combustion_policy(mut self, policy: CombustionPolicy) -> Self {
        self.combustion_policy = policy;
        self
    }

    /// Правило Балади-авастхи.
    #[must_use]
    pub fn baladi_rule(self) -> BaladiAvasthaRule {
        self.baladi_rule
    }

    /// Задаёт правило Балади-авастхи.
    #[must_use]
    pub fn with_baladi_rule(mut self, rule: BaladiAvasthaRule) -> Self {
        self.baladi_rule = rule;
        self
    }

    /// Задаёт чешта-кендру по средней долготе и долготе сигхроччи
    /// (`mean − sighrochcha mod 360°`); формула BPHS 27.24–25 применяется в
    /// [`shadbala`] как `folded_kendra / 3`.
    #[must_use]
    pub fn with_mean_longitude_and_sighrochcha(
        mut self,
        graha: Graha,
        mean_longitude_deg: f64,
        sighrochcha_deg: f64,
    ) -> Self {
        let kendra = if mean_longitude_deg.is_finite() && sighrochcha_deg.is_finite() {
            let value = (mean_longitude_deg - sighrochcha_deg).rem_euclid(360.0);
            if value == 360.0 { 0.0 } else { value }
        } else {
            f64::NAN
        };
        self.cheshta_kendra_deg[graha_all_index(graha)] = Some(kendra);
        self
    }

    fn validate(self) -> Result<(), Error> {
        if let Some(hours) = self.hours_from_midnight {
            if !hours.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "shadbala.hours_from_midnight",
                }));
            }
            if !(0.0..24.0).contains(&hours) {
                return Err(Error::Input(InputError::OutOfRange {
                    field: "shadbala.hours_from_midnight",
                }));
            }
        }
        for (value, field) in [
            (self.sunrise_hour, "shadbala.sunrise_hour"),
            (self.sunset_hour, "shadbala.sunset_hour"),
        ] {
            if !value.is_finite() {
                return Err(Error::Input(InputError::NonFinite { field }));
            }
            if !(0.0..24.0).contains(&value) {
                return Err(Error::Input(InputError::OutOfRange { field }));
            }
        }
        if self.sunrise_hour >= self.sunset_hour {
            return Err(Error::Input(InputError::InvalidValue {
                field: "shadbala.sunrise_hour",
                message: "sunrise_hour must be less than sunset_hour",
            }));
        }
        if let Some(degrees) = self.ayanamsa_deg {
            if !degrees.is_finite() {
                return Err(Error::Input(InputError::NonFinite {
                    field: "shadbala.ayanamsa_deg",
                }));
            }
        }
        for (index, value) in self.cheshta_kendra_deg.iter().enumerate() {
            if let Some(kendra) = *value {
                if !kendra.is_finite() {
                    return Err(Error::Input(InputError::NonFinite {
                        field: "shadbala.cheshta_kendra",
                    }));
                }
                if !(0.0..360.0).contains(&kendra) {
                    return Err(Error::Input(InputError::OutOfRange {
                        field: "shadbala.cheshta_kendra",
                    }));
                }
                let is_node = matches!(
                    graha_from_all_index(index),
                    Some(Graha::Rahu | Graha::Ketu) | None
                );
                if is_node {
                    return Err(Error::Input(InputError::InvalidValue {
                        field: "shadbala.cheshta_kendra",
                        message: "cheshta kendra is defined only for the seven grahas",
                    }));
                }
            }
        }
        for (lord, field) in [
            (self.varsha_lord, "shadbala.varsha_lord"),
            (self.masa_lord, "shadbala.masa_lord"),
        ] {
            if let Some(graha) = lord {
                if graha.is_node() {
                    return Err(Error::Input(InputError::InvalidValue {
                        field,
                        message: "the year/month lord must be one of the seven grahas",
                    }));
                }
            }
        }
        Ok(())
    }
}

#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadbalaOptionsRaw {
    hours_from_midnight: Option<f64>,
    sunrise_hour: f64,
    sunset_hour: f64,
    vara: Option<Vara>,
    varsha_lord: Option<Graha>,
    masa_lord: Option<Graha>,
    ayanamsa_deg: Option<f64>,
    cheshta_kendra_deg: [Option<f64>; 9],
    mercury_benefic: bool,
    saptavargaja_scheme: SaptavargajaScheme,
    moolatrikona_scope: MoolatrikonaScope,
    missing_cheshta: MissingCheshtaPolicy,
    yuddha_rule: YuddhaRule,
    drik_scheme: DrikBalaScheme,
    combustion_policy: CombustionPolicy,
    baladi_rule: BaladiAvasthaRule,
}

#[cfg(feature = "serde")]
impl From<ShadbalaOptions> for ShadbalaOptionsRaw {
    fn from(options: ShadbalaOptions) -> Self {
        Self {
            hours_from_midnight: options.hours_from_midnight,
            sunrise_hour: options.sunrise_hour,
            sunset_hour: options.sunset_hour,
            vara: options.vara,
            varsha_lord: options.varsha_lord,
            masa_lord: options.masa_lord,
            ayanamsa_deg: options.ayanamsa_deg,
            cheshta_kendra_deg: options.cheshta_kendra_deg,
            mercury_benefic: options.mercury_benefic,
            saptavargaja_scheme: options.saptavargaja_scheme,
            moolatrikona_scope: options.moolatrikona_scope,
            missing_cheshta: options.missing_cheshta,
            yuddha_rule: options.yuddha_rule,
            drik_scheme: options.drik_scheme,
            combustion_policy: options.combustion_policy,
            baladi_rule: options.baladi_rule,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<ShadbalaOptionsRaw> for ShadbalaOptions {
    type Error = Error;

    fn try_from(raw: ShadbalaOptionsRaw) -> Result<Self, Self::Error> {
        let options = Self {
            hours_from_midnight: raw.hours_from_midnight,
            sunrise_hour: raw.sunrise_hour,
            sunset_hour: raw.sunset_hour,
            vara: raw.vara,
            varsha_lord: raw.varsha_lord,
            masa_lord: raw.masa_lord,
            ayanamsa_deg: raw.ayanamsa_deg,
            cheshta_kendra_deg: raw.cheshta_kendra_deg,
            mercury_benefic: raw.mercury_benefic,
            saptavargaja_scheme: raw.saptavargaja_scheme,
            moolatrikona_scope: raw.moolatrikona_scope,
            missing_cheshta: raw.missing_cheshta,
            yuddha_rule: raw.yuddha_rule,
            drik_scheme: raw.drik_scheme,
            combustion_policy: raw.combustion_policy,
            baladi_rule: raw.baladi_rule,
        };
        options.validate()?;
        Ok(options)
    }
}

/// Один из семи варг в разложении саптаваргаджа-балы.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SaptavargajaPart {
    varga: Varga,
    sign: Sign,
    dignity: SaptavargajaDignity,
    virupas: f64,
}

impl SaptavargajaPart {
    /// Варга.
    #[must_use]
    pub fn varga(self) -> Varga {
        self.varga
    }

    /// Знак планеты в этой варге.
    #[must_use]
    pub fn sign(self) -> Sign {
        self.sign
    }

    /// Достоинство/отношение к управителю знака варги.
    #[must_use]
    pub fn dignity(self) -> SaptavargajaDignity {
        self.dignity
    }

    /// Баллы части в вирупах.
    #[must_use]
    pub fn virupas(self) -> f64 {
        self.virupas
    }
}

/// Стхана-бала (позиционная сила) с разложением.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SthanaBala {
    uchcha_bala: f64,
    saptavargaja_bala: f64,
    saptavargaja_parts: Vec<SaptavargajaPart>,
    ojayugmarasyamsa_bala: f64,
    kendradi_bala: f64,
    drekkana_bala: f64,
    total: f64,
}

impl SthanaBala {
    /// Учча-бала (0…60 вируп).
    #[must_use]
    pub fn uchcha_bala(&self) -> f64 {
        self.uchcha_bala
    }

    /// Саптаваргаджа-бала (сумма семи частей).
    #[must_use]
    pub fn saptavargaja_bala(&self) -> f64 {
        self.saptavargaja_bala
    }

    /// Разложение саптаваргаджи по D-1, D-2, D-3, D-7, D-9, D-12, D-30.
    #[must_use]
    pub fn saptavargaja_parts(&self) -> &[SaptavargajaPart] {
        &self.saptavargaja_parts
    }

    /// Оджа-югма-рашьянша-бала (0…30 вируп).
    #[must_use]
    pub fn ojayugmarasyamsa_bala(&self) -> f64 {
        self.ojayugmarasyamsa_bala
    }

    /// Кендради-бала (15/30/60 вируп).
    #[must_use]
    pub fn kendradi_bala(&self) -> f64 {
        self.kendradi_bala
    }

    /// Дреккана-бала (0/15 вируп).
    #[must_use]
    pub fn drekkana_bala(&self) -> f64 {
        self.drekkana_bala
    }

    /// Сумма подкомпонентов в вирупах.
    #[must_use]
    pub fn total_virupas(&self) -> f64 {
        self.total
    }

    /// Сумма подкомпонентов в рупах.
    #[must_use]
    pub fn total_rupas(&self) -> f64 {
        self.total / VIRUPAS_PER_RUPA
    }
}

/// Варша-, маса-, дина- и хора-бала (BPHS 27.13).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VarshaMasaDinaHoraBala {
    varsha_bala: f64,
    masa_bala: f64,
    dina_bala: f64,
    hora_bala: f64,
    varsha_lord: Option<Graha>,
    masa_lord: Option<Graha>,
    dina_lord: Graha,
    hora_lord: Graha,
    total: f64,
}

impl VarshaMasaDinaHoraBala {
    /// Варша-бала (15 вируп управителю года, если задан).
    #[must_use]
    pub fn varsha_bala(&self) -> f64 {
        self.varsha_bala
    }

    /// Маса-бала (30 вируп управителю месяца, если задан).
    #[must_use]
    pub fn masa_bala(&self) -> f64 {
        self.masa_bala
    }

    /// Дина-бала (45 вируп управителю вар-дня).
    #[must_use]
    pub fn dina_bala(&self) -> f64 {
        self.dina_bala
    }

    /// Хора-бала (60 вируп управителю хоры).
    #[must_use]
    pub fn hora_bala(&self) -> f64 {
        self.hora_bala
    }

    /// Использованный управитель года.
    #[must_use]
    pub fn varsha_lord(&self) -> Option<Graha> {
        self.varsha_lord
    }

    /// Использованный управитель месяца.
    #[must_use]
    pub fn masa_lord(&self) -> Option<Graha> {
        self.masa_lord
    }

    /// Использованный управитель вар-дня.
    #[must_use]
    pub fn dina_lord(&self) -> Graha {
        self.dina_lord
    }

    /// Использованный управитель хоры.
    #[must_use]
    pub fn hora_lord(&self) -> Graha {
        self.hora_lord
    }

    /// Сумма четырёх балов в вирупах.
    #[must_use]
    pub fn total_virupas(&self) -> f64 {
        self.total
    }

    /// Сумма четырёх балов в рупах.
    #[must_use]
    pub fn total_rupas(&self) -> f64 {
        self.total / VIRUPAS_PER_RUPA
    }
}

/// Кала-бала (временная сила) с разложением.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct KalaBala {
    nathonnatha_bala: f64,
    paksha_bala: f64,
    tribhaga_bala: f64,
    varsha_masa_dina_hora: VarshaMasaDinaHoraBala,
    ayana_bala: f64,
    yuddha_bala: f64,
    total: f64,
}

impl KalaBala {
    /// Натхоннатха-бала (0…60).
    #[must_use]
    pub fn nathonnatha_bala(&self) -> f64 {
        self.nathonnatha_bala
    }

    /// Пакша-бала (0…60; для Луны 0…120).
    #[must_use]
    pub fn paksha_bala(&self) -> f64 {
        self.paksha_bala
    }

    /// Трибхага-бала (0 или 60).
    #[must_use]
    pub fn tribhaga_bala(&self) -> f64 {
        self.tribhaga_bala
    }

    /// Варша-маса-дина-хора-бала.
    #[must_use]
    pub fn varsha_masa_dina_hora(&self) -> &VarshaMasaDinaHoraBala {
        &self.varsha_masa_dina_hora
    }

    /// Аяна-бала (0…60; для Солнца 0…120).
    #[must_use]
    pub fn ayana_bala(&self) -> f64 {
        self.ayana_bala
    }

    /// Юддха-бала: знаковая поправка планете по итогам планетарных войн.
    #[must_use]
    pub fn yuddha_bala(&self) -> f64 {
        self.yuddha_bala
    }

    /// Сумма подкомпонентов в вирупах.
    #[must_use]
    pub fn total_virupas(&self) -> f64 {
        self.total
    }

    /// Сумма подкомпонентов в рупах.
    #[must_use]
    pub fn total_rupas(&self) -> f64 {
        self.total / VIRUPAS_PER_RUPA
    }
}

/// Чешта-бала (сила движения).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CheshtaBala {
    virupas: f64,
    source: CheshtaSource,
    motion_state: Option<CheshtaMotion>,
}

impl CheshtaBala {
    /// Значение в вирупах.
    #[must_use]
    pub fn virupas(&self) -> f64 {
        self.virupas
    }

    /// Значение в рупах.
    #[must_use]
    pub fn rupas(&self) -> f64 {
        self.virupas / VIRUPAS_PER_RUPA
    }

    /// Источник значения.
    #[must_use]
    pub fn source(&self) -> CheshtaSource {
        self.source
    }

    /// Состояние движения для [`CheshtaSource::SpeedGrade`].
    #[must_use]
    pub fn motion_state(&self) -> Option<CheshtaMotion> {
        self.motion_state
    }
}

/// Один учтённый аспект в Дрик-бале.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct DrikAspect {
    aspector: Graha,
    drishti_kendra_deg: f64,
    sphuta_drishti_virupas: f64,
    benefic: bool,
    contribution_virupas: f64,
}

impl DrikAspect {
    /// Аспектирующая граха.
    #[must_use]
    pub fn aspector(&self) -> Graha {
        self.aspector
    }

    /// Дришти-кендра `(долгота цели − долгота аспектора) mod 360°`.
    #[must_use]
    pub fn drishti_kendra_deg(&self) -> f64 {
        self.drishti_kendra_deg
    }

    /// Спхута-дришти (0…60 вируп).
    #[must_use]
    pub fn sphuta_drishti_virupas(&self) -> f64 {
        self.sphuta_drishti_virupas
    }

    /// Считается ли аспектор благотворным.
    #[must_use]
    pub fn benefic(&self) -> bool {
        self.benefic
    }

    /// Итоговый вклад аспекта (со знаком) в вирупах.
    #[must_use]
    pub fn contribution_virupas(&self) -> f64 {
        self.contribution_virupas
    }
}

/// Дрик-бала (аспектная сила) с разложением по аспектам.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct DrikBala {
    benefic_virupas: f64,
    malefic_virupas: f64,
    full_bonus_virupas: f64,
    total_virupas: f64,
    aspects: Vec<DrikAspect>,
}

impl DrikBala {
    /// Сумма четвертей благотворных аспектов (положительная).
    #[must_use]
    pub fn benefic_virupas(&self) -> f64 {
        self.benefic_virupas
    }

    /// Сумма четвертей вредительных аспектов (положительная величина).
    #[must_use]
    pub fn malefic_virupas(&self) -> f64 {
        self.malefic_virupas
    }

    /// Сумма полных аспектов Меркурия и Юпитера (добавка схемы Bphs27_19).
    #[must_use]
    pub fn full_bonus_virupas(&self) -> f64 {
        self.full_bonus_virupas
    }

    /// Итоговая Дрик-бала (со знаком) в вирупах:
    /// `benefic − malefic + full_bonus`.
    #[must_use]
    pub fn total_virupas(&self) -> f64 {
        self.total_virupas
    }

    /// Итоговая Дрик-бала в рупах.
    #[must_use]
    pub fn total_rupas(&self) -> f64 {
        self.total_virupas / VIRUPAS_PER_RUPA
    }

    /// Учтённые аспекты с ненулевой спхута-дришти.
    #[must_use]
    pub fn aspects(&self) -> &[DrikAspect] {
        &self.aspects
    }
}

/// Запись о планетарной войне (юддхе).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct YuddhaEvent {
    first: Graha,
    second: Graha,
    winner: Graha,
    adjustment_virupas: f64,
}

impl YuddhaEvent {
    /// Первая граха пары (в порядке [`SHADBALA_GRAHAS`]).
    #[must_use]
    pub fn first(&self) -> Graha {
        self.first
    }

    /// Вторая граха пары.
    #[must_use]
    pub fn second(&self) -> Graha {
        self.second
    }

    /// Победитель.
    #[must_use]
    pub fn winner(&self) -> Graha {
        self.winner
    }

    /// Величина переноса в вирупах (прибавляется победителю, вычитается у
    /// побеждённого).
    #[must_use]
    pub fn adjustment_virupas(&self) -> f64 {
        self.adjustment_virupas
    }
}

/// Шадбала одной грахи.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct PlanetShadbala {
    graha: Graha,
    sign: Sign,
    longitude: EclipticLongitude,
    house: HouseNumber,
    sthana: SthanaBala,
    dig_bala: f64,
    kala: KalaBala,
    cheshta: CheshtaBala,
    naisargika_bala: f64,
    drik: DrikBala,
    ishta_kashta: IshtaKashtaPhala,
    combustion: Option<CombustionInfo>,
    baladi_avastha: BaladiAvastha,
    total_virupas: f64,
    required_minimum_virupas: f64,
    ratio: f64,
    is_strong: bool,
}

impl PlanetShadbala {
    /// Граха.
    #[must_use]
    pub fn graha(&self) -> Graha {
        self.graha
    }

    /// Знак D-1.
    #[must_use]
    pub fn sign(&self) -> Sign {
        self.sign
    }

    /// Сидерическая долгота D-1.
    #[must_use]
    pub fn longitude(&self) -> EclipticLongitude {
        self.longitude
    }

    /// Целознаковый дом от Лагны.
    #[must_use]
    pub fn house(&self) -> HouseNumber {
        self.house
    }

    /// Стхана-бала.
    #[must_use]
    pub fn sthana(&self) -> &SthanaBala {
        &self.sthana
    }

    /// Диг-бала в вирупах (0…60).
    #[must_use]
    pub fn dig_bala_virupas(&self) -> f64 {
        self.dig_bala
    }

    /// Диг-бала в рупах.
    #[must_use]
    pub fn dig_bala_rupas(&self) -> f64 {
        self.dig_bala / VIRUPAS_PER_RUPA
    }

    /// Кала-бала.
    #[must_use]
    pub fn kala(&self) -> &KalaBala {
        &self.kala
    }

    /// Чешта-бала.
    #[must_use]
    pub fn cheshta(&self) -> &CheshtaBala {
        &self.cheshta
    }

    /// Найсаргика-бала в вирупах.
    #[must_use]
    pub fn naisargika_bala_virupas(&self) -> f64 {
        self.naisargika_bala
    }

    /// Найсаргика-бала в рупах.
    #[must_use]
    pub fn naisargika_bala_rupas(&self) -> f64 {
        self.naisargika_bala / VIRUPAS_PER_RUPA
    }

    /// Дрик-бала.
    #[must_use]
    pub fn drik(&self) -> &DrikBala {
        &self.drik
    }

    /// Ишта- и Каштха-пхала (расширение; формула в документации модуля).
    #[must_use]
    pub fn ishta_kashta(&self) -> IshtaKashtaPhala {
        self.ishta_kashta
    }

    /// Сведения о сожжении; `None` для Солнца и при
    /// [`CombustionPolicy::Disabled`].
    #[must_use]
    pub fn combustion(&self) -> Option<CombustionInfo> {
        self.combustion
    }

    /// Балади-авастха (по градусу в знаке).
    #[must_use]
    pub fn baladi_avastha(&self) -> BaladiAvastha {
        self.baladi_avastha
    }

    /// Итоговая Шадбала в вирупах (сумма шести компонентов).
    #[must_use]
    pub fn total_virupas(&self) -> f64 {
        self.total_virupas
    }

    /// Итоговая Шадбала в рупах.
    #[must_use]
    pub fn total_rupas(&self) -> f64 {
        self.total_virupas / VIRUPAS_PER_RUPA
    }

    /// Минимальное классическое требование в вирупах.
    #[must_use]
    pub fn required_minimum_virupas(&self) -> f64 {
        self.required_minimum_virupas
    }

    /// Минимальное классическое требование в рупах.
    #[must_use]
    pub fn required_minimum_rupas(&self) -> f64 {
        self.required_minimum_virupas / VIRUPAS_PER_RUPA
    }

    /// Отношение `total / required`.
    #[must_use]
    pub fn ratio(&self) -> f64 {
        self.ratio
    }

    /// Достигнуто ли классическое минимальное требование.
    #[must_use]
    pub fn is_strong(&self) -> bool {
        self.is_strong
    }
}

/// Результат расчёта Шадбалы для семи грах.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct Shadbala {
    options: ShadbalaOptions,
    planets: [PlanetShadbala; 7],
    yuddha_events: Vec<YuddhaEvent>,
}

impl Shadbala {
    /// Использованные опции.
    #[must_use]
    pub fn options(&self) -> ShadbalaOptions {
        self.options
    }

    /// Шадбала грахи; для узлов (`Rahu`/`Ketu`) — `None`.
    #[must_use]
    pub fn planet(&self, graha: Graha) -> Option<&PlanetShadbala> {
        shadbala_index(graha).map(|index| &self.planets[index])
    }

    /// Все семь результатов в порядке [`SHADBALA_GRAHAS`].
    #[must_use]
    pub fn planets(&self) -> &[PlanetShadbala; 7] {
        &self.planets
    }

    /// Итератор по семи результатам в порядке [`SHADBALA_GRAHAS`].
    pub fn iter(&self) -> impl Iterator<Item = &PlanetShadbala> {
        self.planets.iter()
    }

    /// Зафиксированные планетарные войны (юддхи).
    #[must_use]
    pub fn yuddha_events(&self) -> &[YuddhaEvent] {
        &self.yuddha_events
    }
}

fn normalize_longitude(value: f64) -> f64 {
    let normalized = value.rem_euclid(360.0);
    if normalized >= 360.0 - EPSILON || normalized < EPSILON {
        0.0
    } else {
        normalized
    }
}

fn normalize_sign_offset(a: Sign, b: Sign) -> u8 {
    let ai = sign_index(a);
    let bi = sign_index(b);
    (bi + 12 - ai) % 12
}

fn sign_lord(sign: Sign) -> Graha {
    match sign {
        Sign::Aries | Sign::Scorpio => Graha::Mars,
        Sign::Taurus | Sign::Libra => Graha::Venus,
        Sign::Gemini | Sign::Virgo => Graha::Mercury,
        Sign::Cancer => Graha::Moon,
        Sign::Leo => Graha::Sun,
        Sign::Sagittarius | Sign::Pisces => Graha::Jupiter,
        Sign::Capricorn | Sign::Aquarius => Graha::Saturn,
        _ => Graha::Sun,
    }
}

fn owns_sign(graha: Graha, sign: Sign) -> bool {
    sign_lord(sign) == graha
}

fn moolatrikona_sign(graha: Graha) -> Option<Sign> {
    match graha {
        Graha::Sun => Some(Sign::Leo),
        Graha::Moon => Some(Sign::Taurus),
        Graha::Mars => Some(Sign::Aries),
        Graha::Mercury => Some(Sign::Virgo),
        Graha::Jupiter => Some(Sign::Sagittarius),
        Graha::Venus => Some(Sign::Libra),
        Graha::Saturn => Some(Sign::Aquarius),
        Graha::Rahu | Graha::Ketu => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NaturalRelation {
    Friend,
    Neutral,
    Enemy,
}

fn natural_friends(graha: Graha) -> &'static [Graha] {
    match graha {
        Graha::Sun => &[Graha::Moon, Graha::Mars, Graha::Jupiter],
        Graha::Moon => &[Graha::Sun, Graha::Mercury],
        Graha::Mars => &[Graha::Sun, Graha::Moon, Graha::Jupiter],
        Graha::Mercury => &[Graha::Sun, Graha::Venus],
        Graha::Jupiter => &[Graha::Sun, Graha::Moon, Graha::Mars],
        Graha::Venus => &[Graha::Mercury, Graha::Saturn],
        Graha::Saturn => &[Graha::Mercury, Graha::Venus],
        Graha::Rahu | Graha::Ketu => &[],
    }
}

fn natural_enemies(graha: Graha) -> &'static [Graha] {
    match graha {
        Graha::Sun => &[Graha::Venus, Graha::Saturn],
        Graha::Moon => &[],
        Graha::Mars => &[Graha::Mercury],
        Graha::Mercury => &[Graha::Moon],
        Graha::Jupiter => &[Graha::Mercury, Graha::Venus],
        Graha::Venus => &[Graha::Sun, Graha::Moon],
        Graha::Saturn => &[Graha::Sun, Graha::Moon, Graha::Mars],
        Graha::Rahu | Graha::Ketu => &[],
    }
}

fn natural_relation(graha: Graha, lord: Graha) -> NaturalRelation {
    if natural_friends(graha).contains(&lord) {
        NaturalRelation::Friend
    } else if natural_enemies(graha).contains(&lord) {
        NaturalRelation::Enemy
    } else {
        NaturalRelation::Neutral
    }
}

/// Временная дружба по знакам D-1: планеты во 2,3,4,10,11,12-м от грахи —
/// друзья; в 1,5,6,7,8,9-м — враги.
fn temporal_relation(graha: Graha, lord: Graha, signs: &[Sign; 7]) -> NaturalRelation {
    let (Some(gi), Some(li)) = (shadbala_index(graha), shadbala_index(lord)) else {
        return NaturalRelation::Neutral;
    };
    let offset = normalize_sign_offset(signs[gi], signs[li]);
    if matches!(offset, 1 | 2 | 3 | 9 | 10 | 11) {
        NaturalRelation::Friend
    } else {
        NaturalRelation::Enemy
    }
}

fn compound_relation(natural: NaturalRelation, temporal: NaturalRelation) -> SaptavargajaDignity {
    match (natural, temporal) {
        (NaturalRelation::Friend, NaturalRelation::Friend) => SaptavargajaDignity::GreatFriend,
        (NaturalRelation::Friend, NaturalRelation::Enemy)
        | (NaturalRelation::Enemy, NaturalRelation::Friend) => SaptavargajaDignity::Neutral,
        (NaturalRelation::Neutral, NaturalRelation::Friend) => SaptavargajaDignity::Friend,
        (NaturalRelation::Neutral, NaturalRelation::Enemy) => SaptavargajaDignity::Enemy,
        (NaturalRelation::Enemy, NaturalRelation::Enemy) => SaptavargajaDignity::GreatEnemy,
        // Friend+Neutral / Enemy+Neutral impossible because temporal is binary.
        (NaturalRelation::Friend | NaturalRelation::Enemy, NaturalRelation::Neutral)
        | (NaturalRelation::Neutral, NaturalRelation::Neutral) => SaptavargajaDignity::Neutral,
    }
}

fn saptavargaja_dignity(
    graha: Graha,
    varga: Varga,
    sign: Sign,
    signs: &[Sign; 7],
    options: ShadbalaOptions,
) -> SaptavargajaDignity {
    let moolatrikona = moolatrikona_sign(graha);
    let in_moolatrikona = moolatrikona == Some(sign);
    let moolatrikona_applies = match options.moolatrikona_scope() {
        MoolatrikonaScope::D1Only => varga == Varga::D1,
        MoolatrikonaScope::AllVargas => true,
    };
    if in_moolatrikona && moolatrikona_applies {
        return SaptavargajaDignity::Moolatrikona;
    }
    if owns_sign(graha, sign) {
        return SaptavargajaDignity::OwnSign;
    }
    let lord = sign_lord(sign);
    let natural = natural_relation(graha, lord);
    let temporal = temporal_relation(graha, lord, signs);
    compound_relation(natural, temporal)
}

fn uchcha_bala(graha: Graha, longitude: EclipticLongitude) -> f64 {
    let Some(index) = shadbala_index(graha) else {
        return 0.0;
    };
    let exalt = EXALTATION_LONGITUDE_DEG[index];
    let diff = (longitude.degrees() - exalt).rem_euclid(360.0);
    let folded = if diff > 180.0 { 360.0 - diff } else { diff };
    ((180.0 - folded) / 3.0).clamp(0.0, 60.0)
}

fn ojayugmarasyamsa_bala(graha: Graha, point: &VedicPoint) -> f64 {
    let prefer_even = matches!(graha, Graha::Moon | Graha::Venus);
    let is_odd_sign = |sign: Sign| sign_index(sign) % 2 == 0;
    let sign = point.sign();
    let navamsa = point.varga_sign(Varga::D9);
    let sign_ok = if prefer_even {
        !is_odd_sign(sign)
    } else {
        is_odd_sign(sign)
    };
    let navamsa_ok = if prefer_even {
        !is_odd_sign(navamsa)
    } else {
        is_odd_sign(navamsa)
    };
    15.0 * f64::from(sign_ok as u8) + 15.0 * f64::from(navamsa_ok as u8)
}

fn kendradi_bala(house: HouseNumber) -> f64 {
    match house.get() {
        1 | 4 | 7 | 10 => 60.0,
        2 | 5 | 8 | 11 => 30.0,
        _ => 15.0,
    }
}

fn drekkana_bala(graha: Graha, longitude: EclipticLongitude) -> f64 {
    let degree_in_sign = longitude.degrees().rem_euclid(30.0);
    let drekkana = ((degree_in_sign / 10.0).floor() as u8).min(2);
    let matches_drekkana = match graha {
        Graha::Sun | Graha::Mars | Graha::Jupiter => drekkana == 0,
        Graha::Mercury | Graha::Saturn => drekkana == 1,
        Graha::Moon | Graha::Venus => drekkana == 2,
        Graha::Rahu | Graha::Ketu => false,
    };
    if matches_drekkana { 15.0 } else { 0.0 }
}

fn saptavargaja_bala(
    graha: Graha,
    point: &VedicPoint,
    signs: &[Sign; 7],
    options: ShadbalaOptions,
) -> (f64, Vec<SaptavargajaPart>) {
    let mut total = 0.0;
    let mut parts = Vec::with_capacity(SAPTAVARGAS.len());
    for varga in SAPTAVARGAS {
        let sign = point.varga_sign(varga);
        let dignity = saptavargaja_dignity(graha, varga, sign, signs, options);
        let virupas = dignity.virupas(options.saptavargaja_scheme());
        total += virupas;
        parts.push(SaptavargajaPart {
            varga,
            sign,
            dignity,
            virupas,
        });
    }
    (total, parts)
}

fn sthana_bala(
    graha: Graha,
    point: &VedicPoint,
    signs: &[Sign; 7],
    options: ShadbalaOptions,
) -> SthanaBala {
    let uchcha_bala = uchcha_bala(graha, point.longitude());
    let (saptavargaja_bala, saptavargaja_parts) = saptavargaja_bala(graha, point, signs, options);
    let ojayugmarasyamsa_bala = ojayugmarasyamsa_bala(graha, point);
    let kendradi_bala = kendradi_bala(point.house());
    let drekkana_bala = drekkana_bala(graha, point.longitude());
    let total =
        uchcha_bala + saptavargaja_bala + ojayugmarasyamsa_bala + kendradi_bala + drekkana_bala;
    SthanaBala {
        uchcha_bala,
        saptavargaja_bala,
        saptavargaja_parts,
        ojayugmarasyamsa_bala,
        kendradi_bala,
        drekkana_bala,
        total,
    }
}

fn dig_bala(graha: Graha, chart: &VedicChart, longitude: EclipticLongitude) -> f64 {
    let weak_house = match graha {
        Graha::Sun | Graha::Mars => 4,
        Graha::Jupiter | Graha::Mercury => 7,
        Graha::Moon | Graha::Venus => 10,
        Graha::Saturn => 1,
        Graha::Rahu | Graha::Ketu => return 0.0,
    };
    let house = HouseNumber::new(weak_house).expect("house number is in 1..=12");
    let weak_sign = chart.sign_of_house(house);
    let weak_point = f64::from(sign_index(weak_sign)) * 30.0 + 15.0;
    let diff = (longitude.degrees() - weak_point).rem_euclid(360.0);
    let folded = if diff > 180.0 { 360.0 - diff } else { diff };
    (folded / 3.0).clamp(0.0, 60.0)
}

fn civil_hours_from_midnight(civil: genitura_time::CivilDateTime) -> f64 {
    let hours = f64::from(civil.hour());
    let minutes = f64::from(civil.minute()) / 60.0;
    let seconds =
        (f64::from(civil.second()) + f64::from(civil.nanosecond()) / 1_000_000_000.0) / 3600.0;
    hours + minutes + seconds
}

fn civil_weekday_index(civil: genitura_time::CivilDateTime, previous_day: bool) -> u8 {
    let jd = julian_date_from_civil(&civil);
    let mut jdn = (jd + 0.5).floor() as i64;
    if previous_day {
        jdn -= 1;
    }
    ((jdn + 1).rem_euclid(7)) as u8
}

struct ResolvedTime {
    hours: f64,
    is_day: bool,
    third: u8,
    vara: Vara,
    hora_lord: Graha,
}

fn resolve_time(chart: &VedicChart, options: ShadbalaOptions) -> ResolvedTime {
    let civil = chart.moment().resolution().civil();
    let hours = options
        .hours_from_midnight()
        .unwrap_or_else(|| civil_hours_from_midnight(civil));
    let sunrise = options.sunrise_hour();
    let sunset = options.sunset_hour();
    let before_sunrise = hours < sunrise;
    let is_day = hours >= sunrise && hours < sunset;
    let third = if is_day {
        let fraction = ((hours - sunrise) / (sunset - sunrise)).clamp(0.0, 1.0);
        ((fraction * 3.0).floor() as u8).min(2)
    } else {
        let night_len = 24.0 - sunset + sunrise;
        let elapsed = if hours >= sunset {
            hours - sunset
        } else {
            hours + 24.0 - sunset
        };
        let fraction = (elapsed / night_len).clamp(0.0, 1.0);
        ((fraction * 3.0).floor() as u8).min(2)
    };
    let weekday_index = options.vara().map_or_else(
        || civil_weekday_index(civil, before_sunrise),
        |vara| vara.index(),
    );
    let vara = Vara::from_index(weekday_index).expect("weekday index is in 0..7");
    let since_sunrise = if hours >= sunrise {
        hours - sunrise
    } else {
        hours + 24.0 - sunrise
    };
    let hora_index = (since_sunrise.floor() as u8).min(23);
    let hora_weekday = (weekday_index + 5 * (hora_index % 7)) % 7;
    let hora_lord = Vara::from_index(hora_weekday)
        .expect("hora weekday index is in 0..7")
        .lord();
    ResolvedTime {
        hours,
        is_day,
        third,
        vara,
        hora_lord,
    }
}

fn nathonnatha_bala(graha: Graha, hours_from_midnight: f64) -> f64 {
    match graha {
        Graha::Mercury => 60.0,
        Graha::Sun | Graha::Jupiter | Graha::Venus => {
            let distance_from_midnight = if hours_from_midnight <= 12.0 {
                hours_from_midnight
            } else {
                24.0 - hours_from_midnight
            };
            (5.0 * distance_from_midnight).clamp(0.0, 60.0)
        }
        Graha::Moon | Graha::Mars | Graha::Saturn => {
            let distance_from_midnight = if hours_from_midnight <= 12.0 {
                hours_from_midnight
            } else {
                24.0 - hours_from_midnight
            };
            (60.0 - 5.0 * distance_from_midnight).clamp(0.0, 60.0)
        }
        Graha::Rahu | Graha::Ketu => 0.0,
    }
}

fn paksha_bala(graha: Graha, sun_lon: f64, moon_lon: f64) -> f64 {
    let elongation = normalize_longitude(moon_lon - sun_lon);
    let folded = if elongation > 180.0 {
        360.0 - elongation
    } else {
        elongation
    };
    let benefic_share = (folded / 3.0).clamp(0.0, 60.0);
    let benefic = matches!(
        graha,
        Graha::Moon | Graha::Mercury | Graha::Venus | Graha::Jupiter
    );
    let value = if benefic {
        benefic_share
    } else {
        60.0 - benefic_share
    };
    if graha == Graha::Moon {
        value * 2.0
    } else {
        value
    }
}

fn tribhaga_bala(graha: Graha, time: &ResolvedTime) -> f64 {
    if graha == Graha::Jupiter {
        return 60.0;
    }
    let ruler = if time.is_day {
        match time.third {
            0 => Graha::Mercury,
            1 => Graha::Sun,
            _ => Graha::Saturn,
        }
    } else {
        match time.third {
            0 => Graha::Moon,
            1 => Graha::Venus,
            _ => Graha::Mars,
        }
    };
    if graha == ruler { 60.0 } else { 0.0 }
}

fn ayana_bala(graha: Graha, longitude: EclipticLongitude, ayanamsa_deg: f64) -> f64 {
    let tropical = normalize_longitude(longitude.degrees() + ayanamsa_deg);
    let north = tropical < 180.0;
    let bhuja = if tropical < 90.0 {
        tropical
    } else if tropical < 180.0 {
        180.0 - tropical
    } else if tropical < 270.0 {
        tropical - 180.0
    } else {
        360.0 - tropical
    };
    let khanda_scale = if bhuja >= 90.0 {
        90.0
    } else {
        let segment = (bhuja / 30.0).floor() as usize;
        let before: f64 = AYANA_KHANDAS[..segment].iter().sum();
        before + (bhuja - 30.0 * segment as f64) * AYANA_KHANDAS[segment] / 30.0
    };
    let favored = match graha {
        Graha::Sun | Graha::Mars | Graha::Jupiter | Graha::Venus => north,
        Graha::Moon | Graha::Saturn => !north,
        Graha::Mercury => true,
        Graha::Rahu | Graha::Ketu => return 0.0,
    };
    let scale = if favored {
        90.0 + khanda_scale
    } else {
        90.0 - khanda_scale
    };
    let mut value = (scale / 3.0).clamp(0.0, 60.0);
    if graha == Graha::Sun {
        value *= 2.0;
    }
    value
}

fn speed_grade_cheshta(
    graha: Graha,
    speed: f64,
    motion: Option<genitura_core::Motion>,
) -> CheshtaMotion {
    let retrograde = motion == Some(genitura_core::Motion::Retrograde) || speed < 0.0;
    if retrograde {
        return CheshtaMotion::Vakra;
    }
    if speed.abs() <= STATIONARY_SPEED_EPSILON_DEG_PER_DAY {
        return CheshtaMotion::Vikala;
    }
    let index = shadbala_index(graha).unwrap_or(0);
    let mean = MEAN_APPARENT_DAILY_MOTION[index];
    let ratio = speed / mean;
    if ratio < 0.25 {
        CheshtaMotion::Mandatara
    } else if ratio < 0.75 {
        CheshtaMotion::Manda
    } else if ratio <= 1.25 {
        CheshtaMotion::Sama
    } else {
        CheshtaMotion::Chara
    }
}

fn cheshta_bala(
    graha: Graha,
    point: &VedicPoint,
    ayana_virupas: f64,
    paksha_virupas: f64,
    options: ShadbalaOptions,
) -> Result<CheshtaBala, Error> {
    if graha == Graha::Sun {
        return Ok(CheshtaBala {
            virupas: ayana_virupas,
            source: CheshtaSource::SunAyana,
            motion_state: None,
        });
    }
    if graha == Graha::Moon {
        return Ok(CheshtaBala {
            virupas: paksha_virupas,
            source: CheshtaSource::MoonPaksha,
            motion_state: None,
        });
    }
    if let Some(kendra) = options.cheshta_kendra_deg(graha) {
        let folded = if kendra > 180.0 {
            360.0 - kendra
        } else {
            kendra
        };
        return Ok(CheshtaBala {
            virupas: (folded / 3.0).clamp(0.0, 60.0),
            source: CheshtaSource::Kendra,
            motion_state: None,
        });
    }
    let motion = point.motion();
    let speed = point.speed_deg_per_day();
    if let Some(speed) = speed {
        let state = speed_grade_cheshta(graha, speed, motion);
        return Ok(CheshtaBala {
            virupas: state.virupas(),
            source: CheshtaSource::SpeedGrade,
            motion_state: Some(state),
        });
    }
    if motion == Some(genitura_core::Motion::Retrograde) {
        return Ok(CheshtaBala {
            virupas: CheshtaMotion::Vakra.virupas(),
            source: CheshtaSource::SpeedGrade,
            motion_state: Some(CheshtaMotion::Vakra),
        });
    }
    match options.missing_cheshta() {
        MissingCheshtaPolicy::Zero => Ok(CheshtaBala {
            virupas: 0.0,
            source: CheshtaSource::Missing,
            motion_state: None,
        }),
        MissingCheshtaPolicy::Error => Err(Error::Input(InputError::InvalidValue {
            field: "shadbala.cheshta",
            message: "motion/speed is required for cheshta bala of Mars..Saturn",
        })),
    }
}

fn is_drik_benefic(graha: Graha, sun_lon: f64, moon_lon: f64, mercury_benefic: bool) -> bool {
    match graha {
        Graha::Jupiter | Graha::Venus => true,
        Graha::Moon => normalize_longitude(moon_lon - sun_lon) <= 180.0,
        Graha::Mercury => mercury_benefic,
        Graha::Sun | Graha::Mars | Graha::Saturn | Graha::Rahu | Graha::Ketu => false,
    }
}

fn sphuta_drishti_base(kendra_deg: f64) -> f64 {
    let dk = normalize_longitude(kendra_deg);
    if dk < 30.0 {
        0.0
    } else if dk < 60.0 {
        (dk - 30.0) / 2.0
    } else if dk < 90.0 {
        15.0 + (dk - 60.0)
    } else if dk < 120.0 {
        (120.0 - dk) / 2.0 + 30.0
    } else if dk < 150.0 {
        150.0 - dk
    } else if dk < 180.0 {
        (dk - 150.0) * 2.0
    } else if dk < 300.0 {
        (300.0 - dk) / 2.0
    } else {
        0.0
    }
}

fn sphuta_drishti(aspector: Graha, kendra_deg: f64) -> f64 {
    let dk = normalize_longitude(kendra_deg);
    let base = sphuta_drishti_base(dk);
    let extra = if aspector == Graha::Mars
        && ((90.0..120.0).contains(&dk) || (210.0..240.0).contains(&dk))
    {
        15.0
    } else if aspector == Graha::Jupiter
        && ((120.0..150.0).contains(&dk) || (240.0..270.0).contains(&dk))
    {
        30.0
    } else if aspector == Graha::Saturn
        && ((60.0..90.0).contains(&dk) || (270.0..300.0).contains(&dk))
    {
        45.0
    } else {
        0.0
    };
    (base + extra).clamp(0.0, 60.0)
}

fn drik_bala_for(
    target: Graha,
    target_lon: f64,
    longitudes: &[f64; 7],
    sun_lon: f64,
    moon_lon: f64,
    options: ShadbalaOptions,
) -> DrikBala {
    let mut benefic_virupas = 0.0;
    let mut malefic_virupas = 0.0;
    let mut full_bonus_virupas = 0.0;
    let mut aspects = Vec::new();
    for aspector in SHADBALA_GRAHAS {
        if aspector == target {
            continue;
        }
        let Some(index) = shadbala_index(aspector) else {
            continue;
        };
        let kendra = normalize_longitude(target_lon - longitudes[index]);
        let drishti = sphuta_drishti(aspector, kendra);
        if drishti <= 0.0 {
            continue;
        }
        let benefic = is_drik_benefic(aspector, sun_lon, moon_lon, options.mercury_benefic());
        let quarter = drishti / 4.0;
        let mut contribution = if benefic { quarter } else { -quarter };
        if benefic {
            benefic_virupas += quarter;
        } else {
            malefic_virupas += quarter;
        }
        let full_bonus = if options.drik_scheme() == DrikBalaScheme::Bphs27_19
            && matches!(aspector, Graha::Mercury | Graha::Jupiter)
        {
            drishti
        } else {
            0.0
        };
        full_bonus_virupas += full_bonus;
        contribution += full_bonus;
        aspects.push(DrikAspect {
            aspector,
            drishti_kendra_deg: kendra,
            sphuta_drishti_virupas: drishti,
            benefic,
            contribution_virupas: contribution,
        });
    }
    let total = benefic_virupas - malefic_virupas + full_bonus_virupas;
    DrikBala {
        benefic_virupas,
        malefic_virupas,
        full_bonus_virupas,
        total_virupas: total,
        aspects,
    }
}

/// Отношение `total / required` и предел прочности с малой погрешностью.
fn meets_required(total_virupas: f64, required_virupas: f64) -> bool {
    total_virupas + EPSILON >= required_virupas
}

fn ishta_kashta_phala(uchcha: f64, cheshta: f64) -> IshtaKashtaPhala {
    let u = uchcha.clamp(0.0, 60.0);
    let c = cheshta.clamp(0.0, 60.0);
    IshtaKashtaPhala {
        ishta_virupas: (u * c).sqrt(),
        kashta_virupas: ((60.0 - u) * (60.0 - c)).sqrt(),
    }
}

fn combustion_orb(graha: Graha, retrograde: bool) -> Option<f64> {
    match graha {
        Graha::Sun => None,
        Graha::Moon => Some(12.0),
        Graha::Mars => Some(17.0),
        Graha::Mercury => Some(if retrograde { 12.0 } else { 14.0 }),
        Graha::Jupiter => Some(11.0),
        Graha::Venus => Some(if retrograde { 8.0 } else { 10.0 }),
        Graha::Saturn => Some(15.0),
        Graha::Rahu | Graha::Ketu => None,
    }
}

pub(crate) fn combustion_info(
    graha: Graha,
    sun_lon: f64,
    graha_lon: f64,
    retrograde: bool,
    policy: CombustionPolicy,
) -> Option<CombustionInfo> {
    if policy == CombustionPolicy::Disabled {
        return None;
    }
    let orb = combustion_orb(graha, retrograde)?;
    let raw = (graha_lon - sun_lon).rem_euclid(360.0);
    let separation = if raw > 180.0 { 360.0 - raw } else { raw };
    Some(CombustionInfo {
        combust: separation <= orb + EPSILON,
        separation_deg: separation,
        orb_deg: orb,
    })
}

fn baladi_avastha_for(
    sign: Sign,
    longitude: EclipticLongitude,
    rule: BaladiAvasthaRule,
) -> BaladiAvastha {
    let degree = longitude.degree_in_sign();
    let effective = match rule {
        BaladiAvasthaRule::Direct => degree,
        BaladiAvasthaRule::OddForwardEvenReverse => {
            if sign_index(sign) % 2 == 0 {
                degree
            } else {
                (30.0 - degree).clamp(0.0, 30.0)
            }
        }
    };
    if effective < 6.0 {
        BaladiAvastha::Bala
    } else if effective < 12.0 {
        BaladiAvastha::Kumara
    } else if effective < 18.0 {
        BaladiAvastha::Yuva
    } else if effective < 24.0 {
        BaladiAvastha::Vriddha
    } else {
        BaladiAvastha::Mrita
    }
}

fn find_graha_point(chart: &VedicChart, graha: Graha) -> Option<&VedicPoint> {
    chart
        .points()
        .iter()
        .find(|point| point.graha() == Some(graha))
}

/// Считает Шадбалу для семи грах карты.
///
/// # Ошибки
///
/// * [`Error::Input`] с полем `shadbala.graha`, если в карте отсутствует одна
///   из семи грах от Солнца до Сатурна (узлы не нужны).
/// * [`Error::Input`] с полями `shadbala.*` при некорректных опциях.
/// * [`Error::Input`] с полем `shadbala.cheshta` при
///   [`MissingCheshtaPolicy::Error`] и отсутствии скорости/направления у
///   Марса–Сатурна (и незаданной чешта-кендре).
pub fn shadbala(chart: &VedicChart, options: &ShadbalaOptions) -> Result<Shadbala, Error> {
    let options = *options;
    options.validate()?;

    let mut points: Vec<&VedicPoint> = Vec::with_capacity(7);
    let mut signs = [Sign::Aries; 7];
    let mut longitudes = [0.0_f64; 7];
    for (index, graha) in SHADBALA_GRAHAS.into_iter().enumerate() {
        let point =
            find_graha_point(chart, graha).ok_or(Error::Input(InputError::InvalidValue {
                field: "shadbala.graha",
                message: "one of the seven grahas is missing in chart",
            }))?;
        points.push(point);
        signs[index] = point.sign();
        longitudes[index] = point.longitude().degrees();
    }

    let sun_lon = longitudes[shadbala_index(Graha::Sun).expect("Sun index")];
    let moon_lon = longitudes[shadbala_index(Graha::Moon).expect("Moon index")];
    let time = resolve_time(chart, options);
    let ayanamsa = options
        .ayanamsa_deg()
        .or_else(|| chart.zodiac_offset_degrees())
        .unwrap_or(0.0);

    let mut sthanas: Vec<SthanaBala> = Vec::with_capacity(7);
    let mut dig_balas = [0.0_f64; 7];
    let mut kala_bases: Vec<KalaBala> = Vec::with_capacity(7);
    let mut cheshtas: Vec<CheshtaBala> = Vec::with_capacity(7);
    let mut drik_balas: Vec<DrikBala> = Vec::with_capacity(7);

    for (index, graha) in SHADBALA_GRAHAS.into_iter().enumerate() {
        let point = points[index];
        let sthana = sthana_bala(graha, point, &signs, options);
        let dig = dig_bala(graha, chart, point.longitude());
        let ayana = ayana_bala(graha, point.longitude(), ayanamsa);
        let paksha = paksha_bala(graha, sun_lon, moon_lon);
        let nathonnatha = nathonnatha_bala(graha, time.hours);
        let tribhaga = tribhaga_bala(graha, &time);
        let dina_lord = time.vara.lord();
        let varsha_lord = options.varsha_lord();
        let masa_lord = options.masa_lord();
        let varsha = if varsha_lord == Some(graha) {
            15.0
        } else {
            0.0
        };
        let masa = if masa_lord == Some(graha) { 30.0 } else { 0.0 };
        let dina = if dina_lord == graha { 45.0 } else { 0.0 };
        let hora = if time.hora_lord == graha { 60.0 } else { 0.0 };
        let vmdh = VarshaMasaDinaHoraBala {
            varsha_bala: varsha,
            masa_bala: masa,
            dina_bala: dina,
            hora_bala: hora,
            varsha_lord,
            masa_lord,
            dina_lord,
            hora_lord: time.hora_lord,
            total: varsha + masa + dina + hora,
        };
        let kala_total = nathonnatha + paksha + tribhaga + vmdh.total + ayana;
        let kala = KalaBala {
            nathonnatha_bala: nathonnatha,
            paksha_bala: paksha,
            tribhaga_bala: tribhaga,
            varsha_masa_dina_hora: vmdh,
            ayana_bala: ayana,
            yuddha_bala: 0.0,
            total: kala_total,
        };
        let cheshta = cheshta_bala(graha, point, ayana, paksha, options)?;
        let drik = drik_bala_for(
            graha,
            longitudes[index],
            &longitudes,
            sun_lon,
            moon_lon,
            options,
        );
        sthanas.push(sthana);
        dig_balas[index] = dig;
        kala_bases.push(kala);
        cheshtas.push(cheshta);
        drik_balas.push(drik);
    }

    let mut preliminary_totals = [0.0_f64; 7];
    for index in 0..7 {
        let sthana = &sthanas[index];
        let kala = &kala_bases[index];
        let cheshta = &cheshtas[index];
        let drik = &drik_balas[index];
        preliminary_totals[index] = sthana.total_virupas()
            + dig_balas[index]
            + kala.total_virupas()
            + cheshta.virupas()
            + NAISARGIKA_VIRUPAS[index]
            + drik.total_virupas();
    }

    // Юддха-бала: пары из пяти «звёздных» грах в одном знаке в пределах 1°.
    let mut yuddha_adjustments = [0.0_f64; 7];
    let mut yuddha_events = Vec::new();
    if options.yuddha_rule() != YuddhaRule::Disabled {
        let star_grahas = [
            Graha::Mars,
            Graha::Mercury,
            Graha::Jupiter,
            Graha::Venus,
            Graha::Saturn,
        ];
        for (first_pos, &first) in star_grahas.iter().enumerate() {
            for &second in &star_grahas[first_pos + 1..] {
                let Some(i) = shadbala_index(first) else {
                    continue;
                };
                let Some(j) = shadbala_index(second) else {
                    continue;
                };
                if signs[i] != signs[j] {
                    continue;
                }
                if (longitudes[i] - longitudes[j]).abs() > 1.0 {
                    continue;
                }
                let winner = match options.yuddha_rule() {
                    YuddhaRule::Disabled => continue,
                    YuddhaRule::NorthernLatitudeWithVenus => {
                        if first == Graha::Venus || second == Graha::Venus {
                            Graha::Venus
                        } else {
                            let (Some(lat_first), Some(lat_second)) =
                                (points[i].latitude(), points[j].latitude())
                            else {
                                continue;
                            };
                            let (lat_first, lat_second) =
                                (lat_first.degrees(), lat_second.degrees());
                            if lat_first > lat_second {
                                first
                            } else if lat_second > lat_first {
                                second
                            } else if longitudes[i] <= longitudes[j] {
                                first
                            } else {
                                second
                            }
                        }
                    }
                    YuddhaRule::LowerLongitude => {
                        if longitudes[i] <= longitudes[j] {
                            first
                        } else {
                            second
                        }
                    }
                };
                let loser = if winner == first { second } else { first };
                let Some(wi) = shadbala_index(winner) else {
                    continue;
                };
                let Some(li) = shadbala_index(loser) else {
                    continue;
                };
                let adjustment = (preliminary_totals[wi] - preliminary_totals[li]).abs();
                yuddha_adjustments[wi] += adjustment;
                yuddha_adjustments[li] -= adjustment;
                yuddha_events.push(YuddhaEvent {
                    first: if i <= j { first } else { second },
                    second: if i <= j { second } else { first },
                    winner,
                    adjustment_virupas: adjustment,
                });
            }
        }
    }

    let mut results = Vec::with_capacity(7);
    for (index, graha) in SHADBALA_GRAHAS.into_iter().enumerate() {
        let point = points[index];
        let mut kala = kala_bases[index];
        kala.yuddha_bala = yuddha_adjustments[index];
        kala.total = kala.nathonnatha_bala
            + kala.paksha_bala
            + kala.tribhaga_bala
            + kala.varsha_masa_dina_hora.total
            + kala.ayana_bala
            + kala.yuddha_bala;
        let total = sthanas[index].total_virupas()
            + dig_balas[index]
            + kala.total_virupas()
            + cheshtas[index].virupas()
            + NAISARGIKA_VIRUPAS[index]
            + drik_balas[index].total_virupas();
        let required = SHADBALA_REQUIRED_MINIMUM_VIRUPAS[index];
        let ratio = total / required;
        let is_strong = meets_required(total, required);
        let retrograde = point.motion() == Some(genitura_core::Motion::Retrograde)
            || point.speed_deg_per_day().is_some_and(|speed| speed < 0.0);
        let combustion = combustion_info(
            graha,
            sun_lon,
            point.longitude().degrees(),
            retrograde,
            options.combustion_policy(),
        );
        let ishta_kashta =
            ishta_kashta_phala(sthanas[index].uchcha_bala(), cheshtas[index].virupas());
        let baladi_avastha =
            baladi_avastha_for(point.sign(), point.longitude(), options.baladi_rule());
        results.push(PlanetShadbala {
            graha,
            sign: signs[index],
            longitude: point.longitude(),
            house: point.house(),
            sthana: sthanas[index].clone(),
            dig_bala: dig_balas[index],
            kala,
            cheshta: cheshtas[index],
            naisargika_bala: NAISARGIKA_VIRUPAS[index],
            drik: drik_balas[index].clone(),
            ishta_kashta,
            combustion,
            baladi_avastha,
            total_virupas: total,
            required_minimum_virupas: required,
            ratio,
            is_strong,
        });
    }
    let planets: [PlanetShadbala; 7] = results
        .try_into()
        .expect("exactly seven planet results were pushed");
    Ok(Shadbala {
        options,
        planets,
        yuddha_events,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn longitude(degrees: f64) -> EclipticLongitude {
        EclipticLongitude::from_degrees(degrees).expect("valid longitude")
    }

    #[test]
    fn uchcha_bala_points_and_midpoints() {
        assert!((uchcha_bala(Graha::Sun, longitude(10.0)) - 60.0).abs() < 1e-12);
        assert!(uchcha_bala(Graha::Sun, longitude(190.0)).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Sun, longitude(100.0)) - 30.0).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Moon, longitude(33.0)) - 60.0).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Mars, longitude(298.0)) - 60.0).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Mercury, longitude(165.0)) - 60.0).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Jupiter, longitude(95.0)) - 60.0).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Venus, longitude(357.0)) - 60.0).abs() < 1e-12);
        assert!((uchcha_bala(Graha::Saturn, longitude(200.0)) - 60.0).abs() < 1e-12);
        assert_eq!(uchcha_bala(Graha::Rahu, longitude(10.0)), 0.0);
    }

    #[test]
    fn kendradi_and_drekkana_tables() {
        for (house, expected) in [
            (1, 60.0),
            (2, 30.0),
            (3, 15.0),
            (4, 60.0),
            (5, 30.0),
            (6, 15.0),
            (7, 60.0),
            (8, 30.0),
            (9, 15.0),
            (10, 60.0),
            (11, 30.0),
            (12, 15.0),
        ] {
            let number = HouseNumber::new(house).unwrap();
            assert!((kendradi_bala(number) - expected).abs() < 1e-12);
        }

        assert_eq!(drekkana_bala(Graha::Sun, longitude(5.0)), 15.0);
        assert_eq!(drekkana_bala(Graha::Mars, longitude(10.0)), 0.0);
        assert_eq!(drekkana_bala(Graha::Sun, longitude(10.0)), 0.0);
        assert_eq!(drekkana_bala(Graha::Mercury, longitude(15.0)), 15.0);
        assert_eq!(drekkana_bala(Graha::Saturn, longitude(15.0)), 15.0);
        assert_eq!(drekkana_bala(Graha::Saturn, longitude(25.0)), 0.0);
        assert_eq!(drekkana_bala(Graha::Moon, longitude(25.0)), 15.0);
        assert_eq!(drekkana_bala(Graha::Venus, longitude(5.0)), 0.0);
    }

    #[test]
    fn nathonnatha_table() {
        for (hours, sun, moon) in [
            (0.0, 0.0, 60.0),
            (6.0, 30.0, 30.0),
            (12.0, 60.0, 0.0),
            (15.0, 45.0, 15.0),
            (23.0, 5.0, 55.0),
        ] {
            assert!((nathonnatha_bala(Graha::Sun, hours) - sun).abs() < 1e-12);
            assert!((nathonnatha_bala(Graha::Jupiter, hours) - sun).abs() < 1e-12);
            assert!((nathonnatha_bala(Graha::Venus, hours) - sun).abs() < 1e-12);
            assert!((nathonnatha_bala(Graha::Moon, hours) - moon).abs() < 1e-12);
            assert!((nathonnatha_bala(Graha::Mars, hours) - moon).abs() < 1e-12);
            assert!((nathonnatha_bala(Graha::Saturn, hours) - moon).abs() < 1e-12);
            assert!((nathonnatha_bala(Graha::Mercury, hours) - 60.0).abs() < 1e-12);
        }
    }

    #[test]
    fn paksha_bala_table() {
        // New moon: malefics 60, benefics 0, Moon 0.
        assert!((paksha_bala(Graha::Sun, 0.0, 0.0) - 60.0).abs() < 1e-12);
        assert!((paksha_bala(Graha::Mars, 0.0, 0.0) - 60.0).abs() < 1e-12);
        assert!(paksha_bala(Graha::Jupiter, 0.0, 0.0).abs() < 1e-12);
        assert!(paksha_bala(Graha::Moon, 0.0, 0.0).abs() < 1e-12);
        // Full moon: benefics 60, malefics 0, Moon 120.
        assert!(paksha_bala(Graha::Sun, 0.0, 180.0).abs() < 1e-12);
        assert!((paksha_bala(Graha::Jupiter, 0.0, 180.0) - 60.0).abs() < 1e-12);
        assert!((paksha_bala(Graha::Moon, 0.0, 180.0) - 120.0).abs() < 1e-12);
        // Elongation 90° (and symmetric 270°): both groups 30, Moon 60.
        for moon in [90.0, 270.0] {
            assert!((paksha_bala(Graha::Sun, 0.0, moon) - 30.0).abs() < 1e-12);
            assert!((paksha_bala(Graha::Mercury, 0.0, moon) - 30.0).abs() < 1e-12);
            assert!((paksha_bala(Graha::Moon, 0.0, moon) - 60.0).abs() < 1e-12);
        }
        // 120° folded (240°): benefic 40, malefic 20, Moon 80.
        assert!((paksha_bala(Graha::Venus, 0.0, 240.0) - 40.0).abs() < 1e-12);
        assert!((paksha_bala(Graha::Saturn, 0.0, 240.0) - 20.0).abs() < 1e-12);
        assert!((paksha_bala(Graha::Moon, 0.0, 240.0) - 80.0).abs() < 1e-12);
    }

    #[test]
    fn tribhaga_rulers_day_and_night() {
        let time = |is_day: bool, third: u8| ResolvedTime {
            hours: 12.0,
            is_day,
            third,
            vara: Vara::Sunday,
            hora_lord: Graha::Sun,
        };
        for (is_day, third, ruler) in [
            (true, 0, Graha::Mercury),
            (true, 1, Graha::Sun),
            (true, 2, Graha::Saturn),
            (false, 0, Graha::Moon),
            (false, 1, Graha::Venus),
            (false, 2, Graha::Mars),
        ] {
            let resolved = time(is_day, third);
            for graha in SHADBALA_GRAHAS {
                let expected = if graha == Graha::Jupiter || graha == ruler {
                    60.0
                } else {
                    0.0
                };
                assert!((tribhaga_bala(graha, &resolved) - expected).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn ayana_bala_khandas_and_hemisphere_preference() {
        // Equinox: everyone base 30; Sun doubled to 60.
        for graha in SHADBALA_GRAHAS {
            let expected = if graha == Graha::Sun { 60.0 } else { 30.0 };
            assert!(
                (ayana_bala(graha, longitude(0.0), 0.0) - expected).abs() < 1e-12,
                "{graha:?}"
            );
        }
        // Summer solstice (90° tropical): Sun/Mars/Jupiter/Venus favored north,
        // Moon/Saturn disfavored; Mercury always favored.
        assert!((ayana_bala(Graha::Sun, longitude(90.0), 0.0) - 120.0).abs() < 1e-12);
        assert!((ayana_bala(Graha::Mars, longitude(90.0), 0.0) - 60.0).abs() < 1e-12);
        assert!((ayana_bala(Graha::Moon, longitude(90.0), 0.0)).abs() < 1e-12);
        assert!((ayana_bala(Graha::Saturn, longitude(90.0), 0.0)).abs() < 1e-12);
        assert!((ayana_bala(Graha::Mercury, longitude(90.0), 0.0) - 60.0).abs() < 1e-12);
        // Winter solstice (270°): reverse.
        assert!((ayana_bala(Graha::Sun, longitude(270.0), 0.0)).abs() < 1e-12);
        assert!((ayana_bala(Graha::Moon, longitude(270.0), 0.0) - 60.0).abs() < 1e-12);
        assert!((ayana_bala(Graha::Saturn, longitude(270.0), 0.0) - 60.0).abs() < 1e-12);
        // 30° Aries: bhuja 30, khanda 45 -> Sun (90+45)/3=45 doubled=90;
        // Moon disfavored -> (90-45)/3=15.
        assert!((ayana_bala(Graha::Sun, longitude(30.0), 0.0) - 90.0).abs() < 1e-12);
        assert!((ayana_bala(Graha::Moon, longitude(30.0), 0.0) - 15.0).abs() < 1e-12);
        // Ayanamsa: sidereal 66° + 24° = tropical 90°.
        assert!((ayana_bala(Graha::Sun, longitude(66.0), 24.0) - 120.0).abs() < 1e-12);
        // 15 Cancer (105°) tropical: bhuja 75, khanda 78+6=84,
        // favored -> (90+84)/3=58.
        assert!((ayana_bala(Graha::Mars, longitude(105.0), 0.0) - 58.0).abs() < 1e-12);
    }

    #[test]
    fn sphuta_drishti_base_grid_and_special_aspects() {
        let expected = [
            (0.0, 0.0),
            (30.0, 0.0),
            (45.0, 7.5),
            (60.0, 15.0),
            (75.0, 30.0),
            (90.0, 45.0),
            (105.0, 37.5),
            (120.0, 30.0),
            (135.0, 15.0),
            (150.0, 0.0),
            (165.0, 30.0),
            (180.0, 60.0),
            (210.0, 45.0),
            (240.0, 30.0),
            (270.0, 15.0),
            (300.0, 0.0),
            (330.0, 0.0),
        ];
        for (angle, value) in expected {
            assert!(
                (sphuta_drishti_base(angle) - value).abs() < 1e-12,
                "base at {angle}"
            );
        }
        assert!((sphuta_drishti(Graha::Mars, 90.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Mars, 105.0) - 52.5).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Mars, 120.0) - 30.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Mars, 210.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Jupiter, 120.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Jupiter, 135.0) - 45.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Jupiter, 150.0) - 0.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Jupiter, 240.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Jupiter, 255.0) - 52.5).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Saturn, 60.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Saturn, 75.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Saturn, 90.0) - 45.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Saturn, 270.0) - 60.0).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Saturn, 285.0) - 52.5).abs() < 1e-12);
        assert!((sphuta_drishti(Graha::Saturn, 300.0) - 0.0).abs() < 1e-12);
    }

    #[test]
    fn naisargika_values_and_required_minimums() {
        let expected = [
            (Graha::Sun, 60.0),
            (Graha::Moon, 60.0 * 6.0 / 7.0),
            (Graha::Mars, 60.0 * 2.0 / 7.0),
            (Graha::Mercury, 60.0 * 3.0 / 7.0),
            (Graha::Jupiter, 60.0 * 4.0 / 7.0),
            (Graha::Venus, 60.0 * 5.0 / 7.0),
            (Graha::Saturn, 60.0 / 7.0),
        ];
        for (graha, value) in expected {
            let index = shadbala_index(graha).unwrap();
            assert!((NAISARGIKA_VIRUPAS[index] - value).abs() < 1e-12);
        }
        assert_eq!(required_minimum_virupas(Graha::Sun), Some(390.0));
        assert_eq!(required_minimum_virupas(Graha::Moon), Some(360.0));
        assert_eq!(required_minimum_virupas(Graha::Mars), Some(300.0));
        assert_eq!(required_minimum_virupas(Graha::Mercury), Some(420.0));
        assert_eq!(required_minimum_virupas(Graha::Jupiter), Some(390.0));
        assert_eq!(required_minimum_virupas(Graha::Venus), Some(330.0));
        assert_eq!(required_minimum_virupas(Graha::Saturn), Some(300.0));
        assert_eq!(required_minimum_virupas(Graha::Rahu), None);
    }

    #[test]
    fn saptavargaja_ladders_and_compound_relations() {
        for (dignity, bphs, sripati) in [
            (SaptavargajaDignity::Moolatrikona, 45.0, 45.0),
            (SaptavargajaDignity::OwnSign, 30.0, 30.0),
            (SaptavargajaDignity::GreatFriend, 20.0, 22.5),
            (SaptavargajaDignity::Friend, 15.0, 15.0),
            (SaptavargajaDignity::Neutral, 10.0, 7.5),
            (SaptavargajaDignity::Enemy, 4.0, 3.75),
            (SaptavargajaDignity::GreatEnemy, 2.0, 1.875),
        ] {
            assert!((dignity.virupas(SaptavargajaScheme::BphsSanthanam) - bphs).abs() < 1e-12);
            assert!((dignity.virupas(SaptavargajaScheme::Sripati) - sripati).abs() < 1e-12);
        }
        use NaturalRelation::{Enemy, Friend, Neutral};
        assert_eq!(
            compound_relation(Friend, Friend),
            SaptavargajaDignity::GreatFriend
        );
        assert_eq!(
            compound_relation(Friend, Enemy),
            SaptavargajaDignity::Neutral
        );
        assert_eq!(
            compound_relation(Neutral, Friend),
            SaptavargajaDignity::Friend
        );
        assert_eq!(
            compound_relation(Neutral, Enemy),
            SaptavargajaDignity::Enemy
        );
        assert_eq!(
            compound_relation(Enemy, Friend),
            SaptavargajaDignity::Neutral
        );
        assert_eq!(
            compound_relation(Enemy, Enemy),
            SaptavargajaDignity::GreatEnemy
        );
    }

    #[test]
    fn required_minimum_boundary_and_ratio() {
        assert!(meets_required(390.0, 390.0));
        assert!(meets_required(390.0 + 1e-12, 390.0));
        assert!(!meets_required(389.999, 390.0));
        assert!((1.0_f64 - 390.0 / 390.0).abs() < 1e-12);
    }

    #[test]
    fn cheshta_motion_table_and_speed_grade() {
        for (state, value) in [
            (CheshtaMotion::Vakra, 60.0),
            (CheshtaMotion::Anuvakra, 30.0),
            (CheshtaMotion::Vikala, 15.0),
            (CheshtaMotion::Manda, 30.0),
            (CheshtaMotion::Mandatara, 15.0),
            (CheshtaMotion::Sama, 7.5),
            (CheshtaMotion::Chara, 45.0),
            (CheshtaMotion::Atichara, 30.0),
        ] {
            assert!((state.virupas() - value).abs() < 1e-12);
        }
        let direct = Some(genitura_core::Motion::Direct);
        let retrograde = Some(genitura_core::Motion::Retrograde);
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, -0.2, direct),
            CheshtaMotion::Vakra
        );
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, 0.3, retrograde),
            CheshtaMotion::Vakra
        );
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, 0.0, direct),
            CheshtaMotion::Vikala
        );
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, 0.1, direct),
            CheshtaMotion::Mandatara
        );
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, 0.3, direct),
            CheshtaMotion::Manda
        );
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, 0.5, direct),
            CheshtaMotion::Sama
        );
        assert_eq!(
            speed_grade_cheshta(Graha::Mars, 1.0, direct),
            CheshtaMotion::Chara
        );
    }
    #[test]
    fn sphuta_drishti_base_piecewise_monotonicity() {
        let samples = |start: f64, end: f64| {
            (0..=200).map(move |step| start + (end - start) * f64::from(step) / 200.0)
        };
        for pair in samples(30.0, 60.0).collect::<Vec<_>>().windows(2) {
            assert!(sphuta_drishti_base(pair[1]) >= sphuta_drishti_base(pair[0]));
        }
        for pair in samples(60.0, 90.0).collect::<Vec<_>>().windows(2) {
            assert!(sphuta_drishti_base(pair[1]) >= sphuta_drishti_base(pair[0]));
        }
        for (start, end) in [(90.0, 120.0), (120.0, 150.0), (180.0, 300.0)] {
            for pair in samples(start, end).collect::<Vec<_>>().windows(2) {
                assert!(
                    sphuta_drishti_base(pair[1]) <= sphuta_drishti_base(pair[0]),
                    "decreasing on [{start}, {end}]"
                );
            }
        }
        for pair in samples(150.0, 180.0).collect::<Vec<_>>().windows(2) {
            assert!(sphuta_drishti_base(pair[1]) >= sphuta_drishti_base(pair[0]));
        }
        for angle in samples(0.0, 30.0).chain(samples(300.0, 360.0)) {
            assert!(sphuta_drishti_base(angle).abs() < 1e-12);
        }
        for angle in samples(0.0, 360.0) {
            assert!((0.0..=60.0).contains(&sphuta_drishti(Graha::Mars, angle)));
            assert!((0.0..=60.0).contains(&sphuta_drishti(Graha::Jupiter, angle)));
            assert!((0.0..=60.0).contains(&sphuta_drishti(Graha::Saturn, angle)));
        }
    }
}

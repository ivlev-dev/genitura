//! Пример работы со временем, зонами, неоднозначностями и ΔT (без данных
//! эфемерид).
//!
//! Запуск:
//!
//! ```sh
//! cargo run -p genitura --example time_zones
//! ```

use genitura::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Обычное локальное время в IANA-зоне (встроенная tzdb, без TZ/системы).
    let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00")?;
    let moscow = TimeZone::Iana(TzId::new("Europe/Moscow")?);
    let moment = Moment::from_local(civil, moscow, None, AmbiguityPolicy::default())?;
    println!(
        "Москва 2024-07-15 12:30: UTC JD {:.6}, смещение {:?} с, ΔT = {:.3} с ({:?})",
        moment.utc().to_jd(),
        moment.resolution().utc_offset_seconds(),
        moment.delta_t().seconds(),
        moment.delta_t().source(),
    );

    // Неоднозначное время осеннего перевода часов: по умолчанию — ошибка.
    let fall_back = CivilDateTime::parse_iso("2024-11-03T01:30:00")?;
    let new_york = TimeZone::Iana(TzId::new("America/New_York")?);
    match Moment::from_local(
        fall_back,
        new_york.clone(),
        None,
        AmbiguityPolicy::default(),
    ) {
        Ok(_) => println!("неожиданно: fold разрешён по умолчанию"),
        Err(error) => println!("fold по умолчанию: {error}"),
    }
    let policy = AmbiguityPolicy::default().on_fold(FoldChoice::Earlier);
    let earlier = Moment::from_local(fall_back, new_york, None, policy)?;
    println!(
        "fold → Earlier: смещение {:?} с, {:?}",
        earlier.resolution().utc_offset_seconds(),
        earlier.resolution().kind(),
    );

    // LMT: местное среднее время по долготе наблюдателя, без tzdb.
    let observer = Observer::new(
        GeographicLatitude::from_degrees(55.7558)?,
        GeographicLongitude::from_degrees(37.6173)?,
        0.0,
    )?;
    let lmt = Moment::from_local(
        civil,
        TimeZone::Lmt,
        Some(&observer),
        AmbiguityPolicy::default(),
    )?;
    println!(
        "LMT: UT1 JD {:.9}, ΔT = {:.3} с ({:?}), предупреждений: {}",
        lmt.ut1().to_jd(),
        lmt.delta_t().seconds(),
        lmt.delta_t().source(),
        lmt.warnings().len(),
    );

    // Прогнозная ΔT после последней точки IERS EOP (2026-11-16) + предупреждение.
    let future = Moment::from_local(
        CivilDateTime::parse_iso("2100-01-01T00:00:00")?,
        TimeZone::Utc,
        None,
        AmbiguityPolicy::default(),
    )?;
    println!(
        "2100-01-01: ΔT = {:.3} ± {:.3} с ({:?})",
        future.delta_t().seconds(),
        future.delta_t().uncertainty_seconds(),
        future.delta_t().source(),
    );
    for warning in future.warnings() {
        println!("  предупреждение: {warning}");
    }

    // Звёздное время и средняя Лилит доступны без эфемеридного движка.
    let sidereal = sidereal_time(&moment)?;
    let lilith = mean_lilith(&moment)?;
    println!(
        "GAST = {:.6}°, средняя Лилит = {:.6}°",
        sidereal.gast_degrees(),
        lilith.longitude().degrees(),
    );

    Ok(())
}

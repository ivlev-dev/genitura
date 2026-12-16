//! Пример полного расчёта натальной карты (v0.1).
//!
//! Запуск (из корня репозитория):
//!
//! ```sh
//! cargo run -p genitura --example natal_chart -- local-data/octant
//! ```
//!
//! Каталог данных можно передать первым аргументом или переменной
//! `GENITURA_DATA_DIR` (переменную читает только пример; сама библиотека
//! пути из окружения не берёт). В каталоге нужны `vsop87e.octant`,
//! `elp82b.octant`, `vsop2013.octant` и `top2013.octant`.

use std::path::PathBuf;

use genitura::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = data_dir()?;
    let ephemeris = OctantEphemeris::open(&data_dir)?;

    // Локальное время рождения: Москва, 15 июля 2024, 12:30 (UTC+3).
    let civil = CivilDateTime::parse_iso("2024-07-15T12:30:00")?;
    let zone = TimeZone::Iana(TzId::new("Europe/Moscow")?);
    let observer = Observer::new(
        GeographicLatitude::from_degrees(55.7558)?,
        GeographicLongitude::from_degrees(37.6173)?,
        0.0,
    )?;
    let birth = BirthData::builder()
        .local(civil, zone)
        .observer(observer)
        .build()?;

    let chart = NatalChart::builder(&ephemeris, &birth).build()?;

    println!(
        "Момент: UTC JD {:.6} ({:?}, смещение {:?} с), ΔT = {:.3} с (источник {:?})",
        chart.moment().utc().to_jd(),
        chart.moment().resolution().kind(),
        chart.moment().resolution().utc_offset_seconds(),
        chart.moment().delta_t().seconds(),
        chart.moment().delta_t().source(),
    );
    println!(
        "Зодиак: {:?}; система домов: {:?}; аспектов: {}; предупреждений: {}",
        chart.zodiac(),
        chart.houses().system(),
        chart.aspects().len(),
        chart.warnings().len()
    );

    println!("\nУглы:");
    println!("  ASC {:>10.6}°", chart.ascendant().degrees());
    println!("  MC  {:>10.6}°", chart.midheaven().degrees());

    println!("\nДома (границы и мадхья):");
    for number in 1..=12u8 {
        let house = HouseNumber::new(number)?;
        let boundary = chart.houses().boundary(house);
        let madhya = chart.houses().madhya(house);
        println!(
            "  {:>2}: {:>10.6}° ({:?} {:>8.5}°)  мадхья {:>10.6}°  дуга {:>8.4}°",
            number,
            boundary.degrees(),
            boundary.sign(),
            boundary.degree_in_sign(),
            madhya.degrees(),
            chart.houses().span_degrees(house),
        );
    }

    println!("\nПозиции:");
    for position in chart.positions().iter() {
        let longitude = position.longitude();
        let motion = match position.motion() {
            Some(Motion::Direct) => "прямое",
            Some(Motion::Retrograde) => "ретро",
            Some(_) => "иное",
            None => "—",
        };
        println!(
            "  {:<24} {:>10.6}° ({:?} {:>8.5}°) шир. {:>8.4}° дом {:>2} {}",
            format!("{:?}", position.point()),
            longitude.degrees(),
            longitude.sign(),
            longitude.degree_in_sign(),
            position.latitude().degrees(),
            position.house().get(),
            motion,
        );
    }

    println!("\nАспекты:");
    for aspect in chart.aspects() {
        println!(
            "  {:?} — {:?}: {:?}, разделение {:.6}°, орбис {:.6}°",
            aspect.first(),
            aspect.second(),
            aspect.kind(),
            aspect.separation_degrees(),
            aspect.orb_degrees(),
        );
    }

    if !chart.warnings().is_empty() {
        println!("\nПредупреждения:");
        for warning in chart.warnings() {
            println!("  {warning}");
        }
    }

    let provenance = chart.provenance();
    println!(
        "\nПроисхождение: engine={}, model={}, frame={}, scale={}",
        provenance.engine().engine(),
        provenance.engine().model(),
        provenance.engine().raw_frame(),
        provenance.engine().raw_time_scale(),
    );
    println!(
        "Модели: прецессия={}, нутация={}, вращение Земли={}, аберрация={}, frame bias={}, tzdb={}",
        provenance.models().precession(),
        provenance.models().nutation(),
        provenance.models().earth_rotation(),
        provenance.models().aberration(),
        provenance.models().frame_bias(),
        provenance.models().tzdb(),
    );
    println!("ΔT: {}", provenance.models().delta_t());

    Ok(())
}

fn data_dir() -> Result<PathBuf, String> {
    if let Some(argument) = std::env::args().nth(1) {
        return Ok(PathBuf::from(argument));
    }
    if let Some(value) = std::env::var_os("GENITURA_DATA_DIR") {
        return Ok(PathBuf::from(value));
    }
    Err("укажите каталог данных аргументом или задайте GENITURA_DATA_DIR".to_owned())
}

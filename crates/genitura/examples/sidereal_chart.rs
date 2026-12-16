//! Пример сидерической карты (айанамша Лахири, целознаковые дома).
//!
//! Запуск (из корня репозитория):
//!
//! ```sh
//! cargo run -p genitura --example sidereal_chart -- local-data/octant
//! ```
//!
//! Каталог данных можно передать первым аргументом или переменной
//! `GENITURA_DATA_DIR`.

use std::path::PathBuf;

use genitura::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = data_dir()?;
    let ephemeris = OctantEphemeris::open(&data_dir)?;

    let civil = CivilDateTime::parse_iso("2000-01-01T12:00:00")?;
    let observer = Observer::new(
        GeographicLatitude::from_degrees(51.5)?,
        GeographicLongitude::from_degrees(0.0)?,
        0.0,
    )?;
    let birth = BirthData::builder()
        .local(civil, TimeZone::Utc)
        .observer(observer)
        .build()?;

    let chart = NatalChart::builder(&ephemeris, &birth)
        .zodiac(Zodiac::Sidereal(Ayanamsha::Lahiri))
        .house_system(HouseSystem::WholeSign)
        .build()?;

    let ayanamsha = chart
        .ayanamsha()
        .ok_or("сидерическая карта должна содержать айанамшу")?;
    println!(
        "Айанамша: {:?} = {:.6}°; система домов: {:?}",
        ayanamsha.model(),
        ayanamsha.degrees(),
        chart.houses().system(),
    );

    for point in [
        ChartPoint::Body(Body::Sun),
        ChartPoint::Body(Body::Moon),
        ChartPoint::Angle(ChartAngle::Ascendant),
        ChartPoint::Angle(ChartAngle::Midheaven),
        ChartPoint::Lot(LotKind::Fortune),
        ChartPoint::Lot(LotKind::Spirit),
    ] {
        let position = chart
            .position(point)
            .ok_or_else(|| format!("точка {point:?} отсутствует в карте"))?;
        let longitude = position.longitude();
        println!(
            "  {:<34} {:>10.6}° ({:?} {:>8.5}°), дом {}",
            format!("{point:?}"),
            longitude.degrees(),
            longitude.sign(),
            longitude.degree_in_sign(),
            position.house().get(),
        );
    }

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

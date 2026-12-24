use nasa_power::{Client, DailyQuery, Date};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let daily = Client::new().daily_point(&DailyQuery {
        latitude: 40.7128,
        longitude: -74.0060,
        start: Date::parse("20250101")?,
        end: Date::parse("20250107")?,
        parameters: &["T2M"],
    })?;
    println!("{:?}", daily.values("T2M"));
    Ok(())
}

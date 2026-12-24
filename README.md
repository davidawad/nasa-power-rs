# nasa-power-rs

Read daily temperature, rain and sunlight for any point on Earth from NASA POWER in Rust, with no API key.

![Daily weather decoded from an invented response](docs/showcase/showcase.png)

*Real output on invented sample data; more in [docs/showcase.md](docs/showcase.md).*

`nasa-power-rs` is a blocking Rust client for the keyless NASA POWER daily point API: temperature, precipitation and solar irradiance for any latitude/longitude.

## Install

```toml
[dependencies]
nasa-power = { git = "https://github.com/davidawad/nasa-power-rs", tag = "v0.1.0" }
```

## Usage

```rust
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
```

No key is needed. The client retries HTTP 429, 5xx and transport errors with jittered backoff, drops POWER's `-999` fill values, and keeps nothing on disk (no cache). Endpoint covered: `https://power.larc.nasa.gov/api/temporal/daily/point` (community `AG`).

## Terms

| Source | Automated access | Redistribution and attribution | Rate limits |
|---|---|---|---|
| [NASA POWER](https://power.larc.nasa.gov/docs/services/api/) | Public REST API, no key; automated use is the intended purpose. | [Data use policy](https://power.larc.nasa.gov/docs/referencing/): freely available, cite "NASA Prediction Of Worldwide Energy Resources (POWER)". | Fair use; the service answers 429 under load and the client backs off. |

Fixtures are synthesized, not copies of upstream values.

## Related crates

No crate on crates.io covers NASA POWER. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). Unofficial client, not affiliated with or endorsed by NASA.

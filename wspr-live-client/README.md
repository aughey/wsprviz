# wspr-live-client

Minimal standalone asynchronous Rust library for querying WSPR.live transmission and reception reports.
The default `http` feature provides the native client. WSPRviz uses `default-features = false, features = ["query"]` to share validated SQL generation and report types with its browser frontend, which sends HTTPS GET requests directly to WSPR.live. With all features disabled, the library exposes only the shared report and direction types.

## Run an example

From this directory (Rust and Cargo required):

```sh
cargo run --example receiving -- 2026-11-17T00:00:00Z 2026-11-18T00:00:00Z
```

This defaults to receiver callsign `N9IOX`. Add an explicit callsign and band (14 = 20 meters):

```sh
cargo run --example receiving -- 2026-11-17T00:00:00Z 2026-11-18T00:00:00Z N9IOX 14
```

## Library API

```rust
use chrono::{DateTime, Utc};
use wspr_live_client::{ReceptionQuery, WsprLiveClient};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let start = DateTime::parse_from_rfc3339("2026-11-17T00:00:00Z")?.with_timezone(&Utc);
let end = DateTime::parse_from_rfc3339("2026-11-18T00:00:00Z")?.with_timezone(&Utc);
let query = ReceptionQuery::new("n9iox", start, end).band(14).limit(500);
let spots = WsprLiveClient::new()?.receptions(&query).await?;
# Ok(())
# }
```

`start` is inclusive and `end` exclusive. Dates must be specified with timezone offsets;
all comparisons are performed using UTC epoch seconds. The default result limit is 500;
maximum is 5,000. Results are sorted newest first.

Queries default to reports received by the callsign. Use `.direction(wspr_live_client::SpotDirection::Transmitted)` to find reports of that callsign's transmissions, matching `tx_sign`.

For browser clients or a custom HTTP transport, enable the `query` feature and use `ReceptionQuery::sql()` to validate the filters and build SQL. Send it as the single URL-encoded `query` parameter to `wspr_live_client::ENDPOINT` and decode the JSON response's `data` array as `Vec<Reception>`.

## Data notes

- `rx_sign` identifies the receiving station; `tx_sign` the transmitting station.
- Queries go to `https://db1.wspr.live/?query=...` via HTTPS GET.
- WSPR.live recommends limiting queries by time **and band** when practical. Keep ranges small.
- Raw spots may include duplicates and incorrect reports.
- The public service is for noncommercial use and may be intermittently unavailable.

See https://wspr.live/ for public API details and service terms.

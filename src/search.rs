use chrono::{DateTime, NaiveDateTime, Utc};
use wspr_live_client::{ReceptionQuery, SpotDirection};

pub const SPOT_LIMIT: u32 = 500;
pub const DATETIME_FORMAT: &str = "%Y-%m-%dT%H:%M";

pub struct SearchRequest {
    pub callsign: String,
    pub start: String,
    pub end: String,
    pub band: Option<i16>,
    pub power: Option<i8>,
    pub direction: SpotDirection,
}

impl SearchRequest {
    pub fn sql(self) -> Result<String, String> {
        let start = parse_utc(&self.start, "Start")?;
        let end = parse_utc(&self.end, "End")?;
        let mut query = ReceptionQuery::new(self.callsign, start, end)
            .direction(self.direction)
            .limit(SPOT_LIMIT);
        if let Some(band) = self.band {
            query = query.band(band);
        }
        if let Some(power) = self.power {
            query = query.power(power);
        }
        query.sql().map_err(|error| error.to_string())
    }
}

fn parse_utc(value: &str, field: &str) -> Result<DateTime<Utc>, String> {
    NaiveDateTime::parse_from_str(value, DATETIME_FORMAT)
        .map(|time| time.and_utc())
        // ClickHouse DateTime stores an unsigned 32-bit Unix timestamp.
        .ok()
        .filter(|time| u32::try_from(time.timestamp()).is_ok())
        .ok_or_else(|| format!("Enter a valid {field} date and time in UTC."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SearchRequest {
        SearchRequest {
            callsign: " n9iox/p ".into(),
            start: "2026-11-17T00:00".into(),
            end: "2026-11-18T00:00".into(),
            band: Some(14),
            power: Some(27),
            direction: SpotDirection::Transmitted,
        }
    }

    #[test]
    fn browser_search_preserves_filters_and_utc_bounds() {
        let sql = sample().sql().unwrap();
        assert!(sql.contains("WHERE tx_sign = 'N9IOX/P'"));
        assert!(sql.contains("time >= fromUnixTimestamp(1794873600)"));
        assert!(sql.contains("time < fromUnixTimestamp(1794960000)"));
        assert!(
            sql.ends_with("AND band = 14 AND power = 27 ORDER BY time DESC LIMIT 500 FORMAT JSON")
        );
        let mut received = sample();
        received.direction = SpotDirection::Received;
        received.band = None;
        received.power = None;
        let sql = received.sql().unwrap();
        assert!(sql.contains("WHERE rx_sign = 'N9IOX/P'"));
        assert!(!sql.contains("AND band ="));
        assert!(!sql.contains("AND power ="));
    }

    #[test]
    fn browser_search_rejects_invalid_inputs_before_fetching() {
        for start in ["invalid", "1969-12-31T23:59", "2107-01-01T00:00"] {
            let mut request = sample();
            request.start = start.into();
            assert_eq!(
                request.sql().unwrap_err(),
                "Enter a valid Start date and time in UTC."
            );
        }
        let mut request = sample();
        request.end = request.start.clone();
        assert!(request.sql().unwrap_err().contains("start must be earlier"));
        let mut request = sample();
        request.callsign = "N9IOX' OR 1=1".into();
        assert!(request.sql().unwrap_err().contains("invalid callsign"));
    }
}

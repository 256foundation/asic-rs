use jiff::{civil::DateTime, tz::TimeZone};

pub(in crate::backends) fn parse_log_timestamp(value: &str) -> Option<u32> {
    let date = DateTime::strptime("%Y-%m-%d %H:%M:%S", value).ok()?;
    let timestamp = TimeZone::UTC.to_timestamp(date).ok()?;
    Some(timestamp.as_second() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_dates_use_utc() {
        assert_eq!(
            parse_log_timestamp("2024-02-29 00:00:00"),
            Some(1_709_164_800)
        );
        assert_eq!(parse_log_timestamp("2025-02-29 00:00:00"), None);
    }
}

use chrono::FixedOffset;
use serde::{Deserialize, Serialize};

const SECONDS_PER_HOUR: i32 = 3600;
const SECONDS_PER_MINUTE: i32 = 60;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Wrapper {
    #[serde(with = "super")]
    offset: FixedOffset,
}

fn parse(json: &str) -> Result<Wrapper, serde_json::Error> {
    serde_json::from_str(json)
}

#[test]
fn test_utc_offset_deserializes_negative_offset() {
    let parsed = parse(r#"{"offset":"-04:00"}"#).unwrap();
    assert_eq!(
        parsed.offset,
        FixedOffset::west_opt(4 * SECONDS_PER_HOUR).unwrap()
    );
}

#[test]
fn test_utc_offset_deserializes_positive_half_hour_offset() {
    let parsed = parse(r#"{"offset":"+05:30"}"#).unwrap();
    assert_eq!(
        parsed.offset,
        FixedOffset::east_opt(5 * SECONDS_PER_HOUR + 30 * SECONDS_PER_MINUTE).unwrap()
    );
}

#[test]
fn test_utc_offset_round_trips_api_form() {
    for raw in [
        r#"{"offset":"-04:00"}"#,
        r#"{"offset":"+00:00"}"#,
        r#"{"offset":"+01:00"}"#,
    ] {
        let parsed = parse(raw).unwrap();
        assert_eq!(serde_json::to_string(&parsed).unwrap(), raw);
    }
}

#[test]
fn test_utc_offset_deserializes_from_value() {
    // An owned (non-borrowed) string, as `serde_json::from_value` hands out.
    let value = serde_json::json!({"offset": "-05:00"});
    let parsed: Wrapper = serde_json::from_value(value).unwrap();
    assert_eq!(
        parsed.offset,
        FixedOffset::west_opt(5 * SECONDS_PER_HOUR).unwrap()
    );
}

#[test]
fn test_utc_offset_rejects_non_offset_string() {
    let err = parse(r#"{"offset":"EST"}"#).unwrap_err();
    assert!(
        err.to_string().starts_with(r#"invalid UTC offset "EST": "#),
        "{err}"
    );
}

#[test]
fn test_utc_offset_rejects_non_string() {
    let err = parse(r#"{"offset":-4}"#).unwrap_err();
    assert!(
        err.to_string()
            .starts_with("invalid type: integer `-4`, expected a string"),
        "{err}"
    );
}

use super::empty_string_as_none;
use super::PeriodType;

#[derive(Debug, serde::Deserialize, serde::Serialize, PartialEq)]
struct Fixture {
    #[serde(deserialize_with = "empty_string_as_none", default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    period_type: Option<PeriodType>,
}

#[test]
fn test_empty_string_as_none_empty_string() {
    let fixture: Fixture = serde_json::from_str(r#"{"period_type": ""}"#).unwrap();
    assert_eq!(fixture.period_type, None);
}

#[test]
fn test_empty_string_as_none_missing_field() {
    let fixture: Fixture = serde_json::from_str("{}").unwrap();
    assert_eq!(fixture.period_type, None);
}

#[test]
fn test_empty_string_as_none_real_value() {
    let fixture: Fixture = serde_json::from_str(r#"{"period_type": "REG"}"#).unwrap();
    assert_eq!(fixture.period_type, Some(PeriodType::Regulation));
}

#[test]
fn test_empty_string_as_none_unknown_value_still_errors() {
    let err = serde_json::from_str::<Fixture>(r#"{"period_type": "BOGUS"}"#).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("period type") && message.contains("BOGUS"),
        "message missing enum name or value: {message}"
    );
}

#[test]
fn test_empty_string_as_none_serialize_skips_none() {
    let fixture = Fixture { period_type: None };
    assert_eq!(serde_json::to_string(&fixture).unwrap(), "{}");
}

#[test]
fn test_empty_string_as_none_serialize_emits_value() {
    let fixture = Fixture {
        period_type: Some(PeriodType::Overtime),
    };
    assert_eq!(
        serde_json::to_string(&fixture).unwrap(),
        r#"{"period_type":"OT"}"#
    );
}

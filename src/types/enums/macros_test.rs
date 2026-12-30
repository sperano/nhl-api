use crate::types::enums::UnknownEnumValue;
use std::str::FromStr;

nhl_string_enum! {
    error_name = "test decision",
    display = name,
    /// Test enum exercising aliases and the `name` Display mode.
    pub enum TestDecision {
        Win = "W", name = "Win";
        OvertimeLoss = "O", name = "Overtime Loss", aliases = ["OTL", "otl"];
    }
}

nhl_string_enum! {
    error_name = "test side",
    display = display_name,
    /// Test enum exercising the `display_name` Display mode (no aliases).
    pub enum TestSide {
        Left = "left", name = "Left Side";
        Right = "right", name = "Right Side";
    }
}

#[test]
fn test_macro_code_and_name() {
    assert_eq!(TestDecision::Win.code(), "W");
    assert_eq!(TestDecision::Win.name(), "Win");
    assert_eq!(TestDecision::OvertimeLoss.code(), "O");
    assert_eq!(TestDecision::OvertimeLoss.name(), "Overtime Loss");
}

#[test]
fn test_macro_display_name_mode() {
    assert_eq!(TestDecision::Win.to_string(), "Win");
    assert_eq!(TestDecision::OvertimeLoss.to_string(), "Overtime Loss");
    assert_eq!(TestSide::Left.to_string(), "Left Side");
    assert_eq!(TestSide::Right.to_string(), "Right Side");
}

#[test]
fn test_macro_from_str_canonical() {
    assert_eq!(TestDecision::from_str("W").unwrap(), TestDecision::Win);
    assert_eq!(
        TestDecision::from_str("O").unwrap(),
        TestDecision::OvertimeLoss
    );
}

#[test]
fn test_macro_from_str_alias() {
    assert_eq!(
        TestDecision::from_str("OTL").unwrap(),
        TestDecision::OvertimeLoss
    );
    assert_eq!(
        TestDecision::from_str("otl").unwrap(),
        TestDecision::OvertimeLoss
    );
}

#[test]
fn test_macro_from_str_unknown_value() {
    let err = TestDecision::from_str("XYZ").unwrap_err();
    assert_eq!(
        err,
        UnknownEnumValue {
            enum_name: "test decision",
            value: "XYZ".to_string(),
        }
    );
}

#[test]
fn test_macro_serialize_uses_canonical() {
    // Aliases are never emitted on serialize — only the canonical code.
    assert_eq!(
        serde_json::to_string(&TestDecision::OvertimeLoss).unwrap(),
        r#""O""#
    );
    assert_eq!(serde_json::to_string(&TestDecision::Win).unwrap(), r#""W""#);
}

#[test]
fn test_macro_deserialize_canonical_and_alias() {
    assert_eq!(
        serde_json::from_str::<TestDecision>(r#""O""#).unwrap(),
        TestDecision::OvertimeLoss
    );
    // Aliases parse through serde as well.
    assert_eq!(
        serde_json::from_str::<TestDecision>(r#""OTL""#).unwrap(),
        TestDecision::OvertimeLoss
    );
}

#[test]
fn test_macro_deserialize_unknown_error_message() {
    let err = serde_json::from_str::<TestDecision>(r#""XYZ""#).unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains("test decision"),
        "message missing enum name: {message}"
    );
    assert!(
        message.contains("XYZ"),
        "message missing offending value: {message}"
    );
}

#[test]
fn test_macro_serde_roundtrip() {
    for value in [TestDecision::Win, TestDecision::OvertimeLoss] {
        let serialized = serde_json::to_string(&value).unwrap();
        let deserialized: TestDecision = serde_json::from_str(&serialized).unwrap();
        assert_eq!(value, deserialized);
    }
    for value in [TestSide::Left, TestSide::Right] {
        let serialized = serde_json::to_string(&value).unwrap();
        let deserialized: TestSide = serde_json::from_str(&serialized).unwrap();
        assert_eq!(value, deserialized);
    }
}

//! Roster deserialization against recorded responses.

use super::*;
use crate::test_support::date;

const PROSPECTS: &str = include_str!("../../tests/fixtures/team_prospects/mtl.json");
const PROSPECTS_RELOCATED: &str =
    include_str!("../../tests/fixtures/team_prospects/ari_relocated.json");
const ROSTER_1925: &str = include_str!("../../tests/fixtures/roster_season/mtl_19251926.json");

/// A Canadiens prospect with no NHL number in the recorded pool.
const UNNUMBERED_PROSPECT: i64 = 8484448;

fn roster(json: &str) -> Roster {
    serde_json::from_str(json).unwrap()
}

fn players(roster: &Roster) -> impl Iterator<Item = &RosterPlayer> {
    roster
        .forwards
        .iter()
        .chain(&roster.defensemen)
        .chain(&roster.goalies)
}

#[test]
fn test_prospects_without_sweater_numbers() {
    let prospects = roster(PROSPECTS);
    assert!(!prospects.goalies.is_empty());

    let unnumbered = players(&prospects)
        .find(|player| player.id == PlayerId::new(UNNUMBERED_PROSPECT))
        .unwrap();
    assert_eq!(unnumbered.sweater_number, None);
    assert!(players(&prospects).any(|player| player.sweater_number.is_some()));
}

#[test]
fn test_prospects_of_relocated_team_are_empty() {
    let prospects = roster(PROSPECTS_RELOCATED);
    assert_eq!(players(&prospects).count(), 0);
}

#[test]
fn test_roster_1925_player_without_sweater_number() {
    let roster = roster(ROSTER_1925);
    assert!(players(&roster).any(|player| player.sweater_number.is_none()));
}

#[test]
fn test_roster_player_without_sweater_number_round_trips() {
    let prospects = roster(PROSPECTS);
    let json = serde_json::to_string(&prospects).unwrap();
    assert_eq!(roster(&json), prospects);

    let unnumbered = players(&prospects)
        .find(|player| player.sweater_number.is_none())
        .unwrap();
    let json = serde_json::to_string(unnumbered).unwrap();
    assert!(!json.contains("sweaterNumber"), "omitted when None: {json}");
}

#[test]
fn test_team_serialization() {
    let team = Team {
        name: "Buffalo Sabres".to_string(),
        common_name: "Sabres".to_string(),
        place_name: LocalizedString {
            default: "Buffalo".to_string(),
        },
        abbr: "BUF".to_string(),
        logo: "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg".to_string(),
        conference: Conference {
            abbr: "E".to_string(),
            name: "Eastern".to_string(),
        },
        division: Division {
            abbr: "ATL".to_string(),
            name: "Atlantic".to_string(),
        },
    };

    let json = serde_json::to_string(&team).unwrap();
    let deserialized: Team = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.name, "Buffalo Sabres");
    assert_eq!(deserialized.abbr, "BUF");
    assert_eq!(deserialized.place_name.default, "Buffalo");
}

/// Older serialized `Team` JSON predating the `place_name` field must
/// still deserialize, defaulting to an empty `LocalizedString`.
#[test]
fn test_team_deserialization_without_place_name() {
    let json = r#"{
        "name": "Buffalo Sabres",
        "common_name": "Sabres",
        "abbr": "BUF",
        "logo": "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg",
        "conference": {"abbr": "E", "name": "Eastern"},
        "division": {"abbr": "ATL", "name": "Atlantic"}
    }"#;

    let team: Team = serde_json::from_str(json).unwrap();
    assert_eq!(team.place_name, LocalizedString::default());
    assert_eq!(team.place_name.default, "");
}

#[test]
fn test_franchise_deserialization() {
    let json = r#"{
        "id": 32,
        "fullName": "Anaheim Ducks",
        "teamCommonName": "Ducks",
        "teamPlaceName": "Anaheim"
    }"#;

    let franchise: Franchise = serde_json::from_str(json).unwrap();
    assert_eq!(franchise.id, FranchiseId::new(32));
    assert_eq!(franchise.full_name, "Anaheim Ducks");
    assert_eq!(franchise.team_common_name, "Ducks");
    assert_eq!(franchise.team_place_name, "Anaheim");
}

#[test]
fn test_franchise_display() {
    let franchise = Franchise {
        id: FranchiseId::new(16),
        full_name: "Philadelphia Flyers".to_string(),
        team_common_name: "Flyers".to_string(),
        team_place_name: "Philadelphia".to_string(),
    };

    assert_eq!(format!("{franchise}"), "Philadelphia Flyers (ID: 16)");
}

#[test]
fn test_franchise_response_deserialization() {
    let json = r#"{
        "data": [
            {
                "id": 32,
                "fullName": "Anaheim Ducks",
                "teamCommonName": "Ducks",
                "teamPlaceName": "Anaheim"
            },
            {
                "id": 8,
                "fullName": "Brooklyn Americans",
                "teamCommonName": "Americans",
                "teamPlaceName": "Brooklyn"
            }
        ]
    }"#;

    let response: FranchisesResponse = serde_json::from_str(json).unwrap();
    assert_eq!(response.data.len(), 2);
    assert_eq!(response.data[0].id, FranchiseId::new(32));
    assert_eq!(response.data[0].full_name, "Anaheim Ducks");
    assert_eq!(response.data[1].id, FranchiseId::new(8));
    assert_eq!(response.data[1].full_name, "Brooklyn Americans");
}

#[test]
fn test_franchise_clone() {
    let franchise = Franchise {
        id: FranchiseId::new(1),
        full_name: "Montreal Canadiens".to_string(),
        team_common_name: "Canadiens".to_string(),
        team_place_name: "Montreal".to_string(),
    };

    let cloned = franchise.clone();
    assert_eq!(franchise, cloned);
}

#[test]
fn test_franchise_equality() {
    let franchise1 = Franchise {
        id: FranchiseId::new(1),
        full_name: "Montreal Canadiens".to_string(),
        team_common_name: "Canadiens".to_string(),
        team_place_name: "Montreal".to_string(),
    };

    let franchise2 = Franchise {
        id: FranchiseId::new(1),
        full_name: "Montreal Canadiens".to_string(),
        team_common_name: "Canadiens".to_string(),
        team_place_name: "Montreal".to_string(),
    };

    assert_eq!(franchise1, franchise2);
}

#[test]
fn test_franchise_inequality() {
    let franchise1 = Franchise {
        id: FranchiseId::new(1),
        full_name: "Montreal Canadiens".to_string(),
        team_common_name: "Canadiens".to_string(),
        team_place_name: "Montreal".to_string(),
    };

    let franchise2 = Franchise {
        id: FranchiseId::new(6),
        full_name: "Boston Bruins".to_string(),
        team_common_name: "Bruins".to_string(),
        team_place_name: "Boston".to_string(),
    };

    assert_ne!(franchise1, franchise2);
}

#[test]
fn test_franchise_empty_response() {
    let json = r#"{"data": []}"#;
    let response: FranchisesResponse = serde_json::from_str(json).unwrap();
    assert_eq!(response.data.len(), 0);
}

#[test]
fn test_team_display() {
    let team = Team {
        name: "Buffalo Sabres".to_string(),
        common_name: "Sabres".to_string(),
        place_name: LocalizedString {
            default: "Buffalo".to_string(),
        },
        abbr: "BUF".to_string(),
        logo: "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg".to_string(),
        conference: Conference {
            abbr: "E".to_string(),
            name: "Eastern".to_string(),
        },
        division: Division {
            abbr: "ATL".to_string(),
            name: "Atlantic".to_string(),
        },
    };

    assert_eq!(team.to_string(), "Buffalo Sabres (BUF)");
}

/// 1988 BOS-style historical roster entries return empty position/handedness codes.
#[test]
fn test_roster_player_empty_position_and_handedness() {
    let json = r#"{
        "id": 1,
        "headshot": "https://assets.nhle.com/mugs/nhl/default.png",
        "firstName": {"default": "Historical"},
        "lastName": {"default": "Player"},
        "sweaterNumber": 9,
        "positionCode": "",
        "shootsCatches": "",
        "heightInInches": 72,
        "weightInPounds": 180,
        "heightInCentimeters": 183,
        "weightInKilograms": 82,
        "birthDate": "1960-01-01",
        "birthCity": {"default": "Boston"},
        "birthCountry": "USA"
    }"#;

    let player: RosterPlayer = serde_json::from_str(json).unwrap();
    assert_eq!(player.position, None);
    assert_eq!(player.shoots_catches, None);
}

#[test]
fn test_roster_player_missing_position_and_handedness() {
    let json = r#"{
        "id": 1,
        "headshot": "https://assets.nhle.com/mugs/nhl/default.png",
        "firstName": {"default": "Historical"},
        "lastName": {"default": "Player"},
        "sweaterNumber": 9,
        "heightInInches": 72,
        "weightInPounds": 180,
        "heightInCentimeters": 183,
        "weightInKilograms": 82,
        "birthDate": "1960-01-01",
        "birthCity": {"default": "Boston"},
        "birthCountry": "USA"
    }"#;

    let player: RosterPlayer = serde_json::from_str(json).unwrap();
    assert_eq!(player.position, None);
    assert_eq!(player.shoots_catches, None);
}

#[test]
fn test_roster_player_real_position_and_handedness() {
    let json = r#"{
        "id": 1,
        "headshot": "https://assets.nhle.com/mugs/nhl/default.png",
        "firstName": {"default": "Connor"},
        "lastName": {"default": "McDavid"},
        "sweaterNumber": 97,
        "positionCode": "C",
        "shootsCatches": "L",
        "heightInInches": 73,
        "weightInPounds": 193,
        "heightInCentimeters": 185,
        "weightInKilograms": 88,
        "birthDate": "1997-01-13",
        "birthCity": {"default": "Richmond Hill"},
        "birthCountry": "CAN"
    }"#;

    let player: RosterPlayer = serde_json::from_str(json).unwrap();
    assert_eq!(player.position, Some(Position::Center));
    assert_eq!(player.shoots_catches, Some(Handedness::Left));
    assert_eq!(player.id, PlayerId::new(1));
}

/// `RosterPlayer.id` accepts a numeric-string form too (1.3).
#[test]
fn test_roster_player_id_deserializes_from_numeric_string() {
    let json = r#"{
        "id": "8478402",
        "headshot": "https://assets.nhle.com/mugs/nhl/default.png",
        "firstName": {"default": "Connor"},
        "lastName": {"default": "McDavid"},
        "sweaterNumber": 97,
        "positionCode": "C",
        "shootsCatches": "L",
        "heightInInches": 73,
        "weightInPounds": 193,
        "heightInCentimeters": 185,
        "weightInKilograms": 88,
        "birthDate": "1997-01-13",
        "birthCity": {"default": "Richmond Hill"},
        "birthCountry": "CAN"
    }"#;

    let player: RosterPlayer = serde_json::from_str(json).unwrap();
    assert_eq!(player.id, PlayerId::new(8478402));
}

#[test]
fn test_roster_player_serialize_omits_none_position_and_handedness() {
    let json = r#"{
        "id": 1,
        "headshot": "https://assets.nhle.com/mugs/nhl/default.png",
        "firstName": {"default": "Historical"},
        "lastName": {"default": "Player"},
        "sweaterNumber": 9,
        "heightInInches": 72,
        "weightInPounds": 180,
        "heightInCentimeters": 183,
        "weightInKilograms": 82,
        "birthDate": "1960-01-01",
        "birthCity": {"default": "Boston"},
        "birthCountry": "USA"
    }"#;

    let player: RosterPlayer = serde_json::from_str(json).unwrap();
    let serialized = serde_json::to_string(&player).unwrap();
    assert!(
        !serialized.contains("positionCode"),
        "expected positionCode to be omitted: {serialized}"
    );
    assert!(
        !serialized.contains("shootsCatches"),
        "expected shootsCatches to be omitted: {serialized}"
    );
}

/// Builds a baseline McDavid-like `RosterPlayer`; individual fields are
/// overridden per test via struct-update syntax.
fn sample_roster_player() -> RosterPlayer {
    RosterPlayer {
        id: PlayerId::new(8478402),
        headshot: "https://assets.nhle.com/mugs/nhl/default.png".to_string(),
        first_name: LocalizedString {
            default: "Connor".to_string(),
        },
        last_name: LocalizedString {
            default: "McDavid".to_string(),
        },
        sweater_number: Some(97),
        position: Some(Position::Center),
        shoots_catches: Some(Handedness::Left),
        height_in_inches: 73,
        weight_in_pounds: 193,
        height_in_centimeters: 185,
        weight_in_kilograms: 88,
        birth_date: date("1997-01-13"),
        birth_city: LocalizedString {
            default: "Richmond Hill".to_string(),
        },
        birth_country: "CAN".to_string(),
        birth_state_province: Some(LocalizedString {
            default: "ON".to_string(),
        }),
    }
}

#[test]
fn test_roster_player_full_name() {
    let player = sample_roster_player();
    assert_eq!(player.full_name(), "Connor McDavid");
}

#[test]
fn test_roster_player_full_name_empty_first_name() {
    let player = RosterPlayer {
        first_name: LocalizedString::default(),
        ..sample_roster_player()
    };
    assert_eq!(player.full_name(), "McDavid");
}

#[test]
fn test_roster_player_full_name_empty_last_name() {
    let player = RosterPlayer {
        last_name: LocalizedString::default(),
        ..sample_roster_player()
    };
    assert_eq!(player.full_name(), "Connor");
}

#[test]
fn test_roster_player_full_name_both_empty() {
    let player = RosterPlayer {
        first_name: LocalizedString::default(),
        last_name: LocalizedString::default(),
        ..sample_roster_player()
    };
    assert_eq!(player.full_name(), "");
}

#[test]
fn test_roster_player_birth_place_all_parts() {
    let player = sample_roster_player();
    assert_eq!(player.birth_place(), "Richmond Hill, ON, CAN");
}

#[test]
fn test_roster_player_birth_place_missing_state() {
    let player = RosterPlayer {
        birth_state_province: None,
        ..sample_roster_player()
    };
    assert_eq!(player.birth_place(), "Richmond Hill, CAN");
}

#[test]
fn test_roster_player_birth_place_city_only() {
    let player = RosterPlayer {
        birth_state_province: None,
        birth_country: String::new(),
        ..sample_roster_player()
    };
    assert_eq!(player.birth_place(), "Richmond Hill");
}

/// An empty `LocalizedString` state/province (rather than `None`) is
/// also treated as absent, not rendered as a bare `", "`.
#[test]
fn test_roster_player_birth_place_empty_state_string_treated_as_absent() {
    let player = RosterPlayer {
        birth_state_province: Some(LocalizedString::default()),
        ..sample_roster_player()
    };
    assert_eq!(player.birth_place(), "Richmond Hill, CAN");
}

#[test]
fn test_roster_player_birth_place_none() {
    let player = RosterPlayer {
        birth_city: LocalizedString::default(),
        birth_state_province: None,
        birth_country: String::new(),
        ..sample_roster_player()
    };
    assert_eq!(player.birth_place(), "");
}

#[test]
fn test_roster_player_height_feet_inches() {
    let player = sample_roster_player();
    assert_eq!(player.height_feet_inches(), "6'1\"");

    let short_player = RosterPlayer {
        height_in_inches: 72,
        ..sample_roster_player()
    };
    assert_eq!(short_player.height_feet_inches(), "6'0\"");

    let exact_foot = RosterPlayer {
        height_in_inches: 84,
        ..sample_roster_player()
    };
    assert_eq!(exact_foot.height_feet_inches(), "7'0\"");
}

#[test]
fn test_roster_player_age_before_birthday_this_year() {
    let player = sample_roster_player(); // born 1997-01-13
    let on = NaiveDate::from_ymd_opt(2024, 1, 12).unwrap();
    assert_eq!(player.age(on), Some(26));
}

#[test]
fn test_roster_player_age_on_birthday() {
    let player = sample_roster_player();
    let on = NaiveDate::from_ymd_opt(2024, 1, 13).unwrap();
    assert_eq!(player.age(on), Some(27));
}

#[test]
fn test_roster_player_age_after_birthday_this_year() {
    let player = sample_roster_player();
    let on = NaiveDate::from_ymd_opt(2024, 1, 14).unwrap();
    assert_eq!(player.age(on), Some(27));
}

#[test]
fn test_roster_player_age_before_birth_is_none() {
    let player = sample_roster_player();
    let on = NaiveDate::from_ymd_opt(1997, 1, 12).unwrap();
    assert_eq!(player.age(on), None);
}

#[test]
fn test_roster_player_rejects_malformed_birth_date() {
    let mut json = serde_json::to_value(sample_roster_player()).unwrap();
    json["birthDate"] = serde_json::json!("not-a-date");
    let err = serde_json::from_value::<RosterPlayer>(json).unwrap_err();
    assert_eq!(err.to_string(), "input contains invalid characters");
}

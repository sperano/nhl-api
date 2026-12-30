//! Boxscores of older games, recorded from the live API, which omit fields
//! modern games always send.

use super::*;

const BOXSCORE_1925: &str = include_str!("../../tests/fixtures/boxscore/regular_19251926.json");
const BOXSCORE_1995: &str = include_str!("../../tests/fixtures/boxscore/regular_19951996.json");
const BOXSCORE_2010: &str = include_str!("../../tests/fixtures/boxscore/regular_20102011.json");

fn parse(json: &str) -> Boxscore {
    serde_json::from_str(json).expect("recorded boxscore deserializes")
}

#[test]
fn test_boxscore_special_event_without_light_logo() {
    let event = parse(BOXSCORE_2010)
        .special_event
        .expect("2010-11 opener is a special event");
    assert_eq!(event.name.default, "Face Off");
    assert_eq!(event.light_logo_url, None);
}

#[test]
fn test_boxscore_skaters_without_toi_before_1997() {
    let boxscore = parse(BOXSCORE_1995);
    let away = &boxscore.player_by_game_stats.away_team;
    assert!(!away.forwards.is_empty());
    assert!(away
        .forwards
        .iter()
        .chain(&away.defense)
        .all(|skater| skater.toi.is_none()));
}

#[test]
fn test_boxscore_backup_goalie_without_stat_line() {
    let boxscore = parse(BOXSCORE_1995);
    let goalies = &boxscore.player_by_game_stats.away_team.goalies;
    let starter = goalies.iter().find(|g| g.starter == Some(true)).unwrap();
    assert_eq!(starter.shots_against, Some(23));
    assert_eq!(starter.toi.as_deref(), Some("58:53"));

    let backup = goalies.iter().find(|g| g.starter == Some(false)).unwrap();
    assert_eq!(backup.name.default, "C. Osgood");
    assert_eq!(backup.shots_against, None);
    assert_eq!(backup.saves, None);
    assert_eq!(backup.goals_against, None);
    assert_eq!(backup.even_strength_shots_against, None);
    assert_eq!(backup.toi, None);
}

#[test]
fn test_boxscore_without_shot_counts_1925() {
    let boxscore = parse(BOXSCORE_1925);
    assert_eq!(boxscore.away_team.sog, None);
    let goalie = &boxscore.player_by_game_stats.away_team.goalies[0];
    assert_eq!(goalie.goals_against, Some(1));
    assert_eq!(goalie.shots_against, None);
    assert_eq!(goalie.saves, None);
}

#[test]
fn test_boxscore_missing_fields_are_not_serialized() {
    let boxscore = parse(BOXSCORE_1995);
    let json = serde_json::to_value(&boxscore).unwrap();
    let backup = &json["playerByGameStats"]["awayTeam"]["goalies"][1];
    assert!(backup.get("shotsAgainst").is_none());
    assert!(json["playerByGameStats"]["awayTeam"]["forwards"][0]
        .get("toi")
        .is_none());
    assert_eq!(serde_json::from_value::<Boxscore>(json).unwrap(), boxscore);
}

#[test]
fn test_boxscore_deserialization() {
    let json = r#"{
        "id": 2024020001,
        "season": 20242025,
        "gameType": 2,
        "limitedScoring": false,
        "gameDate": "2024-10-04",
        "venue": {"default": "Test Arena"},
        "venueLocation": {"default": "Test City"},
        "startTimeUTC": "2024-10-04T19:00:00Z",
        "easternUTCOffset": "-04:00",
        "venueUTCOffset": "-04:00",
        "tvBroadcasts": [],
        "gameState": "LIVE",
        "gameScheduleState": "OK",
        "periodDescriptor": {
            "number": 2,
            "periodType": "REG",
            "maxRegulationPeriods": 3
        },
        "awayTeam": {
            "id": 1,
            "commonName": {"default": "Devils"},
            "abbrev": "NJD",
            "score": 2,
            "sog": 15,
            "logo": "https://assets.nhle.com/logos/nhl/svg/NJD_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/NJD_dark.svg",
            "placeName": {"default": "New Jersey"},
            "placeNameWithPreposition": {"default": "New Jersey"}
        },
        "homeTeam": {
            "id": 7,
            "commonName": {"default": "Sabres"},
            "abbrev": "BUF",
            "score": 1,
            "sog": 12,
            "logo": "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/BUF_dark.svg",
            "placeName": {"default": "Buffalo"},
            "placeNameWithPreposition": {"default": "Buffalo"}
        },
        "clock": {
            "timeRemaining": "10:15",
            "secondsRemaining": 615,
            "running": true,
            "inIntermission": false
        },
        "playerByGameStats": {
            "awayTeam": {
                "forwards": [],
                "defense": [],
                "goalies": []
            },
            "homeTeam": {
                "forwards": [],
                "defense": [],
                "goalies": []
            }
        }
    }"#;

    let boxscore: Boxscore = serde_json::from_str(json).unwrap();
    assert_eq!(boxscore.id, GameId::new(2024020001));
    assert_eq!(boxscore.season, Season::new(2024));
    assert_eq!(boxscore.game_type, GameType::RegularSeason);
    assert_eq!(boxscore.game_state, GameState::Live);
    assert_eq!(boxscore.game_schedule_state, GameScheduleState::Ok);
    assert_eq!(boxscore.away_team.abbrev, "NJD");
    assert_eq!(boxscore.home_team.abbrev, "BUF");
    assert_eq!(boxscore.away_team.score, Some(2));
    assert_eq!(boxscore.home_team.score, Some(1));
    let clock = boxscore.clock.unwrap();
    assert_eq!(clock.time_remaining, "10:15");
    assert_eq!(clock.seconds_remaining, 615);
    assert!(clock.running);
    assert_eq!(boxscore.period_descriptor.number, 2);
}

/// `gameScheduleState` is typed `GameScheduleState`, matching the sibling
/// `PlayByPlay`/`GameMatchup`/`GameStory` types; a cancelled game reports
/// `"CNCL"`.
#[test]
fn test_boxscore_deserialization_cancelled_game() {
    let json = r#"{
        "id": 2024020002,
        "season": 20242025,
        "gameType": 2,
        "limitedScoring": false,
        "gameDate": "2024-10-05",
        "venue": {"default": "Test Arena"},
        "venueLocation": {"default": "Test City"},
        "startTimeUTC": "2024-10-05T19:00:00Z",
        "easternUTCOffset": "-04:00",
        "venueUTCOffset": "-04:00",
        "tvBroadcasts": [],
        "gameState": "OFF",
        "gameScheduleState": "CNCL",
        "periodDescriptor": {},
        "awayTeam": {
            "id": 1,
            "commonName": {"default": "Devils"},
            "abbrev": "NJD",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/NJD_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/NJD_dark.svg",
            "placeName": {"default": "New Jersey"},
            "placeNameWithPreposition": {"default": "New Jersey"}
        },
        "homeTeam": {
            "id": 7,
            "commonName": {"default": "Sabres"},
            "abbrev": "BUF",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/BUF_dark.svg",
            "placeName": {"default": "Buffalo"},
            "placeNameWithPreposition": {"default": "Buffalo"}
        },
        "clock": {
            "timeRemaining": "20:00",
            "secondsRemaining": 1200,
            "running": false,
            "inIntermission": false
        },
        "playerByGameStats": {
            "awayTeam": {"forwards": [], "defense": [], "goalies": []},
            "homeTeam": {"forwards": [], "defense": [], "goalies": []}
        }
    }"#;

    let boxscore: Boxscore = serde_json::from_str(json).unwrap();
    assert_eq!(boxscore.game_schedule_state, GameScheduleState::Cancelled);
}

#[test]
fn test_skater_stats_deserialization() {
    let json = r#"{
        "playerId": 8480002,
        "sweaterNumber": 13,
        "name": {"default": "N. Hischier"},
        "position": "C",
        "goals": 1,
        "assists": 2,
        "points": 3,
        "plusMinus": 2,
        "pim": 0,
        "hits": 3,
        "powerPlayGoals": 1,
        "sog": 4,
        "faceoffWinningPctg": 0.55,
        "toi": "18:15",
        "blockedShots": 1,
        "shifts": 27,
        "giveaways": 0,
        "takeaways": 2
    }"#;

    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.player_id, PlayerId::new(8480002));
    assert_eq!(stats.sweater_number, 13);
    assert_eq!(stats.name.default, "N. Hischier");
    assert_eq!(stats.position, Some(Position::Center));
    assert_eq!(stats.goals, 1);
    assert_eq!(stats.assists, 2);
    assert_eq!(stats.points, 3);
    assert_eq!(stats.plus_minus, 2);
    assert_eq!(stats.faceoff_winning_pctg, Some(0.55));
}

#[test]
fn test_goalie_stats_deserialization() {
    let json = r#"{
        "playerId": 8474593,
        "sweaterNumber": 25,
        "name": {"default": "J. Markstrom"},
        "position": "G",
        "evenStrengthShotsAgainst": "25/26",
        "powerPlayShotsAgainst": "5/5",
        "shorthandedShotsAgainst": "0/0",
        "saveShotsAgainst": "30/31",
        "savePctg": 0.967,
        "evenStrengthGoalsAgainst": 1,
        "powerPlayGoalsAgainst": 0,
        "shorthandedGoalsAgainst": 0,
        "pim": 0,
        "goalsAgainst": 1,
        "toi": "59:38",
        "starter": true,
        "decision": "W",
        "shotsAgainst": 31,
        "saves": 30
    }"#;

    let stats: GoalieStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.player_id, PlayerId::new(8474593));
    assert_eq!(stats.sweater_number, 25);
    assert_eq!(stats.name.default, "J. Markstrom");
    assert_eq!(stats.position, Some(Position::Goalie));
    assert_eq!(stats.save_pctg, Some(0.967));
    assert_eq!(stats.goals_against, Some(1));
    assert_eq!(stats.saves, Some(30));
    assert_eq!(stats.shots_against, Some(31));
    assert_eq!(stats.starter, Some(true));
    assert_eq!(stats.decision, Some(GoalieDecision::Win));
}

/// Historical player stats sometimes carry an empty position code.
#[test]
fn test_skater_stats_empty_position() {
    let json = r#"{
        "playerId": 8480000,
        "sweaterNumber": 99,
        "name": {"default": "Historical Player"},
        "position": "",
        "goals": 0,
        "assists": 0,
        "points": 0,
        "plusMinus": 0,
        "pim": 0,
        "hits": 0,
        "powerPlayGoals": 0,
        "sog": 0,
        "faceoffWinningPctg": 0.0,
        "toi": "00:00",
        "blockedShots": 0,
        "shifts": 0,
        "giveaways": 0,
        "takeaways": 0
    }"#;

    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.position, None);
}

#[test]
fn test_skater_stats_missing_position() {
    let json = r#"{
        "playerId": 8480000,
        "sweaterNumber": 99,
        "name": {"default": "Historical Player"},
        "goals": 0,
        "assists": 0,
        "points": 0,
        "plusMinus": 0,
        "pim": 0,
        "hits": 0,
        "powerPlayGoals": 0,
        "sog": 0,
        "faceoffWinningPctg": 0.0,
        "toi": "00:00",
        "blockedShots": 0,
        "shifts": 0,
        "giveaways": 0,
        "takeaways": 0
    }"#;

    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.position, None);
}

#[test]
fn test_goalie_stats_empty_position() {
    let json = r#"{
        "playerId": 8474593,
        "sweaterNumber": 25,
        "name": {"default": "Historical Goalie"},
        "position": "",
        "evenStrengthShotsAgainst": "0/0",
        "powerPlayShotsAgainst": "0/0",
        "shorthandedShotsAgainst": "0/0",
        "saveShotsAgainst": "0/0",
        "evenStrengthGoalsAgainst": 0,
        "powerPlayGoalsAgainst": 0,
        "shorthandedGoalsAgainst": 0,
        "goalsAgainst": 0,
        "toi": "00:00",
        "shotsAgainst": 0,
        "saves": 0
    }"#;

    let stats: GoalieStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.position, None);
}

#[test]
fn test_skater_stats_position_serialize_omits_none() {
    let json = r#"{
        "playerId": 1,
        "sweaterNumber": 1,
        "name": {"default": "Test"},
        "goals": 0,
        "assists": 0,
        "points": 0,
        "plusMinus": 0,
        "pim": 0,
        "hits": 0,
        "powerPlayGoals": 0,
        "sog": 0,
        "faceoffWinningPctg": 0.0,
        "toi": "00:00",
        "blockedShots": 0,
        "shifts": 0,
        "giveaways": 0,
        "takeaways": 0
    }"#;
    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    let serialized = serde_json::to_string(&stats).unwrap();
    assert!(
        !serialized.contains("position"),
        "expected position to be omitted: {serialized}"
    );
}

#[test]
fn test_tv_broadcast_deserialization() {
    let json = r#"{
        "id": 123,
        "market": "NATIONAL",
        "countryCode": "US",
        "network": "ESPN",
        "sequenceNumber": 1
    }"#;

    let broadcast: TvBroadcast = serde_json::from_str(json).unwrap();
    assert_eq!(broadcast.id, 123);
    assert_eq!(broadcast.market, "NATIONAL");
    assert_eq!(broadcast.country_code, "US");
    assert_eq!(broadcast.network, "ESPN");
    assert_eq!(broadcast.sequence_number, 1);
}

#[test]
fn test_special_event_deserialization() {
    let json = r#"{
        "parentId": 999,
        "name": {"default": "Winter Classic"},
        "lightLogoUrl": {"default": "https://example.com/logo.png"}
    }"#;

    let event: SpecialEvent = serde_json::from_str(json).unwrap();
    assert_eq!(event.parent_id, 999);
    assert_eq!(event.name.default, "Winter Classic");
    assert_eq!(
        event.light_logo_url.unwrap().default,
        "https://example.com/logo.png"
    );
}

#[test]
fn test_period_descriptor_deserialization() {
    let json = r#"{
        "number": 3,
        "periodType": "REG",
        "maxRegulationPeriods": 3
    }"#;

    let period: PeriodDescriptor = serde_json::from_str(json).unwrap();
    assert_eq!(period.number, 3);
    assert_eq!(period.period_type, Some(PeriodType::Regulation));
    assert_eq!(period.max_regulation_periods, 3);
}

#[test]
fn test_period_descriptor_overtime() {
    let json = r#"{
        "number": 4,
        "periodType": "OT",
        "maxRegulationPeriods": 3
    }"#;

    let period: PeriodDescriptor = serde_json::from_str(json).unwrap();
    assert_eq!(period.number, 4);
    assert_eq!(period.period_type, Some(PeriodType::Overtime));
}

/// Unplayed season-series games return `periodType: ""` (2.3 fix); the
/// field must resolve to `None` rather than fail the whole deserialize.
#[test]
fn test_period_descriptor_empty_period_type() {
    let json = r#"{
        "number": 0,
        "periodType": "",
        "maxRegulationPeriods": 0
    }"#;

    let period: PeriodDescriptor = serde_json::from_str(json).unwrap();
    assert_eq!(period.period_type, None);
}

#[test]
fn test_period_descriptor_missing_period_type() {
    let json = r#"{
        "number": 0,
        "maxRegulationPeriods": 0
    }"#;

    let period: PeriodDescriptor = serde_json::from_str(json).unwrap();
    assert_eq!(period.period_type, None);
}

/// Unplayed season-series games return a fully empty `periodDescriptor: {}`
/// (no keys at all); `number` and `maxRegulationPeriods` must default to 0
/// rather than fail deserialization the way `period_type` alone would.
#[test]
fn test_period_descriptor_fully_empty_object() {
    let period: PeriodDescriptor = serde_json::from_str("{}").unwrap();
    assert_eq!(period.number, 0);
    assert_eq!(period.period_type, None);
    assert_eq!(period.max_regulation_periods, 0);
}

#[test]
fn test_period_descriptor_serialize_omits_none_period_type() {
    let period = PeriodDescriptor {
        number: 0,
        period_type: None,
        max_regulation_periods: 0,
    };
    let json = serde_json::to_string(&period).unwrap();
    assert!(
        !json.contains("periodType"),
        "expected periodType to be omitted: {json}"
    );
}

#[test]
fn test_boxscore_team_deserialization() {
    let json = r#"{
        "id": 8,
        "commonName": {"default": "Canadiens"},
        "abbrev": "MTL",
        "score": 3,
        "sog": 28,
        "logo": "https://assets.nhle.com/logos/nhl/svg/MTL_light.svg",
        "darkLogo": "https://assets.nhle.com/logos/nhl/svg/MTL_dark.svg",
        "placeName": {"default": "Montréal"},
        "placeNameWithPreposition": {"default": "Montréal"}
    }"#;

    let team: BoxscoreTeam = serde_json::from_str(json).unwrap();
    assert_eq!(team.id, TeamId::new(8));
    assert_eq!(team.common_name.default, "Canadiens");
    assert_eq!(team.abbrev, "MTL");
    assert_eq!(team.score, Some(3));
    assert_eq!(team.sog, Some(28));
}

/// The NHL API sometimes returns numeric ID fields as strings; `GameId`,
/// `TeamId`, `PlayerId`, and `Season` all accept both forms (1.1/1.3).
#[test]
fn test_boxscore_ids_and_season_deserialize_from_numeric_strings() {
    let json = r#"{
        "id": "2024020001",
        "season": "20242025",
        "gameType": 2,
        "limitedScoring": false,
        "gameDate": "2024-10-04",
        "venue": {"default": "Test Arena"},
        "venueLocation": {"default": "Test City"},
        "startTimeUTC": "2024-10-04T19:00:00Z",
        "easternUTCOffset": "-04:00",
        "venueUTCOffset": "-04:00",
        "tvBroadcasts": [],
        "gameState": "LIVE",
        "gameScheduleState": "OK",
        "periodDescriptor": {},
        "awayTeam": {
            "id": "1",
            "commonName": {"default": "Devils"},
            "abbrev": "NJD",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/NJD_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/NJD_dark.svg",
            "placeName": {"default": "New Jersey"},
            "placeNameWithPreposition": {"default": "New Jersey"}
        },
        "homeTeam": {
            "id": "7",
            "commonName": {"default": "Sabres"},
            "abbrev": "BUF",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/BUF_dark.svg",
            "placeName": {"default": "Buffalo"},
            "placeNameWithPreposition": {"default": "Buffalo"}
        },
        "clock": {
            "timeRemaining": "20:00",
            "secondsRemaining": 1200,
            "running": false,
            "inIntermission": false
        },
        "playerByGameStats": {
            "awayTeam": {"forwards": [], "defense": [], "goalies": []},
            "homeTeam": {"forwards": [], "defense": [], "goalies": []}
        }
    }"#;

    let boxscore: Boxscore = serde_json::from_str(json).unwrap();
    assert_eq!(boxscore.id, GameId::new(2024020001));
    assert_eq!(boxscore.season, Season::new(2024));
    assert_eq!(boxscore.away_team.id, TeamId::new(1));
    assert_eq!(boxscore.home_team.id, TeamId::new(7));
}

/// `SkaterStats.player_id`/`GoalieStats.player_id` also accept numeric
/// strings.
#[test]
fn test_skater_and_goalie_stats_player_id_deserializes_from_numeric_string() {
    let skater_json = r#"{
        "playerId": "8480002",
        "sweaterNumber": 13,
        "name": {"default": "N. Hischier"},
        "position": "C",
        "goals": 0,
        "assists": 0,
        "points": 0,
        "plusMinus": 0,
        "pim": 0,
        "hits": 0,
        "powerPlayGoals": 0,
        "sog": 0,
        "faceoffWinningPctg": 0.0,
        "toi": "00:00",
        "blockedShots": 0,
        "shifts": 0,
        "giveaways": 0,
        "takeaways": 0
    }"#;
    let skater: SkaterStats = serde_json::from_str(skater_json).unwrap();
    assert_eq!(skater.player_id, PlayerId::new(8480002));

    let goalie_json = r#"{
        "playerId": "8474593",
        "sweaterNumber": 25,
        "name": {"default": "J. Markstrom"},
        "position": "G",
        "evenStrengthShotsAgainst": "0/0",
        "powerPlayShotsAgainst": "0/0",
        "shorthandedShotsAgainst": "0/0",
        "saveShotsAgainst": "0/0",
        "evenStrengthGoalsAgainst": 0,
        "powerPlayGoalsAgainst": 0,
        "shorthandedGoalsAgainst": 0,
        "goalsAgainst": 0,
        "toi": "00:00",
        "shotsAgainst": 0,
        "saves": 0
    }"#;
    let goalie: GoalieStats = serde_json::from_str(goalie_json).unwrap();
    assert_eq!(goalie.player_id, PlayerId::new(8474593));
}

#[test]
fn test_game_clock_deserialization() {
    let json = r#"{
        "timeRemaining": "05:30",
        "secondsRemaining": 330,
        "running": false,
        "inIntermission": true
    }"#;

    let clock: GameClock = serde_json::from_str(json).unwrap();
    assert_eq!(clock.time_remaining, "05:30");
    assert_eq!(clock.seconds_remaining, 330);
    assert!(!clock.running);
    assert!(clock.in_intermission);
}

#[test]
fn test_game_clock_end_of_period() {
    let json = r#"{
        "timeRemaining": "00:00",
        "secondsRemaining": 0,
        "running": false,
        "inIntermission": true
    }"#;

    let clock: GameClock = serde_json::from_str(json).unwrap();
    assert_eq!(clock.time_remaining, "00:00");
    assert_eq!(clock.seconds_remaining, 0);
    assert!(!clock.running);
    assert!(clock.in_intermission);
}

#[test]
fn test_boxscore_with_special_event() {
    let json = r#"{
        "id": 2024020001,
        "season": 20242025,
        "gameType": 2,
        "limitedScoring": false,
        "gameDate": "2024-10-04",
        "venue": {"default": "Test Arena"},
        "venueLocation": {"default": "Test City"},
        "startTimeUTC": "2024-10-04T19:00:00Z",
        "easternUTCOffset": "-04:00",
        "venueUTCOffset": "-04:00",
        "tvBroadcasts": [],
        "gameState": "LIVE",
        "gameScheduleState": "OK",
        "periodDescriptor": {
            "number": 1,
            "periodType": "REG",
            "maxRegulationPeriods": 3
        },
        "specialEvent": {
            "parentId": 1000,
            "name": {"default": "Stadium Series"},
            "lightLogoUrl": {"default": "https://example.com/stadium.png"}
        },
        "awayTeam": {
            "id": 1,
            "commonName": {"default": "Devils"},
            "abbrev": "NJD",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/NJD_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/NJD_dark.svg",
            "placeName": {"default": "New Jersey"},
            "placeNameWithPreposition": {"default": "New Jersey"}
        },
        "homeTeam": {
            "id": 7,
            "commonName": {"default": "Sabres"},
            "abbrev": "BUF",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/BUF_dark.svg",
            "placeName": {"default": "Buffalo"},
            "placeNameWithPreposition": {"default": "Buffalo"}
        },
        "clock": {
            "timeRemaining": "20:00",
            "secondsRemaining": 1200,
            "running": false,
            "inIntermission": false
        },
        "playerByGameStats": {
            "awayTeam": {
                "forwards": [],
                "defense": [],
                "goalies": []
            },
            "homeTeam": {
                "forwards": [],
                "defense": [],
                "goalies": []
            }
        }
    }"#;

    let boxscore: Boxscore = serde_json::from_str(json).unwrap();
    assert!(boxscore.special_event.is_some());
    let event = boxscore.special_event.unwrap();
    assert_eq!(event.name.default, "Stadium Series");
}

#[test]
fn test_boxscore_with_tv_broadcasts() {
    let json = r#"{
        "id": 2024020001,
        "season": 20242025,
        "gameType": 2,
        "limitedScoring": false,
        "gameDate": "2024-10-04",
        "venue": {"default": "Test Arena"},
        "venueLocation": {"default": "Test City"},
        "startTimeUTC": "2024-10-04T19:00:00Z",
        "easternUTCOffset": "-04:00",
        "venueUTCOffset": "-04:00",
        "tvBroadcasts": [
            {
                "id": 1,
                "market": "NATIONAL",
                "countryCode": "US",
                "network": "ESPN",
                "sequenceNumber": 1
            },
            {
                "id": 2,
                "market": "AWAY",
                "countryCode": "US",
                "network": "MSG",
                "sequenceNumber": 2
            }
        ],
        "gameState": "LIVE",
        "gameScheduleState": "OK",
        "periodDescriptor": {
            "number": 1,
            "periodType": "REG",
            "maxRegulationPeriods": 3
        },
        "awayTeam": {
            "id": 1,
            "commonName": {"default": "Devils"},
            "abbrev": "NJD",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/NJD_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/NJD_dark.svg",
            "placeName": {"default": "New Jersey"},
            "placeNameWithPreposition": {"default": "New Jersey"}
        },
        "homeTeam": {
            "id": 7,
            "commonName": {"default": "Sabres"},
            "abbrev": "BUF",
            "score": 0,
            "sog": 0,
            "logo": "https://assets.nhle.com/logos/nhl/svg/BUF_light.svg",
            "darkLogo": "https://assets.nhle.com/logos/nhl/svg/BUF_dark.svg",
            "placeName": {"default": "Buffalo"},
            "placeNameWithPreposition": {"default": "Buffalo"}
        },
        "clock": {
            "timeRemaining": "20:00",
            "secondsRemaining": 1200,
            "running": false,
            "inIntermission": false
        },
        "playerByGameStats": {
            "awayTeam": {
                "forwards": [],
                "defense": [],
                "goalies": []
            },
            "homeTeam": {
                "forwards": [],
                "defense": [],
                "goalies": []
            }
        }
    }"#;

    let boxscore: Boxscore = serde_json::from_str(json).unwrap();
    assert_eq!(boxscore.tv_broadcasts.len(), 2);
    assert_eq!(boxscore.tv_broadcasts[0].network, "ESPN");
    assert_eq!(boxscore.tv_broadcasts[1].network, "MSG");
}

#[test]
fn test_goalie_stats_missing_optional_fields() {
    let json = r#"{
        "playerId": 8475123,
        "sweaterNumber": 30,
        "name": {"default": "J. Doe"},
        "position": "G",
        "evenStrengthShotsAgainst": "0/0",
        "powerPlayShotsAgainst": "0/0",
        "shorthandedShotsAgainst": "0/0",
        "saveShotsAgainst": "0/0",
        "evenStrengthGoalsAgainst": 0,
        "powerPlayGoalsAgainst": 0,
        "shorthandedGoalsAgainst": 0,
        "goalsAgainst": 0,
        "toi": "00:00",
        "shotsAgainst": 0,
        "saves": 0
    }"#;

    let stats: GoalieStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.player_id, PlayerId::new(8475123));
    assert_eq!(stats.save_pctg, None);
    assert_eq!(stats.pim, None);
    assert_eq!(stats.starter, None);
    assert_eq!(stats.decision, None);
}

#[test]
fn test_team_player_stats_deserialization() {
    let json = r#"{
        "forwards": [
            {
                "playerId": 8480002,
                "sweaterNumber": 13,
                "name": {"default": "N. Hischier"},
                "position": "C",
                "goals": 1,
                "assists": 2,
                "points": 3,
                "plusMinus": 2,
                "pim": 0,
                "hits": 3,
                "powerPlayGoals": 1,
                "sog": 4,
                "faceoffWinningPctg": 0.55,
                "toi": "18:15",
                "blockedShots": 1,
                "shifts": 27,
                "giveaways": 0,
                "takeaways": 2
            }
        ],
        "defense": [],
        "goalies": []
    }"#;

    let stats: TeamPlayerStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.forwards.len(), 1);
    assert_eq!(stats.defense.len(), 0);
    assert_eq!(stats.goalies.len(), 0);
    assert_eq!(stats.forwards[0].player_id, PlayerId::new(8480002));
}

#[test]
fn test_team_player_stats_empty_arrays() {
    let json = r#"{
        "forwards": [],
        "defense": [],
        "goalies": []
    }"#;

    let stats: TeamPlayerStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.forwards.len(), 0);
    assert_eq!(stats.defense.len(), 0);
    assert_eq!(stats.goalies.len(), 0);
}

#[test]
fn test_team_player_stats_missing_arrays() {
    let json = r#"{}"#;

    let stats: TeamPlayerStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.forwards.len(), 0);
    assert_eq!(stats.defense.len(), 0);
    assert_eq!(stats.goalies.len(), 0);
}

#[test]
fn test_team_game_stats_from_empty_team() {
    let team_stats = TeamPlayerStats {
        forwards: vec![],
        defense: vec![],
        goalies: vec![],
    };

    let game_stats = TeamGameStats::from_team_player_stats(&team_stats);
    assert_eq!(game_stats.shots_on_goal, 0);
    assert_eq!(game_stats.hits, 0);
    assert_eq!(game_stats.penalty_minutes, 0);
}

#[test]
fn test_team_game_stats_from_skaters() {
    let team_stats = TeamPlayerStats {
        forwards: vec![SkaterStats {
            player_id: PlayerId::new(1),
            sweater_number: 13,
            name: LocalizedString {
                default: "Player 1".to_string(),
            },
            position: Some(Position::Center),
            goals: 1,
            assists: 2,
            points: 3,
            plus_minus: 1,
            pim: 2,
            hits: 5,
            power_play_goals: 1,
            sog: 4,
            faceoff_winning_pctg: Some(0.6),
            toi: Some("18:00".to_string()),
            blocked_shots: 2,
            shifts: 25,
            giveaways: 1,
            takeaways: 3,
        }],
        defense: vec![SkaterStats {
            player_id: PlayerId::new(2),
            sweater_number: 44,
            name: LocalizedString {
                default: "Player 2".to_string(),
            },
            position: Some(Position::Defense),
            goals: 0,
            assists: 1,
            points: 1,
            plus_minus: 0,
            pim: 4,
            hits: 8,
            power_play_goals: 0,
            sog: 3,
            faceoff_winning_pctg: None,
            toi: Some("22:00".to_string()),
            blocked_shots: 5,
            shifts: 30,
            giveaways: 2,
            takeaways: 1,
        }],
        goalies: vec![],
    };

    let game_stats = TeamGameStats::from_team_player_stats(&team_stats);
    assert_eq!(game_stats.shots_on_goal, 7); // 4 + 3
    assert_eq!(game_stats.hits, 13); // 5 + 8
    assert_eq!(game_stats.penalty_minutes, 6); // 2 + 4
    assert_eq!(game_stats.power_play_goals, 1);
    assert_eq!(game_stats.blocked_shots, 7); // 2 + 5
    assert_eq!(game_stats.giveaways, 3); // 1 + 2
    assert_eq!(game_stats.takeaways, 4); // 3 + 1
}

#[test]
fn test_team_game_stats_with_goalies() {
    let team_stats = TeamPlayerStats {
        forwards: vec![],
        defense: vec![],
        goalies: vec![GoalieStats {
            player_id: PlayerId::new(1),
            sweater_number: 35,
            name: LocalizedString {
                default: "Goalie 1".to_string(),
            },
            position: Some(Position::Goalie),
            even_strength_shots_against: Some("20/22".to_string()),
            power_play_shots_against: Some("3/5".to_string()),
            shorthanded_shots_against: Some("0/0".to_string()),
            save_shots_against: Some("23/27".to_string()),
            save_pctg: Some(0.852),
            even_strength_goals_against: Some(2),
            power_play_goals_against: Some(2),
            shorthanded_goals_against: Some(0),
            pim: Some(2),
            goals_against: Some(4),
            toi: Some("60:00".to_string()),
            starter: Some(true),
            decision: Some(GoalieDecision::Loss),
            shots_against: Some(27),
            saves: Some(23),
        }],
    };

    let game_stats = TeamGameStats::from_team_player_stats(&team_stats);
    assert_eq!(game_stats.penalty_minutes, 2);
}

#[test]
fn test_skater_stats_zero_values() {
    let json = r#"{
        "playerId": 8480000,
        "sweaterNumber": 99,
        "name": {"default": "Test Player"},
        "position": "LW",
        "goals": 0,
        "assists": 0,
        "points": 0,
        "plusMinus": 0,
        "pim": 0,
        "hits": 0,
        "powerPlayGoals": 0,
        "sog": 0,
        "faceoffWinningPctg": 0.0,
        "toi": "00:00",
        "blockedShots": 0,
        "shifts": 0,
        "giveaways": 0,
        "takeaways": 0
    }"#;

    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.goals, 0);
    assert_eq!(stats.assists, 0);
    assert_eq!(stats.sog, 0);
    assert_eq!(stats.faceoff_winning_pctg, Some(0.0));
}

/// The API omits `faceoffWinningPctg` for a skater who took no faceoffs
/// (game 2026020615); the entry must still deserialize, and serializing it
/// must not invent the field.
#[test]
fn test_skater_stats_without_faceoff_winning_pctg() {
    let json = r#"{
        "playerId": 8480001,
        "sweaterNumber": 5,
        "name": {"default": "D. Defender"},
        "position": "D",
        "goals": 0,
        "assists": 1,
        "points": 1,
        "plusMinus": 1,
        "pim": 0,
        "hits": 2,
        "powerPlayGoals": 0,
        "sog": 1,
        "toi": "21:04",
        "blockedShots": 3,
        "shifts": 26,
        "giveaways": 0,
        "takeaways": 1
    }"#;

    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.faceoff_winning_pctg, None);
    assert_eq!(stats.blocked_shots, 3);

    let value = serde_json::to_value(&stats).unwrap();
    assert!(value.get("faceoffWinningPctg").is_none());
    assert_eq!(serde_json::from_value::<SkaterStats>(value).unwrap(), stats);
}

#[test]
fn test_skater_stats_negative_plus_minus() {
    let json = r#"{
        "playerId": 8480000,
        "sweaterNumber": 99,
        "name": {"default": "Test Player"},
        "position": "RW",
        "goals": 1,
        "assists": 0,
        "points": 1,
        "plusMinus": -3,
        "pim": 2,
        "hits": 5,
        "powerPlayGoals": 0,
        "sog": 3,
        "faceoffWinningPctg": 0.0,
        "toi": "12:30",
        "blockedShots": 0,
        "shifts": 18,
        "giveaways": 2,
        "takeaways": 0
    }"#;

    let stats: SkaterStats = serde_json::from_str(json).unwrap();
    assert_eq!(stats.plus_minus, -3);
}

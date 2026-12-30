use super::*;

/// Fixtures must survive a *real* round-trip (serialize then deserialize
/// then compare), not just produce non-empty JSON — a weak `len != 0`
/// check was flagged in the Go review as insufficient.
#[test]
fn test_boxscore_round_trip() {
    let fixture = boxscore();
    let json = serde_json::to_string(&fixture).expect("fixture must serialize");
    let round_tripped: Boxscore =
        serde_json::from_str(&json).expect("fixture JSON must deserialize");
    assert_eq!(fixture, round_tripped);
}

#[test]
fn test_play_by_play_round_trip() {
    let fixture = play_by_play();
    let json = serde_json::to_string(&fixture).expect("fixture must serialize");
    let round_tripped: PlayByPlay =
        serde_json::from_str(&json).expect("fixture JSON must deserialize");
    assert_eq!(fixture, round_tripped);
}

#[test]
fn test_game_story_round_trip() {
    let fixture = game_story();
    let json = serde_json::to_string(&fixture).expect("fixture must serialize");
    let round_tripped: GameStory =
        serde_json::from_str(&json).expect("fixture JSON must deserialize");
    assert_eq!(fixture, round_tripped);
}

#[test]
fn test_shift_chart_round_trip() {
    let fixture = shift_chart();
    let json = serde_json::to_string(&fixture).expect("fixture must serialize");
    let round_tripped: ShiftChart =
        serde_json::from_str(&json).expect("fixture JSON must deserialize");
    assert_eq!(fixture, round_tripped);
}

#[test]
fn test_season_series_matchup_round_trip() {
    let fixture = season_series_matchup();
    let json = serde_json::to_string(&fixture).expect("fixture must serialize");
    let round_tripped: SeasonSeriesMatchup =
        serde_json::from_str(&json).expect("fixture JSON must deserialize");
    assert_eq!(fixture, round_tripped);
}

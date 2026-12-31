//! Test fixture constructors, gated behind the `fixtures` cargo feature.
//!
//! These return minimum-valid objects that survive a `serde_json` round-trip
//! — useful for downstream consumers (e.g. puckdb) that need a throwaway
//! `Boxscore`/`PlayByPlay`/etc. in their own tests without hand-assembling
//! every required field.
//!
//! Several NHL enum types (`GameType`, `GameState`, `GameScheduleState`,
//! `PeriodType`) reject absent/zero values during deserialization, so each
//! constructor seeds those fields to a valid variant. Typed fields that have no
//! empty value get a fixed placeholder: team abbreviations
//! [`FIXTURE_TEAM_ABBREV`], dates and instants the Unix epoch, UTC offsets
//! `+00:00`. Every other field gets the simplest value that still round-trips
//! (empty string/vec, `0`, `false`).

use crate::date::Season;
use crate::ids::{GameId, TeamId};
use crate::team_abbrev::TeamAbbrev;
use crate::types::{
    Boxscore, BoxscoreTeam, GameClock, GameScheduleState, GameState, GameStory, GameType,
    LocalizedString, PeriodDescriptor, PeriodType, PlayByPlay, PlayerByGameStats,
    SeasonSeriesMatchup, SeriesGameInfo, SeriesWins, ShiftChart, StoryTeam, TeamGameInfo,
    TeamPlayerStats,
};
use chrono::{DateTime, FixedOffset, NaiveDate, Utc};

/// Starting year for the placeholder `Season` used by these fixtures. Not
/// tied to any specific NHL year — any valid season works here.
const FIXTURE_SEASON_START_YEAR: u16 = 2024;

/// Placeholder team abbreviation of these fixtures' teams: a [`TeamAbbrev`]
/// has no empty value. Not a real NHL team.
pub const FIXTURE_TEAM_ABBREV: &str = "TBD";

fn fixture_team_abbrev() -> TeamAbbrev {
    TeamAbbrev::new(FIXTURE_TEAM_ABBREV).expect("FIXTURE_TEAM_ABBREV is three ASCII letters")
}

/// The fixtures' UTC offset: UTC itself.
fn fixture_utc_offset() -> FixedOffset {
    FixedOffset::east_opt(0).expect("a zero offset is in range")
}

fn fixture_period_descriptor() -> PeriodDescriptor {
    PeriodDescriptor {
        number: 0,
        period_type: Some(PeriodType::Regulation),
        max_regulation_periods: 0,
    }
}

fn fixture_boxscore_team() -> BoxscoreTeam {
    BoxscoreTeam {
        id: TeamId::new(0),
        common_name: LocalizedString::default(),
        abbrev: fixture_team_abbrev(),
        score: Some(0),
        sog: Some(0),
        logo: String::new(),
        dark_logo: String::new(),
        place_name: LocalizedString::default(),
        place_name_with_preposition: LocalizedString::default(),
    }
}

fn fixture_game_clock() -> GameClock {
    GameClock {
        time_remaining: String::new(),
        seconds_remaining: 0,
        running: false,
        in_intermission: false,
    }
}

fn fixture_team_player_stats() -> TeamPlayerStats {
    TeamPlayerStats {
        forwards: Vec::new(),
        defense: Vec::new(),
        goalies: Vec::new(),
    }
}

fn fixture_story_team() -> StoryTeam {
    StoryTeam {
        id: TeamId::new(0),
        name: LocalizedString::default(),
        abbrev: fixture_team_abbrev(),
        place_name: LocalizedString::default(),
        score: Some(0),
        sog: Some(0),
        logo: String::new(),
    }
}

/// Returns a `Boxscore` with the minimum fields needed for `serde_json::to_string`.
pub fn boxscore() -> Boxscore {
    Boxscore {
        id: GameId::new(0),
        season: Season::new(FIXTURE_SEASON_START_YEAR),
        game_type: GameType::RegularSeason,
        limited_scoring: false,
        game_date: NaiveDate::default(),
        venue: LocalizedString::default(),
        venue_location: LocalizedString::default(),
        start_time_utc: DateTime::<Utc>::default(),
        eastern_utc_offset: fixture_utc_offset(),
        venue_utc_offset: fixture_utc_offset(),
        tv_broadcasts: Vec::new(),
        game_state: GameState::Final,
        game_schedule_state: GameScheduleState::Ok,
        period_descriptor: fixture_period_descriptor(),
        special_event: None,
        away_team: fixture_boxscore_team(),
        home_team: fixture_boxscore_team(),
        clock: Some(fixture_game_clock()),
        player_by_game_stats: PlayerByGameStats {
            away_team: fixture_team_player_stats(),
            home_team: fixture_team_player_stats(),
        },
    }
}

/// Returns a `PlayByPlay` with the minimum fields needed for `serde_json::to_string`.
pub fn play_by_play() -> PlayByPlay {
    PlayByPlay {
        id: GameId::new(0),
        season: Season::new(FIXTURE_SEASON_START_YEAR),
        game_type: GameType::RegularSeason,
        limited_scoring: false,
        game_date: NaiveDate::default(),
        venue: LocalizedString::default(),
        venue_location: LocalizedString::default(),
        start_time_utc: DateTime::<Utc>::default(),
        eastern_utc_offset: fixture_utc_offset(),
        venue_utc_offset: fixture_utc_offset(),
        tv_broadcasts: Vec::new(),
        game_state: GameState::Final,
        game_schedule_state: GameScheduleState::Ok,
        period_descriptor: fixture_period_descriptor(),
        special_event: None,
        away_team: fixture_boxscore_team(),
        home_team: fixture_boxscore_team(),
        shootout_in_use: false,
        ot_in_use: false,
        clock: fixture_game_clock(),
        display_period: 0,
        max_periods: None,
        game_outcome: None,
        plays: Vec::new(),
        roster_spots: Vec::new(),
        reg_periods: 0,
        summary: None,
    }
}

/// Returns a `GameStory` with the minimum fields needed for `serde_json::to_string`.
pub fn game_story() -> GameStory {
    GameStory {
        id: GameId::new(0),
        season: Season::new(FIXTURE_SEASON_START_YEAR),
        game_type: GameType::RegularSeason,
        limited_scoring: false,
        game_date: NaiveDate::default(),
        venue: LocalizedString::default(),
        venue_location: LocalizedString::default(),
        start_time_utc: DateTime::<Utc>::default(),
        eastern_utc_offset: fixture_utc_offset(),
        venue_utc_offset: fixture_utc_offset(),
        venue_timezone: String::new(),
        tv_broadcasts: Vec::new(),
        game_state: GameState::Final,
        game_schedule_state: GameScheduleState::Ok,
        away_team: fixture_story_team(),
        home_team: fixture_story_team(),
        shootout_in_use: false,
        max_periods: None,
        reg_periods: 0,
        ot_in_use: false,
        ties_in_use: false,
        summary: None,
    }
}

/// Returns a `ShiftChart`. It has no strict enum fields, so an empty `data`
/// vec is already valid; provided for API consistency with the other
/// fixtures.
pub fn shift_chart() -> ShiftChart {
    ShiftChart { data: Vec::new() }
}

/// Returns a `SeasonSeriesMatchup`. It has no top-level strict enum fields
/// (enums only appear in the nested `SeriesGame` entries), so an empty
/// series list is already valid.
pub fn season_series_matchup() -> SeasonSeriesMatchup {
    SeasonSeriesMatchup {
        season_series: Vec::new(),
        season_series_wins: SeriesWins {
            away_team_wins: 0,
            home_team_wins: 0,
        },
        game_info: SeriesGameInfo {
            referees: Vec::new(),
            linesmen: Vec::new(),
            away_team: TeamGameInfo {
                head_coach: LocalizedString::default(),
                scratches: Vec::new(),
            },
            home_team: TeamGameInfo {
                head_coach: LocalizedString::default(),
                scratches: Vec::new(),
            },
        },
    }
}

#[cfg(test)]
#[path = "fixtures_test.rs"]
mod tests;

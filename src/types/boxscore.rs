use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::date::Season;
use crate::ids::{GameId, PlayerId, TeamId};
use crate::team_abbrev::TeamAbbrev;

use super::common::LocalizedString;
use super::enums::{empty_string_as_none, GameScheduleState, GoalieDecision, PeriodType, Position};
use super::faceoffs::FaceoffTotals;
use super::game_state::GameState;
use super::game_type::GameType;

/// Boxscore response with detailed game and player statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Boxscore {
    pub id: GameId,
    pub season: Season,
    #[serde(rename = "gameType")]
    pub game_type: GameType,
    #[serde(rename = "limitedScoring")]
    pub limited_scoring: bool,
    #[serde(rename = "gameDate")]
    pub game_date: NaiveDate,
    pub venue: LocalizedString,
    #[serde(rename = "venueLocation")]
    pub venue_location: LocalizedString,
    #[serde(rename = "startTimeUTC")]
    pub start_time_utc: DateTime<Utc>,
    #[serde(rename = "easternUTCOffset")]
    #[serde(with = "crate::types::utc_offset")]
    pub eastern_utc_offset: FixedOffset,
    #[serde(rename = "venueUTCOffset")]
    #[serde(with = "crate::types::utc_offset")]
    pub venue_utc_offset: FixedOffset,
    #[serde(rename = "tvBroadcasts", default)]
    pub tv_broadcasts: Vec<TvBroadcast>,
    #[serde(rename = "gameState")]
    pub game_state: GameState,
    #[serde(rename = "gameScheduleState")]
    pub game_schedule_state: GameScheduleState,
    /// All defaults before puck drop, when the API omits it.
    #[serde(rename = "periodDescriptor", default)]
    pub period_descriptor: PeriodDescriptor,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "specialEvent")]
    pub special_event: Option<SpecialEvent>,
    #[serde(rename = "awayTeam")]
    pub away_team: BoxscoreTeam,
    #[serde(rename = "homeTeam")]
    pub home_team: BoxscoreTeam,
    /// `None` before puck drop, when the API omits it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clock: Option<GameClock>,
    /// Empty before puck drop, when the API omits it.
    #[serde(rename = "playerByGameStats", default)]
    pub player_by_game_stats: PlayerByGameStats,
}

/// TV broadcast information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TvBroadcast {
    pub id: i64,
    pub market: String,
    #[serde(rename = "countryCode")]
    pub country_code: String,
    pub network: String,
    #[serde(rename = "sequenceNumber")]
    pub sequence_number: i32,
}

/// Special event information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpecialEvent {
    #[serde(rename = "parentId")]
    pub parent_id: i64,
    pub name: LocalizedString,
    /// `None` for older special events (e.g. the 2008-09 and 2010-11 openers).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "lightLogoUrl")]
    pub light_logo_url: Option<LocalizedString>,
}

/// Period descriptor with game period information
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PeriodDescriptor {
    #[serde(default)]
    pub number: i32,
    /// `None` when the API returns `""` or omits the field entirely, which
    /// happens for unplayed games (e.g. future season-series entries) —
    /// see `empty_string_as_none`.
    #[serde(
        rename = "periodType",
        deserialize_with = "empty_string_as_none",
        default
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<PeriodType>,
    #[serde(rename = "maxRegulationPeriods", default)]
    pub max_regulation_periods: i32,
}

/// Team information in boxscore
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoxscoreTeam {
    pub id: TeamId,
    #[serde(rename = "commonName")]
    pub common_name: LocalizedString,
    pub abbrev: TeamAbbrev,
    /// `None` before puck drop, when the API omits it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i32>,
    /// `None` before puck drop, when the API omits it, and for early games
    /// without shot counts (e.g. 1925-26).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sog: Option<i32>,
    pub logo: String,
    #[serde(rename = "darkLogo")]
    pub dark_logo: String,
    #[serde(rename = "placeName")]
    pub place_name: LocalizedString,
    #[serde(rename = "placeNameWithPreposition")]
    pub place_name_with_preposition: LocalizedString,
}

/// Game clock information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameClock {
    #[serde(rename = "timeRemaining")]
    pub time_remaining: String,
    #[serde(rename = "secondsRemaining")]
    pub seconds_remaining: i32,
    pub running: bool,
    #[serde(rename = "inIntermission")]
    pub in_intermission: bool,
}

/// Player statistics organized by team
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PlayerByGameStats {
    #[serde(rename = "awayTeam")]
    pub away_team: TeamPlayerStats,
    #[serde(rename = "homeTeam")]
    pub home_team: TeamPlayerStats,
}

/// Team's player statistics grouped by position
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TeamPlayerStats {
    #[serde(default)]
    pub forwards: Vec<SkaterStats>,
    #[serde(default)]
    pub defense: Vec<SkaterStats>,
    #[serde(default)]
    pub goalies: Vec<GoalieStats>,
}

/// Aggregated team statistics for game comparison
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TeamGameStats {
    pub shots_on_goal: i32,
    /// `None` unless supplied with [`TeamGameStats::with_faceoffs`]: the
    /// boxscore has per-skater faceoff percentages but no faceoff counts.
    /// Count them with [`PlayByPlay::faceoff_totals`](super::PlayByPlay::faceoff_totals).
    pub faceoffs: Option<FaceoffTotals>,
    pub power_play_goals: i32,
    pub penalty_minutes: i32,
    pub hits: i32,
    pub blocked_shots: i32,
    pub giveaways: i32,
    pub takeaways: i32,
}

impl TeamGameStats {
    /// Calculate aggregated team statistics from individual player stats
    pub fn from_team_player_stats(stats: &TeamPlayerStats) -> Self {
        let mut team_stats = Self::default();

        Self::aggregate_skater_stats(&mut team_stats, stats);
        Self::aggregate_goalie_stats(&mut team_stats, stats);

        team_stats
    }

    fn aggregate_skater_stats(team_stats: &mut Self, stats: &TeamPlayerStats) {
        for skater in stats.forwards.iter().chain(stats.defense.iter()) {
            team_stats.shots_on_goal += skater.sog;
            team_stats.power_play_goals += skater.power_play_goals;
            team_stats.penalty_minutes += skater.pim;
            team_stats.hits += skater.hits;
            team_stats.blocked_shots += skater.blocked_shots;
            team_stats.giveaways += skater.giveaways;
            team_stats.takeaways += skater.takeaways;
        }
    }

    fn aggregate_goalie_stats(team_stats: &mut Self, stats: &TeamPlayerStats) {
        for goalie in &stats.goalies {
            if let Some(pim) = goalie.pim {
                team_stats.penalty_minutes += pim;
            }
        }
    }

    /// Attach faceoff totals counted elsewhere, typically from
    /// [`PlayByPlay::faceoff_totals`](super::PlayByPlay::faceoff_totals)
    #[must_use]
    pub fn with_faceoffs(self, faceoffs: FaceoffTotals) -> Self {
        Self {
            faceoffs: Some(faceoffs),
            ..self
        }
    }

    /// Faceoff winning percentage (0-100), or `None` when no faceoff totals
    /// were supplied or none were taken
    pub fn faceoff_percentage(&self) -> Option<f64> {
        self.faceoffs.as_ref().and_then(FaceoffTotals::percentage)
    }
}

/// Skater (forward/defense) statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkaterStats {
    #[serde(rename = "playerId")]
    pub player_id: PlayerId,
    #[serde(rename = "sweaterNumber")]
    pub sweater_number: i32,
    pub name: LocalizedString,
    /// `None` for historical data where the API returns an empty position code.
    #[serde(deserialize_with = "empty_string_as_none", default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    pub goals: i32,
    pub assists: i32,
    pub points: i32,
    #[serde(rename = "plusMinus")]
    pub plus_minus: i32,
    pub pim: i32,
    pub hits: i32,
    #[serde(rename = "powerPlayGoals")]
    pub power_play_goals: i32,
    pub sog: i32,
    /// `None` when the skater took no faceoffs: the API then omits the field.
    #[serde(rename = "faceoffWinningPctg", default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faceoff_winning_pctg: Option<f64>,
    /// `None` before 1997-98, when time on ice was not tracked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toi: Option<String>,
    #[serde(rename = "blockedShots")]
    pub blocked_shots: i32,
    pub shifts: i32,
    pub giveaways: i32,
    pub takeaways: i32,
}

/// Goalie statistics
///
/// Older games omit most of the stat line: a backup who did not play has
/// none of it (modern games send zeros), and 1920s starters have goals
/// against but no shots or saves, so those fields are `None` there.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GoalieStats {
    #[serde(rename = "playerId")]
    pub player_id: PlayerId,
    #[serde(rename = "sweaterNumber")]
    pub sweater_number: i32,
    pub name: LocalizedString,
    /// `None` for historical data where the API returns an empty position code.
    #[serde(deserialize_with = "empty_string_as_none", default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "evenStrengthShotsAgainst")]
    pub even_strength_shots_against: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "powerPlayShotsAgainst")]
    pub power_play_shots_against: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "shorthandedShotsAgainst")]
    pub shorthanded_shots_against: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "saveShotsAgainst")]
    pub save_shots_against: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "savePctg")]
    pub save_pctg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "evenStrengthGoalsAgainst")]
    pub even_strength_goals_against: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "powerPlayGoalsAgainst")]
    pub power_play_goals_against: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "shorthandedGoalsAgainst")]
    pub shorthanded_goals_against: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pim: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "goalsAgainst")]
    pub goals_against: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starter: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<GoalieDecision>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "shotsAgainst")]
    pub shots_against: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saves: Option<i32>,
}

#[cfg(test)]
#[path = "boxscore_test.rs"]
mod historical_tests;

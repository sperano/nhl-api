use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::ids::{GameId, TeamId};
use crate::team_abbrev::TeamAbbrev;

use super::common::LocalizedString;
use super::enums::GameScheduleState;
use super::game_state::GameState;
use super::game_type::GameType;

/// Schedule game information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduleGame {
    pub id: GameId,
    #[serde(rename = "gameType")]
    pub game_type: GameType,
    #[serde(rename = "gameDate", skip_serializing_if = "Option::is_none")]
    pub game_date: Option<NaiveDate>,
    #[serde(rename = "startTimeUTC")]
    pub start_time_utc: DateTime<Utc>,
    #[serde(rename = "awayTeam")]
    pub away_team: ScheduleTeam,
    #[serde(rename = "homeTeam")]
    pub home_team: ScheduleTeam,
    #[serde(rename = "gameState")]
    pub game_state: GameState,
    /// Whether the game is still on the schedule (`OK`) or was postponed,
    /// cancelled, etc. A cancelled game keeps `gameState: FUT`.
    #[serde(rename = "gameScheduleState")]
    pub game_schedule_state: GameScheduleState,
}

impl fmt::Display for ScheduleGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref date) = self.game_date {
            write!(
                f,
                "{} @ {} on {} [{}]",
                self.away_team.abbrev, self.home_team.abbrev, date, self.game_state
            )
        } else {
            write!(
                f,
                "{} @ {} [{}]",
                self.away_team.abbrev, self.home_team.abbrev, self.game_state
            )
        }
    }
}

/// Team information in schedule
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduleTeam {
    pub id: TeamId,
    pub abbrev: TeamAbbrev,
    #[serde(rename = "placeName")]
    pub place_name: Option<LocalizedString>,
    pub logo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<i32>,
}

/// Daily schedule response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailySchedule {
    #[serde(rename = "nextStartDate")]
    pub next_start_date: Option<NaiveDate>,
    #[serde(rename = "previousStartDate")]
    pub previous_start_date: Option<NaiveDate>,
    pub date: NaiveDate,
    #[serde(default)]
    pub games: Vec<ScheduleGame>,
    #[serde(rename = "numberOfGames", default)]
    pub number_of_games: usize,
}

/// Weekly schedule response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WeeklyScheduleResponse {
    /// `None` for the newest week on record.
    #[serde(
        rename = "nextStartDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub next_start_date: Option<NaiveDate>,
    /// `None` for the first week on record (December 1917).
    #[serde(
        rename = "previousStartDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub previous_start_date: Option<NaiveDate>,
    #[serde(rename = "gameWeek")]
    pub game_week: Vec<GameDay>,
}

/// A day of games
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameDay {
    pub date: NaiveDate,
    pub games: Vec<ScheduleGame>,
}

/// Team schedule response (monthly/weekly)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TeamScheduleResponse {
    pub games: Vec<ScheduleGame>,
}

/// Game scores for a day
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DailyScores {
    #[serde(rename = "prevDate")]
    pub prev_date: NaiveDate,
    #[serde(rename = "currentDate")]
    pub current_date: NaiveDate,
    #[serde(rename = "nextDate")]
    pub next_date: NaiveDate,
    #[serde(default)]
    pub games: Vec<GameScore>,
}

/// Individual game score
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameScore {
    pub id: GameId,
    #[serde(rename = "gameType")]
    pub game_type: GameType,
    #[serde(rename = "gameState")]
    pub game_state: GameState,
    /// See [`ScheduleGame::game_schedule_state`].
    #[serde(rename = "gameScheduleState")]
    pub game_schedule_state: GameScheduleState,
    #[serde(rename = "awayTeam")]
    pub away_team: ScheduleTeam,
    #[serde(rename = "homeTeam")]
    pub home_team: ScheduleTeam,
}

impl fmt::Display for GameScore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use std::borrow::Cow;

        let format_score = |score: Option<i32>| -> Cow<'static, str> {
            score.map_or(Cow::Borrowed("-"), |s| Cow::Owned(s.to_string()))
        };

        write!(
            f,
            "{} {} @ {} {} [{}]",
            self.away_team.abbrev,
            format_score(self.away_team.score),
            self.home_team.abbrev,
            format_score(self.home_team.score),
            self.game_state
        )
    }
}

#[cfg(test)]
#[path = "schedule_test.rs"]
mod tests;

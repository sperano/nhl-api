//! Edge goalie stats: `/edge/goalie-*` endpoints.
//!
//! See the module-level documentation in [`super`](crate::types::edge) for the
//! two design rules every type here obeys (deserialize-from-`{}` and
//! no-`Option`-on-plain-scalar-counts) and the field-naming gotchas.
//!
//! ## Gotcha A — `EdgeGoalieSavePctgDetail.savePctgDetails` is an object
//!
//! Unlike most `*Details` fields elsewhere in the Edge module (which are
//! arrays), [`EdgeGoalieSavePctgDetail::save_pctg_details`] is a single
//! nullable object ([`EdgeGoalieSavePctgStatDetail`]), matching Go's fixed
//! shape (commit `cfedbf1`) after an earlier version incorrectly typed it as
//! an array. Its two fields are independently nullable too, mirroring Go's
//! pointer fields exactly.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::common::{
    EdgeGoaliePlayer, EdgeLeaderShotLocation, EdgeOverlayTeam, EdgeSeasonAvailability,
};

/// Response from `edge/goalie-detail/{goalie}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieDetail {
    pub player: EdgeGoaliePlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub stats: EdgeGoalieStatsSummary,
    pub shot_location_summary: Vec<EdgeGoalieShotLocationSummary>,
    pub shot_location_details: Vec<EdgeGoalieShotLocationArea>,
}

/// Top-level goalie stat entries, embedded in [`EdgeGoalieDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieStatsSummary {
    pub goals_against_avg: EdgeGoalieStatEntry,
    pub games_above_900: EdgeGoalieStatEntry,
    pub goal_differential_per_60: EdgeGoalieStatEntry,
    pub goal_support_avg: EdgeGoalieStatEntry,
    pub point_pctg: EdgeGoalieStatEntry,
}

/// A single goalie stat with percentile and league average.
///
/// Unlike the shared [`super::common::EdgeCountPercentileStat`], the goalie
/// endpoints send `leagueAvg` as a plain number here, not a nested
/// `{value: ...}` object — keep this a distinct type rather than unifying.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieStatEntry {
    pub value: f64,
    pub percentile: f64,
    pub league_avg: f64,
}

/// A shot-location summary by location code, embedded in [`EdgeGoalieDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieShotLocationSummary {
    pub location_code: String,
    pub goals_against: i32,
    pub goals_against_percentile: f64,
    pub goals_against_league_avg: f64,
    pub saves: i32,
    pub saves_percentile: f64,
    pub saves_league_avg: f64,
    pub save_pctg: f64,
    pub save_pctg_percentile: f64,
    pub save_pctg_league_avg: f64,
}

/// A shot-location detail for a specific rink area, embedded in
/// [`EdgeGoalieDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieShotLocationArea {
    pub area: String,
    pub saves: i32,
    pub saves_percentile: f64,
    pub save_pctg: f64,
    pub save_pctg_percentile: f64,
}

/// Response from `edge/goalie-5v5-detail/{goalie}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalie5v5Detail {
    pub player: EdgeGoaliePlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub save_pctg_5v5_last10: Vec<EdgeGoalie5v5Entry>,
}

/// A per-game 5v5 save-percentage entry, embedded in [`EdgeGoalie5v5Detail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalie5v5Entry {
    pub game_date: String,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    pub save_pctg: f64,
}

/// Response from `edge/goalie-shot-location-detail/{goalie}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieShotLocationDetail {
    pub player: EdgeGoaliePlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub shot_location_details: Vec<EdgeGoalieShotLocationEntry>,
}

/// A per-area shot-location detail, embedded in
/// [`EdgeGoalieShotLocationDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieShotLocationEntry {
    pub area: String,
    pub saves: i32,
    pub save_pctg: f64,
}

/// Response from `edge/goalie-save-percentage-detail/{goalie}/{season}/{gameType}`.
///
/// Gotcha A: `save_pctg_details` is a single nullable object, not an array.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieSavePctgDetail {
    pub player: EdgeGoaliePlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub save_pctg_last10: Vec<EdgeGoalieSavePctgEntry>,
    /// Gotcha A: an object (`{gamesAbove900, pctgGamesAbove900}`), not an
    /// array — genuinely nullable, matching Go's `*EdgeGoalieSavePctgStatDetail`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_pctg_details: Option<EdgeGoalieSavePctgStatDetail>,
}

/// Aggregated save-percentage statistics (gotcha A). Both fields are
/// independently nullable, mirroring Go's pointer fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieSavePctgStatDetail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub games_above_900: Option<EdgeGoalieStatEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pctg_games_above_900: Option<EdgeGoalieStatEntry>,
}

/// A per-game save-percentage entry, embedded in [`EdgeGoalieSavePctgDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieSavePctgEntry {
    pub game_date: String,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    pub save_pctg: f64,
}

/// Shot totals by location code, used in [`EdgeGoalieComparison`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieComparisonShotSummary {
    pub location_code: String,
    pub shots_against: i32,
    pub goals_against: i32,
    pub saves: i32,
    pub save_pctg: f64,
}

/// Shot breakdown by rink area, used in [`EdgeGoalieComparison`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieComparisonShotDetail {
    pub area: String,
    pub shots_against: i32,
    pub goals_against: i32,
    pub saves: i32,
    pub save_pctg: f64,
}

/// Overall save-percentage details, used in [`EdgeGoalieComparison`].
///
/// Unlike [`EdgeGoalieSavePctgStatDetail`] (gotcha A), these fields are
/// plain scalars in Go (no pointer/`omitempty`) — only the parent field on
/// [`EdgeGoalieComparison`] is nullable.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieComparisonSavePctgDetails {
    pub games_above_900: i32,
    pub pctg_games_above_900: f64,
    pub point_pctg: f64,
    pub goals_against_avg: f64,
    pub save_pctg: f64,
}

/// 5v5 save-percentage details, used in [`EdgeGoalieComparison`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieComparisonSavePctg5v5Details {
    pub save_pctg: f64,
    pub save_pctg_close: f64,
    pub shots: i32,
    pub shots_per_60: f64,
}

/// A game entry in a goalie comparison's last-10 arrays.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieComparisonLast10Entry {
    pub game_date: String,
    pub save_pctg: f64,
    pub shots_against: i32,
    pub goals_against: i32,
}

/// Response from `edge/goalie-comparison/{goalie}/{season}/{gameType}`.
///
/// A rich composite for head-to-head display; each detail sub-object is
/// genuinely nullable (only populated when the comparison includes that
/// category).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieComparison {
    pub player: EdgeGoaliePlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub shot_location_summary: Vec<EdgeGoalieComparisonShotSummary>,
    pub shot_location_details: Vec<EdgeGoalieComparisonShotDetail>,
    pub save_pctg_5v5_last10: Vec<EdgeGoalieComparisonLast10Entry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_pctg_5v5_details: Option<EdgeGoalieComparisonSavePctg5v5Details>,
    pub save_pctg_last10: Vec<EdgeGoalieComparisonLast10Entry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_pctg_details: Option<EdgeGoalieComparisonSavePctgDetails>,
}

/// A single leader entry in [`EdgeGoalieLanding::leaders`].
///
/// Only the stat field(s) relevant to the entry's category key are populated;
/// the rest are `None`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieLeader {
    pub player: EdgeGoaliePlayer,
    /// Populated for the `gamesAbove900` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub games: Option<i32>,
    /// Populated for the `highDangerGoalsAgainst` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goals_against: Option<i32>,
    /// Populated for the `highDangerSavePctg` / `savePctg5v5` categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_pctg: Option<f64>,
    /// Populated for the `highDangerSaves` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saves: Option<i32>,
    pub shot_location_details: Vec<EdgeLeaderShotLocation>,
}

/// Response from `edge/goalie-landing/{season}/{gameType}` (no goalie id —
/// this is the league-wide leaderboard).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoalieLanding {
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    /// Keyed by leader category (e.g. `"gamesAbove900"`, `"highDangerSaves"`).
    pub leaders: HashMap<String, EdgeGoalieLeader>,
}

#[cfg(test)]
#[path = "goalie_test.rs"]
mod tests;

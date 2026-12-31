//! Shared building blocks for the NHL Edge stats endpoints.
//!
//! See the module-level documentation in [`super`](crate::types::edge) for the
//! two design rules every type here obeys (deserialize-from-`{}` and
//! no-`Option`-on-plain-scalar-counts) and the field-naming gotchas.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::types::{GameOutcome, LocalizedString, PeriodDescriptor};

/// A single value expressed in both imperial and metric units.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeMeasurement {
    pub imperial: f64,
    pub metric: f64,
}

/// An [`EdgeMeasurement`] carrying an optional "best-of" game-context overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeMeasurementWithOverlay {
    pub imperial: f64,
    pub metric: f64,
    /// Present only when the value corresponds to a specific tracked moment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<EdgeOverlay>,
}

/// A measurement with its league-relative percentile and league average.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgePercentileStat {
    pub imperial: f64,
    pub metric: f64,
    pub percentile: f64,
    pub league_avg: EdgeMeasurement,
}

/// An [`EdgePercentileStat`] carrying an optional game-context overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgePercentileStatWithOverlay {
    pub imperial: f64,
    pub metric: f64,
    pub percentile: f64,
    pub league_avg: EdgeMeasurement,
    /// Present only when the value corresponds to a specific tracked moment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<EdgeOverlay>,
}

/// League average for a count-based stat.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeCountLeagueAvg {
    pub value: f64,
}

/// A count-based stat with percentile and league average (skater / goalie).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeCountPercentileStat {
    pub value: i32,
    pub percentile: f64,
    pub league_avg: EdgeCountLeagueAvg,
}

/// A count-based stat with a league **rank** (1–32) instead of a percentile.
///
/// Team Edge stats are rank-based; skater/goalie stats are percentile-based.
/// These are intentionally **not** unified with [`EdgeCountPercentileStat`] —
/// `rank` and `percentile` are different league-relative measures.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeRankStat {
    pub value: i32,
    pub rank: i32,
    /// Genuinely nullable: the API omits it on some rank stats.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league_avg: Option<EdgeCountLeagueAvg>,
}

/// A measurement stat with a league **rank** and an optional overlay.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeRankStatWithOverlay {
    pub imperial: f64,
    pub metric: f64,
    pub rank: i32,
    pub league_avg: EdgeMeasurement,
    /// Present only when the value corresponds to a specific tracked moment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<EdgeOverlay>,
}

/// Game context for a "best-of" tracked stat (e.g. the game a top speed
/// occurred in).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeOverlay {
    pub player: EdgeOverlayPlayer,
    pub game_date: NaiveDate,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    /// Genuinely nullable: absent for in-progress or unplayed contexts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_outcome: Option<GameOutcome>,
    pub period_descriptor: PeriodDescriptor,
    pub time_in_period: String,
    pub game_type: i32,
}

/// Player identity embedded in an [`EdgeOverlay`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeOverlayPlayer {
    pub first_name: LocalizedString,
    pub last_name: LocalizedString,
}

/// Team identity embedded in an [`EdgeOverlay`] or per-game entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeOverlayTeam {
    pub abbrev: String,
    pub score: i32,
}

/// Which season / game-type combinations have Edge data available.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSeasonAvailability {
    pub id: i32,
    pub game_types: Vec<i32>,
}

/// Light / dark logo URLs for a team.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamLogo {
    pub light: String,
    pub dark: String,
}

/// Team metadata embedded throughout the Edge responses.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamInfo {
    pub id: i32,
    pub common_name: LocalizedString,
    pub place_name_with_preposition: LocalizedString,
    pub abbrev: String,
    pub team_logo: EdgeTeamLogo,
    pub slug: String,
    pub conference: String,
    pub division: String,
    pub wins: i32,
    pub losses: i32,
    pub ot_losses: i32,
    pub games_played: i32,
    pub points: i32,
}

/// Player metadata embedded in skater Edge responses.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterPlayer {
    pub id: i32,
    pub first_name: LocalizedString,
    pub last_name: LocalizedString,
    /// Genuinely nullable: the `*_landing` leaderboards omit it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<NaiveDate>,
    pub shoots_catches: String,
    pub sweater_number: i32,
    pub position: String,
    pub slug: String,
    pub headshot: String,
    pub goals: i32,
    pub assists: i32,
    pub points: i32,
    pub games_played: i32,
    pub team: EdgeTeamInfo,
}

/// Player metadata embedded in goalie Edge responses.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeGoaliePlayer {
    pub id: i32,
    pub first_name: LocalizedString,
    pub last_name: LocalizedString,
    /// Genuinely nullable: the `*_landing` leaderboards omit it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<NaiveDate>,
    pub shoots_catches: String,
    pub sweater_number: i32,
    pub slug: String,
    pub headshot: String,
    pub wins: i32,
    pub losses: i32,
    pub overtime_losses: i32,
    pub goals_against_avg: f64,
    pub save_pctg: f64,
    pub games_played: i32,
    pub team: EdgeTeamInfo,
}

// ===== Comparison family (shared across skater / goalie / team comparisons) =====

/// Shot-speed breakdown used in comparison endpoints.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonShotSpeedDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_shot_speed: Option<EdgeMeasurementWithOverlay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_shot_speed: Option<EdgeMeasurement>,
    pub shot_attempts_over_100: i32,
    pub shot_attempts_90_to_100: i32,
    pub shot_attempts_80_to_90: i32,
    pub shot_attempts_70_to_80: i32,
}

/// Skating-speed breakdown used in comparison endpoints.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonSkatingSpeedDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_skating_speed: Option<EdgeMeasurementWithOverlay>,
    pub bursts_over_22: i32,
    pub bursts_20_to_22: i32,
    pub bursts_18_to_20: i32,
}

/// Skating-distance breakdown used in comparison endpoints.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonSkatingDistanceDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_total: Option<EdgeMeasurement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_per_60: Option<EdgeMeasurement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_max_game: Option<EdgeMeasurementWithOverlay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_max_period: Option<EdgeMeasurementWithOverlay>,
}

/// Zone-time percentages used in comparison endpoints.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonZoneTimeDetails {
    pub offensive_zone_pctg: f64,
    pub offensive_zone_league_avg: f64,
    pub neutral_zone_pctg: f64,
    pub neutral_zone_league_avg: f64,
    pub defensive_zone_pctg: f64,
    pub defensive_zone_league_avg: f64,
}

/// Shot-location detail by rink area in comparison endpoints.
///
/// Gotcha C: comparison and leader payloads name the shots-on-goal field
/// `sog`, whereas the skater/goalie *detail* payloads name the same concept
/// `shots`. These are intentionally not unified.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonShotLocationDetail {
    pub area: String,
    pub sog: i32,
    pub goals: i32,
    pub shooting_pctg: f64,
}

/// Shot totals by location code in comparison endpoints (`sog`, see gotcha C).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonShotLocationTotal {
    pub location_code: String,
    pub sog: i32,
    pub goals: i32,
    pub shooting_pctg: f64,
}

/// A per-game distance entry in a comparison's last-10 array.
///
/// Gotcha C: the skater shape uses the `distanceSkated` key while the team
/// shape uses `distance`, and only the team shape carries `homeTeam` /
/// `awayTeam`. All four are `Option` so a single struct deserializes both.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonDistanceLast10Entry {
    pub game_center_link: String,
    pub game_date: NaiveDate,
    pub player_on_home_team: bool,
    /// Skater shape (`distanceSkated`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_skated: Option<EdgeMeasurement>,
    pub toi: f64,
    /// Team shape only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_team: Option<EdgeOverlayTeam>,
    /// Team shape only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub away_team: Option<EdgeOverlayTeam>,
    /// Team shape (`distance`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<EdgeMeasurement>,
}

/// Zone-start percentages used in comparison endpoints.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeComparisonZoneStarts {
    pub offensive_zone_starts: f64,
    pub neutral_zone_starts: f64,
    pub defensive_zone_starts: f64,
}

/// Shot-location detail inside a landing/leader response.
///
/// Skater leaders populate `sog` / `sogPercentile`; goalie leaders populate
/// `savePctg` / `savePctgPercentile`. Every stat field is nullable — only the
/// pair relevant to the leader category is present.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeLeaderShotLocation {
    pub area: String,
    /// Skater: shots on goal (gotcha C — leader payloads use `sog`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sog: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sog_percentile: Option<f64>,
    /// Goalie: save percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_pctg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_pctg_percentile: Option<f64>,
}

#[cfg(test)]
#[path = "common_test.rs"]
mod tests;

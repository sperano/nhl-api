//! Edge team stats: `/edge/team-*` endpoints.
//!
//! See the module-level documentation in [`super`](crate::types::edge) for the
//! two design rules every type here obeys (deserialize-from-`{}` and
//! no-`Option`-on-plain-scalar-counts) and the field-naming gotchas.
//!
//! Team Edge stats are **rank**-based (1-32), not percentile-based like the
//! skater/goalie endpoints — see [`super::common::EdgeRankStat`] /
//! [`super::common::EdgeRankStatWithOverlay`], which are deliberately not
//! unified with the percentile-based stats.
//!
//! ## Gotcha B — `EdgeTeamZoneTimeDetails` is distinct from the embedded summary
//!
//! [`EdgeTeamZoneTimeDetails`] is the response from the standalone
//! `edge/team-zone-time-details` endpoint. It is **not** the same shape as
//! [`EdgeTeamZoneTime`] (the zone-time summary embedded in [`EdgeTeamDetail`]):
//! it breaks zone time down by strength code (`all`/`es`/`pp`/`pk`) and adds a
//! `shotDifferential` object. `shotDifferential` is a single object
//! (`{shotAttemptDifferential, shotAttemptDifferentialRank, sogDifferential,
//! sogDifferentialRank}` — the SOG pair's JSON key is `sogDifferential`, not a
//! `shotAttemptDifferential`-style name), matching Go's fixed shape (commit
//! `f3ada28`) after an earlier version incorrectly modeled it as a
//! per-strength-code array. The parent's `team` and `seasonsWithEdgeStats` are
//! genuinely nullable here — unlike every other top-level Edge response type —
//! and [`EdgeTeamZoneTimeByStrength`]'s three league-average fields are
//! nullable too (same commit added `omitempty` after finding the API omits
//! them for some strength codes).

use chrono::NaiveDate;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::common::{
    EdgeComparisonDistanceLast10Entry, EdgeComparisonShotLocationDetail,
    EdgeComparisonShotLocationTotal, EdgeComparisonShotSpeedDetails,
    EdgeComparisonSkatingDistanceDetails, EdgeComparisonSkatingSpeedDetails,
    EdgeComparisonZoneTimeDetails, EdgeLeaderShotLocation, EdgeMeasurement, EdgeOverlayPlayer,
    EdgeOverlayTeam, EdgeRankStat, EdgeRankStatWithOverlay, EdgeSeasonAvailability, EdgeTeamInfo,
};

/// Response from `edge/team-detail/{team}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamDetail {
    pub team: EdgeTeamInfo,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub shot_speed: EdgeTeamShotSpeed,
    pub skating_speed: EdgeTeamSkatingSpeed,
    pub distance_skated: EdgeTeamDistance,
    pub sog_summary: Vec<EdgeTeamSogSummary>,
    pub sog_details: Vec<EdgeTeamSogAreaDetail>,
    pub zone_time_details: EdgeTeamZoneTime,
}

/// Team shot-speed stats, embedded in [`EdgeTeamDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamShotSpeed {
    pub shot_attempts_over_90: EdgeRankStat,
    pub top_shot_speed: EdgeRankStatWithOverlay,
}

/// Team skating-speed stats, embedded in [`EdgeTeamDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamSkatingSpeed {
    pub bursts_over_22: EdgeRankStat,
    pub bursts_over_20: EdgeRankStat,
    pub speed_max: EdgeRankStatWithOverlay,
}

/// Team distance-skated stats, embedded in [`EdgeTeamDetail`].
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamDistance {
    pub total: EdgeRankStat,
}

/// Team shot-on-goal summary for a rink area, embedded in [`EdgeTeamDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamSogSummary {
    pub location_code: String,
    pub shots: i32,
    pub shots_rank: i32,
    pub shots_league_avg: f64,
    pub goals: i32,
    pub goals_rank: i32,
    pub goals_league_avg: f64,
    pub shooting_pctg: f64,
    pub shooting_pctg_rank: i32,
    pub shooting_pctg_league_avg: f64,
}

/// Team shot-on-goal detail for a specific rink area, embedded in
/// [`EdgeTeamDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamSogAreaDetail {
    pub area: String,
    pub shots: i32,
    pub shots_rank: i32,
}

/// Team zone-time percentages and ranks, embedded in [`EdgeTeamDetail`].
///
/// Distinct from [`EdgeTeamZoneTimeByStrength`] (used by the standalone
/// `edge/team-zone-time-details` endpoint, see [`EdgeTeamZoneTimeDetails`]) —
/// this is a single all-strengths summary, not broken down by strength code.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamZoneTime {
    pub offensive_zone_pctg: f64,
    pub offensive_zone_rank: i32,
    pub offensive_zone_league_avg: f64,
    pub offensive_zone_ev_pctg: f64,
    pub offensive_zone_ev_rank: i32,
    pub neutral_zone_pctg: f64,
    pub neutral_zone_rank: i32,
    pub neutral_zone_league_avg: f64,
    pub defensive_zone_pctg: f64,
    pub defensive_zone_rank: i32,
    pub defensive_zone_league_avg: f64,
}

/// Response from `edge/team-skating-speed-detail/{team}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamSpeedDetail {
    pub team: EdgeTeamInfo,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub top_skating_speeds: Vec<EdgeTeamSpeedEntry>,
}

/// A per-player skating-speed entry within a team, embedded in
/// [`EdgeTeamSpeedDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamSpeedEntry {
    pub player: EdgeOverlayPlayer,
    pub speed: EdgeMeasurement,
}

/// Response from `edge/team-skating-distance-detail/{team}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamDistanceDetail {
    pub team: EdgeTeamInfo,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub skating_distance_last10: Vec<EdgeTeamDistanceEntry>,
}

/// A per-game team distance entry, embedded in [`EdgeTeamDistanceDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamDistanceEntry {
    pub game_date: NaiveDate,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    pub distance: EdgeMeasurement,
}

/// Response from `edge/team-shot-speed-detail/{team}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamShotSpeedDetail {
    pub team: EdgeTeamInfo,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub hardest_shots: Vec<EdgeTeamShotSpeedEntry>,
}

/// A per-player shot-speed entry within a team, embedded in
/// [`EdgeTeamShotSpeedDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamShotSpeedEntry {
    pub player: EdgeOverlayPlayer,
    pub speed: EdgeMeasurement,
}

/// Response from `edge/team-shot-location-detail/{team}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamShotLocationDetail {
    pub team: EdgeTeamInfo,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub shot_location_details: Vec<EdgeTeamShotLocationEntry>,
}

/// A shot-location breakdown for a rink area, embedded in
/// [`EdgeTeamShotLocationDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamShotLocationEntry {
    pub area: String,
    pub shots: i32,
    pub goals: i32,
}

/// Response from `edge/team-zone-time-details/{team}/{season}/{gameType}`.
///
/// Gotcha B: distinct from [`EdgeTeamZoneTime`] (the summary embedded in
/// [`EdgeTeamDetail`]) — this breaks zone time down by strength code and adds
/// a shot-differential object. `team` and `seasons_with_edge_stats` are
/// genuinely nullable here, unlike every other top-level Edge response type.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamZoneTimeDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<EdgeTeamInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seasons_with_edge_stats: Option<Vec<EdgeSeasonAvailability>>,
    pub zone_time_details: Vec<EdgeTeamZoneTimeByStrength>,
    /// Gotcha B: a single object (`{shotAttemptDifferential,
    /// shotAttemptDifferentialRank, sogDifferential, sogDifferentialRank}`),
    /// not a per-strength-code array — genuinely nullable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_differential: Option<EdgeTeamShotDifferential>,
}

/// Zone time broken down by strength code (`all`/`es`/`pp`/`pk`), embedded in
/// [`EdgeTeamZoneTimeDetails`].
///
/// The three league-average fields are genuinely nullable: the API omits them
/// for some strength codes (Go commit `f3ada28`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamZoneTimeByStrength {
    pub strength_code: String,
    pub offensive_zone_pctg: f64,
    pub offensive_zone_rank: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offensive_zone_league_avg: Option<f64>,
    pub neutral_zone_pctg: f64,
    pub neutral_zone_rank: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neutral_zone_league_avg: Option<f64>,
    pub defensive_zone_pctg: f64,
    pub defensive_zone_rank: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defensive_zone_league_avg: Option<f64>,
}

/// Aggregated shot-differential stats (gotcha B). Shared between
/// [`EdgeTeamZoneTimeDetails`] and [`EdgeTeamComparison`].
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamShotDifferential {
    pub shot_attempt_differential: f64,
    pub shot_attempt_differential_rank: i32,
    pub sog_differential: f64,
    pub sog_differential_rank: i32,
}

/// Response from `edge/team-comparison/{team}/{season}/{gameType}`.
///
/// A rich composite for head-to-head display; each detail sub-object is
/// genuinely nullable (only populated when the comparison includes that
/// category). Reuses the shared `EdgeComparison*` family from the `edge::common`
/// module — team comparisons have no `zoneStarts` field (unlike
/// [`crate::EdgeSkaterComparison`]).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamComparison {
    pub team: EdgeTeamInfo,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_speed_details: Option<EdgeComparisonShotSpeedDetails>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skating_speed_details: Option<EdgeComparisonSkatingSpeedDetails>,
    pub skating_distance_last10: Vec<EdgeComparisonDistanceLast10Entry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skating_distance_details: Option<EdgeComparisonSkatingDistanceDetails>,
    pub shot_location_details: Vec<EdgeComparisonShotLocationDetail>,
    pub shot_location_totals: Vec<EdgeComparisonShotLocationTotal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_time_details: Option<EdgeComparisonZoneTimeDetails>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_differential: Option<EdgeTeamShotDifferential>,
}

/// A single leader entry in [`EdgeTeamLanding::leaders`].
///
/// Only the stat field(s) relevant to the entry's category key are populated;
/// the rest are `None`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamLeader {
    pub team: EdgeTeamInfo,
    /// Populated for the `burstsOver22` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bursts: Option<i32>,
    /// Populated for the `shotAttemptsOver90` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts: Option<i32>,
    /// Populated for the `distancePer60` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_skated: Option<EdgeMeasurement>,
    /// Populated for the `highDangerSog` category (gotcha C: leader payloads
    /// use `sog`, not `shots`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sog: Option<i32>,
    pub shot_location_details: Vec<EdgeLeaderShotLocation>,
    /// Populated for the `offensiveZoneTime` / `defensiveZoneTime` /
    /// `neutralZoneTime` categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_time: Option<f64>,
}

/// Response from `edge/team-landing/{season}/{gameType}` (no team id — this
/// is the league-wide leaderboard).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeTeamLanding {
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    /// Keyed by leader category (e.g. `"burstsOver22"`, `"highDangerSog"`).
    pub leaders: HashMap<String, EdgeTeamLeader>,
}

#[cfg(test)]
#[path = "team_test.rs"]
mod tests;

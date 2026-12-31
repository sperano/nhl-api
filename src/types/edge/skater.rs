//! Edge skater stats: `/edge/skater-*` endpoints.
//!
//! See the module-level documentation in [`super`](crate::types::edge) for the
//! two design rules every type here obeys (deserialize-from-`{}` and
//! no-`Option`-on-plain-scalar-counts) and the field-naming gotchas (in
//! particular gotcha C — detail payloads use `shots`, comparison/leader
//! payloads use `sog`).

use chrono::NaiveDate;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::common::{
    EdgeComparisonDistanceLast10Entry, EdgeComparisonShotLocationDetail,
    EdgeComparisonShotLocationTotal, EdgeComparisonShotSpeedDetails,
    EdgeComparisonSkatingDistanceDetails, EdgeComparisonSkatingSpeedDetails,
    EdgeComparisonZoneStarts, EdgeComparisonZoneTimeDetails, EdgeCountPercentileStat,
    EdgeLeaderShotLocation, EdgeMeasurement, EdgeOverlay, EdgeOverlayTeam, EdgePercentileStat,
    EdgePercentileStatWithOverlay, EdgeSeasonAvailability, EdgeSkaterPlayer,
};

/// Response from `edge/skater-detail/{player}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterDetail {
    pub player: EdgeSkaterPlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub top_shot_speed: EdgePercentileStatWithOverlay,
    pub skating_speed: EdgeSkaterSpeed,
    pub total_distance_skated: EdgePercentileStat,
    pub distance_max_game: EdgePercentileStatWithOverlay,
    pub sog_summary: Vec<EdgeSkaterSogSummary>,
    pub sog_details: Vec<EdgeSogAreaDetail>,
    pub zone_time_details: EdgeSkaterZoneTimeSummary,
}

/// Skating-speed stats with burst counts, embedded in [`EdgeSkaterDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterSpeed {
    pub speed_max: EdgePercentileStatWithOverlay,
    pub bursts_over_20: EdgeCountPercentileStat,
}

/// Shot-on-goal summary for a rink area, embedded in [`EdgeSkaterDetail`].
///
/// Gotcha C: this is a *detail* payload, so shots-on-goal is keyed `shots`
/// (comparison/leader payloads use `sog` for the same concept).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterSogSummary {
    pub location_code: String,
    pub shots: i32,
    pub shots_percentile: f64,
    pub shots_league_avg: f64,
    pub goals: i32,
    pub goals_percentile: f64,
    pub goals_league_avg: f64,
    pub shooting_pctg: f64,
    pub shooting_pctg_percentile: f64,
    pub shooting_pctg_league_avg: f64,
}

/// Shot-on-goal detail for a specific rink area, embedded in [`EdgeSkaterDetail`].
///
/// Gotcha C: detail payload, keyed `shots` (see [`EdgeSkaterSogSummary`]).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSogAreaDetail {
    pub area: String,
    pub shots: i32,
    pub shooting_pctg: f64,
    pub shots_percentile: f64,
}

/// Zone-time percentages and percentiles, embedded in [`EdgeSkaterDetail`].
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterZoneTimeSummary {
    pub offensive_zone_pctg: f64,
    pub offensive_zone_percentile: f64,
    pub offensive_zone_league_avg: f64,
    pub offensive_zone_ev_pctg: f64,
    pub offensive_zone_ev_percentile: f64,
    pub offensive_zone_ev_league_avg: f64,
    pub neutral_zone_pctg: f64,
    pub neutral_zone_percentile: f64,
    pub neutral_zone_league_avg: f64,
    pub defensive_zone_pctg: f64,
    pub defensive_zone_percentile: f64,
    pub defensive_zone_league_avg: f64,
}

/// Response from `edge/skater-skating-speed-detail/{player}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterSpeedDetail {
    pub player: EdgeSkaterPlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub top_skating_speeds: Vec<EdgeSpeedEntry>,
}

/// A per-game skating-speed entry, embedded in [`EdgeSkaterSpeedDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSpeedEntry {
    pub game_date: NaiveDate,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    pub speed: EdgeMeasurement,
}

/// Response from `edge/skater-skating-distance-detail/{player}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterDistanceDetail {
    pub player: EdgeSkaterPlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub skating_distance_last10: Vec<EdgeDistanceEntry>,
}

/// A per-game distance-skated entry, embedded in [`EdgeSkaterDistanceDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeDistanceEntry {
    pub game_date: NaiveDate,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    pub distance: EdgeMeasurement,
}

/// Response from `edge/skater-shot-speed-detail/{player}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterShotSpeedDetail {
    pub player: EdgeSkaterPlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub hardest_shots: Vec<EdgeShotSpeedEntry>,
}

/// A per-game shot-speed entry, embedded in [`EdgeSkaterShotSpeedDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeShotSpeedEntry {
    pub game_date: NaiveDate,
    pub away_team: EdgeOverlayTeam,
    pub home_team: EdgeOverlayTeam,
    pub speed: EdgeMeasurement,
}

/// Response from `edge/skater-shot-location-detail/{player}/{season}/{gameType}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterShotLocationDetail {
    pub player: EdgeSkaterPlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub shot_location_details: Vec<EdgeShotLocationEntry>,
}

/// A shot-location breakdown for a rink area, embedded in
/// [`EdgeSkaterShotLocationDetail`].
///
/// Gotcha C: detail payload, keyed `shots` (see [`EdgeSkaterSogSummary`]).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeShotLocationEntry {
    pub area: String,
    pub shots: i32,
    pub goals: i32,
    pub shooting_pctg: f64,
}

/// Response from `edge/skater-zone-time/{player}/{season}/{gameType}` (note:
/// no `-details` suffix on the path, unlike the client method name suggests).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterZoneTimeDetail {
    pub player: EdgeSkaterPlayer,
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    pub zone_time_details: Vec<EdgeZoneTimeEntry>,
}

/// A zone-time breakdown by strength code, embedded in
/// [`EdgeSkaterZoneTimeDetail`].
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeZoneTimeEntry {
    pub strength_code: String,
    pub offensive_zone_pctg: f64,
    pub neutral_zone_pctg: f64,
    pub defensive_zone_pctg: f64,
}

/// Response from `edge/skater-comparison/{player}/{season}/{gameType}`.
///
/// A rich composite for head-to-head display; each detail sub-object is
/// genuinely nullable (only populated when the comparison includes that
/// category).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterComparison {
    pub player: EdgeSkaterPlayer,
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
    pub zone_starts: Option<EdgeComparisonZoneStarts>,
}

/// A single leader entry in [`EdgeSkaterLanding::leaders`].
///
/// Only the stat field(s) relevant to the entry's category key are populated;
/// the rest are `None`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterLeader {
    pub player: EdgeSkaterPlayer,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<EdgeOverlay>,
    /// Populated for the `hardestShot` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shot_speed: Option<EdgeMeasurement>,
    /// Populated for the `maxSkatingSpeed` category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skating_speed: Option<EdgeMeasurement>,
    /// Populated for the `totalDistanceSkated` / `distanceMaxGame` categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_skated: Option<EdgeMeasurement>,
    /// Populated for the `highDangerSog` category (gotcha C: leader payloads
    /// use `sog`, not `shots`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sog: Option<i32>,
    pub shot_location_details: Vec<EdgeLeaderShotLocation>,
    /// Populated for the `offensiveZoneTime` / `defensiveZoneTime` categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_time: Option<f64>,
}

/// Response from `edge/skater-landing/{season}/{gameType}` (no player id —
/// this is the league-wide leaderboard).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct EdgeSkaterLanding {
    pub seasons_with_edge_stats: Vec<EdgeSeasonAvailability>,
    /// Keyed by leader category (e.g. `"hardestShot"`, `"maxSkatingSpeed"`).
    pub leaders: HashMap<String, EdgeSkaterLeader>,
}

#[cfg(test)]
#[path = "skater_test.rs"]
mod tests;

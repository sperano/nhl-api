//! Async client for the NHL's public APIs: the web API (schedules, standings,
//! game center, players, teams, playoffs and Edge tracking stats), the
//! `stats/rest` reports and player search. Responses deserialize into typed
//! structs; game, player, team and franchise ids and seasons have their own
//! types, and report queries are built with [`StatsQuery`].
//!
//! # Main entry points
//!
//! - [`Client`]: one async method per endpoint
//! - [`ClientConfig`]: timeout, TLS, redirects, user agent or your own `reqwest::Client`
//! - [`GameDate`]: a specific date, or "now"
//! - [`Season`]: an NHL season such as 2023-2024
//! - [`StatsQuery`]: filters, sort order and paging for `stats/rest` reports
//! - [`NHLApiError`]: the error type of every request
//!
//! # Example
//!
//! ```no_run
//! use nhl_api::Client;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), nhl_api::NHLApiError> {
//! let client = Client::new()?;
//! let schedule = client.daily_schedule(None).await?;
//! println!("{}: {} games", schedule.date, schedule.number_of_games);
//! # Ok(())
//! # }
//! ```
//!
//! # Features
//!
//! - `fixtures` (off by default): the `fixtures` module, with minimum-valid
//!   response objects for your own tests.

mod client;
mod config;
mod date;
mod error;
#[cfg(feature = "fixtures")]
pub mod fixtures;
mod http_client;
mod ids;
mod stats_query;
mod team_abbrev;
#[cfg(test)]
mod test_support;
mod types;

// Client
pub use client::Client;

// Config
pub use config::{ClientConfig, DEFAULT_USER_AGENT};

// Date and Season
pub use date::{GameDate, Season, SeasonError};

// Error types
pub use error::NHLApiError;

// IDs
pub use ids::{FranchiseId, GameId, PlayerId, TeamId};

// Stats query builder
pub use stats_query::{
    CayenneExpr, CayenneField, CayenneValue, CompareOp, SortDirection, SortKey, StatsQuery,
    StatsQueryError,
};

// Team abbreviation
pub use team_abbrev::{TeamAbbrev, TeamAbbrevError};

// Common types
pub use types::{
    Conference, Division, Franchise, FranchisesResponse, LocalizedString, Roster, RosterPlayer,
    Team,
};

// Boxscore types
pub use types::{
    Boxscore, BoxscoreTeam, GameClock, GoalieStats, PeriodDescriptor, PlayerByGameStats,
    SkaterStats, SpecialEvent, TeamGameStats, TeamPlayerStats, TvBroadcast,
};

// Faceoff totals (counted from play-by-play)
pub use types::{FaceoffTotals, GameFaceoffs};

// Club stats types
pub use types::{ClubGoalieStats, ClubSkaterStats, ClubStats, SeasonGameTypes};

// Game center types
pub use types::{
    AssistSummary, GameMatchup, GameOfficial, GameOutcome, GameSituation, GameStory, GameSummary,
    GoalSummary, MatchupTeam, PenaltyPlayer, PenaltySummary, PeriodPenalties, PeriodScoring,
    PlayByPlay, PlayEvent, PlayEventDetails, PlayEventType, RosterSpot, ScratchedPlayer,
    SeasonSeriesMatchup, SeriesGame, SeriesGameInfo, SeriesTeam, SeriesWins, ShiftChart,
    ShiftEntry, ShootoutAttempt, StoryTeam, TeamGameInfo, ThreeStar,
};

// Game state types
pub use types::GameState;

// Game type
pub use types::GameType;

// Enum types
pub use types::{
    DefendingSide, GameScheduleState, GoalieDecision, Handedness, HomeRoad, PeriodType, Position,
    UnknownEnumValue, ZoneCode,
};

// Player types
pub use types::{
    Award, AwardSeason, CareerTotals, DraftDetails, FeaturedStats, GameLog, GoalieGameLog,
    PlayerGameLog, PlayerLanding, PlayerSearchResult, PlayerStats, SeasonTotal, SkaterGameLog,
};

// Playoff types
pub use types::{
    BracketSeries, BracketTeam, CarouselRound, CarouselSeed, CarouselSeries, PlayoffBracket,
    PlayoffConference, PlayoffGameTeam, PlayoffSeriesCarousel, PlayoffSeriesGame,
    PlayoffSeriesSchedule, PlayoffSeriesTeam, SeriesGameStatus,
};

// Schedule types
pub use types::{
    CalendarTeam, DailySchedule, DailyScores, GameDay, GameScore, ScheduleCalendar, ScheduleGame,
    ScheduleTeam, TeamMonthScheduleResponse, TeamScheduleResponse, WeeklyScheduleResponse,
};

// Standings types
pub use types::{SeasonInfo, SeasonsResponse, Standing, StandingsResponse};

// Stats REST types (glossary, countries, seasons, drafts, report config)
pub use types::{
    Country, DraftRounds, GlossaryEntry, ReportColumns, ReportConfig, SeasonRules, StatsConfig,
    StatsPage,
};

// Stats REST summary rows
pub use types::{GoalieSummary, SkaterSummary, TeamSummary};

// Edge stats shared types
pub use types::{
    EdgeComparisonDistanceLast10Entry, EdgeComparisonShotLocationDetail,
    EdgeComparisonShotLocationTotal, EdgeComparisonShotSpeedDetails,
    EdgeComparisonSkatingDistanceDetails, EdgeComparisonSkatingSpeedDetails,
    EdgeComparisonZoneStarts, EdgeComparisonZoneTimeDetails, EdgeCountLeagueAvg,
    EdgeCountPercentileStat, EdgeGoaliePlayer, EdgeLeaderShotLocation, EdgeMeasurement,
    EdgeMeasurementWithOverlay, EdgeOverlay, EdgeOverlayPlayer, EdgeOverlayTeam,
    EdgePercentileStat, EdgePercentileStatWithOverlay, EdgeRankStat, EdgeRankStatWithOverlay,
    EdgeSeasonAvailability, EdgeSkaterPlayer, EdgeTeamInfo, EdgeTeamLogo,
};

// Edge skater types
pub use types::{
    EdgeDistanceEntry, EdgeShotLocationEntry, EdgeShotSpeedEntry, EdgeSkaterComparison,
    EdgeSkaterDetail, EdgeSkaterDistanceDetail, EdgeSkaterLanding, EdgeSkaterLeader,
    EdgeSkaterShotLocationDetail, EdgeSkaterShotSpeedDetail, EdgeSkaterSogSummary, EdgeSkaterSpeed,
    EdgeSkaterSpeedDetail, EdgeSkaterZoneTimeDetail, EdgeSkaterZoneTimeSummary, EdgeSogAreaDetail,
    EdgeSpeedEntry, EdgeZoneTimeEntry,
};

// Edge goalie types
pub use types::{
    EdgeGoalie5v5Detail, EdgeGoalie5v5Entry, EdgeGoalieComparison, EdgeGoalieComparisonLast10Entry,
    EdgeGoalieComparisonSavePctg5v5Details, EdgeGoalieComparisonSavePctgDetails,
    EdgeGoalieComparisonShotDetail, EdgeGoalieComparisonShotSummary, EdgeGoalieDetail,
    EdgeGoalieLanding, EdgeGoalieLeader, EdgeGoalieSavePctgDetail, EdgeGoalieSavePctgEntry,
    EdgeGoalieSavePctgStatDetail, EdgeGoalieShotLocationArea, EdgeGoalieShotLocationDetail,
    EdgeGoalieShotLocationEntry, EdgeGoalieShotLocationSummary, EdgeGoalieStatEntry,
    EdgeGoalieStatsSummary,
};

// Edge team types
pub use types::{
    EdgeTeamComparison, EdgeTeamDetail, EdgeTeamDistance, EdgeTeamDistanceDetail,
    EdgeTeamDistanceEntry, EdgeTeamLanding, EdgeTeamLeader, EdgeTeamShotDifferential,
    EdgeTeamShotLocationDetail, EdgeTeamShotLocationEntry, EdgeTeamShotSpeed,
    EdgeTeamShotSpeedDetail, EdgeTeamShotSpeedEntry, EdgeTeamSkatingSpeed, EdgeTeamSogAreaDetail,
    EdgeTeamSogSummary, EdgeTeamSpeedDetail, EdgeTeamSpeedEntry, EdgeTeamZoneTime,
    EdgeTeamZoneTimeByStrength, EdgeTeamZoneTimeDetails,
};

//! Game/play-related enums for NHL API types
//!
//! This module contains enums related to game state and play events.

use super::macros::nhl_string_enum;

// =============================================================================
// PeriodType
// =============================================================================

nhl_string_enum! {
    error_name = "period type",
    display = code,
    /// NHL period type
    #[non_exhaustive]
    pub enum PeriodType {
        /// Regulation period
        Regulation = "REG", name = "Regulation";
        /// Overtime period
        Overtime = "OT", name = "Overtime";
        /// Shootout
        Shootout = "SO", name = "Shootout";
    }
}

impl PeriodType {
    /// Returns true if this is overtime (includes shootout)
    pub const fn is_overtime(&self) -> bool {
        matches!(self, PeriodType::Overtime | PeriodType::Shootout)
    }
}

// =============================================================================
// HomeRoad
// =============================================================================

nhl_string_enum! {
    error_name = "home/road value",
    display = code,
    /// Home or road game indicator
    pub enum HomeRoad {
        /// Home game
        Home = "H", name = "Home";
        /// Road (away) game
        Road = "R", name = "Road";
    }
}

// =============================================================================
// ZoneCode
// =============================================================================

nhl_string_enum! {
    error_name = "zone code",
    display = code,
    /// Ice zone where play event occurred
    pub enum ZoneCode {
        /// Offensive zone
        Offensive = "O", name = "Offensive";
        /// Defensive zone
        Defensive = "D", name = "Defensive";
        /// Neutral zone
        Neutral = "N", name = "Neutral";
    }
}

// =============================================================================
// DefendingSide
// =============================================================================

nhl_string_enum! {
    error_name = "defending side",
    display = code,
    /// Which side of the ice the home team is defending
    pub enum DefendingSide {
        /// Defending left side
        Left = "left", name = "left", aliases = ["LEFT", "Left"];
        /// Defending right side
        Right = "right", name = "right", aliases = ["RIGHT", "Right"];
    }
}

// =============================================================================
// GameScheduleState
// =============================================================================

nhl_string_enum! {
    error_name = "game schedule state",
    display = code,
    /// Game schedule state (OK, postponed, etc.)
    #[non_exhaustive]
    pub enum GameScheduleState {
        /// Game is scheduled as planned
        Ok = "OK", name = "OK";
        /// Game will not be played (historical/administrative games)
        DontPlay = "DONT_PLAY", name = "Don't Play";
        /// Game is postponed
        Postponed = "PPD", name = "Postponed";
        /// Game is suspended
        Suspended = "SUSP", name = "Suspended";
        /// Game time is to be determined
        Tbd = "TBD", name = "TBD";
        /// Game has been completed
        Completed = "COMPLETED", name = "Completed";
        /// Game is cancelled
        Cancelled = "CNCL", name = "Cancelled";
    }
}

impl GameScheduleState {
    /// Returns true if the game is playable (not postponed/cancelled/suspended)
    pub const fn is_playable(&self) -> bool {
        matches!(self, GameScheduleState::Ok)
    }
}

#[cfg(test)]
#[path = "game_enums_test.rs"]
mod tests;

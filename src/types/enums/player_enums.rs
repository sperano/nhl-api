//! Player-related enums for NHL API types
//!
//! This module contains enums that describe player attributes.

use super::macros::nhl_string_enum;

// =============================================================================
// Position
// =============================================================================

nhl_string_enum! {
    error_name = "position",
    display = code,
    /// NHL player position
    #[non_exhaustive]
    pub enum Position {
        /// Center
        Center = "C", name = "Center";
        /// Left Wing
        LeftWing = "LW", name = "Left Wing", aliases = ["L"];
        /// Right Wing
        RightWing = "RW", name = "Right Wing", aliases = ["R"];
        /// Generic forward (used for historical games that don't distinguish
        /// center/left wing/right wing).
        Forward = "F", name = "Forward";
        /// Defense
        Defense = "D", name = "Defense";
        /// Goalie
        Goalie = "G", name = "Goalie";
    }
}

impl Position {
    /// Returns true if this is a forward position
    pub const fn is_forward(&self) -> bool {
        matches!(
            self,
            Position::Center | Position::LeftWing | Position::RightWing | Position::Forward
        )
    }

    /// Returns true if this is a skater position (not goalie)
    pub const fn is_skater(&self) -> bool {
        !matches!(self, Position::Goalie)
    }
}

// =============================================================================
// Handedness
// =============================================================================

nhl_string_enum! {
    error_name = "handedness",
    display = code,
    /// NHL player handedness (shoots/catches)
    pub enum Handedness {
        /// Left-handed
        Left = "L", name = "Left";
        /// Right-handed
        Right = "R", name = "Right";
    }
}

// =============================================================================
// GoalieDecision
// =============================================================================

nhl_string_enum! {
    error_name = "goalie decision",
    display = code,
    /// Goalie game decision (win/loss/tie/OT loss)
    #[non_exhaustive]
    pub enum GoalieDecision {
        /// Win
        Win = "W", name = "Win";
        /// Loss
        Loss = "L", name = "Loss";
        /// Tie (pre-shootout era, before the 2005-06 season)
        Tie = "T", name = "Tie";
        /// Overtime loss
        OvertimeLoss = "O", name = "Overtime Loss", aliases = ["OTL"];
    }
}

#[cfg(test)]
#[path = "player_enums_test.rs"]
mod tests;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::date::Season;

use super::common::{Conference, Division, LocalizedString, Team};

/// Standing entry for a team
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Standing {
    #[serde(rename = "conferenceAbbrev", skip_serializing_if = "Option::is_none")]
    pub conference_abbrev: Option<String>,
    #[serde(rename = "conferenceName", skip_serializing_if = "Option::is_none")]
    pub conference_name: Option<String>,
    #[serde(rename = "divisionAbbrev", skip_serializing_if = "Option::is_none")]
    pub division_abbrev: Option<String>,
    #[serde(rename = "divisionName", skip_serializing_if = "Option::is_none")]
    pub division_name: Option<String>,
    #[serde(rename = "teamName")]
    pub team_name: LocalizedString,
    #[serde(rename = "teamCommonName")]
    pub team_common_name: LocalizedString,
    #[serde(rename = "teamAbbrev")]
    pub team_abbrev: LocalizedString,
    #[serde(rename = "teamLogo")]
    pub team_logo: String,
    #[serde(rename = "wins")]
    pub wins: i32,
    #[serde(rename = "losses")]
    pub losses: i32,
    #[serde(rename = "otLosses")]
    pub ot_losses: i32,
    #[serde(rename = "ties", default)]
    pub ties: i32,
    #[serde(rename = "points")]
    pub points: i32,
}

impl Standing {
    const UNKNOWN_CONFERENCE_ABBR: &'static str = "UNK";
    const UNKNOWN_CONFERENCE_NAME: &'static str = "Unknown";
    const UNKNOWN_DIVISION_ABBR: &'static str = "UNK";
    const UNKNOWN_DIVISION_NAME: &'static str = "Unknown";

    fn conference_abbrev(&self) -> &str {
        self.conference_abbrev
            .as_deref()
            .unwrap_or(Self::UNKNOWN_CONFERENCE_ABBR)
    }

    fn conference_name(&self) -> &str {
        self.conference_name
            .as_deref()
            .unwrap_or(Self::UNKNOWN_CONFERENCE_NAME)
    }

    fn division_abbrev(&self) -> &str {
        self.division_abbrev
            .as_deref()
            .unwrap_or(Self::UNKNOWN_DIVISION_ABBR)
    }

    fn division_name(&self) -> &str {
        self.division_name
            .as_deref()
            .unwrap_or(Self::UNKNOWN_DIVISION_NAME)
    }

    /// Convert a Standing entry into a Team struct
    pub fn to_team(&self) -> Team {
        Team {
            name: self.team_name.default.clone(),
            common_name: self.team_common_name.default.clone(),
            place_name: LocalizedString {
                default: place_name(&self.team_name.default, &self.team_common_name.default),
            },
            abbr: self.team_abbrev.default.clone(),
            logo: self.team_logo.clone(),
            conference: Conference {
                abbr: self.conference_abbrev().to_string(),
                name: self.conference_name().to_string(),
            },
            division: Division {
                abbr: self.division_abbrev().to_string(),
                name: self.division_name().to_string(),
            },
        }
    }

    /// Games played: wins, losses, overtime losses and ties.
    pub fn games_played(&self) -> i32 {
        self.wins + self.losses + self.ot_losses + self.ties
    }
}

/// Reconstructs a team's place name (e.g. `"Toronto"`) from its full name
/// (e.g. `"Toronto Maple Leafs"`) by removing the common name (e.g. `"Maple
/// Leafs"`). The NHL standings endpoint carries no dedicated place-name
/// field, so it must be derived. The common name may sit at either the start
/// or the end of the full name, so only its first occurrence is removed,
/// wherever it appears, and the remaining whitespace is normalized. If the
/// common name is empty or not found within the full name, the full name is
/// returned unchanged.
fn place_name(full_name: &str, common_name: &str) -> String {
    if common_name.is_empty() {
        return full_name.to_string();
    }
    let stripped = full_name.replacen(common_name, "", 1);
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl fmt::Display for Standing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} pts ({}-{}-{})",
            self.team_abbrev.default, self.points, self.wins, self.losses, self.ot_losses
        )
    }
}

/// Standings response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StandingsResponse {
    pub standings: Vec<Standing>,
}

/// Season manifest entry
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SeasonInfo {
    pub id: Season,
    #[serde(rename = "standingsStart")]
    pub standings_start: NaiveDate,
    #[serde(rename = "standingsEnd")]
    pub standings_end: NaiveDate,
}

/// Seasons manifest response
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SeasonsResponse {
    pub seasons: Vec<SeasonInfo>,
}

#[cfg(test)]
#[path = "standings_test.rs"]
mod standings_test;

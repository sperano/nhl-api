use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::ids::{FranchiseId, PlayerId};

use super::enums::{empty_string_as_none, Handedness, Position};

/// Number of inches in a foot, used by [`RosterPlayer::height_feet_inches`].
const INCHES_PER_FOOT: i32 = 12;

/// `chrono` format string matching the NHL API's `birthDate` field
/// (e.g. `"1997-01-13"`).
const BIRTH_DATE_FORMAT: &str = "%Y-%m-%d";

/// Localized string (NHL API returns {default: "value"})
///
/// `default` is `#[serde(default)]` so a localized object that omits the
/// `default` key (the API occasionally sends only localized variants) still
/// deserializes to an empty string rather than failing the whole response.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LocalizedString {
    #[serde(default)]
    pub default: String,
}

/// Conference information for a team
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Conference {
    pub abbr: String,
    pub name: String,
}

/// Division information for a team
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Division {
    pub abbr: String,
    pub name: String,
}

/// NHL Team information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub common_name: String,
    /// Team's place name (e.g. "Toronto"), reconstructed from `name` and
    /// `common_name` where the source data has no dedicated field for it
    /// (see `Standing::to_team`). `#[serde(default)]` keeps existing JSON
    /// paths working for callers that don't supply it.
    #[serde(default)]
    pub place_name: LocalizedString,
    pub abbr: String,
    pub logo: String,
    pub conference: Conference,
    pub division: Division,
}

impl fmt::Display for Team {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.abbr)
    }
}

/// Franchise information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Franchise {
    pub id: FranchiseId,
    #[serde(rename = "fullName")]
    pub full_name: String,
    #[serde(rename = "teamCommonName")]
    pub team_common_name: String,
    #[serde(rename = "teamPlaceName")]
    pub team_place_name: String,
}

impl fmt::Display for Franchise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (ID: {})", self.full_name, self.id)
    }
}

/// Response from the franchises endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FranchisesResponse {
    pub data: Vec<Franchise>,
}

/// Team roster information
/// Team roster with players by position
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Roster {
    #[serde(default)]
    pub forwards: Vec<RosterPlayer>,
    #[serde(default)]
    pub defensemen: Vec<RosterPlayer>,
    #[serde(default)]
    pub goalies: Vec<RosterPlayer>,
}

/// Individual player in a team roster
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RosterPlayer {
    pub id: PlayerId,
    pub headshot: String,
    #[serde(rename = "firstName")]
    pub first_name: LocalizedString,
    #[serde(rename = "lastName")]
    pub last_name: LocalizedString,
    /// `None` for 1920s roster entries and for prospects without an NHL
    /// number.
    #[serde(
        rename = "sweaterNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sweater_number: Option<i32>,
    /// `None` for historical roster entries (e.g. 1988 BOS) where the API
    /// returns an empty position code.
    #[serde(
        rename = "positionCode",
        deserialize_with = "empty_string_as_none",
        default
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
    /// `None` for players with missing handedness data from the API.
    #[serde(
        rename = "shootsCatches",
        deserialize_with = "empty_string_as_none",
        default
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shoots_catches: Option<Handedness>,
    #[serde(rename = "heightInInches")]
    pub height_in_inches: i32,
    #[serde(rename = "weightInPounds")]
    pub weight_in_pounds: i32,
    #[serde(rename = "heightInCentimeters")]
    pub height_in_centimeters: i32,
    #[serde(rename = "weightInKilograms")]
    pub weight_in_kilograms: i32,
    #[serde(rename = "birthDate")]
    pub birth_date: String,
    #[serde(rename = "birthCity")]
    pub birth_city: LocalizedString,
    #[serde(rename = "birthCountry")]
    pub birth_country: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "birthStateProvince")]
    pub birth_state_province: Option<LocalizedString>,
}

impl RosterPlayer {
    /// The player's full name (first name + last name), joining only the
    /// non-empty parts so a missing first or last name does not leave a
    /// leading or trailing space.
    pub fn full_name(&self) -> String {
        [
            self.first_name.default.as_str(),
            self.last_name.default.as_str(),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
    }

    /// A comma-joined birth place built from whichever of city, state/
    /// province, and country are present and non-empty (e.g.
    /// `"Richmond Hill, ON, CAN"`, or `"Boston, USA"` when there's no
    /// state/province on file).
    pub fn birth_place(&self) -> String {
        let state_province = self
            .birth_state_province
            .as_ref()
            .map(|s| s.default.as_str());

        [
            self.birth_city.default.as_str(),
            state_province.unwrap_or(""),
            self.birth_country.as_str(),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
    }

    /// The player's height formatted as feet and inches (e.g. `6'2"` for a
    /// player who is 74 inches tall).
    pub fn height_feet_inches(&self) -> String {
        let feet = self.height_in_inches / INCHES_PER_FOOT;
        let inches = self.height_in_inches % INCHES_PER_FOOT;
        format!("{feet}'{inches}\"")
    }

    /// The player's age in whole years as of `on`, or `None` if `birth_date`
    /// isn't a parseable `YYYY-MM-DD` date. Takes the reference date as a
    /// parameter (rather than reading the wall clock internally) so the
    /// calculation stays pure and testable.
    pub fn age(&self, on: NaiveDate) -> Option<u32> {
        let birth_date = NaiveDate::parse_from_str(&self.birth_date, BIRTH_DATE_FORMAT).ok()?;
        let mut years = on.year() - birth_date.year();
        if (on.month(), on.day()) < (birth_date.month(), birth_date.day()) {
            years -= 1;
        }
        u32::try_from(years).ok()
    }
}

#[cfg(test)]
#[path = "common_test.rs"]
mod roster_tests;

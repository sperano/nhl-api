use crate::types::enums::UnknownEnumValue;
use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Label used in [`UnknownEnumValue`] errors raised by this module.
const ENUM_NAME: &str = "game type";

/// NHL Game Type
///
/// Represents the different types of NHL games, including the modern regular
/// schedule as well as historical and special event game types (World Cup,
/// Olympics, All-Star Weekend variants, etc.) that appear on older schedule
/// and boxscore data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GameType {
    /// Preseason games
    Preseason,
    /// Regular season games
    RegularSeason,
    /// Playoff games
    Playoffs,
    /// All-Star game
    AllStar,
    /// World Cup of Hockey game
    WorldCup,
    /// World Cup 2004 (the NHL API uses both code 6 and 7 for World Cup games)
    WorldCup2004,
    /// World Cup pre-tournament game
    WorldCupPreTournament,
    /// Olympic tournament game
    Olympics,
    /// YoungStars game (rookies/sophomores) during All-Star Weekend
    YoungStars,
    /// PWHL 3-on-3 showcase game during All-Star Weekend
    PwhlShowcase,
    /// Game lost due to a lockout
    LockoutLost,
    /// Canada Cup game
    CanadaCup,
    /// Exhibition game played overseas
    ExhibitionOverseas,
    /// Women's All-Star game
    WomensAllStar,
    /// 4 Nations Face-Off game
    FourNations,
}

impl GameType {
    /// Convert GameType to its integer representation
    pub fn to_int(self) -> i32 {
        match self {
            Self::Preseason => 1,
            Self::RegularSeason => 2,
            Self::Playoffs => 3,
            Self::AllStar => 4,
            Self::WorldCup => 6,
            Self::WorldCup2004 => 7,
            Self::WorldCupPreTournament => 8,
            Self::Olympics => 9,
            Self::YoungStars => 10,
            Self::PwhlShowcase => 12,
            Self::LockoutLost => 13,
            Self::CanadaCup => 14,
            Self::ExhibitionOverseas => 18,
            Self::WomensAllStar => 19,
            Self::FourNations => 20,
        }
    }

    /// Convert integer to GameType
    ///
    /// Returns None for unknown game type values
    pub fn from_int(value: i32) -> Option<Self> {
        match value {
            1 => Some(Self::Preseason),
            2 => Some(Self::RegularSeason),
            3 => Some(Self::Playoffs),
            4 => Some(Self::AllStar),
            6 => Some(Self::WorldCup),
            7 => Some(Self::WorldCup2004),
            8 => Some(Self::WorldCupPreTournament),
            9 => Some(Self::Olympics),
            10 => Some(Self::YoungStars),
            12 => Some(Self::PwhlShowcase),
            13 => Some(Self::LockoutLost),
            14 => Some(Self::CanadaCup),
            18 => Some(Self::ExhibitionOverseas),
            19 => Some(Self::WomensAllStar),
            20 => Some(Self::FourNations),
            _ => None,
        }
    }

    /// Returns the snake_case label for the GameType, suitable for use as a
    /// database enum value or a normalized identifier.
    ///
    /// These strings mirror the Go client's `GameType.Label()` byte-for-byte;
    /// downstream consumers persist them as database enum values, so they
    /// must not be changed without a coordinated migration.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Preseason => "preseason",
            Self::RegularSeason => "regular_season",
            Self::Playoffs => "playoffs",
            Self::AllStar => "all_star",
            Self::WorldCup => "world_cup",
            Self::WorldCup2004 => "world_cup_2004",
            Self::WorldCupPreTournament => "world_cup_pre_tournament",
            Self::Olympics => "olympics",
            Self::YoungStars => "young_stars",
            Self::PwhlShowcase => "pwhl_showcase",
            Self::LockoutLost => "lockout_lost",
            Self::CanadaCup => "canada_cup",
            Self::ExhibitionOverseas => "exhibition_overseas",
            Self::WomensAllStar => "womens_all_star",
            Self::FourNations => "four_nations",
        }
    }
}

impl fmt::Display for GameType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Preseason => write!(f, "Preseason"),
            Self::RegularSeason => write!(f, "Regular Season"),
            Self::Playoffs => write!(f, "Playoffs"),
            Self::AllStar => write!(f, "All-Star"),
            Self::WorldCup => write!(f, "World Cup"),
            Self::WorldCup2004 => write!(f, "World Cup 2004"),
            Self::WorldCupPreTournament => write!(f, "World Cup Pre-Tournament"),
            Self::Olympics => write!(f, "Olympics"),
            Self::YoungStars => write!(f, "YoungStars"),
            Self::PwhlShowcase => write!(f, "PWHL Showcase"),
            Self::LockoutLost => write!(f, "Lockout Lost"),
            Self::CanadaCup => write!(f, "Canada Cup"),
            Self::ExhibitionOverseas => write!(f, "Exhibition Overseas"),
            Self::WomensAllStar => write!(f, "Women's All-Star"),
            Self::FourNations => write!(f, "4 Nations Face-Off"),
        }
    }
}

impl FromStr for GameType {
    type Err = UnknownEnumValue;

    /// Parses a numeric string (`"7"`), a display name (`"World Cup 2004"`,
    /// case/hyphenation variants such as `"WorldCup2004"`), or a snake_case
    /// [`label`](Self::label) (`"world_cup_2004"`) into a [`GameType`].
    ///
    /// Mirrors the Go client's `GameTypeFromString`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "1" | "Preseason" | "preseason" => Ok(Self::Preseason),
            "2" | "Regular Season" | "RegularSeason" | "regular_season" => Ok(Self::RegularSeason),
            "3" | "Playoffs" | "playoffs" => Ok(Self::Playoffs),
            "4" | "All-Star" | "AllStar" | "all_star" => Ok(Self::AllStar),
            "6" | "World Cup" | "WorldCup" | "world_cup" => Ok(Self::WorldCup),
            "7" | "World Cup 2004" | "WorldCup2004" | "world_cup_2004" => Ok(Self::WorldCup2004),
            "8"
            | "World Cup Pre-Tournament"
            | "WorldCupPreTournament"
            | "world_cup_pre_tournament" => Ok(Self::WorldCupPreTournament),
            "9" | "Olympics" | "olympics" => Ok(Self::Olympics),
            "10" | "YoungStars" | "Young Stars" | "young_stars" => Ok(Self::YoungStars),
            "12" | "PWHL Showcase" | "PWHLShowcase" | "pwhl_showcase" => Ok(Self::PwhlShowcase),
            "13" | "Lockout Lost" | "LockoutLost" | "lockout_lost" => Ok(Self::LockoutLost),
            "14" | "Canada Cup" | "CanadaCup" | "canada_cup" => Ok(Self::CanadaCup),
            "18" | "Exhibition Overseas" | "ExhibitionOverseas" | "exhibition_overseas" => {
                Ok(Self::ExhibitionOverseas)
            }
            "19" | "Women's All-Star" | "WomensAllStar" | "womens_all_star" => {
                Ok(Self::WomensAllStar)
            }
            "20" | "4 Nations Face-Off" | "4NationsFaceOff" | "four_nations" => {
                Ok(Self::FourNations)
            }
            _ => Err(UnknownEnumValue {
                enum_name: ENUM_NAME,
                value: s.to_string(),
            }),
        }
    }
}

impl Serialize for GameType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_i32(self.to_int())
    }
}

impl<'de> Deserialize<'de> for GameType {
    /// Accepts the primary integer wire form (`2`) as well as a string
    /// fallback (`"2"`, a display name, or a [`label`](Self::label)) — the
    /// NHL API is consistently integer-coded, but this mirrors the Go
    /// client's tolerant `UnmarshalJSON`, which tries int first and falls
    /// back to string parsing.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GameTypeVisitor;

        impl Visitor<'_> for GameTypeVisitor {
            type Value = GameType;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "a game type as an integer or a string")
            }

            fn visit_i64<E>(self, value: i64) -> Result<GameType, E>
            where
                E: DeError,
            {
                game_type_from_wide_int(value)
            }

            fn visit_u64<E>(self, value: u64) -> Result<GameType, E>
            where
                E: DeError,
            {
                game_type_from_wide_int(value)
            }

            fn visit_str<E>(self, value: &str) -> Result<GameType, E>
            where
                E: DeError,
            {
                value.parse::<GameType>().map_err(E::custom)
            }
        }

        deserializer.deserialize_any(GameTypeVisitor)
    }
}

/// Maps a deserialized integer to its game type. A value outside `i32` is
/// an unknown game type rather than being truncated into one.
fn game_type_from_wide_int<T, E>(value: T) -> Result<GameType, E>
where
    T: Copy + fmt::Display,
    i32: TryFrom<T>,
    E: DeError,
{
    i32::try_from(value)
        .ok()
        .and_then(GameType::from_int)
        .ok_or_else(|| {
            E::custom(UnknownEnumValue {
                enum_name: ENUM_NAME,
                value: value.to_string(),
            })
        })
}

#[cfg(test)]
#[path = "game_type_test.rs"]
mod tests;

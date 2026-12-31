use chrono::{Datelike, NaiveDate};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// Divisor separating the start and end year halves of a season id.
const SEASON_YEAR_DIVISOR: i32 = 10_000;
/// Smallest year a season can start or end in: a season id holds two
/// four-digit years.
const MIN_SEASON_YEAR: u16 = 1000;
/// Largest year a season can start or end in.
const MAX_SEASON_YEAR: u16 = 9999;
/// Number of digits of each year in a season string.
const SEASON_YEAR_DIGITS: usize = 4;
/// First month of a new NHL season: dates before it belong to the season that
/// started the previous calendar year.
const SEASON_START_MONTH: u32 = 10;

/// Errors produced when constructing or parsing a [`Season`].
///
/// `#[non_exhaustive]`, like [`NHLApiError`](crate::NHLApiError): new
/// validation failures may be added without a breaking change.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum SeasonError {
    /// The end year is neither equal to the start year nor start year + 1.
    #[error("invalid season years: {start}-{end} (end must equal start or start + 1)")]
    InvalidYears { start: u16, end: u16 },

    /// The integer is not a `YYYYYYYY` id whose halves are both four-digit
    /// years.
    #[error(
        "invalid season integer: {0} (expected YYYYYYYY with both years in {MIN_SEASON_YEAR}..={MAX_SEASON_YEAR})"
    )]
    InvalidInteger(i64),

    /// The string is not a recognized season format.
    #[error("invalid season format: {0:?}")]
    InvalidFormat(String),

    /// A year is not a four-digit year, so the season has no `YYYYYYYY` id.
    #[error(
        "invalid season years: {start}-{end} (years must be in {MIN_SEASON_YEAR}..={MAX_SEASON_YEAR})"
    )]
    YearOutOfRange { start: u16, end: u16 },
}

/// A date wrapper for NHL API calls that can be "now" or a specific date
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameDate {
    /// Use the current date
    #[default]
    Now,
    /// Use a specific date
    Date(NaiveDate),
}

impl GameDate {
    /// Create a `GameDate` from today's date (UTC).
    pub fn today() -> Self {
        Self::Date(chrono::Utc::now().date_naive())
    }

    /// Create a `GameDate` from a specific date
    pub fn from_date(date: NaiveDate) -> Self {
        Self::Date(date)
    }

    /// Create a `GameDate` from year, month, day
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Option<Self> {
        NaiveDate::from_ymd_opt(year, month, day).map(Self::Date)
    }

    /// Convert to API string format (YYYY-MM-DD or "now")
    pub fn to_api_string(&self) -> String {
        self.to_string()
    }

    /// Convert to the API's month format (`YYYY-MM` or "now").
    pub fn to_api_month_string(&self) -> String {
        match self {
            Self::Now => "now".to_string(),
            Self::Date(date) => date.format("%Y-%m").to_string(),
        }
    }

    /// Convert to a concrete date (resolves "now" to today's date, UTC).
    pub(crate) fn as_date(&self) -> NaiveDate {
        match self {
            Self::Now => chrono::Utc::now().date_naive(),
            Self::Date(date) => *date,
        }
    }

    /// Add or subtract days from the date
    #[must_use]
    pub fn add_days(&self, days: i64) -> Self {
        Self::Date(self.as_date() + chrono::Duration::days(days))
    }
}

impl FromStr for GameDate {
    type Err = chrono::ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "now" {
            Ok(Self::Now)
        } else {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map(Self::Date)
        }
    }
}

impl From<NaiveDate> for GameDate {
    fn from(date: NaiveDate) -> Self {
        Self::Date(date)
    }
}

impl fmt::Display for GameDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Now => f.write_str("now"),
            Self::Date(date) => write!(f, "{}", date.format("%Y-%m-%d")),
        }
    }
}

impl serde::Serialize for GameDate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_api_string())
    }
}

impl<'de> serde::Deserialize<'de> for GameDate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// An NHL season identifier (e.g., `20232024` for the 2023-2024 season).
///
/// Both the start and end years are stored explicitly rather than assuming
/// `end == start + 1`. NHL season ids are conventionally cross-year (e.g.
/// `20232024`), but single-calendar-year seasons exist — the COVID-shortened
/// 2020-21 season played entirely in 2021, and the 2004 World Cup uses
/// `20042004` — so the end year is recorded as parsed rather than derived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Season {
    start_year: u16,
    end_year: u16,
}

impl Season {
    /// Create a new season from the starting year, using the conventional
    /// cross-year end (`start_year + 1`).
    pub fn new(start_year: u16) -> Self {
        Self {
            start_year,
            end_year: start_year.saturating_add(1),
        }
    }

    /// Create a season from explicit start and end years.
    ///
    /// The end year must equal the start year (a single-calendar-year season)
    /// or `start_year + 1` (the typical cross-year season); both are stored as
    /// given. Any other range returns [`SeasonError::InvalidYears`]; a year
    /// outside `1000..=9999` returns [`SeasonError::YearOutOfRange`], since its
    /// season would have no `YYYYYYYY` id.
    ///
    /// # Errors
    /// Returns [`SeasonError::YearOutOfRange`] or [`SeasonError::InvalidYears`], as
    /// described above.
    pub fn from_years(start_year: u16, end_year: u16) -> Result<Self, SeasonError> {
        let year_range = MIN_SEASON_YEAR..=MAX_SEASON_YEAR;
        if !year_range.contains(&start_year) || !year_range.contains(&end_year) {
            return Err(SeasonError::YearOutOfRange {
                start: start_year,
                end: end_year,
            });
        }
        if end_year == start_year || start_year + 1 == end_year {
            Ok(Self {
                start_year,
                end_year,
            })
        } else {
            Err(SeasonError::InvalidYears {
                start: start_year,
                end: end_year,
            })
        }
    }

    /// Get the start year of the season.
    pub fn start_year(&self) -> u16 {
        self.start_year
    }

    /// Get the end year of the season.
    pub fn end_year(&self) -> u16 {
        self.end_year
    }

    /// Get the season id as an integer in `YYYYYYYY` form (e.g. `20232024`).
    pub fn id(&self) -> i32 {
        i32::from(self.start_year) * SEASON_YEAR_DIVISOR + i32::from(self.end_year)
    }

    /// Convert to API string format (`YYYYYYYY`, e.g. `"20232024"`).
    #[allow(clippy::wrong_self_convention)]
    pub fn to_api_string(&self) -> String {
        format!("{:04}{:04}", self.start_year, self.end_year)
    }

    /// A short human label (`"2023-24"`), using the conventional cross-year end.
    pub fn short_label(&self) -> String {
        format!(
            "{}-{:02}",
            self.start_year,
            self.start_year.saturating_add(1) % 100
        )
    }

    /// Parse a season from either `"YYYYYYYY"` (e.g. `"20232024"`) or
    /// `"YYYY-YYYY"` (e.g. `"2023-2024"`) form. Single-year seasons such as
    /// `"20042004"` are accepted. Each year must be exactly four ASCII digits.
    ///
    /// # Errors
    /// Returns [`SeasonError::InvalidFormat`] for text in neither form, and otherwise
    /// the errors of [`Season::from_years`].
    pub fn parse(s: &str) -> Result<Self, SeasonError> {
        let (start, end) = match s.split_once('-') {
            Some(halves) => halves,
            None if s.is_ascii() && s.len() == 2 * SEASON_YEAR_DIGITS => {
                s.split_at(SEASON_YEAR_DIGITS)
            }
            None => return Err(SeasonError::InvalidFormat(s.to_string())),
        };
        match (parse_year(start), parse_year(end)) {
            (Some(start_year), Some(end_year)) => Self::from_years(start_year, end_year),
            _ => Err(SeasonError::InvalidFormat(s.to_string())),
        }
    }

    /// Get the current NHL season based on the current date.
    ///
    /// NHL seasons typically start in October, so dates before October belong
    /// to the season that started the previous calendar year.
    ///
    /// Uses UTC rather than the local system timezone so the result is
    /// independent of the machine's timezone configuration (the NHL API
    /// itself is timezone-agnostic about date boundaries).
    pub fn current() -> Self {
        Self::for_date(chrono::Utc::now().date_naive())
    }

    /// The NHL season a date falls in: dates before October belong to the
    /// season that started the previous calendar year.
    ///
    /// # Panics
    ///
    /// When `date`'s year is outside `1..=u16::MAX` (never for today's date).
    fn for_date(date: NaiveDate) -> Self {
        let year = u16::try_from(date.year()).expect("a current-era year fits in u16");
        if date.month() < SEASON_START_MONTH {
            Self::new(year - 1)
        } else {
            Self::new(year)
        }
    }
}

/// Parse a year written as exactly four ASCII digits (no sign, no padding).
fn parse_year(s: &str) -> Option<u16> {
    if s.len() == SEASON_YEAR_DIGITS && s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

impl fmt::Display for Season {
    /// Human-readable `"YYYY-YYYY"` form (e.g. `"2023-2024"`). For the API wire
    /// format (`"20232024"`) use [`Season::to_api_string`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.start_year, self.end_year)
    }
}

impl TryFrom<i64> for Season {
    type Error = SeasonError;

    /// Create a Season from an i64 season id (e.g. `20232024`).
    ///
    /// Returns [`SeasonError::InvalidInteger`] unless both four-digit halves
    /// are years in `1000..=9999`, and [`SeasonError::InvalidYears`] when the
    /// end year is neither the start year nor `start_year + 1`.
    fn try_from(season_id: i64) -> Result<Self, Self::Error> {
        let year_range = MIN_SEASON_YEAR..=MAX_SEASON_YEAR;
        let divisor = i64::from(SEASON_YEAR_DIVISOR);
        let halves = (
            u16::try_from(season_id / divisor),
            u16::try_from(season_id % divisor),
        );
        match halves {
            (Ok(start_year), Ok(end_year))
                if year_range.contains(&start_year) && year_range.contains(&end_year) =>
            {
                Self::from_years(start_year, end_year)
            }
            _ => Err(SeasonError::InvalidInteger(season_id)),
        }
    }
}

impl TryFrom<i32> for Season {
    type Error = SeasonError;

    /// Create a Season from an i32 season id (e.g. `20232024`).
    fn try_from(season_id: i32) -> Result<Self, Self::Error> {
        Self::try_from(i64::from(season_id))
    }
}

impl From<u16> for Season {
    /// Create a Season from a u16 starting year (e.g., 2023).
    fn from(start_year: u16) -> Self {
        Self::new(start_year)
    }
}

impl From<Season> for i32 {
    fn from(season: Season) -> Self {
        season.id()
    }
}

impl From<Season> for i64 {
    fn from(season: Season) -> Self {
        Self::from(season.id())
    }
}

impl FromStr for Season {
    type Err = SeasonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl serde::Serialize for Season {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_i32(self.id())
    }
}

impl<'de> serde::Deserialize<'de> for Season {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct SeasonVisitor;

        impl serde::de::Visitor<'_> for SeasonVisitor {
            type Value = Season;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "a season as an integer (20232024) or string (\"20232024\" or \"2023-2024\")",
                )
            }

            fn visit_i64<E>(self, value: i64) -> Result<Season, E>
            where
                E: serde::de::Error,
            {
                Season::try_from(value).map_err(E::custom)
            }

            fn visit_u64<E>(self, value: u64) -> Result<Season, E>
            where
                E: serde::de::Error,
            {
                i64::try_from(value).map_or_else(
                    |_| Err(E::custom(format!("invalid season integer: {value}"))),
                    |v| Season::try_from(v).map_err(E::custom),
                )
            }

            fn visit_str<E>(self, value: &str) -> Result<Season, E>
            where
                E: serde::de::Error,
            {
                Season::parse(value).map_err(E::custom)
            }
        }

        deserializer.deserialize_any(SeasonVisitor)
    }
}

#[cfg(test)]
#[path = "date_test.rs"]
mod season_tests;

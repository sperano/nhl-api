//! Constructors for the typed values unit tests compare against.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};

use crate::team_abbrev::TeamAbbrev;

/// `YYYY-MM-DD` as a [`NaiveDate`].
pub(crate) fn date(raw: &str) -> NaiveDate {
    raw.parse().expect("test date is YYYY-MM-DD")
}

/// `YYYY-MM-DDTHH:MM:SS` as a [`NaiveDateTime`].
pub(crate) fn date_time(raw: &str) -> NaiveDateTime {
    raw.parse().expect("test date-time is YYYY-MM-DDTHH:MM:SS")
}

/// An RFC 3339 instant (`2024-01-08T23:00:00Z`) as a [`DateTime<Utc>`].
pub(crate) fn utc(raw: &str) -> DateTime<Utc> {
    raw.parse().expect("test instant is RFC 3339")
}

/// A three-letter team abbreviation.
pub(crate) fn abbrev(raw: &str) -> TeamAbbrev {
    TeamAbbrev::new(raw).expect("test abbreviation is three ASCII letters")
}

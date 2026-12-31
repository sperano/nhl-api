//! Serde for the API's UTC-offset strings (`"-04:00"`, `"+01:00"`) as
//! [`chrono::FixedOffset`], which chrono's own `serde` feature does not cover.
//!
//! Use with `#[serde(with = "crate::types::utc_offset")]`. Serializes back to
//! the same `±HH:MM` form (chrono's `Display`, which adds `:SS` only for an
//! offset with seconds).

use chrono::FixedOffset;
use serde::{Deserialize, Deserializer, Serializer};

pub(crate) fn serialize<S>(offset: &FixedOffset, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_str(offset)
}

pub(crate) fn deserialize<'de, D>(deserializer: D) -> Result<FixedOffset, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    raw.parse()
        .map_err(|err| serde::de::Error::custom(format_args!("invalid UTC offset {raw:?}: {err}")))
}

#[cfg(test)]
#[path = "utc_offset_test.rs"]
mod tests;

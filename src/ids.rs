use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Generates a numeric ID newtype over `i64` with a uniform API:
/// `new`/`as_i64`, `From<i64>`/`From<Id> for i64`, `Display`, `FromStr`,
/// ordering/hashing derives, and serde support (serializes as an integer,
/// deserializes from either an integer or a numeric string — mirroring the
/// Go reference's `unmarshalNumericID`).
macro_rules! numeric_id {
    (
        $(#[$meta:meta])*
        $name:ident, $visitor:ident, $type_name:literal
    ) => {
        $(#[$meta])*
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(i64);

        impl $name {
            /// Create a new instance from an integer.
            pub const fn new(id: i64) -> Self {
                Self(id)
            }

            /// Get the inner `i64` value.
            pub const fn as_i64(&self) -> i64 {
                self.0
            }
        }

        impl From<i64> for $name {
            fn from(id: i64) -> Self {
                Self(id)
            }
        }

        impl From<$name> for i64 {
            fn from(id: $name) -> i64 {
                id.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = std::num::ParseIntError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self(s.parse()?))
            }
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_i64(self.0)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                struct $visitor;

                impl Visitor<'_> for $visitor {
                    type Value = $name;

                    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                        write!(f, "{} as an integer or a numeric string", $type_name)
                    }

                    fn visit_i64<E>(self, value: i64) -> Result<$name, E>
                    where
                        E: DeError,
                    {
                        Ok($name(value))
                    }

                    fn visit_u64<E>(self, value: u64) -> Result<$name, E>
                    where
                        E: DeError,
                    {
                        i64::try_from(value)
                            .map($name)
                            .map_err(|_| E::custom(format!("{} out of range: {value}", $type_name)))
                    }

                    fn visit_str<E>(self, value: &str) -> Result<$name, E>
                    where
                        E: DeError,
                    {
                        value.parse::<i64>().map($name).map_err(|_| {
                            E::custom(format!("invalid {} string: {value:?}", $type_name))
                        })
                    }
                }

                deserializer.deserialize_any($visitor)
            }
        }
    };
}

numeric_id!(
    /// A unique NHL game identifier.
    ///
    /// Game IDs are 10-digit integers in the format `SSSSGTNNNN` (season, game
    /// type, game number). Serializes as an integer; deserializes from an
    /// integer or a numeric string.
    GameId,
    GameIdVisitor,
    "game ID"
);

numeric_id!(
    /// A unique NHL player identifier.
    ///
    /// Serializes as an integer; deserializes from an integer or a numeric
    /// string.
    PlayerId,
    PlayerIdVisitor,
    "player ID"
);

numeric_id!(
    /// A unique NHL team identifier.
    ///
    /// Serializes as an integer; deserializes from an integer or a numeric
    /// string.
    TeamId,
    TeamIdVisitor,
    "team ID"
);

numeric_id!(
    /// A unique NHL franchise identifier, as returned by
    /// [`Client::franchises`](crate::Client::franchises).
    ///
    /// Serializes as an integer; deserializes from an integer or a numeric
    /// string.
    FranchiseId,
    FranchiseIdVisitor,
    "franchise ID"
);

#[cfg(test)]
#[path = "ids_test.rs"]
mod tests;

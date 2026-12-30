//! Declarative macro for NHL string-backed enums.
//!
//! `nhl_string_enum!` generates the uniform surface every NHL string enum needs:
//! a canonical API code, an optional human-readable name, `Display`, `FromStr`
//! (with parse aliases), and serde `Serialize`/`Deserialize` — all routed through
//! the canonical strings so the wire format is stable regardless of the Rust
//! variant names.
//!
//! # Design notes
//!
//! - **`code()` and `name()` are always generated.** Every NHL enum has a
//!   canonical code and a human name, so a mandatory `name = "..."` per variant
//!   keeps the generated `name()` match exhaustive with a single macro arm.
//! - **The `display = ...` key picks what `Display` renders:** `code` (the
//!   canonical string, e.g. `PeriodType` → `"REG"`), or `name` / `display_name`,
//!   which are aliases and both render `name()`.
//! - **`FromStr` matches the canonical string plus any declared aliases** and is
//!   the single validation entry point. serde `Deserialize` delegates to it, so
//!   aliases work identically on the wire. There is deliberately no `is_valid`:
//!   parsing *is* the validation.
//! - **Unknown values return the shared [`UnknownEnumValue`] error** from
//!   `FromStr`. serde cannot carry a typed error, so `Deserialize` surfaces it via
//!   [`serde::de::Error::custom`]; the type name and offending value are preserved
//!   in the message (`invalid <enum_name>: "<value>"`) but not as a recoverable
//!   typed error at the serde boundary.
//!
//! [`UnknownEnumValue`]: crate::types::enums::UnknownEnumValue

/// Generate an NHL string-backed enum with a uniform code/name/Display/FromStr/serde surface.
///
/// See the module docs for the design contract. Invocation shape:
///
/// ```ignore
/// nhl_string_enum! {
///     error_name = "period type",
///     display = code,
///     /// NHL period type
///     pub enum PeriodType {
///         /// Regulation period
///         Regulation = "REG", name = "Regulation";
///         /// Overtime period
///         Overtime = "OT", name = "Overtime";
///         /// Shootout
///         Shootout = "SO", name = "Shootout";
///     }
/// }
/// ```
///
/// A variant may declare parse aliases (accepted by `FromStr`/`Deserialize`, never
/// emitted by `Display`/`Serialize`):
///
/// ```ignore
/// OvertimeLoss = "O", name = "Overtime Loss", aliases = ["OTL"];
/// ```
macro_rules! nhl_string_enum {
    // Internal: resolve the Display source expression for a given mode keyword.
    (@display_value $value:ident, code) => {
        $value.code()
    };
    (@display_value $value:ident, name) => {
        $value.name()
    };
    (@display_value $value:ident, display_name) => {
        $value.name()
    };

    (
        error_name = $error_name:literal,
        display = $display_mode:ident,
        $(#[$enum_meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$var_meta:meta])*
                $variant:ident = $canonical:literal, name = $display_name:literal
                $(, aliases = [$($alias:literal),* $(,)?])?
            );* $(;)?
        }
    ) => {
        $(#[$enum_meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis enum $name {
            $(
                $(#[$var_meta])*
                $variant,
            )*
        }

        impl $name {
            /// Returns the canonical API code for this value (the string used on the wire).
            pub const fn code(&self) -> &'static str {
                match self {
                    $( Self::$variant => $canonical, )*
                }
            }

            /// Returns the human-readable name for this value.
            pub const fn name(&self) -> &'static str {
                match self {
                    $( Self::$variant => $display_name, )*
                }
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                let value = self;
                ::std::write!(f, "{}", nhl_string_enum!(@display_value value, $display_mode))
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::types::enums::UnknownEnumValue;

            fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
                match s {
                    $(
                        $canonical $( $(| $alias)* )? => ::core::result::Result::Ok(Self::$variant),
                    )*
                    _ => ::core::result::Result::Err($crate::types::enums::UnknownEnumValue {
                        enum_name: $error_name,
                        value: s.to_string(),
                    }),
                }
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> ::core::result::Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.serialize_str(self.code())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                // Parses the borrowed string: no `String` is allocated per value.
                struct EnumVisitor;

                impl ::serde::de::Visitor<'_> for EnumVisitor {
                    type Value = $name;

                    fn expecting(
                        &self,
                        f: &mut ::std::fmt::Formatter<'_>,
                    ) -> ::std::fmt::Result {
                        f.write_str("a string")
                    }

                    fn visit_str<E>(self, value: &str) -> ::core::result::Result<$name, E>
                    where
                        E: ::serde::de::Error,
                    {
                        <$name as ::std::str::FromStr>::from_str(value).map_err(E::custom)
                    }
                }

                deserializer.deserialize_str(EnumVisitor)
            }
        }
    };
}

pub(crate) use nhl_string_enum;

#[cfg(test)]
#[path = "macros_test.rs"]
mod tests;

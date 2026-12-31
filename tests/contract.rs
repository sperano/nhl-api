//! Contract tests: every response recorded from the live API under
//! `tests/fixtures/<method>/<label>.json` deserializes as the type its
//! `Client` method returns, unless `tests/common/known_failures.rs` lists it,
//! and still drops the fields `tests/common/known_dropped.rs` lists.
//! No network access; re-record with the `capture_fixtures` test in
//! `tests/live_sweep.rs`.

mod common;

use common::known_dropped::{KnownDropped, KNOWN_DROPPED};
use common::known_failures::KNOWN_FAILURES;
use common::{cases, describe_parse_error, parse_as, Case, CurrentGames, KnownFailure, Outcome};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::path::Path;

#[test]
fn test_recorded_responses_deserialize() {
    let mut checked = 0;
    let mut unexpected = Vec::new();
    for case in cases(&CurrentGames::default()) {
        let Some(json) = case.fixture else {
            continue;
        };
        checked += 1;
        let result = (case.parse)(json)
            .map(drop)
            .map_err(|err| describe_parse_error(json, &err));
        match Outcome::classify(&case.name, result) {
            Outcome::Pass | Outcome::KnownFailure => {}
            Outcome::KnownFailurePassed => unexpected.push(format!(
                "{} now deserializes: remove it from KNOWN_FAILURES",
                case.name
            )),
            Outcome::Failure(err) => unexpected.push(format!("{}: {err}", case.name)),
        }
    }

    assert!(checked > 0, "no recorded fixtures found");
    assert!(
        unexpected.is_empty(),
        "{} of {checked} recorded responses:\n{}",
        unexpected.len(),
        unexpected.join("\n")
    );
}

/// Keys of the response fields typed as dates, date-times, instants, UTC
/// offsets or team abbreviations (some keys also name `String` fields, which
/// round-trip trivially).
const TYPED_KEYS: &[&str] = &[
    "abbrev",
    "birthDate",
    "clubUTCOffset",
    "currentDate",
    "currentTeamAbbrev",
    "date",
    "easternUTCOffset",
    "endDate",
    "gameDate",
    "lastUpdated",
    "nextDate",
    "nextStartDate",
    "opponentAbbrev",
    "opponentTeamAbbrev",
    "preseasonStartdate",
    "prevDate",
    "previousStartDate",
    "regularSeasonEndDate",
    "standingsEnd",
    "standingsStart",
    "startDate",
    "startTimeUTC",
    "teamAbbrev",
    "venueUTCOffset",
];

/// Typed strings a recorded case's type writes although the API never sent
/// them (`<case>`, field in the [`common::DroppedFields`] notation), each a
/// known mismodelling.
const KNOWN_UNRECORDED: &[(&str, &str)] = &[
    // Team-shape `skatingDistanceLast10` entries name the teams without an
    // abbreviation, but the type reads them as `EdgeOverlayTeam` (whose
    // `abbrev` defaults to `""`); the entries are in KNOWN_DROPPED.
    (
        "edge_team_distance_detail/mtl_20252026_regular",
        "skatingDistanceLast10.[].homeTeam.abbrev",
    ),
    (
        "edge_team_distance_detail/mtl_20252026_regular",
        "skatingDistanceLast10.[].awayTeam.abbrev",
    ),
];

/// Every recorded string at a [`TYPED_KEYS`] key serializes back unchanged and
/// none is added, so typing a field (`NaiveDate`, `DateTime<Utc>`,
/// `FixedOffset`, `TeamAbbrev`) does not change the JSON a cached response is
/// written as, nor fill in a date or code the API never sent.
#[test]
fn test_typed_fields_serialize_back_to_recorded_strings() {
    let mut compared = BTreeSet::new();
    let mut mismatches = Vec::new();
    for case in cases(&CurrentGames::default()) {
        let (Some(json), Some(reserialize)) = (case.fixture, case.reserialize) else {
            continue;
        };
        let (Ok(written), Ok(ignored)) = (reserialize(json), (case.parse)(json)) else {
            continue; // a known failure, checked by test_recorded_responses_deserialize
        };
        let recorded: Value = serde_json::from_str(json).unwrap();
        let mut walk = TypedKeyWalk::new(ignored, known_unrecorded(&case.name));
        walk.compare("", &recorded, &written);
        compared.extend(walk.compared);
        mismatches.extend(
            walk.mismatches
                .into_iter()
                .map(|m| format!("{}: {m}", case.name)),
        );
    }

    let never: Vec<&str> = TYPED_KEYS
        .iter()
        .copied()
        .filter(|key| !compared.contains(key))
        .collect();
    assert!(never.is_empty(), "no recorded string at {never:?}");
    assert!(
        mismatches.is_empty(),
        "{} typed field(s) serialize differently:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

fn known_unrecorded(case: &str) -> BTreeSet<&'static str> {
    KNOWN_UNRECORDED
        .iter()
        .filter(|(known, _)| *known == case)
        .map(|(_, field)| *field)
        .collect()
}

/// Walks a recorded response and its re-serialized form side by side. Paths
/// are in the [`common::DroppedFields`] notation (`games.[].gameDate`).
#[derive(Default)]
struct TypedKeyWalk {
    /// Fields the type does not model, so they are not written back.
    ignored: common::DroppedFields,
    /// Fields the type writes although the response lacks them.
    unrecorded: BTreeSet<&'static str>,
    compared: BTreeSet<&'static str>,
    mismatches: Vec<String>,
}

impl TypedKeyWalk {
    fn new(ignored: common::DroppedFields, unrecorded: BTreeSet<&'static str>) -> Self {
        Self {
            ignored,
            unrecorded,
            ..Self::default()
        }
    }

    fn compare(&mut self, path: &str, recorded: &Value, written: &Value) {
        match (recorded, written) {
            (Value::Object(recorded), Value::Object(written)) => {
                self.compare_objects(path, recorded, written);
            }
            (Value::Array(recorded), Value::Array(written)) => {
                if recorded.len() != written.len() {
                    self.mismatches.push(format!(
                        "{path}: {} entries became {}",
                        recorded.len(),
                        written.len()
                    ));
                }
                let entries = join(path, "[]");
                for (value, other) in recorded.iter().zip(written) {
                    self.compare(&entries, value, other);
                }
            }
            _ => {}
        }
    }

    /// Compares the keys both objects have, and reports a typed string only
    /// one of them has: dropped on serialize, or a default the API never sent.
    fn compare_objects(&mut self, path: &str, recorded: &Map, written: &Map) {
        for (key, value) in recorded {
            let field = join(path, key);
            match written.get(key) {
                Some(other) => self.compare_field(&field, key, value, other),
                None if is_typed_string(key, value) && !self.ignored.contains(&field) => {
                    self.mismatches
                        .push(format!("{field}: {value} was dropped"));
                }
                None => {}
            }
        }
        for (key, value) in written {
            let field = join(path, key);
            if !recorded.contains_key(key)
                && is_typed_string(key, value)
                && !self.unrecorded.contains(field.as_str())
            {
                self.mismatches
                    .push(format!("{field}: {value} was never recorded"));
            }
        }
    }

    fn compare_field(&mut self, path: &str, key: &str, recorded: &Value, written: &Value) {
        let typed = TYPED_KEYS.iter().find(|typed| **typed == key);
        match (typed, recorded) {
            (Some(typed), Value::String(_)) => {
                self.compared.insert(typed);
                if recorded != written {
                    self.mismatches
                        .push(format!("{path}: {recorded} became {written}"));
                }
            }
            _ => self.compare(path, recorded, written),
        }
    }
}

type Map = serde_json::Map<String, Value>;

fn join(path: &str, segment: &str) -> String {
    if path.is_empty() {
        segment.to_string()
    } else {
        format!("{path}.{segment}")
    }
}

fn is_typed_string(key: &str, value: &Value) -> bool {
    value.is_string() && TYPED_KEYS.contains(&key)
}

#[test]
fn test_typed_key_walk_reports_changed_typed_strings_only() {
    let recorded = serde_json::json!({
        "gameDate": "2024-01-08",
        "games": [{"abbrev": "mtl", "name": "x"}],
        "abbrev": {"default": "E"}
    });
    let written = serde_json::json!({
        "gameDate": "2024-01-08",
        "games": [{"abbrev": "MTL", "name": "y"}],
        "abbrev": {"default": "W"}
    });
    let mut walk = TypedKeyWalk::default();
    walk.compare("", &recorded, &written);

    assert_eq!(walk.mismatches, [r#"games.[].abbrev: "mtl" became "MTL""#]);
    assert_eq!(
        walk.compared.into_iter().collect::<Vec<_>>(),
        ["abbrev", "gameDate"]
    );
}

#[test]
fn test_typed_key_walk_reports_dropped_and_added_typed_strings() {
    let recorded = serde_json::json!({
        "gameDate": "2024-01-08",
        "games": [{"abbrev": "MTL"}, {"abbrev": "TOR"}],
        "name": "x",
        "player": {},
        "venueUTCOffset": "-05:00"
    });
    let written = serde_json::json!({
        "games": [{"abbrev": "MTL"}],
        "player": {"birthDate": "1970-01-01"},
        "teamAbbrev": "MTL"
    });
    let ignored = ["venueUTCOffset".to_string()].into();
    let mut walk = TypedKeyWalk::new(ignored, BTreeSet::new());
    walk.compare("", &recorded, &written);

    assert_eq!(
        walk.mismatches,
        [
            r#"gameDate: "2024-01-08" was dropped"#,
            "games: 2 entries became 1",
            r#"player.birthDate: "1970-01-01" was never recorded"#,
            r#"teamAbbrev: "MTL" was never recorded"#,
        ]
    );
}

#[test]
fn test_typed_key_walk_skips_known_unrecorded_fields() {
    let recorded = serde_json::json!({"games": [{"homeTeam": {}}]});
    let written = serde_json::json!({"games": [{"homeTeam": {"abbrev": ""}}]});
    let mut walk = TypedKeyWalk::new(BTreeSet::new(), ["games.[].homeTeam.abbrev"].into());
    walk.compare("", &recorded, &written);

    assert_eq!(walk.mismatches, Vec::<String>::new());
}

/// Deserializing into a type that ignores a field the API renamed still
/// succeeds, so each such field is pinned as dropped until its type is fixed.
#[test]
fn test_known_dropped_fields_are_still_dropped() {
    let all_cases = cases(&CurrentGames::default());
    let unexpected: Vec<String> = KNOWN_DROPPED
        .iter()
        .flat_map(|known| stale_dropped_entries(known, &all_cases))
        .collect();
    assert!(
        unexpected.is_empty(),
        "{} unexpected KNOWN_DROPPED result(s):\n{}",
        unexpected.len(),
        unexpected.join("\n")
    );
}

/// Why `known` no longer matches its case: each field it lists that the case's
/// type now reads, or why the case cannot be checked at all.
fn stale_dropped_entries(known: &KnownDropped, all_cases: &[Case]) -> Vec<String> {
    let Some((parse, json)) = all_cases
        .iter()
        .find(|case| case.name == known.case)
        .and_then(|case| case.fixture.map(|json| (case.parse, json)))
    else {
        return vec![format!("{} is not a recorded case", known.case)];
    };
    match parse(json) {
        Ok(dropped) => known
            .fields
            .iter()
            .filter(|field| !dropped.contains(**field))
            .map(|field| {
                format!(
                    "{}: `{field}` is no longer dropped: remove it from KNOWN_DROPPED",
                    known.case
                )
            })
            .collect(),
        Err(err) => vec![format!("{}: {err}", known.case)],
    }
}

#[test]
fn test_known_dropped_cases_are_unique() {
    let mut seen = HashSet::new();
    for known in KNOWN_DROPPED {
        assert!(
            seen.insert(known.case),
            "KNOWN_DROPPED lists {} twice",
            known.case
        );
    }
}

#[test]
fn test_parse_as_reports_dropped_fields() {
    #[derive(Deserialize)]
    struct Outer {
        #[allow(dead_code)]
        items: Option<Vec<Item>>,
    }
    #[derive(Deserialize)]
    struct Item {
        #[allow(dead_code)]
        kept: i32,
    }

    let json =
        r#"{"items": [{"kept": 1, "speed": 2}, {"kept": 3, "speed": 4}], "extra": {"a": 1}}"#;
    let dropped = parse_as::<Outer>(json).unwrap();

    assert_eq!(
        dropped.into_iter().collect::<Vec<_>>(),
        ["extra", "items.[].speed"]
    );
    assert!(parse_as::<Outer>(r#"{"items": null} trailing"#).is_err());
}

#[test]
fn test_case_names_are_unique() {
    let mut seen = HashSet::new();
    for case in cases(&CurrentGames::default()) {
        assert!(
            seen.insert(case.name.clone()),
            "duplicate case {}",
            case.name
        );
    }
}

/// Entries for cases with no recorded fixture are checked by the live sweep.
#[test]
fn test_known_failures_name_existing_cases() {
    let names: HashSet<String> = cases(&CurrentGames::default())
        .into_iter()
        .map(|case| case.name)
        .collect();
    for known in KNOWN_FAILURES {
        assert!(
            names.contains(known.case),
            "KNOWN_FAILURES lists {}, which is not a case",
            known.case
        );
    }
}

#[test]
fn test_outcome_classify() {
    let known = KnownFailure {
        case: "boxscore/example",
        error: "missing field `score`",
    };
    let classify = |result: Result<(), &str>, known| {
        Outcome::classify_with(result.map_err(str::to_string), known)
    };

    assert_eq!(
        classify(
            Err("parsing: missing field `score` at line 1"),
            Some(&known)
        ),
        Outcome::KnownFailure
    );
    assert_eq!(classify(Ok(()), Some(&known)), Outcome::KnownFailurePassed);
    assert!(matches!(
        classify(Err("another error"), Some(&known)),
        Outcome::Failure(_)
    ));
    assert_eq!(classify(Ok(()), None), Outcome::Pass);
    assert_eq!(
        classify(Err("boom"), None),
        Outcome::Failure("boom".to_string())
    );
}

/// A fixture file no case references (left behind by a renamed or removed
/// case) would never be checked.
#[test]
fn test_every_recorded_file_belongs_to_a_case() {
    let recorded: HashSet<String> = cases(&CurrentGames::default())
        .into_iter()
        .filter(|case| case.fixture.is_some())
        .map(|case| format!("{}.json", case.name))
        .collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for method_dir in subdirectories(&root) {
        let method = method_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        for file in std::fs::read_dir(&method_dir).unwrap() {
            let file = file.unwrap().file_name().to_string_lossy().into_owned();
            let name = format!("{method}/{file}");
            assert!(
                recorded.contains(&name),
                "tests/fixtures/{name} is not the fixture of any case in tests/common/matrix.rs"
            );
        }
    }
}

/// Directories directly under `root`. Files directly under `root` are older
/// fixtures loaded by the unit tests in `src/`.
fn subdirectories(root: &Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect()
}

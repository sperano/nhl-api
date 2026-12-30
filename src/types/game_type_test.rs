use super::*;

/// All 15 variants paired with their Go-defined integer code, `Display`
/// string, and `snake_case` `label()` — used to parameterize the
/// round-trip and label tests below instead of duplicating 15 near
/// identical assertions per test.
const ALL_VARIANTS: [(GameType, i32, &str, &str); 15] = [
    (GameType::Preseason, 1, "Preseason", "preseason"),
    (
        GameType::RegularSeason,
        2,
        "Regular Season",
        "regular_season",
    ),
    (GameType::Playoffs, 3, "Playoffs", "playoffs"),
    (GameType::AllStar, 4, "All-Star", "all_star"),
    (GameType::WorldCup, 6, "World Cup", "world_cup"),
    (
        GameType::WorldCup2004,
        7,
        "World Cup 2004",
        "world_cup_2004",
    ),
    (
        GameType::WorldCupPreTournament,
        8,
        "World Cup Pre-Tournament",
        "world_cup_pre_tournament",
    ),
    (GameType::Olympics, 9, "Olympics", "olympics"),
    (GameType::YoungStars, 10, "YoungStars", "young_stars"),
    (GameType::PwhlShowcase, 12, "PWHL Showcase", "pwhl_showcase"),
    (GameType::LockoutLost, 13, "Lockout Lost", "lockout_lost"),
    (GameType::CanadaCup, 14, "Canada Cup", "canada_cup"),
    (
        GameType::ExhibitionOverseas,
        18,
        "Exhibition Overseas",
        "exhibition_overseas",
    ),
    (
        GameType::WomensAllStar,
        19,
        "Women's All-Star",
        "womens_all_star",
    ),
    (
        GameType::FourNations,
        20,
        "4 Nations Face-Off",
        "four_nations",
    ),
];

#[test]
fn test_to_int_all_variants() {
    for (variant, code, _, _) in ALL_VARIANTS {
        assert_eq!(variant.to_int(), code, "{variant:?} to_int mismatch");
    }
}

#[test]
fn test_from_int_all_variants() {
    for (variant, code, _, _) in ALL_VARIANTS {
        assert_eq!(
            GameType::from_int(code),
            Some(variant),
            "from_int({code}) mismatch"
        );
    }
}

#[test]
fn test_from_int_unknown() {
    assert_eq!(GameType::from_int(5), None);
    assert_eq!(GameType::from_int(0), None);
    assert_eq!(GameType::from_int(11), None);
    assert_eq!(GameType::from_int(15), None);
    assert_eq!(GameType::from_int(100), None);
}

#[test]
fn test_int_round_trip_all_variants() {
    for (variant, _, _, _) in ALL_VARIANTS {
        assert_eq!(GameType::from_int(variant.to_int()), Some(variant));
    }
}

#[test]
fn test_display_all_variants() {
    for (variant, _, display, _) in ALL_VARIANTS {
        assert_eq!(
            format!("{variant}"),
            display,
            "{variant:?} Display mismatch"
        );
    }
}

#[test]
fn test_label_all_variants() {
    for (variant, _, _, label) in ALL_VARIANTS {
        assert_eq!(variant.label(), label, "{variant:?} label mismatch");
    }
}

#[test]
fn test_from_str_numeric() {
    for (variant, code, _, _) in ALL_VARIANTS {
        assert_eq!(
            code.to_string().parse::<GameType>(),
            Ok(variant),
            "numeric parse for {code} mismatch"
        );
    }
}

#[test]
fn test_from_str_display_name() {
    for (variant, _, display, _) in ALL_VARIANTS {
        assert_eq!(
            display.parse::<GameType>(),
            Ok(variant),
            "display-name parse for {display:?} mismatch"
        );
    }
}

#[test]
fn test_from_str_label() {
    for (variant, _, _, label) in ALL_VARIANTS {
        assert_eq!(
            label.parse::<GameType>(),
            Ok(variant),
            "label parse for {label:?} mismatch"
        );
    }
}

#[test]
fn test_from_str_alternate_aliases() {
    // Aliases beyond the canonical display name / label, mirroring Go's
    // GameTypeFromString exactly (PascalCase variants and Go's chosen
    // hyphen-free forms).
    assert_eq!(
        "RegularSeason".parse::<GameType>(),
        Ok(GameType::RegularSeason)
    );
    assert_eq!("AllStar".parse::<GameType>(), Ok(GameType::AllStar));
    assert_eq!("WorldCup".parse::<GameType>(), Ok(GameType::WorldCup));
    assert_eq!(
        "WorldCup2004".parse::<GameType>(),
        Ok(GameType::WorldCup2004)
    );
    assert_eq!(
        "WorldCupPreTournament".parse::<GameType>(),
        Ok(GameType::WorldCupPreTournament)
    );
    assert_eq!("Young Stars".parse::<GameType>(), Ok(GameType::YoungStars));
    assert_eq!(
        "PWHLShowcase".parse::<GameType>(),
        Ok(GameType::PwhlShowcase)
    );
    assert_eq!("LockoutLost".parse::<GameType>(), Ok(GameType::LockoutLost));
    assert_eq!("CanadaCup".parse::<GameType>(), Ok(GameType::CanadaCup));
    assert_eq!(
        "ExhibitionOverseas".parse::<GameType>(),
        Ok(GameType::ExhibitionOverseas)
    );
    assert_eq!(
        "WomensAllStar".parse::<GameType>(),
        Ok(GameType::WomensAllStar)
    );
    assert_eq!(
        "4NationsFaceOff".parse::<GameType>(),
        Ok(GameType::FourNations)
    );
}

#[test]
fn test_from_str_unknown() {
    let err = "bogus".parse::<GameType>().unwrap_err();
    assert_eq!(err.enum_name, ENUM_NAME);
    assert_eq!(err.value, "bogus");
}

#[test]
fn test_serialize_all_variants() {
    for (variant, code, _, _) in ALL_VARIANTS {
        assert_eq!(
            serde_json::to_string(&variant).unwrap(),
            code.to_string(),
            "{variant:?} serialize mismatch"
        );
    }
}

#[test]
fn test_deserialize_int_all_variants() {
    for (variant, code, _, _) in ALL_VARIANTS {
        assert_eq!(
            serde_json::from_str::<GameType>(&code.to_string()).unwrap(),
            variant,
            "deserialize int {code} mismatch"
        );
    }
}

#[test]
fn test_deserialize_string_numeric() {
    for (variant, code, _, _) in ALL_VARIANTS {
        let json = format!("\"{code}\"");
        assert_eq!(
            serde_json::from_str::<GameType>(&json).unwrap(),
            variant,
            "deserialize numeric string {code} mismatch"
        );
    }
}

#[test]
fn test_deserialize_string_label() {
    for (variant, _, _, label) in ALL_VARIANTS {
        let json = format!("\"{label}\"");
        assert_eq!(
            serde_json::from_str::<GameType>(&json).unwrap(),
            variant,
            "deserialize label {label:?} mismatch"
        );
    }
}

#[test]
fn test_deserialize_string_display_name() {
    let json = "\"World Cup 2004\"";
    assert_eq!(
        serde_json::from_str::<GameType>(json).unwrap(),
        GameType::WorldCup2004
    );
}

#[test]
fn test_deserialize_unknown_int() {
    let result = serde_json::from_str::<GameType>("5");
    assert!(result.is_err());
    let message = result.unwrap_err().to_string();
    assert!(
        message.contains("game type") && message.contains('5'),
        "message missing enum name or value: {message}"
    );
}

/// Integers outside `i32` whose low 32 bits are a valid code (2^32 + 2
/// truncates to `2`) must not deserialize as that code.
#[test]
fn test_deserialize_out_of_range_int_is_unknown() {
    let cases = [
        "4294967298".to_string(),
        u64::MAX.to_string(),
        i64::MIN.to_string(),
    ];
    for json in cases {
        let message = serde_json::from_str::<GameType>(&json)
            .unwrap_err()
            .to_string();
        let expected = format!("invalid game type: \"{json}\"");
        assert!(message.starts_with(&expected), "{json}: got {message}");
    }
}

#[test]
fn test_deserialize_unknown_string() {
    let result = serde_json::from_str::<GameType>("\"not-a-game-type\"");
    assert!(result.is_err());
    let message = result.unwrap_err().to_string();
    assert!(
        message.contains("game type") && message.contains("not-a-game-type"),
        "message missing enum name or value: {message}"
    );
}

#[test]
fn test_roundtrip() {
    for (variant, _, _, _) in ALL_VARIANTS {
        let serialized = serde_json::to_string(&variant).unwrap();
        let deserialized: GameType = serde_json::from_str(&serialized).unwrap();
        assert_eq!(variant, deserialized);
    }
}

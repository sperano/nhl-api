use super::*;

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

#[test]
fn test_season_parse_non_ascii_does_not_panic() {
    // 8 bytes, but byte 4 falls inside the two-byte 'é'.
    assert_eq!(
        Season::parse("abcé123"),
        Err(SeasonError::InvalidFormat("abcé123".to_string()))
    );
    assert!(Season::parse("2023é24").is_err());
    assert!(Season::parse("2023-202é").is_err());
}

#[test]
fn test_season_serde_non_ascii_string_is_error() {
    assert!(serde_json::from_str::<Season>("\"abcé123\"").is_err());
}

#[test]
fn test_season_serde_integer_above_i64_max_is_error() {
    let above_i64_max = u64::try_from(i64::MAX).unwrap() + 1;
    let err = serde_json::from_str::<Season>(&above_i64_max.to_string()).unwrap_err();
    assert!(
        err.to_string()
            .starts_with(&format!("invalid season integer: {above_i64_max}")),
        "unexpected error: {err}"
    );
}

#[test]
fn test_game_date_hash_matches_eq() {
    use std::collections::HashSet;
    let day = date(2024, 1, 15);
    let set: HashSet<GameDate> = [GameDate::Date(day), GameDate::Date(day), GameDate::Now]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
}

#[test]
fn test_season_parse_requires_four_digit_years() {
    for input in [
        "+202+203",
        "+2023-+2024",
        "02023-2024",
        "2023-02024",
        "999-1000",
    ] {
        assert!(
            Season::parse(input).is_err(),
            "{input:?} should be rejected"
        );
    }
}

#[test]
fn test_season_parse_out_of_range_years() {
    assert_eq!(
        Season::parse("65535-65535"),
        Err(SeasonError::InvalidFormat("65535-65535".to_string()))
    );
    assert_eq!(
        Season::parse("09991000"),
        Err(SeasonError::YearOutOfRange {
            start: 999,
            end: 1000,
        })
    );
}

#[test]
fn test_season_from_years_rejects_out_of_range() {
    assert_eq!(
        Season::from_years(65535, 65535),
        Err(SeasonError::YearOutOfRange {
            start: 65535,
            end: 65535,
        })
    );
    assert_eq!(
        Season::from_years(9999, 10000),
        Err(SeasonError::YearOutOfRange {
            start: 9999,
            end: 10000,
        })
    );
    assert!(Season::from_years(999, 1000).is_err());
    assert!(Season::from_years(0, 0).is_err());
}

#[test]
fn test_season_from_years_bounds_round_trip() {
    for (start, end) in [(1000, 1000), (1000, 1001), (9998, 9999), (9999, 9999)] {
        let season = Season::from_years(start, end).unwrap();
        assert_eq!(season.to_api_string().len(), 2 * SEASON_YEAR_DIGITS);
        assert_eq!(Season::try_from(season.id()).unwrap(), season);
        let json = serde_json::to_string(&season).unwrap();
        assert_eq!(serde_json::from_str::<Season>(&json).unwrap(), season);
    }
}

#[test]
fn test_season_for_date_before_october_is_previous_season() {
    assert_eq!(Season::for_date(date(2024, 9, 30)), Season::new(2023));
    assert_eq!(Season::for_date(date(2024, 1, 1)), Season::new(2023));
}

#[test]
fn test_season_for_date_from_october_is_new_season() {
    assert_eq!(Season::for_date(date(2024, 10, 1)), Season::new(2024));
    assert_eq!(Season::for_date(date(2024, 12, 31)), Season::new(2024));
}

#[test]
fn test_season_try_from_end_half_below_years_is_invalid_integer() {
    // Inside 10001000..=99999999, but the end half (0500) is not a valid year.
    assert_eq!(
        Season::try_from(99_990_500_i64),
        Err(SeasonError::InvalidInteger(99_990_500))
    );
    assert_eq!(
        Season::try_from(10_500_000_i64),
        Err(SeasonError::InvalidInteger(10_500_000))
    );
}

#[test]
fn test_season_try_from_halves_outside_u16_are_invalid_integer() {
    // Start half 70000 does not fit a u16 year; negative ids fit neither.
    assert_eq!(
        Season::try_from(700_002_000_i64),
        Err(SeasonError::InvalidInteger(700_002_000))
    );
    assert_eq!(
        Season::try_from(i64::MIN),
        Err(SeasonError::InvalidInteger(i64::MIN))
    );
    assert_eq!(
        Season::try_from(i32::MIN),
        Err(SeasonError::InvalidInteger(i64::from(i32::MIN)))
    );
}

#[test]
#[should_panic(expected = "a current-era year fits in u16")]
fn test_season_for_date_negative_year_panics() {
    Season::for_date(date(-1, 10, 1));
}

#[test]
fn test_season_try_from_gap_year_is_invalid_years() {
    assert_eq!(
        Season::try_from(20_232_025_i64),
        Err(SeasonError::InvalidYears {
            start: 2023,
            end: 2025
        })
    );
}

#[test]
fn test_game_date_to_api_month_string() {
    assert_eq!(GameDate::Now.to_api_month_string(), "now");
    assert_eq!(
        GameDate::Date(date(2026, 10, 21)).to_api_month_string(),
        "2026-10"
    );
    assert_eq!(
        GameDate::Date(date(1917, 1, 31)).to_api_month_string(),
        "1917-01"
    );
}

#[test]
fn test_game_date_now() {
    let date = GameDate::Now;
    assert_eq!(date.to_api_string(), "now");
}

#[test]
fn test_game_date_specific() {
    let date = GameDate::from_ymd(2024, 10, 19).unwrap();
    assert_eq!(date.to_api_string(), "2024-10-19");
}

#[test]
fn test_game_date_from_str() {
    let date: GameDate = "2024-10-19".parse().unwrap();
    assert_eq!(date.to_api_string(), "2024-10-19");

    let now: GameDate = "now".parse().unwrap();
    assert_eq!(now, GameDate::Now);
}

#[test]
fn test_game_date_from_str_trait() {
    // Test using the FromStr trait via .parse()
    let date: GameDate = "2024-10-19".parse().unwrap();
    assert_eq!(date.to_api_string(), "2024-10-19");

    let now: GameDate = "now".parse().unwrap();
    assert_eq!(now, GameDate::Now);
    assert_eq!(now.to_api_string(), "now");
}

#[test]
fn test_game_date_today() {
    let date = GameDate::today();
    match date {
        GameDate::Date(_) => {} // Success
        GameDate::Now => panic!("today() should return a specific date"),
    }
}

#[test]
fn test_season_to_string() {
    let season = Season::new(2023);
    assert_eq!(season.to_api_string(), "20232024");
    assert_eq!(season.end_year(), 2024);
}

#[test]
fn test_season_from_str_valid() {
    let season = Season::from_str("20232024").unwrap();
    assert_eq!(season.start_year(), 2023);
    assert_eq!(season.end_year(), 2024);

    // Invalid formats should return Err
    assert!(Season::from_str("2023").is_err());
    assert!(Season::from_str("20232025").is_err()); // Gap year
}

#[test]
fn test_season_from_str_hyphenated() {
    let season = Season::from_str("2023-2024").unwrap();
    assert_eq!(season.start_year(), 2023);
    assert_eq!(season.end_year(), 2024);
    assert_eq!(season.to_api_string(), "20232024");
}

#[test]
fn test_season_from_years_valid() {
    let season = Season::from_years(2023, 2024).unwrap();
    assert_eq!(season.start_year(), 2023);
    assert_eq!(season.to_api_string(), "20232024");
}

#[test]
fn test_season_from_years_rejects_gap() {
    // A two-year gap is neither a same-year nor a cross-year season.
    assert_eq!(
        Season::from_years(2023, 2025),
        Err(SeasonError::InvalidYears {
            start: 2023,
            end: 2025,
        })
    );
    // End before start is also rejected.
    assert!(Season::from_years(2024, 2023).is_err());
}

#[test]
fn test_season_single_year_construction() {
    // The 2004 World Cup is encoded as 20042004 (end == start).
    let season = Season::from_years(2004, 2004).unwrap();
    assert_eq!(season.start_year(), 2004);
    assert_eq!(season.end_year(), 2004);
    assert_eq!(season.to_api_string(), "20042004");
    assert_eq!(format!("{season}"), "2004-2004");

    let parsed = Season::from_str("20042004").unwrap();
    assert_eq!(parsed, season);

    // Round-trip through the id/TryFrom path.
    assert_eq!(season.id(), 20042004);
    assert_eq!(Season::try_from(season.id()).unwrap(), season);
}

#[test]
fn test_season_covid_20202021() {
    // The 2020-21 season was played entirely in 2021 but keeps a cross-year
    // id; its derived values must be identical to any normal season.
    let covid = Season::from_str("20202021").unwrap();
    assert_eq!(covid.start_year(), 2020);
    assert_eq!(covid.end_year(), 2021);
    assert_eq!(covid, Season::new(2020));
    assert_eq!(covid.to_api_string(), "20202021");
    assert_eq!(format!("{covid}"), "2020-2021");
    assert_eq!(covid.short_label(), "2020-21");
    assert_eq!(covid.id(), 20202021);
}

#[test]
fn test_season_id_and_conversions() {
    let season = Season::new(2023);
    assert_eq!(season.id(), 20232024);
    assert_eq!(i32::from(season), 20232024);
    assert_eq!(i64::from(season), 20232024_i64);
}

#[test]
fn test_season_short_label() {
    assert_eq!(Season::new(2023).short_label(), "2023-24");
    assert_eq!(Season::new(1999).short_label(), "1999-00");
    assert_eq!(Season::new(2009).short_label(), "2009-10");
}

#[test]
fn test_season_display_vs_api_string() {
    let season = Season::new(2023);
    assert_eq!(format!("{season}"), "2023-2024");
    assert_eq!(season.to_api_string(), "20232024");
}

#[test]
fn test_season_current() {
    let season = Season::current();
    // Just verify it returns a plausible recent season without panicking.
    assert!(season.start_year() >= 2024);
}

#[test]
fn test_game_date_from_date() {
    let naive_date = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
    let game_date = GameDate::from_date(naive_date);
    assert_eq!(game_date.to_api_string(), "2024-03-15");
}

#[test]
fn test_game_date_default() {
    let default_date = GameDate::default();
    assert_eq!(default_date, GameDate::Now);
    assert_eq!(default_date.to_api_string(), "now");
}

#[test]
fn test_game_date_from_naive_date() {
    let naive_date = NaiveDate::from_ymd_opt(2024, 12, 25).unwrap();
    let game_date: GameDate = naive_date.into();
    assert_eq!(game_date.to_api_string(), "2024-12-25");
}

#[test]
fn test_game_date_display() {
    let now = GameDate::Now;
    assert_eq!(format!("{now}"), "now");

    // Use different month and day values to verify correct ordering (YYYY-MM-DD)
    let date = GameDate::from_ymd(2024, 3, 15).unwrap();
    assert_eq!(format!("{date}"), "2024-03-15");
}

#[test]
fn test_game_date_from_ymd_invalid() {
    // Invalid month
    assert!(GameDate::from_ymd(2024, 13, 1).is_none());

    // Invalid day
    assert!(GameDate::from_ymd(2024, 2, 30).is_none());

    // Invalid day for month
    assert!(GameDate::from_ymd(2024, 4, 31).is_none());

    // Day 0
    assert!(GameDate::from_ymd(2024, 1, 0).is_none());

    // Month 0
    assert!(GameDate::from_ymd(2024, 0, 1).is_none());
}

#[test]
fn test_game_date_from_str_invalid() {
    // Invalid format
    assert!("2024/10/19".parse::<GameDate>().is_err());
    assert!("10-19-2024".parse::<GameDate>().is_err());
    assert!("2024-10".parse::<GameDate>().is_err());
    assert!("".parse::<GameDate>().is_err());
    assert!("not-a-date".parse::<GameDate>().is_err());

    // Invalid date values
    assert!("2024-13-01".parse::<GameDate>().is_err());
    assert!("2024-02-30".parse::<GameDate>().is_err());
}

#[test]
fn test_game_date_equality() {
    let date1 = GameDate::from_ymd(2024, 10, 19).unwrap();
    let date2 = GameDate::from_ymd(2024, 10, 19).unwrap();
    let date3 = GameDate::from_ymd(2024, 10, 20).unwrap();

    assert_eq!(date1, date2);
    assert_ne!(date1, date3);
    assert_ne!(date1, GameDate::Now);

    let now1 = GameDate::Now;
    let now2 = GameDate::Now;
    assert_eq!(now1, now2);
}

#[test]
fn test_season_display() {
    let season = Season::new(2023);
    assert_eq!(format!("{season}"), "2023-2024");

    let season2 = Season::new(2019);
    assert_eq!(format!("{season2}"), "2019-2020");
}

#[test]
fn test_season_from_str_edge_cases() {
    // Empty string
    assert!(Season::from_str("").is_err());

    // Too short
    assert!(Season::from_str("2023").is_err());
    assert!(Season::from_str("202324").is_err());

    // Too long
    assert!(Season::from_str("202320240").is_err());

    // Non-numeric characters
    assert!(Season::from_str("abcd efgh").is_err());
    assert!(Season::from_str("2023abcd").is_err());

    // Gap years
    assert!(Season::from_str("20232025").is_err());
    assert!(Season::from_str("20242023").is_err());

    // Single-year season is now valid (end == start)
    let single = Season::from_str("20232023").unwrap();
    assert_eq!(single.start_year(), 2023);
    assert_eq!(single.end_year(), 2023);

    // Valid edge cases
    let season = Season::from_str("19992000").unwrap();
    assert_eq!(season.start_year(), 1999);

    let season = Season::from_str("20502051").unwrap();
    assert_eq!(season.start_year(), 2050);
}

#[test]
fn test_add_days_with_specific_date() {
    let date = GameDate::from_ymd(2024, 10, 19).unwrap();

    // Add positive days
    let future = date.add_days(5);
    assert_eq!(future.to_api_string(), "2024-10-24");

    // Add negative days (subtract)
    let past = date.add_days(-5);
    assert_eq!(past.to_api_string(), "2024-10-14");

    // Add zero days
    let same = date.add_days(0);
    assert_eq!(same.to_api_string(), "2024-10-19");
}

#[test]
fn test_add_days_across_month_boundary() {
    let date = GameDate::from_ymd(2024, 10, 30).unwrap();

    // Cross into next month
    let next_month = date.add_days(5);
    assert_eq!(next_month.to_api_string(), "2024-11-04");

    // Cross into previous month
    let date2 = GameDate::from_ymd(2024, 11, 3).unwrap();
    let prev_month = date2.add_days(-5);
    assert_eq!(prev_month.to_api_string(), "2024-10-29");
}

#[test]
fn test_add_days_across_year_boundary() {
    let date = GameDate::from_ymd(2024, 12, 30).unwrap();

    // Cross into next year
    let next_year = date.add_days(5);
    assert_eq!(next_year.to_api_string(), "2025-01-04");

    // Cross into previous year
    let date2 = GameDate::from_ymd(2025, 1, 3).unwrap();
    let prev_year = date2.add_days(-5);
    assert_eq!(prev_year.to_api_string(), "2024-12-29");
}

#[test]
fn test_add_days_leap_year() {
    // 2024 is a leap year
    let date = GameDate::from_ymd(2024, 2, 28).unwrap();

    // February 29 exists in 2024
    let leap_day = date.add_days(1);
    assert_eq!(leap_day.to_api_string(), "2024-02-29");

    let march_1 = date.add_days(2);
    assert_eq!(march_1.to_api_string(), "2024-03-01");

    // 2023 is not a leap year
    let date_2023 = GameDate::from_ymd(2023, 2, 28).unwrap();
    let march_1_2023 = date_2023.add_days(1);
    assert_eq!(march_1_2023.to_api_string(), "2023-03-01");
}

#[test]
fn test_add_days_with_now() {
    // Note: This test is time-dependent but should work
    // We're just verifying that "now" gets converted to a date
    let now = GameDate::Now;
    let future = now.add_days(7);

    // Should return a Date variant, not Now
    match future {
        GameDate::Date(_) => {} // Success
        GameDate::Now => panic!("add_days(7) on Now should return a specific date"),
    }

    // Verify the format is a date string
    let future_str = future.to_api_string();
    assert_ne!(future_str, "now");
    assert!(future_str.contains('-')); // Should be YYYY-MM-DD format
}

#[test]
fn test_add_days_large_values() {
    let date = GameDate::from_ymd(2024, 1, 1).unwrap();

    // Add a full year (2024 is a leap year with 366 days)
    let next_year = date.add_days(366);
    assert_eq!(next_year.to_api_string(), "2025-01-01");

    // Subtract a full year (365 days takes us back to Jan 1, 2023)
    let prev_year = date.add_days(-365);
    assert_eq!(prev_year.to_api_string(), "2023-01-01");

    // Add multiple years (365 * 5 = 1825 days from 2024-01-01)
    // 2024 has 366 days (leap year), others have 365
    // Result is 2028-12-30
    let far_future = date.add_days(365 * 5);
    assert_eq!(far_future.to_api_string(), "2028-12-30");
}

#[test]
fn test_add_days_chaining() {
    let date = GameDate::from_ymd(2024, 10, 15).unwrap();

    // Chain multiple add_days calls
    let result = date.add_days(5).add_days(3).add_days(-2);
    assert_eq!(result.to_api_string(), "2024-10-21");

    // Should be equivalent to adding all at once
    let direct = date.add_days(6);
    assert_eq!(result.to_api_string(), direct.to_api_string());
}

#[test]
fn test_season_try_from_i32() {
    let season = Season::try_from(20232024_i32).unwrap();
    assert_eq!(season.start_year(), 2023);
    assert_eq!(season.end_year(), 2024);

    let early = Season::try_from(19171918_i32).unwrap();
    assert_eq!(early.start_year(), 1917);

    let future = Season::try_from(20502051_i32).unwrap();
    assert_eq!(future.start_year(), 2050);
}

#[test]
fn test_season_try_from_i64() {
    let season = Season::try_from(20232024_i64).unwrap();
    assert_eq!(season.start_year(), 2023);
    assert_eq!(season.end_year(), 2024);

    // i32 and i64 paths agree.
    assert_eq!(
        Season::try_from(20232024_i32).unwrap(),
        Season::try_from(20232024_i64).unwrap()
    );
}

#[test]
fn test_season_try_from_range_rejection() {
    // Below the YYYYYYYY range.
    assert_eq!(
        Season::try_from(2023_i32),
        Err(SeasonError::InvalidInteger(2023))
    );
    // Eight digits, but the end-year half is below the valid years.
    assert_eq!(
        Season::try_from(10_000_999_i64),
        Err(SeasonError::InvalidInteger(10_000_999))
    );
    assert!(Season::try_from(10_001_000_i64).is_ok());
    assert!(Season::try_from(99_999_999_i64).is_ok());
    // Above the range.
    assert!(Season::try_from(202320240_i64).is_err());
    // Negative.
    assert!(Season::try_from(-20232024_i64).is_err());
    // In range but a gap year routes through from_years and fails.
    assert!(Season::try_from(20232025_i32).is_err());
}

#[test]
fn test_season_serde_integer() {
    let season = Season::new(2023);
    let json = serde_json::to_string(&season).unwrap();
    assert_eq!(json, "20232024");

    let de: Season = serde_json::from_str("20232024").unwrap();
    assert_eq!(de, season);
}

#[test]
fn test_season_serde_string_api_form() {
    let de: Season = serde_json::from_str("\"20232024\"").unwrap();
    assert_eq!(de, Season::new(2023));
}

#[test]
fn test_season_serde_string_hyphenated_form() {
    let de: Season = serde_json::from_str("\"2023-2024\"").unwrap();
    assert_eq!(de, Season::new(2023));
}

#[test]
fn test_season_serde_round_trip() {
    let season = Season::from_str("20242025").unwrap();
    let json = serde_json::to_string(&season).unwrap();
    let de: Season = serde_json::from_str(&json).unwrap();
    assert_eq!(de, season);
}

#[test]
fn test_season_serde_rejects_invalid() {
    // Out-of-range integer.
    assert!(serde_json::from_str::<Season>("2023").is_err());
    // Gap-year string.
    assert!(serde_json::from_str::<Season>("\"20232025\"").is_err());
    // Non-numeric string.
    assert!(serde_json::from_str::<Season>("\"nope\"").is_err());
}

#[test]
fn test_season_from_u16() {
    // Standard starting year
    let season: Season = 2023_u16.into();
    assert_eq!(season.start_year(), 2023);
    assert_eq!(season.end_year(), 2024);
    assert_eq!(season.to_api_string(), "20232024");

    // Earlier year
    let season: Season = 1999_u16.into();
    assert_eq!(season.start_year(), 1999);

    // Verify it's equivalent to Season::new
    let from_new = Season::new(2023);
    let from_u16: Season = 2023_u16.into();
    assert_eq!(from_new, from_u16);
}

#[test]
fn test_season_hash() {
    use std::collections::HashSet;

    let season1 = Season::new(2023);
    let season2 = Season::new(2023);
    let season3 = Season::new(2024);

    let mut set = HashSet::new();
    set.insert(season1);
    set.insert(season2); // Should not add duplicate
    set.insert(season3);

    assert_eq!(set.len(), 2);
    assert!(set.contains(&Season::new(2023)));
    assert!(set.contains(&Season::new(2024)));
    assert!(!set.contains(&Season::new(2022)));
}

#[test]
fn test_season_copy() {
    let season1 = Season::new(2023);
    let season2 = season1; // Copy, not move

    // Both should still be usable
    assert_eq!(season1.start_year(), 2023);
    assert_eq!(season2.start_year(), 2023);
    assert_eq!(season1, season2);
}

#[test]
fn test_season_eq() {
    let season1 = Season::new(2023);
    let season2 = Season::new(2023);
    let season3 = Season::new(2024);

    // Test Eq (reflexive, symmetric, transitive)
    assert_eq!(season1, season1); // Reflexive
    assert_eq!(season1, season2); // Symmetric
    assert_eq!(season2, season1);
    assert_ne!(season1, season3);
    assert_ne!(season3, season1);
}

#[test]
fn test_season_parse_non_numeric() {
    // Non-numeric in first half
    assert!(Season::parse("abcd2024").is_err());

    // Non-numeric in second half
    assert!(Season::parse("2023abcd").is_err());

    // Hyphenated but non-numeric halves
    assert!(Season::parse("2023/024").is_err());

    // Spaces
    assert!(Season::parse("2023 024").is_err());
    assert!(Season::parse(" 2032024").is_err());
}

#[test]
fn test_game_date_clone() {
    let date = GameDate::from_ymd(2024, 10, 19).unwrap();
    let cloned = date;

    assert_eq!(date, cloned);
    assert_eq!(date.to_api_string(), cloned.to_api_string());

    let now = GameDate::Now;
    let now_cloned = now;
    assert_eq!(now, now_cloned);
}

#[test]
fn test_game_date_debug() {
    let date = GameDate::from_ymd(2024, 10, 19).unwrap();
    let debug_str = format!("{date:?}");
    assert!(debug_str.contains("Date"));
    assert!(debug_str.contains("2024"));

    let now = GameDate::Now;
    let debug_str = format!("{now:?}");
    assert_eq!(debug_str, "Now");
}

#[test]
fn test_season_debug() {
    let season = Season::new(2023);
    let debug_str = format!("{season:?}");
    assert!(debug_str.contains("Season"));
    assert!(debug_str.contains("2023"));
}

#[test]
#[allow(clippy::clone_on_copy)]
fn test_season_clone() {
    let season = Season::new(2023);
    let cloned = season.clone();

    assert_eq!(season, cloned);
    assert_eq!(season.start_year(), cloned.start_year());
}

#[test]
fn test_season_parse_boundary_years() {
    // Years below 1000 have no YYYYYYYY id.
    assert!(Season::parse("00000001").is_err());
    assert!(Season::parse("10001001").is_ok());

    // 99999999 is now a valid single-calendar-year season (end == start).
    let single = Season::parse("99999999").unwrap();
    assert_eq!(single.start_year(), 9999);
    assert_eq!(single.end_year(), 9999);

    // Valid high cross-year season.
    let season = Season::parse("99989999").unwrap();
    assert_eq!(season.start_year(), 9998);
}

#[test]
fn test_game_date_as_date_now_variant() {
    // This tests the as_date method indirectly through add_days
    // when starting from Now
    let now = GameDate::Now;
    let tomorrow = now.add_days(1);
    let yesterday_from_tomorrow = tomorrow.add_days(-1);

    // The dates should match (both resolve to "today")
    let today = GameDate::today();
    assert_eq!(
        yesterday_from_tomorrow.to_api_string(),
        today.to_api_string()
    );
}

#[test]
fn test_season_from_years_equivalence() {
    // Verify from_years produces same result as new
    let from_years = Season::from_years(2023, 2024).unwrap();
    let from_new = Season::new(2023);

    assert_eq!(from_years, from_new);
    assert_eq!(from_years.start_year(), from_new.start_year());
    assert_eq!(from_years.end_year(), from_new.end_year());
}

#[test]
fn test_game_date_today_no_panic() {
    // today() must not panic; avoid asserting the wall-clock value itself
    // (a midnight-crossing test run would make an exact assertion flaky).
    let today = GameDate::today();
    assert!(matches!(today, GameDate::Date(_)));
}

#[test]
fn test_season_current_no_panic() {
    // current() must not panic and must always produce a conventional
    // cross-year season; avoid asserting the wall-clock year itself.
    let season = Season::current();
    assert_eq!(season.end_year(), season.start_year() + 1);
}

#[test]
fn test_game_date_serde_round_trip_now() {
    let date = GameDate::Now;
    let json = serde_json::to_string(&date).unwrap();
    assert_eq!(json, "\"now\"");

    let de: GameDate = serde_json::from_str(&json).unwrap();
    assert_eq!(de, date);
}

#[test]
fn test_game_date_serde_round_trip_date() {
    let date = GameDate::from_ymd(2024, 10, 19).unwrap();
    let json = serde_json::to_string(&date).unwrap();
    assert_eq!(json, "\"2024-10-19\"");

    let de: GameDate = serde_json::from_str(&json).unwrap();
    assert_eq!(de, date);
}

#[test]
fn test_game_date_serde_rejects_invalid_month() {
    // Month 13 doesn't exist; chrono's parser rejects it, and that
    // rejection should surface as a deserialize error.
    assert!(serde_json::from_str::<GameDate>("\"2024-13-40\"").is_err());
}

#[test]
fn test_game_date_serde_rejects_zero_month_and_day() {
    // Month/day 00 are not valid calendar values.
    assert!(serde_json::from_str::<GameDate>("\"2024-00-00\"").is_err());
}

#[test]
fn test_game_date_serde_rejects_non_string() {
    assert!(serde_json::from_str::<GameDate>("12345").is_err());
}

#[test]
fn test_game_date_serde_rejects_garbage_string() {
    assert!(serde_json::from_str::<GameDate>("\"not-a-date\"").is_err());
}

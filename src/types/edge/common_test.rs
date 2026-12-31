use super::*;
use crate::test_support::date;

/// Asserts a type deserializes from an empty JSON object into its
/// `Default` value — the invariant every Edge struct must uphold so the
/// path-contract tests (which mock `200 {}`) work for all endpoints.
fn assert_empty_object_deserializes<T>()
where
    T: serde::de::DeserializeOwned + Default + PartialEq + std::fmt::Debug,
{
    let value: T = serde_json::from_str("{}").expect("must deserialize from {}");
    assert_eq!(value, T::default(), "{{}} must equal Default");
}

/// Serializes then deserializes `value`, asserting it survives unchanged.
fn assert_round_trip<T>(value: &T)
where
    T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).expect("serialize");
    let back: T = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(*value, back, "round-trip mismatch");
}

fn sample_overlay() -> EdgeOverlay {
    EdgeOverlay {
        player: EdgeOverlayPlayer {
            first_name: LocalizedString {
                default: "Connor".to_string(),
            },
            last_name: LocalizedString {
                default: "McDavid".to_string(),
            },
        },
        game_date: date("2024-04-15"),
        away_team: EdgeOverlayTeam {
            abbrev: "CGY".to_string(),
            score: 2,
        },
        home_team: EdgeOverlayTeam {
            abbrev: "EDM".to_string(),
            score: 4,
        },
        game_outcome: None,
        period_descriptor: PeriodDescriptor::default(),
        time_in_period: "12:34".to_string(),
        game_type: 2,
    }
}

fn sample_team_info() -> EdgeTeamInfo {
    EdgeTeamInfo {
        id: 22,
        common_name: LocalizedString {
            default: "Oilers".to_string(),
        },
        place_name_with_preposition: LocalizedString {
            default: "Edmonton".to_string(),
        },
        abbrev: "EDM".to_string(),
        team_logo: EdgeTeamLogo {
            light: "l".to_string(),
            dark: "d".to_string(),
        },
        slug: "edmonton-oilers".to_string(),
        conference: "W".to_string(),
        division: "P".to_string(),
        wins: 50,
        losses: 25,
        ot_losses: 7,
        games_played: 82,
        points: 107,
    }
}

// ----- deserialize-from-`{}` guard, one per shared struct -----

#[test]
fn test_edge_measurement_empty_object() {
    assert_empty_object_deserializes::<EdgeMeasurement>();
}

#[test]
fn test_edge_measurement_with_overlay_empty_object() {
    assert_empty_object_deserializes::<EdgeMeasurementWithOverlay>();
}

#[test]
fn test_edge_percentile_stat_empty_object() {
    assert_empty_object_deserializes::<EdgePercentileStat>();
}

#[test]
fn test_edge_percentile_stat_with_overlay_empty_object() {
    assert_empty_object_deserializes::<EdgePercentileStatWithOverlay>();
}

#[test]
fn test_edge_count_league_avg_empty_object() {
    assert_empty_object_deserializes::<EdgeCountLeagueAvg>();
}

#[test]
fn test_edge_count_percentile_stat_empty_object() {
    assert_empty_object_deserializes::<EdgeCountPercentileStat>();
}

#[test]
fn test_edge_rank_stat_empty_object() {
    assert_empty_object_deserializes::<EdgeRankStat>();
}

#[test]
fn test_edge_rank_stat_with_overlay_empty_object() {
    assert_empty_object_deserializes::<EdgeRankStatWithOverlay>();
}

#[test]
fn test_edge_overlay_empty_object() {
    assert_empty_object_deserializes::<EdgeOverlay>();
}

#[test]
fn test_edge_overlay_player_empty_object() {
    assert_empty_object_deserializes::<EdgeOverlayPlayer>();
}

#[test]
fn test_edge_overlay_team_empty_object() {
    assert_empty_object_deserializes::<EdgeOverlayTeam>();
}

#[test]
fn test_edge_season_availability_empty_object() {
    assert_empty_object_deserializes::<EdgeSeasonAvailability>();
}

#[test]
fn test_edge_team_logo_empty_object() {
    assert_empty_object_deserializes::<EdgeTeamLogo>();
}

#[test]
fn test_edge_team_info_empty_object() {
    assert_empty_object_deserializes::<EdgeTeamInfo>();
}

#[test]
fn test_edge_skater_player_empty_object() {
    assert_empty_object_deserializes::<EdgeSkaterPlayer>();
}

#[test]
fn test_edge_goalie_player_empty_object() {
    assert_empty_object_deserializes::<EdgeGoaliePlayer>();
}

#[test]
fn test_edge_comparison_shot_speed_details_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonShotSpeedDetails>();
}

#[test]
fn test_edge_comparison_skating_speed_details_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonSkatingSpeedDetails>();
}

#[test]
fn test_edge_comparison_skating_distance_details_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonSkatingDistanceDetails>();
}

#[test]
fn test_edge_comparison_zone_time_details_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonZoneTimeDetails>();
}

#[test]
fn test_edge_comparison_shot_location_detail_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonShotLocationDetail>();
}

#[test]
fn test_edge_comparison_shot_location_total_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonShotLocationTotal>();
}

#[test]
fn test_edge_comparison_distance_last10_entry_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonDistanceLast10Entry>();
}

#[test]
fn test_edge_comparison_zone_starts_empty_object() {
    assert_empty_object_deserializes::<EdgeComparisonZoneStarts>();
}

#[test]
fn test_edge_leader_shot_location_empty_object() {
    assert_empty_object_deserializes::<EdgeLeaderShotLocation>();
}

// ----- round-trip of each shared struct with representative data -----

#[test]
fn test_edge_measurement_round_trip() {
    assert_round_trip(&EdgeMeasurement {
        imperial: 100.0,
        metric: 160.9,
    });
}

#[test]
fn test_edge_measurement_with_overlay_round_trip() {
    assert_round_trip(&EdgeMeasurementWithOverlay {
        imperial: 98.5,
        metric: 158.5,
        overlay: Some(sample_overlay()),
    });
}

#[test]
fn test_edge_percentile_stat_round_trip() {
    assert_round_trip(&EdgePercentileStat {
        imperial: 400.0,
        metric: 643.7,
        percentile: 0.8,
        league_avg: EdgeMeasurement {
            imperial: 380.0,
            metric: 611.5,
        },
    });
}

#[test]
fn test_edge_percentile_stat_with_overlay_round_trip() {
    assert_round_trip(&EdgePercentileStatWithOverlay {
        imperial: 100.0,
        metric: 160.9,
        percentile: 0.85,
        league_avg: EdgeMeasurement {
            imperial: 90.0,
            metric: 144.8,
        },
        overlay: Some(sample_overlay()),
    });
}

#[test]
fn test_edge_count_league_avg_round_trip() {
    assert_round_trip(&EdgeCountLeagueAvg { value: 90.5 });
}

#[test]
fn test_edge_count_percentile_stat_round_trip() {
    assert_round_trip(&EdgeCountPercentileStat {
        value: 100,
        percentile: 0.8,
        league_avg: EdgeCountLeagueAvg { value: 90.0 },
    });
}

#[test]
fn test_edge_rank_stat_round_trip() {
    assert_round_trip(&EdgeRankStat {
        value: 80,
        rank: 2,
        league_avg: Some(EdgeCountLeagueAvg { value: 60.5 }),
    });
}

#[test]
fn test_edge_rank_stat_with_overlay_round_trip() {
    assert_round_trip(&EdgeRankStatWithOverlay {
        imperial: 100.0,
        metric: 160.9,
        rank: 3,
        league_avg: EdgeMeasurement {
            imperial: 95.0,
            metric: 152.9,
        },
        overlay: None,
    });
}

#[test]
fn test_edge_overlay_round_trip() {
    assert_round_trip(&sample_overlay());
}

#[test]
fn test_edge_overlay_player_round_trip() {
    assert_round_trip(&EdgeOverlayPlayer {
        first_name: LocalizedString {
            default: "Connor".to_string(),
        },
        last_name: LocalizedString {
            default: "McDavid".to_string(),
        },
    });
}

#[test]
fn test_edge_overlay_team_round_trip() {
    assert_round_trip(&EdgeOverlayTeam {
        abbrev: "EDM".to_string(),
        score: 4,
    });
}

#[test]
fn test_edge_season_availability_round_trip() {
    assert_round_trip(&EdgeSeasonAvailability {
        id: 20232024,
        game_types: vec![2, 3],
    });
}

#[test]
fn test_edge_team_logo_round_trip() {
    assert_round_trip(&EdgeTeamLogo {
        light: "light.svg".to_string(),
        dark: "dark.svg".to_string(),
    });
}

#[test]
fn test_edge_team_info_round_trip() {
    assert_round_trip(&sample_team_info());
}

#[test]
fn test_edge_skater_player_round_trip() {
    assert_round_trip(&EdgeSkaterPlayer {
        id: 8478402,
        first_name: LocalizedString {
            default: "Connor".to_string(),
        },
        last_name: LocalizedString {
            default: "McDavid".to_string(),
        },
        birth_date: Some(date("1997-01-13")),
        shoots_catches: "L".to_string(),
        sweater_number: 97,
        position: "C".to_string(),
        slug: "connor-mcdavid".to_string(),
        headshot: "h".to_string(),
        goals: 64,
        assists: 89,
        points: 153,
        games_played: 82,
        team: sample_team_info(),
    });
}

#[test]
fn test_edge_goalie_player_round_trip() {
    assert_round_trip(&EdgeGoaliePlayer {
        id: 8479979,
        first_name: LocalizedString {
            default: "Stuart".to_string(),
        },
        last_name: LocalizedString {
            default: "Skinner".to_string(),
        },
        birth_date: Some(date("1998-11-01")),
        shoots_catches: "L".to_string(),
        sweater_number: 74,
        slug: "stuart-skinner".to_string(),
        headshot: "h".to_string(),
        wins: 36,
        losses: 20,
        overtime_losses: 4,
        goals_against_avg: 2.62,
        save_pctg: 0.905,
        games_played: 60,
        team: sample_team_info(),
    });
}

#[test]
fn test_edge_comparison_shot_speed_details_round_trip() {
    assert_round_trip(&EdgeComparisonShotSpeedDetails {
        top_shot_speed: Some(EdgeMeasurementWithOverlay {
            imperial: 98.5,
            metric: 158.5,
            overlay: None,
        }),
        avg_shot_speed: Some(EdgeMeasurement {
            imperial: 85.0,
            metric: 136.8,
        }),
        shot_attempts_over_100: 5,
        shot_attempts_90_to_100: 20,
        shot_attempts_80_to_90: 30,
        shot_attempts_70_to_80: 40,
    });
}

#[test]
fn test_edge_comparison_skating_speed_details_round_trip() {
    assert_round_trip(&EdgeComparisonSkatingSpeedDetails {
        max_skating_speed: None,
        bursts_over_22: 7,
        bursts_20_to_22: 3,
        bursts_18_to_20: 12,
    });
}

#[test]
fn test_edge_comparison_skating_distance_details_round_trip() {
    assert_round_trip(&EdgeComparisonSkatingDistanceDetails {
        distance_total: Some(EdgeMeasurement {
            imperial: 500.0,
            metric: 804.7,
        }),
        distance_per_60: None,
        distance_max_game: None,
        distance_max_period: None,
    });
}

#[test]
fn test_edge_comparison_zone_time_details_round_trip() {
    assert_round_trip(&EdgeComparisonZoneTimeDetails {
        offensive_zone_pctg: 0.38,
        offensive_zone_league_avg: 0.32,
        neutral_zone_pctg: 0.30,
        neutral_zone_league_avg: 0.34,
        defensive_zone_pctg: 0.32,
        defensive_zone_league_avg: 0.34,
    });
}

#[test]
fn test_edge_comparison_shot_location_detail_round_trip() {
    assert_round_trip(&EdgeComparisonShotLocationDetail {
        area: "Crease".to_string(),
        sog: 50,
        goals: 15,
        shooting_pctg: 0.30,
    });
}

#[test]
fn test_edge_comparison_shot_location_total_round_trip() {
    assert_round_trip(&EdgeComparisonShotLocationTotal {
        location_code: "all".to_string(),
        sog: 300,
        goals: 64,
        shooting_pctg: 0.213,
    });
}

#[test]
fn test_edge_comparison_distance_last10_entry_skater_round_trip() {
    assert_round_trip(&EdgeComparisonDistanceLast10Entry {
        game_center_link: "/game/1".to_string(),
        game_date: date("2024-04-15"),
        player_on_home_team: true,
        distance_skated: Some(EdgeMeasurement {
            imperial: 5.2,
            metric: 8.4,
        }),
        toi: 21.5,
        home_team: None,
        away_team: None,
        distance: None,
    });
}

#[test]
fn test_edge_comparison_zone_starts_round_trip() {
    assert_round_trip(&EdgeComparisonZoneStarts {
        offensive_zone_starts: 55.0,
        neutral_zone_starts: 25.0,
        defensive_zone_starts: 20.0,
    });
}

#[test]
fn test_edge_leader_shot_location_skater_round_trip() {
    assert_round_trip(&EdgeLeaderShotLocation {
        area: "HighDanger".to_string(),
        sog: Some(42),
        sog_percentile: Some(0.91),
        save_pctg: None,
        save_pctg_percentile: None,
    });
}

// ----- gotcha & rule regression tests -----

/// Gotcha C: the skater `distanceSkated` key and the team `distance` /
/// `homeTeam` / `awayTeam` keys both deserialize into one struct.
#[test]
fn test_edge_comparison_distance_last10_dual_key_shapes() {
    let skater: EdgeComparisonDistanceLast10Entry = serde_json::from_str(
        r#"{"gameDate": "2024-04-15", "distanceSkated": {"imperial": 5.2, "metric": 8.4}}"#,
    )
    .unwrap();
    assert_eq!(
        skater.distance_skated,
        Some(EdgeMeasurement {
            imperial: 5.2,
            metric: 8.4
        })
    );
    assert_eq!(skater.distance, None);

    let team: EdgeComparisonDistanceLast10Entry = serde_json::from_str(
        r#"{"gameDate": "2024-04-15", "distance": {"imperial": 5.0, "metric": 8.0},
            "homeTeam": {"abbrev": "EDM", "score": 4}, "awayTeam": {"abbrev": "CGY", "score": 2}}"#,
    )
    .unwrap();
    assert_eq!(
        team.distance,
        Some(EdgeMeasurement {
            imperial: 5.0,
            metric: 8.0
        })
    );
    assert_eq!(team.distance_skated, None);
    assert_eq!(team.home_team.unwrap().abbrev, "EDM");
    assert_eq!(team.away_team.unwrap().abbrev, "CGY");
}

/// Ported from Go's `TestEdgeScalarZeroValueRoundTrips`: a legitimate `0`
/// on a plain scalar count must survive re-serialization (no omitempty /
/// `skip_serializing_if` on non-`Option` scalars).
#[test]
fn test_edge_scalar_zero_value_round_trips() {
    let input = EdgeComparisonSkatingSpeedDetails {
        max_skating_speed: None,
        bursts_over_22: 0,
        bursts_20_to_22: 3,
        bursts_18_to_20: 0,
    };
    let json = serde_json::to_string(&input).unwrap();
    for key in ["burstsOver22", "bursts20To22", "bursts18To20"] {
        assert!(
            json.contains(key),
            "serialized JSON is missing {key:?} (zero value dropped?): {json}"
        );
    }
    let output: EdgeComparisonSkatingSpeedDetails = serde_json::from_str(&json).unwrap();
    assert_eq!(input, output);
}

/// `EdgeRankStat.leagueAvg` is genuinely optional (matches Go's
/// `TestEdgeRankStat_OptionalLeagueAvg`).
#[test]
fn test_edge_rank_stat_optional_league_avg() {
    let with: EdgeRankStat =
        serde_json::from_str(r#"{"value": 80, "rank": 2, "leagueAvg": {"value": 60.5}}"#).unwrap();
    assert_eq!(with.league_avg, Some(EdgeCountLeagueAvg { value: 60.5 }));

    let without: EdgeRankStat = serde_json::from_str(r#"{"value": 80, "rank": 2}"#).unwrap();
    assert_eq!(without.league_avg, None);
}

/// A `None` overlay is omitted on serialization and absent overlays
/// deserialize back to `None` (matches Go's optional-overlay round-trip).
#[test]
fn test_edge_optional_overlay_omitted_when_none() {
    let stat = EdgePercentileStatWithOverlay {
        imperial: 100.0,
        metric: 160.9,
        percentile: 0.85,
        league_avg: EdgeMeasurement {
            imperial: 90.0,
            metric: 144.8,
        },
        overlay: None,
    };
    let json = serde_json::to_string(&stat).unwrap();
    assert!(!json.contains("overlay"), "overlay must be omitted: {json}");
    let back: EdgePercentileStatWithOverlay = serde_json::from_str(&json).unwrap();
    assert_eq!(back.overlay, None);
}

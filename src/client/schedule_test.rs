//! Client-side logic of the schedule methods, against a mock server.

use chrono::NaiveDate;

use super::super::Client;
use crate::date::GameDate;
use crate::test_support::date;
use crate::types::WeeklyScheduleResponse;

/// The week starting 2026-10-21, recorded from the live API.
const WEEKLY_SCHEDULE: &str = include_str!("../../tests/fixtures/weekly_schedule/2026-10-21.json");
/// A day of [`WEEKLY_SCHEDULE`] that has games.
const DAY_WITH_GAMES: &str = "2026-10-22";
/// A day after the end of [`WEEKLY_SCHEDULE`].
const DAY_OUTSIDE_WEEK: &str = "2026-10-28";

async fn serve(server: &mut mockito::Server, path: &str) -> mockito::Mock {
    server
        .mock("GET", path)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(WEEKLY_SCHEDULE)
        .create_async()
        .await
}

fn recorded_week() -> WeeklyScheduleResponse {
    serde_json::from_str(WEEKLY_SCHEDULE).unwrap()
}

fn games_on(week: &WeeklyScheduleResponse, day: NaiveDate) -> usize {
    week.game_week
        .iter()
        .find(|game_day| game_day.date == day)
        .map_or(0, |game_day| game_day.games.len())
}

#[tokio::test]
async fn test_daily_schedule_extracts_requested_day_from_week() {
    let mut server = mockito::Server::new_async().await;
    let mock = serve(&mut server, &format!("/v1/schedule/{DAY_WITH_GAMES}")).await;
    let week = recorded_week();
    let expected_day = week
        .game_week
        .iter()
        .find(|day| day.date == date(DAY_WITH_GAMES))
        .unwrap();

    let client = Client::with_origin_override(server.url());
    let schedule = client
        .daily_schedule(Some(GameDate::Date(date(DAY_WITH_GAMES))))
        .await
        .unwrap();

    mock.assert_async().await;
    assert_eq!(schedule.date, date(DAY_WITH_GAMES));
    assert_eq!(schedule.games, expected_day.games);
    assert_eq!(schedule.number_of_games, expected_day.games.len());
    assert_eq!(schedule.next_start_date, week.next_start_date);
    assert_eq!(schedule.previous_start_date, week.previous_start_date);
}

#[tokio::test]
async fn test_daily_schedule_day_missing_from_week_has_no_games() {
    let mut server = mockito::Server::new_async().await;
    let mock = serve(&mut server, &format!("/v1/schedule/{DAY_OUTSIDE_WEEK}")).await;

    let client = Client::with_origin_override(server.url());
    let schedule = client
        .daily_schedule(Some(GameDate::Date(date(DAY_OUTSIDE_WEEK))))
        .await
        .unwrap();

    mock.assert_async().await;
    assert_eq!(schedule.date, date(DAY_OUTSIDE_WEEK));
    assert!(schedule.games.is_empty());
    assert_eq!(schedule.number_of_games, 0);
}

/// `GameDate::Now` requests `schedule/now` and picks today's day out of the
/// week (it used to compare each day with the string `"now"`, finding none).
#[tokio::test]
async fn test_daily_schedule_now_picks_today_from_week() {
    let mut server = mockito::Server::new_async().await;
    let mock = serve(&mut server, "/v1/schedule/now").await;
    let today = date(DAY_WITH_GAMES);
    let expected_games = games_on(&recorded_week(), today);
    assert!(expected_games > 0, "{DAY_WITH_GAMES} has no recorded games");

    let client = Client::with_origin_override(server.url());
    let schedule = client
        .daily_schedule_as_of(Some(GameDate::Now), today)
        .await
        .unwrap();

    mock.assert_async().await;
    assert_eq!(schedule.date, today);
    assert_eq!(schedule.number_of_games, expected_games);
}

/// `None` requests today's date, not `now`.
#[tokio::test]
async fn test_daily_schedule_none_requests_today() {
    let mut server = mockito::Server::new_async().await;
    let mock = serve(&mut server, &format!("/v1/schedule/{DAY_WITH_GAMES}")).await;
    let today = date(DAY_WITH_GAMES);

    let client = Client::with_origin_override(server.url());
    let schedule = client.daily_schedule_as_of(None, today).await.unwrap();

    mock.assert_async().await;
    assert_eq!(schedule.date, today);
    assert_eq!(schedule.number_of_games, games_on(&recorded_week(), today));
}

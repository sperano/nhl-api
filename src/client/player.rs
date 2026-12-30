use std::collections::HashMap;

use super::{Client, DEFAULT_SEARCH_LIMIT};
use crate::date::Season;
use crate::error::NHLApiError;
use crate::http_client::Endpoint;
use crate::ids::PlayerId;
use crate::types::{GameType, PlayerGameLog, PlayerLanding, PlayerSearchResult};

impl Client {
    /// Gets comprehensive player profile data including biography, stats, and career history.
    ///
    /// # Arguments
    /// * `player_id` - NHL player ID (7-digit integer)
    ///
    /// # Errors
    /// Returns [`NHLApiError::RequestError`] on a transport failure, [`NHLApiError::JsonError`]
    /// if the body does not deserialize, and the matching status variant for a non-2xx
    /// response (e.g. [`NHLApiError::ResourceNotFound`] for a 404).
    pub async fn player_landing(
        &self,
        player_id: impl Into<PlayerId>,
    ) -> Result<PlayerLanding, NHLApiError> {
        let player_id = player_id.into();
        self.client
            .get_json(
                Endpoint::ApiWebV1,
                &format!("player/{player_id}/landing"),
                None,
            )
            .await
    }

    /// Gets game-by-game log for a player's season.
    ///
    /// # Arguments
    /// * `player_id` - NHL player ID
    /// * `season` - The season to fetch, e.g. `Season::new(2023)` for 2023-24
    /// * `game_type` - Game type (`RegularSeason`, Playoffs, etc.)
    ///
    /// # Errors
    /// Returns [`NHLApiError::RequestError`] on a transport failure, [`NHLApiError::JsonError`]
    /// if the body does not deserialize, and the matching status variant for a non-2xx
    /// response (e.g. [`NHLApiError::ResourceNotFound`] for a 404).
    pub async fn player_game_log(
        &self,
        player_id: impl Into<PlayerId>,
        season: Season,
        game_type: GameType,
    ) -> Result<PlayerGameLog, NHLApiError> {
        let player_id = player_id.into();
        let mut game_log: PlayerGameLog = self
            .client
            .get_json(
                Endpoint::ApiWebV1,
                &format!(
                    "player/{}/game-log/{}/{}",
                    player_id,
                    season.to_api_string(),
                    game_type.to_int()
                ),
                None,
            )
            .await?;
        // The API doesn't include player_id in the response, so set it from the parameter.
        game_log.player_id = player_id;
        Ok(game_log)
    }

    /// Search for players by name.
    ///
    /// # Arguments
    /// * `query` - Search query (player name or partial name)
    /// * `limit` - Maximum number of results to return (defaults to
    ///   `DEFAULT_SEARCH_LIMIT` when `None`)
    ///
    /// # Errors
    /// Returns [`NHLApiError::RequestError`] on a transport failure, [`NHLApiError::JsonError`]
    /// if the body does not deserialize, and the matching status variant for a non-2xx
    /// response (e.g. [`NHLApiError::ResourceNotFound`] for a 404).
    pub async fn search_player(
        &self,
        query: &str,
        limit: Option<i32>,
    ) -> Result<Vec<PlayerSearchResult>, NHLApiError> {
        let mut params = HashMap::new();
        params.insert("culture".to_string(), "en-us".to_string());
        params.insert("q".to_string(), query.to_string());
        params.insert(
            "limit".to_string(),
            limit.unwrap_or(DEFAULT_SEARCH_LIMIT).to_string(),
        );

        self.client
            .get_json(Endpoint::SearchV1, "search/player", Some(params))
            .await
    }
}

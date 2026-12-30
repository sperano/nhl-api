use crate::config::{ClientConfig, DEFAULT_USER_AGENT};
use crate::error::NHLApiError;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use reqwest::{Client, Response};
use std::borrow::Cow;
use std::fmt;
use tracing::debug;

#[derive(Debug, Clone)]
pub enum Endpoint {
    ApiWebV1,
    ApiStats,
    SearchV1,
}

impl Endpoint {
    pub fn base_url(&self) -> &str {
        match self {
            Self::ApiWebV1 => "https://api-web.nhle.com/v1/",
            Self::ApiStats => "https://api.nhle.com/stats/rest/",
            Self::SearchV1 => "https://search.d3.nhle.com/api/v1/",
        }
    }
}

/// Upper bound on how much of a non-2xx response body is read into an error
/// message, so a large (or hostile) body can't be slurped into memory whole.
const MAX_ERROR_BODY_BYTES: usize = 4096;

/// Upper bound on the number of redirects followed when
/// `ClientConfig::follow_redirects` is enabled.
const MAX_REDIRECTS: usize = 10;

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    /// Test-only scheme and host (e.g. a mock server's URL) that replace those
    /// of every endpoint's base URL, keeping its path so endpoints stay
    /// distinguishable. Lets mock tests drive the public `Client` methods.
    #[cfg(test)]
    origin_override: Option<String>,
}

/// Omits the inner `reqwest::Client`, whose configuration may hold
/// caller-supplied headers.
impl fmt::Debug for HttpClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpClient").finish_non_exhaustive()
    }
}

impl HttpClient {
    pub fn new(config: ClientConfig) -> Result<Self, NHLApiError> {
        let ClientConfig {
            timeout,
            ssl_verify,
            follow_redirects,
            user_agent,
            client,
        } = config;

        // Escape hatch: a caller-supplied client is used verbatim. All
        // transport-shaping options and the default headers below are the
        // caller's responsibility in that case (see `ClientConfig` docs).
        if let Some(client) = client {
            return Ok(Self::from_client(client));
        }

        let user_agent = user_agent.as_deref().unwrap_or(DEFAULT_USER_AGENT);
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(user_agent).map_err(|_| {
                NHLApiError::Other(format!("invalid User-Agent header: {user_agent:?}"))
            })?,
        );

        let mut client_builder = Client::builder()
            .timeout(timeout)
            .danger_accept_invalid_certs(!ssl_verify)
            .default_headers(headers);

        if follow_redirects {
            client_builder =
                client_builder.redirect(reqwest::redirect::Policy::limited(MAX_REDIRECTS));
        } else {
            client_builder = client_builder.redirect(reqwest::redirect::Policy::none());
        }

        let client = client_builder.build()?;
        Ok(Self::from_client(client))
    }

    fn from_client(client: Client) -> Self {
        Self {
            client,
            #[cfg(test)]
            origin_override: None,
        }
    }

    /// Sends every request to `origin` instead of the endpoint's host; see
    /// `origin_override`.
    #[cfg(test)]
    pub(crate) fn with_origin_override(mut self, origin: impl Into<String>) -> Self {
        self.origin_override = Some(origin.into());
        self
    }

    fn base_url<'a>(&self, endpoint: &'a Endpoint) -> Cow<'a, str> {
        #[cfg(test)]
        if let Some(origin) = &self.origin_override {
            let base = reqwest::Url::parse(endpoint.base_url()).expect("endpoint base URL");
            return Cow::Owned(format!("{}{}", origin.trim_end_matches('/'), base.path()));
        }
        Cow::Borrowed(endpoint.base_url())
    }

    fn error_from_status(status_code: u16, url: &str, body_snippet: &str) -> NHLApiError {
        let message = if body_snippet.is_empty() {
            format!("Request to {url} failed")
        } else {
            format!("Request to {url} failed: {body_snippet}")
        };

        macro_rules! error_variant {
            ($variant:ident) => {
                NHLApiError::$variant {
                    message,
                    status_code,
                }
            };
        }

        match status_code {
            404 => error_variant!(ResourceNotFound),
            429 => error_variant!(RateLimitExceeded),
            400 => error_variant!(BadRequest),
            401 => error_variant!(Unauthorized),
            403 => error_variant!(Forbidden),
            500..=599 => error_variant!(ServerError),
            _ => NHLApiError::ApiError {
                message: format!("Unexpected error: {message}"),
                status_code,
            },
        }
    }

    fn build_url(base: &str, resource: &str) -> String {
        if base.ends_with('/') && resource.starts_with('/') {
            format!("{}{}", base, &resource[1..])
        } else if !base.ends_with('/') && !resource.starts_with('/') {
            format!("{base}/{resource}")
        } else {
            format!("{base}{resource}")
        }
    }

    async fn handle_response(
        &self,
        response: Response,
        url: &str,
    ) -> Result<Response, NHLApiError> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }

        let body = Self::read_capped_body(response).await;
        let snippet = String::from_utf8_lossy(&body);

        Err(Self::error_from_status(
            status.as_u16(),
            url,
            snippet.trim(),
        ))
    }

    /// Reads at most `MAX_ERROR_BODY_BYTES` of `response`'s body, chunk by
    /// chunk, and stops there without reading the rest. Best effort: a read
    /// error ends the body early, keeping what was read before it.
    async fn read_capped_body(mut response: Response) -> Vec<u8> {
        let mut body = Vec::new();
        while body.len() < MAX_ERROR_BODY_BYTES {
            let Ok(Some(chunk)) = response.chunk().await else {
                break;
            };
            let take = chunk.len().min(MAX_ERROR_BODY_BYTES - body.len());
            body.extend_from_slice(&chunk[..take]);
        }
        body
    }

    /// GETs `resource` from `endpoint` and deserializes the JSON body.
    ///
    /// `query_params` are appended in the given order; an empty slice sends
    /// no query string.
    pub async fn get_json<T: serde::de::DeserializeOwned>(
        &self,
        endpoint: Endpoint,
        resource: &str,
        query_params: &[(&str, String)],
    ) -> Result<T, NHLApiError> {
        let full_url = Self::build_url(&self.base_url(&endpoint), resource);

        debug!(url = %full_url, "Sending HTTP GET request");

        let mut request = self.client.get(&full_url);

        if !query_params.is_empty() {
            debug!(params = ?query_params, "Adding query parameters");
            request = request.query(query_params);
        }

        let response = request.send().await?;
        let request_url = response.url().to_string();
        debug!(status = %response.status(), url = %request_url, "Received HTTP response");

        let response = self.handle_response(response, &request_url).await?;

        let body_text = response.text().await?;
        let json =
            serde_json::from_str::<T>(&body_text).map_err(|source| NHLApiError::JsonError {
                url: request_url.clone(),
                source,
            })?;
        debug!(url = %request_url, "Successfully deserialized response");
        Ok(json)
    }
}

#[cfg(test)]
#[path = "http_client_test.rs"]
mod transport_tests;

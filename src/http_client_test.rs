use super::{Endpoint, HttpClient, MAX_ERROR_BODY_BYTES, MAX_REDIRECTS};
use crate::config::ClientConfig;
use crate::error::NHLApiError;

/// UTF-8 replacement character `String::from_utf8_lossy` substitutes for
/// invalid byte sequences.
const REPLACEMENT_CHAR: char = '\u{FFFD}';

/// Response type for requests whose body is never meant to deserialize.
#[derive(Debug, serde::Deserialize)]
struct Empty {}

fn http_client(config: ClientConfig) -> HttpClient {
    HttpClient::new(config).unwrap()
}

async fn get(
    client: &HttpClient,
    server: &mockito::Server,
    resource: &str,
) -> Result<Empty, NHLApiError> {
    client
        .get_json(Endpoint::Custom(server.url()), resource, &[])
        .await
}

// ===== Origin override =====

#[test]
fn test_base_url_origin_override_keeps_endpoint_path() {
    let client = http_client(ClientConfig::default()).with_origin_override("http://127.0.0.1:1/");
    let cases = [
        (Endpoint::ApiWebV1, "http://127.0.0.1:1/v1/"),
        (Endpoint::ApiCore, "http://127.0.0.1:1/"),
        (Endpoint::ApiStats, "http://127.0.0.1:1/stats/rest/"),
        (Endpoint::SearchV1, "http://127.0.0.1:1/api/v1/"),
    ];
    for (endpoint, expected) in cases {
        assert_eq!(client.base_url(&endpoint), expected, "{endpoint:?}");
    }
}

#[test]
fn test_base_url_without_override_is_endpoint_base() {
    let client = http_client(ClientConfig::default());
    assert_eq!(
        client.base_url(&Endpoint::ApiWebV1),
        Endpoint::ApiWebV1.base_url()
    );
}

// ===== Error bodies that are not valid UTF-8 =====

#[tokio::test]
async fn test_get_json_non_utf8_error_body_is_lossily_decoded() {
    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/binary-error")
        .with_status(500)
        .with_body(b"bad \xff\xfe bytes".as_slice())
        .create_async()
        .await;

    let result = get(
        &http_client(ClientConfig::default()),
        &server,
        "binary-error",
    )
    .await;

    match result.unwrap_err() {
        NHLApiError::ServerError { message, .. } => {
            let expected = format!("bad {REPLACEMENT_CHAR}{REPLACEMENT_CHAR} bytes");
            assert!(message.ends_with(&expected), "got: {message}");
        }
        other => panic!("Expected ServerError, got {other:?}"),
    }
}

#[tokio::test]
async fn test_get_json_error_body_cut_inside_multibyte_char() {
    // The cap falls between the two bytes of 'é', leaving a lone lead byte.
    let body = format!("{}é", "a".repeat(MAX_ERROR_BODY_BYTES - 1));
    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/split-char")
        .with_status(400)
        .with_body(&body)
        .create_async()
        .await;

    let result = get(&http_client(ClientConfig::default()), &server, "split-char").await;

    match result.unwrap_err() {
        NHLApiError::BadRequest { message, .. } => {
            let expected = format!("a{REPLACEMENT_CHAR}");
            assert!(message.ends_with(&expected), "got: {message}");
        }
        other => panic!("Expected BadRequest, got {other:?}"),
    }
}

// ===== Error bodies larger than the cap =====

/// Size of each chunk the streamed error body is written in; deliberately
/// not a divisor of `MAX_ERROR_BODY_BYTES`, so the cap falls inside a chunk.
const STREAM_CHUNK_BYTES: usize = 1000;

/// Number of chunks in the streamed error body: far more bytes than the cap
/// plus every socket and channel buffer between the mock server and the
/// client, so a reader that stops at the cap leaves most of it unwritten.
const STREAM_CHUNKS: usize = 64 * 1024;

/// Total size of the streamed error body.
const STREAMED_BODY_BYTES: usize = STREAM_CHUNK_BYTES * STREAM_CHUNKS;

/// Upper bound on waiting for the mock's body writer to finish, so a
/// regression fails instead of hanging.
const WRITER_DONE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// Mocks a 500 whose body streams `STREAMED_BODY_BYTES` of `a` and reports,
/// through the returned receiver, how many bytes it wrote before the client
/// stopped reading (the write fails once the connection is gone).
async fn streamed_error(
    server: &mut mockito::Server,
) -> (mockito::Mock, std::sync::mpsc::Receiver<usize>) {
    let (written_tx, written_rx) = std::sync::mpsc::channel();
    let mock = server
        .mock("GET", "/streamed-error")
        .with_status(500)
        .with_chunked_body(move |writer| {
            let chunk = [b'a'; STREAM_CHUNK_BYTES];
            let mut written = 0;
            let result = loop {
                if written >= STREAMED_BODY_BYTES {
                    break Ok(());
                }
                if let Err(error) = writer.write_all(&chunk) {
                    break Err(error);
                }
                written += chunk.len();
            };
            written_tx.send(written).expect("test awaits the count");
            result
        })
        .create_async()
        .await;
    (mock, written_rx)
}

#[tokio::test]
async fn test_get_json_error_body_read_stops_at_cap() {
    let mut server = mockito::Server::new_async().await;
    let (_mock, written_rx) = streamed_error(&mut server).await;

    let result = get(
        &http_client(ClientConfig::default()),
        &server,
        "streamed-error",
    )
    .await;

    match result.unwrap_err() {
        NHLApiError::ServerError { message, .. } => {
            let prefix = format!("Request to {}/streamed-error failed: ", server.url());
            let snippet = message.strip_prefix(&prefix).expect("message prefix");
            assert_eq!(snippet, "a".repeat(MAX_ERROR_BODY_BYTES));
        }
        other => panic!("Expected ServerError, got {other:?}"),
    }
    let written = tokio::task::spawn_blocking(move || written_rx.recv_timeout(WRITER_DONE_TIMEOUT))
        .await
        .unwrap()
        .expect("body writer finished");
    assert!(
        written < STREAMED_BODY_BYTES,
        "the client read the whole {STREAMED_BODY_BYTES}-byte body ({written} written)"
    );
}

/// Bytes the server sends before it closes the connection mid-body.
const BYTES_BEFORE_READ_ERROR: usize = 100;

/// `Content-Length` the server announces: more than it sends, so the client's
/// body read fails once the connection closes.
const ANNOUNCED_BODY_BYTES: usize = BYTES_BEFORE_READ_ERROR * 2;

/// Serves one request on a raw TCP socket: a 500 announcing
/// `ANNOUNCED_BODY_BYTES` of body, only `BYTES_BEFORE_READ_ERROR` of them,
/// then a closed connection. A mock server cannot do this reliably: hyper may
/// drop the bytes it buffered when the body stream fails.
fn truncated_body_server() -> (String, std::thread::JoinHandle<()>) {
    use std::io::{BufRead, BufReader, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        // Read the whole request first: closing with unread input sends a
        // reset, which can discard the bytes sent before it.
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
            line.clear();
        }
        let head = format!(
            "HTTP/1.1 500 Internal Server Error\r\n\
             Content-Length: {ANNOUNCED_BODY_BYTES}\r\n\
             Connection: close\r\n\r\n"
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(&[b'a'; BYTES_BEFORE_READ_ERROR]).unwrap();
        stream.flush().unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
    });
    (url, handle)
}

#[tokio::test]
async fn test_get_json_error_body_read_error_keeps_bytes_read_before_it() {
    let (url, server) = truncated_body_server();

    let result: Result<Empty, NHLApiError> = http_client(ClientConfig::default())
        .get_json(Endpoint::Custom(url.clone()), "broken-error", &[])
        .await;

    match result.unwrap_err() {
        NHLApiError::ServerError { message, .. } => {
            let prefix = format!("Request to {url}/broken-error failed: ");
            let snippet = message
                .strip_prefix(&prefix)
                .unwrap_or_else(|| panic!("message prefix: {message:?}"));
            assert_eq!(snippet, "a".repeat(BYTES_BEFORE_READ_ERROR));
        }
        other => panic!("Expected ServerError, got {other:?}"),
    }
    server.join().unwrap();
}

// ===== Query parameters =====

#[tokio::test]
async fn test_get_json_sends_query_params_in_given_order() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/ordered")
        .match_query(mockito::Matcher::Exact(
            "zeta=1&alpha=2&mu=3&beta=a+b&omega=%26&delta=6&kappa=7&gamma=8".into(),
        ))
        .with_status(200)
        .with_body("{}")
        .create_async()
        .await;
    let params = [
        ("zeta", "1".to_string()),
        ("alpha", "2".to_string()),
        ("mu", "3".to_string()),
        ("beta", "a b".to_string()),
        ("omega", "&".to_string()),
        ("delta", "6".to_string()),
        ("kappa", "7".to_string()),
        ("gamma", "8".to_string()),
    ];

    let result: Result<Empty, NHLApiError> = http_client(ClientConfig::default())
        .get_json(Endpoint::Custom(server.url()), "ordered", &params)
        .await;

    assert!(result.is_ok(), "{result:?}");
    mock.assert_async().await;
}

#[tokio::test]
async fn test_get_json_empty_query_params_send_no_query_string() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/plain")
        .match_query(mockito::Matcher::Missing)
        .with_status(200)
        .with_body("{}")
        .create_async()
        .await;

    let result = get(&http_client(ClientConfig::default()), &server, "plain").await;

    assert!(result.is_ok(), "{result:?}");
    mock.assert_async().await;
}

// ===== Redirect policy =====

const REDIRECT_STATUS: usize = 302;

async fn redirect_to_target(server: &mut mockito::Server, expected_hits: usize) -> mockito::Mock {
    server
        .mock("GET", "/old")
        .with_status(REDIRECT_STATUS)
        .with_header("location", "/new")
        .create_async()
        .await;
    server
        .mock("GET", "/new")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body("{}")
        .expect(expected_hits)
        .create_async()
        .await
}

#[tokio::test]
async fn test_get_json_follows_redirect_when_enabled() {
    let mut server = mockito::Server::new_async().await;
    let target = redirect_to_target(&mut server, 1).await;
    let client = http_client(ClientConfig::default().with_follow_redirects(true));

    let result = get(&client, &server, "old").await;

    assert!(
        result.is_ok(),
        "redirect should be followed: {:?}",
        result.err()
    );
    target.assert_async().await;
}

#[tokio::test]
async fn test_get_json_does_not_follow_redirect_when_disabled() {
    let mut server = mockito::Server::new_async().await;
    let target = redirect_to_target(&mut server, 0).await;
    let client = http_client(ClientConfig::default().with_follow_redirects(false));

    let result = get(&client, &server, "old").await;

    match result.unwrap_err() {
        NHLApiError::ApiError { status_code, .. } => {
            assert_eq!(usize::from(status_code), REDIRECT_STATUS);
        }
        other => panic!("Expected ApiError for the unfollowed redirect, got {other:?}"),
    }
    target.assert_async().await;
}

#[tokio::test]
async fn test_get_json_stops_after_max_redirects() {
    let mut server = mockito::Server::new_async().await;
    let redirect_loop = server
        .mock("GET", "/loop")
        .with_status(REDIRECT_STATUS)
        .with_header("location", "/loop")
        .expect(MAX_REDIRECTS + 1)
        .create_async()
        .await;
    let client = http_client(ClientConfig::default().with_follow_redirects(true));

    let result = get(&client, &server, "loop").await;

    assert!(
        matches!(result, Err(NHLApiError::RequestError(_))),
        "expected a redirect-limit RequestError, got {result:?}"
    );
    redirect_loop.assert_async().await;
}

use super::*;
use std::time::Duration;

fn assert_config_creates_client(config: ClientConfig) {
    let client = HttpClient::new(config);
    assert!(client.is_ok(), "HttpClient creation should succeed");
}

// ===== Endpoint Tests =====

#[test]
fn test_endpoint_base_url_api_web_v1() {
    let endpoint = Endpoint::ApiWebV1;
    assert_eq!(endpoint.base_url(), "https://api-web.nhle.com/v1/");
}

#[test]
fn test_endpoint_base_url_api_core() {
    let endpoint = Endpoint::ApiCore;
    assert_eq!(endpoint.base_url(), "https://api.nhle.com/");
}

#[test]
fn test_endpoint_base_url_api_stats() {
    let endpoint = Endpoint::ApiStats;
    assert_eq!(endpoint.base_url(), "https://api.nhle.com/stats/rest/");
}

#[test]
fn test_endpoint_base_url_search_v1() {
    let endpoint = Endpoint::SearchV1;
    assert_eq!(endpoint.base_url(), "https://search.d3.nhle.com/api/v1/");
}

#[test]
fn test_endpoint_clone() {
    let endpoint1 = Endpoint::ApiWebV1;
    let endpoint2 = endpoint1.clone();
    assert_eq!(endpoint1.base_url(), endpoint2.base_url());
}

#[test]
fn test_endpoint_debug_format() {
    let endpoint = Endpoint::ApiWebV1;
    let debug_str = format!("{:?}", endpoint);
    assert!(debug_str.contains("ApiWebV1"));
}

#[test]
fn test_endpoint_custom() {
    let custom_url = "http://localhost:8080/api/";
    let endpoint = Endpoint::Custom(custom_url.to_string());
    assert_eq!(endpoint.base_url(), custom_url);
}

#[test]
fn test_endpoint_custom_clone() {
    let custom_url = "http://localhost:8080/api/";
    let endpoint1 = Endpoint::Custom(custom_url.to_string());
    let endpoint2 = endpoint1.clone();
    assert_eq!(endpoint1.base_url(), endpoint2.base_url());
}

// ===== URL Building Tests =====

#[test]
fn test_build_url_both_have_slash() {
    // base ends with /, resource starts with /
    let result = HttpClient::build_url("https://api.example.com/", "/resource");
    assert_eq!(result, "https://api.example.com/resource");
}

#[test]
fn test_build_url_neither_has_slash() {
    // base doesn't end with /, resource doesn't start with /
    let result = HttpClient::build_url("https://api.example.com", "resource");
    assert_eq!(result, "https://api.example.com/resource");
}

#[test]
fn test_build_url_base_has_slash_only() {
    // base ends with /, resource doesn't start with /
    let result = HttpClient::build_url("https://api.example.com/", "resource");
    assert_eq!(result, "https://api.example.com/resource");
}

#[test]
fn test_build_url_resource_has_slash_only() {
    // base doesn't end with /, resource starts with /
    let result = HttpClient::build_url("https://api.example.com", "/resource");
    assert_eq!(result, "https://api.example.com/resource");
}

#[test]
fn test_build_url_with_path_segments() {
    let result = HttpClient::build_url("https://api.example.com/v1/", "/data/items");
    assert_eq!(result, "https://api.example.com/v1/data/items");
}

#[test]
fn test_build_url_empty_resource() {
    let result = HttpClient::build_url("https://api.example.com/", "");
    assert_eq!(result, "https://api.example.com/");
}

// ===== HttpClient Configuration Tests =====

#[test]
fn test_http_client_new_default_config() {
    assert_config_creates_client(ClientConfig::default());
}

#[test]
fn test_http_client_new_with_custom_timeout() {
    assert_config_creates_client(ClientConfig {
        timeout: Duration::from_secs(60),
        ..Default::default()
    });
}

#[test]
fn test_http_client_new_with_redirects_disabled() {
    assert_config_creates_client(ClientConfig {
        follow_redirects: false,
        ..Default::default()
    });
}

#[test]
fn test_http_client_new_with_ssl_verify_disabled() {
    assert_config_creates_client(ClientConfig {
        ssl_verify: false,
        ..Default::default()
    });
}

#[test]
fn test_http_client_new_with_all_options() {
    assert_config_creates_client(ClientConfig {
        timeout: Duration::from_secs(120),
        follow_redirects: false,
        ssl_verify: false,
        ..Default::default()
    });
}

#[test]
fn test_http_client_new_with_very_short_timeout() {
    assert_config_creates_client(ClientConfig {
        timeout: Duration::from_millis(100),
        ..Default::default()
    });
}

#[test]
fn test_http_client_new_with_zero_timeout() {
    assert_config_creates_client(ClientConfig {
        timeout: Duration::from_secs(0),
        ..Default::default()
    });
}

// ===== Error Mapping Tests =====

/// Helper function to test that a status code produces the expected error variant
fn assert_error_matches(
    status_code: u16,
    expected_variant: fn(&NHLApiError) -> bool,
    expected_message_contains: &str,
) {
    let error = HttpClient::error_from_status(status_code, "/test/resource", "");

    assert!(
        expected_variant(&error),
        "Expected specific error variant for status {}, got {:?}",
        status_code,
        error
    );

    // Verify the status code is preserved in the error
    let actual_status = match &error {
        NHLApiError::ResourceNotFound { status_code, .. } => *status_code,
        NHLApiError::RateLimitExceeded { status_code, .. } => *status_code,
        NHLApiError::BadRequest { status_code, .. } => *status_code,
        NHLApiError::Unauthorized { status_code, .. } => *status_code,
        NHLApiError::Forbidden { status_code, .. } => *status_code,
        NHLApiError::ServerError { status_code, .. } => *status_code,
        NHLApiError::ApiError { status_code, .. } => *status_code,
        _ => panic!("Unexpected error variant: {:?}", error),
    };
    assert_eq!(actual_status, status_code);
    assert_eq!(error.status_code(), Some(status_code));

    // Verify the message contains expected text
    let actual_message = match &error {
        NHLApiError::ResourceNotFound { message, .. } => message,
        NHLApiError::RateLimitExceeded { message, .. } => message,
        NHLApiError::BadRequest { message, .. } => message,
        NHLApiError::Unauthorized { message, .. } => message,
        NHLApiError::Forbidden { message, .. } => message,
        NHLApiError::ServerError { message, .. } => message,
        NHLApiError::ApiError { message, .. } => message,
        _ => panic!("Unexpected error variant"),
    };
    assert!(
        actual_message.contains(expected_message_contains),
        "Expected message to contain '{}', got '{}'",
        expected_message_contains,
        actual_message
    );
}

#[test]
fn test_error_from_status_mapping() {
    struct ErrorTestCase {
        status_code: u16,
        expected_variant: fn(&NHLApiError) -> bool,
        expected_message_contains: &'static str,
    }

    let test_cases = [
        // Specific HTTP error codes
        ErrorTestCase {
            status_code: 404,
            expected_variant: |e| matches!(e, NHLApiError::ResourceNotFound { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 429,
            expected_variant: |e| matches!(e, NHLApiError::RateLimitExceeded { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 400,
            expected_variant: |e| matches!(e, NHLApiError::BadRequest { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 401,
            expected_variant: |e| matches!(e, NHLApiError::Unauthorized { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 403,
            expected_variant: |e| matches!(e, NHLApiError::Forbidden { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        // Server error range (500-599)
        ErrorTestCase {
            status_code: 500,
            expected_variant: |e| matches!(e, NHLApiError::ServerError { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 502,
            expected_variant: |e| matches!(e, NHLApiError::ServerError { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 503,
            expected_variant: |e| matches!(e, NHLApiError::ServerError { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        ErrorTestCase {
            status_code: 599,
            expected_variant: |e| matches!(e, NHLApiError::ServerError { .. }),
            expected_message_contains: "Request to /test/resource failed",
        },
        // Catch-all API errors
        ErrorTestCase {
            status_code: 418,
            expected_variant: |e| matches!(e, NHLApiError::ApiError { .. }),
            expected_message_contains: "Unexpected error",
        },
        ErrorTestCase {
            status_code: 402,
            expected_variant: |e| matches!(e, NHLApiError::ApiError { .. }),
            expected_message_contains: "Unexpected error",
        },
        ErrorTestCase {
            status_code: 600,
            expected_variant: |e| matches!(e, NHLApiError::ApiError { .. }),
            expected_message_contains: "Unexpected error",
        },
        ErrorTestCase {
            status_code: 100,
            expected_variant: |e| matches!(e, NHLApiError::ApiError { .. }),
            expected_message_contains: "Unexpected error",
        },
        ErrorTestCase {
            status_code: 300,
            expected_variant: |e| matches!(e, NHLApiError::ApiError { .. }),
            expected_message_contains: "Unexpected error",
        },
    ];

    for test_case in &test_cases {
        assert_error_matches(
            test_case.status_code,
            test_case.expected_variant,
            test_case.expected_message_contains,
        );
    }
}

#[test]
fn test_status_code_none_for_non_status_variants() {
    let json_source = serde_json::from_str::<i32>("not json").unwrap_err();
    let json_error = NHLApiError::JsonError {
        url: "https://example.com".to_string(),
        source: json_source,
    };
    assert_eq!(json_error.status_code(), None);

    let other_error = NHLApiError::Other("boom".to_string());
    assert_eq!(other_error.status_code(), None);
}

// ===== Integration Tests for get_json with mockito =====

#[tokio::test]
async fn test_get_json_success_with_mock() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct TestResponse {
        id: i32,
        name: String,
    }

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/test/resource")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"id": 42, "name": "test data"}"#)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    // Use Custom endpoint with mock server URL
    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "test/resource", &[]).await;

    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.id, 42);
    assert_eq!(response.name, "test data");
}

#[tokio::test]
async fn test_get_json_with_query_params_mock() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct TestResponse {
        count: i32,
    }

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/search")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("q".into(), "test".into()),
            mockito::Matcher::UrlEncoded("limit".into(), "10".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"count": 5}"#)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let params = [("q", "test".to_string()), ("limit", "10".to_string())];

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "search", &params).await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().count, 5);
}

#[tokio::test]
async fn test_get_json_404_error_message_includes_query_params() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/search")
        .match_query(mockito::Matcher::UrlEncoded("q".into(), "test".into()))
        .with_status(404)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let params = [("q", "test".to_string())];

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "search", &params).await;

    match result.unwrap_err() {
        NHLApiError::ResourceNotFound { message, .. } => {
            assert!(
                message.contains("q=test"),
                "expected message to include the query string, got: {}",
                message
            );
        }
        other => panic!("Expected ResourceNotFound error, got {:?}", other),
    }
}

#[tokio::test]
async fn test_get_json_404_not_found() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/missing")
        .with_status(404)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "missing", &[]).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        NHLApiError::ResourceNotFound {
            status_code,
            message,
        } => {
            assert_eq!(status_code, 404);
            // Empty body: no trailing colon/snippet, but the full URL
            // (including host), not just the relative resource path.
            assert_eq!(
                message,
                format!("Request to {}/missing failed", server.url())
            );
        }
        _ => panic!("Expected ResourceNotFound error"),
    }
}

#[tokio::test]
async fn test_get_json_404_with_error_body_included_in_message() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/missing-player")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error": "player not found", "code": "NOT_FOUND"}"#)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "missing-player", &[]).await;

    match result.unwrap_err() {
        NHLApiError::ResourceNotFound { message, .. } => {
            assert!(
                message.contains(r#"{"error": "player not found", "code": "NOT_FOUND"}"#),
                "expected message to contain the response body snippet, got: {}",
                message
            );
        }
        other => panic!("Expected ResourceNotFound error, got {:?}", other),
    }
}

#[tokio::test]
async fn test_get_json_error_body_truncated_to_cap() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    // One byte over the cap, all ASCII so byte length == char length and
    // trimming doesn't change the count (no whitespace).
    let oversized_body = "a".repeat(MAX_ERROR_BODY_BYTES + 1);

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/huge-error")
        .with_status(400)
        .with_body(&oversized_body)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "huge-error", &[]).await;

    match result.unwrap_err() {
        NHLApiError::BadRequest { message, .. } => {
            let prefix = format!("Request to {}/huge-error failed: ", server.url());
            let snippet_len = message.len() - prefix.len();
            assert_eq!(
                snippet_len, MAX_ERROR_BODY_BYTES,
                "expected the body snippet to be truncated to the {}-byte cap",
                MAX_ERROR_BODY_BYTES
            );
        }
        other => panic!("Expected BadRequest error, got {:?}", other),
    }
}

#[tokio::test]
async fn test_get_json_deserialization_error() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct TestResponse {
        id: i32,
        name: String,
    }

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/bad-json")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"invalid": "structure", "missing": "required_fields"}"#)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "bad-json", &[]).await;

    // Should fail during deserialization, and the wrapped error carries
    // the request URL (so callers can tell which endpoint misbehaved).
    match result.unwrap_err() {
        NHLApiError::JsonError { url, .. } => {
            assert!(
                url.contains("bad-json"),
                "expected JSON error url to contain the request path, got: {}",
                url
            );
        }
        other => panic!("Expected JsonError, got {:?}", other),
    }
}

#[tokio::test]
async fn test_get_json_server_error() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/error")
        .with_status(503)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "error", &[]).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        NHLApiError::ServerError { status_code, .. } => {
            assert_eq!(status_code, 503);
        }
        _ => panic!("Expected ServerError"),
    }
}

#[tokio::test]
async fn test_get_json_rate_limit() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/rate-limited")
        .with_status(429)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "rate-limited", &[]).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        NHLApiError::RateLimitExceeded { status_code, .. } => {
            assert_eq!(status_code, 429);
        }
        _ => panic!("Expected RateLimitExceeded"),
    }
}

#[tokio::test]
async fn test_get_json_forbidden() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/forbidden")
        .with_status(403)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "forbidden", &[]).await;

    let error = result.unwrap_err();
    assert_eq!(error.status_code(), Some(403));
    match error {
        NHLApiError::Forbidden {
            status_code,
            message,
        } => {
            assert_eq!(status_code, 403);
            assert_eq!(
                message,
                format!("Request to {}/forbidden failed", server.url())
            );
        }
        other => panic!("Expected Forbidden error, got {:?}", other),
    }
}

#[tokio::test]
async fn test_handle_response_success() {
    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/")
        .with_status(200)
        .with_header("content-type", "text/plain")
        .with_body("OK")
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();

    // Make a real request to get a Response object
    let response = http_client.client.get(server.url()).send().await.unwrap();

    // Test handle_response with successful response
    let result = http_client.handle_response(response, "/test").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_handle_response_error_delegation() {
    // Single test to verify handle_response delegates to error_from_status correctly
    // Detailed error mapping is tested in test_error_from_status_* tests
    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/")
        .with_status(404)
        .create_async()
        .await;

    let config = ClientConfig::default();
    let http_client = HttpClient::new(config).unwrap();
    let response = http_client.client.get(server.url()).send().await.unwrap();

    let result = http_client
        .handle_response(response, "/test/resource")
        .await;
    assert!(result.is_err(), "Expected error response for 404 status");

    // Verify it's the right error type (details are tested in error_from_status tests)
    assert!(
        matches!(result.unwrap_err(), NHLApiError::ResourceNotFound { .. }),
        "Expected ResourceNotFound error"
    );
}

// ===== Header / config surface tests (step 4.2) =====

#[tokio::test]
async fn test_get_json_sends_default_user_agent() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/ua")
        .match_header("user-agent", DEFAULT_USER_AGENT)
        .with_status(200)
        .with_body("{}")
        .create_async()
        .await;

    let http_client = HttpClient::new(ClientConfig::default()).unwrap();
    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> = http_client.get_json(endpoint, "ua", &[]).await;

    assert!(result.is_ok(), "default User-Agent header should match");
}

#[tokio::test]
async fn test_get_json_sends_custom_user_agent() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    const CUSTOM_UA: &str = "my-app/4.2";

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/ua")
        .match_header("user-agent", CUSTOM_UA)
        .with_status(200)
        .with_body("{}")
        .create_async()
        .await;

    let config = ClientConfig::default().with_user_agent(CUSTOM_UA);
    let http_client = HttpClient::new(config).unwrap();
    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> = http_client.get_json(endpoint, "ua", &[]).await;

    assert!(result.is_ok(), "custom User-Agent header should match");
}

#[tokio::test]
async fn test_get_json_sends_accept_json_header() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/accept")
        .match_header("accept", "application/json")
        .with_status(200)
        .with_body("{}")
        .create_async()
        .await;

    let http_client = HttpClient::new(ClientConfig::default()).unwrap();
    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "accept", &[]).await;

    assert!(
        result.is_ok(),
        "Accept: application/json header should be sent"
    );
}

#[tokio::test]
async fn test_get_json_uses_injected_http_client() {
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct TestResponse {}

    // The mock only matches when a header the *injected* client sets is
    // present — proving the injected client (not a library-built one) is
    // the one actually issuing the request.
    const MARKER_HEADER: &str = "x-injected-marker";
    const MARKER_VALUE: &str = "present";

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/injected")
        .match_header(MARKER_HEADER, MARKER_VALUE)
        .with_status(200)
        .with_body("{}")
        .create_async()
        .await;

    let mut default_headers = HeaderMap::new();
    default_headers.insert(MARKER_HEADER, HeaderValue::from_static(MARKER_VALUE));
    let injected = Client::builder()
        .default_headers(default_headers)
        .build()
        .unwrap();

    let config = ClientConfig::default().with_http_client(injected);
    let http_client = HttpClient::new(config).unwrap();
    let endpoint = Endpoint::Custom(server.url());
    let result: Result<TestResponse, NHLApiError> =
        http_client.get_json(endpoint, "injected", &[]).await;

    assert!(
        result.is_ok(),
        "the injected client's marker header should reach the server"
    );
}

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

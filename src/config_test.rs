use super::*;

#[test]
fn test_client_config_default() {
    let config = ClientConfig::default();
    assert_eq!(config.timeout, DEFAULT_TIMEOUT);
    assert!(config.ssl_verify);
    assert!(config.follow_redirects);
    assert!(config.user_agent.is_none());
    assert!(config.client.is_none());
}

#[test]
fn test_client_config_default_user_agent_const() {
    assert!(DEFAULT_USER_AGENT.starts_with("nhl-api/"));
    assert!(DEFAULT_USER_AGENT.len() > "nhl-api/".len());
}

#[test]
fn test_client_config_builder_methods() {
    let config = ClientConfig::default()
        .with_timeout(Duration::from_secs(30))
        .with_ssl_verify(false)
        .with_follow_redirects(false)
        .with_user_agent("test-agent/9.9");

    assert_eq!(config.timeout, Duration::from_secs(30));
    assert!(!config.ssl_verify);
    assert!(!config.follow_redirects);
    assert_eq!(config.user_agent.as_deref(), Some("test-agent/9.9"));
}

#[test]
fn test_client_config_with_http_client_sets_field() {
    let injected = Client::new();
    let config = ClientConfig::default().with_http_client(injected);
    assert!(config.client.is_some());
}

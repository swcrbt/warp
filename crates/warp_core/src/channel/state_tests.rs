use super::derive_http_origin_from_ws_url;
use crate::{
    channel::{ChannelConfig, OzConfig, WarpServerConfig},
    AppId,
};

#[test]
fn wss_becomes_https_and_strips_path() {
    let got = derive_http_origin_from_ws_url("wss://rtc.app.warp.dev/graphql/v2");
    assert_eq!(got.as_deref(), Some("https://rtc.app.warp.dev"));
}

#[test]
fn ws_becomes_http_and_preserves_port() {
    let got = derive_http_origin_from_ws_url("ws://localhost:8080/graphql/v2");
    assert_eq!(got.as_deref(), Some("http://localhost:8080"));
}

#[test]
fn unparseable_input_returns_none() {
    assert!(derive_http_origin_from_ws_url("not a url").is_none());
    assert!(derive_http_origin_from_ws_url("https://app.warp.dev").is_none());
}

#[test]
fn personal_config_has_no_official_service_roots() {
    let config = ChannelConfig::personal(AppId::new("dev", "warp", "WarpOss"));

    assert!(config.server_config.is_none());
    assert!(config.oz_config.is_none());
    assert!(config.telemetry_config.is_none());
    assert!(config.autoupdate_config.is_none());
    assert!(config.crash_reporting_config.is_none());
    assert!(config.mcp_static_config.is_none());
}

#[test]
fn production_configs_still_contain_official_roots() {
    let server_config = WarpServerConfig::production();
    let oz_config = OzConfig::production();

    assert_eq!(server_config.server_root_url, "https://app.warp.dev");
    assert_eq!(
        server_config.rtc_server_url,
        "wss://rtc.app.warp.dev/graphql/v2"
    );
    assert_eq!(
        server_config.session_sharing_server_url.as_deref(),
        Some("wss://sessions.app.warp.dev")
    );
    assert_eq!(oz_config.oz_root_url, "https://oz.warp.dev");
}

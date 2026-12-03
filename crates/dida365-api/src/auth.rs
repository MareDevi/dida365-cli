//! Token resolution and OAuth2 URL construction.

use std::env;

use serde::{Deserialize, Serialize};
use url::Url;

use crate::config::AppConfig;
use crate::error::DidaError;

const TOKEN_ENV_PRIMARY: &str = "DIDA365_TOKEN";
const TOKEN_ENV_SECONDARY: &str = "DIDA_TOKEN";
const COOKIE_ENV_PRIMARY: &str = "DIDA_COOKIE";
const COOKIE_ENV_SECONDARY: &str = "DIDA365_COOKIE";
const AUTHORIZE_PATH: &str = "/oauth/authorize";

/// Parameters for the OAuth2 authorization-code redirect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthAuthorizeParams {
    /// Registered OAuth2 client id.
    pub client_id: String,
    /// Space-separated scopes, for example `tasks:read tasks:write`.
    pub scope: String,
    /// Opaque value echoed back by the authorization server.
    pub state: String,
    /// Registered redirect URI.
    pub redirect_uri: String,
}

/// Response body of `POST /oauth/token`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthTokenResponse {
    /// Access token used as a Bearer credential.
    #[serde(default)]
    pub access_token: String,
    /// Token type reported by the server, usually `Bearer`.
    #[serde(default)]
    pub token_type: Option<String>,
    /// Lifetime in seconds.
    #[serde(default)]
    pub expires_in: Option<i64>,
    /// Refresh token, when issued.
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// Granted scopes.
    #[serde(default)]
    pub scope: Option<String>,
}

/// Resolve the OpenAPI access token.
///
/// Precedence: CLI override, `DIDA365_TOKEN`, `DIDA_TOKEN`, the active
/// profile's token, then `~/.config/dida365/token`.
pub fn resolve_token(
    cli_override: Option<&str>,
    config: &AppConfig,
    profile: &str,
) -> Result<String, DidaError> {
    if let Some(token) = cli_override.and_then(non_empty) {
        return Ok(token.to_string());
    }

    for key in [TOKEN_ENV_PRIMARY, TOKEN_ENV_SECONDARY] {
        if let Ok(value) = env::var(key)
            && let Some(token) = non_empty(&value)
        {
            return Ok(token.to_string());
        }
    }

    if let Some(token) = config
        .profile(profile)
        .and_then(|profile| profile.token.as_deref())
        .and_then(non_empty)
    {
        return Ok(token.to_string());
    }

    if let Some(token) = AppConfig::read_fallback_token()? {
        return Ok(token);
    }

    Err(DidaError::MissingToken)
}

fn non_empty(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() { None } else { Some(value) }
}

/// Response body of `POST /api/v2/user/signon`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSignonResponse {
    /// Web session token, sent as the `t` cookie on course endpoints.
    #[serde(default)]
    pub token: String,
    /// Account id.
    #[serde(default)]
    pub user_id: Option<String>,
    /// Short account code.
    #[serde(default)]
    pub user_code: Option<String>,
    /// Account username.
    #[serde(default)]
    pub username: Option<String>,
    /// Inbox project id.
    #[serde(default)]
    pub inbox_id: Option<String>,
    /// Whether the account has a Pro subscription.
    #[serde(default)]
    pub pro: Option<bool>,
}

/// Resolve the web session cookie used by the course timetable endpoints.
///
/// Precedence: CLI override, `DIDA_COOKIE`, `DIDA365_COOKIE`, the active
/// profile's cookie, then `~/.config/dida365/cookie`. An optional leading
/// `t=` is stripped from the returned value.
pub fn resolve_cookie(
    cli_override: Option<&str>,
    config: &AppConfig,
    profile: &str,
) -> Result<String, DidaError> {
    if let Some(cookie) = cli_override.and_then(normalize_cookie) {
        return Ok(cookie);
    }

    for key in [COOKIE_ENV_PRIMARY, COOKIE_ENV_SECONDARY] {
        if let Ok(value) = env::var(key)
            && let Some(cookie) = normalize_cookie(&value)
        {
            return Ok(cookie);
        }
    }

    if let Some(cookie) = config
        .profile(profile)
        .and_then(|profile| profile.cookie.as_deref())
        .and_then(normalize_cookie)
    {
        return Ok(cookie);
    }

    if let Some(cookie) =
        AppConfig::read_fallback_cookie()?.and_then(|value| normalize_cookie(&value))
    {
        return Ok(cookie);
    }

    Err(DidaError::MissingCookie)
}

fn normalize_cookie(value: &str) -> Option<String> {
    let value = value.trim();
    let value = value.strip_prefix("t=").unwrap_or(value);
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// Build the Dida365 authorization URL for the OAuth2 code flow.
pub fn build_authorize_url(
    oauth_base_url: &str,
    params: &OAuthAuthorizeParams,
) -> Result<String, DidaError> {
    let base = oauth_base_url.trim_end_matches('/');
    let mut url = Url::parse(&format!("{base}{AUTHORIZE_PATH}"))?;
    url.query_pairs_mut()
        .append_pair("client_id", &params.client_id)
        .append_pair("scope", &params.scope)
        .append_pair("state", &params.state)
        .append_pair("redirect_uri", &params.redirect_uri)
        .append_pair("response_type", "code");
    Ok(url.into())
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;
    use crate::config::{OAuthConfig, ProfileConfig};
    use crate::test_util::{EnvGuard, env_lock};

    const CONFIG_DIR_ENV: &str = "DIDA365_CONFIG_DIR";

    fn config_with_token(token: &str) -> AppConfig {
        let mut config = AppConfig::default();
        config.profile_mut("default").token = Some(token.to_string());
        config
    }

    #[test]
    fn token_precedence_cli_env_config_file() {
        let _lock = env_lock();
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("dida365");
        let _dir_guard = EnvGuard::set(CONFIG_DIR_ENV, &dir.to_string_lossy());
        let _primary = EnvGuard::remove(TOKEN_ENV_PRIMARY);
        let _secondary = EnvGuard::remove(TOKEN_ENV_SECONDARY);

        AppConfig::write_fallback_token("file-token").expect("write fallback");
        let config = config_with_token("config-token");

        assert_eq!(
            resolve_token(Some("cli-token"), &config, "default").expect("cli"),
            "cli-token"
        );

        // SAFETY: the environment lock is held for the whole test.
        unsafe {
            env::set_var(TOKEN_ENV_PRIMARY, "primary-env");
            env::set_var(TOKEN_ENV_SECONDARY, "secondary-env");
        }
        assert_eq!(
            resolve_token(None, &config, "default").expect("primary env"),
            "primary-env"
        );

        // SAFETY: the environment lock is held for the whole test.
        unsafe { env::remove_var(TOKEN_ENV_PRIMARY) };
        assert_eq!(
            resolve_token(None, &config, "default").expect("secondary env"),
            "secondary-env"
        );

        // SAFETY: the environment lock is held for the whole test.
        unsafe { env::remove_var(TOKEN_ENV_SECONDARY) };
        assert_eq!(
            resolve_token(None, &config, "default").expect("config"),
            "config-token"
        );

        let empty = AppConfig::default();
        assert_eq!(
            resolve_token(None, &empty, "default").expect("fallback file"),
            "file-token"
        );

        std::fs::remove_file(AppConfig::default_token_path()).expect("remove token");
        assert!(matches!(
            resolve_token(None, &empty, "default"),
            Err(DidaError::MissingToken)
        ));
    }

    #[test]
    fn cookie_precedence_and_prefix_stripping() {
        let _lock = env_lock();
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("dida365");
        let _dir_guard = EnvGuard::set(CONFIG_DIR_ENV, &dir.to_string_lossy());
        let _primary = EnvGuard::remove(COOKIE_ENV_PRIMARY);
        let _secondary = EnvGuard::remove(COOKIE_ENV_SECONDARY);

        AppConfig::write_fallback_cookie("t=file-cookie").expect("write fallback");
        let mut config = AppConfig::default();
        config.profile_mut("default").cookie = Some("  t=config-cookie  ".to_string());

        assert_eq!(
            resolve_cookie(Some("t=cli-cookie"), &config, "default").expect("cli"),
            "cli-cookie"
        );
        assert_eq!(
            resolve_cookie(Some("   "), &config, "default").expect("config"),
            "config-cookie"
        );

        // SAFETY: the environment lock is held for the whole test.
        unsafe {
            env::set_var(COOKIE_ENV_PRIMARY, "primary-cookie");
            env::set_var(COOKIE_ENV_SECONDARY, "secondary-cookie");
        }
        assert_eq!(
            resolve_cookie(None, &config, "default").expect("primary env"),
            "primary-cookie"
        );

        // SAFETY: the environment lock is held for the whole test.
        unsafe { env::remove_var(COOKIE_ENV_PRIMARY) };
        assert_eq!(
            resolve_cookie(None, &config, "default").expect("secondary env"),
            "secondary-cookie"
        );

        // SAFETY: the environment lock is held for the whole test.
        unsafe { env::remove_var(COOKIE_ENV_SECONDARY) };
        assert_eq!(
            resolve_cookie(None, &config, "default").expect("config"),
            "config-cookie"
        );

        let empty = AppConfig::default();
        assert_eq!(
            resolve_cookie(None, &empty, "default").expect("fallback file"),
            "file-cookie"
        );

        std::fs::remove_file(AppConfig::default_cookie_path()).expect("remove cookie");
        assert!(matches!(
            resolve_cookie(None, &empty, "default"),
            Err(DidaError::MissingCookie)
        ));
    }

    #[test]
    fn blank_sources_are_ignored_and_values_are_trimmed() {
        let _lock = env_lock();
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("dida365");
        let _dir_guard = EnvGuard::set(CONFIG_DIR_ENV, &dir.to_string_lossy());
        let _primary = EnvGuard::set(TOKEN_ENV_PRIMARY, "  ");
        let _secondary = EnvGuard::remove(TOKEN_ENV_SECONDARY);

        let config = config_with_token("  config-token  ");
        assert_eq!(
            resolve_token(Some("   "), &config, "default").expect("config"),
            "config-token"
        );
        assert_eq!(
            resolve_token(Some("  cli-token  "), &config, "default").expect("cli"),
            "cli-token"
        );
    }

    #[test]
    fn unknown_profile_falls_through_to_the_token_file() {
        let _lock = env_lock();
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("dida365");
        let _dir_guard = EnvGuard::set(CONFIG_DIR_ENV, &dir.to_string_lossy());
        let _primary = EnvGuard::remove(TOKEN_ENV_PRIMARY);
        let _secondary = EnvGuard::remove(TOKEN_ENV_SECONDARY);

        AppConfig::write_fallback_token("file-token").expect("write fallback");
        let config = config_with_token("config-token");
        assert_eq!(
            resolve_token(None, &config, "missing").expect("fallback"),
            "file-token"
        );
    }

    #[test]
    fn authorize_url_contains_all_parameters() {
        let params = OAuthAuthorizeParams {
            client_id: "client id".to_string(),
            scope: "tasks:read tasks:write".to_string(),
            state: "state-1".to_string(),
            redirect_uri: "http://127.0.0.1:8765/callback".to_string(),
        };
        let built = build_authorize_url("https://dida365.com/", &params).expect("url");
        let url = Url::parse(&built).expect("parse");
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("dida365.com"));
        assert_eq!(url.path(), "/oauth/authorize");

        let pairs: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(
            pairs.get("client_id").map(String::as_str),
            Some("client id")
        );
        assert_eq!(
            pairs.get("scope").map(String::as_str),
            Some("tasks:read tasks:write")
        );
        assert_eq!(pairs.get("state").map(String::as_str), Some("state-1"));
        assert_eq!(
            pairs.get("redirect_uri").map(String::as_str),
            Some("http://127.0.0.1:8765/callback")
        );
        assert_eq!(pairs.get("response_type").map(String::as_str), Some("code"));
    }

    #[test]
    fn invalid_oauth_base_is_reported() {
        let params = OAuthAuthorizeParams {
            client_id: "client".to_string(),
            scope: "tasks:read".to_string(),
            state: "state".to_string(),
            redirect_uri: "http://127.0.0.1/callback".to_string(),
        };
        assert!(matches!(
            build_authorize_url("not a url", &params),
            Err(DidaError::Url(_))
        ));
    }

    #[test]
    fn oauth_profile_defaults_are_serializable() {
        let profile = ProfileConfig {
            oauth: Some(OAuthConfig {
                client_id: Some("id".to_string()),
                client_secret: Some("secret".to_string()),
                redirect_uri: Some("http://127.0.0.1:8765/callback".to_string()),
            }),
            ..ProfileConfig::default()
        };
        let text = toml::to_string(&profile).expect("serialize");
        assert!(text.contains("client_id"));
        let parsed: ProfileConfig = toml::from_str(&text).expect("parse");
        assert_eq!(parsed, profile);
    }
}

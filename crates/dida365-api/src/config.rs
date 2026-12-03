use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::DidaError;

const CONFIG_DIR_ENV: &str = "DIDA365_CONFIG_DIR";
const CONFIG_FILE: &str = "config.toml";
const TOKEN_FILE: &str = "token";
const COOKIE_FILE: &str = "cookie";
const DEFAULT_PROFILE: &str = "default";

/// OAuth2 application credentials stored for a profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthConfig {
    /// OAuth2 client id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// OAuth2 client secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Redirect URI registered with the OAuth application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
}

/// Settings for one named profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileConfig {
    /// Personal API token used as `Authorization: Bearer <token>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Web session cookie used as `Cookie: t=<cookie>` for course endpoints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookie: Option<String>,
    /// Override for the OpenAPI base URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_base_url: Option<String>,
    /// Override for the OAuth base URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_base_url: Option<String>,
    /// IANA time zone used when the server does not provide one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_timezone: Option<String>,
    /// OAuth application credentials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth: Option<OAuthConfig>,
}

/// Persistent configuration stored at `~/.config/dida365/config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    /// Named profiles keyed by profile name.
    #[serde(default)]
    pub profiles: BTreeMap<String, ProfileConfig>,
}

impl AppConfig {
    /// Directory holding the configuration and fallback token file.
    ///
    /// `DIDA365_CONFIG_DIR` overrides the XDG location, which makes the
    /// store usable from tests and from sandboxed environments.
    pub fn config_dir() -> PathBuf {
        if let Some(dir) = env::var_os(CONFIG_DIR_ENV) {
            return PathBuf::from(dir);
        }
        dirs::config_dir()
            .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("dida365")
    }

    /// Path of the TOML configuration file.
    pub fn default_config_path() -> PathBuf {
        Self::config_dir().join(CONFIG_FILE)
    }

    /// Path of the fallback token file.
    pub fn default_token_path() -> PathBuf {
        Self::config_dir().join(TOKEN_FILE)
    }

    /// Path of the fallback web session cookie file.
    pub fn default_cookie_path() -> PathBuf {
        Self::config_dir().join(COOKIE_FILE)
    }

    /// Load the configuration from the default location.
    ///
    /// A missing file yields an empty configuration rather than an error.
    pub fn load() -> Result<Self, DidaError> {
        Self::load_from(&Self::config_dir())
    }

    /// Load the configuration from an explicit directory.
    pub fn load_from(dir: &Path) -> Result<Self, DidaError> {
        let path = dir.join(CONFIG_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|error| {
                DidaError::Config(format!("failed to parse {}: {error}", path.display()))
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(DidaError::Io(error)),
        }
    }

    /// Save the configuration to the default location with private permissions.
    pub fn save(&self) -> Result<(), DidaError> {
        self.save_to(&Self::config_dir())
    }

    /// Save the configuration to an explicit directory with private permissions.
    pub fn save_to(&self, dir: &Path) -> Result<(), DidaError> {
        let path = dir.join(CONFIG_FILE);
        let text = toml::to_string_pretty(self)
            .map_err(|error| DidaError::Config(format!("failed to serialize config: {error}")))?;
        write_private(&path, &text)?;
        Ok(())
    }

    /// Borrow a profile, if it exists.
    pub fn profile(&self, name: &str) -> Option<&ProfileConfig> {
        self.profiles.get(name)
    }

    /// Borrow a profile mutably, creating it when absent.
    pub fn profile_mut(&mut self, name: &str) -> &mut ProfileConfig {
        self.profiles.entry(name.to_string()).or_default()
    }

    /// Name of the profile used when none is requested.
    pub const fn default_profile() -> &'static str {
        DEFAULT_PROFILE
    }

    /// Read the fallback token file, returning `None` when it is absent or blank.
    pub fn read_fallback_token() -> Result<Option<String>, DidaError> {
        read_optional_trimmed(&Self::default_token_path())
    }

    /// Write the fallback token file with mode `0o600`.
    pub fn write_fallback_token(token: &str) -> Result<(), DidaError> {
        write_private(&Self::default_token_path(), token.trim())?;
        Ok(())
    }

    /// Read the fallback web session cookie file, returning `None` when it is
    /// absent or blank.
    pub fn read_fallback_cookie() -> Result<Option<String>, DidaError> {
        read_optional_trimmed(&Self::default_cookie_path())
    }

    /// Write the fallback web session cookie file with mode `0o600`.
    ///
    /// An optional leading `t=` is stripped so the file stores the bare value.
    pub fn write_fallback_cookie(cookie: &str) -> Result<(), DidaError> {
        let cookie = strip_cookie_prefix(cookie);
        write_private(&Self::default_cookie_path(), cookie)?;
        Ok(())
    }
}

fn strip_cookie_prefix(value: &str) -> &str {
    value.trim().strip_prefix("t=").unwrap_or(value.trim())
}

fn read_optional_trimmed(path: &Path) -> Result<Option<String>, DidaError> {
    match fs::read_to_string(path) {
        Ok(text) => {
            let value = text.trim();
            if value.is_empty() {
                Ok(None)
            } else {
                Ok(Some(value.to_string()))
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(DidaError::Io(error)),
    }
}

fn write_private(path: &Path, contents: &str) -> Result<(), DidaError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        set_private_dir(parent)?;
    }

    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(contents.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

#[cfg(unix)]
fn set_private_dir(path: &Path) -> Result<(), DidaError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[cfg(not(unix))]
fn set_private_dir(_path: &Path) -> Result<(), DidaError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;
    use crate::test_util::{EnvGuard, env_lock};

    #[test]
    fn roundtrips_profiles_and_creates_private_paths() {
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("dida365");

        let mut config = AppConfig::default();
        let profile = config.profile_mut("work");
        profile.token = Some("secret-token".to_string());
        profile.api_base_url = Some("https://api.example.test".to_string());
        profile.oauth = Some(OAuthConfig {
            client_id: Some("client".to_string()),
            client_secret: Some("shh".to_string()),
            redirect_uri: Some("http://127.0.0.1:8765/callback".to_string()),
        });

        config.save_to(&dir).expect("save");
        let loaded = AppConfig::load_from(&dir).expect("load");
        assert_eq!(loaded, config);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let file_mode = fs::metadata(dir.join(CONFIG_FILE))
                .expect("config metadata")
                .permissions()
                .mode()
                & 0o777;
            let dir_mode = fs::metadata(&dir)
                .expect("dir metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(file_mode, 0o600);
            assert_eq!(dir_mode, 0o700);
        }
    }

    #[test]
    fn missing_config_file_is_an_empty_config() {
        let root = tempdir().expect("tempdir");
        let config = AppConfig::load_from(root.path()).expect("load");
        assert!(config.profiles.is_empty());
    }

    #[test]
    fn config_dir_env_override_is_honoured() {
        let _lock = env_lock();
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("custom");
        let _guard = EnvGuard::set(CONFIG_DIR_ENV, &dir.to_string_lossy());

        let mut config = AppConfig::default();
        config.profile_mut("default").token = Some("from-env-dir".to_string());
        config.save().expect("save");

        assert!(dir.join(CONFIG_FILE).exists());
        let loaded = AppConfig::load().expect("load");
        assert_eq!(
            loaded
                .profile("default")
                .and_then(|profile| profile.token.as_deref()),
            Some("from-env-dir")
        );
    }

    #[test]
    fn fallback_token_file_is_private_and_trimmed() {
        let _lock = env_lock();
        let root = tempdir().expect("tempdir");
        let dir = root.path().join("dida365");
        let _guard = EnvGuard::set(CONFIG_DIR_ENV, &dir.to_string_lossy());

        AppConfig::write_fallback_token("  file-token\n").expect("write token");
        assert_eq!(
            AppConfig::read_fallback_token()
                .expect("read token")
                .as_deref(),
            Some("file-token")
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(AppConfig::default_token_path())
                .expect("token metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn malformed_config_reports_a_config_error() {
        let root = tempdir().expect("tempdir");
        fs::write(root.path().join(CONFIG_FILE), "not = [valid").expect("write");
        let error = AppConfig::load_from(root.path()).expect_err("must fail");
        assert!(matches!(error, DidaError::Config(_)));
    }
}

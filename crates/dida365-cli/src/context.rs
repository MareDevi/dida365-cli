//! Runtime context shared by all command handlers.

use dida365_api::{
    AppConfig, DEFAULT_API_BASE_URL, DEFAULT_OAUTH_BASE_URL, DidaClient, DidaError,
    WebSessionClient, resolve_cookie, resolve_token,
};

use crate::cli::Cli;
use crate::output::{OutputFormat, OutputWriter};

/// Loaded configuration and resolved global options.
#[derive(Debug)]
pub struct RuntimeContext {
    config: AppConfig,
    profile: String,
    output: OutputWriter,
    token: Option<String>,
    cookie: Option<String>,
    api_base_url: String,
    oauth_base_url: String,
}

impl RuntimeContext {
    /// Load the configuration and resolve every global option.
    pub fn load(cli: &Cli) -> anyhow::Result<Self> {
        let config = AppConfig::load()?;
        let profile = cli.profile.clone();
        let profile_config = config.profile(&profile).cloned().unwrap_or_default();

        let api_base_url = cli
            .api_base
            .clone()
            .or(profile_config.api_base_url)
            .unwrap_or_else(|| DEFAULT_API_BASE_URL.to_string());
        let oauth_base_url = cli
            .oauth_base
            .clone()
            .or(profile_config.oauth_base_url)
            .unwrap_or_else(|| DEFAULT_OAUTH_BASE_URL.to_string());
        let token = resolve_token(cli.token.as_deref(), &config, &profile).ok();
        let cookie = resolve_cookie(cli.cookie.as_deref(), &config, &profile).ok();
        let output = OutputWriter::new(OutputFormat::resolve(cli.format, cli.json), cli.no_color);

        Ok(Self {
            config,
            profile,
            output,
            token,
            cookie,
            api_base_url,
            oauth_base_url,
        })
    }

    /// Loaded configuration.
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Mutable configuration, for commands that persist changes.
    pub fn config_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }

    /// Active profile name.
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// Output writer for the selected format and color mode.
    pub fn output(&self) -> &OutputWriter {
        &self.output
    }

    /// Resolved bearer token, if any.
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// Update the in-memory token after a login or `token set`.
    pub fn set_token(&mut self, token: Option<String>) {
        self.token = token;
    }

    /// Resolved web session cookie, if any.
    pub fn cookie(&self) -> Option<&str> {
        self.cookie.as_deref()
    }

    /// Update the in-memory cookie after a web login or `cookie set`.
    pub fn set_cookie(&mut self, cookie: Option<String>) {
        self.cookie = cookie;
    }

    /// Effective OpenAPI base URL.
    pub fn api_base_url(&self) -> &str {
        &self.api_base_url
    }

    /// Effective OAuth base URL.
    pub fn oauth_base_url(&self) -> &str {
        &self.oauth_base_url
    }

    /// Persist the configuration.
    pub fn save_config(&self) -> anyhow::Result<()> {
        self.config.save()?;
        Ok(())
    }

    /// Build an authenticated OpenAPI client.
    pub fn open_client(&self) -> anyhow::Result<DidaClient> {
        let token = self.token.clone().ok_or(DidaError::MissingToken)?;
        Ok(DidaClient::with_base_urls(
            token,
            &self.api_base_url,
            &self.oauth_base_url,
        ))
    }

    /// Build a web-session client for the course timetable endpoints.
    pub fn web_client(&self) -> anyhow::Result<WebSessionClient> {
        let cookie = self.cookie.clone().ok_or(DidaError::MissingCookie)?;
        Ok(WebSessionClient::with_base_url(cookie, &self.api_base_url))
    }
}

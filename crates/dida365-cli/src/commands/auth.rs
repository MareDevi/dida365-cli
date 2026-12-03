//! Authentication commands.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, anyhow, bail};
use dida365_api::{
    AppConfig, DidaClient, DidaError, OAuthAuthorizeParams, OAuthConfig, build_authorize_url,
    endpoints::{get_preferences, list_timetables, oauth_exchange_code, revoke_token, web_signon},
};
use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use url::Url;

use crate::cli::{
    AuthCommand, CookieCommand, CookieSetArgs, LoginArgs, TokenCommand, TokenSetArgs, WebLoginArgs,
};
use crate::context::RuntimeContext;
use crate::output::{OutputFormat, mask_secret};

/// Dispatch an authentication subcommand.
pub async fn run(command: AuthCommand, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    match command {
        AuthCommand::Login(args) => login(args, ctx).await,
        AuthCommand::Token(args) => token(args.command, ctx).await,
        AuthCommand::WebLogin(args) => web_login(args, ctx).await,
        AuthCommand::Cookie(args) => cookie(args.command, ctx).await,
        AuthCommand::Revoke => revoke(ctx).await,
        AuthCommand::Status => status(ctx).await,
    }
}

async fn login(args: LoginArgs, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    let profile = ctx.profile().to_string();
    let profile_config = ctx.config().profile(&profile).cloned().unwrap_or_default();
    let oauth = profile_config.oauth.unwrap_or_default();

    let client_id = args.client_id.or(oauth.client_id).ok_or_else(|| {
        anyhow!("missing OAuth client id: pass --client-id or set it in the profile")
    })?;
    let client_secret = args.client_secret.or(oauth.client_secret).ok_or_else(|| {
        anyhow!("missing OAuth client secret: pass --client-secret or set it in the profile")
    })?;
    let redirect_uri = args
        .redirect_uri
        .or(oauth.redirect_uri)
        .unwrap_or_else(|| format!("http://127.0.0.1:{}/callback", args.port));

    let state = random_state();
    let authorize_url = build_authorize_url(
        ctx.oauth_base_url(),
        &OAuthAuthorizeParams {
            client_id: client_id.clone(),
            scope: args.scope.clone(),
            state: state.clone(),
            redirect_uri: redirect_uri.clone(),
        },
    )?;
    ctx.output().message(&format!(
        "Open this URL in your browser:\n{authorize_url}\n"
    ))?;

    let code = if args.manual {
        ctx.output()
            .message("Paste the authorization code from the redirect URL:")?;
        let code = read_line().await?;
        if code.is_empty() {
            bail!("no authorization code provided");
        }
        code
    } else {
        let port = redirect_port(&redirect_uri, args.port);
        ctx.output().message(&format!(
            "Waiting for the OAuth callback on 127.0.0.1:{port}..."
        ))?;
        wait_for_code(port, &state).await?
    };

    let oauth_client = DidaClient::with_base_urls("", ctx.api_base_url(), ctx.oauth_base_url());
    let token = oauth_exchange_code(
        &oauth_client,
        &client_id,
        &client_secret,
        &code,
        Some(&redirect_uri),
        Some(&args.scope),
    )
    .await?;

    let saved = token.access_token;
    {
        let profile_config = ctx.config_mut().profile_mut(&profile);
        profile_config.token = Some(saved.clone());
        profile_config.oauth = Some(OAuthConfig {
            client_id: Some(client_id),
            client_secret: Some(client_secret),
            redirect_uri: Some(redirect_uri),
        });
    }
    ctx.save_config()?;
    ctx.set_token(Some(saved.clone()));
    ctx.output().success(&format!(
        "Authenticated. Token saved for profile '{profile}' ({}).",
        mask_secret(&saved)
    ))?;
    Ok(())
}

async fn token(command: TokenCommand, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    match command {
        TokenCommand::Set(args) => set_token(args, ctx).await,
        TokenCommand::Show => show_token(ctx),
        TokenCommand::Clear => clear_token(ctx),
    }
}

async fn set_token(args: TokenSetArgs, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    let value = match args.token {
        Some(value) => value,
        None => {
            ctx.output().message("Bearer token:")?;
            read_line().await?
        }
    };
    let value = value.trim();
    if value.is_empty() {
        bail!("token must not be empty");
    }

    let profile = ctx.profile().to_string();
    ctx.config_mut().profile_mut(&profile).token = Some(value.to_string());
    ctx.save_config()?;
    ctx.set_token(Some(value.to_string()));
    ctx.output().success(&format!(
        "Token saved for profile '{profile}' ({}).",
        mask_secret(value)
    ))?;
    Ok(())
}

fn show_token(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let token = ctx.token().ok_or_else(|| {
        anyhow!("no token configured; run `dida365 auth login` or `dida365 auth token set`")
    })?;
    ctx.output().message(&mask_secret(token))?;
    Ok(())
}

fn clear_token(ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    let profile = ctx.profile().to_string();
    ctx.config_mut().profile_mut(&profile).token = None;
    ctx.save_config()?;

    let fallback = AppConfig::default_token_path();
    if fallback.exists() {
        std::fs::remove_file(&fallback)
            .with_context(|| format!("failed to remove {}", fallback.display()))?;
    }
    ctx.set_token(None);
    ctx.output()
        .message(&format!("Token cleared for profile '{profile}'."))?;
    Ok(())
}

/// Structured confirmation for `auth web-login` JSON output.
#[derive(Debug, Serialize)]
struct WebLoginReport {
    authenticated: bool,
    profile: String,
    #[serde(rename = "apiBaseUrl")]
    api_base_url: String,
    username: String,
    cookie: String,
}

async fn web_login(args: WebLoginArgs, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    if args.password.is_some() {
        ctx.output().warning(
            "Passing --password on the command line can leak it through shell history; prefer --password-stdin.",
        )?;
    }

    let profile = ctx.profile().to_string();
    let mut stdin = BufReader::new(tokio::io::stdin());
    let username = match args.username {
        Some(username) => username.trim().to_string(),
        None => {
            ctx.output().message("Dida365 username or email:")?;
            read_line_from(&mut stdin).await?
        }
    };
    if username.is_empty() {
        bail!("username must not be empty");
    }

    let password = match args.password {
        Some(password) => password,
        None => {
            ctx.output().message("Password:")?;
            read_line_from(&mut stdin).await?
        }
    };
    if password.is_empty() {
        bail!("password must not be empty");
    }

    let signon = web_signon(ctx.api_base_url(), &username, &password).await?;
    let cookie = signon.token.trim().to_string();
    if cookie.is_empty() {
        bail!("the sign-in response did not include a web session cookie");
    }

    ctx.config_mut().profile_mut(&profile).cookie = Some(cookie.clone());
    ctx.save_config()?;
    AppConfig::write_fallback_cookie(&cookie)?;
    ctx.set_cookie(Some(cookie.clone()));

    if matches!(
        ctx.output().format(),
        OutputFormat::Json | OutputFormat::Compact
    ) {
        return ctx.output().json(&WebLoginReport {
            authenticated: true,
            profile,
            api_base_url: ctx.api_base_url().to_string(),
            username,
            cookie: mask_secret(&cookie),
        });
    }

    ctx.output().success(&format!(
        "Web session established. Cookie saved for profile '{profile}' ({}).",
        mask_secret(&cookie)
    ))?;
    Ok(())
}

async fn cookie(command: CookieCommand, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    match command {
        CookieCommand::Set(args) => set_cookie(args, ctx).await,
        CookieCommand::Show => show_cookie(ctx),
        CookieCommand::Clear => clear_cookie(ctx),
    }
}

async fn set_cookie(args: CookieSetArgs, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    let value = match args.cookie {
        Some(value) => value,
        None => {
            ctx.output()
                .message("Web session cookie (with or without a leading `t=`):")?;
            read_line().await?
        }
    };
    let value = value.trim();
    let value = value.strip_prefix("t=").unwrap_or(value);
    if value.is_empty() {
        bail!("cookie must not be empty");
    }

    let profile = ctx.profile().to_string();
    ctx.config_mut().profile_mut(&profile).cookie = Some(value.to_string());
    ctx.save_config()?;
    AppConfig::write_fallback_cookie(value)?;
    ctx.set_cookie(Some(value.to_string()));
    ctx.output().success(&format!(
        "Cookie saved for profile '{profile}' ({}).",
        mask_secret(value)
    ))?;
    Ok(())
}

fn show_cookie(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let cookie = ctx.cookie().ok_or_else(|| {
        anyhow!(
            "no web session cookie configured; run `dida365 auth web-login` or `dida365 auth cookie set`"
        )
    })?;
    ctx.output().message(&mask_secret(cookie))?;
    Ok(())
}

fn clear_cookie(ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    let profile = ctx.profile().to_string();
    ctx.config_mut().profile_mut(&profile).cookie = None;
    ctx.save_config()?;

    let fallback = AppConfig::default_cookie_path();
    if fallback.exists() {
        std::fs::remove_file(&fallback)
            .with_context(|| format!("failed to remove {}", fallback.display()))?;
    }
    ctx.set_cookie(None);
    ctx.output()
        .message(&format!("Cookie cleared for profile '{profile}'."))?;
    Ok(())
}

async fn revoke(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let token = ctx
        .token()
        .ok_or_else(|| anyhow!("no token configured; nothing to revoke"))?
        .to_string();
    let client = ctx.open_client()?;
    revoke_token(&client, &token).await?;
    ctx.output().success("Token revoked.")?;
    Ok(())
}

/// Structured status report for JSON and compact output.
#[derive(Debug, Serialize)]
struct StatusReport {
    authenticated: bool,
    profile: String,
    #[serde(rename = "apiBaseUrl")]
    api_base_url: String,
    #[serde(rename = "timeZone", skip_serializing_if = "Option::is_none")]
    time_zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(rename = "webAuthenticated")]
    web_authenticated: bool,
    #[serde(rename = "timetableCount", skip_serializing_if = "Option::is_none")]
    timetable_count: Option<usize>,
    #[serde(rename = "webError", skip_serializing_if = "Option::is_none")]
    web_error: Option<String>,
}

async fn status(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let structured = matches!(
        ctx.output().format(),
        OutputFormat::Json | OutputFormat::Compact
    );

    let (authenticated, time_zone, error) = match ctx.token() {
        None => (false, None, Some("no token configured".to_string())),
        Some(_) => {
            let client = ctx.open_client()?;
            match get_preferences(&client).await {
                Ok(preference) => (true, preference.time_zone, None),
                Err(DidaError::Unauthorized | DidaError::Forbidden) => (
                    false,
                    None,
                    Some("The API rejected the configured token (401/403).".to_string()),
                ),
                Err(error) => return Err(error.into()),
            }
        }
    };
    let (web_authenticated, timetable_count, web_error) = check_web(ctx).await?;

    let report = StatusReport {
        authenticated,
        profile: ctx.profile().to_string(),
        api_base_url: ctx.api_base_url().to_string(),
        time_zone,
        error,
        web_authenticated,
        timetable_count,
        web_error,
    };

    if structured {
        return ctx.output().json(&report);
    }

    if report.authenticated {
        ctx.output().success(&format!(
            "Authenticated (profile '{}', api {}).",
            report.profile, report.api_base_url
        ))?;
        if let Some(time_zone) = &report.time_zone {
            ctx.output()
                .message(&format!("Account time zone: {time_zone}"))?;
        }
    } else if ctx.token().is_none() {
        ctx.output().message(
            "Not authenticated: no token configured. Run `dida365 auth login` or `dida365 auth token set`.",
        )?;
    } else if let Some(error) = &report.error {
        ctx.output().warning(error)?;
    }

    if report.web_authenticated {
        ctx.output().message(&format!(
            "Web session authenticated ({} timetables).",
            report.timetable_count.unwrap_or(0)
        ))?;
    } else if let Some(web_error) = &report.web_error {
        ctx.output().warning(&format!("Web session: {web_error}"))?;
    }
    Ok(())
}

async fn check_web(ctx: &RuntimeContext) -> anyhow::Result<(bool, Option<usize>, Option<String>)> {
    if ctx.cookie().is_none() {
        return Ok((
            false,
            None,
            Some("no web session cookie configured".to_string()),
        ));
    }
    let client = ctx.web_client()?;
    match list_timetables(&client).await {
        Ok(timetables) => Ok((true, Some(timetables.len()), None)),
        Err(DidaError::Unauthorized | DidaError::Forbidden) => Ok((
            false,
            None,
            Some(
                "The web session cookie was rejected (401/403); run `dida365 auth web-login`."
                    .to_string(),
            ),
        )),
        Err(error) => Ok((false, None, Some(error.to_string()))),
    }
}

fn random_state() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{nanos:032x}{:08x}", std::process::id())
}

fn redirect_port(redirect_uri: &str, fallback: u16) -> u16 {
    Url::parse(redirect_uri)
        .ok()
        .and_then(|url| url.port_or_known_default())
        .unwrap_or(fallback)
}

async fn read_line() -> anyhow::Result<String> {
    read_line_from(&mut BufReader::new(tokio::io::stdin())).await
}

async fn read_line_from(reader: &mut BufReader<tokio::io::Stdin>) -> anyhow::Result<String> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .await
        .context("failed to read input")?;
    Ok(line.trim().to_string())
}

async fn wait_for_code(port: u16, expected_state: &str) -> anyhow::Result<String> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .await
        .with_context(|| format!("failed to bind callback listener on 127.0.0.1:{port}"))?;
    let (mut stream, _) = listener
        .accept()
        .await
        .context("failed to accept the OAuth callback")?;

    let mut buffer = [0u8; 8192];
    let read = stream
        .read(&mut buffer)
        .await
        .context("failed to read the OAuth callback")?;
    let request = String::from_utf8_lossy(&buffer[..read]);
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let callback_url =
        Url::parse(&format!("http://127.0.0.1{target}")).context("invalid OAuth callback URL")?;
    let params: HashMap<String, String> = callback_url.query_pairs().into_owned().collect();

    let outcome = if let Some(error) = params.get("error") {
        let description = params
            .get("error_description")
            .map(String::as_str)
            .unwrap_or("no description");
        Err(anyhow!("authorization failed: {error} ({description})"))
    } else if params.get("state").map(String::as_str) != Some(expected_state) {
        Err(anyhow!("OAuth state mismatch"))
    } else if let Some(code) = params.get("code") {
        Ok(code.clone())
    } else {
        Err(anyhow!("OAuth callback did not include a code"))
    };

    let (status, message) = match &outcome {
        Ok(_) => (
            "200 OK",
            "Authorization complete. You can close this window.".to_string(),
        ),
        Err(error) => ("400 Bad Request", format!("Authorization failed: {error}")),
    };
    let body = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>dida365</title></head><body><p>{message}</p></body></html>"
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.flush().await;

    outcome
}

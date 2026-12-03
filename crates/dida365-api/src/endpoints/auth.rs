//! OAuth2 endpoints: authorization-code exchange and token revocation.

use reqwest::header::{ACCEPT, CONTENT_TYPE, ORIGIN, REFERER, SET_COOKIE, USER_AGENT};
use url::form_urlencoded;

use crate::auth::{OAuthTokenResponse, WebSignonResponse};
use crate::client::{
    DEFAULT_BROWSER_UA, DEFAULT_SIGNIN_REFERER, DEFAULT_WEB_ORIGIN, DEFAULT_X_DEVICE, DidaClient,
    decode_json, handle_response,
};
use crate::error::DidaError;

/// Exchange an authorization code for an access token.
///
/// Sends `POST /oauth/token` with HTTP Basic authentication and a
/// `application/x-www-form-urlencoded` body, as required by Dida365.
pub async fn oauth_exchange_code(
    client: &DidaClient,
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: Option<&str>,
    scope: Option<&str>,
) -> Result<OAuthTokenResponse, DidaError> {
    let client_id = require("client_id", client_id)?;
    let client_secret = require("client_secret", client_secret)?;
    let code = require("code", code)?;

    let body = {
        let mut serializer = form_urlencoded::Serializer::new(String::new());
        serializer.append_pair("code", code);
        serializer.append_pair("grant_type", "authorization_code");
        if let Some(scope) = scope {
            serializer.append_pair("scope", scope);
        }
        if let Some(redirect_uri) = redirect_uri {
            serializer.append_pair("redirect_uri", redirect_uri);
        }
        serializer.finish()
    };

    let response = client
        .http_client()
        .post(client.oauth_url("/oauth/token"))
        .basic_auth(client_id, Some(client_secret))
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await?;

    decode_json(handle_response(response).await?).await
}

/// Revoke an access token.
///
/// Sends `POST /oauth/revoke` as `multipart/form-data` with a `token` field.
pub async fn revoke_token(client: &DidaClient, token: &str) -> Result<(), DidaError> {
    let token = require("token", token)?;
    let form = reqwest::multipart::Form::new().text("token", token.to_string());

    let response = client
        .http_client()
        .post(client.api_url("/oauth/revoke"))
        .multipart(form)
        .send()
        .await?;

    handle_response(response).await?;
    Ok(())
}

/// Sign in to the web application and obtain a session cookie value.
///
/// Sends `POST /api/v2/user/signon?wc=true&remember=true` with the browser
/// headers Dida365 requires. The `token` field of the response body is the
/// value of the `t` cookie; when the body omits it, the `Set-Cookie` header is
/// used instead.
pub async fn web_signon(
    api_base_url: &str,
    username: &str,
    password: &str,
) -> Result<WebSignonResponse, DidaError> {
    let username = require("username", username)?;
    let password = require("password", password)?;
    let base = api_base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err(DidaError::InvalidInput(
            "api_base_url must not be empty".to_string(),
        ));
    }

    let response = reqwest::Client::new()
        .post(format!("{base}/api/v2/user/signon"))
        .query(&[("wc", "true"), ("remember", "true")])
        .header(USER_AGENT, DEFAULT_BROWSER_UA)
        .header(ACCEPT, "application/json")
        .header(ORIGIN, DEFAULT_WEB_ORIGIN)
        .header(REFERER, DEFAULT_SIGNIN_REFERER)
        .header("x-device", DEFAULT_X_DEVICE)
        .json(&serde_json::json!({"username": username, "password": password}))
        .send()
        .await?;

    let response = handle_response(response).await?;
    let status = response.status().as_u16();
    let cookie = response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(session_cookie_value);
    let text = response.text().await?;
    if text.trim().is_empty() {
        return Err(DidaError::Api {
            status,
            body: "empty signon response body".to_string(),
        });
    }

    let mut signon: WebSignonResponse =
        serde_json::from_str(&text).map_err(|error| DidaError::Api {
            status,
            body: format!("invalid signon response: {error}: {text}"),
        })?;
    if signon.token.trim().is_empty() {
        signon.token = cookie.unwrap_or_default();
    }
    if signon.token.trim().is_empty() {
        return Err(DidaError::Api {
            status,
            body: format!("signon response did not include a web session token: {text}"),
        });
    }
    Ok(signon)
}

fn session_cookie_value(header: &str) -> Option<String> {
    header.split(';').find_map(|part| {
        let (name, value) = part.split_once('=')?;
        if name.trim() != "t" {
            return None;
        }
        let value = value.trim();
        if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        }
    })
}

fn require<'a>(field: &str, value: &'a str) -> Result<&'a str, DidaError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(DidaError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use serde_json::json;
    use wiremock::matchers::{
        body_json, body_string_contains, header, header_regex, method, path, query_param,
    };
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn client(server: &MockServer) -> DidaClient {
        DidaClient::with_base_urls("", server.uri(), server.uri())
    }

    #[tokio::test]
    async fn exchanges_code_with_basic_auth_and_form_body() {
        let server = MockServer::start().await;
        let expected_basic = format!("Basic {}", STANDARD.encode("app-id:app-secret"));
        Mock::given(method("POST"))
            .and(path("/oauth/token"))
            .and(header("authorization", expected_basic))
            .and(header("content-type", "application/x-www-form-urlencoded"))
            .and(body_string_contains("code=the-code"))
            .and(body_string_contains("grant_type=authorization_code"))
            .and(body_string_contains("scope=tasks%3Aread"))
            .and(body_string_contains(
                "redirect_uri=http%3A%2F%2F127.0.0.1%2Fcallback",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "access-1",
                "token_type": "bearer",
                "expires_in": 3600,
            })))
            .mount(&server)
            .await;

        let response = oauth_exchange_code(
            &client(&server),
            "app-id",
            "app-secret",
            "the-code",
            Some("http://127.0.0.1/callback"),
            Some("tasks:read"),
        )
        .await
        .expect("exchange");

        assert_eq!(response.access_token, "access-1");
        assert_eq!(response.token_type.as_deref(), Some("bearer"));
        assert_eq!(response.expires_in, Some(3600));
    }

    #[tokio::test]
    async fn exchange_maps_unauthorized_and_rejects_blank_input() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/oauth/token"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let result =
            oauth_exchange_code(&client(&server), "id", "secret", "code", None, None).await;
        assert!(matches!(result, Err(DidaError::Unauthorized)));

        let result = oauth_exchange_code(&client(&server), "", "secret", "code", None, None).await;
        assert!(matches!(result, Err(DidaError::InvalidInput(_))));
    }

    #[tokio::test]
    async fn revokes_token_as_multipart_form() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/oauth/revoke"))
            .and(header_regex(
                "content-type",
                "^multipart/form-data; boundary=",
            ))
            .and(body_string_contains("name=\"token\""))
            .and(body_string_contains("access-1"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        revoke_token(&client(&server), "access-1")
            .await
            .expect("revoke");
    }

    #[tokio::test]
    async fn revoke_maps_forbidden_and_rejects_blank_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/oauth/revoke"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;

        let result = revoke_token(&client(&server), "access-1").await;
        assert!(matches!(result, Err(DidaError::Forbidden)));

        let result = revoke_token(&client(&server), "  ").await;
        assert!(matches!(result, Err(DidaError::InvalidInput(_))));
    }

    #[tokio::test]
    async fn exchange_hits_oauth_base_while_revoke_hits_api_base() {
        let api_server = MockServer::start().await;
        let oauth_server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/oauth/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "exchange-token",
            })))
            .expect(1)
            .mount(&oauth_server)
            .await;
        Mock::given(method("POST"))
            .and(path("/oauth/revoke"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&api_server)
            .await;

        let client = DidaClient::with_base_urls("", api_server.uri(), oauth_server.uri());
        let token = oauth_exchange_code(&client, "id", "secret", "code", None, None)
            .await
            .expect("exchange");
        assert_eq!(token.access_token, "exchange-token");
        revoke_token(&client, "exchange-token")
            .await
            .expect("revoke");
    }

    #[tokio::test]
    async fn web_signon_sends_browser_headers_and_returns_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v2/user/signon"))
            .and(query_param("wc", "true"))
            .and(query_param("remember", "true"))
            .and(header_regex(
                "user-agent",
                r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
            ))
            .and(header("origin", DEFAULT_WEB_ORIGIN))
            .and(header("referer", DEFAULT_SIGNIN_REFERER))
            .and(header_regex(
                "x-device",
                r#""platform":"web".*"version":8000"#,
            ))
            .and(body_json(json!({
                "username": "u@example.com",
                "password": "pw",
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "token": "web-token",
                "userId": "user-1",
                "pro": true,
            })))
            .mount(&server)
            .await;

        let response = web_signon(&server.uri(), "u@example.com", "pw")
            .await
            .expect("signon");
        assert_eq!(response.token, "web-token");
        assert_eq!(response.user_id.as_deref(), Some("user-1"));
        assert_eq!(response.pro, Some(true));
    }

    #[tokio::test]
    async fn web_signon_falls_back_to_the_set_cookie_header() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v2/user/signon"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("set-cookie", "t=cookie-token; Path=/; HttpOnly")
                    .set_body_json(json!({"userId": "user-1"})),
            )
            .mount(&server)
            .await;

        let response = web_signon(&server.uri(), "u@example.com", "pw")
            .await
            .expect("signon");
        assert_eq!(response.token, "cookie-token");
    }

    #[tokio::test]
    async fn web_signon_surfaces_server_errors_and_rejects_blank_input() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v2/user/signon"))
            .respond_with(ResponseTemplate::new(400).set_body_json(json!({
                "errorCode": "username_password_not_match",
            })))
            .mount(&server)
            .await;

        match web_signon(&server.uri(), "u@example.com", "wrong").await {
            Err(DidaError::Api { status, body }) => {
                assert_eq!(status, 400);
                assert!(body.contains("username_password_not_match"));
            }
            other => panic!("unexpected result: {other:?}"),
        }

        let result = web_signon(&server.uri(), "  ", "pw").await;
        assert!(matches!(result, Err(DidaError::InvalidInput(_))));
        let result = web_signon(&server.uri(), "u@example.com", "  ").await;
        assert!(matches!(result, Err(DidaError::InvalidInput(_))));
    }
}

//! HTTP client and reusable request helpers for the Dida365 OpenAPI.

use reqwest::{Client, Response, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::DidaError;

/// Default OpenAPI base URL.
pub const DEFAULT_API_BASE_URL: &str = "https://api.dida365.com";
/// Default OAuth base URL.
pub const DEFAULT_OAUTH_BASE_URL: &str = "https://dida365.com";
/// Browser user agent required by the Dida365 web endpoints.
pub const DEFAULT_BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36";
/// Origin header expected by the Dida365 web endpoints.
pub const DEFAULT_WEB_ORIGIN: &str = "https://dida365.com";
/// Referer header expected by the web application API.
pub const DEFAULT_WEB_REFERER: &str = "https://dida365.com/webapp/";
/// Referer header expected by the sign-in endpoint.
pub const DEFAULT_SIGNIN_REFERER: &str = "https://dida365.com/signin";
/// Web client descriptor sent as `x-device` when signing in.
pub const DEFAULT_X_DEVICE: &str = r#"{"platform":"web","os":"Linux x86_64","device":"Chrome 142.0.0.0","name":"","version":8000,"id":"660000000000000000000001","channel":"website","campaign":"","websocket":""}"#;
/// Authenticated Dida365 OpenAPI client.
#[derive(Debug, Clone)]
pub struct DidaClient {
    http: Client,
    token: String,
    api_base_url: String,
    oauth_base_url: String,
}

impl DidaClient {
    /// Create a client using the production base URLs.
    pub fn new(token: impl Into<String>) -> Self {
        Self::with_base_urls(token, DEFAULT_API_BASE_URL, DEFAULT_OAUTH_BASE_URL)
    }

    /// Create a client with explicit base URLs, useful for tests and proxies.
    pub fn with_base_urls(
        token: impl Into<String>,
        api_base_url: impl Into<String>,
        oauth_base_url: impl Into<String>,
    ) -> Self {
        Self {
            http: Client::new(),
            token: token.into(),
            api_base_url: normalize_base(api_base_url.into(), DEFAULT_API_BASE_URL),
            oauth_base_url: normalize_base(oauth_base_url.into(), DEFAULT_OAUTH_BASE_URL),
        }
    }

    /// OpenAPI base URL without a trailing slash.
    pub fn api_base_url(&self) -> &str {
        &self.api_base_url
    }

    /// OAuth base URL without a trailing slash.
    pub fn oauth_base_url(&self) -> &str {
        &self.oauth_base_url
    }

    pub(crate) fn http_client(&self) -> &Client {
        &self.http
    }

    pub(crate) fn api_url(&self, path: &str) -> String {
        join_url(&self.api_base_url, path)
    }

    pub(crate) fn oauth_url(&self, path: &str) -> String {
        join_url(&self.oauth_base_url, path)
    }

    /// GET a JSON document.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, DidaError> {
        let response = self
            .http
            .get(self.api_url(path))
            .bearer_auth(&self.token)
            .send()
            .await?;
        decode_json(handle_response(response).await?).await
    }

    /// GET a JSON document with query parameters.
    pub async fn get_json_with_query<T, Q>(&self, path: &str, query: &Q) -> Result<T, DidaError>
    where
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
    {
        let response = self
            .http
            .get(self.api_url(path))
            .bearer_auth(&self.token)
            .query(query)
            .send()
            .await?;
        decode_json(handle_response(response).await?).await
    }

    /// POST a JSON body and decode a JSON response.
    pub async fn post_json<B, T>(&self, path: &str, body: &B) -> Result<T, DidaError>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let response = self
            .http
            .post(self.api_url(path))
            .bearer_auth(&self.token)
            .json(body)
            .send()
            .await?;
        decode_json(handle_response(response).await?).await
    }

    /// POST with no body and decode a JSON response.
    pub async fn post_empty_body_json<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<T, DidaError> {
        let response = self
            .http
            .post(self.api_url(path))
            .bearer_auth(&self.token)
            .send()
            .await?;
        decode_json(handle_response(response).await?).await
    }

    /// POST with no body and ignore an empty success response.
    pub async fn post_empty(&self, path: &str) -> Result<(), DidaError> {
        let response = self
            .http
            .post(self.api_url(path))
            .bearer_auth(&self.token)
            .send()
            .await?;
        handle_response(response).await?;
        Ok(())
    }

    /// DELETE and ignore an empty success response.
    pub async fn delete_empty(&self, path: &str) -> Result<(), DidaError> {
        let response = self
            .http
            .delete(self.api_url(path))
            .bearer_auth(&self.token)
            .send()
            .await?;
        handle_response(response).await?;
        Ok(())
    }

    /// DELETE and decode a JSON response.
    pub async fn delete_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, DidaError> {
        let response = self
            .http
            .delete(self.api_url(path))
            .bearer_auth(&self.token)
            .send()
            .await?;
        decode_json(handle_response(response).await?).await
    }

    /// DELETE with query parameters and decode a JSON response.
    pub async fn delete_json_with_query<T, Q>(&self, path: &str, query: &Q) -> Result<T, DidaError>
    where
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
    {
        let response = self
            .http
            .delete(self.api_url(path))
            .bearer_auth(&self.token)
            .query(query)
            .send()
            .await?;
        decode_json(handle_response(response).await?).await
    }

    /// POST an arbitrary JSON value and return the raw JSON response.
    ///
    /// An empty success body is returned as [`Value::Null`].
    pub async fn post_raw_json(&self, path: &str, body: &Value) -> Result<Value, DidaError> {
        let response = self
            .http
            .post(self.api_url(path))
            .bearer_auth(&self.token)
            .json(body)
            .send()
            .await?;
        let response = handle_response(response).await?;
        let status = response.status().as_u16();
        let text = response.text().await?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|error| DidaError::Api {
            status,
            body: format!("invalid JSON response: {error}"),
        })
    }
}

/// Web-session client for the Dida365 course endpoints.
///
/// Every request sends the `t` session cookie plus the browser headers the
/// web application requires; the OpenAPI Bearer token is not used here.
#[derive(Debug, Clone)]
pub struct WebSessionClient {
    http: Client,
    cookie: String,
    api_base_url: String,
}

impl WebSessionClient {
    /// Create a client using the production base URL.
    pub fn new(cookie: impl Into<String>) -> Self {
        Self::with_base_url(cookie, DEFAULT_API_BASE_URL)
    }

    /// Create a client with an explicit base URL, useful for tests and proxies.
    pub fn with_base_url(cookie: impl Into<String>, api_base_url: impl Into<String>) -> Self {
        let cookie = cookie.into();
        let cookie = cookie.trim();
        let cookie = cookie.strip_prefix("t=").unwrap_or(cookie);
        Self {
            http: Client::new(),
            cookie: cookie.to_string(),
            api_base_url: normalize_base(api_base_url.into(), DEFAULT_API_BASE_URL),
        }
    }

    /// API base URL without a trailing slash.
    pub fn api_base_url(&self) -> &str {
        &self.api_base_url
    }

    fn cookie_header(&self) -> String {
        format!("t={}", self.cookie)
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, join_url(&self.api_base_url, path))
            .header(reqwest::header::COOKIE, self.cookie_header())
            .header(reqwest::header::USER_AGENT, DEFAULT_BROWSER_UA)
            .header(reqwest::header::ACCEPT, "application/json")
            .header(reqwest::header::ORIGIN, DEFAULT_WEB_ORIGIN)
            .header(reqwest::header::REFERER, DEFAULT_WEB_REFERER)
    }

    /// GET a JSON document.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, DidaError> {
        let response = self.request(reqwest::Method::GET, path).send().await?;
        decode_json(handle_response(response).await?).await
    }

    /// POST an arbitrary JSON value and return the raw JSON response.
    ///
    /// An empty success body is returned as [`Value::Null`].
    pub async fn post_raw_json(&self, path: &str, body: &Value) -> Result<Value, DidaError> {
        let response = self
            .request(reqwest::Method::POST, path)
            .json(body)
            .send()
            .await?;
        let response = handle_response(response).await?;
        let status = response.status().as_u16();
        let text = response.text().await?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|error| DidaError::Api {
            status,
            body: format!("invalid JSON response: {error}"),
        })
    }
}

fn normalize_base(base: String, default: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        default.to_string()
    } else {
        trimmed.to_string()
    }
}

fn join_url(base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

pub(crate) async fn handle_response(response: Response) -> Result<Response, DidaError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }

    match status {
        StatusCode::UNAUTHORIZED => Err(DidaError::Unauthorized),
        StatusCode::FORBIDDEN => Err(DidaError::Forbidden),
        StatusCode::NOT_FOUND => Err(DidaError::NotFound),
        other => {
            let body = response.text().await.unwrap_or_default();
            Err(DidaError::Api {
                status: other.as_u16(),
                body,
            })
        }
    }
}

pub(crate) async fn decode_json<T: DeserializeOwned>(response: Response) -> Result<T, DidaError> {
    let status = response.status().as_u16();
    let text = response.text().await?;
    if text.trim().is_empty() {
        return Err(DidaError::Api {
            status,
            body: "empty response body".to_string(),
        });
    }
    serde_json::from_str(&text).map_err(DidaError::Json)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{
        body_string_contains, header, header_regex, method, path, query_param,
    };
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn client(server: &MockServer) -> DidaClient {
        DidaClient::with_base_urls("tok", server.uri(), server.uri())
    }

    #[tokio::test]
    async fn get_json_sends_bearer_and_parses_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/thing"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "1"})))
            .mount(&server)
            .await;

        let value: Value = client(&server)
            .get_json("/open/v1/thing")
            .await
            .expect("get");
        assert_eq!(value["id"], "1");
    }

    #[tokio::test]
    async fn get_json_with_query_encodes_parameters() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project"))
            .and(query_param("offset", "10"))
            .and(query_param("limit", "5"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": "p"}])))
            .mount(&server)
            .await;

        let query = [("offset", "10"), ("limit", "5")];
        let value: Value = client(&server)
            .get_json_with_query("/open/v1/project", &query)
            .await
            .expect("get");
        assert_eq!(value[0]["id"], "p");
    }

    #[tokio::test]
    async fn post_json_sends_json_body_and_parses_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task"))
            .and(header("content-type", "application/json"))
            .and(body_string_contains("\"title\":\"hello\""))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "t1"})))
            .mount(&server)
            .await;

        let value: Value = client(&server)
            .post_json("/open/v1/task", &json!({"title": "hello"}))
            .await
            .expect("post");
        assert_eq!(value["id"], "t1");
    }

    #[tokio::test]
    async fn post_empty_body_json_sends_no_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/preference"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"timeZone": "UTC"})))
            .mount(&server)
            .await;

        let value: Value = client(&server)
            .post_empty_body_json("/open/v1/preference")
            .await
            .expect("post");
        assert_eq!(value["timeZone"], "UTC");
    }

    #[tokio::test]
    async fn post_empty_accepts_created_and_no_content() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/created"))
            .respond_with(ResponseTemplate::new(201))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open/v1/nocontent"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        client(&server)
            .post_empty("/open/v1/created")
            .await
            .expect("201");
        client(&server)
            .post_empty("/open/v1/nocontent")
            .await
            .expect("204");
    }

    #[tokio::test]
    async fn delete_helpers_cover_empty_and_json_responses() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/task/t1"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/tag/t1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "tag"})))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/focus/f1"))
            .and(query_param("type", "0"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "f1"})))
            .mount(&server)
            .await;

        client(&server)
            .delete_empty("/open/v1/task/t1")
            .await
            .expect("delete empty");
        let value: Value = client(&server)
            .delete_json("/open/v1/tag/t1")
            .await
            .expect("delete json");
        assert_eq!(value["id"], "tag");
        let value: Value = client(&server)
            .delete_json_with_query("/open/v1/focus/f1", &[("type", "0")])
            .await
            .expect("delete query");
        assert_eq!(value["id"], "f1");
    }

    #[tokio::test]
    async fn error_statuses_map_to_typed_variants() {
        let server = MockServer::start().await;
        for (route, status) in [
            ("/unauthorized", 401),
            ("/forbidden", 403),
            ("/missing", 404),
            ("/failure", 500),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(status).set_body_string("boom"))
                .mount(&server)
                .await;
        }

        let client = client(&server);
        assert!(matches!(
            client.get_json::<Value>("/unauthorized").await,
            Err(DidaError::Unauthorized)
        ));
        assert!(matches!(
            client.get_json::<Value>("/forbidden").await,
            Err(DidaError::Forbidden)
        ));
        assert!(matches!(
            client.get_json::<Value>("/missing").await,
            Err(DidaError::NotFound)
        ));
        match client.get_json::<Value>("/failure").await {
            Err(DidaError::Api { status, body }) => {
                assert_eq!(status, 500);
                assert_eq!(body, "boom");
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[tokio::test]
    async fn post_raw_json_returns_raw_value_and_null_for_empty_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/course/archived"))
            .and(body_string_contains("timetableIds"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open/v1/course/empty"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let client = client(&server);
        let value = client
            .post_raw_json("/open/v1/course/archived", &json!({"timetableIds": ["a"]}))
            .await
            .expect("post raw");
        assert_eq!(value["ok"], true);

        let value = client
            .post_raw_json("/open/v1/course/empty", &json!({}))
            .await
            .expect("empty post");
        assert_eq!(value, Value::Null);
    }

    #[test]
    fn base_urls_are_normalized() {
        let client =
            DidaClient::with_base_urls("tok", "https://example.test/", "https://oauth.test/");
        assert_eq!(client.api_base_url(), "https://example.test");
        assert_eq!(client.oauth_base_url(), "https://oauth.test");
    }

    #[test]
    fn blank_base_urls_fall_back_to_their_own_defaults() {
        let client = DidaClient::with_base_urls("tok", "  ", "");
        assert_eq!(client.api_base_url(), DEFAULT_API_BASE_URL);
        assert_eq!(client.oauth_base_url(), DEFAULT_OAUTH_BASE_URL);
    }

    #[tokio::test]
    async fn web_session_client_sends_cookie_and_browser_headers() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/course/timetable"))
            .and(header("cookie", "t=web-cookie"))
            .and(header_regex(
                "user-agent",
                r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
            ))
            .and(header("accept", "application/json"))
            .and(header("origin", DEFAULT_WEB_ORIGIN))
            .and(header("referer", DEFAULT_WEB_REFERER))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;

        let client = WebSessionClient::with_base_url("  t=web-cookie  ", server.uri());
        assert_eq!(client.api_base_url(), server.uri());
        let value: Value = client
            .get_json("/api/v1/course/timetable")
            .await
            .expect("get");
        assert_eq!(value, json!([]));
    }

    #[tokio::test]
    async fn web_session_client_posts_raw_json() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/course/archived"))
            .and(header("cookie", "t=web-cookie"))
            .and(body_string_contains("timetableIds"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
            .mount(&server)
            .await;

        let client = WebSessionClient::with_base_url("web-cookie", server.uri());
        let value = client
            .post_raw_json("/api/v1/course/archived", &json!({"timetableIds": ["a"]}))
            .await
            .expect("post");
        assert_eq!(value["ok"], true);
    }
}

use thiserror::Error;

/// Errors produced by the Dida365 API client.
#[derive(Debug, Error)]
pub enum DidaError {
    /// The underlying HTTP request failed before a response was received.
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// The server returned a non-success status that has no dedicated variant.
    #[error("API error (status {status}): {body}")]
    Api { status: u16, body: String },

    /// The access token is missing, invalid, or expired.
    #[error("unauthorized: the access token is missing, invalid, or expired")]
    Unauthorized,

    /// The access token lacks permission for the requested resource.
    #[error("forbidden: the access token lacks permission for this resource")]
    Forbidden,

    /// The requested resource does not exist.
    #[error("not found")]
    NotFound,

    /// No access token could be resolved from any source.
    #[error("missing access token: pass --token, set DIDA365_TOKEN, or run `dida365 auth login`")]
    MissingToken,

    /// No web session cookie could be resolved from any source.
    #[error(
        "missing web session cookie: run `dida365 auth web-login`, pass --cookie, set DIDA_COOKIE, or write ~/.config/dida365/cookie"
    )]
    MissingCookie,

    /// A caller supplied a value the client cannot use.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// JSON serialization or deserialization failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// A URL could not be parsed or built.
    #[error("URL error: {0}")]
    Url(#[from] url::ParseError),

    /// The configuration file is invalid or could not be processed.
    #[error("configuration error: {0}")]
    Config(String),

    /// A local file operation failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

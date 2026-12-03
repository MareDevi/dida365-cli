//! Async Rust client for the Dida365 OpenAPI v1.

pub mod auth;
pub mod client;
pub mod config;
pub mod endpoints;
pub mod error;
pub mod models;

#[cfg(test)]
mod test_util;

pub use auth::{
    OAuthAuthorizeParams, OAuthTokenResponse, WebSignonResponse, build_authorize_url,
    resolve_cookie, resolve_token,
};
pub use client::{
    DEFAULT_API_BASE_URL, DEFAULT_BROWSER_UA, DEFAULT_OAUTH_BASE_URL, DEFAULT_SIGNIN_REFERER,
    DEFAULT_WEB_ORIGIN, DEFAULT_WEB_REFERER, DEFAULT_X_DEVICE, DidaClient, WebSessionClient,
};
pub use config::{AppConfig, OAuthConfig, ProfileConfig};
pub use error::DidaError;

//! User preference endpoint.

use crate::client::DidaClient;
use crate::error::DidaError;
use crate::models::UserPreference;

/// Fetch the authenticated user's preferences.
///
/// `POST /open/v1/preference` takes no request body.
pub async fn get_preferences(client: &DidaClient) -> Result<UserPreference, DidaError> {
    client.post_empty_body_json("/open/v1/preference").await
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    #[tokio::test]
    async fn returns_preferences() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/preference"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"timeZone": "Europe/Berlin"})),
            )
            .mount(&server)
            .await;

        let client = DidaClient::with_base_urls("tok", server.uri(), server.uri());
        let preference = get_preferences(&client).await.expect("preferences");
        assert_eq!(preference.time_zone.as_deref(), Some("Europe/Berlin"));
    }

    #[tokio::test]
    async fn maps_unauthorized_and_forbidden() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/preference"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let client = DidaClient::with_base_urls("tok", server.uri(), server.uri());
        assert!(matches!(
            get_preferences(&client).await,
            Err(DidaError::Unauthorized)
        ));
        server.reset().await;

        Mock::given(method("POST"))
            .and(path("/open/v1/preference"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;
        assert!(matches!(
            get_preferences(&client).await,
            Err(DidaError::Forbidden)
        ));
    }
}

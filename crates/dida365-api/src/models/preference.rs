//! User preference models.

use serde::{Deserialize, Serialize};

/// Response of `POST /open/v1/preference`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPreference {
    /// IANA time zone configured on the Dida365 account.
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn deserializes_camel_case_time_zone() {
        let preference: UserPreference =
            serde_json::from_value(json!({"timeZone": "Asia/Shanghai"})).expect("deserialize");
        assert_eq!(preference.time_zone.as_deref(), Some("Asia/Shanghai"));
    }

    #[test]
    fn tolerates_missing_time_zone() {
        let preference: UserPreference = serde_json::from_value(json!({})).expect("deserialize");
        assert_eq!(preference, UserPreference::default());
        let serialized = serde_json::to_value(&preference).expect("serialize");
        assert_eq!(serialized, json!({}));
    }
}

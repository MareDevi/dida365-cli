//! Focus, countdown, and habit endpoints.

use serde::Serialize;

use crate::client::DidaClient;
use crate::error::DidaError;
use crate::models::common::FocusType;
use crate::models::life::{
    CreateFocusRequest, CreateHabitRequest, FocusListQuery, HabitCheckinsQuery, OpenCountdown,
    OpenFocus, OpenHabit, OpenHabitCheckin, OpenHabitSection, UpdateHabitRequest,
    UpsertHabitCheckinRequest,
};

/// Maximum accepted focus note length.
const MAX_FOCUS_NOTE_CHARS: usize = 5000;
/// Maximum accepted habit name length.
const MAX_HABIT_NAME_CHARS: usize = 1000;

#[derive(Debug, Serialize)]
struct FocusTypeQuery {
    #[serde(rename = "type")]
    focus_type: FocusType,
}

fn validate_id(field: &str, value: &str) -> Result<(), DidaError> {
    if value.trim().is_empty() {
        return Err(DidaError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    Ok(())
}

fn validate_max_chars(field: &str, value: &str, max: usize) -> Result<(), DidaError> {
    let length = value.chars().count();
    if length > max {
        return Err(DidaError::InvalidInput(format!(
            "{field} must be at most {max} characters, got {length}"
        )));
    }
    Ok(())
}

/// Fetch one focus session.
///
/// `GET /open/v1/focus/{focusId}?type={0|1}`
pub async fn get_focus(
    client: &DidaClient,
    focus_id: &str,
    focus_type: FocusType,
) -> Result<OpenFocus, DidaError> {
    validate_id("focusId", focus_id)?;
    client
        .get_json_with_query(
            &format!("/open/v1/focus/{focus_id}"),
            &FocusTypeQuery { focus_type },
        )
        .await
}

/// List focus sessions in a time range.
///
/// `GET /open/v1/focus?from=...&to=...&type={0|1}`
pub async fn list_focuses(
    client: &DidaClient,
    query: &FocusListQuery,
) -> Result<Vec<OpenFocus>, DidaError> {
    client.get_json_with_query("/open/v1/focus", query).await
}

/// Create a focus session.
///
/// `POST /open/v1/focus`
pub async fn create_focus(
    client: &DidaClient,
    request: &CreateFocusRequest,
) -> Result<OpenFocus, DidaError> {
    if let Some(note) = &request.note {
        validate_max_chars("note", note, MAX_FOCUS_NOTE_CHARS)?;
    }
    client.post_json("/open/v1/focus", request).await
}

/// Delete a focus session.
///
/// `DELETE /open/v1/focus/{focusId}?type={0|1}`
pub async fn delete_focus(
    client: &DidaClient,
    focus_id: &str,
    focus_type: FocusType,
) -> Result<OpenFocus, DidaError> {
    validate_id("focusId", focus_id)?;
    client
        .delete_json_with_query(
            &format!("/open/v1/focus/{focus_id}"),
            &FocusTypeQuery { focus_type },
        )
        .await
}

/// List all countdowns.
///
/// `GET /open/v1/countdown`
pub async fn list_countdowns(client: &DidaClient) -> Result<Vec<OpenCountdown>, DidaError> {
    client.get_json("/open/v1/countdown").await
}

/// Fetch one habit.
///
/// `GET /open/v1/habit/{habitId}`
pub async fn get_habit(client: &DidaClient, habit_id: &str) -> Result<OpenHabit, DidaError> {
    validate_id("habitId", habit_id)?;
    client.get_json(&format!("/open/v1/habit/{habit_id}")).await
}

/// List the current user's habit sections.
///
/// `GET /open/v1/habit/sections`
pub async fn list_habit_sections(client: &DidaClient) -> Result<Vec<OpenHabitSection>, DidaError> {
    client.get_json("/open/v1/habit/sections").await
}

/// List all habits.
///
/// `GET /open/v1/habit`
pub async fn list_habits(client: &DidaClient) -> Result<Vec<OpenHabit>, DidaError> {
    client.get_json("/open/v1/habit").await
}

/// Create a habit.
///
/// `POST /open/v1/habit`
pub async fn create_habit(
    client: &DidaClient,
    request: &CreateHabitRequest,
) -> Result<OpenHabit, DidaError> {
    if request.name.trim().is_empty() {
        return Err(DidaError::InvalidInput(
            "name must not be empty".to_string(),
        ));
    }
    validate_max_chars("name", &request.name, MAX_HABIT_NAME_CHARS)?;
    client.post_json("/open/v1/habit", request).await
}

/// Update a habit.
///
/// `POST /open/v1/habit/{habitId}`
pub async fn update_habit(
    client: &DidaClient,
    habit_id: &str,
    request: &UpdateHabitRequest,
) -> Result<OpenHabit, DidaError> {
    validate_id("habitId", habit_id)?;
    if let Some(name) = &request.name {
        validate_max_chars("name", name, MAX_HABIT_NAME_CHARS)?;
    }
    client
        .post_json(&format!("/open/v1/habit/{habit_id}"), request)
        .await
}

/// Create or update a habit check-in.
///
/// `POST /open/v1/habit/{habitId}/checkin`
pub async fn upsert_habit_checkin(
    client: &DidaClient,
    habit_id: &str,
    request: &UpsertHabitCheckinRequest,
) -> Result<OpenHabitCheckin, DidaError> {
    validate_id("habitId", habit_id)?;
    client
        .post_json(&format!("/open/v1/habit/{habit_id}/checkin"), request)
        .await
}

/// List habit check-ins for a set of habits and a date range.
///
/// `GET /open/v1/habit/checkins?habitIds=id1,id2&from=YYYYMMDD&to=YYYYMMDD`
pub async fn list_habit_checkins(
    client: &DidaClient,
    query: &HabitCheckinsQuery,
) -> Result<Vec<OpenHabitCheckin>, DidaError> {
    if query.habit_ids.is_empty() {
        return Err(DidaError::InvalidInput(
            "habitIds must not be empty".to_string(),
        ));
    }
    if query.from > query.to {
        return Err(DidaError::InvalidInput(format!(
            "from ({}) must not be after to ({})",
            query.from, query.to
        )));
    }
    client
        .get_json_with_query("/open/v1/habit/checkins", query)
        .await
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn client(server: &MockServer) -> DidaClient {
        DidaClient::with_base_urls("tok", server.uri(), server.uri())
    }

    #[tokio::test]
    async fn get_focus_sends_type_query_and_bearer() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/focus/focus-1"))
            .and(query_param("type", "0"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "focus-1",
                "type": 0,
                "taskId": "task-1",
                "note": "Deep work",
                "startTime": "2026-04-07T09:00:00+0800",
                "endTime": "2026-04-07T09:25:00+0800",
                "duration": 1500
            })))
            .mount(&server)
            .await;

        let focus = get_focus(&client(&server), "focus-1", FocusType::Pomodoro)
            .await
            .expect("focus");
        assert_eq!(focus.id, "focus-1");
        assert_eq!(focus.focus_type, Some(FocusType::Pomodoro));
        assert_eq!(focus.task_id.as_deref(), Some("task-1"));
        assert_eq!(focus.duration, Some(1500));
    }

    #[tokio::test]
    async fn list_focuses_sends_range_and_type_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/focus"))
            .and(query_param("from", "2026-04-01T00:00:00+0800"))
            .and(query_param("to", "2026-04-02T00:00:00+0800"))
            .and(query_param("type", "1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "id": "focus-1",
                    "type": 1,
                    "note": "Timing",
                    "startTime": "2026-04-01T09:00:00+0800",
                    "endTime": "2026-04-01T10:30:00+0800",
                    "duration": 5400
                }
            ])))
            .mount(&server)
            .await;

        let query = FocusListQuery {
            from: "2026-04-01T00:00:00+0800".to_string(),
            to: "2026-04-02T00:00:00+0800".to_string(),
            focus_type: FocusType::Timing,
        };
        let focuses = list_focuses(&client(&server), &query)
            .await
            .expect("focuses");
        assert_eq!(focuses.len(), 1);
        assert_eq!(focuses[0].focus_type, Some(FocusType::Timing));
        assert_eq!(focuses[0].duration, Some(5400));
    }

    #[tokio::test]
    async fn create_focus_posts_json_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/focus"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "type": 0,
                "taskId": "task-1",
                "startTime": "2026-04-07T09:00:00+0800",
                "endTime": "2026-04-07T09:25:00+0800",
                "duration": 1500
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "focus-1",
                "type": 0,
                "taskId": "task-1",
                "duration": 1500
            })))
            .mount(&server)
            .await;

        let request = CreateFocusRequest {
            focus_type: FocusType::Pomodoro,
            task_id: Some("task-1".to_string()),
            note: None,
            start_time: Some("2026-04-07T09:00:00+0800".to_string()),
            end_time: Some("2026-04-07T09:25:00+0800".to_string()),
            pause_duration: None,
            duration: Some(1500),
            relation_type: Vec::new(),
        };
        let focus = create_focus(&client(&server), &request)
            .await
            .expect("created");
        assert_eq!(focus.id, "focus-1");
        assert_eq!(focus.duration, Some(1500));
    }

    #[tokio::test]
    async fn delete_focus_sends_type_query() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/focus/focus-1"))
            .and(query_param("type", "1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "focus-1",
                "type": 1
            })))
            .mount(&server)
            .await;

        let focus = delete_focus(&client(&server), "focus-1", FocusType::Timing)
            .await
            .expect("deleted");
        assert_eq!(focus.id, "focus-1");
        assert_eq!(focus.focus_type, Some(FocusType::Timing));
    }

    #[tokio::test]
    async fn list_countdowns_returns_all_fields() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/countdown"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "id": "countdown-1",
                    "type": 0,
                    "name": "Birthday",
                    "date": 20260407,
                    "color": "#4D8CF5",
                    "reminders": [],
                    "sortOrder": 0,
                    "showRemark": true
                }
            ])))
            .mount(&server)
            .await;

        let countdowns = list_countdowns(&client(&server)).await.expect("countdowns");
        assert_eq!(countdowns.len(), 1);
        assert_eq!(countdowns[0].name.as_deref(), Some("Birthday"));
        assert_eq!(countdowns[0].date, Some(20260407));
        assert_eq!(countdowns[0].show_remark, Some(true));
    }

    #[tokio::test]
    async fn get_habit_fetches_by_id() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/habit/habit-1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "habit-1",
                "name": "Read",
                "type": "Boolean",
                "goal": 1.0,
                "repeatRule": "RRULE:FREQ=DAILY;INTERVAL=1",
                "status": 0
            })))
            .mount(&server)
            .await;

        let habit = get_habit(&client(&server), "habit-1").await.expect("habit");
        assert_eq!(habit.name, "Read");
        assert_eq!(habit.habit_type.as_deref(), Some("Boolean"));
        assert_eq!(habit.goal, Some(1.0));
    }

    #[tokio::test]
    async fn list_habit_sections_fetches_sections() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/habit/sections"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "id": "section-1",
                    "name": "Health",
                    "sortOrder": 1,
                    "etag": "section-etag"
                }
            ])))
            .mount(&server)
            .await;

        let sections = list_habit_sections(&client(&server))
            .await
            .expect("sections");
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].name, "Health");
        assert_eq!(sections[0].sort_order, Some(1));
    }

    #[tokio::test]
    async fn list_habits_fetches_all_habits() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/habit"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": "habit-1", "name": "Read", "status": 0},
                {"id": "habit-2", "name": "Exercise", "status": 0}
            ])))
            .mount(&server)
            .await;

        let habits = list_habits(&client(&server)).await.expect("habits");
        assert_eq!(habits.len(), 2);
        assert_eq!(habits[1].name, "Exercise");
    }

    #[tokio::test]
    async fn create_habit_posts_creation_fields() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/habit"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "name": "Read",
                "iconRes": "habit_reading",
                "color": "#4D8CF5",
                "type": "Boolean",
                "goal": 1.0,
                "step": 1.0,
                "unit": "Count",
                "repeatRule": "RRULE:FREQ=DAILY;INTERVAL=1",
                "recordEnable": false
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "habit-1",
                "name": "Read"
            })))
            .mount(&server)
            .await;

        let request = CreateHabitRequest {
            name: "Read".to_string(),
            icon_res: Some("habit_reading".to_string()),
            color: Some("#4D8CF5".to_string()),
            habit_type: Some("Boolean".to_string()),
            goal: Some(1.0),
            step: Some(1.0),
            unit: Some("Count".to_string()),
            repeat_rule: Some("RRULE:FREQ=DAILY;INTERVAL=1".to_string()),
            record_enable: Some(false),
            ..CreateHabitRequest::default()
        };
        let habit = create_habit(&client(&server), &request)
            .await
            .expect("created");
        assert_eq!(habit.id, "habit-1");
        assert_eq!(habit.name, "Read");
    }

    #[tokio::test]
    async fn update_habit_posts_partial_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/habit/habit-1"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "name": "Read more",
                "goal": 2.0,
                "repeatRule": "RRULE:FREQ=DAILY;INTERVAL=1"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "habit-1",
                "name": "Read more",
                "goal": 2.0
            })))
            .mount(&server)
            .await;

        let request = UpdateHabitRequest {
            name: Some("Read more".to_string()),
            goal: Some(2.0),
            repeat_rule: Some("RRULE:FREQ=DAILY;INTERVAL=1".to_string()),
            ..UpdateHabitRequest::default()
        };
        let habit = update_habit(&client(&server), "habit-1", &request)
            .await
            .expect("updated");
        assert_eq!(habit.name, "Read more");
        assert_eq!(habit.goal, Some(2.0));
    }

    #[tokio::test]
    async fn upsert_habit_checkin_posts_stamp_and_value() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/habit/habit-1/checkin"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(
                json!({"stamp": 20260407, "value": 1.0, "goal": 1.0}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "habitId": "habit-1",
                "year": 2026,
                "checkins": [{"stamp": 20260407, "value": 1.0, "goal": 1.0}]
            })))
            .mount(&server)
            .await;

        let request = UpsertHabitCheckinRequest {
            stamp: 20260407,
            value: Some(1.0),
            goal: Some(1.0),
            ..UpsertHabitCheckinRequest::default()
        };
        let checkin = upsert_habit_checkin(&client(&server), "habit-1", &request)
            .await
            .expect("checkin");
        assert_eq!(checkin.habit_id, "habit-1");
        assert_eq!(checkin.year, Some(2026));
        assert_eq!(checkin.checkins[0].stamp, 20260407);
    }

    #[tokio::test]
    async fn list_habit_checkins_sends_comma_separated_ids_and_range() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/habit/checkins"))
            .and(query_param("habitIds", "habit-1,habit-2"))
            .and(query_param("from", "20260401"))
            .and(query_param("to", "20260407"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "habitId": "habit-1",
                    "year": 2026,
                    "checkins": [{"stamp": 20260407, "value": 1.0, "goal": 1.0}]
                }
            ])))
            .mount(&server)
            .await;

        let query = HabitCheckinsQuery {
            habit_ids: vec!["habit-1".to_string(), "habit-2".to_string()],
            from: 20260401,
            to: 20260407,
        };
        let checkins = list_habit_checkins(&client(&server), &query)
            .await
            .expect("checkins");
        assert_eq!(checkins.len(), 1);
        assert_eq!(checkins[0].habit_id, "habit-1");
        assert_eq!(checkins[0].checkins[0].value, Some(1.0));
    }

    #[tokio::test]
    async fn focus_note_length_is_validated_before_the_request() {
        let client = DidaClient::new("tok");
        let request = CreateFocusRequest {
            focus_type: FocusType::Pomodoro,
            task_id: None,
            note: Some("x".repeat(MAX_FOCUS_NOTE_CHARS + 1)),
            start_time: None,
            end_time: None,
            pause_duration: None,
            duration: None,
            relation_type: Vec::new(),
        };
        assert!(matches!(
            create_focus(&client, &request).await,
            Err(DidaError::InvalidInput(message)) if message.contains("5000")
        ));
    }

    #[tokio::test]
    async fn habit_name_is_validated_before_the_request() {
        let client = DidaClient::new("tok");
        let empty = CreateHabitRequest {
            name: "  ".to_string(),
            ..CreateHabitRequest::default()
        };
        assert!(matches!(
            create_habit(&client, &empty).await,
            Err(DidaError::InvalidInput(message)) if message.contains("name")
        ));

        let too_long = CreateHabitRequest {
            name: "x".repeat(MAX_HABIT_NAME_CHARS + 1),
            ..CreateHabitRequest::default()
        };
        assert!(matches!(
            create_habit(&client, &too_long).await,
            Err(DidaError::InvalidInput(message)) if message.contains("1000")
        ));

        let update = UpdateHabitRequest {
            name: Some("x".repeat(MAX_HABIT_NAME_CHARS + 1)),
            ..UpdateHabitRequest::default()
        };
        assert!(matches!(
            update_habit(&client, "habit-1", &update).await,
            Err(DidaError::InvalidInput(message)) if message.contains("1000")
        ));
    }

    #[tokio::test]
    async fn habit_checkin_query_is_validated() {
        let client = DidaClient::new("tok");
        let empty = HabitCheckinsQuery {
            habit_ids: Vec::new(),
            from: 20260401,
            to: 20260407,
        };
        assert!(matches!(
            list_habit_checkins(&client, &empty).await,
            Err(DidaError::InvalidInput(message)) if message.contains("habitIds")
        ));

        let reversed = HabitCheckinsQuery {
            habit_ids: vec!["habit-1".to_string()],
            from: 20260407,
            to: 20260401,
        };
        assert!(matches!(
            list_habit_checkins(&client, &reversed).await,
            Err(DidaError::InvalidInput(message)) if message.contains("from")
        ));
    }

    #[tokio::test]
    async fn not_found_maps_to_typed_error() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/habit/missing"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        assert!(matches!(
            get_habit(&client(&server), "missing").await,
            Err(DidaError::NotFound)
        ));
    }

    #[tokio::test]
    async fn blank_focus_ids_are_rejected_before_any_request() {
        let client = DidaClient::new("tok");
        assert!(matches!(
            get_focus(&client, "", FocusType::Pomodoro).await,
            Err(DidaError::InvalidInput(message)) if message.contains("focusId")
        ));
        assert!(matches!(
            delete_focus(&client, "   ", FocusType::Timing).await,
            Err(DidaError::InvalidInput(message)) if message.contains("focusId")
        ));
    }

    #[tokio::test]
    async fn blank_habit_ids_are_rejected_before_any_request() {
        let client = DidaClient::new("tok");
        assert!(matches!(
            get_habit(&client, "").await,
            Err(DidaError::InvalidInput(message)) if message.contains("habitId")
        ));
        assert!(matches!(
            update_habit(&client, " ", &UpdateHabitRequest::default()).await,
            Err(DidaError::InvalidInput(message)) if message.contains("habitId")
        ));
        assert!(matches!(
            upsert_habit_checkin(&client, "\t", &UpsertHabitCheckinRequest::default()).await,
            Err(DidaError::InvalidInput(message)) if message.contains("habitId")
        ));
    }
}

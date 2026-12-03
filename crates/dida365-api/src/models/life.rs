//! Focus, countdown, and habit models for the Dida365 OpenAPI.

use jiff::Zoned;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::error::DidaError;
use crate::models::common::FocusType;

/// Brief reference to a task covered by a focus session.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenPomodoroTaskBrief {
    /// Task identifier.
    #[serde(default)]
    pub task_id: Option<String>,
    /// Task title.
    #[serde(default)]
    pub title: Option<String>,
    /// Related habit identifier.
    #[serde(default)]
    pub habit_id: Option<String>,
    /// Timer identifier.
    #[serde(default)]
    pub timer_id: Option<String>,
    /// Timer name.
    #[serde(default)]
    pub timer_name: Option<String>,
    /// Focus start time for this task.
    #[serde(default)]
    pub start_time: Option<String>,
    /// Focus end time for this task.
    #[serde(default)]
    pub end_time: Option<String>,
}

/// A focus session returned by the OpenAPI.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFocus {
    /// Focus unique id.
    #[serde(default)]
    pub id: String,
    /// User id.
    #[serde(default)]
    pub user_id: Option<i64>,
    /// Focus type: pomodoro `0` or timing `1`.
    #[serde(rename = "type", default)]
    pub focus_type: Option<FocusType>,
    /// Task id.
    #[serde(default)]
    pub task_id: Option<String>,
    /// Focus note.
    #[serde(default)]
    pub note: Option<String>,
    /// Related task briefs.
    #[serde(default)]
    pub tasks: Vec<OpenPomodoroTaskBrief>,
    /// Pomodoro status.
    #[serde(default)]
    pub status: Option<i32>,
    /// Focus start time.
    #[serde(default)]
    pub start_time: Option<String>,
    /// Focus end time.
    #[serde(default)]
    pub end_time: Option<String>,
    /// Pause duration in seconds.
    #[serde(default)]
    pub pause_duration: Option<i32>,
    /// Adjusted time in seconds.
    #[serde(default)]
    pub adjust_time: Option<i64>,
    /// Whether the record was added.
    #[serde(default)]
    pub added: Option<bool>,
    /// Created time.
    #[serde(default)]
    pub created_time: Option<String>,
    /// Modified time.
    #[serde(default)]
    pub modified_time: Option<String>,
    /// Entity timestamp.
    #[serde(default)]
    pub etimestamp: Option<i64>,
    /// Entity tag.
    #[serde(default)]
    pub etag: Option<String>,
    /// Focus duration.
    #[serde(default)]
    pub duration: Option<i64>,
    /// Relation types.
    #[serde(default)]
    pub relation_type: Vec<i32>,
}

/// Request body of `POST /open/v1/focus`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFocusRequest {
    /// Focus type: pomodoro `0` or timing `1`.
    #[serde(rename = "type")]
    pub focus_type: FocusType,
    /// Task id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// Focus note, at most 5000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Focus start time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// Focus end time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// Pause duration in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_duration: Option<i32>,
    /// Focus duration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Relation types.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relation_type: Vec<i32>,
}

/// Query parameters of `GET /open/v1/focus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusListQuery {
    /// Range start in Dida datetime format.
    pub from: String,
    /// Range end in Dida datetime format.
    pub to: String,
    /// Focus type: pomodoro `0` or timing `1`.
    #[serde(rename = "type")]
    pub focus_type: FocusType,
}

/// A countdown returned by the OpenAPI.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenCountdown {
    /// Countdown identifier.
    #[serde(default)]
    pub id: String,
    /// Countdown type.
    #[serde(rename = "type", default)]
    pub countdown_type: Option<i32>,
    /// Icon resource.
    #[serde(default)]
    pub icon_res: Option<String>,
    /// Countdown color.
    #[serde(default)]
    pub color: Option<String>,
    /// Countdown name.
    #[serde(default)]
    pub name: Option<String>,
    /// Target date in `YYYYMMDD` format.
    #[serde(default)]
    pub date: Option<i32>,
    /// Whether to ignore the year.
    #[serde(default)]
    pub ignore_year: Option<bool>,
    /// Calendar display type.
    #[serde(default)]
    pub show_calendar_type: Option<i32>,
    /// Reminders.
    #[serde(default)]
    pub reminders: Vec<String>,
    /// Annoying alert setting.
    #[serde(default)]
    pub annoying_alert: Option<i32>,
    /// Recurrence rule.
    #[serde(default)]
    pub repeat_flag: Option<String>,
    /// Remark.
    #[serde(default)]
    pub remark: Option<String>,
    /// Countdown status.
    #[serde(default)]
    pub status: Option<i32>,
    /// Sort order.
    #[serde(default)]
    pub sort_order: Option<i64>,
    /// Style.
    #[serde(default)]
    pub style: Option<String>,
    /// Style colors.
    #[serde(default)]
    pub style_color: Vec<String>,
    /// Date display format.
    #[serde(default)]
    pub date_display_format: Option<String>,
    /// Timer mode.
    #[serde(default)]
    pub timer_mode: Option<i32>,
    /// Whether to show age.
    #[serde(default)]
    pub show_age: Option<bool>,
    /// Days option.
    #[serde(default)]
    pub days_option: Option<i32>,
    /// Whether to show the remark.
    #[serde(default)]
    pub show_remark: Option<bool>,
    /// Created time.
    #[serde(default)]
    pub created_time: Option<String>,
    /// Modified time.
    #[serde(default)]
    pub modified_time: Option<String>,
}

/// A habit returned by the OpenAPI.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenHabit {
    /// Habit unique id.
    #[serde(default)]
    pub id: String,
    /// Habit name.
    #[serde(default)]
    pub name: String,
    /// Icon resource.
    #[serde(default)]
    pub icon_res: Option<String>,
    /// Habit color.
    #[serde(default)]
    pub color: Option<String>,
    /// Sort order.
    #[serde(default)]
    pub sort_order: Option<i64>,
    /// Habit status.
    #[serde(default)]
    pub status: Option<i32>,
    /// Encouragement message.
    #[serde(default)]
    pub encouragement: Option<String>,
    /// Total check-ins.
    #[serde(default)]
    pub total_check_ins: Option<i32>,
    /// Created time.
    #[serde(default)]
    pub created_time: Option<String>,
    /// Modified time.
    #[serde(default)]
    pub modified_time: Option<String>,
    /// Archived time.
    #[serde(default)]
    pub archived_time: Option<String>,
    /// Habit type, for example `Boolean`.
    #[serde(rename = "type", default)]
    pub habit_type: Option<String>,
    /// Habit goal.
    #[serde(default)]
    pub goal: Option<f64>,
    /// Habit step.
    #[serde(default)]
    pub step: Option<f64>,
    /// Habit unit.
    #[serde(default)]
    pub unit: Option<String>,
    /// Habit etag.
    #[serde(default)]
    pub etag: Option<String>,
    /// Repeat rule.
    #[serde(default)]
    pub repeat_rule: Option<String>,
    /// Reminders.
    #[serde(default)]
    pub reminders: Vec<String>,
    /// Whether record is enabled.
    #[serde(default)]
    pub record_enable: Option<bool>,
    /// Habit section identifier.
    #[serde(default)]
    pub section_id: Option<String>,
    /// Target days.
    #[serde(default)]
    pub target_days: Option<i32>,
    /// Target start date in `YYYYMMDD` format.
    #[serde(default)]
    pub target_start_date: Option<i32>,
    /// Completed cycles.
    #[serde(default)]
    pub completed_cycles: Option<i32>,
    /// Excluded dates.
    #[serde(default)]
    pub ex_dates: Vec<String>,
    /// Habit style.
    #[serde(default)]
    pub style: Option<i32>,
}

/// A habit section returned by the OpenAPI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenHabitSection {
    /// Section identifier.
    #[serde(default)]
    pub id: String,
    /// Section name.
    #[serde(default)]
    pub name: String,
    /// Sort order.
    #[serde(default)]
    pub sort_order: Option<i64>,
    /// Created time.
    #[serde(default)]
    pub created_time: Option<String>,
    /// Modified time.
    #[serde(default)]
    pub modified_time: Option<String>,
    /// Section etag.
    #[serde(default)]
    pub etag: Option<String>,
}

/// One check-in entry inside a habit check-in document.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenHabitCheckinData {
    /// Check-in id.
    #[serde(default)]
    pub id: Option<String>,
    /// Date stamp in `YYYYMMDD` format.
    #[serde(default)]
    pub stamp: i32,
    /// Check-in time.
    #[serde(default)]
    pub time: Option<String>,
    /// Operation time.
    #[serde(default)]
    pub op_time: Option<String>,
    /// Check-in value.
    #[serde(default)]
    pub value: Option<f64>,
    /// Check-in goal.
    #[serde(default)]
    pub goal: Option<f64>,
    /// Check-in status.
    #[serde(default)]
    pub status: Option<i32>,
}

/// A habit check-in document returned by the OpenAPI.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenHabitCheckin {
    /// Check-in document id.
    #[serde(default)]
    pub id: Option<String>,
    /// Habit id.
    #[serde(default)]
    pub habit_id: String,
    /// Created time.
    #[serde(default)]
    pub created_time: Option<String>,
    /// Modified time.
    #[serde(default)]
    pub modified_time: Option<String>,
    /// Check-in etag.
    #[serde(default)]
    pub etag: Option<String>,
    /// Year.
    #[serde(default)]
    pub year: Option<i32>,
    /// Check-in entries.
    #[serde(default)]
    pub checkins: Vec<OpenHabitCheckinData>,
}

/// Request body of `POST /open/v1/habit`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHabitRequest {
    /// Habit name, at most 1000 characters.
    pub name: String,
    /// Icon resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_res: Option<String>,
    /// Habit color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Sort order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Habit status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
    /// Encouragement message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encouragement: Option<String>,
    /// Habit type.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub habit_type: Option<String>,
    /// Habit goal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<f64>,
    /// Habit step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    /// Habit unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Repeat rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_rule: Option<String>,
    /// Reminders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reminders: Vec<String>,
    /// Whether record is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_enable: Option<bool>,
    /// Habit section identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    /// Target days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_days: Option<i32>,
    /// Target start date in `YYYYMMDD` format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_start_date: Option<i32>,
    /// Completed cycles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_cycles: Option<i32>,
    /// Excluded dates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ex_dates: Vec<String>,
    /// Habit style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<i32>,
}

/// Request body of `POST /open/v1/habit/{habitId}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateHabitRequest {
    /// Habit name, at most 1000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Icon resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_res: Option<String>,
    /// Habit color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Sort order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Habit status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
    /// Encouragement message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encouragement: Option<String>,
    /// Habit type.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub habit_type: Option<String>,
    /// Habit goal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<f64>,
    /// Habit step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    /// Habit unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Repeat rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_rule: Option<String>,
    /// Reminders, when provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminders: Option<Vec<String>>,
    /// Whether record is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_enable: Option<bool>,
    /// Habit section identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    /// Target days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_days: Option<i32>,
    /// Target start date in `YYYYMMDD` format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_start_date: Option<i32>,
    /// Completed cycles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_cycles: Option<i32>,
    /// Excluded dates, when provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ex_dates: Option<Vec<String>>,
    /// Habit style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<i32>,
}

/// Request body of `POST /open/v1/habit/{habitId}/checkin`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertHabitCheckinRequest {
    /// Date stamp in `YYYYMMDD` format.
    pub stamp: i32,
    /// Check-in time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// Operation time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub op_time: Option<String>,
    /// Check-in value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Check-in goal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<f64>,
    /// Check-in status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
}

/// Query parameters of `GET /open/v1/habit/checkins`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitCheckinsQuery {
    /// Habit identifiers, serialized as a comma-separated value.
    #[serde(with = "comma_separated")]
    pub habit_ids: Vec<String>,
    /// Start date stamp in `YYYYMMDD` format.
    pub from: i32,
    /// End date stamp in `YYYYMMDD` format.
    pub to: i32,
}

mod comma_separated {
    use serde::{Deserialize, Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(ids: &[String], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&ids.join(","))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<String>, D::Error> {
        let raw = String::deserialize(deserializer)?;
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        raw.split(',')
            .map(|id| {
                let id = id.trim();
                if id.is_empty() {
                    Err(de::Error::custom("empty habit id"))
                } else {
                    Ok(id.to_string())
                }
            })
            .collect()
    }
}

/// Parse a `YYYYMMDD` stamp into a civil date.
fn stamp_to_date(stamp: i32) -> Result<Date, DidaError> {
    if stamp <= 0 {
        return Err(DidaError::InvalidInput(format!(
            "invalid date stamp: {stamp}"
        )));
    }
    Date::strptime("%Y%m%d", stamp.to_string())
        .map_err(|error| DidaError::InvalidInput(format!("invalid date stamp {stamp}: {error}")))
}

/// Render a `YYYYMMDD` stamp as `YYYY-MM-DD`.
pub fn format_date_stamp(stamp: i32) -> Result<String, DidaError> {
    let date = stamp_to_date(stamp)?;
    Ok(date.strftime("%Y-%m-%d").to_string())
}

/// Days between today's local date and `stamp`; negative for past dates.
pub fn days_from_today(stamp: i32) -> Result<i64, DidaError> {
    let date = stamp_to_date(stamp)?;
    let today = Zoned::now().date();
    Ok(i64::from((date - today).get_days()))
}

#[cfg(test)]
mod tests {
    use jiff::ToSpan;
    use serde_json::json;

    use super::*;

    #[test]
    fn focus_models_use_wire_field_names() {
        let focus: OpenFocus = serde_json::from_value(json!({
            "id": "focus-1",
            "userId": 42,
            "type": 0,
            "taskId": "task-1",
            "note": "Deep work",
            "tasks": [{"taskId": "task-1", "title": "Ship"}],
            "status": 2,
            "startTime": "2026-04-07T09:00:00+0800",
            "endTime": "2026-04-07T09:25:00+0800",
            "pauseDuration": 0,
            "adjustTime": 5,
            "added": true,
            "createdTime": "2026-04-07T09:25:00+0800",
            "modifiedTime": "2026-04-07T09:25:00+0800",
            "etimestamp": 1712453100000_i64,
            "etag": "focus-etag",
            "duration": 1500,
            "relationType": [0]
        }))
        .expect("focus");
        assert_eq!(focus.id, "focus-1");
        assert_eq!(focus.user_id, Some(42));
        assert_eq!(focus.focus_type, Some(FocusType::Pomodoro));
        assert_eq!(focus.tasks[0].title.as_deref(), Some("Ship"));
        assert_eq!(focus.pause_duration, Some(0));
        assert_eq!(focus.duration, Some(1500));
        assert_eq!(focus.relation_type, vec![0]);

        let request = CreateFocusRequest {
            focus_type: FocusType::Timing,
            task_id: Some("task-1".into()),
            note: None,
            start_time: Some("2026-04-01T09:00:00+0800".into()),
            end_time: None,
            pause_duration: Some(30),
            duration: Some(5400),
            relation_type: Vec::new(),
        };
        assert_eq!(
            serde_json::to_value(&request).expect("serde"),
            json!({
                "type": 1,
                "taskId": "task-1",
                "startTime": "2026-04-01T09:00:00+0800",
                "pauseDuration": 30,
                "duration": 5400
            })
        );

        let query = FocusListQuery {
            from: "2026-04-01T00:00:00+0800".into(),
            to: "2026-04-02T00:00:00+0800".into(),
            focus_type: FocusType::Timing,
        };
        assert_eq!(query.from, "2026-04-01T00:00:00+0800");
        assert_eq!(query.focus_type.value(), 1);
    }

    #[test]
    fn countdown_deserializes_every_documented_field() {
        let countdown: OpenCountdown = serde_json::from_value(json!({
            "id": "countdown-1",
            "type": 0,
            "iconRes": "countdown_birthday",
            "color": "#4D8CF5",
            "name": "Birthday",
            "date": 20260407,
            "ignoreYear": false,
            "showCalendarType": 1,
            "reminders": ["-1D"],
            "annoyingAlert": 2,
            "repeatFlag": "RRULE:FREQ=YEARLY",
            "remark": "Party",
            "status": 0,
            "sortOrder": 10,
            "style": "card",
            "styleColor": ["#fff"],
            "dateDisplayFormat": "yyyy-MM-dd",
            "timerMode": 1,
            "showAge": true,
            "daysOption": 3,
            "showRemark": true,
            "createdTime": "2024-01-01T00:00:00+0000",
            "modifiedTime": "2024-01-08T00:00:00+0000"
        }))
        .expect("countdown");
        assert_eq!(countdown.id, "countdown-1");
        assert_eq!(countdown.countdown_type, Some(0));
        assert_eq!(countdown.date, Some(20260407));
        assert_eq!(countdown.reminders, vec!["-1D"]);
        assert_eq!(countdown.style_color, vec!["#fff"]);
        assert_eq!(countdown.show_remark, Some(true));

        let sparse: OpenCountdown = serde_json::from_value(json!({})).expect("sparse");
        assert_eq!(sparse, OpenCountdown::default());
    }

    #[test]
    fn habit_models_deserialize_and_serialize_wire_names() {
        let habit: OpenHabit = serde_json::from_value(json!({
            "id": "habit-1",
            "name": "Read",
            "iconRes": "habit_reading",
            "color": "#4D8CF5",
            "sortOrder": 12345,
            "status": 0,
            "encouragement": "Keep going",
            "totalCheckIns": 12,
            "createdTime": "2024-01-01T00:00:00+0000",
            "modifiedTime": "2024-01-08T00:00:00+0000",
            "archivedTime": "2024-01-09T00:00:00+0000",
            "type": "Boolean",
            "goal": 1.0,
            "step": 1.0,
            "unit": "Count",
            "etag": "habit-etag",
            "repeatRule": "RRULE:FREQ=DAILY;INTERVAL=1",
            "reminders": ["-30M"],
            "recordEnable": false,
            "sectionId": "section-1",
            "targetDays": 0,
            "targetStartDate": 20240101,
            "completedCycles": 12,
            "exDates": ["20240102"],
            "style": 0
        }))
        .expect("habit");
        assert_eq!(habit.name, "Read");
        assert_eq!(habit.habit_type.as_deref(), Some("Boolean"));
        assert_eq!(habit.total_check_ins, Some(12));
        assert_eq!(habit.reminders, vec!["-30M"]);
        assert_eq!(habit.ex_dates, vec!["20240102"]);

        let request = CreateHabitRequest {
            name: "Read".into(),
            record_enable: Some(false),
            reminders: vec!["-30M".into()],
            ..CreateHabitRequest::default()
        };
        assert_eq!(
            serde_json::to_value(&request).expect("serde"),
            json!({"name": "Read", "reminders": ["-30M"], "recordEnable": false})
        );

        let update = UpdateHabitRequest {
            name: Some("Read more".into()),
            goal: Some(2.0),
            ..UpdateHabitRequest::default()
        };
        assert_eq!(
            serde_json::to_value(&update).expect("serde"),
            json!({"name": "Read more", "goal": 2.0})
        );

        let section: OpenHabitSection = serde_json::from_value(json!({
            "id": "section-1",
            "name": "Health",
            "sortOrder": 1,
            "createdTime": "2026-07-01T00:00:00+0000",
            "modifiedTime": "2026-07-01T00:00:00+0000",
            "etag": "section-etag"
        }))
        .expect("section");
        assert_eq!(section.name, "Health");
        assert_eq!(section.etag.as_deref(), Some("section-etag"));
    }

    #[test]
    fn checkin_models_and_query_serialize_wire_names() {
        let checkin: OpenHabitCheckin = serde_json::from_value(json!({
            "id": "checkin-1",
            "habitId": "habit-1",
            "createdTime": "2026-04-07T08:00:00+0000",
            "modifiedTime": "2026-04-07T08:00:00+0000",
            "etag": "checkin-etag",
            "year": 2026,
            "checkins": [{
                "id": "entry-1",
                "stamp": 20260407,
                "time": "2026-04-07T08:00:00+0000",
                "opTime": "2026-04-07T08:00:00+0000",
                "value": 1.0,
                "goal": 2.0,
                "status": 0
            }]
        }))
        .expect("checkin");
        assert_eq!(checkin.habit_id, "habit-1");
        assert_eq!(checkin.checkins[0].stamp, 20260407);
        assert_eq!(
            checkin.checkins[0].op_time.as_deref(),
            Some("2026-04-07T08:00:00+0000")
        );

        let request = UpsertHabitCheckinRequest {
            stamp: 20260407,
            value: Some(1.0),
            ..UpsertHabitCheckinRequest::default()
        };
        assert_eq!(
            serde_json::to_value(&request).expect("serde"),
            json!({"stamp": 20260407, "value": 1.0})
        );

        let query = HabitCheckinsQuery {
            habit_ids: vec!["habit-1".into(), "habit-2".into()],
            from: 20260401,
            to: 20260407,
        };
        assert_eq!(
            serde_json::to_value(&query).expect("query"),
            json!({"habitIds": "habit-1,habit-2", "from": 20260401, "to": 20260407})
        );
        let decoded: HabitCheckinsQuery = serde_json::from_value(
            json!({"habitIds": "habit-1,habit-2", "from": 20260401, "to": 20260407}),
        )
        .expect("decode");
        assert_eq!(decoded, query);
        let empty: HabitCheckinsQuery =
            serde_json::from_value(json!({"habitIds": "", "from": 1, "to": 2})).expect("empty");
        assert!(empty.habit_ids.is_empty());
    }

    #[test]
    fn formats_date_stamps_and_relative_days() {
        assert_eq!(format_date_stamp(20260407).expect("format"), "2026-04-07");
        assert!(format_date_stamp(0).is_err());
        assert!(format_date_stamp(20261340).is_err());

        let today = Zoned::now().date();
        let today_stamp: i32 = today.strftime("%Y%m%d").to_string().parse().expect("stamp");
        assert_eq!(days_from_today(today_stamp).expect("today"), 0);

        let future = today
            .checked_add(3.days())
            .expect("future date")
            .strftime("%Y%m%d")
            .to_string()
            .parse()
            .expect("stamp");
        assert_eq!(days_from_today(future).expect("future"), 3);

        let past = today
            .checked_sub(2.days())
            .expect("past date")
            .strftime("%Y%m%d")
            .to_string()
            .parse()
            .expect("stamp");
        assert_eq!(days_from_today(past).expect("past"), -2);
    }
}

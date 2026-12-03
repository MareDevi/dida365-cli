//! Task, checklist, batch-move, filter, and task-comment models.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::common::{ChecklistStatus, Priority, RepeatFrom, TaskKind, TaskStatus};

/// A checklist item (subtask) belonging to a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChecklistItem {
    /// Subtask identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Subtask title.
    pub title: String,
    /// Completion status: normal `0`, completed `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ChecklistStatus>,
    /// Completion time in Dida datetime format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_time: Option<String>,
    /// Whether the subtask spans the whole day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_all_day: Option<bool>,
    /// Subtask sort order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Start time in Dida datetime format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Time zone of the start time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

/// Focus statistics recorded against a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpenFocusSummary {
    /// Number of completed pomodoros.
    pub pomo_count: i32,
    /// Estimated number of pomodoros.
    pub estimated_pomo: i32,
    /// Estimated focus duration in seconds.
    pub estimated_duration: i32,
    /// Completed focus duration in seconds.
    pub pomo_duration: i64,
    /// Stopwatch duration in seconds.
    pub stopwatch_duration: i64,
}

/// A Dida365 task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Task {
    /// Task identifier.
    pub id: String,
    /// Project identifier.
    pub project_id: String,
    /// Task title.
    pub title: String,
    /// Whether the task spans the whole day.
    pub is_all_day: bool,
    /// Completion time in Dida datetime format.
    pub completed_time: String,
    /// Task content.
    pub content: String,
    /// Description of the checklist.
    pub desc: String,
    /// Due time in Dida datetime format.
    pub due_date: String,
    /// Subtasks of the task.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<ChecklistItem>,
    /// Task priority.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    /// Reminder triggers such as `TRIGGER:PT0S`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reminders: Vec<String>,
    /// Task tags.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Recurrence rule in RRULE form.
    pub repeat_flag: String,
    /// Recurrence calculation mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_from: Option<RepeatFrom>,
    /// Sort order.
    pub sort_order: i64,
    /// Start time in Dida datetime format.
    pub start_date: String,
    /// Completion status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<TaskStatus>,
    /// Username of the assigned project member.
    pub assignee_username: String,
    /// Time zone of the task.
    pub time_zone: String,
    /// Task kind: `TEXT`, `NOTE`, or `CHECKLIST`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<TaskKind>,
    /// Parent task identifier; an empty string removes the relationship.
    pub parent_id: String,
    /// Entity tag.
    pub etag: String,
    /// Kanban column identifier.
    pub column_id: String,
    /// Focus summaries of the task.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub focus_summaries: Vec<OpenFocusSummary>,
}

/// Request body for creating a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CreateTaskRequest {
    /// Task title.
    pub title: String,
    /// Project identifier.
    pub project_id: String,
    /// Task content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Description of the checklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// Whether the task spans the whole day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_all_day: Option<bool>,
    /// Start time in Dida datetime format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Due time in Dida datetime format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// Time zone of the task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Reminder triggers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders: Option<Vec<String>>,
    /// Task tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Recurrence rule in RRULE form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_flag: Option<String>,
    /// Recurrence calculation mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_from: Option<RepeatFrom>,
    /// Task priority.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    /// Sort order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Subtasks to create with the task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ChecklistItem>>,
    /// Task kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<TaskKind>,
    /// Parent task identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
}

/// Request body for updating a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateTaskRequest {
    /// Task identifier.
    pub id: String,
    /// Project identifier.
    pub project_id: String,
    /// Task title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Task content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Description of the checklist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// Whether the task spans the whole day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_all_day: Option<bool>,
    /// Start time in Dida datetime format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Due time in Dida datetime format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// Time zone of the task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Reminder triggers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders: Option<Vec<String>>,
    /// Task tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Recurrence rule in RRULE form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_flag: Option<String>,
    /// Recurrence calculation mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat_from: Option<RepeatFrom>,
    /// Task priority.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    /// Sort order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    /// Replacement subtasks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ChecklistItem>>,
    /// Task kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<TaskKind>,
    /// Parent task identifier; an empty string removes the relationship.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
}

/// Request body for completing several tasks at once.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompleteTasksRequest {
    /// Project identifier; the inbox is used when omitted or empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Task identifiers to complete.
    pub task_ids: Vec<String>,
}

/// One task move operation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MoveTaskItem {
    /// Source project identifier.
    pub from_project_id: String,
    /// Destination project identifier.
    pub to_project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// Result of a single task move.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MoveTaskResult {
    /// Task identifier.
    pub id: String,
    /// New entity tag.
    pub etag: String,
}

/// Request body for batch task creation and updates.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchTasksRequest {
    /// Tasks to create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add: Option<Vec<CreateTaskRequest>>,
    /// Tasks to update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update: Option<Vec<UpdateTaskRequest>>,
}

/// Per-task outcome of a batch request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchTasksResponse {
    /// Map of task IDs to their new etags.
    pub id2etag: BTreeMap<String, String>,
    /// Map of task IDs to their error codes.
    pub id2error: BTreeMap<String, String>,
}

/// Request body for assigning a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignTaskRequest {
    /// Project containing the task.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
    /// Username of a project member.
    pub assignee_username: String,
}

/// Request body for unassigning a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnassignTaskRequest {
    /// Project containing the task.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// Request body for listing completed tasks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompletedTasksRequest {
    /// Project identifiers to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_ids: Option<Vec<String>>,
    /// Inclusive start of the completion range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Inclusive end of the completion range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

/// Request body for advanced task filtering.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilterTasksRequest {
    /// Project identifiers to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_ids: Option<Vec<String>>,
    /// Tasks with a start time at or after this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Tasks with a start time at or before this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Priority levels to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Vec<Priority>>,
    /// Tags every returned task must contain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<Vec<String>>,
    /// Task kinds to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Vec<TaskKind>>,
    /// Task statuses to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<TaskStatus>>,
}

/// Request body for listing undone tasks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UndoneTasksRequest {
    /// Project identifiers to search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_ids: Option<Vec<String>>,
    /// Restrict results to these task identifiers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_ids: Option<Vec<String>>,
    /// Required start of the date range.
    pub start_date: String,
    /// Required end of the date range.
    pub end_date: String,
}

/// Request body for searching tasks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchTasksRequest {
    /// Text to search for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// Project identifiers to search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_ids: Option<Vec<String>>,
    /// Tags to filter by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Task statuses to filter by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Vec<TaskStatus>>,
    /// Include tasks due on or after this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_from: Option<String>,
    /// Include tasks due on or before this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_to: Option<String>,
}

/// A task comment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpenComment {
    /// Comment identifier.
    pub id: String,
    /// Author user identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
    /// Comment text.
    pub title: String,
    /// Last modification time.
    pub modified_time: String,
    /// Creation time.
    pub created_time: String,
    /// Comment identifier this comment replies to.
    pub reply_comment_id: String,
    /// User identifier this comment replies to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_user_id: Option<i64>,
}

/// Request body for adding a task comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCommentRequest {
    /// Comment text.
    pub title: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn deserializes_sparse_task_with_defaults() {
        let task: Task = serde_json::from_value(json!({
            "id": "t1",
            "projectId": "p1",
            "title": "Sparse",
            "priority": 5,
            "status": 2,
            "kind": "CHECKLIST",
            "repeatFrom": "2",
            "items": [{"id": "i1", "title": "Item", "status": 1}]
        }))
        .expect("task");

        assert_eq!(task.id, "t1");
        assert_eq!(task.priority, Some(Priority::High));
        assert_eq!(task.status, Some(TaskStatus::Completed));
        assert_eq!(task.kind, Some(TaskKind::Checklist));
        assert_eq!(task.repeat_from, Some(RepeatFrom::Calendar));
        assert!(task.content.is_empty());
        assert_eq!(task.items[0].status, Some(ChecklistStatus::Completed));
        assert_eq!(task.items[0].is_all_day, None);
    }

    #[test]
    fn serializes_requests_in_camel_case_and_skips_none() {
        let request = CreateTaskRequest {
            title: "T".into(),
            project_id: "P".into(),
            due_date: Some("2026-04-07T09:00:00+0800".into()),
            items: Some(vec![ChecklistItem {
                title: "Sub".into(),
                ..Default::default()
            }]),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&request).expect("json"),
            json!({
                "title": "T",
                "projectId": "P",
                "dueDate": "2026-04-07T09:00:00+0800",
                "items": [{"title": "Sub"}]
            })
        );

        let update = UpdateTaskRequest {
            id: "t1".into(),
            project_id: "p1".into(),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&update).expect("json"),
            json!({"id": "t1", "projectId": "p1"})
        );
    }

    #[test]
    fn deserializes_batch_response_maps() {
        let response: BatchTasksResponse = serde_json::from_value(json!({
            "id2etag": {"a": "e1"},
            "id2error": {"b": "EXISTED"}
        }))
        .expect("batch");
        assert_eq!(response.id2etag.get("a").map(String::as_str), Some("e1"));
        assert_eq!(
            response.id2error.get("b").map(String::as_str),
            Some("EXISTED")
        );
    }

    #[test]
    fn deserializes_comment_with_optional_user_ids() {
        let comment: OpenComment = serde_json::from_value(json!({
            "id": "c1",
            "title": "Hi",
            "createdTime": "2026-04-07T09:00:00+0000",
            "modifiedTime": "2026-04-07T09:00:00+0000"
        }))
        .expect("comment");
        assert_eq!(comment.id, "c1");
        assert_eq!(comment.user_id, None);
        assert!(comment.reply_comment_id.is_empty());
    }
}

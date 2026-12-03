//! Task and task comment endpoints.

use crate::client::DidaClient;
use crate::error::DidaError;
use crate::models::common::parse_dida_datetime;
use crate::models::{
    AddCommentRequest, AssignTaskRequest, BatchTasksRequest, BatchTasksResponse,
    CompleteTasksRequest, CompletedTasksRequest, CreateTaskRequest, FilterTasksRequest,
    MoveTaskItem, MoveTaskResult, OpenComment, SearchTasksRequest, Task, UnassignTaskRequest,
    UndoneTasksRequest, UpdateTaskRequest,
};

/// Maximum number of tasks accepted by a single batch operation.
const MAX_BATCH_SIZE: usize = 50;
/// Maximum span of an undone-task query, in seconds.
const MAX_UNDONE_SPAN_SECONDS: i64 = 14 * 86_400;

/// Fetch a task by project and task ID.
///
/// `GET /open/v1/project/{projectId}/task/{taskId}`
pub async fn get_task(
    client: &DidaClient,
    project_id: &str,
    task_id: &str,
) -> Result<Task, DidaError> {
    client
        .get_json(&project_task_path(project_id, task_id)?)
        .await
}

/// Create a task.
///
/// `POST /open/v1/task`
pub async fn create_task(
    client: &DidaClient,
    request: &CreateTaskRequest,
) -> Result<Task, DidaError> {
    client.post_json("/open/v1/task", request).await
}

/// Update a task.
///
/// `POST /open/v1/task/{taskId}`
pub async fn update_task(
    client: &DidaClient,
    task_id: &str,
    request: &UpdateTaskRequest,
) -> Result<Task, DidaError> {
    let path = format!("/open/v1/task/{}", path_segment(task_id, "taskId")?);
    client.post_json(&path, request).await
}

/// Complete a single task.
///
/// `POST /open/v1/project/{projectId}/task/{taskId}/complete`
pub async fn complete_task(
    client: &DidaClient,
    project_id: &str,
    task_id: &str,
) -> Result<(), DidaError> {
    let path = format!("{}/complete", project_task_path(project_id, task_id)?);
    client.post_empty(&path).await
}

/// Complete up to 50 tasks in one project.
///
/// `POST /open/v1/task/completeTasks`
pub async fn complete_tasks(
    client: &DidaClient,
    request: &CompleteTasksRequest,
) -> Result<Vec<String>, DidaError> {
    if request.task_ids.is_empty() {
        return Err(DidaError::InvalidInput(
            "taskIds must contain at least one task identifier".to_string(),
        ));
    }
    if request.task_ids.len() > MAX_BATCH_SIZE {
        return Err(DidaError::InvalidInput(format!(
            "taskIds must contain at most {MAX_BATCH_SIZE} identifiers"
        )));
    }
    client
        .post_json("/open/v1/task/completeTasks", request)
        .await
}

/// Delete a task.
///
/// `DELETE /open/v1/project/{projectId}/task/{taskId}`
pub async fn delete_task(
    client: &DidaClient,
    project_id: &str,
    task_id: &str,
) -> Result<(), DidaError> {
    client
        .delete_empty(&project_task_path(project_id, task_id)?)
        .await
}

/// Move one or more tasks between projects.
///
/// `POST /open/v1/task/move`
pub async fn move_tasks(
    client: &DidaClient,
    items: &[MoveTaskItem],
) -> Result<Vec<MoveTaskResult>, DidaError> {
    if items.is_empty() {
        return Err(DidaError::InvalidInput(
            "at least one move operation is required".to_string(),
        ));
    }
    client.post_json("/open/v1/task/move", items).await
}

/// Create and update tasks in one request.
///
/// `POST /open/v1/task/batch`
pub async fn batch_tasks(
    client: &DidaClient,
    request: &BatchTasksRequest,
) -> Result<BatchTasksResponse, DidaError> {
    let add_count = request.add.as_ref().map_or(0, Vec::len);
    let update_count = request.update.as_ref().map_or(0, Vec::len);
    if add_count > MAX_BATCH_SIZE {
        return Err(DidaError::InvalidInput(format!(
            "add must contain at most {MAX_BATCH_SIZE} tasks"
        )));
    }
    if update_count > MAX_BATCH_SIZE {
        return Err(DidaError::InvalidInput(format!(
            "update must contain at most {MAX_BATCH_SIZE} tasks"
        )));
    }
    if add_count == 0 && update_count == 0 {
        return Err(DidaError::InvalidInput(
            "batch request must contain at least one add or update task".to_string(),
        ));
    }
    client.post_json("/open/v1/task/batch", request).await
}

/// Assign a task to a project member.
///
/// `POST /open/v1/task/assign`
pub async fn assign_task(
    client: &DidaClient,
    request: &AssignTaskRequest,
) -> Result<Task, DidaError> {
    client.post_json("/open/v1/task/assign", request).await
}

/// Remove a task's assignee.
///
/// `POST /open/v1/task/unassign`
pub async fn unassign_task(
    client: &DidaClient,
    request: &UnassignTaskRequest,
) -> Result<Task, DidaError> {
    client.post_json("/open/v1/task/unassign", request).await
}

/// List at most 200 tasks completed within a time range.
///
/// `POST /open/v1/task/completed`
pub async fn list_completed_tasks(
    client: &DidaClient,
    request: &CompletedTasksRequest,
) -> Result<Vec<Task>, DidaError> {
    client.post_json("/open/v1/task/completed", request).await
}

/// List at most 200 tasks matching advanced filters.
///
/// `POST /open/v1/task/filter`
pub async fn filter_tasks(
    client: &DidaClient,
    request: &FilterTasksRequest,
) -> Result<Vec<Task>, DidaError> {
    client.post_json("/open/v1/task/filter", request).await
}

/// List undone tasks within a date range of at most 14 days.
///
/// `POST /open/v1/task/undone`
pub async fn list_undone_tasks(
    client: &DidaClient,
    request: &UndoneTasksRequest,
) -> Result<Vec<Task>, DidaError> {
    if request.start_date.trim().is_empty() {
        return Err(DidaError::InvalidInput(
            "startDate must not be empty".to_string(),
        ));
    }
    if request.end_date.trim().is_empty() {
        return Err(DidaError::InvalidInput(
            "endDate must not be empty".to_string(),
        ));
    }
    let start = parse_dida_datetime(&request.start_date)?;
    let end = parse_dida_datetime(&request.end_date)?;
    if end.timestamp() < start.timestamp() {
        return Err(DidaError::InvalidInput(
            "endDate must not precede startDate".to_string(),
        ));
    }
    let span_seconds = end.timestamp().as_second() - start.timestamp().as_second();
    if span_seconds > MAX_UNDONE_SPAN_SECONDS {
        return Err(DidaError::InvalidInput(
            "the undone date range must span at most 14 days".to_string(),
        ));
    }
    client.post_json("/open/v1/task/undone", request).await
}

/// Search tasks by keywords and optional filters.
///
/// `POST /open/v1/task/search`
pub async fn search_tasks(
    client: &DidaClient,
    request: &SearchTasksRequest,
) -> Result<Vec<Task>, DidaError> {
    if let Some(keywords) = &request.keywords {
        if keywords.trim().is_empty() {
            return Err(DidaError::InvalidInput(
                "keywords must not be blank".to_string(),
            ));
        }
    }
    client.post_json("/open/v1/task/search", request).await
}

/// List the comments of a task.
///
/// `GET /open/v1/project/{projectId}/task/{taskId}/comments`
pub async fn get_task_comments(
    client: &DidaClient,
    project_id: &str,
    task_id: &str,
) -> Result<Vec<OpenComment>, DidaError> {
    let path = format!("{}/comments", project_task_path(project_id, task_id)?);
    client.get_json(&path).await
}

/// Add a comment to a task.
///
/// `POST /open/v1/project/{projectId}/task/{taskId}/comment`
pub async fn add_task_comment(
    client: &DidaClient,
    project_id: &str,
    task_id: &str,
    request: &AddCommentRequest,
) -> Result<OpenComment, DidaError> {
    let path = format!("{}/comment", project_task_path(project_id, task_id)?);
    client.post_json(&path, request).await
}

/// Delete a task comment.
///
/// `DELETE /open/v1/project/{projectId}/task/{taskId}/comment/{id}`
pub async fn delete_task_comment(
    client: &DidaClient,
    project_id: &str,
    task_id: &str,
    comment_id: &str,
) -> Result<(), DidaError> {
    let path = format!(
        "{}/comment/{}",
        project_task_path(project_id, task_id)?,
        path_segment(comment_id, "commentId")?
    );
    client.delete_empty(&path).await
}

fn project_task_path(project_id: &str, task_id: &str) -> Result<String, DidaError> {
    Ok(format!(
        "/open/v1/project/{}/task/{}",
        path_segment(project_id, "projectId")?,
        path_segment(task_id, "taskId")?
    ))
}

fn path_segment(value: &str, name: &str) -> Result<String, DidaError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(DidaError::InvalidInput(format!("{name} must not be empty")));
    }
    Ok(percent_encode(trimmed))
}

/// Percent-encode every byte outside the RFC 3986 unreserved set.
fn percent_encode(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(byte as char);
            }
            other => {
                encoded.push('%');
                encoded.push(HEX[usize::from(other >> 4)] as char);
                encoded.push(HEX[usize::from(other & 0x0f)] as char);
            }
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::models::{ChecklistItem, Priority, TaskKind, TaskStatus};

    fn client(server: &MockServer) -> DidaClient {
        DidaClient::with_base_urls("tok", server.uri(), server.uri())
    }

    fn task_payload() -> Value {
        json!({
            "id": "t1",
            "projectId": "p1",
            "title": "Task",
            "isAllDay": true,
            "completedTime": "2026-04-07T09:00:00+0800",
            "content": "Content",
            "desc": "Desc",
            "dueDate": "2026-04-08T09:00:00+0800",
            "items": [{
                "id": "i1",
                "title": "Item",
                "status": 1,
                "completedTime": "2026-04-07T09:00:00+0800",
                "isAllDay": false,
                "sortOrder": 1,
                "startDate": "2026-04-07T09:00:00+0800",
                "timeZone": "Asia/Shanghai"
            }],
            "priority": 5,
            "reminders": ["TRIGGER:PT0S"],
            "tags": ["work"],
            "repeatFlag": "RRULE:FREQ=DAILY;INTERVAL=1",
            "repeatFrom": "2",
            "sortOrder": -1099511627776i64,
            "startDate": "2026-04-07T09:00:00+0800",
            "status": 2,
            "assigneeUsername": "alice",
            "timeZone": "Asia/Shanghai",
            "kind": "CHECKLIST",
            "parentId": "parent",
            "etag": "etag1",
            "columnId": "col1",
            "focusSummaries": [{
                "pomoCount": 2,
                "estimatedPomo": 4,
                "estimatedDuration": 0,
                "pomoDuration": 3000,
                "stopwatchDuration": 0
            }]
        })
    }

    fn task_body() -> CreateTaskRequest {
        CreateTaskRequest {
            title: "New".into(),
            project_id: "p1".into(),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn get_task_sends_get_with_bearer_and_decodes_task() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1/task/t1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(task_payload()))
            .mount(&server)
            .await;

        let task = get_task(&client(&server), "p1", "t1").await.expect("task");
        assert_eq!(task.id, "t1");
        assert_eq!(task.title, "Task");
        assert_eq!(task.priority, Some(Priority::High));
        assert_eq!(task.status, Some(TaskStatus::Completed));
        assert_eq!(task.kind, Some(TaskKind::Checklist));
        assert_eq!(task.items.len(), 1);
        assert_eq!(task.items[0].title, "Item");
        assert_eq!(task.focus_summaries[0].pomo_duration, 3000);
        assert_eq!(task.sort_order, -1_099_511_627_776);
    }

    #[tokio::test]
    async fn get_task_percent_encodes_path_segments() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/a%20b/task/c%2Fd"))
            .respond_with(ResponseTemplate::new(200).set_body_json(task_payload()))
            .mount(&server)
            .await;

        let task = get_task(&client(&server), "a b", "c/d")
            .await
            .expect("encoded path");
        assert_eq!(task.id, "t1");
    }

    #[tokio::test]
    async fn create_task_posts_required_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task"))
            .and(header("authorization", "Bearer tok"))
            .and(header("content-type", "application/json"))
            .and(body_json(json!({"title": "New", "projectId": "p1"})))
            .respond_with(ResponseTemplate::new(200).set_body_json(task_payload()))
            .mount(&server)
            .await;

        let task = create_task(&client(&server), &task_body())
            .await
            .expect("created");
        assert_eq!(task.id, "t1");
    }

    #[tokio::test]
    async fn update_task_posts_to_task_path() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/t1"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(
                json!({"id": "t1", "projectId": "p1", "title": "Updated"}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(task_payload()))
            .mount(&server)
            .await;

        let request = UpdateTaskRequest {
            id: "t1".into(),
            project_id: "p1".into(),
            title: Some("Updated".into()),
            ..Default::default()
        };
        let task = update_task(&client(&server), "t1", &request)
            .await
            .expect("updated");
        assert_eq!(task.title, "Task");
    }

    #[tokio::test]
    async fn complete_task_posts_to_complete_path() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/p1/task/t1/complete"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        complete_task(&client(&server), "p1", "t1")
            .await
            .expect("completed");
    }

    #[tokio::test]
    async fn complete_tasks_posts_ids_and_returns_completed_ids() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/completeTasks"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"projectId": "p1", "taskIds": ["a", "b"]})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!(["a", "b"])))
            .mount(&server)
            .await;

        let request = CompleteTasksRequest {
            project_id: Some("p1".into()),
            task_ids: vec!["a".into(), "b".into()],
        };
        let completed = complete_tasks(&client(&server), &request)
            .await
            .expect("completed ids");
        assert_eq!(completed, vec!["a".to_string(), "b".to_string()]);
    }

    #[tokio::test]
    async fn delete_task_sends_delete_to_project_task_path() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/project/p1/task/t1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        delete_task(&client(&server), "p1", "t1")
            .await
            .expect("deleted");
    }

    #[tokio::test]
    async fn move_tasks_posts_array_and_returns_results() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/move"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!([{
                "fromProjectId": "p1",
                "toProjectId": "p2",
                "taskId": "t1"
            }])))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!([{"id": "t1", "etag": "e2"}])),
            )
            .mount(&server)
            .await;

        let items = [MoveTaskItem {
            from_project_id: "p1".into(),
            to_project_id: "p2".into(),
            task_id: "t1".into(),
        }];
        let results = move_tasks(&client(&server), &items).await.expect("moved");
        assert_eq!(results[0].id, "t1");
        assert_eq!(results[0].etag, "e2");
    }

    #[tokio::test]
    async fn batch_tasks_posts_add_and_update() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/batch"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "add": [{"title": "New", "projectId": "p1"}],
                "update": [{"id": "t1", "projectId": "p1"}]
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id2etag": {"t1": "e1"},
                "id2error": {"t2": "EXISTED"}
            })))
            .mount(&server)
            .await;

        let request = BatchTasksRequest {
            add: Some(vec![task_body()]),
            update: Some(vec![UpdateTaskRequest {
                id: "t1".into(),
                project_id: "p1".into(),
                ..Default::default()
            }]),
        };
        let response = batch_tasks(&client(&server), &request)
            .await
            .expect("batch");
        assert_eq!(response.id2etag.get("t1").map(String::as_str), Some("e1"));
        assert_eq!(
            response.id2error.get("t2").map(String::as_str),
            Some("EXISTED")
        );
    }

    #[tokio::test]
    async fn assign_task_posts_assignee_and_returns_task() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/assign"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "projectId": "p1",
                "taskId": "t1",
                "assigneeUsername": "alice"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(task_payload()))
            .mount(&server)
            .await;

        let request = AssignTaskRequest {
            project_id: "p1".into(),
            task_id: "t1".into(),
            assignee_username: "alice".into(),
        };
        let task = assign_task(&client(&server), &request)
            .await
            .expect("assigned");
        assert_eq!(task.assignee_username, "alice");
    }

    #[tokio::test]
    async fn unassign_task_posts_ids_and_returns_task() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/unassign"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"projectId": "p1", "taskId": "t1"})))
            .respond_with(ResponseTemplate::new(200).set_body_json(task_payload()))
            .mount(&server)
            .await;

        let request = UnassignTaskRequest {
            project_id: "p1".into(),
            task_id: "t1".into(),
        };
        let task = unassign_task(&client(&server), &request)
            .await
            .expect("unassigned");
        assert_eq!(task.id, "t1");
    }

    #[tokio::test]
    async fn list_completed_tasks_posts_range() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/completed"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "projectIds": ["p1"],
                "startDate": "2026-03-01T00:00:00+0800",
                "endDate": "2026-03-05T00:00:00+0800"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([task_payload()])))
            .mount(&server)
            .await;

        let request = CompletedTasksRequest {
            project_ids: Some(vec!["p1".into()]),
            start_date: Some("2026-03-01T00:00:00+0800".into()),
            end_date: Some("2026-03-05T00:00:00+0800".into()),
        };
        let tasks = list_completed_tasks(&client(&server), &request)
            .await
            .expect("completed");
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].id, "t1");
    }

    #[tokio::test]
    async fn filter_tasks_posts_typed_filters() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/filter"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "projectIds": ["p1"],
                "priority": [0, 5],
                "tag": ["urgent"],
                "kind": ["TEXT"],
                "status": [0]
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([task_payload()])))
            .mount(&server)
            .await;

        let request = FilterTasksRequest {
            project_ids: Some(vec!["p1".into()]),
            priority: Some(vec![Priority::None, Priority::High]),
            tag: Some(vec!["urgent".into()]),
            kind: Some(vec![TaskKind::Text]),
            status: Some(vec![TaskStatus::Normal]),
            ..Default::default()
        };
        let tasks = filter_tasks(&client(&server), &request)
            .await
            .expect("filtered");
        assert_eq!(tasks.len(), 1);
    }

    #[tokio::test]
    async fn list_undone_tasks_posts_range() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/undone"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({
                "projectIds": ["p1"],
                "startDate": "2026-07-01T00:00:00+0000",
                "endDate": "2026-07-15T00:00:00+0000"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([task_payload()])))
            .mount(&server)
            .await;

        let request = UndoneTasksRequest {
            project_ids: Some(vec!["p1".into()]),
            start_date: "2026-07-01T00:00:00+0000".into(),
            end_date: "2026-07-15T00:00:00+0000".into(),
            ..Default::default()
        };
        let tasks = list_undone_tasks(&client(&server), &request)
            .await
            .expect("undone");
        assert_eq!(tasks.len(), 1);
    }

    #[tokio::test]
    async fn search_tasks_posts_keywords_and_filters() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/task/search"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"keywords": "report", "status": [0]})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([task_payload()])))
            .mount(&server)
            .await;

        let request = SearchTasksRequest {
            keywords: Some("report".into()),
            status: Some(vec![TaskStatus::Normal]),
            ..Default::default()
        };
        let tasks = search_tasks(&client(&server), &request)
            .await
            .expect("searched");
        assert_eq!(tasks.len(), 1);
    }

    #[tokio::test]
    async fn get_task_comments_gets_comment_array() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1/task/t1/comments"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
                "id": "c1",
                "userId": 42,
                "title": "Comment text",
                "createdTime": "2026-04-07T09:00:00+0800",
                "modifiedTime": "2026-04-07T09:00:00+0800",
                "replyCommentId": "",
                "replyUserId": 0
            }])))
            .mount(&server)
            .await;

        let comments = get_task_comments(&client(&server), "p1", "t1")
            .await
            .expect("comments");
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].user_id, Some(42));
        assert_eq!(comments[0].title, "Comment text");
    }

    #[tokio::test]
    async fn add_task_comment_posts_title_and_returns_comment() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open/v1/project/p1/task/t1/comment"))
            .and(header("authorization", "Bearer tok"))
            .and(body_json(json!({"title": "Hello"})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "id": "c1",
                "title": "Hello",
                "createdTime": "2026-04-07T09:00:00+0800",
                "modifiedTime": "2026-04-07T09:00:00+0800"
            })))
            .mount(&server)
            .await;

        let comment = add_task_comment(
            &client(&server),
            "p1",
            "t1",
            &AddCommentRequest {
                title: "Hello".into(),
            },
        )
        .await
        .expect("comment");
        assert_eq!(comment.id, "c1");
        assert_eq!(comment.title, "Hello");
    }

    #[tokio::test]
    async fn delete_task_comment_sends_delete_to_comment_path() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open/v1/project/p1/task/t1/comment/c1"))
            .and(header("authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        delete_task_comment(&client(&server), "p1", "t1", "c1")
            .await
            .expect("deleted comment");
    }

    #[tokio::test]
    async fn rejects_empty_path_parameters() {
        let server = MockServer::start().await;
        let client = client(&server);

        assert!(matches!(
            get_task(&client, "", "t1").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            get_task(&client, "p1", "  ").await,
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            delete_task_comment(&client, "p1", "t1", "").await,
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[tokio::test]
    async fn validates_batch_move_and_search_limits() {
        let server = MockServer::start().await;
        let client = client(&server);

        assert!(matches!(
            complete_tasks(
                &client,
                &CompleteTasksRequest {
                    project_id: None,
                    task_ids: Vec::new(),
                },
            )
            .await,
            Err(DidaError::InvalidInput(_))
        ));
        let too_many: Vec<String> = (0..51).map(|index| format!("t{index}")).collect();
        assert!(matches!(
            complete_tasks(
                &client,
                &CompleteTasksRequest {
                    project_id: None,
                    task_ids: too_many.clone(),
                },
            )
            .await,
            Err(DidaError::InvalidInput(_))
        ));

        assert!(matches!(
            move_tasks(&client, &[]).await,
            Err(DidaError::InvalidInput(_))
        ));

        assert!(matches!(
            batch_tasks(&client, &BatchTasksRequest::default()).await,
            Err(DidaError::InvalidInput(_))
        ));
        let adds = (0..51)
            .map(|index| CreateTaskRequest {
                title: format!("t{index}"),
                project_id: "p1".into(),
                ..Default::default()
            })
            .collect();
        assert!(matches!(
            batch_tasks(
                &client,
                &BatchTasksRequest {
                    add: Some(adds),
                    update: None,
                },
            )
            .await,
            Err(DidaError::InvalidInput(_))
        ));

        assert!(matches!(
            search_tasks(
                &client,
                &SearchTasksRequest {
                    keywords: Some("   ".into()),
                    ..Default::default()
                },
            )
            .await,
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[tokio::test]
    async fn validates_undone_date_window() {
        let server = MockServer::start().await;
        let client = client(&server);

        for (start, end) in [
            ("", "2026-07-15T00:00:00+0000"),
            ("2026-07-01T00:00:00+0000", ""),
            ("2026-07-10T00:00:00+0000", "2026-07-01T00:00:00+0000"),
            ("2026-07-01T00:00:00+0000", "2026-07-16T00:00:00+0000"),
        ] {
            let request = UndoneTasksRequest {
                start_date: start.into(),
                end_date: end.into(),
                ..Default::default()
            };
            assert!(
                matches!(
                    list_undone_tasks(&client, &request).await,
                    Err(DidaError::InvalidInput(_))
                ),
                "expected invalid range for {start:?}..{end:?}"
            );
        }
    }

    #[tokio::test]
    async fn maps_missing_task_to_not_found() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open/v1/project/p1/task/t1"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        assert!(matches!(
            get_task(&client(&server), "p1", "t1").await,
            Err(DidaError::NotFound)
        ));
    }

    #[test]
    fn checklist_item_serializes_optional_fields_only_when_set() {
        let item = ChecklistItem {
            title: "Sub".into(),
            status: Some(crate::models::ChecklistStatus::Completed),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&item).expect("item"),
            json!({"title": "Sub", "status": 1})
        );
    }
}

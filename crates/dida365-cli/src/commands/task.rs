//! Task and task comment commands.

use std::fs;
use std::io::Read;

use anyhow::Context;
use dida365_api::endpoints::{
    add_task_comment, assign_task, batch_tasks, complete_task, complete_tasks, create_task,
    delete_task, delete_task_comment, filter_tasks, get_task, get_task_comments,
    list_completed_tasks, list_undone_tasks, move_tasks, search_tasks, unassign_task, update_task,
};
use dida365_api::models::common::DIDA_DATETIME_FORMAT;
use dida365_api::models::{
    AddCommentRequest, AssignTaskRequest, BatchTasksRequest, ChecklistItem, CompleteTasksRequest,
    CompletedTasksRequest, CreateTaskRequest, FilterTasksRequest, MoveTaskItem, OpenComment,
    SearchTasksRequest, Task, UnassignTaskRequest, UndoneTasksRequest, UpdateTaskRequest,
    normalize_dida_datetime, parse_dida_datetime,
};
use jiff::{Timestamp, Zoned};
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::cli::{TaskCommand, TaskCommentCommand, TaskCompleteArgs, TaskMoveArgs, TaskUpdateArgs};
use crate::context::RuntimeContext;

const TASK_HEADERS: [&str; 7] = [
    "ID", "Project", "Title", "Status", "Priority", "Due", "Tags",
];

/// Dispatch a task subcommand.
pub async fn run(command: TaskCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        TaskCommand::Get(args) => get(args.project_id, args.task_id, ctx).await,
        TaskCommand::Create(args) => {
            let mut request = match &args.from_json {
                Some(source) => read_json(source)?,
                None => CreateTaskRequest::default(),
            };
            if let Some(title) = args.title {
                request.title = title;
            }
            if let Some(project_id) = args.project_id {
                request.project_id = project_id;
            }
            if let Some(content) = args.content {
                request.content = Some(content);
            }
            if let Some(desc) = args.desc {
                request.desc = Some(desc);
            }
            if args.all_day {
                request.is_all_day = Some(true);
            }
            set_datetime(&mut request.start_date, args.start)?;
            set_datetime(&mut request.due_date, args.due)?;
            if let Some(time_zone) = args.time_zone {
                request.time_zone = Some(time_zone);
            }
            set_list(&mut request.reminders, args.reminders);
            set_list(&mut request.tags, args.tags);
            if let Some(repeat) = args.repeat {
                request.repeat_flag = Some(repeat);
            }
            if let Some(repeat_from) = args.repeat_from {
                request.repeat_from = Some(repeat_from);
            }
            if let Some(priority) = args.priority {
                request.priority = Some(priority);
            }
            if let Some(sort_order) = args.sort_order {
                request.sort_order = Some(sort_order);
            }
            if let Some(kind) = args.kind {
                request.kind = Some(kind);
            }
            if let Some(parent) = args.parent {
                request.parent_id = Some(parent);
            }
            if let Some(items) = resolve_items(&args.items, args.items_json.as_deref())? {
                request.items = Some(items);
            }
            if request.title.trim().is_empty() {
                anyhow::bail!("--title is required");
            }
            if request.project_id.trim().is_empty() {
                anyhow::bail!("--project is required");
            }
            let client = ctx.open_client()?;
            let task = create_task(&client, &request).await?;
            render_task(ctx, &task)
        }
        TaskCommand::Update(args) => {
            let task_id = args.task_id.clone();
            let request = build_update_request(args)?;
            let client = ctx.open_client()?;
            let task = update_task(&client, &task_id, &request).await?;
            render_task(ctx, &task)
        }
        TaskCommand::Complete(args) => complete(args, ctx).await,
        TaskCommand::CompleteBatch(args) => {
            let request = CompleteTasksRequest {
                project_id: args.project_id,
                task_ids: args.task_ids,
            };
            let client = ctx.open_client()?;
            let completed = complete_tasks(&client, &request).await?;
            let rows: Vec<Vec<String>> = completed.iter().map(|id| vec![id.clone()]).collect();
            let value = json!({"completed": completed});
            ctx.output()
                .render_table_or_json(&value, &["Completed"], &rows)?;
            Ok(())
        }
        TaskCommand::Delete(args) => {
            let client = ctx.open_client()?;
            delete_task(&client, &args.project_id, &args.task_id).await?;
            let value = json!({
                "projectId": args.project_id,
                "taskId": args.task_id,
                "deleted": true
            });
            ctx.output().render_table_or_json(
                &value,
                &["Task", "Status"],
                &[vec![args.task_id.clone(), "deleted".to_string()]],
            )?;
            Ok(())
        }
        TaskCommand::Move(args) => move_command(args, ctx).await,
        TaskCommand::Batch(args) => {
            let request: BatchTasksRequest = read_json(&args.file)?;
            let client = ctx.open_client()?;
            let response = batch_tasks(&client, &request).await?;
            let mut rows = Vec::new();
            for (id, etag) in &response.id2etag {
                rows.push(vec![id.clone(), etag.clone(), String::new()]);
            }
            for (id, error) in &response.id2error {
                rows.push(vec![id.clone(), String::new(), error.clone()]);
            }
            ctx.output()
                .render_table_or_json(&response, &["ID", "ETag", "Error"], &rows)?;
            Ok(())
        }
        TaskCommand::Assign(args) => {
            let request = AssignTaskRequest {
                project_id: args.project_id,
                task_id: args.task_id,
                assignee_username: args.assignee,
            };
            let client = ctx.open_client()?;
            let task = assign_task(&client, &request).await?;
            render_task(ctx, &task)
        }
        TaskCommand::Unassign(args) => {
            let request = UnassignTaskRequest {
                project_id: args.project_id,
                task_id: args.task_id,
            };
            let client = ctx.open_client()?;
            let task = unassign_task(&client, &request).await?;
            render_task(ctx, &task)
        }
        TaskCommand::Completed(args) => {
            let request = CompletedTasksRequest {
                project_ids: optional_list(args.project_ids),
                start_date: normalize_optional(args.start)?,
                end_date: normalize_optional(args.end)?,
            };
            let client = ctx.open_client()?;
            let tasks = list_completed_tasks(&client, &request).await?;
            render_tasks(ctx, &tasks)
        }
        TaskCommand::Filter(args) => {
            let request = FilterTasksRequest {
                project_ids: optional_list(args.project_ids),
                start_date: normalize_optional(args.start)?,
                end_date: normalize_optional(args.end)?,
                priority: optional_list(args.priority),
                tag: optional_list(args.tags),
                kind: optional_list(args.kind),
                status: optional_list(args.status),
            };
            let client = ctx.open_client()?;
            let tasks = filter_tasks(&client, &request).await?;
            render_tasks(ctx, &tasks)
        }
        TaskCommand::Undone(args) => {
            let (start_date, end_date) = undone_window(args.start, args.end, args.days)?;
            let request = UndoneTasksRequest {
                project_ids: optional_list(args.project_ids),
                task_ids: optional_list(args.task_ids),
                start_date,
                end_date,
            };
            let client = ctx.open_client()?;
            let tasks = list_undone_tasks(&client, &request).await?;
            render_tasks(ctx, &tasks)
        }
        TaskCommand::Search(args) => {
            let request = SearchTasksRequest {
                keywords: args.keywords,
                project_ids: optional_list(args.project_ids),
                tags: optional_list(args.tags),
                status: optional_list(args.status),
                due_from: normalize_optional(args.due_from)?,
                due_to: normalize_optional(args.due_to)?,
            };
            let client = ctx.open_client()?;
            let tasks = search_tasks(&client, &request).await?;
            render_tasks(ctx, &tasks)
        }
        TaskCommand::Comment(args) => match args.command {
            TaskCommentCommand::List(args) => {
                comment_list(args.project_id, args.task_id, ctx).await
            }
            TaskCommentCommand::Add(args) => {
                if args.text.trim().is_empty() {
                    anyhow::bail!("comment text must not be empty");
                }
                let client = ctx.open_client()?;
                let comment = add_task_comment(
                    &client,
                    &args.project_id,
                    &args.task_id,
                    &AddCommentRequest { title: args.text },
                )
                .await?;
                render_comment(ctx, &comment)
            }
            TaskCommentCommand::Delete(args) => {
                let client = ctx.open_client()?;
                delete_task_comment(&client, &args.project_id, &args.task_id, &args.comment_id)
                    .await?;
                let value = json!({
                    "projectId": args.project_id,
                    "taskId": args.task_id,
                    "commentId": args.comment_id,
                    "deleted": true
                });
                ctx.output().render_table_or_json(
                    &value,
                    &["Comment", "Status"],
                    &[vec![args.comment_id.clone(), "deleted".to_string()]],
                )?;
                Ok(())
            }
        },
    }
}

async fn get(project_id: String, task_id: String, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let task = get_task(&client, &project_id, &task_id).await?;
    render_task(ctx, &task)
}

async fn complete(args: TaskCompleteArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    complete_task(&client, &args.project_id, &args.task_id).await?;
    let value = json!({
        "projectId": args.project_id,
        "taskId": args.task_id,
        "completed": true
    });
    ctx.output().render_table_or_json(
        &value,
        &["Task", "Status"],
        &[vec![args.task_id.clone(), "completed".to_string()]],
    )?;
    Ok(())
}

async fn move_command(args: TaskMoveArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let items = if let Some(source) = &args.from_json {
        read_json::<Vec<MoveTaskItem>>(source)?
    } else {
        let from_project_id = args
            .from_project_id
            .ok_or_else(|| anyhow::anyhow!("--from is required without --from-json"))?;
        let to_project_id = args
            .to_project_id
            .ok_or_else(|| anyhow::anyhow!("--to is required without --from-json"))?;
        if args.task_ids.is_empty() {
            anyhow::bail!("at least one task identifier is required");
        }
        args.task_ids
            .into_iter()
            .map(|task_id| MoveTaskItem {
                from_project_id: from_project_id.clone(),
                to_project_id: to_project_id.clone(),
                task_id,
            })
            .collect()
    };
    let client = ctx.open_client()?;
    let results = move_tasks(&client, &items).await?;
    let rows: Vec<Vec<String>> = results
        .iter()
        .map(|result| vec![result.id.clone(), result.etag.clone()])
        .collect();
    ctx.output()
        .render_table_or_json(&results, &["ID", "ETag"], &rows)?;
    Ok(())
}

fn build_update_request(args: TaskUpdateArgs) -> anyhow::Result<UpdateTaskRequest> {
    if args.project_id.trim().is_empty() {
        anyhow::bail!("--project is required");
    }
    let mut request = match &args.from_json {
        Some(source) => read_json(source)?,
        None => UpdateTaskRequest::default(),
    };
    request.id = args.task_id;
    request.project_id = args.project_id;
    if let Some(title) = args.title {
        request.title = Some(title);
    }
    if let Some(content) = args.content {
        request.content = Some(content);
    }
    if let Some(desc) = args.desc {
        request.desc = Some(desc);
    }
    if args.all_day {
        request.is_all_day = Some(true);
    }
    set_datetime(&mut request.start_date, args.start)?;
    set_datetime(&mut request.due_date, args.due)?;
    if let Some(time_zone) = args.time_zone {
        request.time_zone = Some(time_zone);
    }
    set_list(&mut request.reminders, args.reminders);
    set_list(&mut request.tags, args.tags);
    if let Some(repeat) = args.repeat {
        request.repeat_flag = Some(repeat);
    }
    if let Some(repeat_from) = args.repeat_from {
        request.repeat_from = Some(repeat_from);
    }
    if let Some(priority) = args.priority {
        request.priority = Some(priority);
    }
    if let Some(sort_order) = args.sort_order {
        request.sort_order = Some(sort_order);
    }
    if let Some(kind) = args.kind {
        request.kind = Some(kind);
    }
    if let Some(parent) = args.parent {
        request.parent_id = Some(parent);
    }
    if let Some(items) = resolve_items(&args.items, args.items_json.as_deref())? {
        request.items = Some(items);
    }
    Ok(request)
}

async fn comment_list(
    project_id: String,
    task_id: String,
    ctx: &RuntimeContext,
) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let comments = get_task_comments(&client, &project_id, &task_id).await?;
    let rows: Vec<Vec<String>> = comments
        .iter()
        .map(|comment| {
            vec![
                comment.id.clone(),
                comment.user_id.map(|id| id.to_string()).unwrap_or_default(),
                comment.title.clone(),
                comment.created_time.clone(),
                comment.modified_time.clone(),
            ]
        })
        .collect();
    ctx.output().render_table_or_json(
        &comments,
        &["ID", "User", "Title", "Created", "Modified"],
        &rows,
    )?;
    Ok(())
}

fn set_datetime(target: &mut Option<String>, value: Option<String>) -> anyhow::Result<()> {
    if let Some(raw) = value {
        *target = Some(normalize_dida_datetime(&raw)?);
    }
    Ok(())
}

fn set_list(target: &mut Option<Vec<String>>, values: Vec<String>) {
    if !values.is_empty() {
        *target = Some(values);
    }
}

fn optional_list<T>(values: Vec<T>) -> Option<Vec<T>> {
    if values.is_empty() {
        None
    } else {
        Some(values)
    }
}

fn resolve_items(
    titles: &[String],
    raw: Option<&str>,
) -> anyhow::Result<Option<Vec<ChecklistItem>>> {
    if let Some(raw) = raw {
        return Ok(Some(
            serde_json::from_str(raw).context("invalid --items-json")?,
        ));
    }
    if titles.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        titles
            .iter()
            .map(|title| ChecklistItem {
                title: title.clone(),
                ..Default::default()
            })
            .collect(),
    ))
}

fn normalize_optional(value: Option<String>) -> anyhow::Result<Option<String>> {
    value
        .map(|raw| normalize_dida_datetime(&raw))
        .transpose()
        .map_err(Into::into)
}

/// Build the default undone window from `today` through `today + days`.
fn undone_window(
    start: Option<String>,
    end: Option<String>,
    days: u8,
) -> anyhow::Result<(String, String)> {
    let shift = i64::from(days) * 86_400;
    match (start, end) {
        (None, None) => {
            let parsed = parse_dida_datetime("today")?;
            let start = parsed.strftime(DIDA_DATETIME_FORMAT).to_string();
            Ok((start, shift_datetime(&parsed, shift)?))
        }
        (Some(start), None) => {
            let parsed = parse_dida_datetime(&start)?;
            let start = parsed.strftime(DIDA_DATETIME_FORMAT).to_string();
            Ok((start, shift_datetime(&parsed, shift)?))
        }
        (None, Some(end)) => {
            let parsed = parse_dida_datetime(&end)?;
            let end = parsed.strftime(DIDA_DATETIME_FORMAT).to_string();
            Ok((shift_datetime(&parsed, -shift)?, end))
        }
        (Some(start), Some(end)) => Ok((
            normalize_dida_datetime(&start)?,
            normalize_dida_datetime(&end)?,
        )),
    }
}

/// Shift a time zone aware datetime by whole seconds, preserving its offset.
fn shift_datetime(parsed: &Zoned, seconds: i64) -> anyhow::Result<String> {
    let shifted = parsed
        .timestamp()
        .as_second()
        .checked_add(seconds)
        .ok_or_else(|| anyhow::anyhow!("datetime is out of range"))?;
    let shifted = Timestamp::from_second(shifted)
        .map_err(|error| anyhow::anyhow!("invalid shifted datetime: {error}"))?
        .to_zoned(parsed.time_zone().clone());
    Ok(shifted.strftime(DIDA_DATETIME_FORMAT).to_string())
}

fn read_json<T: DeserializeOwned>(source: &str) -> anyhow::Result<T> {
    let mut raw = String::new();
    if source == "-" {
        std::io::stdin()
            .read_to_string(&mut raw)
            .context("failed to read stdin")?;
    } else {
        raw = fs::read_to_string(source).with_context(|| format!("failed to read {source}"))?;
    }
    serde_json::from_str(&raw).with_context(|| format!("invalid JSON in {source}"))
}

fn render_tasks(ctx: &RuntimeContext, tasks: &[Task]) -> anyhow::Result<()> {
    let rows: Vec<Vec<String>> = tasks.iter().map(task_row).collect();
    ctx.output()
        .render_table_or_json(tasks, &TASK_HEADERS, &rows)?;
    Ok(())
}

fn render_task(ctx: &RuntimeContext, task: &Task) -> anyhow::Result<()> {
    ctx.output()
        .render_table_or_json(task, &TASK_HEADERS, &[task_row(task)])?;
    Ok(())
}

fn render_comment(ctx: &RuntimeContext, comment: &OpenComment) -> anyhow::Result<()> {
    let rows = vec![vec![
        comment.id.clone(),
        comment.user_id.map(|id| id.to_string()).unwrap_or_default(),
        comment.title.clone(),
        comment.created_time.clone(),
        comment.modified_time.clone(),
    ]];
    ctx.output().render_table_or_json(
        comment,
        &["ID", "User", "Title", "Created", "Modified"],
        &rows,
    )?;
    Ok(())
}

fn task_row(task: &Task) -> Vec<String> {
    vec![
        task.id.clone(),
        task.project_id.clone(),
        task.title.clone(),
        task.status
            .map(|status| status.to_string())
            .unwrap_or_default(),
        task.priority
            .map(|priority| priority.to_string())
            .unwrap_or_default(),
        task.due_date.clone(),
        task.tags.join(","),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_task_rows() {
        let task = Task {
            id: "t1".into(),
            project_id: "p1".into(),
            title: "Title".into(),
            tags: vec!["a".into(), "b".into()],
            ..Default::default()
        };
        assert_eq!(
            task_row(&task),
            vec!["t1", "p1", "Title", "", "", "", "a,b"]
        );
    }

    #[test]
    fn resolves_item_titles_and_json() {
        let from_titles = resolve_items(&["one".into(), "two".into()], None).expect("titles");
        assert_eq!(from_titles.expect("some items").len(), 2);

        let from_json = resolve_items(&[], Some(r#"[{"title":"json"}]"#)).expect("json");
        assert_eq!(from_json.expect("some items")[0].title, "json");

        assert!(resolve_items(&[], None).expect("empty").is_none());
        assert!(resolve_items(&[], Some("{")).is_err());
    }

    #[test]
    fn defaults_undone_window_between_one_and_fourteen_days() {
        let (start, end) = undone_window(None, None, 14).expect("window");
        let start = parse_dida_datetime(&start).expect("start");
        let end = parse_dida_datetime(&end).expect("end");
        let days = (end.timestamp().as_second() - start.timestamp().as_second()) / 86_400;
        assert_eq!(days, 14);
    }

    #[test]
    fn derives_partial_undone_windows() {
        let (start, end) =
            undone_window(Some("2026-07-01T00:00:00+0000".into()), None, 3).expect("window");
        assert_eq!(start, "2026-07-01T00:00:00+0000");
        assert_eq!(end, "2026-07-04T00:00:00+0000");

        let (start, end) =
            undone_window(None, Some("2026-07-10T00:00:00+0000".into()), 3).expect("window");
        assert_eq!(start, "2026-07-07T00:00:00+0000");
        assert_eq!(end, "2026-07-10T00:00:00+0000");
    }

    #[test]
    fn partial_undone_windows_keep_the_explicit_offset() {
        let (start, end) =
            undone_window(Some("2026-07-01T00:00:00+0000".into()), None, 14).expect("window");
        assert_eq!(start, "2026-07-01T00:00:00+0000");
        assert_eq!(end, "2026-07-15T00:00:00+0000");
        assert_eq!(window_seconds(&start, &end), 14 * 86_400);

        let (start, end) =
            undone_window(None, Some("2026-07-15T00:00:00+0000".into()), 14).expect("window");
        assert_eq!(start, "2026-07-01T00:00:00+0000");
        assert_eq!(end, "2026-07-15T00:00:00+0000");
        assert_eq!(window_seconds(&start, &end), 14 * 86_400);
    }

    fn window_seconds(start: &str, end: &str) -> i64 {
        let start = parse_dida_datetime(start).expect("start");
        let end = parse_dida_datetime(end).expect("end");
        end.timestamp().as_second() - start.timestamp().as_second()
    }

    #[test]
    fn normalizes_datetime_options() {
        let normalized = normalize_optional(Some("2026-07-01".into()))
            .expect("normalized")
            .expect("some datetime");
        assert!(normalized.starts_with("2026-07-01T00:00:00"));
        assert!(normalize_optional(Some("not a date".into())).is_err());
        assert_eq!(normalize_optional(None).expect("none"), None);
    }
}

//! End-to-end tests that run the compiled `dida365` binary against a mock API.
//!
//! Every command family is exercised through the real argument parser, config
//! loader, HTTP client, and renderer. Responses come from `wiremock`, so the
//! tests cover the exact paths, methods, and bodies the binary sends.

use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};
use tempfile::TempDir;
use wiremock::matchers::{body_partial_json, header, header_regex, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TOKEN: &str = "test-token";
const COOKIE: &str = "test-cookie";

fn ok_json(value: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(value)
}

fn task_json() -> Value {
    json!({
        "id": "t1",
        "projectId": "p1",
        "title": "Ship release",
        "status": 0,
        "priority": 3,
        "dueDate": "2026-07-10T00:00:00+0000",
        "tags": ["work"]
    })
}

fn project_json() -> Value {
    json!({
        "id": "p1",
        "name": "Work",
        "color": "#F18181",
        "sortOrder": 1,
        "closed": false,
        "viewMode": "list",
        "permission": "write",
        "kind": "TASK"
    })
}

fn column_json() -> Value {
    json!({"id": "c1", "projectId": "p1", "name": "Todo", "sortOrder": 0})
}

fn group_json() -> Value {
    json!({"id": "g1", "name": "Team", "sortOrder": 0, "showAll": true})
}

fn tag_json() -> Value {
    json!({"name": "work", "label": "work", "sortOrder": 0, "type": 1})
}

fn focus_json(id: &str, focus_type: i32) -> Value {
    json!({
        "id": id,
        "type": focus_type,
        "note": "deep work",
        "startTime": "2026-07-01T09:00:00+0000",
        "endTime": "2026-07-01T10:00:00+0000",
        "duration": 3600
    })
}

fn habit_json() -> Value {
    json!({
        "id": "h1",
        "name": "Read",
        "status": 0,
        "goal": 1.0,
        "unit": "book",
        "sectionId": "s1",
        "totalCheckIns": 3
    })
}

fn checkin_json() -> Value {
    json!({
        "id": "chk1",
        "habitId": "h1",
        "year": 2026,
        "checkins": [{"id": "cd1", "stamp": 20260701, "value": 1.0, "goal": 1.0, "status": 1}]
    })
}

async fn run(server: &MockServer, dir: &Path, args: &[&str]) -> Output {
    run_inner(server, dir, Some(TOKEN), args).await
}

async fn run_anonymous(server: &MockServer, dir: &Path, args: &[&str]) -> Output {
    run_inner(server, dir, None, args).await
}

async fn run_inner(server: &MockServer, dir: &Path, token: Option<&str>, args: &[&str]) -> Output {
    let api_base = server.uri();
    let config_dir = dir.to_path_buf();
    let token = token.map(str::to_string);
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();

    tokio::task::spawn_blocking(move || {
        let mut command = assert_cmd::cargo::cargo_bin_cmd!("dida365");
        command
            .env("DIDA365_CONFIG_DIR", &config_dir)
            .env_remove("DIDA365_TOKEN")
            .env_remove("DIDA_TOKEN")
            .env_remove("DIDA_COOKIE")
            .env_remove("DIDA365_COOKIE")
            .arg("--api-base")
            .arg(&api_base)
            .arg("--oauth-base")
            .arg(&api_base);
        if let Some(token) = token {
            command.arg("--token").arg(token);
        }
        command.args(&args);
        command.output().expect("dida365 binary should run")
    })
    .await
    .expect("command task should not panic")
}

async fn run_stdin(server: &MockServer, dir: &Path, stdin: &str, args: &[&str]) -> Output {
    let api_base = server.uri();
    let config_dir = dir.to_path_buf();
    let stdin = stdin.to_string();
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();

    tokio::task::spawn_blocking(move || {
        let mut command = assert_cmd::cargo::cargo_bin_cmd!("dida365");
        command
            .env("DIDA365_CONFIG_DIR", &config_dir)
            .env_remove("DIDA365_TOKEN")
            .env_remove("DIDA_TOKEN")
            .env_remove("DIDA_COOKIE")
            .env_remove("DIDA365_COOKIE")
            .arg("--api-base")
            .arg(&api_base)
            .arg("--oauth-base")
            .arg(&api_base)
            .args(&args)
            .write_stdin(stdin);
        command.output().expect("dida365 binary should run")
    })
    .await
    .expect("command task should not panic")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "command failed\nstdout: {stdout}\nstderr: {}",
        stderr(output)
    );
    stdout
}

fn assert_failure(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        !output.status.success(),
        "command unexpectedly succeeded\nstdout: {stdout}"
    );
    let stderr = stderr(output);
    assert!(
        !stderr.is_empty(),
        "failure should explain itself on stderr"
    );
    stderr
}

fn json_stdout(output: &Output) -> Value {
    serde_json::from_str(assert_success(output).trim()).expect("stdout should be JSON")
}

#[tokio::test]
async fn auth_lifecycle_covers_token_status_revoke_and_clear() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    let output = run(
        &server,
        dir.path(),
        &["auth", "token", "set", "secret-token-1234"],
    )
    .await;
    let stdout = assert_success(&output);
    assert!(stdout.contains("Token saved for profile 'default'"));
    assert!(stdout.contains("secr...1234"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let config = dir.path().join("config.toml");
        let mode = std::fs::metadata(&config)
            .expect("config should exist")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "token storage must be private");
    }

    let output = run_anonymous(&server, dir.path(), &["auth", "token", "show"]).await;
    assert!(assert_success(&output).contains("secr...1234"));

    Mock::given(method("POST"))
        .and(path("/open/v1/preference"))
        .respond_with(ok_json(json!({"timeZone": "Asia/Shanghai"})))
        .mount(&server)
        .await;

    let output = run_anonymous(&server, dir.path(), &["--json", "auth", "status"]).await;
    let status = json_stdout(&output);
    assert!(status["authenticated"].as_bool().unwrap_or(false));
    assert_eq!(status["profile"], "default");
    assert_eq!(status["timeZone"], "Asia/Shanghai");
    assert_eq!(status["apiBaseUrl"], server.uri());

    let output = run_anonymous(
        &server,
        dir.path(),
        &["--format", "compact", "auth", "status"],
    )
    .await;
    let compact = assert_success(&output);
    assert_eq!(
        compact.trim().lines().count(),
        1,
        "compact output is one line"
    );
    let status: Value = serde_json::from_str(compact.trim()).expect("compact status JSON");
    assert!(status["authenticated"].as_bool().unwrap_or(false));

    Mock::given(method("POST"))
        .and(path("/oauth/revoke"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    let output = run(&server, dir.path(), &["auth", "revoke"]).await;
    assert!(assert_success(&output).contains("Token revoked."));

    let output = run(&server, dir.path(), &["auth", "token", "clear"]).await;
    assert!(assert_success(&output).contains("Token cleared"));

    let output = run_anonymous(&server, dir.path(), &["auth", "token", "show"]).await;
    assert_failure(&output);
    assert!(stderr(&output).contains("no token configured"));
}

#[tokio::test]
async fn preference_get_renders_table_json_compact_and_plain() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");
    Mock::given(method("POST"))
        .and(path("/open/v1/preference"))
        .respond_with(ok_json(json!({"timeZone": "Asia/Shanghai"})))
        .mount(&server)
        .await;

    let table = assert_success(&run(&server, dir.path(), &["preference", "get"]).await);
    assert!(table.contains("Time zone"));
    assert!(table.contains("Asia/Shanghai"));

    let output = run(
        &server,
        dir.path(),
        &["--format", "json", "preference", "get"],
    )
    .await;
    assert_eq!(json_stdout(&output)["timeZone"], "Asia/Shanghai");

    let output = run(
        &server,
        dir.path(),
        &["--format", "compact", "preference", "get"],
    )
    .await;
    let compact = assert_success(&output);
    assert_eq!(compact.trim().lines().count(), 1);
    let value: Value = serde_json::from_str(compact.trim()).expect("compact JSON");
    assert_eq!(value["timeZone"], "Asia/Shanghai");

    let output = run(
        &server,
        dir.path(),
        &["--format", "plain", "preference", "get"],
    )
    .await;
    let plain = assert_success(&output);
    assert_eq!(plain.trim(), "Asia/Shanghai");
}

#[tokio::test]
async fn task_read_commands_query_and_render_tasks() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1/task/t1"))
        .respond_with(ok_json(task_json()))
        .mount(&server)
        .await;
    for endpoint in ["completed", "filter", "search"] {
        Mock::given(method("POST"))
            .and(path(format!("/open/v1/task/{endpoint}")))
            .respond_with(ok_json(json!([task_json()])))
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/open/v1/task/undone"))
        .and(body_partial_json(json!({
            "startDate": "2026-07-01T00:00:00+0000",
            "endDate": "2026-07-15T00:00:00+0000"
        })))
        .respond_with(ok_json(json!([task_json()])))
        .mount(&server)
        .await;

    let output = run(
        &server,
        dir.path(),
        &["--format", "json", "task", "get", "p1", "t1"],
    )
    .await;
    let task = json_stdout(&output);
    assert_eq!(task["id"], "t1");
    assert_eq!(task["title"], "Ship release");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "completed",
            "--start",
            "2026-07-01",
            "--end",
            "2026-07-31",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)[0]["id"], "t1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "filter",
            "--project",
            "p1",
            "--priority",
            "medium",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)[0]["id"], "t1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "undone",
            "--start",
            "2026-07-01T00:00:00+0000",
            "--days",
            "14",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)[0]["id"], "t1");

    let output = run(&server, dir.path(), &["--json", "task", "search", "Ship"]).await;
    assert_eq!(json_stdout(&output)[0]["id"], "t1");
}

#[tokio::test]
async fn task_write_commands_cover_create_update_complete_delete_move_and_batch() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    Mock::given(method("POST"))
        .and(path("/open/v1/task"))
        .respond_with(ok_json(task_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/task/t1"))
        .respond_with(ok_json(task_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/p1/task/t1/complete"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/task/completeTasks"))
        .respond_with(ok_json(json!(["t1", "t2"])))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/open/v1/project/p1/task/t1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/task/move"))
        .respond_with(ok_json(json!([{"id": "t1", "etag": "e1"}])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/task/assign"))
        .respond_with(ok_json(task_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/task/unassign"))
        .respond_with(ok_json(task_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/task/batch"))
        .respond_with(ok_json(json!({"id2etag": {"t9": "e9"}, "id2error": {}})))
        .mount(&server)
        .await;

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "create",
            "--title",
            "Ship release",
            "--project",
            "p1",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "t1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "update",
            "t1",
            "--project",
            "p1",
            "--title",
            "Renamed",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "t1");

    let output = run(&server, dir.path(), &["task", "complete", "p1", "t1"]).await;
    assert!(assert_success(&output).contains("completed"));

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "complete-batch",
            "--project",
            "p1",
            "t1",
            "t2",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["completed"], json!(["t1", "t2"]));

    let output = run(&server, dir.path(), &["task", "delete", "p1", "t1"]).await;
    assert!(assert_success(&output).contains("deleted"));

    let output = run(
        &server,
        dir.path(),
        &["--json", "task", "move", "--from", "p1", "--to", "p2", "t1"],
    )
    .await;
    assert_eq!(json_stdout(&output)[0]["etag"], "e1");

    let output = run(
        &server,
        dir.path(),
        &["--json", "task", "assign", "p1", "t1", "--to", "alice"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "t1");

    let output = run(
        &server,
        dir.path(),
        &["--json", "task", "unassign", "p1", "t1"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "t1");

    let batch_file = dir.path().join("batch.json");
    std::fs::write(
        &batch_file,
        r#"{"add":[{"title":"Batched","projectId":"p1"}]}"#,
    )
    .expect("write batch file");
    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "task",
            "batch",
            "--file",
            batch_file.to_str().expect("utf-8 path"),
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["id2etag"]["t9"], "e9");
}

#[tokio::test]
async fn task_comments_list_add_and_delete() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");
    let comment = json!({"id": "c1", "userId": 7, "title": "Nice work"});

    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1/task/t1/comments"))
        .respond_with(ok_json(json!([comment])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/p1/task/t1/comment"))
        .respond_with(ok_json(comment.clone()))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/open/v1/project/p1/task/t1/comment/c1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    let output = run(
        &server,
        dir.path(),
        &["--json", "task", "comment", "list", "p1", "t1"],
    )
    .await;
    assert_eq!(json_stdout(&output)[0]["id"], "c1");

    let output = run(
        &server,
        dir.path(),
        &["--json", "task", "comment", "add", "p1", "t1", "Nice work"],
    )
    .await;
    assert_eq!(json_stdout(&output)["title"], "Nice work");

    let output = run(
        &server,
        dir.path(),
        &["task", "comment", "delete", "p1", "t1", "c1"],
    )
    .await;
    assert!(assert_success(&output).contains("deleted"));
}

#[tokio::test]
async fn project_group_column_and_tag_commands() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    Mock::given(method("GET"))
        .and(path("/open/v1/project"))
        .respond_with(ok_json(json!([project_json()])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1"))
        .respond_with(ok_json(project_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/project/inbox/data"))
        .respond_with(ok_json(json!({
            "tasks": [task_json()],
            "columns": [column_json()]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1/members"))
        .respond_with(ok_json(
            json!([{"username": "me", "displayName": "Me", "self": true}]),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project"))
        .respond_with(ok_json(project_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/p1"))
        .respond_with(ok_json(project_json()))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/open/v1/project/p1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/project/group"))
        .respond_with(ok_json(json!([group_json()])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/group"))
        .respond_with(ok_json(group_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/group/g1"))
        .respond_with(ok_json(group_json()))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/open/v1/project/group/g1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1/column"))
        .respond_with(ok_json(json!([column_json()])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/p1/column"))
        .respond_with(ok_json(column_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/project/p1/column/c1"))
        .respond_with(ok_json(column_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/tag"))
        .respond_with(ok_json(json!([tag_json()])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/tag"))
        .respond_with(ok_json(tag_json()))
        .mount(&server)
        .await;

    let output = run(&server, dir.path(), &["--json", "project", "list"]).await;
    assert_eq!(json_stdout(&output)[0]["id"], "p1");

    let output = run(&server, dir.path(), &["--json", "project", "get", "p1"]).await;
    assert_eq!(json_stdout(&output)["name"], "Work");

    let output = run(&server, dir.path(), &["--json", "project", "data", "inbox"]).await;
    let data = json_stdout(&output);
    assert_eq!(data["tasks"][0]["id"], "t1");
    assert_eq!(data["columns"][0]["id"], "c1");

    let output = run(&server, dir.path(), &["--json", "project", "members", "p1"]).await;
    assert_eq!(json_stdout(&output)[0]["username"], "me");

    let output = run(
        &server,
        dir.path(),
        &["--json", "project", "create", "--name", "Work"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "p1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "project",
            "update",
            "p1",
            "--name",
            "Work",
            "--view-mode",
            "kanban",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "p1");

    let output = run(&server, dir.path(), &["project", "delete", "p1"]).await;
    assert!(assert_success(&output).contains("deleted"));

    let output = run(&server, dir.path(), &["--json", "group", "list"]).await;
    assert_eq!(json_stdout(&output)[0]["id"], "g1");
    let output = run(
        &server,
        dir.path(),
        &["--json", "group", "create", "--name", "Team"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "g1");
    let output = run(
        &server,
        dir.path(),
        &["--json", "group", "update", "g1", "--name", "Team"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "g1");
    let output = run(&server, dir.path(), &["group", "delete", "g1"]).await;
    assert!(assert_success(&output).contains("deleted"));

    let output = run(&server, dir.path(), &["--json", "column", "list", "p1"]).await;
    assert_eq!(json_stdout(&output)[0]["id"], "c1");
    let output = run(
        &server,
        dir.path(),
        &["--json", "column", "create", "p1", "--name", "Todo"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "c1");
    let output = run(
        &server,
        dir.path(),
        &["--json", "column", "update", "p1", "c1", "--name", "Doing"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "c1");

    let output = run(&server, dir.path(), &["--json", "tag", "list"]).await;
    assert_eq!(json_stdout(&output)[0]["name"], "work");
    let output = run(
        &server,
        dir.path(),
        &["--json", "tag", "create", "work", "--label", "Work"],
    )
    .await;
    assert_eq!(json_stdout(&output)["label"], "work");
}

#[tokio::test]
async fn focus_and_countdown_commands() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    Mock::given(method("GET"))
        .and(path("/open/v1/focus/f1"))
        .and(query_param("type", "0"))
        .respond_with(ok_json(focus_json("f1", 0)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/focus"))
        .and(query_param("type", "0"))
        .respond_with(ok_json(json!([focus_json("f1", 0)])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/focus"))
        .and(query_param("type", "1"))
        .respond_with(ok_json(json!([focus_json("f2", 1)])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/focus"))
        .respond_with(ok_json(focus_json("f3", 1)))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/open/v1/focus/f1"))
        .and(query_param("type", "0"))
        .respond_with(ok_json(focus_json("f1", 0)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/countdown"))
        .respond_with(ok_json(json!([
            {"id": "cd1", "name": "Launch", "date": 20260701, "type": 0}
        ])))
        .mount(&server)
        .await;

    let output = run(
        &server,
        dir.path(),
        &["--json", "focus", "get", "f1", "--type", "pomodoro"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "f1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "focus",
            "list",
            "--from",
            "2026-07-01",
            "--to",
            "2026-07-31",
        ],
    )
    .await;
    let sessions = json_stdout(&output);
    assert_eq!(sessions.as_array().expect("array").len(), 2);
    assert_eq!(sessions[0]["id"], "f1");
    assert_eq!(sessions[1]["id"], "f2");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "focus",
            "create",
            "--type",
            "timing",
            "--note",
            "deep work",
            "--start",
            "2026-07-01T09:00:00+0000",
            "--end",
            "2026-07-01T10:00:00+0000",
            "--duration",
            "3600",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "f3");

    let output = run(
        &server,
        dir.path(),
        &["--json", "focus", "delete", "f1", "--type", "pomodoro"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "f1");

    let output = run(&server, dir.path(), &["countdown", "list"]).await;
    let stdout = assert_success(&output);
    assert!(stdout.contains("Launch"));
    assert!(stdout.contains("2026-07-01"));
}

#[tokio::test]
async fn habit_commands_cover_sections_crud_and_checkins() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    Mock::given(method("GET"))
        .and(path("/open/v1/habit"))
        .respond_with(ok_json(json!([habit_json()])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/habit/h1"))
        .respond_with(ok_json(habit_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/habit/sections"))
        .respond_with(ok_json(
            json!([{"id": "s1", "name": "Morning", "sortOrder": 0}]),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/habit"))
        .respond_with(ok_json(habit_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/habit/h1"))
        .respond_with(ok_json(habit_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/open/v1/habit/h1/checkin"))
        .respond_with(ok_json(checkin_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/open/v1/habit/checkins"))
        .and(query_param("habitIds", "h1"))
        .respond_with(ok_json(json!([checkin_json()])))
        .mount(&server)
        .await;

    let output = run(&server, dir.path(), &["--json", "habit", "list"]).await;
    assert_eq!(json_stdout(&output)[0]["id"], "h1");

    let output = run(&server, dir.path(), &["--json", "habit", "get", "h1"]).await;
    assert_eq!(json_stdout(&output)["name"], "Read");

    let output = run(&server, dir.path(), &["--json", "habit", "sections"]).await;
    assert_eq!(json_stdout(&output)[0]["id"], "s1");

    let output = run(
        &server,
        dir.path(),
        &["--json", "habit", "create", "--name", "Read"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "h1");

    let output = run(
        &server,
        dir.path(),
        &["--json", "habit", "update", "h1", "--goal", "2"],
    )
    .await;
    assert_eq!(json_stdout(&output)["id"], "h1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json",
            "habit",
            "checkin",
            "h1",
            "--date",
            "2026-07-01",
            "--value",
            "1",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["habitId"], "h1");

    let output = run(
        &server,
        dir.path(),
        &[
            "--json", "habit", "checkins", "--habits", "h1", "--from", "20260701", "--to",
            "20260731",
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)[0]["checkins"][0]["stamp"], 20260701);
}

#[tokio::test]
async fn timetable_commands_serve_the_real_snapshot() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");
    let snapshot = include_str!("../../dida365-api/tests/fixtures/timetable_sample.json");

    Mock::given(method("GET"))
        .and(path("/api/v1/course/timetable"))
        .and(header("cookie", format!("t={COOKIE}")))
        .and(header_regex(
            "user-agent",
            r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
        ))
        .and(header("origin", "https://dida365.com"))
        .and(header("referer", "https://dida365.com/webapp/"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(snapshot, "application/json"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/course/archived"))
        .and(header("cookie", format!("t={COOKIE}")))
        .and(header_regex(
            "user-agent",
            r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
        ))
        .and(header("origin", "https://dida365.com"))
        .and(header("referer", "https://dida365.com/webapp/"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(snapshot, "application/json"))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/v1/course/archived"))
        .and(header("cookie", format!("t={COOKIE}")))
        .and(header_regex(
            "user-agent",
            r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
        ))
        .and(header("origin", "https://dida365.com"))
        .and(header("referer", "https://dida365.com/webapp/"))
        .respond_with(ok_json(json!({"id": "tt-fall-2025", "archived": true})))
        .mount(&server)
        .await;

    let stdout = assert_success(
        &run(
            &server,
            dir.path(),
            &[
                "--cookie",
                COOKIE,
                "timetable",
                "list",
                "--tz",
                "Asia/Shanghai",
            ],
        )
        .await,
    );
    assert!(stdout.contains("2026-2027-1"));
    assert!(stdout.contains("Fall-2025"));

    let stdout = assert_success(
        &run(
            &server,
            dir.path(),
            &[
                "--cookie",
                COOKIE,
                "timetable",
                "list",
                "--archived",
                "--tz",
                "Asia/Shanghai",
            ],
        )
        .await,
    );
    assert!(stdout.contains("2026-2027-1"));

    let stdout = assert_success(
        &run(
            &server,
            dir.path(),
            &[
                "--cookie",
                COOKIE,
                "timetable",
                "show",
                "tt-fall-2025",
                "--week",
                "1",
                "--tz",
                "Asia/Shanghai",
            ],
        )
        .await,
    );
    assert!(stdout.contains("Algorithms"));

    let stdout = assert_success(
        &run(
            &server,
            dir.path(),
            &[
                "--cookie",
                COOKIE,
                "timetable",
                "date",
                "2025-09-10",
                "--timetable",
                "tt-fall-2025",
                "--tz",
                "Asia/Shanghai",
            ],
        )
        .await,
    );
    assert!(stdout.contains("2025-09-10"));
    assert!(stdout.contains("Algorithms"));

    let stdout = assert_success(
        &run(
            &server,
            dir.path(),
            &[
                "--cookie",
                COOKIE,
                "timetable",
                "week",
                "10",
                "--tz",
                "Asia/Shanghai",
            ],
        )
        .await,
    );
    assert!(stdout.contains("Digital Systems"));

    let stdout = assert_success(
        &run(
            &server,
            dir.path(),
            &[
                "--cookie",
                COOKIE,
                "timetable",
                "export-ics",
                "tt-fall-2025",
                "--tz",
                "Asia/Shanghai",
            ],
        )
        .await,
    );
    assert!(stdout.contains("BEGIN:VCALENDAR"));
    assert!(stdout.contains("Algorithms"));

    let output = run(
        &server,
        dir.path(),
        &[
            "--cookie",
            COOKIE,
            "--json",
            "timetable",
            "archive-raw",
            "--body",
            r#"{"id":"tt-fall-2025"}"#,
        ],
    )
    .await;
    assert_eq!(json_stdout(&output)["archived"], true);
}

#[tokio::test]
async fn auth_web_login_saves_cookie_and_unlocks_timetable() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");
    let snapshot = include_str!("../../dida365-api/tests/fixtures/timetable_sample.json");
    let username = "u@example.com";
    let password = "s3cret-pass";
    let signon_token = "web-token-123";

    Mock::given(method("POST"))
        .and(path("/api/v2/user/signon"))
        .and(query_param("wc", "true"))
        .and(query_param("remember", "true"))
        .and(header_regex(
            "user-agent",
            r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
        ))
        .and(header("origin", "https://dida365.com"))
        .and(header("referer", "https://dida365.com/signin"))
        .and(header_regex(
            "x-device",
            r#""platform":"web".*"version":8000"#,
        ))
        .and(body_partial_json(json!({
            "username": username,
            "password": password
        })))
        .respond_with(ok_json(json!({
            "token": signon_token,
            "userId": "u1",
            "username": username
        })))
        .mount(&server)
        .await;

    let output = run_stdin(
        &server,
        dir.path(),
        &format!("{password}\n"),
        &[
            "auth",
            "web-login",
            "--username",
            username,
            "--password-stdin",
        ],
    )
    .await;
    let stdout = assert_success(&output);
    assert!(stdout.contains("Web session established"));

    let config = std::fs::read_to_string(dir.path().join("config.toml")).expect("config");
    assert!(config.contains(&format!("cookie = \"{signon_token}\"")));
    let cookie_file = std::fs::read_to_string(dir.path().join("cookie")).expect("cookie file");
    assert_eq!(cookie_file.trim(), signon_token);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for path in [dir.path().join("config.toml"), dir.path().join("cookie")] {
            let mode = std::fs::metadata(&path)
                .expect("credential file should exist")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600, "cookie storage must be private");
        }
    }

    Mock::given(method("GET"))
        .and(path("/api/v1/course/timetable"))
        .and(header("cookie", format!("t={signon_token}")))
        .and(header_regex(
            "user-agent",
            r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
        ))
        .and(header("origin", "https://dida365.com"))
        .and(header("referer", "https://dida365.com/webapp/"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(snapshot, "application/json"))
        .mount(&server)
        .await;

    let stdout = assert_success(
        &run_anonymous(
            &server,
            dir.path(),
            &["timetable", "list", "--tz", "Asia/Shanghai"],
        )
        .await,
    );
    assert!(stdout.contains("2026-2027-1"));

    Mock::given(method("POST"))
        .and(path("/open/v1/preference"))
        .respond_with(ok_json(json!({"timeZone": "Asia/Shanghai"})))
        .mount(&server)
        .await;

    let status = json_stdout(&run(&server, dir.path(), &["--json", "auth", "status"]).await);
    assert_eq!(status["webAuthenticated"], true);
    assert!(
        status["timetableCount"].as_u64().unwrap_or(0) >= 1,
        "status should count the timetables fetched with the web cookie"
    );
}

#[tokio::test]
async fn completions_generate_a_shell_script() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    let output = run(&server, dir.path(), &["completions", "bash"]).await;
    let stdout = assert_success(&output);
    assert!(stdout.contains("dida365"));
    assert!(stdout.contains("complete"));
}

#[tokio::test]
async fn failures_exit_non_zero_with_actionable_messages() {
    let server = MockServer::start().await;
    let dir = TempDir::new().expect("tempdir");

    let output = run_anonymous(&server, dir.path(), &["task", "get", "p1", "t1"]).await;
    assert_failure(&output);
    assert!(stderr(&output).contains("missing access token"));

    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1/task/t1"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let output = run(&server, dir.path(), &["task", "get", "p1", "t1"]).await;
    assert_failure(&output);
    assert!(stderr(&output).contains("unauthorized"));

    Mock::given(method("GET"))
        .and(path("/open/v1/project/p1/task/t2"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    let output = run(&server, dir.path(), &["task", "get", "p1", "t2"]).await;
    assert_failure(&output);
    assert!(stderr(&output).contains("not found"));
}

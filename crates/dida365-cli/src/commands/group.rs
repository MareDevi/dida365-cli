//! Project group commands.

use dida365_api::endpoints::{
    create_project_group, delete_project_group, list_project_groups, update_project_group,
};
use dida365_api::models::{CreateProjectGroupRequest, OpenProjectGroup, UpdateProjectGroupRequest};

use crate::cli::GroupCommand;
use crate::context::RuntimeContext;
use crate::output::OutputFormat;

const GROUP_HEADERS: [&str; 5] = ["ID", "Name", "Sort order", "Show all", "View mode"];

/// Dispatch a project group subcommand.
pub async fn run(command: GroupCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        GroupCommand::List => list(ctx).await,
        GroupCommand::Create(args) => {
            let request = CreateProjectGroupRequest { name: args.name };
            create(ctx, &request).await
        }
        GroupCommand::Update(args) => {
            let request = UpdateProjectGroupRequest {
                name: Some(args.name),
            };
            update(ctx, &args.group_id, &request).await
        }
        GroupCommand::Delete(args) => delete(ctx, &args.group_id).await,
    }
}

async fn list(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let groups = list_project_groups(&client).await?;
    let rows: Vec<Vec<String>> = groups.iter().map(group_row).collect();
    ctx.output()
        .render_table_or_json(&groups, &GROUP_HEADERS, &rows)
}

async fn create(ctx: &RuntimeContext, request: &CreateProjectGroupRequest) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let group = create_project_group(&client, request).await?;
    render_group(ctx, &group)
}

async fn update(
    ctx: &RuntimeContext,
    group_id: &str,
    request: &UpdateProjectGroupRequest,
) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let group = update_project_group(&client, group_id, request).await?;
    render_group(ctx, &group)
}

async fn delete(ctx: &RuntimeContext, group_id: &str) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    delete_project_group(&client, group_id).await?;
    match ctx.output().format() {
        OutputFormat::Json | OutputFormat::Compact => ctx.output().json(&serde_json::json!({
            "deleted": true,
            "id": group_id,
        })),
        _ => ctx
            .output()
            .success(&format!("deleted project group {group_id}")),
    }
}

fn render_group(ctx: &RuntimeContext, group: &OpenProjectGroup) -> anyhow::Result<()> {
    match ctx.output().format() {
        OutputFormat::Json | OutputFormat::Compact => ctx.output().json(group),
        _ => ctx.output().kv(&group_kv(group)),
    }
}

fn group_row(group: &OpenProjectGroup) -> Vec<String> {
    vec![
        group.id.clone(),
        group.name.clone(),
        optional_number(group.sort_order),
        group.show_all.to_string(),
        optional_display(group.view_mode.map(|mode| mode.to_string())),
    ]
}

fn group_kv(group: &OpenProjectGroup) -> Vec<(String, String)> {
    vec![
        ("id".to_string(), group.id.clone()),
        ("name".to_string(), group.name.clone()),
        ("sortOrder".to_string(), optional_number(group.sort_order)),
        ("showAll".to_string(), group.show_all.to_string()),
        (
            "viewMode".to_string(),
            optional_display(group.view_mode.map(|mode| mode.to_string())),
        ),
    ]
}

fn optional_number(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_display(value: Option<String>) -> String {
    value.unwrap_or_else(|| "-".to_string())
}

//! Project commands.

use dida365_api::endpoints::{
    create_project, delete_project, get_project, get_project_data, get_project_members,
    list_projects, update_project,
};
use dida365_api::models::{
    CreateProjectRequest, Project, ProjectListQuery, ProjectMember, UpdateProjectRequest,
};

use crate::cli::{ProjectCommand, ProjectListArgs};
use crate::context::RuntimeContext;
use crate::output::OutputFormat;

const PROJECT_HEADERS: [&str; 9] = [
    "ID",
    "Name",
    "Color",
    "Sort order",
    "Closed",
    "Group",
    "View mode",
    "Permission",
    "Kind",
];

/// Dispatch a project subcommand.
pub async fn run(command: ProjectCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        ProjectCommand::List(args) => list(ctx, &args).await,
        ProjectCommand::Get(args) => show(ctx, &args.project_id).await,
        ProjectCommand::Data(args) => data(ctx, &args.project_id).await,
        ProjectCommand::Members(args) => members(ctx, &args.project_id).await,
        ProjectCommand::Create(args) => {
            let request = CreateProjectRequest {
                name: args.name,
                color: args.color,
                sort_order: args.sort_order,
                view_mode: args.view_mode.map(Into::into),
                kind: args.kind.map(Into::into),
            };
            create(ctx, &request).await
        }
        ProjectCommand::Update(args) => {
            let request = UpdateProjectRequest {
                name: args.name,
                color: args.color,
                sort_order: args.sort_order,
                view_mode: args.view_mode.map(Into::into),
                kind: args.kind.map(Into::into),
            };
            update(ctx, &args.project_id, &request).await
        }
        ProjectCommand::Delete(args) => delete(ctx, &args.project_id).await,
    }
}

async fn list(ctx: &RuntimeContext, args: &ProjectListArgs) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let query = ProjectListQuery {
        offset: args.offset,
        limit: args.limit,
    };
    let projects = list_projects(&client, &query).await?;
    let rows: Vec<Vec<String>> = projects.iter().map(project_row).collect();
    ctx.output()
        .render_table_or_json(&projects, &PROJECT_HEADERS, &rows)
}

async fn show(ctx: &RuntimeContext, project_id: &str) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let project = get_project(&client, project_id).await?;
    render_project(ctx, &project)
}

async fn data(ctx: &RuntimeContext, project_id: &str) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let data = get_project_data(&client, project_id).await?;
    let project_name = data
        .project
        .as_ref()
        .map(|project| project.name.clone())
        .unwrap_or_else(|| project_id.to_string());
    let rows = vec![vec![
        project_name,
        data.tasks.len().to_string(),
        data.columns.len().to_string(),
    ]];
    ctx.output()
        .render_table_or_json(&data, &["Project", "Tasks", "Columns"], &rows)
}

async fn members(ctx: &RuntimeContext, project_id: &str) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let members = get_project_members(&client, project_id).await?;
    let rows: Vec<Vec<String>> = members.iter().map(member_row).collect();
    ctx.output()
        .render_table_or_json(&members, &["Username", "Display name", "Self"], &rows)
}

async fn create(ctx: &RuntimeContext, request: &CreateProjectRequest) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let project = create_project(&client, request).await?;
    render_project(ctx, &project)
}

async fn update(
    ctx: &RuntimeContext,
    project_id: &str,
    request: &UpdateProjectRequest,
) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let project = update_project(&client, project_id, request).await?;
    render_project(ctx, &project)
}

async fn delete(ctx: &RuntimeContext, project_id: &str) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    delete_project(&client, project_id).await?;
    match ctx.output().format() {
        OutputFormat::Json | OutputFormat::Compact => ctx.output().json(&serde_json::json!({
            "deleted": true,
            "id": project_id,
        })),
        _ => ctx
            .output()
            .success(&format!("deleted project {project_id}")),
    }
}

fn render_project(ctx: &RuntimeContext, project: &Project) -> anyhow::Result<()> {
    match ctx.output().format() {
        OutputFormat::Json | OutputFormat::Compact => ctx.output().json(project),
        _ => ctx.output().kv(&project_kv(project)),
    }
}

fn project_row(project: &Project) -> Vec<String> {
    vec![
        project.id.clone(),
        project.name.clone(),
        optional(project.color.as_deref()),
        optional_number(project.sort_order),
        project.closed.to_string(),
        optional(project.group_id.as_deref()),
        optional_display(project.view_mode.map(|mode| mode.to_string())),
        optional(project.permission.as_deref()),
        optional_display(project.kind.map(|kind| kind.to_string())),
    ]
}

fn project_kv(project: &Project) -> Vec<(String, String)> {
    vec![
        ("id".to_string(), project.id.clone()),
        ("name".to_string(), project.name.clone()),
        ("color".to_string(), optional(project.color.as_deref())),
        ("sortOrder".to_string(), optional_number(project.sort_order)),
        ("closed".to_string(), project.closed.to_string()),
        ("groupId".to_string(), optional(project.group_id.as_deref())),
        (
            "viewMode".to_string(),
            optional_display(project.view_mode.map(|mode| mode.to_string())),
        ),
        (
            "permission".to_string(),
            optional(project.permission.as_deref()),
        ),
        (
            "kind".to_string(),
            optional_display(project.kind.map(|kind| kind.to_string())),
        ),
    ]
}

fn member_row(member: &ProjectMember) -> Vec<String> {
    vec![
        member.username.clone(),
        optional(member.display_name.as_deref()),
        member.self_member.to_string(),
    ]
}

fn optional(value: Option<&str>) -> String {
    value.unwrap_or("-").to_string()
}

fn optional_number(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn optional_display(value: Option<String>) -> String {
    value.unwrap_or_else(|| "-".to_string())
}

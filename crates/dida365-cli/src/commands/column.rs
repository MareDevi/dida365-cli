//! Project column commands.

use dida365_api::endpoints::{create_column, list_columns, update_column};
use dida365_api::models::{Column, CreateColumnRequest, UpdateColumnRequest};

use crate::cli::ColumnCommand;
use crate::context::RuntimeContext;
use crate::output::OutputFormat;

const COLUMN_HEADERS: [&str; 4] = ["ID", "Project", "Name", "Sort order"];

/// Dispatch a column subcommand.
pub async fn run(command: ColumnCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        ColumnCommand::List(args) => list(ctx, &args.project_id).await,
        ColumnCommand::Create(args) => {
            let request = CreateColumnRequest { name: args.name };
            create(ctx, &args.project_id, &request).await
        }
        ColumnCommand::Update(args) => {
            let request = UpdateColumnRequest {
                name: Some(args.name),
            };
            update(ctx, &args.project_id, &args.column_id, &request).await
        }
    }
}

async fn list(ctx: &RuntimeContext, project_id: &str) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let columns = list_columns(&client, project_id).await?;
    let rows: Vec<Vec<String>> = columns.iter().map(column_row).collect();
    ctx.output()
        .render_table_or_json(&columns, &COLUMN_HEADERS, &rows)
}

async fn create(
    ctx: &RuntimeContext,
    project_id: &str,
    request: &CreateColumnRequest,
) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let column = create_column(&client, project_id, request).await?;
    render_column(ctx, &column)
}

async fn update(
    ctx: &RuntimeContext,
    project_id: &str,
    column_id: &str,
    request: &UpdateColumnRequest,
) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let column = update_column(&client, project_id, column_id, request).await?;
    render_column(ctx, &column)
}

fn render_column(ctx: &RuntimeContext, column: &Column) -> anyhow::Result<()> {
    match ctx.output().format() {
        OutputFormat::Json | OutputFormat::Compact => ctx.output().json(column),
        _ => ctx.output().kv(&column_kv(column)),
    }
}

fn column_row(column: &Column) -> Vec<String> {
    vec![
        column.id.clone(),
        column.project_id.clone(),
        column.name.clone(),
        optional_number(column.sort_order),
    ]
}

fn column_kv(column: &Column) -> Vec<(String, String)> {
    vec![
        ("id".to_string(), column.id.clone()),
        ("projectId".to_string(), column.project_id.clone()),
        ("name".to_string(), column.name.clone()),
        ("sortOrder".to_string(), optional_number(column.sort_order)),
    ]
}

fn optional_number(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

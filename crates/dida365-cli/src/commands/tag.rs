//! Tag commands.

use dida365_api::endpoints::{create_tag, list_tags};
use dida365_api::models::{CreateTagRequest, OpenTag};

use crate::cli::TagCommand;
use crate::context::RuntimeContext;
use crate::output::OutputFormat;

const TAG_HEADERS: [&str; 6] = ["Name", "Label", "Sort order", "Color", "Parent", "Type"];

/// Dispatch a tag subcommand.
pub async fn run(command: TagCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        TagCommand::List => list(ctx).await,
        TagCommand::Create(args) => {
            let request = tag_request(args.name, args.label);
            create(ctx, &request).await
        }
    }
}

async fn list(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let tags = list_tags(&client).await?;
    let rows: Vec<Vec<String>> = tags.iter().map(tag_row).collect();
    ctx.output()
        .render_table_or_json(&tags, &TAG_HEADERS, &rows)
}

async fn create(ctx: &RuntimeContext, request: &CreateTagRequest) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let tag = create_tag(&client, request).await?;
    match ctx.output().format() {
        OutputFormat::Json | OutputFormat::Compact => ctx.output().json(&tag),
        _ => ctx.output().kv(&tag_kv(&tag)),
    }
}

/// Normalize a tag name and default the label to its trimmed original form.
fn tag_request(name: String, label: Option<String>) -> CreateTagRequest {
    let trimmed = name.trim();
    let normalized = trimmed.to_lowercase();
    CreateTagRequest {
        name: normalized,
        label: label.unwrap_or_else(|| trimmed.to_string()),
    }
}

fn tag_row(tag: &OpenTag) -> Vec<String> {
    vec![
        tag.name.clone(),
        tag.label.clone(),
        optional_number(tag.sort_order),
        optional(tag.color.as_deref()),
        optional(tag.parent.as_deref()),
        optional_display(tag.tag_type.map(|tag_type| tag_type.to_string())),
    ]
}

fn tag_kv(tag: &OpenTag) -> Vec<(String, String)> {
    vec![
        ("name".to_string(), tag.name.clone()),
        ("label".to_string(), tag.label.clone()),
        ("sortOrder".to_string(), optional_number(tag.sort_order)),
        ("color".to_string(), optional(tag.color.as_deref())),
        ("parent".to_string(), optional(tag.parent.as_deref())),
        (
            "type".to_string(),
            optional_display(tag.tag_type.map(|tag_type| tag_type.to_string())),
        ),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_request_defaults_label_to_trimmed_name() {
        let request = tag_request(" Urgent ".to_string(), None);
        assert_eq!(request.name, "urgent");
        assert_eq!(request.label, "Urgent");

        let request = tag_request("urgent".to_string(), Some("Urgent".to_string()));
        assert_eq!(request.name, "urgent");
        assert_eq!(request.label, "Urgent");
    }
}

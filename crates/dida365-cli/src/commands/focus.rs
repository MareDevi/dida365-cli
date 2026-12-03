//! Focus commands.

use dida365_api::endpoints::{create_focus, delete_focus, get_focus, list_focuses};
use dida365_api::models::{
    CreateFocusRequest, FocusListQuery, FocusType, OpenFocus, normalize_dida_datetime,
};

use crate::cli::{FocusCommand, FocusDeleteArgs, FocusGetArgs, FocusListArgs};
use crate::commands::{opt_num, opt_str};
use crate::context::RuntimeContext;
use crate::output::OutputFormat;

/// Dispatch a focus subcommand.
pub async fn run(command: FocusCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        FocusCommand::Get(args) => get(args, ctx).await,
        FocusCommand::List(args) => list(args, ctx).await,
        FocusCommand::Create(args) => create(args, ctx).await,
        FocusCommand::Delete(args) => delete(args, ctx).await,
    }
}

async fn get(args: FocusGetArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let focus = get_focus(&client, &args.focus_id, args.focus_type.into()).await?;
    render_focus(ctx, &focus)
}

async fn list(args: FocusListArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let from = normalize_dida_datetime(&args.from)?;
    let to = normalize_dida_datetime(&args.to)?;

    let mut focuses = Vec::new();
    for focus_type in args.focus_type.focus_types() {
        let query = FocusListQuery {
            from: from.clone(),
            to: to.clone(),
            focus_type,
        };
        focuses.extend(list_focuses(&client, &query).await?);
    }
    focuses.sort_by(|left, right| left.start_time.cmp(&right.start_time));

    let rows: Vec<Vec<String>> = focuses
        .iter()
        .map(|focus| {
            vec![
                focus.id.clone(),
                focus_type_label(focus.focus_type),
                opt_str(&focus.task_id),
                opt_str(&focus.start_time),
                opt_str(&focus.end_time),
                opt_num(focus.duration),
                opt_str(&focus.note),
            ]
        })
        .collect();
    let headers = ["ID", "Type", "Task", "Start", "End", "Duration", "Note"];
    ctx.output().render_table_or_json(&focuses, &headers, &rows)
}

async fn create(args: crate::cli::FocusCreateArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let request = CreateFocusRequest {
        focus_type: args.focus_type.into(),
        task_id: args.task,
        note: args.note,
        start_time: args
            .start
            .as_deref()
            .map(normalize_dida_datetime)
            .transpose()?,
        end_time: args
            .end
            .as_deref()
            .map(normalize_dida_datetime)
            .transpose()?,
        pause_duration: args.pause,
        duration: args.duration,
        relation_type: args.relation,
    };
    let focus = create_focus(&client, &request).await?;
    render_focus(ctx, &focus)
}

async fn delete(args: FocusDeleteArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let focus = delete_focus(&client, &args.focus_id, args.focus_type.into()).await?;
    render_focus(ctx, &focus)
}

fn render_focus(ctx: &RuntimeContext, focus: &OpenFocus) -> anyhow::Result<()> {
    if matches!(
        ctx.output().format(),
        OutputFormat::Json | OutputFormat::Compact
    ) {
        return ctx.output().json(focus);
    }
    let rows = vec![
        ("ID".to_string(), focus.id.clone()),
        ("Type".to_string(), focus_type_label(focus.focus_type)),
        ("Task".to_string(), opt_str(&focus.task_id)),
        ("Note".to_string(), opt_str(&focus.note)),
        ("Status".to_string(), opt_num(focus.status)),
        ("Start".to_string(), opt_str(&focus.start_time)),
        ("End".to_string(), opt_str(&focus.end_time)),
        ("Duration".to_string(), opt_num(focus.duration)),
        ("Pause".to_string(), opt_num(focus.pause_duration)),
        ("Adjust".to_string(), opt_num(focus.adjust_time)),
        ("Added".to_string(), opt_num(focus.added)),
        ("Created".to_string(), opt_str(&focus.created_time)),
        ("Modified".to_string(), opt_str(&focus.modified_time)),
    ];
    ctx.output().kv(&rows)
}

fn focus_type_label(focus_type: Option<FocusType>) -> String {
    focus_type.map_or_else(|| "-".to_string(), |focus_type| focus_type.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_focus_types() {
        assert_eq!(focus_type_label(Some(FocusType::Pomodoro)), "pomodoro");
        assert_eq!(focus_type_label(Some(FocusType::Timing)), "timing");
        assert_eq!(focus_type_label(None), "-");
    }
}

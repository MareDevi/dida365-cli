//! Preference commands.

use dida365_api::endpoints::get_preferences;

use crate::cli::PreferenceCommand;
use crate::context::RuntimeContext;

/// Dispatch a preference subcommand.
pub async fn run(command: PreferenceCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        PreferenceCommand::Get => get(ctx).await,
    }
}

async fn get(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let preference = get_preferences(&client).await?;
    let time_zone = preference
        .time_zone
        .clone()
        .unwrap_or_else(|| "unknown".to_string());
    ctx.output()
        .render_table_or_json(&preference, &["Time zone"], &[vec![time_zone]])?;
    Ok(())
}

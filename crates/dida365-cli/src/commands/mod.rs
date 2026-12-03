//! Command dispatch.

pub mod auth;
pub mod column;
pub mod completions;
pub mod countdown;
pub mod focus;
pub mod group;
pub mod habit;
pub mod preference;
pub mod project;
pub mod tag;
pub mod task;
pub mod timetable;

use crate::cli::{
    AuthArgs, Commands, CountdownArgs, FocusArgs, PreferenceArgs, TaskArgs, TimetableArgs,
};
use crate::context::RuntimeContext;

/// Dispatch a parsed command.
pub async fn run(command: Commands, ctx: &mut RuntimeContext) -> anyhow::Result<()> {
    match command {
        Commands::Auth(AuthArgs { command }) => auth::run(command, ctx).await,
        Commands::Preference(PreferenceArgs { command }) => preference::run(command, ctx).await,
        Commands::Task(TaskArgs { command }) => task::run(command, ctx).await,
        Commands::Project(args) => project::run(args.command, ctx).await,
        Commands::Group(args) => group::run(args.command, ctx).await,
        Commands::Column(args) => column::run(args.command, ctx).await,
        Commands::Tag(args) => tag::run(args.command, ctx).await,
        Commands::Focus(FocusArgs { command }) => focus::run(command, ctx).await,
        Commands::Countdown(CountdownArgs { command }) => countdown::run(command, ctx).await,
        Commands::Habit(args) => habit::run(args.command, ctx).await,
        Commands::Timetable(TimetableArgs { command }) => timetable::run(command, ctx).await,
        Commands::Completions(args) => completions::run(args),
    }
}

/// Render an optional string field, `-` when absent.
pub(crate) fn opt_str(value: &Option<String>) -> String {
    value.clone().unwrap_or_else(|| "-".to_string())
}

/// Render an optional scalar field, `-` when absent.
pub(crate) fn opt_num<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_string(), |value| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_fields_render_dashes() {
        assert_eq!(opt_str(&None), "-");
        assert_eq!(opt_str(&Some("value".to_string())), "value");
        assert_eq!(opt_num(None::<i32>), "-");
        assert_eq!(opt_num(Some(42)), "42");
        assert_eq!(opt_num(Some(true)), "true");
    }
}

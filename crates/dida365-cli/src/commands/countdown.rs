//! Countdown commands.

use dida365_api::endpoints::list_countdowns;
use dida365_api::models::{days_from_today, format_date_stamp};

use crate::cli::CountdownCommand;
use crate::commands::{opt_num, opt_str};
use crate::context::RuntimeContext;

/// Dispatch a countdown subcommand.
pub async fn run(command: CountdownCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        CountdownCommand::List => list(ctx).await,
    }
}

async fn list(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let countdowns = list_countdowns(&client).await?;

    let mut rows = Vec::with_capacity(countdowns.len());
    for countdown in &countdowns {
        let (date, days) = date_columns(countdown.date);
        rows.push(vec![
            countdown.id.clone(),
            opt_str(&countdown.name),
            date,
            days,
            opt_num(countdown.countdown_type),
            opt_str(&countdown.color),
            opt_str(&countdown.remark),
            opt_str(&countdown.repeat_flag),
        ]);
    }

    let headers = [
        "ID", "Name", "Date", "Days", "Type", "Color", "Remark", "Repeat",
    ];
    ctx.output()
        .render_table_or_json(&countdowns, &headers, &rows)
}

/// Friendly date and relative days for a countdown stamp.
///
/// Unparseable or zero stamps fall back to the raw stamp and `-` instead of
/// aborting the whole list.
fn date_columns(stamp: Option<i32>) -> (String, String) {
    match stamp {
        Some(stamp) => match (format_date_stamp(stamp), days_from_today(stamp)) {
            (Ok(date), Ok(days)) => (date, days.to_string()),
            _ => (stamp.to_string(), "-".to_string()),
        },
        None => ("-".to_string(), "-".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_countdown_dates_and_relative_days() {
        let (date, days) = date_columns(Some(20000101));
        assert_eq!(date, "2000-01-01");
        let days: i64 = days.parse().expect("relative days");
        assert!(days < 0, "2000-01-01 is in the past");
    }

    #[test]
    fn unparseable_stamps_fall_back_to_raw_value() {
        assert_eq!(date_columns(Some(0)), ("0".to_string(), "-".to_string()));
        assert_eq!(
            date_columns(Some(20261301)),
            ("20261301".to_string(), "-".to_string())
        );
        assert_eq!(date_columns(None), ("-".to_string(), "-".to_string()));
    }
}

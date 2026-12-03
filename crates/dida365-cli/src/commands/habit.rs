//! Habit commands.

use dida365_api::endpoints::{
    create_habit, get_habit, list_habit_checkins, list_habit_sections, list_habits, update_habit,
    upsert_habit_checkin,
};
use dida365_api::models::{
    CreateHabitRequest, HabitCheckinsQuery, OpenHabit, OpenHabitCheckin, UpdateHabitRequest,
    UpsertHabitCheckinRequest, normalize_dida_datetime, parse_date_stamp,
};

use crate::cli::{
    HabitCheckinArgs, HabitCheckinsArgs, HabitCommand, HabitCreateArgs, HabitGetArgs,
    HabitUpdateArgs,
};
use crate::commands::{opt_num, opt_str};
use crate::context::RuntimeContext;
use crate::output::OutputFormat;

/// Dispatch a habit subcommand.
pub async fn run(command: HabitCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        HabitCommand::List => list(ctx).await,
        HabitCommand::Get(args) => get(args, ctx).await,
        HabitCommand::Sections => sections(ctx).await,
        HabitCommand::Create(args) => create(args, ctx).await,
        HabitCommand::Update(args) => update(args, ctx).await,
        HabitCommand::Checkin(args) => checkin(args, ctx).await,
        HabitCommand::Checkins(args) => checkins(args, ctx).await,
    }
}

async fn list(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let habits = list_habits(&client).await?;
    let rows: Vec<Vec<String>> = habits.iter().map(habit_row).collect();
    let headers = [
        "ID",
        "Name",
        "Type",
        "Goal",
        "Unit",
        "Section",
        "Check-ins",
        "Status",
    ];
    ctx.output().render_table_or_json(&habits, &headers, &rows)
}

async fn get(args: HabitGetArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let habit = get_habit(&client, &args.habit_id).await?;
    render_habit(ctx, &habit)
}

async fn sections(ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let sections = list_habit_sections(&client).await?;
    let rows: Vec<Vec<String>> = sections
        .iter()
        .map(|section| {
            vec![
                section.id.clone(),
                section.name.clone(),
                opt_num(section.sort_order),
            ]
        })
        .collect();
    let headers = ["ID", "Name", "Sort order"];
    ctx.output()
        .render_table_or_json(&sections, &headers, &rows)
}

async fn create(args: HabitCreateArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let request = CreateHabitRequest {
        name: args.name,
        icon_res: args.fields.icon,
        color: args.fields.color,
        sort_order: args.fields.sort_order,
        status: args.fields.status,
        encouragement: args.fields.encouragement,
        habit_type: args.fields.habit_type,
        goal: args.fields.goal,
        step: args.fields.step,
        unit: args.fields.unit,
        repeat_rule: args.fields.repeat_rule,
        reminders: args.fields.reminders,
        record_enable: args.fields.record_enable,
        section_id: args.fields.section_id,
        target_days: args.fields.target_days,
        target_start_date: parse_optional_stamp(&args.fields.target_start_date)?,
        completed_cycles: args.fields.completed_cycles,
        ex_dates: args.fields.ex_dates,
        style: args.fields.style,
    };
    let habit = create_habit(&client, &request).await?;
    render_habit(ctx, &habit)
}

async fn update(args: HabitUpdateArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let fields = args.fields;
    let request = UpdateHabitRequest {
        name: args.name,
        icon_res: fields.icon,
        color: fields.color,
        sort_order: fields.sort_order,
        status: fields.status,
        encouragement: fields.encouragement,
        habit_type: fields.habit_type,
        goal: fields.goal,
        step: fields.step,
        unit: fields.unit,
        repeat_rule: fields.repeat_rule,
        reminders: optional_list(fields.reminders),
        record_enable: fields.record_enable,
        section_id: fields.section_id,
        target_days: fields.target_days,
        target_start_date: parse_optional_stamp(&fields.target_start_date)?,
        completed_cycles: fields.completed_cycles,
        ex_dates: optional_list(fields.ex_dates),
        style: fields.style,
    };
    let habit = update_habit(&client, &args.habit_id, &request).await?;
    render_habit(ctx, &habit)
}

async fn checkin(args: HabitCheckinArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let request = UpsertHabitCheckinRequest {
        stamp: parse_date_stamp(&args.date)?,
        time: args
            .time
            .as_deref()
            .map(normalize_dida_datetime)
            .transpose()?,
        op_time: args
            .op_time
            .as_deref()
            .map(normalize_dida_datetime)
            .transpose()?,
        value: args.value,
        goal: args.goal,
        status: args.status,
    };
    let checkin = upsert_habit_checkin(&client, &args.habit_id, &request).await?;
    render_checkin(ctx, &checkin)
}

async fn checkins(args: HabitCheckinsArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let client = ctx.open_client()?;
    let habit_ids: Vec<String> = args
        .habits
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect();
    let query = HabitCheckinsQuery {
        habit_ids,
        from: parse_date_stamp(&args.from)?,
        to: parse_date_stamp(&args.to)?,
    };
    let checkins = list_habit_checkins(&client, &query).await?;

    let mut rows = Vec::new();
    for checkin in &checkins {
        for entry in &checkin.checkins {
            rows.push(vec![
                checkin.habit_id.clone(),
                opt_num(checkin.year),
                entry.stamp.to_string(),
                opt_num(entry.value),
                opt_num(entry.goal),
                opt_num(entry.status),
            ]);
        }
    }
    let headers = ["Habit", "Year", "Stamp", "Value", "Goal", "Status"];
    ctx.output()
        .render_table_or_json(&checkins, &headers, &rows)
}

fn habit_row(habit: &OpenHabit) -> Vec<String> {
    vec![
        habit.id.clone(),
        habit.name.clone(),
        opt_str(&habit.habit_type),
        opt_num(habit.goal),
        opt_str(&habit.unit),
        opt_str(&habit.section_id),
        opt_num(habit.total_check_ins),
        opt_num(habit.status),
    ]
}

fn render_habit(ctx: &RuntimeContext, habit: &OpenHabit) -> anyhow::Result<()> {
    if matches!(
        ctx.output().format(),
        OutputFormat::Json | OutputFormat::Compact
    ) {
        return ctx.output().json(habit);
    }
    let rows = vec![
        ("ID".to_string(), habit.id.clone()),
        ("Name".to_string(), habit.name.clone()),
        ("Type".to_string(), opt_str(&habit.habit_type)),
        ("Icon".to_string(), opt_str(&habit.icon_res)),
        ("Color".to_string(), opt_str(&habit.color)),
        ("Sort order".to_string(), opt_num(habit.sort_order)),
        ("Status".to_string(), opt_num(habit.status)),
        ("Encouragement".to_string(), opt_str(&habit.encouragement)),
        ("Check-ins".to_string(), opt_num(habit.total_check_ins)),
        ("Goal".to_string(), opt_num(habit.goal)),
        ("Step".to_string(), opt_num(habit.step)),
        ("Unit".to_string(), opt_str(&habit.unit)),
        ("Repeat".to_string(), opt_str(&habit.repeat_rule)),
        ("Reminders".to_string(), join_or_dash(&habit.reminders)),
        ("Record enable".to_string(), opt_num(habit.record_enable)),
        ("Section".to_string(), opt_str(&habit.section_id)),
        ("Target days".to_string(), opt_num(habit.target_days)),
        ("Target start".to_string(), opt_num(habit.target_start_date)),
        (
            "Completed cycles".to_string(),
            opt_num(habit.completed_cycles),
        ),
        ("Ex dates".to_string(), join_or_dash(&habit.ex_dates)),
        ("Style".to_string(), opt_num(habit.style)),
        ("Created".to_string(), opt_str(&habit.created_time)),
        ("Modified".to_string(), opt_str(&habit.modified_time)),
        ("Archived".to_string(), opt_str(&habit.archived_time)),
    ];
    ctx.output().kv(&rows)
}

fn render_checkin(ctx: &RuntimeContext, checkin: &OpenHabitCheckin) -> anyhow::Result<()> {
    if matches!(
        ctx.output().format(),
        OutputFormat::Json | OutputFormat::Compact
    ) {
        return ctx.output().json(checkin);
    }
    let last = checkin.checkins.last();
    let rows = vec![
        ("ID".to_string(), opt_str(&checkin.id)),
        ("Habit".to_string(), checkin.habit_id.clone()),
        ("Year".to_string(), opt_num(checkin.year)),
        ("Check-ins".to_string(), checkin.checkins.len().to_string()),
        (
            "Last stamp".to_string(),
            opt_num(last.map(|entry| entry.stamp)),
        ),
        (
            "Last value".to_string(),
            opt_num(last.and_then(|entry| entry.value)),
        ),
        (
            "Last goal".to_string(),
            opt_num(last.and_then(|entry| entry.goal)),
        ),
        (
            "Last status".to_string(),
            opt_num(last.and_then(|entry| entry.status)),
        ),
        ("Created".to_string(), opt_str(&checkin.created_time)),
        ("Modified".to_string(), opt_str(&checkin.modified_time)),
    ];
    ctx.output().kv(&rows)
}

fn parse_optional_stamp(value: &Option<String>) -> anyhow::Result<Option<i32>> {
    value
        .as_deref()
        .map(parse_date_stamp)
        .transpose()
        .map_err(Into::into)
}

fn optional_list(values: Vec<String>) -> Option<Vec<String>> {
    if values.is_empty() {
        None
    } else {
        Some(values)
    }
}

fn join_or_dash(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::HabitFieldsArgs;

    #[test]
    fn parses_optional_date_stamps() {
        assert_eq!(
            parse_optional_stamp(&Some("2026-04-07".to_string())).expect("stamp"),
            Some(20260407)
        );
        assert_eq!(parse_optional_stamp(&None).expect("none"), None);
        assert!(parse_optional_stamp(&Some("nope".to_string())).is_err());
    }

    #[test]
    fn empty_lists_stay_absent_on_update() {
        assert_eq!(optional_list(Vec::new()), None);
        assert_eq!(
            optional_list(vec!["-30M".to_string()]),
            Some(vec!["-30M".to_string()])
        );
        assert_eq!(join_or_dash(&[]), "-");
        assert_eq!(join_or_dash(&["a".to_string(), "b".to_string()]), "a,b");
    }

    #[test]
    fn habit_fields_are_arg_parsed() {
        use clap::Parser;

        use crate::cli::Cli;

        let cli = Cli::try_parse_from([
            "dida365",
            "habit",
            "create",
            "--name",
            "Read",
            "--icon",
            "habit_reading",
            "--color",
            "#4D8CF5",
            "--sort-order",
            "1",
            "--status",
            "0",
            "--encouragement",
            "Keep going",
            "--type",
            "Boolean",
            "--goal",
            "1",
            "--step",
            "0.5",
            "--unit",
            "Count",
            "--repeat",
            "RRULE:FREQ=DAILY;INTERVAL=1",
            "--reminder",
            "-30M",
            "--record-enable",
            "--section",
            "section-1",
            "--target-days",
            "30",
            "--target-start",
            "2026-04-07",
            "--completed-cycles",
            "2",
            "--ex-date",
            "20260408",
            "--style",
            "3",
        ])
        .expect("valid habit create");

        let crate::cli::Commands::Habit(boxed) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Create(args) = boxed.command else {
            panic!("expected habit create");
        };
        assert_eq!(args.name, "Read");
        let fields: HabitFieldsArgs = args.fields;
        assert_eq!(fields.icon.as_deref(), Some("habit_reading"));
        assert_eq!(fields.reminders, vec!["-30M"]);
        assert_eq!(fields.record_enable, Some(true));
        assert_eq!(fields.target_start_date.as_deref(), Some("2026-04-07"));
        assert_eq!(fields.ex_dates, vec!["20260408"]);
    }
}

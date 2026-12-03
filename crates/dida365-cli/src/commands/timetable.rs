//! Course timetable commands.

use std::io::Read;

use dida365_api::endpoints::timetable::jiff;
use dida365_api::endpoints::{
    all_occurrences, export_ics, list_archived_timetables, list_timetables, occurrences_for_date,
    occurrences_for_week, parse_time_zone, post_archived_raw, resolve_timetable,
    semester_start_date, week_number_for_date,
};
use dida365_api::models::{Timetable, TimetableOccurrence};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{ToSpan, Zoned};

use crate::cli::{
    TimetableArchiveRawArgs, TimetableCommand, TimetableDateArgs, TimetableExportIcsArgs,
    TimetableListArgs, TimetableShowArgs, TimetableTodayArgs, TimetableWeekArgs,
};
use crate::context::RuntimeContext;

const OCCURRENCE_HEADERS: &[&str] = &[
    "Date", "Weekday", "Week", "Lessons", "Time", "Course", "Room", "Teacher",
];

/// Dispatch a timetable subcommand.
pub async fn run(command: TimetableCommand, ctx: &RuntimeContext) -> anyhow::Result<()> {
    match command {
        TimetableCommand::List(args) => list(args, ctx).await,
        TimetableCommand::Show(args) => show(args, ctx).await,
        TimetableCommand::Today(args) => today(args, ctx).await,
        TimetableCommand::Date(args) => date(args, ctx).await,
        TimetableCommand::Week(args) => week(args, ctx).await,
        TimetableCommand::ExportIcs(args) => export(args, ctx).await,
        TimetableCommand::ArchiveRaw(args) => archive_raw(args, ctx).await,
    }
}

async fn list(args: TimetableListArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let time_zone = parse_time_zone(args.tz.as_deref())?;
    let client = ctx.web_client()?;
    let timetables = if args.archived {
        list_archived_timetables(&client).await?
    } else {
        list_timetables(&client).await?
    };

    let today = today_in(&time_zone);
    let timetables: Vec<Timetable> = if args.current {
        timetables
            .into_iter()
            .filter(|timetable| covers(timetable, today, &time_zone))
            .collect()
    } else {
        timetables
    };

    let mut rows = Vec::with_capacity(timetables.len());
    for timetable in &timetables {
        let start = semester_start_date(timetable, &time_zone)
            .map(|date| date.strftime("%Y-%m-%d").to_string())
            .unwrap_or_else(|_| timetable.start_date.clone());
        rows.push(vec![
            timetable.id.clone(),
            timetable.name.clone(),
            start,
            timetable
                .week_count
                .map(|weeks| weeks.to_string())
                .unwrap_or_default(),
            timetable.courses.len().to_string(),
        ]);
    }

    ctx.output().render_table_or_json(
        &timetables,
        &["ID", "Name", "Start", "Weeks", "Courses"],
        &rows,
    )
}

async fn show(args: TimetableShowArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let time_zone = parse_time_zone(args.tz.as_deref())?;
    let timetable = load_timetable(ctx, args.id_or_name.as_deref(), &time_zone).await?;

    let occurrences = match args.week {
        Some(week) => occurrences_for_week(&timetable, week, &time_zone, !args.no_dedup)?,
        None => all_occurrences(&timetable, &time_zone, !args.no_dedup)?,
    };
    render_occurrences(ctx, &occurrences)
}

async fn today(args: TimetableTodayArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let time_zone = parse_time_zone(args.tz.as_deref())?;
    let timetable = load_timetable(ctx, args.timetable.as_deref(), &time_zone).await?;
    let date = today_in(&time_zone);
    let occurrences = occurrences_for_date(&timetable, date, &time_zone, !args.no_dedup)?;
    render_occurrences(ctx, &occurrences)
}

async fn date(args: TimetableDateArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let time_zone = parse_time_zone(args.tz.as_deref())?;
    let date = Date::strptime("%Y-%m-%d", &args.date)
        .map_err(|error| anyhow::anyhow!("invalid date `{}`: {error}", args.date))?;
    let timetable = load_timetable(ctx, args.timetable.as_deref(), &time_zone).await?;
    let occurrences = occurrences_for_date(&timetable, date, &time_zone, !args.no_dedup)?;
    render_occurrences(ctx, &occurrences)
}

async fn week(args: TimetableWeekArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let time_zone = parse_time_zone(args.tz.as_deref())?;
    let timetable = load_timetable(ctx, args.timetable.as_deref(), &time_zone).await?;
    let week = match args.week {
        Some(week) => week,
        None => week_number_for_date(&timetable, today_in(&time_zone), &time_zone)?
            .ok_or_else(|| anyhow::anyhow!("today is outside the timetable's weeks"))?,
    };
    let occurrences = occurrences_for_week(&timetable, week, &time_zone, !args.no_dedup)?;
    render_occurrences(ctx, &occurrences)
}

async fn export(args: TimetableExportIcsArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let time_zone = parse_time_zone(args.tz.as_deref())?;
    let timetable = load_timetable(ctx, args.id_or_name.as_deref(), &time_zone).await?;
    let ics = export_ics(&timetable, &time_zone, !args.no_dedup)?;

    match args.output {
        Some(path) => {
            std::fs::write(&path, ics.as_bytes())?;
            ctx.output().success(&format!("wrote {path}"))
        }
        None => {
            print!("{ics}");
            Ok(())
        }
    }
}

async fn archive_raw(args: TimetableArchiveRawArgs, ctx: &RuntimeContext) -> anyhow::Result<()> {
    let body = read_body(args.body, args.file)?;
    let value: serde_json::Value = serde_json::from_str(&body)
        .map_err(|error| anyhow::anyhow!("invalid JSON body: {error}"))?;
    let client = ctx.web_client()?;
    let response = post_archived_raw(&client, &value).await?;
    ctx.output().json(&response)
}

fn read_body(body: Option<String>, file: Option<String>) -> anyhow::Result<String> {
    match (body, file) {
        (Some(body), _) => Ok(body),
        (None, Some(file)) if file == "-" => {
            let mut body = String::new();
            std::io::stdin().read_to_string(&mut body)?;
            Ok(body)
        }
        (None, Some(file)) => std::fs::read_to_string(&file)
            .map_err(|error| anyhow::anyhow!("failed to read `{file}`: {error}")),
        (None, None) => anyhow::bail!("either --body or --file is required"),
    }
}

async fn load_timetable(
    ctx: &RuntimeContext,
    selector: Option<&str>,
    time_zone: &TimeZone,
) -> anyhow::Result<Timetable> {
    let client = ctx.web_client()?;
    let timetables = list_timetables(&client).await?;
    let reference = today_in(time_zone);
    resolve_timetable(&timetables, selector, reference, time_zone)?
        .cloned()
        .ok_or_else(|| match selector {
            Some(selector) => anyhow::anyhow!("timetable `{selector}` not found"),
            None => anyhow::anyhow!("no timetable found"),
        })
}

fn render_occurrences(
    ctx: &RuntimeContext,
    occurrences: &[TimetableOccurrence],
) -> anyhow::Result<()> {
    ctx.output().render_table_or_json(
        occurrences,
        OCCURRENCE_HEADERS,
        &occurrence_rows(occurrences),
    )
}

fn occurrence_rows(occurrences: &[TimetableOccurrence]) -> Vec<Vec<String>> {
    occurrences
        .iter()
        .map(|occurrence| {
            let time = match (&occurrence.start_time, &occurrence.end_time) {
                (Some(start), Some(end)) => format!("{start}-{end}"),
                (Some(start), None) => start.clone(),
                (None, Some(end)) => format!("-{end}"),
                (None, None) => "-".to_string(),
            };
            vec![
                occurrence.date.clone(),
                occurrence.weekday.to_string(),
                occurrence.week.to_string(),
                format!("{}-{}", occurrence.start_lesson, occurrence.end_lesson),
                time,
                occurrence.course_name.clone(),
                occurrence.room.clone().unwrap_or_default(),
                occurrence.teacher.clone().unwrap_or_default(),
            ]
        })
        .collect()
}

fn today_in(time_zone: &TimeZone) -> Date {
    Zoned::now().with_time_zone(time_zone.clone()).date()
}

fn covers(timetable: &Timetable, date: Date, time_zone: &TimeZone) -> bool {
    let Ok(start) = semester_start_date(timetable, time_zone) else {
        return false;
    };
    if date < start {
        return false;
    }
    match timetable.week_count {
        Some(weeks) => start
            .checked_add(ToSpan::weeks(i64::from(weeks)))
            .map_or(true, |end| date < end),
        None => true,
    }
}

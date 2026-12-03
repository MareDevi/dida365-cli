//! Course timetable endpoints and the local schedule engine.

use std::borrow::Cow;

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};

/// Re-exported so downstream crates can name the time types shared by this
/// module's engine without depending on `jiff` directly.
pub use jiff;

use crate::client::WebSessionClient;
use crate::error::DidaError;
use crate::models::common::parse_dida_datetime;
use crate::models::timetable::{Course, CourseItem, Timetable, TimetableOccurrence};

/// List all non-archived timetables.
pub async fn list_timetables(client: &WebSessionClient) -> Result<Vec<Timetable>, DidaError> {
    client.get_json("/api/v1/course/timetable").await
}

/// Fetch one timetable by id.
///
/// The server ignores the id in the path and returns the full array, so the
/// response is filtered on the client.
pub async fn get_timetable_by_id(
    client: &WebSessionClient,
    timetable_id: &str,
) -> Result<Option<Timetable>, DidaError> {
    if timetable_id.trim().is_empty() {
        return Err(DidaError::InvalidInput(
            "timetable id must not be blank".to_string(),
        ));
    }
    let timetables: Vec<Timetable> = client
        .get_json(&format!("/api/v1/course/timetable/{timetable_id}"))
        .await?;
    Ok(timetables.into_iter().find(|tt| tt.id == timetable_id))
}

/// List archived timetables.
pub async fn list_archived_timetables(
    client: &WebSessionClient,
) -> Result<Vec<Timetable>, DidaError> {
    client.get_json("/api/v1/course/archived").await
}

/// Post an arbitrary body to the archive endpoint and return the raw response.
pub async fn post_archived_raw(
    client: &WebSessionClient,
    body: &serde_json::Value,
) -> Result<serde_json::Value, DidaError> {
    client.post_raw_json("/api/v1/course/archived", body).await
}

/// Resolve a time zone by IANA name, falling back to the system time zone.
pub fn parse_time_zone(time_zone_name: Option<&str>) -> Result<TimeZone, DidaError> {
    match time_zone_name {
        Some(name) if !name.trim().is_empty() => {
            let name = name.trim();
            TimeZone::get(name).map_err(|error| {
                DidaError::InvalidInput(format!("unknown time zone `{name}`: {error}"))
            })
        }
        _ => Ok(TimeZone::system()),
    }
}

/// Date of week 1 Monday, in the target time zone.
pub fn semester_start_date(timetable: &Timetable, time_zone: &TimeZone) -> Result<Date, DidaError> {
    let start = parse_dida_datetime(&timetable.start_date)?;
    Ok(start.timestamp().to_zoned(time_zone.clone()).date())
}

/// Pick a timetable by id or name, or the one covering `reference_date`.
pub fn resolve_timetable<'a>(
    timetables: &'a [Timetable],
    selector: Option<&str>,
    reference_date: Date,
    time_zone: &TimeZone,
) -> Result<Option<&'a Timetable>, DidaError> {
    if let Some(selector) = selector {
        let selector = selector.trim();
        if let Some(timetable) = timetables.iter().find(|tt| tt.id == selector) {
            return Ok(Some(timetable));
        }
        if let Some(timetable) = timetables.iter().find(|tt| tt.name == selector) {
            return Ok(Some(timetable));
        }
        let selector = selector.to_lowercase();
        return Ok(timetables
            .iter()
            .find(|tt| tt.name.to_lowercase() == selector));
    }

    let mut active: Option<(&Timetable, Date)> = None;
    let mut latest: Option<(&Timetable, Date)> = None;
    for timetable in timetables {
        let start = semester_start_date(timetable, time_zone)?;
        if latest.is_none_or(|(_, latest_start)| start > latest_start) {
            latest = Some((timetable, start));
        }
        let covers = match timetable.week_count {
            Some(week_count) => {
                let end = start
                    .checked_add(ToSpan::weeks(i64::from(week_count)))
                    .map_err(invalid)?;
                reference_date >= start && reference_date < end
            }
            None => reference_date >= start,
        };
        if covers && active.is_none_or(|(_, active_start)| start > active_start) {
            active = Some((timetable, start));
        }
    }

    Ok(active.or(latest).map(|(timetable, _)| timetable))
}

/// 1-based week number of `date`, or `None` when it falls outside the semester.
pub fn week_number_for_date(
    timetable: &Timetable,
    date: Date,
    time_zone: &TimeZone,
) -> Result<Option<u32>, DidaError> {
    let start = semester_start_date(timetable, time_zone)?;
    let days = end_of_day_offset(start, date);
    if days < 0 {
        return Ok(None);
    }
    let week = days / 7 + 1;
    let week = u32::try_from(week).map_err(|_| {
        DidaError::InvalidInput(format!("week number out of range for date {date}: {week}"))
    })?;
    if let Some(week_count) = timetable.week_count {
        if week > week_count {
            return Ok(None);
        }
    }
    Ok(Some(week))
}

/// Normalize item weeks and drop exact duplicate items.
pub fn dedup_course_items(items: &[CourseItem]) -> Vec<CourseItem> {
    let mut deduped: Vec<CourseItem> = Vec::with_capacity(items.len());
    for item in items {
        let mut item = item.clone();
        item.weeks.sort_unstable();
        item.weeks.dedup();
        if !deduped.contains(&item) {
            deduped.push(item);
        }
    }
    deduped
}

/// All occurrences in a given week, sorted chronologically.
pub fn occurrences_for_week(
    timetable: &Timetable,
    week: u32,
    time_zone: &TimeZone,
    dedup: bool,
) -> Result<Vec<TimetableOccurrence>, DidaError> {
    if week == 0 {
        return Err(DidaError::InvalidInput("week must be >= 1".to_string()));
    }
    let start = semester_start_date(timetable, time_zone)?;
    let mut occurrences = Vec::new();
    for course in &timetable.courses {
        let items = course_items(course, dedup);
        for item in items.iter() {
            if !item.weeks.contains(&week) {
                continue;
            }
            occurrences.push(build_occurrence(timetable, course, item, week, start)?);
        }
    }
    sort_chronologically(&mut occurrences);
    Ok(occurrences)
}

/// All occurrences on one date, sorted by lesson number.
pub fn occurrences_for_date(
    timetable: &Timetable,
    date: Date,
    time_zone: &TimeZone,
    dedup: bool,
) -> Result<Vec<TimetableOccurrence>, DidaError> {
    let Some(week) = week_number_for_date(timetable, date, time_zone)? else {
        return Ok(Vec::new());
    };
    let target = date.strftime("%Y-%m-%d").to_string();
    let mut occurrences = occurrences_for_week(timetable, week, time_zone, dedup)?;
    occurrences.retain(|occurrence| occurrence.date == target);
    occurrences.sort_by(|a, b| {
        (a.start_lesson, a.end_lesson, a.course_name.as_str()).cmp(&(
            b.start_lesson,
            b.end_lesson,
            b.course_name.as_str(),
        ))
    });
    Ok(occurrences)
}

/// Expand every course across every one of its weeks, sorted chronologically.
pub fn all_occurrences(
    timetable: &Timetable,
    time_zone: &TimeZone,
    dedup: bool,
) -> Result<Vec<TimetableOccurrence>, DidaError> {
    let start = semester_start_date(timetable, time_zone)?;
    let mut occurrences = Vec::new();
    for course in &timetable.courses {
        let items = course_items(course, dedup);
        for item in items.iter() {
            let mut weeks = item.weeks.clone();
            weeks.sort_unstable();
            weeks.dedup();
            for week in weeks {
                occurrences.push(build_occurrence(timetable, course, item, week, start)?);
            }
        }
    }
    sort_chronologically(&mut occurrences);
    Ok(occurrences)
}

/// Render the timetable as an RFC 5545 calendar.
pub fn export_ics(
    timetable: &Timetable,
    time_zone: &TimeZone,
    dedup: bool,
) -> Result<String, DidaError> {
    let occurrences = all_occurrences(timetable, time_zone, dedup)?;
    let stamp = Timestamp::now().strftime("%Y%m%dT%H%M%SZ").to_string();
    let time_zone_name = time_zone.iana_name().unwrap_or("UTC");
    let triggers: Vec<String> = timetable
        .reminders
        .iter()
        .map(|reminder| trigger_line(reminder))
        .collect();

    let mut calendar = String::new();
    push_line(&mut calendar, "BEGIN:VCALENDAR");
    push_line(&mut calendar, "VERSION:2.0");
    push_line(&mut calendar, "PRODID:-//dida365-cli//Course Timetable//EN");
    push_line(&mut calendar, "CALSCALE:GREGORIAN");
    push_line(&mut calendar, "METHOD:PUBLISH");
    push_line(
        &mut calendar,
        &format!("X-WR-CALNAME:{}", escape_text(&timetable.name)),
    );
    push_line(&mut calendar, &format!("X-WR-TIMEZONE:{time_zone_name}"));

    for (index, occurrence) in occurrences.iter().enumerate() {
        let (Some(start_time), Some(end_time)) = (
            occurrence.start_time.as_deref(),
            occurrence.end_time.as_deref(),
        ) else {
            continue;
        };
        let start = local_timestamp(&occurrence.date, start_time, time_zone)?;
        let end = local_timestamp(&occurrence.date, end_time, time_zone)?;
        let summary = escape_text(&occurrence.course_name);
        let location = escape_text(occurrence.room.as_deref().unwrap_or(""));
        let description = escape_text(&describe(timetable, occurrence));

        push_line(&mut calendar, "BEGIN:VEVENT");
        push_line(
            &mut calendar,
            &format!(
                "UID:{}-{}-{index:04}@dida365",
                timetable.id, occurrence.course_id
            ),
        );
        push_line(&mut calendar, &format!("DTSTAMP:{stamp}"));
        push_line(&mut calendar, &format!("DTSTART:{}", utc_stamp(start)));
        push_line(&mut calendar, &format!("DTEND:{}", utc_stamp(end)));
        push_line(&mut calendar, &format!("SUMMARY:{summary}"));
        push_line(&mut calendar, &format!("LOCATION:{location}"));
        push_line(&mut calendar, &format!("DESCRIPTION:{description}"));
        for trigger in &triggers {
            push_line(&mut calendar, "BEGIN:VALARM");
            push_line(&mut calendar, "ACTION:DISPLAY");
            push_line(&mut calendar, &format!("DESCRIPTION:{summary}"));
            push_line(&mut calendar, trigger);
            push_line(&mut calendar, "END:VALARM");
        }
        push_line(&mut calendar, "END:VEVENT");
    }

    push_line(&mut calendar, "END:VCALENDAR");
    Ok(calendar)
}

fn course_items(course: &Course, dedup: bool) -> Cow<'_, [CourseItem]> {
    if dedup {
        Cow::Owned(dedup_course_items(&course.items))
    } else {
        Cow::Borrowed(course.items.as_slice())
    }
}

fn build_occurrence(
    timetable: &Timetable,
    course: &Course,
    item: &CourseItem,
    week: u32,
    start: Date,
) -> Result<TimetableOccurrence, DidaError> {
    if week == 0 {
        return Err(DidaError::InvalidInput("week must be >= 1".to_string()));
    }
    if !(1..=7).contains(&item.weekday) {
        return Err(DidaError::InvalidInput(format!(
            "course `{}` has weekday {} outside 1..=7",
            course.name, item.weekday
        )));
    }
    // Align `item.weekday` (1=Mon..7=Sun) against the semester's start-of-week
    // day (which can be Sunday when start-of-week is Sunday, or Monday).
    let start_weekday = u8::try_from(start.weekday().to_monday_one_offset()).unwrap_or(1);
    let in_week_offset = (item.weekday + 7 - start_weekday) % 7;
    let offset = i64::from(week - 1) * 7 + i64::from(in_week_offset);
    let date = start.checked_add(ToSpan::days(offset)).map_err(invalid)?;
    let start_time = lesson_time(timetable, item.start_lesson, 0);
    let end_time = lesson_time(timetable, item.end_lesson, 1);

    Ok(TimetableOccurrence {
        timetable_id: timetable.id.clone(),
        timetable_name: timetable.name.clone(),
        course_id: course.id.clone(),
        course_name: course.name.clone(),
        color: course.color.clone(),
        date: date.strftime("%Y-%m-%d").to_string(),
        week,
        weekday: item.weekday,
        start_lesson: item.start_lesson,
        end_lesson: item.end_lesson,
        start_time,
        end_time,
        room: item.room.clone(),
        teacher: item.teacher.clone(),
    })
}

fn lesson_time(timetable: &Timetable, lesson: u32, index: usize) -> Option<String> {
    timetable
        .lesson_times
        .get(&lesson.to_string())
        .map(|times| times[index].clone())
}

fn sort_chronologically(occurrences: &mut [TimetableOccurrence]) {
    occurrences.sort_by(|a, b| {
        (
            a.date.as_str(),
            a.start_lesson,
            a.end_lesson,
            a.course_name.as_str(),
        )
            .cmp(&(
                b.date.as_str(),
                b.start_lesson,
                b.end_lesson,
                b.course_name.as_str(),
            ))
    });
}

/// Whole days from `start` to `end`, truncating partial days downwards.
fn end_of_day_offset(start: Date, end: Date) -> i64 {
    end.duration_since(start).as_secs().div_euclid(86_400)
}

fn local_timestamp(date: &str, time: &str, time_zone: &TimeZone) -> Result<Timestamp, DidaError> {
    let date = Date::strptime("%Y-%m-%d", date).map_err(invalid)?;
    let time = Time::strptime("%H:%M", time).map_err(invalid)?;
    let zoned = date
        .to_datetime(time)
        .to_zoned(time_zone.clone())
        .map_err(invalid)?;
    Ok(zoned.timestamp())
}

fn utc_stamp(timestamp: Timestamp) -> String {
    timestamp.strftime("%Y%m%dT%H%M%SZ").to_string()
}

fn describe(timetable: &Timetable, occurrence: &TimetableOccurrence) -> String {
    let mut parts = vec![format!("第{}周", occurrence.week)];
    if let Some(teacher) = &occurrence.teacher {
        parts.push(format!("教师: {teacher}"));
    }
    if occurrence.timetable_name != timetable.name {
        parts.push(timetable.name.clone());
    }
    parts.join("\n")
}

fn trigger_line(reminder: &str) -> String {
    let reminder = reminder.trim();
    let prefixed = reminder
        .as_bytes()
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"TRIGGER:"));
    if prefixed {
        reminder.to_string()
    } else {
        format!("TRIGGER:{reminder}")
    }
}

fn escape_text(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            ';' => escaped.push_str("\\;"),
            ',' => escaped.push_str("\\,"),
            '\n' => escaped.push_str("\\n"),
            '\r' => {}
            other => escaped.push(other),
        }
    }
    escaped
}

/// Append one logical content line, folded at 75 octets with CRLF endings.
fn push_line(output: &mut String, line: &str) {
    const LIMIT: usize = 75;
    let mut offset = 0;
    let mut continuation = false;
    loop {
        let budget = if continuation { LIMIT - 1 } else { LIMIT };
        let mut end = (offset + budget).min(line.len());
        while !line.is_char_boundary(end) {
            end -= 1;
        }
        if continuation {
            output.push(' ');
        }
        output.push_str(&line[offset..end]);
        output.push_str("\r\n");
        if end >= line.len() {
            break;
        }
        offset = end;
        continuation = true;
    }
}

fn invalid(error: jiff::Error) -> DidaError {
    DidaError::InvalidInput(error.to_string())
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use serde_json::json;
    use wiremock::matchers::{body_json, header, header_regex, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    const SNAPSHOT: &str = include_str!("../../tests/fixtures/timetable_sample.json");

    fn timetables() -> Vec<Timetable> {
        serde_json::from_str(SNAPSHOT).expect("timetable fixture deserializes")
    }

    fn shanghai() -> TimeZone {
        TimeZone::get("Asia/Shanghai").expect("Asia/Shanghai is available")
    }

    fn find<'a>(timetables: &'a [Timetable], name: &str) -> &'a Timetable {
        timetables
            .iter()
            .find(|timetable| timetable.name == name)
            .expect("timetable present")
    }

    #[test]
    fn parses_time_zone_names_and_defaults() {
        let time_zone = parse_time_zone(Some("Asia/Shanghai")).expect("known zone");
        assert_eq!(time_zone.iana_name(), Some("Asia/Shanghai"));
        assert!(parse_time_zone(None).is_ok());
        assert!(parse_time_zone(Some(" ")).is_ok());
        assert!(matches!(
            parse_time_zone(Some("Not/AZone")),
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[test]
    fn semester_start_converts_utc_midnight_to_monday() {
        let timetables = timetables();
        let start = semester_start_date(&timetables[0], &shanghai()).expect("start");
        assert_eq!(start, date(2025, 9, 8));
        assert_eq!(start.weekday().to_monday_one_offset(), 1);
    }

    #[test]
    fn week_numbers_cover_semester_bounds() {
        let timetables = timetables();
        let time_zone = shanghai();
        let first = &timetables[0];
        assert_eq!(
            week_number_for_date(first, date(2025, 10, 15), &time_zone).expect("week"),
            Some(6)
        );
        assert_eq!(
            week_number_for_date(first, date(2025, 9, 1), &time_zone).expect("before"),
            None
        );
        assert_eq!(
            week_number_for_date(first, date(2026, 2, 1), &time_zone).expect("after"),
            None
        );

        let second = &timetables[1];
        assert_eq!(
            week_number_for_date(second, date(2026, 12, 3), &time_zone).expect("week"),
            Some(12)
        );
    }

    #[test]
    fn resolve_picks_the_semester_containing_the_date() {
        let timetables = timetables();
        let time_zone = shanghai();
        let resolved = resolve_timetable(&timetables, None, date(2026, 12, 3), &time_zone)
            .expect("resolve")
            .expect("timetable");
        assert_eq!(resolved.name, "2026-2027-1");

        let resolved = resolve_timetable(&timetables, None, date(2025, 10, 15), &time_zone)
            .expect("resolve")
            .expect("timetable");
        assert_eq!(resolved.name, "Fall-2025");
    }

    #[test]
    fn resolve_matches_id_name_and_case_insensitive_name() {
        let timetables = timetables();
        let time_zone = shanghai();
        let by_id = resolve_timetable(
            &timetables,
            Some("tt-fall-2026"),
            date(2025, 10, 15),
            &time_zone,
        )
        .expect("resolve")
        .expect("timetable");
        assert_eq!(by_id.name, "2026-2027-1");

        let by_name = resolve_timetable(
            &timetables,
            Some("fall-2025"),
            date(2026, 12, 3),
            &time_zone,
        )
        .expect("resolve")
        .expect("timetable");
        assert_eq!(by_name.name, "Fall-2025");

        let by_lowercase =
            resolve_timetable(&timetables, Some("missing"), date(2025, 10, 15), &time_zone)
                .expect("resolve");
        assert!(by_lowercase.is_none());
    }

    #[test]
    fn dedup_collapses_duplicate_items_and_normalizes_weeks() {
        let timetables = timetables();
        let first = &timetables[0];
        let course = first
            .courses
            .iter()
            .find(|course| course.name == "Ethics Seminar")
            .expect("course present");
        assert_eq!(course.items.len(), 2);
        let deduped = dedup_course_items(&course.items);
        assert_eq!(deduped.len(), 1);
        assert_eq!(deduped[0].weeks, vec![9, 10, 11]);

        let time_zone = shanghai();
        let with_dedup = occurrences_for_week(first, 10, &time_zone, true).expect("dedup");
        let without_dedup = occurrences_for_week(first, 10, &time_zone, false).expect("raw");
        assert_eq!(
            with_dedup
                .iter()
                .filter(|occurrence| occurrence.course_name == "Ethics Seminar")
                .count(),
            1
        );
        assert_eq!(
            without_dedup
                .iter()
                .filter(|occurrence| occurrence.course_name == "Ethics Seminar")
                .count(),
            2
        );
    }

    #[test]
    fn descending_weeks_normalize_and_resolve_dates() {
        let timetables = timetables();
        let first = &timetables[0];
        let course = first
            .courses
            .iter()
            .find(|course| course.name == "Algorithms")
            .expect("course present");
        assert_eq!(course.items[0].weeks, (1..=14).rev().collect::<Vec<u32>>());
        let deduped = dedup_course_items(&course.items);
        assert_eq!(deduped[0].weeks, (1..=14).collect::<Vec<u32>>());

        let time_zone = shanghai();
        let occurrence = occurrences_for_week(first, 14, &time_zone, true)
            .expect("week")
            .into_iter()
            .find(|occurrence| occurrence.course_name == "Algorithms")
            .expect("occurrence");
        assert_eq!(occurrence.date, "2025-12-10");
        assert_eq!(occurrence.weekday, 3);
        assert_eq!(occurrence.start_time.as_deref(), Some("09:50"));
        assert_eq!(occurrence.end_time.as_deref(), Some("12:15"));
        assert_eq!(occurrence.room.as_deref(), Some("Hall-A201"));
    }

    #[test]
    fn ascending_weeks_resolve_dates_and_clock_ranges() {
        let timetables = timetables();
        let second = find(&timetables, "2026-2027-1");
        let course = second
            .courses
            .iter()
            .find(|course| course.name == "Digital Systems")
            .expect("course present");
        assert_eq!(course.items[0].weeks, (3..=18).collect::<Vec<u32>>());

        let time_zone = shanghai();
        let occurrence = occurrences_for_week(second, 3, &time_zone, true)
            .expect("week")
            .into_iter()
            .find(|occurrence| occurrence.course_name == "Digital Systems")
            .expect("occurrence");
        // Semester 2 starts on Sunday 2026-09-13, so week 3 Thursday is 2026-10-01.
        assert_eq!(occurrence.date, "2026-10-01");
        assert_eq!(occurrence.weekday, 4);
        assert_eq!(occurrence.start_time.as_deref(), Some("15:40"));
        assert_eq!(occurrence.end_time.as_deref(), Some("18:10"));
        assert_eq!(occurrence.teacher.as_deref(), Some("Prof. Wu"));

        // Every generated occurrence must land on the real calendar weekday declared on the item.
        for tt in &timetables {
            for occ in all_occurrences(tt, &time_zone, true).expect("all occurrences") {
                let parsed = Date::strptime("%Y-%m-%d", &occ.date).expect("valid date");
                assert_eq!(
                    parsed.weekday().to_monday_one_offset(),
                    i8::try_from(occ.weekday).expect("weekday fits in i8"),
                    "weekday mismatch for {} on {}",
                    occ.course_name,
                    occ.date
                );
            }
        }
    }

    #[test]
    fn date_and_full_expansion_are_sorted() {
        let timetables = timetables();
        let first = &timetables[0];
        let time_zone = shanghai();

        let day = occurrences_for_date(first, date(2025, 9, 10), &time_zone, true).expect("date");
        assert!(!day.is_empty());
        assert!(day.iter().all(|occurrence| occurrence.date == "2025-09-10"));
        let mut sorted = day.clone();
        sorted.sort_by_key(|occurrence| (occurrence.start_lesson, occurrence.end_lesson));
        assert_eq!(day, sorted);

        let all = all_occurrences(first, &time_zone, true).expect("all");
        assert_eq!(all.len(), 49);
        for pair in all.windows(2) {
            assert!(pair[0].date <= pair[1].date);
        }
    }

    #[test]
    fn export_ics_is_a_valid_calendar_with_alarms() {
        let timetables = timetables();
        let first = &timetables[0];
        let ics = export_ics(first, &shanghai(), true).expect("ics");

        for needle in [
            "BEGIN:VCALENDAR",
            "VERSION:2.0",
            "BEGIN:VEVENT",
            "BEGIN:VALARM",
            "TRIGGER:-PT10M",
            "Hall-A102",
            "Prof. Chen",
            "SUMMARY:Linear Algebra",
            "DTSTART:",
            "DTEND:",
        ] {
            assert!(ics.contains(needle), "missing {needle}");
        }
        assert!(ics.ends_with("END:VCALENDAR\r\n"));
        assert!(!ics.replace("\r\n", "").contains('\n'));
        assert!(!ics.replace("\r\n", "").contains('\r'));
    }

    #[test]
    fn ics_escapes_text_and_folds_long_lines() {
        let mut timetable = timetables().remove(0);
        timetable.name = "a,b;c\\d".to_string();
        timetable.courses.truncate(1);
        timetable.courses[0].name = "x,y;z\\w".to_string();
        let ics = export_ics(&timetable, &shanghai(), true).expect("ics");
        assert!(ics.contains("X-WR-CALNAME:a\\,b\\;c\\\\d"));
        assert!(ics.contains("SUMMARY:x\\,y\\;z\\\\w"));
        for line in ics.split("\r\n") {
            assert!(line.len() <= 75, "overlong line: {line}");
        }
    }

    #[test]
    fn rejects_week_zero() {
        let timetables = timetables();
        let first = find(&timetables, "Fall-2025");
        let time_zone = shanghai();

        let error = occurrences_for_week(first, 0, &time_zone, true).unwrap_err();
        assert!(matches!(
            &error,
            DidaError::InvalidInput(message) if message == "week must be >= 1"
        ));

        let mut broken = first.clone();
        broken.courses[0].items[0].weeks = vec![0];
        let error = all_occurrences(&broken, &time_zone, true).unwrap_err();
        assert!(matches!(
            &error,
            DidaError::InvalidInput(message) if message == "week must be >= 1"
        ));
    }

    #[tokio::test]
    async fn get_by_id_rejects_blank_id_without_calling_the_api() {
        let server = MockServer::start().await;
        let error = get_timetable_by_id(&client(&server), "   ")
            .await
            .unwrap_err();
        assert!(matches!(
            &error,
            DidaError::InvalidInput(message) if message == "timetable id must not be blank"
        ));
    }

    fn client(server: &MockServer) -> WebSessionClient {
        WebSessionClient::with_base_url("session-cookie", server.uri())
    }

    #[tokio::test]
    async fn list_sends_web_session_headers_and_parses_timetables() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/course/timetable"))
            .and(header("cookie", "t=session-cookie"))
            .and(header_regex("user-agent", r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$"))
            .and(header("origin", "https://dida365.com"))
            .and(header("referer", "https://dida365.com/webapp/"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": "a", "name": "一", "startDate": "2025-09-07T16:00:00.000+0000"},
                {"id": "b", "name": "二", "startDate": "2026-02-22T16:00:00.000+0000", "weekCount": 20}
            ])))
            .mount(&server)
            .await;

        let timetables = list_timetables(&client(&server)).await.expect("list");
        assert_eq!(timetables.len(), 2);
        assert_eq!(timetables[1].week_count, Some(20));
    }

    #[tokio::test]
    async fn get_by_id_filters_the_full_array_client_side() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/course/timetable/tt-a"))
            .and(header("cookie", "t=session-cookie"))
            .and(header_regex(
                "user-agent",
                r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
            ))
            .and(header("origin", "https://dida365.com"))
            .and(header("referer", "https://dida365.com/webapp/"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": "tt-a", "name": "一", "startDate": "2025-09-07T16:00:00.000+0000"},
                {"id": "tt-b", "name": "二", "startDate": "2026-02-22T16:00:00.000+0000"}
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v1/course/timetable/missing"))
            .and(header("cookie", "t=session-cookie"))
            .and(header_regex(
                "user-agent",
                r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
            ))
            .and(header("origin", "https://dida365.com"))
            .and(header("referer", "https://dida365.com/webapp/"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;

        let client = client(&server);
        let timetable = get_timetable_by_id(&client, "tt-a")
            .await
            .expect("get")
            .expect("present");
        assert_eq!(timetable.name, "一");
        assert!(
            get_timetable_by_id(&client, "missing")
                .await
                .expect("get")
                .is_none()
        );
    }

    #[tokio::test]
    async fn list_archived_sends_web_session_headers() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/course/archived"))
            .and(header("cookie", "t=session-cookie"))
            .and(header_regex(
                "user-agent",
                r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
            ))
            .and(header("origin", "https://dida365.com"))
            .and(header("referer", "https://dida365.com/webapp/"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"id": "z", "name": "旧", "startDate": "2024-09-08T16:00:00.000+0000"}
            ])))
            .mount(&server)
            .await;

        let timetables = list_archived_timetables(&client(&server))
            .await
            .expect("archived");
        assert_eq!(timetables.len(), 1);
        assert_eq!(timetables[0].id, "z");
    }

    #[tokio::test]
    async fn post_archived_raw_passes_body_and_web_session_headers() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/course/archived"))
            .and(header("cookie", "t=session-cookie"))
            .and(header_regex(
                "user-agent",
                r"^Mozilla/5\.0 \(X11; Linux x86_64\).*Chrome/142\.0\.0\.0 Safari/537\.36$",
            ))
            .and(header("origin", "https://dida365.com"))
            .and(header("referer", "https://dida365.com/webapp/"))
            .and(body_json(json!({"timetableIds": ["a"]})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
            .mount(&server)
            .await;

        let value = post_archived_raw(&client(&server), &json!({"timetableIds": ["a"]}))
            .await
            .expect("post");
        assert_eq!(value["ok"], true);
    }
}

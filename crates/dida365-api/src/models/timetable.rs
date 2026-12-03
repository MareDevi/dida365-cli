//! Course timetable models.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A course timetable (one semester).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timetable {
    /// Timetable identifier.
    pub id: String,
    /// Timetable (semester) name.
    pub name: String,
    /// Start of week 1 in Dida datetime form, e.g. `2025-09-07T16:00:00.000+0000`.
    pub start_date: String,
    /// Reminder triggers applied to every lesson, e.g. `TRIGGER:-PT10M`.
    #[serde(default)]
    pub reminders: Vec<String>,
    /// Courses of this timetable.
    #[serde(default)]
    pub courses: Vec<Course>,
    /// Lesson number to `[start, end]` local clock times.
    #[serde(default)]
    pub lesson_times: BTreeMap<String, [String; 2]>,
    /// Number of weeks in the semester.
    #[serde(default)]
    pub week_count: Option<u32>,
    /// Sort order used by the Dida365 clients.
    #[serde(default)]
    pub sort_order: Option<i64>,
    /// Creation time in Dida datetime form.
    #[serde(default)]
    pub created_time: Option<String>,
    /// Server entity tag.
    #[serde(default)]
    pub etag: Option<String>,
}

/// A course, composed of one or more lesson items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Course {
    /// Course identifier.
    pub id: String,
    /// Course name.
    pub name: String,
    /// Display color, e.g. `#5DD1A8`.
    #[serde(default)]
    pub color: Option<String>,
    /// Scheduled lesson items.
    #[serde(default)]
    pub items: Vec<CourseItem>,
}

/// One scheduled lesson period of a course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseItem {
    /// Room of the lesson.
    #[serde(default)]
    pub room: Option<String>,
    /// Teacher of the lesson.
    #[serde(default)]
    pub teacher: Option<String>,
    /// Weekday, `1` = Monday through `7` = Sunday.
    pub weekday: u8,
    /// First lesson number.
    pub start_lesson: u32,
    /// Last lesson number, inclusive.
    pub end_lesson: u32,
    /// Weeks in which the lesson takes place; order is not significant.
    #[serde(default)]
    pub weeks: Vec<u32>,
}

/// A concrete lesson occurrence on a calendar date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimetableOccurrence {
    /// Timetable identifier.
    pub timetable_id: String,
    /// Timetable name.
    pub timetable_name: String,
    /// Course identifier.
    pub course_id: String,
    /// Course name.
    pub course_name: String,
    /// Course color.
    #[serde(default)]
    pub color: Option<String>,
    /// Real date in `YYYY-MM-DD` form, in the target time zone.
    pub date: String,
    /// 1-based week number.
    pub week: u32,
    /// Weekday, `1` = Monday through `7` = Sunday.
    pub weekday: u8,
    /// First lesson number.
    pub start_lesson: u32,
    /// Last lesson number, inclusive.
    pub end_lesson: u32,
    /// Clock time of the first lesson, e.g. `09:50`.
    #[serde(default)]
    pub start_time: Option<String>,
    /// Clock time of the last lesson end, e.g. `12:15`.
    #[serde(default)]
    pub end_time: Option<String>,
    /// Room of the lesson.
    #[serde(default)]
    pub room: Option<String>,
    /// Teacher of the lesson.
    #[serde(default)]
    pub teacher: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAPSHOT: &str = include_str!("../../tests/fixtures/timetable_sample.json");

    fn timetables() -> Vec<Timetable> {
        serde_json::from_str(SNAPSHOT).expect("timetable fixture deserializes")
    }

    #[test]
    fn deserializes_both_semesters() {
        let timetables = timetables();
        assert_eq!(timetables.len(), 2);

        let first = &timetables[0];
        assert_eq!(first.id, "tt-fall-2025");
        assert_eq!(first.name, "Fall-2025");
        assert_eq!(first.start_date, "2025-09-07T16:00:00.000+0000");
        assert_eq!(first.reminders, vec!["TRIGGER:-PT10M".to_string()]);
        assert_eq!(first.week_count, Some(18));
        assert_eq!(first.courses.len(), 3);
        assert_eq!(
            first.lesson_times.get("1"),
            Some(&["08:00".to_string(), "08:45".to_string()])
        );

        let second = &timetables[1];
        assert_eq!(second.name, "2026-2027-1");
        assert_eq!(second.courses.len(), 2);
        assert_eq!(second.start_date, "2026-09-12T16:00:00.000+0000");
    }

    #[test]
    fn deserializes_course_items_and_optional_fields() {
        let timetables = timetables();
        let course = timetables[0]
            .courses
            .iter()
            .find(|course| course.name == "Algorithms")
            .expect("course present");
        assert_eq!(course.color.as_deref(), Some("#5DD1A8"));
        assert_eq!(course.items.len(), 1);

        let item = &course.items[0];
        assert_eq!(item.weekday, 3);
        assert_eq!(item.start_lesson, 3);
        assert_eq!(item.end_lesson, 5);
        assert_eq!(item.room.as_deref(), Some("Hall-A201"));
        assert_eq!(item.teacher.as_deref(), Some("Prof. Lin"));
        assert_eq!(item.weeks.len(), 14);
    }

    #[test]
    fn occurrence_roundtrips_camel_case_json() {
        let occurrence = TimetableOccurrence {
            timetable_id: "tt".to_string(),
            timetable_name: "一".to_string(),
            course_id: "c".to_string(),
            course_name: "课程".to_string(),
            color: Some("#FFFFFF".to_string()),
            date: "2025-09-08".to_string(),
            week: 1,
            weekday: 1,
            start_lesson: 1,
            end_lesson: 2,
            start_time: Some("08:00".to_string()),
            end_time: Some("09:35".to_string()),
            room: Some("A101".to_string()),
            teacher: Some("老师".to_string()),
        };
        let value = serde_json::to_value(&occurrence).expect("serialize");
        assert_eq!(value["timetableId"], "tt");
        assert_eq!(value["startLesson"], 1);
        assert_eq!(value["startTime"], "08:00");
        let decoded: TimetableOccurrence = serde_json::from_value(value).expect("deserialize");
        assert_eq!(decoded, occurrence);
    }
}

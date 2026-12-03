//! Shared models: Dida date/time handling and typed API enums.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::error::DidaError;

/// Canonical Dida365 OpenAPI datetime format.
pub const DIDA_DATETIME_FORMAT: &str = "%Y-%m-%dT%H:%M:%S%z";

/// Normalize a user-supplied datetime into `yyyy-MM-dd'T'HH:mm:ss+HHMM`.
pub fn normalize_dida_datetime(input: &str) -> Result<String, DidaError> {
    let datetime = parse_dida_datetime(input)?;
    Ok(datetime.strftime(DIDA_DATETIME_FORMAT).to_string())
}

/// Parse a Dida365 datetime, accepting Dida, RFC3339, date-only, and keyword inputs.
///
/// Datetimes with an explicit offset keep that fixed offset. Date-only and
/// keyword inputs resolve to midnight in the system time zone.
pub fn parse_dida_datetime(input: &str) -> Result<Zoned, DidaError> {
    let value = input.trim();
    if value.is_empty() {
        return Err(DidaError::InvalidInput("empty datetime".to_string()));
    }

    let system = TimeZone::system();
    match value.to_ascii_lowercase().as_str() {
        "now" => return Ok(Zoned::now()),
        "today" => return date_to_zoned(Zoned::now().date(), &system),
        "tomorrow" => {
            let date = Zoned::now().date().tomorrow().map_err(invalid)?;
            return date_to_zoned(date, &system);
        }
        "yesterday" => {
            let date = Zoned::now().date().yesterday().map_err(invalid)?;
            return date_to_zoned(date, &system);
        }
        _ => {}
    }

    // Dida format: `yyyy-MM-dd'T'HH:mm:ss[.fff]+HHMM`.
    for format in [
        "%Y-%m-%dT%H:%M:%S%.f%z",
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%d %H:%M:%S%.f%z",
        "%Y-%m-%d %H:%M:%S%.f%:z",
    ] {
        if let Ok(zoned) = Zoned::strptime(format, value) {
            return Ok(zoned);
        }
    }

    // RFC3339 with a `Z` suffix, or other formats accepted by jiff.
    if let Ok(timestamp) = value.parse::<Timestamp>() {
        return Ok(timestamp.to_zoned(TimeZone::UTC));
    }

    if let Ok(date) = Date::strptime("%Y-%m-%d", value) {
        return date_to_zoned(date, &system);
    }

    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S%.f"] {
        if let Ok(datetime) = jiff::civil::DateTime::strptime(format, value) {
            return datetime.to_zoned(system).map_err(invalid);
        }
    }

    Err(DidaError::InvalidInput(format!(
        "unsupported datetime: {value}"
    )))
}

/// Parse a date stamp in `YYYYMMDD` form, accepting separators and keywords.
pub fn parse_date_stamp(input: &str) -> Result<i32, DidaError> {
    let value = input.trim();
    if value.is_empty() {
        return Err(DidaError::InvalidInput("empty date".to_string()));
    }

    let date = match value.to_ascii_lowercase().as_str() {
        "today" => Zoned::now().date(),
        "tomorrow" => Zoned::now().date().tomorrow().map_err(invalid)?,
        "yesterday" => Zoned::now().date().yesterday().map_err(invalid)?,
        _ => {
            let mut parsed = None;
            for format in ["%Y%m%d", "%Y-%m-%d"] {
                if let Ok(date) = Date::strptime(format, value) {
                    parsed = Some(date);
                    break;
                }
            }
            parsed.ok_or_else(|| DidaError::InvalidInput(format!("unsupported date: {value}")))?
        }
    };

    date.strftime("%Y%m%d")
        .to_string()
        .parse::<i32>()
        .map_err(|error| DidaError::InvalidInput(format!("invalid date stamp: {error}")))
}

fn date_to_zoned(date: Date, time_zone: &TimeZone) -> Result<Zoned, DidaError> {
    date.to_zoned(time_zone.clone()).map_err(invalid)
}

fn invalid(error: jiff::Error) -> DidaError {
    DidaError::InvalidInput(error.to_string())
}

macro_rules! numeric_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($variant:ident = $value:literal => $label:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant = $value),+
        }

        impl $name {
            /// Numeric wire value used by the API.
            pub const fn value(self) -> i32 {
                self as i32
            }
        }

        impl TryFrom<i32> for $name {
            type Error = DidaError;

            fn try_from(value: i32) -> Result<Self, Self::Error> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    other => Err(DidaError::InvalidInput(format!(
                        "invalid {} value: {other}",
                        stringify!($name)
                    ))),
                }
            }
        }

        impl TryFrom<i64> for $name {
            type Error = DidaError;

            fn try_from(value: i64) -> Result<Self, Self::Error> {
                let value = i32::try_from(value).map_err(|_| {
                    DidaError::InvalidInput(format!(
                        "invalid {} value: {value}",
                        stringify!($name)
                    ))
                })?;
                Self::try_from(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                let label = match self {
                    $(Self::$variant => $label),+
                };
                formatter.write_str(label)
            }
        }

        impl FromStr for $name {
            type Err = DidaError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                let value = input.trim().to_ascii_lowercase();
                match value.as_str() {
                    $($label => Ok(Self::$variant),)+
                    other => match other.parse::<i32>() {
                        Ok(numeric) => Self::try_from(numeric),
                        Err(_) => Err(DidaError::InvalidInput(format!(
                            "invalid {} value: {input}",
                            stringify!($name)
                        ))),
                    },
                }
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_i32(self.value())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = i64::deserialize(deserializer)?;
                Self::try_from(value).map_err(de::Error::custom)
            }
        }
    };
}

macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($variant:ident => $label:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            /// Wire value used by the API.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $label),+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = DidaError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                let value = input.trim().to_ascii_lowercase();
                $(
                    if value == $label.to_ascii_lowercase() {
                        return Ok(Self::$variant);
                    }
                )+
                Err(DidaError::InvalidInput(format!(
                    "invalid {} value: {input}",
                    stringify!($name)
                )))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = String::deserialize(deserializer)?;
                Self::from_str(&value).map_err(de::Error::custom)
            }
        }
    };
}

numeric_enum! {
    /// Task priority: none `0`, low `1`, medium `3`, high `5`.
    Priority {
        None = 0 => "none",
        Low = 1 => "low",
        Medium = 3 => "medium",
        High = 5 => "high",
    }
}

numeric_enum! {
    /// Task completion status: abandoned `-1`, normal `0`, completed `2`.
    TaskStatus {
        Abandoned = -1 => "abandoned",
        Normal = 0 => "normal",
        Completed = 2 => "completed",
    }
}

numeric_enum! {
    /// Checklist item status: normal `0`, completed `1`.
    ChecklistStatus {
        Normal = 0 => "normal",
        Completed = 1 => "completed",
    }
}

numeric_enum! {
    /// Focus session type: pomodoro `0`, timing `1`.
    FocusType {
        Pomodoro = 0 => "pomodoro",
        Timing = 1 => "timing",
    }
}

numeric_enum! {
    /// Tag type: personal `1`, team `2`.
    TagType {
        Personal = 1 => "personal",
        Team = 2 => "team",
    }
}

string_enum! {
    /// Task kind: text, note, or checklist.
    TaskKind {
        Text => "TEXT",
        Note => "NOTE",
        Checklist => "CHECKLIST",
    }
}

string_enum! {
    /// Recurrence calculation mode.
    RepeatFrom {
        Original => "0",
        Completion => "1",
        Calendar => "2",
    }
}

string_enum! {
    /// Project view mode.
    ViewMode {
        List => "list",
        Kanban => "kanban",
        Timeline => "timeline",
    }
}

string_enum! {
    /// Project kind.
    ProjectKind {
        Task => "TASK",
        Note => "NOTE",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn normalizes_dida_and_rfc3339_datetimes() {
        assert_eq!(
            normalize_dida_datetime("2026-04-07T09:00:00+0800").expect("dida"),
            "2026-04-07T09:00:00+0800"
        );
        assert_eq!(
            normalize_dida_datetime("2026-04-07T09:00:00.000+0000").expect("millis"),
            "2026-04-07T09:00:00+0000"
        );
        assert_eq!(
            normalize_dida_datetime("2026-04-07T09:00:00+08:00").expect("rfc3339"),
            "2026-04-07T09:00:00+0800"
        );
        assert_eq!(
            normalize_dida_datetime("2026-04-07T01:00:00Z").expect("zulu"),
            "2026-04-07T01:00:00+0000"
        );
    }

    #[test]
    fn parses_date_only_and_keywords_into_local_midnight() {
        let date_only = parse_dida_datetime("2026-04-07").expect("date");
        assert_eq!(date_only.date(), jiff::civil::date(2026, 4, 7));
        assert_eq!(date_only.hour(), 0);
        assert_eq!(date_only.minute(), 0);

        let today = parse_dida_datetime("today").expect("today");
        assert_eq!(
            today.date(),
            Zoned::now().date(),
            "today must resolve to the local date"
        );
        assert!(parse_dida_datetime("now").is_ok());
        assert!(parse_dida_datetime("tomorrow").is_ok());
        assert!(parse_dida_datetime("yesterday").is_ok());
    }

    #[test]
    fn rejects_invalid_datetimes() {
        assert!(matches!(
            normalize_dida_datetime("not-a-date"),
            Err(DidaError::InvalidInput(_))
        ));
        assert!(matches!(
            normalize_dida_datetime("   "),
            Err(DidaError::InvalidInput(_))
        ));
    }

    #[test]
    fn parses_date_stamps() {
        assert_eq!(parse_date_stamp("20260407").expect("compact"), 20260407);
        assert_eq!(parse_date_stamp("2026-04-07").expect("dashed"), 20260407);
        assert_eq!(parse_date_stamp("today").expect("today"), today_stamp());
        assert_eq!(
            parse_date_stamp("tomorrow").expect("tomorrow"),
            shift_stamp(1)
        );
        assert_eq!(
            parse_date_stamp("yesterday").expect("yesterday"),
            shift_stamp(-1)
        );
        assert!(matches!(
            parse_date_stamp("07/04/2026"),
            Err(DidaError::InvalidInput(_))
        ));
    }

    fn today_stamp() -> i32 {
        Zoned::now()
            .date()
            .strftime("%Y%m%d")
            .to_string()
            .parse()
            .expect("stamp")
    }

    fn shift_stamp(days: i64) -> i32 {
        let today = Zoned::now().date();
        let date = if days >= 0 {
            today
                .checked_add(jiff::ToSpan::days(days))
                .expect("forward date")
        } else {
            today
                .checked_sub(jiff::ToSpan::days(
                    i64::try_from(days.unsigned_abs()).expect("day offset fits in i64"),
                ))
                .expect("backward date")
        };
        date.strftime("%Y%m%d").to_string().parse().expect("stamp")
    }

    #[test]
    fn numeric_enums_roundtrip_display_fromstr_and_serde() {
        assert_eq!(Priority::High.value(), 5);
        assert_eq!(Priority::Medium.to_string(), "medium");
        assert_eq!("3".parse::<Priority>().expect("numeric"), Priority::Medium);
        assert_eq!("HIGH".parse::<Priority>().expect("label"), Priority::High);
        assert_eq!(
            serde_json::to_value(Priority::High).expect("serde"),
            json!(5)
        );
        assert_eq!(
            serde_json::from_value::<Priority>(json!(0)).expect("de"),
            Priority::None
        );
        assert!(serde_json::from_value::<Priority>(json!(4)).is_err());

        assert_eq!(TaskStatus::Abandoned.value(), -1);
        assert_eq!(
            serde_json::from_value::<TaskStatus>(json!(2)).expect("de"),
            TaskStatus::Completed
        );
        assert_eq!(ChecklistStatus::Completed.value(), 1);
        assert_eq!(FocusType::Timing.value(), 1);
        assert_eq!(TagType::Team.value(), 2);
    }

    #[test]
    fn string_enums_roundtrip_display_fromstr_and_serde() {
        assert_eq!(TaskKind::Checklist.to_string(), "CHECKLIST");
        assert_eq!(
            "checklist".parse::<TaskKind>().expect("case-insensitive"),
            TaskKind::Checklist
        );
        assert_eq!(
            serde_json::to_value(TaskKind::Note).expect("serde"),
            json!("NOTE")
        );
        assert_eq!(
            serde_json::from_value::<TaskKind>(json!("TEXT")).expect("de"),
            TaskKind::Text
        );

        assert_eq!(RepeatFrom::Calendar.to_string(), "2");
        assert_eq!(
            serde_json::from_value::<RepeatFrom>(json!("1")).expect("de"),
            RepeatFrom::Completion
        );
        assert_eq!(ViewMode::Kanban.to_string(), "kanban");
        assert_eq!(ProjectKind::Task.to_string(), "TASK");
        assert!(serde_json::from_value::<ViewMode>(json!("board")).is_err());
    }
}

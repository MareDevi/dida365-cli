//! Endpoint implementations for the Dida365 OpenAPI.

pub mod auth;
pub mod life;
pub mod preference;
pub mod project;
pub mod task;
pub mod timetable;

pub use auth::{oauth_exchange_code, revoke_token, web_signon};
pub use life::{
    create_focus, create_habit, delete_focus, get_focus, get_habit, list_countdowns, list_focuses,
    list_habit_checkins, list_habit_sections, list_habits, update_habit, upsert_habit_checkin,
};
pub use preference::get_preferences;
pub use project::{
    create_column, create_project, create_project_group, create_tag, delete_project,
    delete_project_group, get_project, get_project_data, get_project_members, list_columns,
    list_project_groups, list_projects, list_tags, update_column, update_project,
    update_project_group,
};
pub use task::{
    add_task_comment, assign_task, batch_tasks, complete_task, complete_tasks, create_task,
    delete_task, delete_task_comment, filter_tasks, get_task, get_task_comments,
    list_completed_tasks, list_undone_tasks, move_tasks, search_tasks, unassign_task, update_task,
};
pub use timetable::{
    all_occurrences, dedup_course_items, export_ics, get_timetable_by_id, list_archived_timetables,
    list_timetables, occurrences_for_date, occurrences_for_week, parse_time_zone,
    post_archived_raw, resolve_timetable, semester_start_date, week_number_for_date,
};

//! Command-line surface for `dida365`.

use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use dida365_api::models::{
    FocusType, Priority, ProjectKind, RepeatFrom, TaskKind, TaskStatus, ViewMode,
};

/// Output rendering format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FormatArg {
    Table,
    Json,
    Compact,
    Plain,
}

/// Dida365 command-line client.
#[derive(Debug, Parser)]
#[command(
    name = "dida365",
    version,
    about = "Command line client for Dida365",
    propagate_version = true
)]
pub struct Cli {
    /// Output format.
    #[arg(short = 'f', long, global = true, value_enum)]
    pub format: Option<FormatArg>,

    /// Shorthand for `--format json`.
    #[arg(long, global = true, conflicts_with = "format")]
    pub json: bool,

    /// OpenAPI bearer token, overriding the environment and config.
    #[arg(long, global = true)]
    pub token: Option<String>,

    /// Web session cookie for course timetable commands, overriding the environment and config.
    #[arg(long, global = true)]
    pub cookie: Option<String>,

    /// Named configuration profile.
    #[arg(long, global = true, default_value = "default")]
    pub profile: String,

    /// OpenAPI base URL, overriding the config.
    #[arg(long, global = true)]
    pub api_base: Option<String>,

    /// OAuth base URL, overriding the config.
    #[arg(long, global = true)]
    pub oauth_base: Option<String>,

    /// Disable colored output.
    #[arg(long, global = true)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Commands,
}

/// Top-level commands.
#[derive(Debug, Subcommand)]
#[allow(clippy::large_enum_variant)] // clap needs each payload by value.
pub enum Commands {
    /// Authentication: OAuth login, token management, revocation, status.
    Auth(AuthArgs),
    /// Account preferences.
    #[command(alias = "pref")]
    Preference(PreferenceArgs),
    /// Tasks and task comments.
    #[command(alias = "t")]
    Task(TaskArgs),
    /// Projects: list, inspect, create, update, delete.
    #[command(alias = "p")]
    Project(ProjectArgs),
    /// Project groups.
    #[command(alias = "pg")]
    Group(GroupArgs),
    /// Project columns.
    #[command(alias = "col")]
    Column(ColumnArgs),
    /// Tags.
    Tag(TagArgs),
    /// Focus sessions: pomodoro and timing records.
    #[command(alias = "f")]
    Focus(FocusArgs),
    /// Countdowns.
    #[command(alias = "cd")]
    Countdown(CountdownArgs),
    /// Habits and habit check-ins.
    #[command(alias = "h")]
    Habit(Box<HabitArgs>),
    /// Course timetable: list, show, today, date, week, export-ics, archive-raw.
    #[command(alias = "tt", alias = "course")]
    Timetable(TimetableArgs),
    /// Generate shell completion scripts.
    Completions(CompletionsArgs),
}

/// `dida365 auth` arguments.
#[derive(Debug, Args)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommand,
}

/// Authentication subcommands.
#[derive(Debug, Subcommand)]
pub enum AuthCommand {
    /// Log in through the Dida365 OAuth2 flow.
    Login(LoginArgs),
    /// Manage the stored OpenAPI bearer token.
    Token(TokenArgs),
    /// Sign in to the web application and store the session cookie.
    WebLogin(WebLoginArgs),
    /// Manage the stored web session cookie.
    Cookie(CookieArgs),
    /// Revoke the current token with the Dida365 OAuth server.
    Revoke,
    /// Verify the current token against the OpenAPI.
    Status,
}

/// `dida365 auth web-login` arguments.
#[derive(Debug, Args)]
pub struct WebLoginArgs {
    /// Dida365 account name or email; prompted on stdin when omitted.
    #[arg(long)]
    pub username: Option<String>,

    /// Account password; read from stdin when omitted.
    #[arg(long, conflicts_with = "password_stdin")]
    pub password: Option<String>,

    /// Read the password from the first stdin line.
    #[arg(long)]
    pub password_stdin: bool,
}

/// `dida365 auth cookie` arguments.
#[derive(Debug, Args)]
pub struct CookieArgs {
    #[command(subcommand)]
    pub command: CookieCommand,
}

/// Cookie subcommands.
#[derive(Debug, Subcommand)]
pub enum CookieCommand {
    /// Store a web session cookie for the active profile.
    Set(CookieSetArgs),
    /// Print the resolved cookie, masked.
    Show,
    /// Remove the stored cookie.
    Clear,
}

/// `dida365 auth cookie set` arguments.
#[derive(Debug, Args)]
pub struct CookieSetArgs {
    /// Cookie value, with or without a leading `t=`; read from stdin when omitted.
    pub cookie: Option<String>,
}

/// `dida365 auth login` arguments.
#[derive(Debug, Args)]
pub struct LoginArgs {
    /// Read the authorization code from stdin instead of waiting for a callback.
    #[arg(long)]
    pub manual: bool,

    /// OAuth client id (defaults to the profile config).
    #[arg(long)]
    pub client_id: Option<String>,

    /// OAuth client secret (defaults to the profile config).
    #[arg(long)]
    pub client_secret: Option<String>,

    /// OAuth redirect URI (defaults to `http://127.0.0.1:<port>/callback`).
    #[arg(long)]
    pub redirect_uri: Option<String>,

    /// OAuth scope.
    #[arg(long, default_value = "tasks:read tasks:write")]
    pub scope: String,

    /// Local port for the OAuth callback listener.
    #[arg(long, default_value_t = 8765)]
    pub port: u16,
}

/// `dida365 auth token` arguments.
#[derive(Debug, Args)]
pub struct TokenArgs {
    #[command(subcommand)]
    pub command: TokenCommand,
}

/// Token subcommands.
#[derive(Debug, Subcommand)]
pub enum TokenCommand {
    /// Store a bearer token for the active profile.
    Set(TokenSetArgs),
    /// Print the resolved token, masked.
    Show,
    /// Remove the stored token.
    Clear,
}

/// `dida365 auth token set` arguments.
#[derive(Debug, Args)]
pub struct TokenSetArgs {
    /// Token value; when omitted it is read from stdin.
    pub token: Option<String>,
}

/// `dida365 preference` arguments.
#[derive(Debug, Args)]
pub struct PreferenceArgs {
    #[command(subcommand)]
    pub command: PreferenceCommand,
}

/// Preference subcommands.
#[derive(Debug, Subcommand)]
pub enum PreferenceCommand {
    /// Show account preferences.
    Get,
}

/// `dida365 timetable` arguments.
#[derive(Debug, Args)]
pub struct TimetableArgs {
    #[command(subcommand)]
    pub command: TimetableCommand,
}

/// Course timetable subcommands.
#[derive(Debug, Subcommand)]
pub enum TimetableCommand {
    /// List course timetables.
    List(TimetableListArgs),
    /// Show a timetable's schedule, or one week of it.
    Show(TimetableShowArgs),
    /// Show classes on today's date.
    Today(TimetableTodayArgs),
    /// Show classes on a specific date.
    Date(TimetableDateArgs),
    /// Show classes in a specific week, or the current week.
    Week(TimetableWeekArgs),
    /// Export the timetable as an RFC 5545 calendar.
    ExportIcs(TimetableExportIcsArgs),
    /// Post a raw body to the archive endpoint.
    ArchiveRaw(TimetableArchiveRawArgs),
}

/// `dida365 timetable list` arguments.
#[derive(Debug, Args)]
pub struct TimetableListArgs {
    /// List archived timetables instead of active ones.
    #[arg(long)]
    pub archived: bool,

    /// Only show timetables covering today.
    #[arg(long)]
    pub current: bool,

    /// IANA time zone, e.g. `Asia/Shanghai`.
    #[arg(long)]
    pub tz: Option<String>,
}

/// `dida365 timetable show` arguments.
#[derive(Debug, Args)]
pub struct TimetableShowArgs {
    /// Timetable id or name; defaults to the active semester.
    pub id_or_name: Option<String>,

    /// Only show this week number.
    #[arg(long)]
    pub week: Option<u32>,

    /// Keep duplicate lesson items.
    #[arg(long)]
    pub no_dedup: bool,

    /// IANA time zone, e.g. `Asia/Shanghai`.
    #[arg(long)]
    pub tz: Option<String>,
}

/// `dida365 timetable today` arguments.
#[derive(Debug, Args)]
pub struct TimetableTodayArgs {
    /// Timetable id or name; defaults to the active semester.
    #[arg(long)]
    pub timetable: Option<String>,

    /// IANA time zone, e.g. `Asia/Shanghai`.
    #[arg(long)]
    pub tz: Option<String>,

    /// Keep duplicate lesson items.
    #[arg(long)]
    pub no_dedup: bool,
}

/// `dida365 timetable date` arguments.
#[derive(Debug, Args)]
pub struct TimetableDateArgs {
    /// Date in `YYYY-MM-DD` form.
    pub date: String,

    /// Timetable id or name; defaults to the active semester.
    #[arg(long)]
    pub timetable: Option<String>,

    /// IANA time zone, e.g. `Asia/Shanghai`.
    #[arg(long)]
    pub tz: Option<String>,

    /// Keep duplicate lesson items.
    #[arg(long)]
    pub no_dedup: bool,
}

/// `dida365 timetable week` arguments.
#[derive(Debug, Args)]
pub struct TimetableWeekArgs {
    /// Week number; defaults to the current week.
    pub week: Option<u32>,

    /// Timetable id or name; defaults to the active semester.
    #[arg(long)]
    pub timetable: Option<String>,

    /// IANA time zone, e.g. `Asia/Shanghai`.
    #[arg(long)]
    pub tz: Option<String>,

    /// Keep duplicate lesson items.
    #[arg(long)]
    pub no_dedup: bool,
}

/// `dida365 timetable export-ics` arguments.
#[derive(Debug, Args)]
pub struct TimetableExportIcsArgs {
    /// Timetable id or name; defaults to the active semester.
    pub id_or_name: Option<String>,

    /// Write the calendar to this path instead of stdout.
    #[arg(long, short = 'o')]
    pub output: Option<String>,

    /// IANA time zone, e.g. `Asia/Shanghai`.
    #[arg(long)]
    pub tz: Option<String>,

    /// Keep duplicate lesson items.
    #[arg(long)]
    pub no_dedup: bool,
}

/// `dida365 timetable archive-raw` arguments.
#[derive(Debug, Args)]
pub struct TimetableArchiveRawArgs {
    /// JSON body to post.
    #[arg(long, required_unless_present = "file", conflicts_with = "file")]
    pub body: Option<String>,

    /// Read the JSON body from a file, or `-` for stdin.
    #[arg(
        long,
        value_name = "PATH",
        required_unless_present = "body",
        conflicts_with = "body"
    )]
    pub file: Option<String>,
}

/// Single focus type selector accepting labels or numeric wire values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FocusTypeArg {
    #[value(alias = "0")]
    Pomodoro,
    #[value(alias = "1")]
    Timing,
}

impl From<FocusTypeArg> for FocusType {
    fn from(value: FocusTypeArg) -> Self {
        match value {
            FocusTypeArg::Pomodoro => Self::Pomodoro,
            FocusTypeArg::Timing => Self::Timing,
        }
    }
}

/// Focus type filter for `focus list`, allowing both types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FocusFilterArg {
    #[value(alias = "0")]
    Pomodoro,
    #[value(alias = "1")]
    Timing,
    All,
}

impl FocusFilterArg {
    /// Types to request; `all` expands to pomodoro and timing.
    pub fn focus_types(self) -> Vec<FocusType> {
        match self {
            Self::Pomodoro => vec![FocusType::Pomodoro],
            Self::Timing => vec![FocusType::Timing],
            Self::All => vec![FocusType::Pomodoro, FocusType::Timing],
        }
    }
}

/// `dida365 focus` arguments.
#[derive(Debug, Args)]
pub struct FocusArgs {
    #[command(subcommand)]
    pub command: FocusCommand,
}

/// Focus subcommands.
#[derive(Debug, Subcommand)]
pub enum FocusCommand {
    /// Show one focus session.
    Get(FocusGetArgs),
    /// List focus sessions in a time range.
    List(FocusListArgs),
    /// Create a focus session.
    Create(FocusCreateArgs),
    /// Delete a focus session.
    Delete(FocusDeleteArgs),
}

/// `dida365 focus get` arguments.
#[derive(Debug, Args)]
pub struct FocusGetArgs {
    /// Focus identifier.
    pub focus_id: String,
    /// Focus type.
    #[arg(long = "type", value_enum)]
    pub focus_type: FocusTypeArg,
}

/// `dida365 focus list` arguments.
#[derive(Debug, Args)]
pub struct FocusListArgs {
    /// Range start (`2026-04-01`, `2026-04-01T00:00:00+0800`, `today`, ...).
    #[arg(long)]
    pub from: String,
    /// Range end.
    #[arg(long)]
    pub to: String,
    /// Focus type filter; `all` queries pomodoro and timing and merges them.
    #[arg(long = "type", value_enum, default_value = "all")]
    pub focus_type: FocusFilterArg,
}

/// `dida365 focus create` arguments.
#[derive(Debug, Args)]
pub struct FocusCreateArgs {
    /// Focus type.
    #[arg(long = "type", value_enum)]
    pub focus_type: FocusTypeArg,
    /// Related task identifier.
    #[arg(long)]
    pub task: Option<String>,
    /// Focus note, at most 5000 characters.
    #[arg(long)]
    pub note: Option<String>,
    /// Focus start time.
    #[arg(long)]
    pub start: Option<String>,
    /// Focus end time.
    #[arg(long)]
    pub end: Option<String>,
    /// Pause duration in seconds.
    #[arg(long)]
    pub pause: Option<i32>,
    /// Focus duration.
    #[arg(long)]
    pub duration: Option<i64>,
    /// Relation type, repeatable.
    #[arg(long = "relation")]
    pub relation: Vec<i32>,
}

/// `dida365 focus delete` arguments.
#[derive(Debug, Args)]
pub struct FocusDeleteArgs {
    /// Focus identifier.
    pub focus_id: String,
    /// Focus type.
    #[arg(long = "type", value_enum)]
    pub focus_type: FocusTypeArg,
}

/// `dida365 countdown` arguments.
#[derive(Debug, Args)]
pub struct CountdownArgs {
    #[command(subcommand)]
    pub command: CountdownCommand,
}

/// Countdown subcommands.
#[derive(Debug, Subcommand)]
pub enum CountdownCommand {
    /// List countdowns.
    List,
}

/// `dida365 habit` arguments.
#[derive(Debug, Args)]
pub struct HabitArgs {
    #[command(subcommand)]
    pub command: HabitCommand,
}

/// Habit subcommands.
#[derive(Debug, Subcommand)]
pub enum HabitCommand {
    /// List habits.
    List,
    /// Show one habit.
    Get(HabitGetArgs),
    /// List habit sections.
    Sections,
    /// Create a habit.
    Create(HabitCreateArgs),
    /// Update a habit.
    Update(HabitUpdateArgs),
    /// Create or update today's check-in.
    Checkin(HabitCheckinArgs),
    /// List check-ins over a date range.
    Checkins(HabitCheckinsArgs),
}

/// `dida365 habit get` arguments.
#[derive(Debug, Args)]
pub struct HabitGetArgs {
    /// Habit identifier.
    pub habit_id: String,
}

/// Optional habit creation and update fields.
#[derive(Debug, Args)]
pub struct HabitFieldsArgs {
    /// Habit icon resource.
    #[arg(long)]
    pub icon: Option<String>,
    /// Habit color.
    #[arg(long)]
    pub color: Option<String>,
    /// Habit sort order.
    #[arg(long = "sort-order")]
    pub sort_order: Option<i64>,
    /// Habit status.
    #[arg(long)]
    pub status: Option<i32>,
    /// Encouragement message.
    #[arg(long)]
    pub encouragement: Option<String>,
    /// Habit type, for example `Boolean`.
    #[arg(long = "type")]
    pub habit_type: Option<String>,
    /// Habit goal.
    #[arg(long)]
    pub goal: Option<f64>,
    /// Habit step.
    #[arg(long)]
    pub step: Option<f64>,
    /// Habit unit.
    #[arg(long)]
    pub unit: Option<String>,
    /// Repeat rule, for example `RRULE:FREQ=DAILY;INTERVAL=1`.
    #[arg(long = "repeat")]
    pub repeat_rule: Option<String>,
    /// Reminder, repeatable.
    #[arg(long = "reminder", allow_hyphen_values = true)]
    pub reminders: Vec<String>,
    /// Enable value recording.
    #[arg(long = "record-enable", num_args = 0..=1, default_missing_value = "true")]
    pub record_enable: Option<bool>,
    /// Habit section identifier.
    #[arg(long = "section")]
    pub section_id: Option<String>,
    /// Target days.
    #[arg(long = "target-days")]
    pub target_days: Option<i32>,
    /// Target start date (`YYYYMMDD` or `YYYY-MM-DD`).
    #[arg(long = "target-start", allow_hyphen_values = true)]
    pub target_start_date: Option<String>,
    /// Completed cycles.
    #[arg(long = "completed-cycles")]
    pub completed_cycles: Option<i32>,
    /// Excluded date, repeatable.
    #[arg(long = "ex-date", allow_hyphen_values = true)]
    pub ex_dates: Vec<String>,
    /// Habit style.
    #[arg(long)]
    pub style: Option<i32>,
}

/// `dida365 habit create` arguments.
#[derive(Debug, Args)]
pub struct HabitCreateArgs {
    /// Habit name, at most 1000 characters.
    #[arg(long)]
    pub name: String,
    #[command(flatten)]
    pub fields: HabitFieldsArgs,
}

/// `dida365 habit update` arguments.
#[derive(Debug, Args)]
pub struct HabitUpdateArgs {
    /// Habit identifier.
    pub habit_id: String,
    /// New habit name, at most 1000 characters.
    #[arg(long)]
    pub name: Option<String>,
    #[command(flatten)]
    pub fields: HabitFieldsArgs,
}

/// `dida365 habit checkin` arguments.
#[derive(Debug, Args)]
pub struct HabitCheckinArgs {
    /// Habit identifier.
    pub habit_id: String,
    /// Check-in date (`YYYYMMDD`, `YYYY-MM-DD`, or `today`).
    #[arg(long, default_value = "today")]
    pub date: String,
    /// Check-in value.
    #[arg(long)]
    pub value: Option<f64>,
    /// Check-in goal.
    #[arg(long)]
    pub goal: Option<f64>,
    /// Check-in status.
    #[arg(long)]
    pub status: Option<i32>,
    /// Check-in time.
    #[arg(long)]
    pub time: Option<String>,
    /// Operation time.
    #[arg(long = "op-time")]
    pub op_time: Option<String>,
}

/// `dida365 habit checkins` arguments.
#[derive(Debug, Args)]
pub struct HabitCheckinsArgs {
    /// Comma-separated habit identifiers.
    #[arg(long = "habits")]
    pub habits: String,
    /// Range start (`YYYYMMDD`, `YYYY-MM-DD`, or `today`).
    #[arg(long)]
    pub from: String,
    /// Range end.
    #[arg(long)]
    pub to: String,
}

/// `dida365 completions` arguments.
#[derive(Debug, Args)]
pub struct CompletionsArgs {
    /// Shell to generate completions for.
    pub shell: Shell,
}

/// Project view mode accepted on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ViewModeArg {
    List,
    Kanban,
    Timeline,
}

impl From<ViewModeArg> for ViewMode {
    fn from(value: ViewModeArg) -> Self {
        match value {
            ViewModeArg::List => Self::List,
            ViewModeArg::Kanban => Self::Kanban,
            ViewModeArg::Timeline => Self::Timeline,
        }
    }
}

/// Project kind accepted on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ProjectKindArg {
    #[value(name = "TASK")]
    Task,
    #[value(name = "NOTE")]
    Note,
}

impl From<ProjectKindArg> for ProjectKind {
    fn from(value: ProjectKindArg) -> Self {
        match value {
            ProjectKindArg::Task => Self::Task,
            ProjectKindArg::Note => Self::Note,
        }
    }
}

/// `dida365 project` arguments.
#[derive(Debug, Args)]
pub struct ProjectArgs {
    #[command(subcommand)]
    pub command: ProjectCommand,
}

/// Project subcommands.
#[derive(Debug, Subcommand)]
pub enum ProjectCommand {
    /// List projects.
    List(ProjectListArgs),
    /// Show one project.
    Get(ProjectIdArgs),
    /// Show a project with its undone tasks and columns.
    Data(ProjectIdArgs),
    /// List the members of a project.
    Members(ProjectIdArgs),
    /// Create a project.
    Create(ProjectCreateArgs),
    /// Update a project.
    Update(ProjectUpdateArgs),
    /// Delete a project.
    Delete(ProjectIdArgs),
}

/// `dida365 project list` arguments.
#[derive(Debug, Args)]
pub struct ProjectListArgs {
    /// Zero-based result offset.
    #[arg(long)]
    pub offset: Option<i64>,

    /// Maximum number of projects to return.
    #[arg(long)]
    pub limit: Option<i64>,
}

/// `dida365 project <get|data|members|delete>` arguments.
#[derive(Debug, Args)]
pub struct ProjectIdArgs {
    /// Project identifier; `inbox` is accepted by `project data`.
    pub project_id: String,
}

/// `dida365 project create` arguments.
#[derive(Debug, Args)]
pub struct ProjectCreateArgs {
    /// Name of the project.
    #[arg(long)]
    pub name: String,

    /// Color of the project, e.g. `#F18181`.
    #[arg(long)]
    pub color: Option<String>,

    /// Sort order value of the project.
    #[arg(long)]
    pub sort_order: Option<i64>,

    /// View mode of the project.
    #[arg(long, value_enum)]
    pub view_mode: Option<ViewModeArg>,

    /// Project kind.
    #[arg(long, value_enum)]
    pub kind: Option<ProjectKindArg>,
}

/// `dida365 project update` arguments.
#[derive(Debug, Args)]
pub struct ProjectUpdateArgs {
    /// Project identifier.
    pub project_id: String,

    /// New name of the project.
    #[arg(long)]
    pub name: Option<String>,

    /// New color of the project.
    #[arg(long)]
    pub color: Option<String>,

    /// New sort order value of the project.
    #[arg(long)]
    pub sort_order: Option<i64>,

    /// New view mode of the project.
    #[arg(long, value_enum)]
    pub view_mode: Option<ViewModeArg>,

    /// New project kind.
    #[arg(long, value_enum)]
    pub kind: Option<ProjectKindArg>,
}

/// `dida365 group` arguments.
#[derive(Debug, Args)]
pub struct GroupArgs {
    #[command(subcommand)]
    pub command: GroupCommand,
}

/// Project group subcommands.
#[derive(Debug, Subcommand)]
pub enum GroupCommand {
    /// List project groups.
    List,
    /// Create a project group.
    Create(GroupCreateArgs),
    /// Rename a project group.
    Update(GroupUpdateArgs),
    /// Delete a project group.
    Delete(GroupIdArgs),
}

/// `dida365 group create` arguments.
#[derive(Debug, Args)]
pub struct GroupCreateArgs {
    /// Name of the project group (max 64 chars).
    #[arg(long)]
    pub name: String,
}

/// `dida365 group update` arguments.
#[derive(Debug, Args)]
pub struct GroupUpdateArgs {
    /// Project group identifier.
    pub group_id: String,

    /// New name of the project group (max 64 chars).
    #[arg(long)]
    pub name: String,
}

/// `dida365 group delete` arguments.
#[derive(Debug, Args)]
pub struct GroupIdArgs {
    /// Project group identifier.
    pub group_id: String,
}

/// `dida365 column` arguments.
#[derive(Debug, Args)]
pub struct ColumnArgs {
    #[command(subcommand)]
    pub command: ColumnCommand,
}

/// Column subcommands.
#[derive(Debug, Subcommand)]
pub enum ColumnCommand {
    /// List the columns of a project.
    List(ColumnListArgs),
    /// Create a column in a project.
    Create(ColumnCreateArgs),
    /// Rename a column in a project.
    Update(ColumnUpdateArgs),
}

/// `dida365 column list` arguments.
#[derive(Debug, Args)]
pub struct ColumnListArgs {
    /// Project identifier.
    pub project_id: String,
}

/// `dida365 column create` arguments.
#[derive(Debug, Args)]
pub struct ColumnCreateArgs {
    /// Project identifier.
    pub project_id: String,

    /// Column name (max 1000 chars).
    #[arg(long)]
    pub name: String,
}

/// `dida365 column update` arguments.
#[derive(Debug, Args)]
pub struct ColumnUpdateArgs {
    /// Project identifier.
    pub project_id: String,

    /// Column identifier.
    pub column_id: String,

    /// New column name (max 1000 chars).
    #[arg(long)]
    pub name: String,
}

/// `dida365 tag` arguments.
#[derive(Debug, Args)]
pub struct TagArgs {
    #[command(subcommand)]
    pub command: TagCommand,
}

/// Tag subcommands.
#[derive(Debug, Subcommand)]
pub enum TagCommand {
    /// List tags.
    List,
    /// Create a tag.
    Create(TagCreateArgs),
}

/// `dida365 tag create` arguments.
#[derive(Debug, Args)]
pub struct TagCreateArgs {
    /// Tag name; normalized to trimmed lowercase when `--label` is omitted.
    pub name: String,

    /// Tag label; defaults to the normalized name.
    #[arg(long)]
    pub label: Option<String>,
}

/// `dida365 task` arguments.
#[derive(Debug, Args)]
pub struct TaskArgs {
    #[command(subcommand)]
    pub command: TaskCommand,
}

/// Task subcommands.
#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    /// Show one task.
    Get(TaskGetArgs),
    /// Create a task.
    Create(TaskCreateArgs),
    /// Update a task.
    Update(TaskUpdateArgs),
    /// Complete one task.
    Complete(TaskCompleteArgs),
    /// Complete up to 50 tasks.
    CompleteBatch(TaskCompleteBatchArgs),
    /// Delete a task.
    Delete(TaskDeleteArgs),
    /// Move tasks between projects.
    Move(TaskMoveArgs),
    /// Create and update tasks from a JSON file.
    Batch(TaskBatchArgs),
    /// Assign a task to a project member.
    Assign(TaskAssignArgs),
    /// Remove a task's assignee.
    Unassign(TaskUnassignArgs),
    /// List completed tasks in a date range.
    Completed(TaskCompletedArgs),
    /// Filter tasks.
    Filter(TaskFilterArgs),
    /// List undone tasks in a date range.
    Undone(TaskUndoneArgs),
    /// Search tasks.
    Search(TaskSearchArgs),
    /// Manage task comments.
    Comment(TaskCommentArgs),
}

/// `dida365 task get` arguments.
#[derive(Debug, Args)]
pub struct TaskGetArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// `dida365 task create` arguments.
#[derive(Debug, Args)]
pub struct TaskCreateArgs {
    /// Task title.
    #[arg(long)]
    pub title: Option<String>,
    /// Project identifier.
    #[arg(long = "project")]
    pub project_id: Option<String>,
    /// Task content.
    #[arg(long)]
    pub content: Option<String>,
    /// Task description.
    #[arg(long)]
    pub desc: Option<String>,
    /// Mark the task as all-day.
    #[arg(long)]
    pub all_day: bool,
    /// Start datetime.
    #[arg(long)]
    pub start: Option<String>,
    /// Due datetime.
    #[arg(long)]
    pub due: Option<String>,
    /// IANA time zone.
    #[arg(long = "tz")]
    pub time_zone: Option<String>,
    /// Reminder trigger; repeatable.
    #[arg(long = "reminder")]
    pub reminders: Vec<String>,
    /// Tag; repeatable.
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    /// Recurrence rule.
    #[arg(long = "repeat")]
    pub repeat: Option<String>,
    /// Recurrence origin.
    #[arg(long = "repeat-from")]
    pub repeat_from: Option<RepeatFrom>,
    /// Task priority.
    #[arg(long)]
    pub priority: Option<Priority>,
    /// Sort order.
    #[arg(long)]
    pub sort_order: Option<i64>,
    /// Task kind.
    #[arg(long)]
    pub kind: Option<TaskKind>,
    /// Parent task identifier.
    #[arg(long)]
    pub parent: Option<String>,
    /// Checklist item title; repeatable.
    #[arg(long = "item")]
    pub items: Vec<String>,
    /// Checklist items as a JSON array.
    #[arg(long = "items-json", conflicts_with = "items")]
    pub items_json: Option<String>,
    /// Load a complete request from a JSON file, or `-` for stdin.
    #[arg(long = "from-json")]
    pub from_json: Option<String>,
}

/// `dida365 task update` arguments.
#[derive(Debug, Args)]
pub struct TaskUpdateArgs {
    /// Task identifier.
    pub task_id: String,
    /// Project identifier.
    #[arg(long = "project")]
    pub project_id: String,
    /// New title.
    #[arg(long)]
    pub title: Option<String>,
    /// New content.
    #[arg(long)]
    pub content: Option<String>,
    /// New description.
    #[arg(long)]
    pub desc: Option<String>,
    /// Mark the task as all-day.
    #[arg(long)]
    pub all_day: bool,
    /// Start datetime.
    #[arg(long)]
    pub start: Option<String>,
    /// Due datetime.
    #[arg(long)]
    pub due: Option<String>,
    /// IANA time zone.
    #[arg(long = "tz")]
    pub time_zone: Option<String>,
    /// Reminder trigger; repeatable.
    #[arg(long = "reminder")]
    pub reminders: Vec<String>,
    /// Tag; repeatable.
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    /// Recurrence rule.
    #[arg(long = "repeat")]
    pub repeat: Option<String>,
    /// Recurrence origin.
    #[arg(long = "repeat-from")]
    pub repeat_from: Option<RepeatFrom>,
    /// Task priority.
    #[arg(long)]
    pub priority: Option<Priority>,
    /// Sort order.
    #[arg(long)]
    pub sort_order: Option<i64>,
    /// Task kind.
    #[arg(long)]
    pub kind: Option<TaskKind>,
    /// Parent task identifier.
    #[arg(long)]
    pub parent: Option<String>,
    /// Checklist item title; repeatable.
    #[arg(long = "item")]
    pub items: Vec<String>,
    /// Checklist items as a JSON array.
    #[arg(long = "items-json", conflicts_with = "items")]
    pub items_json: Option<String>,
    /// Load a partial request from a JSON file, or `-` for stdin.
    #[arg(long = "from-json")]
    pub from_json: Option<String>,
}

/// `dida365 task complete` arguments.
#[derive(Debug, Args)]
pub struct TaskCompleteArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// `dida365 task complete-batch` arguments.
#[derive(Debug, Args)]
pub struct TaskCompleteBatchArgs {
    /// Project identifier, when the tasks share one.
    #[arg(long = "project")]
    pub project_id: Option<String>,
    /// Task identifiers.
    #[arg(required = true)]
    pub task_ids: Vec<String>,
}

/// `dida365 task delete` arguments.
#[derive(Debug, Args)]
pub struct TaskDeleteArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// `dida365 task move` arguments.
#[derive(Debug, Args)]
pub struct TaskMoveArgs {
    /// Source project identifier.
    #[arg(long = "from")]
    pub from_project_id: Option<String>,
    /// Destination project identifier.
    #[arg(long = "to")]
    pub to_project_id: Option<String>,
    /// Task identifiers.
    pub task_ids: Vec<String>,
    /// Load move operations from a JSON file, or `-` for stdin.
    #[arg(long = "from-json")]
    pub from_json: Option<String>,
}

/// `dida365 task batch` arguments.
#[derive(Debug, Args)]
pub struct TaskBatchArgs {
    /// JSON request file, or `-` for stdin.
    #[arg(long)]
    pub file: String,
}

/// `dida365 task assign` arguments.
#[derive(Debug, Args)]
pub struct TaskAssignArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
    /// Username to assign.
    #[arg(long = "to")]
    pub assignee: String,
}

/// `dida365 task unassign` arguments.
#[derive(Debug, Args)]
pub struct TaskUnassignArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// `dida365 task completed` arguments.
#[derive(Debug, Args)]
pub struct TaskCompletedArgs {
    /// Project identifier; repeatable.
    #[arg(long = "project")]
    pub project_ids: Vec<String>,
    /// Range start datetime.
    #[arg(long)]
    pub start: Option<String>,
    /// Range end datetime.
    #[arg(long)]
    pub end: Option<String>,
}

/// `dida365 task filter` arguments.
#[derive(Debug, Args)]
pub struct TaskFilterArgs {
    /// Project identifier; repeatable.
    #[arg(long = "project")]
    pub project_ids: Vec<String>,
    /// Range start datetime.
    #[arg(long)]
    pub start: Option<String>,
    /// Range end datetime.
    #[arg(long)]
    pub end: Option<String>,
    /// Priority; repeatable.
    #[arg(long)]
    pub priority: Vec<Priority>,
    /// Tag; repeatable.
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    /// Task kind; repeatable.
    #[arg(long)]
    pub kind: Vec<TaskKind>,
    /// Task status; repeatable.
    #[arg(long, allow_hyphen_values = true)]
    pub status: Vec<TaskStatus>,
}

/// `dida365 task undone` arguments.
#[derive(Debug, Args)]
pub struct TaskUndoneArgs {
    /// Range start datetime; defaults to today.
    #[arg(long)]
    pub start: Option<String>,
    /// Range end datetime; defaults to today plus `--days`.
    #[arg(long)]
    pub end: Option<String>,
    /// Default span in days when the range is omitted.
    #[arg(long, default_value_t = 14, value_parser = clap::value_parser!(u8).range(1..=14))]
    pub days: u8,
    /// Project identifier; repeatable.
    #[arg(long = "project")]
    pub project_ids: Vec<String>,
    /// Task identifier; repeatable.
    #[arg(long = "task")]
    pub task_ids: Vec<String>,
}

/// `dida365 task search` arguments.
#[derive(Debug, Args)]
pub struct TaskSearchArgs {
    /// Search keywords.
    pub keywords: Option<String>,
    /// Project identifier; repeatable.
    #[arg(long = "project")]
    pub project_ids: Vec<String>,
    /// Tag; repeatable.
    #[arg(long = "tag")]
    pub tags: Vec<String>,
    /// Task status; repeatable.
    #[arg(long, allow_hyphen_values = true)]
    pub status: Vec<TaskStatus>,
    /// Earliest due datetime.
    #[arg(long = "due-from")]
    pub due_from: Option<String>,
    /// Latest due datetime.
    #[arg(long = "due-to")]
    pub due_to: Option<String>,
}

/// `dida365 task comment` arguments.
#[derive(Debug, Args)]
pub struct TaskCommentArgs {
    #[command(subcommand)]
    pub command: TaskCommentCommand,
}

/// Task comment subcommands.
#[derive(Debug, Subcommand)]
pub enum TaskCommentCommand {
    /// List a task's comments.
    List(TaskCommentListArgs),
    /// Add a comment to a task.
    Add(TaskCommentAddArgs),
    /// Delete a task comment.
    Delete(TaskCommentDeleteArgs),
}

/// `dida365 task comment list` arguments.
#[derive(Debug, Args)]
pub struct TaskCommentListArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
}

/// `dida365 task comment add` arguments.
#[derive(Debug, Args)]
pub struct TaskCommentAddArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
    /// Comment text.
    pub text: String,
}

/// `dida365 task comment delete` arguments.
#[derive(Debug, Args)]
pub struct TaskCommentDeleteArgs {
    /// Project identifier.
    pub project_id: String,
    /// Task identifier.
    pub task_id: String,
    /// Comment identifier.
    pub comment_id: String,
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(args).expect("valid arguments")
    }

    #[test]
    fn parses_global_flags() {
        let cli = parse(&[
            "dida365",
            "--format",
            "compact",
            "--token",
            "tok",
            "--cookie",
            "web-cookie",
            "--profile",
            "work",
            "--api-base",
            "https://api.example.test",
            "--oauth-base",
            "https://oauth.example.test",
            "--no-color",
            "auth",
            "status",
        ]);

        assert_eq!(cli.format, Some(FormatArg::Compact));
        assert!(!cli.json);
        assert_eq!(cli.token.as_deref(), Some("tok"));
        assert_eq!(cli.cookie.as_deref(), Some("web-cookie"));
        assert_eq!(cli.profile, "work");
        assert_eq!(cli.api_base.as_deref(), Some("https://api.example.test"));
        assert_eq!(
            cli.oauth_base.as_deref(),
            Some("https://oauth.example.test")
        );
        assert!(cli.no_color);
        assert!(matches!(
            cli.command,
            Commands::Auth(AuthArgs {
                command: AuthCommand::Status
            })
        ));
    }

    #[test]
    fn json_flag_conflicts_with_format() {
        let result =
            Cli::try_parse_from(["dida365", "--json", "--format", "table", "auth", "status"]);
        assert!(result.is_err());
    }

    #[test]
    fn parses_auth_login_flags() {
        let cli = parse(&[
            "dida365",
            "auth",
            "login",
            "--manual",
            "--client-id",
            "id",
            "--client-secret",
            "secret",
            "--redirect-uri",
            "http://127.0.0.1:9000/callback",
            "--scope",
            "tasks:read",
            "--port",
            "9000",
        ]);

        let Commands::Auth(AuthArgs {
            command: AuthCommand::Login(args),
        }) = cli.command
        else {
            panic!("expected auth login");
        };
        assert!(args.manual);
        assert_eq!(args.client_id.as_deref(), Some("id"));
        assert_eq!(args.client_secret.as_deref(), Some("secret"));
        assert_eq!(
            args.redirect_uri.as_deref(),
            Some("http://127.0.0.1:9000/callback")
        );
        assert_eq!(args.scope, "tasks:read");
        assert_eq!(args.port, 9000);
    }

    #[test]
    fn parses_token_subcommands() {
        let cli = parse(&["dida365", "auth", "token", "set", "abc"]);
        let Commands::Auth(AuthArgs {
            command:
                AuthCommand::Token(TokenArgs {
                    command: TokenCommand::Set(args),
                }),
        }) = cli.command
        else {
            panic!("expected token set");
        };
        assert_eq!(args.token.as_deref(), Some("abc"));

        let cli = parse(&["dida365", "auth", "token", "show"]);
        assert!(matches!(
            cli.command,
            Commands::Auth(AuthArgs {
                command: AuthCommand::Token(TokenArgs {
                    command: TokenCommand::Show
                })
            })
        ));

        let cli = parse(&["dida365", "auth", "token", "clear"]);
        assert!(matches!(
            cli.command,
            Commands::Auth(AuthArgs {
                command: AuthCommand::Token(TokenArgs {
                    command: TokenCommand::Clear
                })
            })
        ));
    }

    #[test]
    fn parses_web_login_flags() {
        let cli = parse(&[
            "dida365",
            "auth",
            "web-login",
            "--username",
            "u@example.com",
            "--password",
            "pw",
        ]);
        let Commands::Auth(AuthArgs {
            command: AuthCommand::WebLogin(args),
        }) = cli.command
        else {
            panic!("expected auth web-login");
        };
        assert_eq!(args.username.as_deref(), Some("u@example.com"));
        assert_eq!(args.password.as_deref(), Some("pw"));
        assert!(!args.password_stdin);

        let cli = parse(&["dida365", "auth", "web-login", "--password-stdin"]);
        let Commands::Auth(AuthArgs {
            command: AuthCommand::WebLogin(args),
        }) = cli.command
        else {
            panic!("expected auth web-login");
        };
        assert!(args.username.is_none());
        assert!(args.password.is_none());
        assert!(args.password_stdin);

        assert!(
            Cli::try_parse_from([
                "dida365",
                "auth",
                "web-login",
                "--password",
                "pw",
                "--password-stdin"
            ])
            .is_err()
        );
    }

    #[test]
    fn parses_cookie_subcommands() {
        let cli = parse(&["dida365", "auth", "cookie", "set", "abc"]);
        let Commands::Auth(AuthArgs {
            command:
                AuthCommand::Cookie(CookieArgs {
                    command: CookieCommand::Set(args),
                }),
        }) = cli.command
        else {
            panic!("expected cookie set");
        };
        assert_eq!(args.cookie.as_deref(), Some("abc"));

        let cli = parse(&["dida365", "auth", "cookie", "show"]);
        assert!(matches!(
            cli.command,
            Commands::Auth(AuthArgs {
                command: AuthCommand::Cookie(CookieArgs {
                    command: CookieCommand::Show
                })
            })
        ));

        let cli = parse(&["dida365", "auth", "cookie", "clear"]);
        assert!(matches!(
            cli.command,
            Commands::Auth(AuthArgs {
                command: AuthCommand::Cookie(CookieArgs {
                    command: CookieCommand::Clear
                })
            })
        ));
    }

    #[test]
    fn parses_preference_alias_and_completions() {
        let cli = parse(&["dida365", "pref", "get"]);
        assert!(matches!(
            cli.command,
            Commands::Preference(PreferenceArgs {
                command: PreferenceCommand::Get
            })
        ));

        let cli = parse(&["dida365", "completions", "bash"]);
        let Commands::Completions(args) = cli.command else {
            panic!("expected completions");
        };
        assert_eq!(args.shell, Shell::Bash);
    }

    #[test]
    fn defaults_profile_and_requires_subcommand() {
        let cli = parse(&["dida365", "auth", "status"]);
        assert_eq!(cli.profile, "default");
        assert!(!cli.no_color);
        assert!(Cli::try_parse_from(["dida365"]).is_err());
    }

    #[test]
    fn parses_project_commands_and_alias() {
        let cli = parse(&["dida365", "p", "list", "--offset", "10", "--limit", "5"]);
        let Commands::Project(ProjectArgs {
            command: ProjectCommand::List(args),
        }) = cli.command
        else {
            panic!("expected project list");
        };
        assert_eq!(args.offset, Some(10));
        assert_eq!(args.limit, Some(5));

        let cli = parse(&["dida365", "project", "get", "p1"]);
        let Commands::Project(ProjectArgs {
            command: ProjectCommand::Get(args),
        }) = cli.command
        else {
            panic!("expected project get");
        };
        assert_eq!(args.project_id, "p1");

        for (verb, expected) in [
            ("data", "data"),
            ("members", "members"),
            ("delete", "delete"),
        ] {
            let cli = parse(&["dida365", "project", verb, "p1"]);
            let project_id = match cli.command {
                Commands::Project(ProjectArgs { command }) => match (expected, command) {
                    ("data", ProjectCommand::Data(args))
                    | ("members", ProjectCommand::Members(args))
                    | ("delete", ProjectCommand::Delete(args)) => args.project_id,
                    (_, other) => panic!("unexpected project command: {other:?}"),
                },
                other => panic!("unexpected command: {other:?}"),
            };
            assert_eq!(project_id, "p1");
        }
    }

    #[test]
    fn parses_project_create_and_update_flags() {
        let cli = parse(&[
            "dida365",
            "project",
            "create",
            "--name",
            "Work",
            "--color",
            "#F18181",
            "--sort-order",
            "3",
            "--view-mode",
            "kanban",
            "--kind",
            "NOTE",
        ]);
        let Commands::Project(ProjectArgs {
            command: ProjectCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected project create");
        };
        assert_eq!(args.name, "Work");
        assert_eq!(args.color.as_deref(), Some("#F18181"));
        assert_eq!(args.sort_order, Some(3));
        assert_eq!(args.view_mode, Some(ViewModeArg::Kanban));
        assert_eq!(args.kind, Some(ProjectKindArg::Note));

        let cli = parse(&[
            "dida365",
            "project",
            "update",
            "p1",
            "--view-mode",
            "timeline",
        ]);
        let Commands::Project(ProjectArgs {
            command: ProjectCommand::Update(args),
        }) = cli.command
        else {
            panic!("expected project update");
        };
        assert_eq!(args.project_id, "p1");
        assert!(args.name.is_none());
        assert_eq!(args.view_mode, Some(ViewModeArg::Timeline));
        assert!(args.kind.is_none());
    }

    #[test]
    fn rejects_invalid_project_enums_and_missing_args() {
        assert!(
            Cli::try_parse_from([
                "dida365",
                "project",
                "create",
                "--name",
                "x",
                "--view-mode",
                "board"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "dida365", "project", "create", "--name", "x", "--kind", "task"
            ])
            .is_err()
        );
        assert!(Cli::try_parse_from(["dida365", "project", "get"]).is_err());
        assert!(Cli::try_parse_from(["dida365", "project", "create"]).is_err());
    }

    #[test]
    fn parses_group_commands_and_alias() {
        let cli = parse(&["dida365", "pg", "list"]);
        assert!(matches!(
            cli.command,
            Commands::Group(GroupArgs {
                command: GroupCommand::List
            })
        ));

        let cli = parse(&["dida365", "group", "create", "--name", "Group"]);
        let Commands::Group(GroupArgs {
            command: GroupCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected group create");
        };
        assert_eq!(args.name, "Group");

        let cli = parse(&["dida365", "group", "update", "g1", "--name", "Renamed"]);
        let Commands::Group(GroupArgs {
            command: GroupCommand::Update(args),
        }) = cli.command
        else {
            panic!("expected group update");
        };
        assert_eq!(args.group_id, "g1");
        assert_eq!(args.name, "Renamed");

        let cli = parse(&["dida365", "group", "delete", "g1"]);
        let Commands::Group(GroupArgs {
            command: GroupCommand::Delete(args),
        }) = cli.command
        else {
            panic!("expected group delete");
        };
        assert_eq!(args.group_id, "g1");

        assert!(Cli::try_parse_from(["dida365", "group", "create"]).is_err());
        assert!(Cli::try_parse_from(["dida365", "group", "update", "g1"]).is_err());
    }

    #[test]
    fn parses_column_commands_and_alias() {
        let cli = parse(&["dida365", "col", "list", "p1"]);
        let Commands::Column(ColumnArgs {
            command: ColumnCommand::List(args),
        }) = cli.command
        else {
            panic!("expected column list");
        };
        assert_eq!(args.project_id, "p1");

        let cli = parse(&["dida365", "column", "create", "p1", "--name", "Todo"]);
        let Commands::Column(ColumnArgs {
            command: ColumnCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected column create");
        };
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.name, "Todo");

        let cli = parse(&["dida365", "column", "update", "p1", "c1", "--name", "Doing"]);
        let Commands::Column(ColumnArgs {
            command: ColumnCommand::Update(args),
        }) = cli.command
        else {
            panic!("expected column update");
        };
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.column_id, "c1");
        assert_eq!(args.name, "Doing");

        assert!(Cli::try_parse_from(["dida365", "column", "list"]).is_err());
        assert!(Cli::try_parse_from(["dida365", "column", "update", "p1", "c1"]).is_err());
    }

    #[test]
    fn parses_tag_commands() {
        let cli = parse(&["dida365", "tag", "list"]);
        assert!(matches!(
            cli.command,
            Commands::Tag(TagArgs {
                command: TagCommand::List
            })
        ));

        let cli = parse(&["dida365", "tag", "create", "work"]);
        let Commands::Tag(TagArgs {
            command: TagCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected tag create");
        };
        assert_eq!(args.name, "work");
        assert!(args.label.is_none());

        let cli = parse(&["dida365", "tag", "create", "work", "--label", "Work"]);
        let Commands::Tag(TagArgs {
            command: TagCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected tag create");
        };
        assert_eq!(args.label.as_deref(), Some("Work"));

        assert!(Cli::try_parse_from(["dida365", "tag", "create"]).is_err());
    }

    #[test]
    fn parses_timetable_list_and_aliases() {
        let cli = parse(&[
            "dida365",
            "tt",
            "list",
            "--archived",
            "--current",
            "--tz",
            "Asia/Shanghai",
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::List(args),
        }) = cli.command
        else {
            panic!("expected timetable list");
        };
        assert!(args.archived);
        assert!(args.current);
        assert_eq!(args.tz.as_deref(), Some("Asia/Shanghai"));

        let cli = parse(&["dida365", "course", "list"]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::List(args),
        }) = cli.command
        else {
            panic!("expected timetable list");
        };
        assert!(!args.archived);
        assert!(!args.current);
        assert!(args.tz.is_none());
    }

    #[test]
    fn parses_timetable_show() {
        let cli = parse(&[
            "dida365",
            "timetable",
            "show",
            "一",
            "--week",
            "3",
            "--no-dedup",
            "--tz",
            "Asia/Shanghai",
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::Show(args),
        }) = cli.command
        else {
            panic!("expected timetable show");
        };
        assert_eq!(args.id_or_name.as_deref(), Some("一"));
        assert_eq!(args.week, Some(3));
        assert!(args.no_dedup);
        assert_eq!(args.tz.as_deref(), Some("Asia/Shanghai"));

        let cli = parse(&["dida365", "timetable", "show"]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::Show(args),
        }) = cli.command
        else {
            panic!("expected timetable show");
        };
        assert!(args.id_or_name.is_none());
        assert!(args.week.is_none());
        assert!(!args.no_dedup);
    }

    #[test]
    fn parses_timetable_today_date_and_week() {
        let cli = parse(&[
            "dida365",
            "timetable",
            "today",
            "--timetable",
            "一",
            "--no-dedup",
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::Today(args),
        }) = cli.command
        else {
            panic!("expected timetable today");
        };
        assert_eq!(args.timetable.as_deref(), Some("一"));
        assert!(args.no_dedup);

        let cli = parse(&[
            "dida365",
            "timetable",
            "date",
            "2025-10-15",
            "--timetable",
            "一",
            "--tz",
            "Asia/Shanghai",
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::Date(args),
        }) = cli.command
        else {
            panic!("expected timetable date");
        };
        assert_eq!(args.date, "2025-10-15");
        assert_eq!(args.timetable.as_deref(), Some("一"));
        assert_eq!(args.tz.as_deref(), Some("Asia/Shanghai"));

        let cli = parse(&[
            "dida365",
            "timetable",
            "week",
            "12",
            "--timetable",
            "2026-2027-1",
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::Week(args),
        }) = cli.command
        else {
            panic!("expected timetable week");
        };
        assert_eq!(args.week, Some(12));
        assert_eq!(args.timetable.as_deref(), Some("2026-2027-1"));

        let cli = parse(&["dida365", "timetable", "week"]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::Week(args),
        }) = cli.command
        else {
            panic!("expected timetable week");
        };
        assert!(args.week.is_none());
    }

    #[test]
    fn parses_timetable_export_ics() {
        let cli = parse(&[
            "dida365",
            "timetable",
            "export-ics",
            "一",
            "--output",
            "schedule.ics",
            "--no-dedup",
            "--tz",
            "Asia/Shanghai",
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::ExportIcs(args),
        }) = cli.command
        else {
            panic!("expected timetable export-ics");
        };
        assert_eq!(args.id_or_name.as_deref(), Some("一"));
        assert_eq!(args.output.as_deref(), Some("schedule.ics"));
        assert!(args.no_dedup);
        assert_eq!(args.tz.as_deref(), Some("Asia/Shanghai"));

        let cli = parse(&["dida365", "timetable", "export-ics"]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::ExportIcs(args),
        }) = cli.command
        else {
            panic!("expected timetable export-ics");
        };
        assert!(args.id_or_name.is_none());
        assert!(args.output.is_none());
    }

    #[test]
    fn parses_timetable_archive_raw() {
        let cli = parse(&[
            "dida365",
            "timetable",
            "archive-raw",
            "--body",
            r#"{"timetableIds":["abc"]}"#,
        ]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::ArchiveRaw(args),
        }) = cli.command
        else {
            panic!("expected timetable archive-raw");
        };
        assert_eq!(args.body.as_deref(), Some(r#"{"timetableIds":["abc"]}"#));
        assert!(args.file.is_none());

        let cli = parse(&["dida365", "timetable", "archive-raw", "--file", "-"]);
        let Commands::Timetable(TimetableArgs {
            command: TimetableCommand::ArchiveRaw(args),
        }) = cli.command
        else {
            panic!("expected timetable archive-raw");
        };
        assert_eq!(args.file.as_deref(), Some("-"));
        assert!(args.body.is_none());

        assert!(Cli::try_parse_from(["dida365", "timetable", "archive-raw"]).is_err());
        assert!(
            Cli::try_parse_from([
                "dida365",
                "timetable",
                "archive-raw",
                "--body",
                "{}",
                "--file",
                "body.json"
            ])
            .is_err()
        );
    }

    #[test]
    fn rejects_from_file_flag_on_timetable_commands() {
        for args in [
            vec!["dida365", "timetable", "list", "--from-file", "x"],
            vec!["dida365", "timetable", "show", "--from-file", "x"],
            vec!["dida365", "timetable", "export-ics", "--from-file", "x"],
            vec!["dida365", "timetable", "archive-raw", "--from-file", "x"],
        ] {
            assert!(Cli::try_parse_from(args).is_err());
        }
    }

    #[test]
    fn parses_focus_subcommands_and_numeric_types() {
        let cli = parse(&["dida365", "f", "get", "focus-1", "--type", "1"]);
        let Commands::Focus(FocusArgs {
            command: FocusCommand::Get(args),
        }) = cli.command
        else {
            panic!("expected focus get");
        };
        assert_eq!(args.focus_id, "focus-1");
        assert_eq!(args.focus_type, FocusTypeArg::Timing);

        let cli = parse(&[
            "dida365",
            "focus",
            "list",
            "--from",
            "2026-04-01",
            "--to",
            "2026-04-02",
        ]);
        let Commands::Focus(FocusArgs {
            command: FocusCommand::List(args),
        }) = cli.command
        else {
            panic!("expected focus list");
        };
        assert_eq!(args.focus_type, FocusFilterArg::All);
        assert_eq!(
            args.focus_type.focus_types(),
            vec![FocusType::Pomodoro, FocusType::Timing]
        );

        let cli = parse(&[
            "dida365",
            "focus",
            "list",
            "--from",
            "2026-04-01",
            "--to",
            "2026-04-02",
            "--type",
            "0",
        ]);
        let Commands::Focus(FocusArgs {
            command: FocusCommand::List(args),
        }) = cli.command
        else {
            panic!("expected focus list");
        };
        assert_eq!(args.focus_type, FocusFilterArg::Pomodoro);

        let cli = parse(&[
            "dida365",
            "focus",
            "create",
            "--type",
            "pomodoro",
            "--task",
            "task-1",
            "--note",
            "Deep work",
            "--start",
            "2026-04-07T09:00:00+0800",
            "--end",
            "2026-04-07T09:25:00+0800",
            "--pause",
            "30",
            "--duration",
            "1500",
            "--relation",
            "0",
            "--relation",
            "1",
        ]);
        let Commands::Focus(FocusArgs {
            command: FocusCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected focus create");
        };
        assert_eq!(args.focus_type, FocusTypeArg::Pomodoro);
        assert_eq!(args.pause, Some(30));
        assert_eq!(args.duration, Some(1500));
        assert_eq!(args.relation, vec![0, 1]);

        let cli = parse(&["dida365", "focus", "delete", "focus-1", "--type", "timing"]);
        let Commands::Focus(FocusArgs {
            command: FocusCommand::Delete(args),
        }) = cli.command
        else {
            panic!("expected focus delete");
        };
        assert_eq!(args.focus_type, FocusTypeArg::Timing);
    }

    #[test]
    fn focus_requires_type_and_rejects_unknown_values() {
        assert!(Cli::try_parse_from(["dida365", "focus", "get", "focus-1"]).is_err());
        assert!(
            Cli::try_parse_from([
                "dida365", "focus", "list", "--from", "a", "--to", "b", "--type", "2"
            ])
            .is_err()
        );
    }

    #[test]
    fn parses_countdown_alias() {
        let cli = parse(&["dida365", "cd", "list"]);
        assert!(matches!(
            cli.command,
            Commands::Countdown(CountdownArgs {
                command: CountdownCommand::List
            })
        ));
    }

    #[test]
    fn parses_habit_subcommands() {
        let cli = parse(&["dida365", "h", "list"]);
        assert!(matches!(
            cli.command,
            Commands::Habit(args) if matches!(args.command, HabitCommand::List)
        ));

        let cli = parse(&["dida365", "habit", "get", "habit-1"]);
        let Commands::Habit(args) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Get(args) = args.command else {
            panic!("habit get");
        };
        assert_eq!(args.habit_id, "habit-1");

        let cli = parse(&["dida365", "habit", "sections"]);
        assert!(matches!(
            cli.command,
            Commands::Habit(args) if matches!(args.command, HabitCommand::Sections)
        ));

        let cli = parse(&[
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
            "1.0",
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
            "20260407",
            "--completed-cycles",
            "2",
            "--ex-date",
            "20260408",
            "--style",
            "3",
        ]);
        let Commands::Habit(args) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Create(args) = args.command else {
            panic!("habit create");
        };
        assert_eq!(args.name, "Read");
        assert_eq!(args.fields.icon.as_deref(), Some("habit_reading"));
        assert_eq!(args.fields.goal, Some(1.0));
        assert_eq!(args.fields.reminders, vec!["-30M"]);
        assert_eq!(args.fields.record_enable, Some(true));
        assert_eq!(args.fields.target_start_date.as_deref(), Some("20260407"));
        assert_eq!(args.fields.ex_dates, vec!["20260408"]);

        let cli = parse(&[
            "dida365",
            "habit",
            "update",
            "habit-1",
            "--name",
            "Read more",
            "--goal",
            "2.0",
            "--record-enable",
            "false",
        ]);
        let Commands::Habit(args) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Update(args) = args.command else {
            panic!("habit update");
        };
        assert_eq!(args.name.as_deref(), Some("Read more"));
        assert_eq!(args.fields.goal, Some(2.0));
        assert_eq!(args.fields.record_enable, Some(false));

        let cli = parse(&[
            "dida365",
            "habit",
            "checkin",
            "habit-1",
            "--date",
            "2026-04-07",
            "--value",
            "1.5",
            "--goal",
            "2",
            "--status",
            "0",
            "--time",
            "2026-04-07T08:00:00+0000",
            "--op-time",
            "2026-04-07T08:01:00+0000",
        ]);
        let Commands::Habit(args) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Checkin(args) = args.command else {
            panic!("habit checkin");
        };
        assert_eq!(args.date, "2026-04-07");
        assert_eq!(args.value, Some(1.5));
        assert_eq!(args.goal, Some(2.0));
        assert_eq!(args.status, Some(0));
        assert_eq!(args.time.as_deref(), Some("2026-04-07T08:00:00+0000"));

        let cli = parse(&["dida365", "habit", "checkin", "habit-1"]);
        let Commands::Habit(args) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Checkin(args) = args.command else {
            panic!("habit checkin");
        };
        assert_eq!(args.date, "today");
        assert_eq!(args.value, None);

        let cli = parse(&[
            "dida365",
            "habit",
            "checkins",
            "--habits",
            "habit-1,habit-2",
            "--from",
            "2026-04-01",
            "--to",
            "today",
        ]);
        let Commands::Habit(args) = cli.command else {
            panic!("expected habit command");
        };
        let HabitCommand::Checkins(args) = args.command else {
            panic!("habit checkins");
        };
        assert_eq!(args.habits, "habit-1,habit-2");
        assert_eq!(args.to, "today");
    }

    #[test]
    fn habit_create_requires_name_and_checkins_require_range() {
        assert!(Cli::try_parse_from(["dida365", "habit", "create"]).is_err());
        assert!(
            Cli::try_parse_from(["dida365", "habit", "checkins", "--habits", "habit-1"]).is_err()
        );
    }

    #[test]
    fn parses_task_get_through_alias() {
        let cli = parse(&["dida365", "t", "get", "p1", "t1"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Get(args),
        }) = cli.command
        else {
            panic!("expected task get");
        };
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.task_id, "t1");
    }

    #[test]
    fn parses_task_create_flags() {
        let cli = parse(&[
            "dida365",
            "task",
            "create",
            "--project",
            "p1",
            "--title",
            "Title",
            "--content",
            "Body",
            "--desc",
            "Desc",
            "--all-day",
            "--start",
            "2026-07-01",
            "--due",
            "2026-07-02",
            "--tz",
            "Asia/Shanghai",
            "--reminder",
            "TRIGGER:PT0S",
            "--reminder",
            "TRIGGER:PT1H",
            "--tag",
            "work",
            "--tag",
            "urgent",
            "--repeat",
            "RRULE:FREQ=DAILY",
            "--repeat-from",
            "2",
            "--priority",
            "high",
            "--sort-order",
            "5",
            "--kind",
            "CHECKLIST",
            "--parent",
            "parent1",
            "--item",
            "one",
            "--item",
            "two",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected task create");
        };
        assert_eq!(args.project_id.as_deref(), Some("p1"));
        assert_eq!(args.title.as_deref(), Some("Title"));
        assert_eq!(args.content.as_deref(), Some("Body"));
        assert_eq!(args.desc.as_deref(), Some("Desc"));
        assert!(args.all_day);
        assert_eq!(args.start.as_deref(), Some("2026-07-01"));
        assert_eq!(args.due.as_deref(), Some("2026-07-02"));
        assert_eq!(args.time_zone.as_deref(), Some("Asia/Shanghai"));
        assert_eq!(args.reminders.len(), 2);
        assert_eq!(args.tags, vec!["work", "urgent"]);
        assert_eq!(args.repeat.as_deref(), Some("RRULE:FREQ=DAILY"));
        assert_eq!(args.repeat_from, Some(RepeatFrom::Calendar));
        assert_eq!(args.priority, Some(Priority::High));
        assert_eq!(args.sort_order, Some(5));
        assert_eq!(args.kind, Some(TaskKind::Checklist));
        assert_eq!(args.parent.as_deref(), Some("parent1"));
        assert_eq!(args.items, vec!["one", "two"]);
        assert!(args.items_json.is_none());
        assert!(args.from_json.is_none());
    }

    #[test]
    fn parses_task_create_from_json_and_rejects_item_conflict() {
        let cli = parse(&["dida365", "task", "create", "--from-json", "-"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected task create");
        };
        assert_eq!(args.from_json.as_deref(), Some("-"));

        let cli = parse(&["dida365", "task", "create", "--items-json", "[]"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Create(args),
        }) = cli.command
        else {
            panic!("expected task create");
        };
        assert_eq!(args.items_json.as_deref(), Some("[]"));

        assert!(
            Cli::try_parse_from([
                "dida365",
                "task",
                "create",
                "--item",
                "a",
                "--items-json",
                "[]",
            ])
            .is_err()
        );
    }

    #[test]
    fn parses_task_update_flags() {
        let cli = parse(&[
            "dida365",
            "task",
            "update",
            "t1",
            "--project",
            "p1",
            "--title",
            "New",
            "--priority",
            "1",
            "--kind",
            "NOTE",
            "--from-json",
            "update.json",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Update(args),
        }) = cli.command
        else {
            panic!("expected task update");
        };
        assert_eq!(args.task_id, "t1");
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.title.as_deref(), Some("New"));
        assert_eq!(args.priority, Some(Priority::Low));
        assert_eq!(args.kind, Some(TaskKind::Note));
        assert_eq!(args.from_json.as_deref(), Some("update.json"));
        assert!(
            Cli::try_parse_from(["dida365", "task", "update", "t1"]).is_err(),
            "--project is required"
        );
    }

    #[test]
    fn parses_task_complete_delete_and_batch_complete() {
        let cli = parse(&["dida365", "task", "complete", "p1", "t1"]);
        assert!(matches!(
            cli.command,
            Commands::Task(TaskArgs {
                command: TaskCommand::Complete(TaskCompleteArgs {
                    project_id,
                    task_id,
                })
            }) if project_id == "p1" && task_id == "t1"
        ));

        let cli = parse(&["dida365", "task", "delete", "p1", "t1"]);
        assert!(matches!(
            cli.command,
            Commands::Task(TaskArgs {
                command: TaskCommand::Delete(TaskDeleteArgs { .. })
            })
        ));

        let cli = parse(&[
            "dida365",
            "task",
            "complete-batch",
            "--project",
            "p1",
            "a",
            "b",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::CompleteBatch(args),
        }) = cli.command
        else {
            panic!("expected complete-batch");
        };
        assert_eq!(args.project_id.as_deref(), Some("p1"));
        assert_eq!(args.task_ids, vec!["a", "b"]);
        assert!(
            Cli::try_parse_from(["dida365", "task", "complete-batch"]).is_err(),
            "task ids are required"
        );
    }

    #[test]
    fn parses_task_move_and_batch() {
        let cli = parse(&[
            "dida365", "task", "move", "--from", "p1", "--to", "p2", "a", "b",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Move(args),
        }) = cli.command
        else {
            panic!("expected move");
        };
        assert_eq!(args.from_project_id.as_deref(), Some("p1"));
        assert_eq!(args.to_project_id.as_deref(), Some("p2"));
        assert_eq!(args.task_ids, vec!["a", "b"]);
        assert!(args.from_json.is_none());

        let cli = parse(&["dida365", "task", "move", "--from-json", "moves.json"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Move(args),
        }) = cli.command
        else {
            panic!("expected move");
        };
        assert_eq!(args.from_json.as_deref(), Some("moves.json"));

        let cli = parse(&["dida365", "task", "batch", "--file", "-"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Batch(args),
        }) = cli.command
        else {
            panic!("expected batch");
        };
        assert_eq!(args.file, "-");
    }

    #[test]
    fn parses_task_assign_and_unassign() {
        let cli = parse(&["dida365", "task", "assign", "p1", "t1", "--to", "alice"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Assign(args),
        }) = cli.command
        else {
            panic!("expected assign");
        };
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.task_id, "t1");
        assert_eq!(args.assignee, "alice");

        let cli = parse(&["dida365", "task", "unassign", "p1", "t1"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Unassign(args),
        }) = cli.command
        else {
            panic!("expected unassign");
        };
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.task_id, "t1");
    }

    #[test]
    fn parses_task_completed_and_filter() {
        let cli = parse(&[
            "dida365",
            "task",
            "completed",
            "--project",
            "p1",
            "--project",
            "p2",
            "--start",
            "2026-07-01",
            "--end",
            "2026-07-02",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Completed(args),
        }) = cli.command
        else {
            panic!("expected completed");
        };
        assert_eq!(args.project_ids, vec!["p1", "p2"]);
        assert_eq!(args.start.as_deref(), Some("2026-07-01"));
        assert_eq!(args.end.as_deref(), Some("2026-07-02"));

        let cli = parse(&[
            "dida365",
            "task",
            "filter",
            "--project",
            "p1",
            "--priority",
            "high",
            "--priority",
            "0",
            "--tag",
            "urgent",
            "--kind",
            "TEXT",
            "--status",
            "completed",
            "--status",
            "-1",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Filter(args),
        }) = cli.command
        else {
            panic!("expected filter");
        };
        assert_eq!(args.project_ids, vec!["p1"]);
        assert_eq!(args.priority, vec![Priority::High, Priority::None]);
        assert_eq!(args.tags, vec!["urgent"]);
        assert_eq!(args.kind, vec![TaskKind::Text]);
        assert_eq!(
            args.status,
            vec![TaskStatus::Completed, TaskStatus::Abandoned]
        );
    }

    #[test]
    fn parses_task_undone_window_and_days_bounds() {
        let cli = parse(&["dida365", "task", "undone"]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Undone(args),
        }) = cli.command
        else {
            panic!("expected undone");
        };
        assert_eq!(args.days, 14);

        let cli = parse(&[
            "dida365",
            "task",
            "undone",
            "--start",
            "2026-07-01",
            "--end",
            "2026-07-10",
            "--days",
            "7",
            "--project",
            "p1",
            "--task",
            "t1",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Undone(args),
        }) = cli.command
        else {
            panic!("expected undone");
        };
        assert_eq!(args.start.as_deref(), Some("2026-07-01"));
        assert_eq!(args.end.as_deref(), Some("2026-07-10"));
        assert_eq!(args.days, 7);
        assert_eq!(args.project_ids, vec!["p1"]);
        assert_eq!(args.task_ids, vec!["t1"]);

        assert!(Cli::try_parse_from(["dida365", "task", "undone", "--days", "0"]).is_err());
        assert!(Cli::try_parse_from(["dida365", "task", "undone", "--days", "15"]).is_err());
    }

    #[test]
    fn parses_task_search() {
        let cli = parse(&[
            "dida365",
            "task",
            "search",
            "report",
            "--project",
            "p1",
            "--tag",
            "work",
            "--status",
            "normal",
            "--due-from",
            "2026-07-01",
            "--due-to",
            "2026-07-31",
        ]);
        let Commands::Task(TaskArgs {
            command: TaskCommand::Search(args),
        }) = cli.command
        else {
            panic!("expected search");
        };
        assert_eq!(args.keywords.as_deref(), Some("report"));
        assert_eq!(args.project_ids, vec!["p1"]);
        assert_eq!(args.tags, vec!["work"]);
        assert_eq!(args.status, vec![TaskStatus::Normal]);
        assert_eq!(args.due_from.as_deref(), Some("2026-07-01"));
        assert_eq!(args.due_to.as_deref(), Some("2026-07-31"));
    }

    #[test]
    fn parses_task_comment_subcommands() {
        let cli = parse(&["dida365", "task", "comment", "list", "p1", "t1"]);
        let Commands::Task(TaskArgs {
            command:
                TaskCommand::Comment(TaskCommentArgs {
                    command: TaskCommentCommand::List(args),
                }),
        }) = cli.command
        else {
            panic!("expected comment list");
        };
        assert_eq!(args.project_id, "p1");
        assert_eq!(args.task_id, "t1");

        let cli = parse(&["dida365", "task", "comment", "add", "p1", "t1", "hello"]);
        let Commands::Task(TaskArgs {
            command:
                TaskCommand::Comment(TaskCommentArgs {
                    command: TaskCommentCommand::Add(args),
                }),
        }) = cli.command
        else {
            panic!("expected comment add");
        };
        assert_eq!(args.text, "hello");

        let cli = parse(&["dida365", "task", "comment", "delete", "p1", "t1", "c1"]);
        let Commands::Task(TaskArgs {
            command:
                TaskCommand::Comment(TaskCommentArgs {
                    command: TaskCommentCommand::Delete(args),
                }),
        }) = cli.command
        else {
            panic!("expected comment delete");
        };
        assert_eq!(args.comment_id, "c1");
    }

    #[test]
    fn rejects_task_invalid_priority_and_missing_arguments() {
        assert!(
            Cli::try_parse_from([
                "dida365",
                "task",
                "create",
                "--project",
                "p1",
                "--priority",
                "urgent",
            ])
            .is_err()
        );
        assert!(Cli::try_parse_from(["dida365", "task", "get", "p1"]).is_err());
    }
}

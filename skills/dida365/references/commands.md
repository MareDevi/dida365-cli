# `dida365` Complete Command Reference

## Global Flags
- `-f, --format <table|json|compact|plain>` (default: `table`)
- `--json` (shorthand for `--format json`, conflicts with `--format`)
- `--token <TOKEN>` (overrides `DIDA365_TOKEN` / `DIDA_TOKEN` / config)
- `--cookie <COOKIE>` (overrides `DIDA_COOKIE` / `DIDA365_COOKIE` / config; optional `t=` prefix)
- `--profile <NAME>` (default: `default`)
- `--api-base <URL>` / `--oauth-base <URL>`
- `--no-color`

## Subcommands

### `auth`
- `auth login [--manual] [--client-id ID] [--client-secret SECRET] [--redirect-uri URI] [--scope SCOPE] [--port 8765]`
- `auth web-login [--username USER] [--password PASS] [--password-stdin]`
- `auth token <set [TOKEN] | show | clear>`
- `auth cookie <set [COOKIE] | show | clear>`
- `auth revoke`
- `auth status`

### `preference` (alias: `pref`)
- `preference get`

### `task` (alias: `t`)
- `task get <project_id> <task_id>`
- `task create [--from-json PATH|-] [--project PID] [--title TITLE] [--content TEXT] [--desc TEXT] [--all-day] [--start DT] [--due DT] [--tz TZ] [--reminder R]... [--tag T]... [--repeat RRULE] [--repeat-from 0|1|2] [--priority none|low|medium|high|0|1|3|5] [--sort-order N] [--kind TEXT|NOTE|CHECKLIST] [--parent TID] [--item TITLE]... [--items-json JSON]`
- `task update <task_id> --project <project_id> [--from-json PATH|-] [same optional fields]`
- `task complete <project_id> <task_id>`
- `task complete-batch [--project PID] <task_id>...`
- `task delete <project_id> <task_id>`
- `task move [--from-json PATH|-] [--from PID] [--to PID] [task_id...]`
- `task batch --file <PATH|->`
- `task assign <project_id> <task_id> --to <username>`
- `task unassign <project_id> <task_id>`
- `task completed [--project PID]... [--start DT] [--end DT]`
- `task filter [--project PID]... [--start DT] [--end DT] [--priority P]... [--tag T]... [--kind K]... [--status abandoned|normal|completed|-1|0|2]...`
- `task undone [--start DT] [--end DT] [--days 1..=14] [--project PID]... [--task TID]...`
- `task search [keywords] [--project PID]... [--tag T]... [--status S]... [--due-from DT] [--due-to DT]`
- `task comment list <project_id> <task_id>`
- `task comment add <project_id> <task_id> <text>`
- `task comment delete <project_id> <task_id> <comment_id>`

### `project` (alias: `p`)
- `project list [--offset N] [--limit N]`
- `project get <project_id>`
- `project data <project_id>` (`inbox` supported)
- `project members <project_id>`
- `project create --name <name> [--color #HEX] [--sort-order N] [--view-mode list|kanban|timeline] [--kind TASK|NOTE]`
- `project update <project_id> [--name NAME] [--color #HEX] [--sort-order N] [--view-mode MODE] [--kind KIND]`
- `project delete <project_id>`

### `group` (alias: `pg`)
- `group list`
- `group create --name <name>`
- `group update <group_id> --name <name>`
- `group delete <group_id>`

### `column` (alias: `col`)
- `column list <project_id>`
- `column create <project_id> --name <name>`
- `column update <project_id> <column_id> --name <name>`

### `tag`
- `tag list`
- `tag create <name> [--label LABEL]`

### `focus` (alias: `f`)
- `focus get <focus_id> --type <pomodoro|timing|0|1>`
- `focus list --from <DT> --to <DT> [--type <pomodoro|timing|all|0|1>]` (default: `all`)
- `focus create --type <pomodoro|timing|0|1> [--task TID] [--note TEXT] [--start DT] [--end DT] [--pause SEC] [--duration SEC] [--relation N]...`
- `focus delete <focus_id> --type <pomodoro|timing|0|1>`

### `countdown` (alias: `cd`)
- `countdown list`

### `habit` (alias: `h`)
- `habit list`
- `habit get <habit_id>`
- `habit sections`
- `habit create --name <name> [--icon ICON] [--color #HEX] [--sort-order N] [--status N] [--encouragement TEXT] [--type TYPE] [--goal F64] [--step F64] [--unit UNIT] [--repeat RRULE] [--reminder R]... [--record-enable] [--section SID] [--target-days N] [--target-start DATE] [--completed-cycles N] [--ex-date D]... [--style N]`
- `habit update <habit_id> [optional fields]`
- `habit checkin <habit_id> [--date today|YYYY-MM-DD|YYYYMMDD] [--value F64] [--goal F64] [--status N] [--time DT] [--op-time DT]`
- `habit checkins --habits <id1,id2,...> --from <DATE> --to <DATE>`

### `timetable` (aliases: `tt`, `course`)
Requires web session cookie `t` (`dida365 auth web-login` or `--cookie`).
- `timetable list [--archived] [--current] [--tz IANA]`
- `timetable show [id_or_name] [--week N] [--no-dedup] [--tz IANA]`
- `timetable today [--timetable ID_OR_NAME] [--tz IANA] [--no-dedup]`
- `timetable date <YYYY-MM-DD> [--timetable ID_OR_NAME] [--tz IANA] [--no-dedup]`
- `timetable week [N] [--timetable ID_OR_NAME] [--tz IANA] [--no-dedup]`
- `timetable export-ics [id_or_name] [-o/--output PATH] [--tz IANA] [--no-dedup]`
- `timetable archive-raw (--body JSON | --file PATH|-)`

### `completions`
- `completions <bash|elvish|fish|powershell|zsh>`

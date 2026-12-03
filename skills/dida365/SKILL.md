---
name: dida365
description: >-
  Manage Dida365 (滴答清单) tasks, checklists, comments, projects, project groups,
  kanban columns, tags, focus/pomodoro sessions, countdowns, habits and check-ins,
  account preferences, and course timetables (课程表 / ICS export) via the `dida365`
  CLI. Use whenever the user asks to inspect, search, create, update, complete,
  move, batch-edit, or export anything in their Dida365 account, build a daily
  agenda combining tasks and classes, or manage Dida365 authentication.
---

# Dida365 CLI (`dida365`)

Operate Dida365 through the `dida365` binary rather than crafting raw HTTP requests.

## Agent Operating Rules

1. **Always request structured output when parsing**: pass `--json` (pretty) or `--format compact` (single-line JSON) on every command whose output you inspect. Never scrape UTF-8 table borders.
2. **Never echo or log secrets**: never print raw `--token`, `--cookie`, `DIDA365_TOKEN`, `DIDA_COOKIE`, passwords, or `~/.config/dida365/{config.toml,token,cookie}` contents.
3. **Verify auth before mutating**: run `dida365 --json auth status` first when authentication state is unknown.
   - `authenticated: true` means the OpenAPI v1 Bearer token works (covers `preference`, `task`, `project`, `group`, `column`, `tag`, `focus`, `countdown`, `habit`).
   - `webAuthenticated: true` means the web session cookie `t` works (required ONLY for `timetable`).
   - If `authenticated` is false, instruct the user to run `dida365 auth token set` (Personal API Token from Settings -> Account -> API Token) or `dida365 auth login` (OAuth2).
   - If `webAuthenticated` is false and the task needs `timetable`, instruct the user to run `dida365 auth web-login` or `dida365 auth cookie set`.
4. **Confirm before destructive actions**: ask the user before running `task delete`, `task comment delete`, `project delete`, `group delete`, `focus delete`, `auth revoke`, `auth token clear`, `auth cookie clear`, or `timetable archive-raw`.
5. **Respect server limits before calling**:
   - `task complete-batch`: 1..=50 task IDs per call.
   - `task batch`: at most 50 `add` and 50 `update` tasks per call.
   - `task undone`: date window MUST be `<= 14` days (defaults to today + 14 days).
   - `focus list`: server clamps ranges > 30 days.
   - `group create/update` and `tag create`: name `<= 64` chars (`tag` name must be trimmed lowercase; omitting `--label` keeps trimmed original casing).
   - `column create/update` and `habit create/update`: name `<= 1000` chars; `focus create --note` `<= 5000` chars.
6. **Datetime & date inputs**: CLI flags accept `today`, `tomorrow`, `yesterday`, `now`, `YYYY-MM-DD`, RFC 3339, or Dida's `yyyy-MM-dd'T'HH:mm:ss+HHMM` format and normalize automatically. Pass `--tz <IANA>` (e.g. `--tz Asia/Shanghai`) on `timetable` commands for deterministic dates.

## Quick Workflows

### Daily agenda (tasks + classes + countdowns + habits)
```sh
dida365 --json task undone --days 7
dida365 --json timetable today --tz Asia/Shanghai
dida365 --json countdown list
dida365 --json habit list
```

### Find a project ID, inspect its tasks, and create a task
```sh
dida365 --json project list
dida365 --json project data inbox          # or a specific <project_id>
dida365 --json task create \
  --project inbox \
  --title "Prepare weekly report" \
  --due tomorrow \
  --priority high \
  --tag work \
  --item "Collect metrics" \
  --item "Draft summary"
```

### Search, filter, complete, or move tasks
```sh
dida365 --json task search "report" --status normal
dida365 --json task filter --project <pid> --priority high --status normal
dida365 --json task complete <pid> <tid>
dida365 --json task complete-batch --project <pid> <tid1> <tid2>
dida365 --json task move --from inbox --to <pid> <tid>
```

### Bulk create/update via JSON file or stdin
```sh
dida365 --json task batch --file - <<'EOF'
{
  "add": [{"title": "Task A", "projectId": "inbox"}],
  "update": [{"id": "<tid>", "projectId": "<pid>", "priority": 5}]
}
EOF
```

### Habits, focus sessions, and course timetables
```sh
dida365 --json habit checkin <habit_id> --date today --value 1
dida365 --json habit checkins --habits <id1>,<id2> --from 2026-07-01 --to 2026-07-31
dida365 --json focus list --from 2026-07-01 --to 2026-07-15 --type all
dida365 --json timetable list --current --tz Asia/Shanghai
dida365 --json timetable week --tz Asia/Shanghai
dida365 timetable export-ics --tz Asia/Shanghai -o schedule.ics
```

## Full Flag Reference

For exact flags, positional arguments, and aliases across all 12 subcommand groups, read `references/commands.md` or run `dida365 <subcommand> --help`.

# dida365

A full-coverage Rust client for **Dida365**: an async SDK (`dida365-api`) and a
scriptable command-line tool (`dida365`) covering every documented OpenAPI v1
endpoint, the web Course Timetable API, and a local `jiff`-powered schedule
engine with ICS export.

- **42 OpenAPI v1 endpoints** — auth, preferences, tasks and comments, projects,
  project groups, kanban columns, tags, focus sessions, countdowns, and habits.
- **4 Course Timetable endpoints** plus a local engine for week/date expansion,
  deduplication, time zones, and `export-ics`.
- **Zero `unwrap`/`expect`/`panic!` in library and CLI code**, with unit tests,
  `wiremock` endpoint tests, and end-to-end tests that drive the compiled binary.

## Installation

### Prebuilt binaries (macOS, Linux, Windows)

Download the latest release archive (`dida365-v1.0.0-<target>.tar.gz` or `.zip`) from
[GitHub Releases](https://github.com/MareDevi/dida365-cli/releases), verify against `SHA256SUMS.txt`, and place `dida365` on your `PATH`.

### Build from source (`mise`)

The repository uses [`mise`](https://mise.jdx.dev/) for the toolchain and every
development task:

```sh
mise install          # Rust stable + taplo
mise run build        # debug build of the workspace
mise run check        # fmt-check + clippy (-D warnings) + tests
mise run install      # cargo install --path crates/dida365-cli
```

For a standalone release binary:

```sh
mise run release      # target/release/dida365
```

Requirements: Rust 1.85+ (edition 2024), `mise` or Cargo, and no OpenSSL — the
HTTP client uses `rustls`.

## Authentication

Dida365 accepts a **Personal API Token** (recommended for scripts) or an
**OAuth2 access token** for the 42 OpenAPI v1 endpoints. The four Course
Timetable endpoints (`/api/v1/course/*`) instead require a **web session
cookie**, obtained with `dida365 auth web-login` (see below).

### Personal API Token

Create one in the Dida365 web app under **Settings → Account → API Token**, then
store it:

```sh
dida365 auth token set "$DIDA365_TOKEN"
dida365 auth token show     # masked
dida365 auth status         # validates the token against the account
```

`auth token set` writes the profile token to
`${DIDA365_CONFIG_DIR:-~/.config/dida365}/config.toml` with mode `0600`
(directory `0700`). `auth token clear` removes it; `auth revoke` revokes the
token server-side.

### Environment variables

`DIDA365_TOKEN` (or `DIDA_TOKEN`) overrides stored configuration:

```sh
DIDA365_TOKEN=... dida365 task get inbox abc123
```

Resolution order: `--token`, `DIDA365_TOKEN`/`DIDA_TOKEN`, the active profile's
token, then the fallback token file.

### OAuth2 login

```sh
dida365 auth login                       # browser + localhost callback
dida365 auth login --manual              # paste the redirect URL
```

Register an application at the Dida365 developer center and supply
`--client-id`, `--client-secret`, and `--redirect-uri` when they are not already
stored.

### Web session cookie (Course Timetable)

The OpenAPI Bearer token is rejected by `/api/v1/course/*`. Those endpoints need
Dida365's web session cookie `t`, sent together with a Chrome `User-Agent` and
the web `Origin`/`Referer` headers:

```sh
dida365 auth web-login                     # prompts for username and password
dida365 auth web-login --username you@example.com --password-stdin < password.txt
dida365 auth cookie show                   # masked
dida365 auth cookie set 't=<value>'        # paste a cookie from the browser
dida365 auth cookie clear
```

`auth web-login` calls `POST /api/v2/user/signon?wc=true&remember=true` with the
web `x-device` header and stores the returned `t` cookie in the active profile
(`cookie` in `config.toml`) and in `~/.config/dida365/cookie`, both with mode
`0600`.

Resolution order: `--cookie`, `DIDA_COOKIE`, `DIDA365_COOKIE`, the active
profile's `cookie`, then `~/.config/dida365/cookie`. A leading `t=` is optional
in all of them.

### Multiple profiles

Every command accepts `--profile`; each profile keeps its own token and
endpoints:

```sh
dida365 --profile work auth token set "$WORK_TOKEN"
dida365 --profile work task filter --status normal
```

```toml
# ~/.config/dida365/config.toml
[profiles.default]
token = "…"
api_base_url = "https://api.dida365.com"
oauth_base_url = "https://dida365.com"

[profiles.work]
default_timezone = "Asia/Shanghai"
```

## Output formats

`--format table|json|compact|plain` (short `-f`) controls rendering; `--json` is
shorthand for `--format json`, and `--no-color` disables styling.

| Format | Use |
| --- | --- |
| `table` (default) | Human-readable aligned tables |
| `json` | Pretty-printed, full response objects |
| `compact` | Single-line JSON for pipelines |
| `plain` | Tab-separated fields without headers |

```sh
dida365 project list --format json | jq '.[].name'
dida365 --format compact auth status
dida365 --format plain task filter --project inbox
```

Datetimes accept the Dida format (`2026-07-01T09:00:00+0800`), RFC 3339, a bare
date (`2026-07-01`), or `today` / `tomorrow` / `yesterday` / `now`, and are
normalized before being sent.

## Command cookbook

### Auth and preferences

```sh
dida365 auth login
dida365 auth token set "$TOKEN"
dida365 auth token show
dida365 auth status --json
dida365 auth revoke
dida365 auth token clear

dida365 preference get
dida365 --format json preference get
```

### Tasks

```sh
dida365 task get <project-id> <task-id>
dida365 task create --project inbox --title "Ship release" \
  --due 2026-07-10 --priority high --tag work \
  --item "write notes" --item "tag build"
dida365 task update <task-id> --project inbox --title "Ship release v2"
dida365 task complete <project-id> <task-id>
dida365 task complete-batch --project inbox <id1> <id2>
dida365 task delete <project-id> <task-id>
dida365 task move --from inbox --to <project-id> <task-id>
dida365 task batch --file tasks.json          # { "add": [...], "update": [...] }
dida365 task assign <project-id> <task-id> --to alice
dida365 task unassign <project-id> <task-id>
dida365 task completed --start 2026-07-01 --end 2026-07-31
dida365 task filter --project inbox --priority high --status normal
dida365 task undone --start 2026-07-01T00:00:00+0000 --days 14
dida365 task search "release" --due-from 2026-07-01
dida365 task comment list <project-id> <task-id>
dida365 task comment add <project-id> <task-id> "Looks good"
dida365 task comment delete <project-id> <task-id> <comment-id>
```

`task undone` defaults to today plus 14 days; explicit start/end values keep
their original UTC offset, so the span is exact on any host.

### Projects, groups, columns, and tags

```sh
dida365 project list
dida365 project get <project-id>
dida365 project data inbox                    # tasks + columns
dida365 project members <project-id>
dida365 project create --name "Work" --color "#F18181" --view-mode kanban
dida365 project update <project-id> --name "Work Q3"
dida365 project delete <project-id>

dida365 group list
dida365 group create --name "Team"
dida365 group update <group-id> --name "Team 2026"
dida365 group delete <group-id>

dida365 column list <project-id>
dida365 column create <project-id> --name "Doing"
dida365 column update <project-id> <column-id> --name "Done"

dida365 tag list
dida365 tag create work --label Work
```

### Focus, countdowns, and habits

```sh
dida365 focus get <focus-id> --type pomodoro
dida365 focus list --from 2026-07-01 --to 2026-07-31 --type all
dida365 focus create --type timing --task <task-id> --note "deep work" \
  --start 2026-07-01T09:00:00+0800 --end 2026-07-01T10:00:00+0800
dida365 focus delete <focus-id> --type pomodoro

dida365 countdown list

dida365 habit list
dida365 habit get <habit-id>
dida365 habit sections
dida365 habit create --name "Read" --goal 1 --unit book
dida365 habit update <habit-id> --goal 2
dida365 habit checkin <habit-id> --date 2026-07-01 --value 1
dida365 habit checkins --habits <habit-id> --from 2026-07-01 --to 2026-07-31
```

`focus list` defaults to `--type all`, merging pomodoro and timing sessions.

### Course timetable

Timetable commands work against the web timetable API and a local schedule
engine. They need a web session cookie: run `dida365 auth web-login` once (or
pass `--cookie`). `--tz` defaults to the host time zone; pass an IANA zone for
stable results.

```sh
dida365 --cookie "$DIDA_COOKIE" timetable list --tz Asia/Shanghai
dida365 timetable list --tz Asia/Shanghai
dida365 timetable list --current --tz Asia/Shanghai
dida365 timetable show <timetable-id> --week 1 --tz Asia/Shanghai
dida365 timetable today --tz Asia/Shanghai
dida365 timetable date 2025-09-10 --timetable <timetable-id> --tz Asia/Shanghai
dida365 timetable week 10 --tz Asia/Shanghai
dida365 timetable export-ics <timetable-id> -o schedule.ics --tz Asia/Shanghai
dida365 timetable archive-raw --file payload.json
```

`export-ics` writes RFC 5545 output; without `-o` it prints to stdout.

### Shell completions

```sh
dida365 completions bash > ~/.local/share/bash-completion/completions/dida365
dida365 completions zsh
dida365 completions fish
```

## Agent Skill

This repository includes an Agent Skill at [`skills/dida365/SKILL.md`](skills/dida365/SKILL.md) so AI coding agents can operate `dida365` safely with machine-readable JSON output.

## Project layout

```text
crates/dida365-api/   async SDK: client, auth, config, models, endpoints
crates/dida365-cli/   clap CLI, renderers, commands, unit + wiremock + E2E tests
skills/dida365/       Agent Skill (SKILL.md) for AI agents using dida365-cli
docs/                 architecture and OpenAPI v1 reference
```

Further reading:

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — design, endpoint matrix,
  error model, testing standards.
- [`docs/openapi.md`](docs/openapi.md) — authoritative OpenAPI v1 reference.

## Testing

```sh
mise run check        # fmt-check, clippy -D warnings, full test suite
cargo test -p dida365-cli --test cli_e2e   # end-to-end binary tests only
```

The E2E suite runs the compiled `dida365` binary with `assert_cmd` against
`wiremock` servers and temporary config directories, covering every command
family, all output formats, auth precedence, and HTTP failure paths.

## License

MIT.

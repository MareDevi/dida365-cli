# dida365-cli Architecture & Implementation Blueprint

> Full-coverage Rust SDK (`dida365-api`) + CLI (`dida365`) for **Dida365 OpenAPI v1** (42 endpoints) and **Dida365 Web Course Timetable API** (4 endpoints + local schedule engine).

## 1. Authoritative Specifications

- **Dida365 OpenAPI v1**: [`docs/openapi.md`](openapi.md) (mirrored from `https://developer.dida365.com/docs/openapi.md`)
- **Dida365 Web Course Timetable API**: `/api/v1/course/*` endpoints (authenticated via web session cookie `t` from `POST /api/v2/user/signon?wc=true&remember=true`) and anonymized test fixture `crates/dida365-api/tests/fixtures/timetable_sample.json`

## 2. Development Environment (`mise`)

All builds, formatting, linting, testing, and installation are managed via `mise.toml` at the repository root:

- Tools: `rust = "stable"`, `taplo = "latest"`
- Standard tasks:
  - `mise run fmt` — `cargo fmt --all && taplo fmt`
  - `mise run fmt-check` — `cargo fmt --all -- --check`
  - `mise run lint` — `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  - `mise run test` — `cargo test --workspace --all-features`
  - `mise run build` — `cargo build --workspace`
  - `mise run release` — `cargo build --release -p dida365-cli`
  - `mise run check` — `fmt-check` + `lint` + `test`
  - `mise run install` — `cargo install --path crates/dida365-cli`

All workers MUST verify their changes with `mise run check` before reporting completion.

## 3. Cargo Workspace Layout

```text
dida365/
├── mise.toml
├── Cargo.toml                  # Workspace root + shared dependency versions + [workspace.lints]
├── rustfmt.toml
├── .gitignore
├── LICENSE
├── skills/
│   └── dida365/
│       └── SKILL.md
├── docs/
│   ├── ARCHITECTURE.md         # This blueprint
│   └── openapi.md              # Authoritative Dida365 OpenAPI v1 markdown spec
└── crates/
    ├── dida365-api/            # Pure async Rust client library (no CLI deps)
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── error.rs        # DidaError (thiserror)
    │       ├── config.rs       # XDG ~/.config/dida365/config.toml + profiles + 0600 secrets
    │       ├── auth.rs         # OpenAPI v1 Bearer token, OAuth2, and web cookie resolution
    │       ├── client.rs       # DidaClient (Bearer) + WebSessionClient (web session cookie)
    │       ├── models/
    │       │   ├── mod.rs
    │       │   ├── common.rs   # Dida datetime format, Priority, TaskStatus, enums
    │       │   ├── preference.rs
    │       │   ├── task.rs     # Wave 2: w1-tasks
    │       │   ├── project.rs  # Wave 2: w2-projects (Project, Group, Column, Tag)
    │       │   ├── life.rs     # Wave 2: w3-life (Focus, Countdown, Habit)
    │       │   └── timetable.rs # Wave 2: w4-timetable
    │       └── endpoints/
    │           ├── mod.rs
    │           ├── auth.rs     # OAuth authorize URL, token exchange, POST /oauth/revoke, POST /api/v2/user/signon
    │           ├── preference.rs # POST /open/v1/preference
    │           ├── task.rs     # Wave 2: w1-tasks (17 endpoints)
    │           ├── project.rs  # Wave 2: w2-projects (16 endpoints)
    │           ├── life.rs     # Wave 2: w3-life (12 endpoints)
    │           └── timetable.rs # Wave 2: w4-timetable (4 endpoints + local schedule engine)
    └── dida365-cli/            # Binary crate producing `dida365`
        ├── Cargo.toml
        └── src/
            ├── main.rs         # Entrypoint, global CLI flags, dispatch
            ├── cli.rs          # Top-level Clap structs & OutputFormat
            ├── output.rs       # Table / JSON / Compact JSON / Plain renderers
            └── commands/
                ├── mod.rs
                ├── auth.rs     # auth login/token/web-login/cookie/revoke/status
                ├── preference.rs
                ├── completions.rs
                ├── task.rs     # Wave 2: w1-tasks
                ├── project.rs  # Wave 2: w2-projects
                ├── group.rs    # Wave 2: w2-projects
                ├── column.rs   # Wave 2: w2-projects
                ├── tag.rs      # Wave 2: w2-projects
                ├── focus.rs    # Wave 2: w3-life
                ├── countdown.rs # Wave 2: w3-life
                ├── habit.rs    # Wave 2: w3-life
                └── timetable.rs # Wave 2: w4-timetable
```

## 4. Authentication Architecture

Two credential kinds coexist:

- **OpenAPI v1 Bearer token** — all 42 `/open/v1/*` (and OAuth) endpoints.
- **Web session cookie `t`** — the four Course Timetable endpoints under `/api/v1/course/*`.

### OpenAPI v1 Bearer Token

All OpenAPI v1 calls use **Bearer Token authentication**.

- **Credential**: `Authorization: Bearer <token>`, obtained via either:
  1. **Personal API Token** (created in Web Settings → Account → API Token), or
  2. **OAuth2 Authorization Code Flow**:
     - Authorize URL: `https://dida365.com/oauth/authorize?client_id=...&scope=tasks:read%20tasks:write&state=...&redirect_uri=...&response_type=code`
     - Token Exchange: `POST https://dida365.com/oauth/token` with HTTP Basic Auth (`client_id:client_secret`) and `application/x-www-form-urlencoded` body (`code`, `grant_type=authorization_code`, `scope`, `redirect_uri`)
     - Revoke Token: `POST https://api.dida365.com/oauth/revoke` with `multipart/form-data` field `token=<token>`
- **Resolution precedence**:
  1. `--token` CLI flag
  2. `DIDA365_TOKEN` (then `DIDA_TOKEN`) env var
  3. Active profile's `token` in `~/.config/dida365/config.toml`
  4. `~/.config/dida365/token` fallback file

All saved credential files MUST set Unix permissions `0o600` (and parent dir `0o700`).

### Web Session Cookie

- `/api/v1/course/*` rejects Bearer tokens with `401 user_not_sign_on`; `/open/v1/course/*` does not exist.
- Required request headers: `Cookie: t=<value>`, a Chrome `User-Agent`, `Accept: application/json`, `Origin: https://dida365.com`, and `Referer: https://dida365.com/webapp/`. A non-browser `User-Agent` yields `404`.
- Cookie acquisition: `POST https://api.dida365.com/api/v2/user/signon?wc=true&remember=true` with JSON `{"username": ..., "password": ...}`, `Referer: https://dida365.com/signin`, and an `x-device` JSON header whose `version` must be `>= 8000` (older values return `need_upgrade_client`). On `200`, `token` in the body (or `Set-Cookie: t=...`) is the cookie value.
- **Resolution precedence**:
  1. `--cookie` CLI flag
  2. `DIDA_COOKIE` (then `DIDA365_COOKIE`) env var
  3. Active profile's `cookie` in `~/.config/dida365/config.toml`
  4. `~/.config/dida365/cookie` fallback file
- `dida365 auth web-login` writes both the profile cookie and the fallback file (mode `0600`); `dida365 auth cookie set|show|clear` manages them directly. A leading `t=` is accepted and stripped everywhere.

### Course Timetable Endpoints
- Course timetable endpoints (`/api/v1/course/timetable`, `/api/v1/course/timetable/{id}`, `/api/v1/course/archived`) use `WebSessionClient` (web session cookie `t`), never the Bearer `DidaClient`.

## 5. Complete Endpoint Coverage Matrix (46 Endpoints)

| Domain | Count | Endpoints | Owner |
| --- | ---: | --- | --- |
| Auth / OAuth2 | 3 | Authorize URL builder, `POST /oauth/token`, `POST /oauth/revoke` | `w0-foundation` |
| Preference | 1 | `POST /open/v1/preference` | `w0-foundation` |
| Task & Comments | 17 | `GET /open/v1/project/{pid}/task/{tid}`, `POST /open/v1/task`, `POST /open/v1/task/{tid}`, `POST /open/v1/project/{pid}/task/{tid}/complete`, `POST /open/v1/task/completeTasks`, `DELETE /open/v1/project/{pid}/task/{tid}`, `POST /open/v1/task/move`, `POST /open/v1/task/batch`, `POST /open/v1/task/assign`, `POST /open/v1/task/unassign`, `POST /open/v1/task/completed`, `POST /open/v1/task/filter`, `POST /open/v1/task/undone`, `POST /open/v1/task/search`, `GET .../comments`, `POST .../comment`, `DELETE .../comment/{id}` | `w1-tasks` |
| Project | 7 | `GET /open/v1/project` (`offset`/`limit`), `GET /open/v1/project/{pid}`, `GET /open/v1/project/{pid}/data`, `GET /open/v1/project/{pid}/members`, `POST /open/v1/project`, `POST /open/v1/project/{pid}`, `DELETE /open/v1/project/{pid}` | `w2-projects` |
| Project Group | 4 | `GET /open/v1/project/group`, `POST /open/v1/project/group`, `POST /open/v1/project/group/{gid}`, `DELETE /open/v1/project/group/{gid}` | `w2-projects` |
| Column | 3 | `GET /open/v1/project/{pid}/column`, `POST /open/v1/project/{pid}/column`, `POST /open/v1/project/{pid}/column/{cid}` | `w2-projects` |
| Tag | 2 | `GET /open/v1/tag`, `POST /open/v1/tag` | `w2-projects` |
| Focus | 4 | `GET /open/v1/focus/{fid}?type=`, `GET /open/v1/focus?from=&to=&type=`, `POST /open/v1/focus`, `DELETE /open/v1/focus/{fid}?type=` | `w3-life` |
| Countdown | 1 | `GET /open/v1/countdown` | `w3-life` |
| Habit | 7 | `GET /open/v1/habit/{hid}`, `GET /open/v1/habit/sections`, `GET /open/v1/habit`, `POST /open/v1/habit`, `POST /open/v1/habit/{hid}`, `POST /open/v1/habit/{hid}/checkin`, `GET /open/v1/habit/checkins?habitIds=&from=&to=` | `w3-life` |
| Course Timetable | 4 + engine | `GET /api/v1/course/timetable`, `GET /api/v1/course/timetable/{id}`, `GET /api/v1/course/archived`, `POST /api/v1/course/archived` (web session cookie `t`) + local date/week calculation, dedup, ICS export | `w4-timetable` |

## 6. CLI Design & Ergonomics

### Global Options
- `--format, -f <table|json|compact|plain>` (default: `table`)
- `--json` (shorthand for `--format json`, conflicts with `--format`)
- `--token <TOKEN>` (env `DIDA365_TOKEN`)
- `--cookie <COOKIE>` (env `DIDA_COOKIE`/`DIDA365_COOKIE`; Course Timetable only)
- `--profile <NAME>` (default: `default`)
- `--api-base <URL>` (override `https://api.dida365.com`)
- `--oauth-base <URL>` (override `https://dida365.com`)
- `--no-color`

### Date/Time Input Normalization
Dida365 OpenAPI requires `"yyyy-MM-dd'T'HH:mm:ssZ"` (e.g. `2026-04-07T09:00:00+0800` or `2026-04-07T09:00:00+0000`).
`dida365-api::models::common::normalize_dida_datetime` accepts:
- Already formatted Dida datetime (`2026-04-07T09:00:00+0800` or `.000+0000`)
- Standard RFC3339 (`2026-04-07T09:00:00+08:00` or `2026-04-07T09:00:00Z`)
- Date-only shorthand (`2026-04-07` → midnight in local offset)
- Relative keywords (`today`, `tomorrow`, `yesterday`, `now`)
and normalizes into `"yyyy-MM-dd'T'HH:mm:ss+HHMM"`!

### Subcommands Summary
- `dida365 auth <login|token|web-login|cookie|revoke|status>` (`auth cookie <set|show|clear>`)
- `dida365 preference get` (alias `pref`)
- `dida365 task <get|create|update|complete|complete-batch|delete|move|batch|assign|unassign|completed|filter|undone|search|comment>` (alias `t`)
- `dida365 project <list|get|data|members|create|update|delete>` (alias `p`)
- `dida365 group <list|create|update|delete>` (alias `pg`)
- `dida365 column <list|create|update>` (alias `col`)
- `dida365 tag <list|create>`
- `dida365 focus <get|list|create|delete>` (alias `f`)
- `dida365 countdown <list>` (alias `cd`)
- `dida365 habit <list|get|sections|create|update|checkin|checkins>` (alias `h`)
- `dida365 timetable <list|show|today|date|week|export-ics|archive-raw>` (aliases `tt`, `course`)
- `dida365 completions <shell>`

## 7. Rust Engineering & Quality Standards

All code MUST adhere to these standards:
1. **Error Handling**: `thiserror` in `dida365-api` (`DidaError`), `anyhow` in `dida365-cli`. Zero `.unwrap()` / `.expect()` / `panic!` in non-test code.
2. **Ownership & APIs**: Borrow (`&str`, `&[T]`) in public API parameters; avoid redundant clones; use typed newtypes/enums where schemas define fixed values.
3. **HTTP, DateTime & Terminal Styling Layer**: `reqwest` with `rustls-tls` (`default-features = false, features = ["json", "rustls-tls", "multipart"]`) to avoid OpenSSL native linkage issues. Configurable base URLs for deterministic `wiremock` testing. Use `jiff` (with `serde` feature) for all date/time/timezone operations (do NOT use `chrono` or `chrono-tz`). Use `owo-colors` + `anstream` for terminal colors/styling (do NOT use `colored`).
4. **Serde Discipline**:
   - Exact camelCase field names matching `docs/openapi.md` and the Dida365 course timetable schema.
   - `#[serde(skip_serializing_if = "Option::is_none")]` on all optional request body fields.
   - `#[serde(default)]` on optional response fields so sparse server responses never fail deserialization.
   - Handle `200`/`201` with empty body gracefully on endpoints documented as `No Content`.
5. **Linting & Docs**:
   - Workspace Clippy lints clean under `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
   - Public items in `dida365-api` documented with `///`.
6. **Testing**:
   - Every endpoint in `dida365-api` has a `wiremock` unit/integration test verifying HTTP method, exact path, query params, auth headers, request JSON serialization, and response JSON deserialization (plus error status handling like 401/404).
   - Timetable engine tested against the anonymized `timetable_sample.json` fixture (verifying unsorted weeks, duplicate item dedup, Sunday/Monday start-of-week date math, active semester selection, ICS output).
   - CLI argument parsing tests for every subcommand.

## 8. Parallel Orchestration DAG (Orca + `omp`)

- **Wave 1 (`w0-foundation`)**: Workspace setup (`mise.toml`, `Cargo.toml`, `rustfmt.toml`, `.gitignore`), `dida365-api` core (`error`, `config`, `auth`, `client`, `models/common`, `models/preference`, `endpoints/auth`, `endpoints/preference`), `dida365-cli` skeleton (`main`, `cli`, `output`, `commands/auth`, `commands/preference`, `commands/completions`), unit + wiremock tests.
- **Review Gate 1**: Coordinator reviews diff, runs `mise run check`, merges to `main`.
- **Wave 2 (4 parallel `omp` workers in isolated `new-child` worktrees)**:
  - `w1-tasks` — Task + Task Comments (17 endpoints + CLI + tests)
  - `w2-projects` — Project + Group + Column + Tag (16 endpoints + CLI + tests)
  - `w3-life` — Focus + Countdown + Habit (12 endpoints + CLI + tests)
  - `w4-timetable` — Web Course Timetable (4 endpoints + local schedule engine + ICS + CLI + tests)
- **Review Gate 2**: Coordinator reviews all 4 branches against spec & Rust best practices, requests fixes if needed, integrates into `main`.
- **Wave 3 (`w5-qa-docs`)**: End-to-end CLI integration tests (`assert_cmd` + `wiremock`), comprehensive `README.md`, shell completion & offline timetable verification.
- **Wave 4 (`w6-web-session`)**: Web sign-in (`POST /api/v2/user/signon`), `WebSessionClient` with web session cookie `t`, `auth web-login` / `auth cookie set|show|clear`, `--cookie` resolution, and timetable CLI/E2E cookie coverage.
- **Final Audit**: Coordinator runs full `mise run check`, verifies binary behavior, cleans up settled workers/worktrees, reports final summary.

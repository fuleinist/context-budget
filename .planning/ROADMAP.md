# Roadmap — Context Budget

**[1] phases** | **[19] requirements mapped** | All v1 requirements covered ✓

| # | Phase | Goal | Requirements | Success Criteria |
|---|-------|------|--------------|------------------|
| 1 | Core CLI | Build working CLI with session tracking, dashboard, and alerts | CLI-01..CLI-07, DB-01..DB-04, AGENT-01..AGENT-04, DASH-01..DASH-02, ALERT-01..ALERT-03 | 6 |

---

## Phase Details

**Phase 1: Core CLI**

Goal: Ship a working CLI tool that tracks token usage across AI coding agent sessions, displays context budget status, and alerts near limits.

Requirements: CLI-01, CLI-02, CLI-03, CLI-04, CLI-05, CLI-06, CLI-07, DB-01, DB-02, DB-03, DB-04, AGENT-01, AGENT-02, AGENT-03, AGENT-04, DASH-01, DASH-02, ALERT-01, ALERT-02, ALERT-03

Success criteria:
1. `context-budget --help` shows usage with all subcommands documented
2. `context-budget start --agent claude-code` creates a new session in SQLite
3. `context-budget status` shows current session with color-coded context % (or "no active session")
4. `context-budget end` closes session, saves tokens_used and duration to DB
5. `context-budget --agent codex --tokens 80000` tracks Codex session at 128k context window
6. Alerts display at 75%, 90%, 95% context thresholds

---

## Execution Order

1. Initialize Cargo project with clap and rusqlite dependencies
2. Create database module with sessions table
3. Implement CLI subcommands (start, status, end)
4. Add multi-agent support with context window constants
5. Build dashboard with color-coded output
6. Wire alerts to context thresholds
7. Add --json flag for scripting

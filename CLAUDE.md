# Context Budget

## Project Overview

CLI tool that tracks token usage across AI coding agent sessions, predicts remaining context window, and alerts before limits are hit.

**Core value:** Never hit a context limit mid-session without warning.

**Stack:** Rust CLI, SQLite (rusqlite), clap

---

## Phase 1 — Core CLI

Requirements: CLI-01..CLI-07, DB-01..DB-04, AGENT-01..AGENT-04, DASH-01..DASH-02, ALERT-01..ALERT-03

Success criteria:
1. `context-budget --help` shows usage with all subcommands
2. `context-budget start --agent claude-code` creates session in SQLite
3. `context-budget status` shows color-coded context % (or "no active session")
4. `context-budget end` closes session, saves to DB
5. `context-budget --agent codex --tokens 80000` tracks Codex at 128k context
6. Alerts at 75%, 90%, 95% context thresholds

---

## Commands

```bash
cargo build     # Build the CLI
cargo run -- --help  # Test CLI
cargo test      # Run tests
```

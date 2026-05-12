# Context Budget

Token budgeting dashboard and predictor for AI coding agents.

## What This Is

CLI tool that tracks token usage across AI coding agent sessions, predicts remaining context window, and alerts before limits are hit. Supports Claude Code, OpenAI Codex, and Cursor.

## Core Value

Never hit a context limit mid-session without warning.

## Features

- **Session tracking** — record start/end, tokens used, model, session duration
- **Cost prediction** — estimate cost based on model pricing and usage rate
- **Context limit alerts** — warn at 75%, 90%, 95% of context window
- **Historical analysis** — trend token usage over time, identify expensive sessions
- **Multi-agent support** — Claude Code, Codex, Cursor (each with different context limits)

## Technical Approach

- **Stack**: Rust CLI, SQLite via rusqlite, clap for CLI parsing
- **Storage**: `~/.context-budget/db/context_budget.db` (XDG-compliant)
- **Context windows**: Claude Opus 200k, Sonnet 200k, Haiku 200k; Codex 128k; Cursor varies
- **Output**: Terminal dashboard with color-coded status, JSON export available

## Constraints

- Rust 1.70+ required
- SQLite compiled in (no external DB dependency)
- Config file: `~/.context-budget/config.toml`

## Out of Scope

- Web UI / GUI
- Real-time streaming token counting (polling-based)
- Cloud sync / multi-device

---
*Last updated: 2026-05-12 after initialization*
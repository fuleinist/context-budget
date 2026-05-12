# Requirements — Context Budget

## v1 Requirements

### Core CLI

- [ ] **CLI-01**: CLI starts and displays dashboard with current session status
- [ ] **CLI-02**: `start` subcommand begins a new session, prompts for agent type
- [ ] **CLI-03**: `status` subcommand shows current session tokens, model, context % used
- [ ] **CLI-04**: `end` subcommand closes session, saves to database
- [ ] **CLI-05**: `--agent` flag accepts: claude-code, codex, cursor (defaults to claude-code)
- [ ] **CLI-06**: `--tokens` flag accepts manual token count entry
- [ ] **CLI-07**: JSON output mode via `--json` flag for scripting

### Database

- [ ] **DB-01**: SQLite database created at `$HOME/.context-budget/db/`
- [ ] **DB-02**: `sessions` table: id, agent_type, model, started_at, ended_at, tokens_used, cost_estimate
- [ ] **DB-03**: Auto-create DB and tables on first run
- [ ] **DB-04**: Store session history for historical analysis

### Multi-Agent Support

- [ ] **AGENT-01**: Detect agent type via `--agent` flag
- [ ] **AGENT-02**: Claude Code context window: 200k tokens (Opus/Sonnet/Haiku)
- [ ] **AGENT-03**: Codex context window: 128k tokens
- [ ] **AGENT-04**: Cursor context window: varies (use 100k as default)

### Dashboard

- [ ] **DASH-01**: Color-coded status: green (<75%), yellow (75-90%), red (>90%)
- [ ] **DASH-02**: Show: agent type, model, session duration, tokens used, context %

### Alerts

- [ ] **ALERT-01**: Display warning at 75% context usage
- [ ] **ALERT-02**: Display critical warning at 90% context usage
- [ ] **ALERT-03**: Display emergency warning at 95% context usage

## v2 Requirements (Deferred)

- Cost prediction with per-model pricing (input/Output token rates)
- Historical analysis: weekly/monthly trends, average session cost
- Config file for custom context limits and alert thresholds
- Export to CSV/JSON

## Out of Scope

- Web UI / GUI — CLI only
- Real-time streaming token counting — polling-based (manual `--tokens` entry)
- Cloud sync / multi-device — local storage only
- Automatic token counting (no agent integration/API)

---

## Traceability

| REQ-ID | Phase | Description |
|--------|-------|-------------|
| CLI-01 | 1 | CLI starts and displays dashboard |
| CLI-02 | 1 | `start` subcommand |
| CLI-03 | 1 | `status` subcommand |
| CLI-04 | 1 | `end` subcommand |
| CLI-05 | 1 | `--agent` flag |
| CLI-06 | 1 | `--tokens` flag |
| CLI-07 | 1 | `--json` flag |
| DB-01 | 1 | SQLite database setup |
| DB-02 | 1 | sessions table schema |
| DB-03 | 1 | Auto-create DB/tables |
| DB-04 | 1 | Store session history |
| AGENT-01 | 1 | Agent type detection |
| AGENT-02 | 1 | Claude Code context limits |
| AGENT-03 | 1 | Codex context limits |
| AGENT-04 | 1 | Cursor context limits |
| DASH-01 | 1 | Color-coded dashboard |
| DASH-02 | 1 | Session info display |
| ALERT-01 | 1 | 75% warning |
| ALERT-02 | 1 | 90% warning |
| ALERT-03 | 1 | 95% warning |

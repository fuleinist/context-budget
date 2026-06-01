use chrono::{DateTime, Local};
use rusqlite::{params, Connection, Result as SqlResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum AgentType {
    ClaudeCode,
    Codex,
    Cursor,
    OpenAI,
}

impl AgentType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "claude-code" | "claude" => Some(AgentType::ClaudeCode),
            "codex" => Some(AgentType::Codex),
            "cursor" => Some(AgentType::Cursor),
            "openai" | "o1" | "o3" | "o4" => Some(AgentType::OpenAI),
            _ => None,
        }
    }

    pub fn context_window(&self) -> u64 {
        match self {
            AgentType::ClaudeCode => 200_000,
            AgentType::Codex => 128_000,
            AgentType::Cursor => 100_000,
            AgentType::OpenAI => 128_000,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            AgentType::ClaudeCode => "Claude Code",
            AgentType::Codex => "Codex",
            AgentType::Cursor => "Cursor",
            AgentType::OpenAI => "OpenAI",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: i64,
    pub agent_type: AgentType,
    pub model: String,
    pub started_at: DateTime<Local>,
    pub ended_at: Option<DateTime<Local>>,
    pub tokens_used: Option<u64>,
    pub cost_estimate: Option<f64>,
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(path: PathBuf) -> SqlResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(&path)?;
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.init_tables()?;
        Ok(db)
    }

    fn init_tables(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                agent_type TEXT NOT NULL,
                model TEXT NOT NULL DEFAULT 'unknown',
                started_at TEXT NOT NULL,
                ended_at TEXT,
                tokens_used INTEGER,
                cost_estimate REAL
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS active_session (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                session_id INTEGER NOT NULL,
                agent_type TEXT NOT NULL,
                model TEXT NOT NULL DEFAULT 'unknown',
                started_at TEXT NOT NULL,
                tokens_used INTEGER NOT NULL DEFAULT 0
            )",
            [],
        )?;
        Ok(())
    }

    pub fn start_session(&self, agent_type: AgentType, model: &str) -> SqlResult<i64> {
        let conn = self.conn.lock().unwrap();
        let now = Local::now();
        let now_str = now.to_rfc3339();

        // Gracefully close any existing active session so its history row is
        // not orphaned (ended_at / tokens_used / cost_estimate left NULL).
        let prev: Option<(i64, String, i64)> = {
            let mut stmt = conn.prepare(
                "SELECT session_id, agent_type, tokens_used FROM active_session",
            )?;
            match stmt.query_row([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
            }) {
                Ok(v) => Some(v),
                Err(rusqlite::Error::QueryReturnedNoRows) => None,
                Err(e) => return Err(e),
            }
        };
        if let Some((prev_id, prev_agent_str, prev_tokens)) = prev {
            let prev_agent = match prev_agent_str.as_str() {
                "ClaudeCode" => AgentType::ClaudeCode,
                "Codex" => AgentType::Codex,
                "Cursor" => AgentType::Cursor,
                "OpenAI" => AgentType::OpenAI,
                _ => AgentType::ClaudeCode,
            };
            let prev_cost = Self::estimate_cost(prev_tokens as u64, &prev_agent);
            conn.execute(
                "UPDATE sessions SET ended_at = ?1, tokens_used = ?2, cost_estimate = ?3 WHERE id = ?4",
                params![now_str, prev_tokens, prev_cost, prev_id],
            )?;
        }

        conn.execute("DELETE FROM active_session", [])?;

        conn.execute(
            "INSERT INTO sessions (agent_type, model, started_at) VALUES (?1, ?2, ?3)",
            params![format!("{:?}", agent_type), model, now_str],
        )?;

        let session_id = conn.last_insert_rowid();

        conn.execute(
            "INSERT INTO active_session (session_id, agent_type, model, started_at) VALUES (?1, ?2, ?3, ?4)",
            params![session_id, format!("{:?}", agent_type), model, now_str],
        )?;

        Ok(session_id)
    }

    pub fn get_active_session(&self) -> SqlResult<Option<(i64, AgentType, String, DateTime<Local>, u64)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT session_id, agent_type, model, started_at, tokens_used FROM active_session"
        )?;

        let result = stmt.query_row([], |row| {
            let id: i64 = row.get(0)?;
            let agent_str: String = row.get(1)?;
            let model: String = row.get(2)?;
            let started_str: String = row.get(3)?;
            let tokens: i64 = row.get(4)?;
            Ok((id, agent_str, model, started_str, tokens))
        });

        match result {
            Ok((id, agent_str, model, started_str, tokens)) => {
                let agent_type = match agent_str.as_str() {
                    "ClaudeCode" => AgentType::ClaudeCode,
                    "Codex" => AgentType::Codex,
                    "Cursor" => AgentType::Cursor,
                    "OpenAI" => AgentType::OpenAI,
                    _ => AgentType::ClaudeCode,
                };
                let started_at = DateTime::parse_from_rfc3339(&started_str)
                    .map(|dt| dt.with_timezone(&Local))
                    .unwrap_or_else(|_| Local::now());
                Ok(Some((id, agent_type, model, started_at, tokens as u64)))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn update_tokens(&self, tokens: u64) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE active_session SET tokens_used = ?1",
            params![tokens as i64],
        )?;
        Ok(())
    }

    pub fn end_session(&self) -> SqlResult<Option<Session>> {
        let conn = self.conn.lock().unwrap();

        let (session_id, agent_type_str, model, started_at_str, tokens_used) = {
            let mut stmt = conn.prepare(
                "SELECT session_id, agent_type, model, started_at, tokens_used FROM active_session"
            )?;
            match stmt.query_row([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            }) {
                Ok(row) => row,
                Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(None),
                Err(e) => return Err(e),
            }
        };

        let agent_type = match agent_type_str.as_str() {
            "ClaudeCode" => AgentType::ClaudeCode,
            "Codex" => AgentType::Codex,
            "Cursor" => AgentType::Cursor,
            "OpenAI" => AgentType::OpenAI,
            _ => AgentType::ClaudeCode,
        };

        let started = DateTime::parse_from_rfc3339(&started_at_str)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(|_| Local::now());
        let ended = Local::now();
        let cost = Self::estimate_cost(tokens_used as u64, &agent_type);

        conn.execute(
            "UPDATE sessions SET ended_at = ?1, tokens_used = ?2, cost_estimate = ?3 WHERE id = ?4",
            params![ended.to_rfc3339(), tokens_used, cost, session_id],
        )?;
        conn.execute("DELETE FROM active_session", [])?;

        Ok(Some(Session {
            id: session_id,
            agent_type,
            model,
            started_at: started,
            ended_at: Some(ended),
            tokens_used: Some(tokens_used as u64),
            cost_estimate: Some(cost),
        }))
    }

    pub fn get_avg_usage_rate(&self) -> SqlResult<Option<f64>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT tokens_used, ended_at, started_at FROM sessions WHERE ended_at IS NOT NULL AND tokens_used IS NOT NULL ORDER BY ended_at DESC LIMIT 10"
        )?;
        let mut rows = stmt.query([])?;
        let mut total_tokens: i64 = 0;
        let mut total_secs: i64 = 0;
        let mut count = 0;
        while let Some(row) = rows.next()? {
            let tokens: i64 = row.get(0)?;
            let ended_str: String = row.get(1)?;
            let started_str: String = row.get(2)?;
            if let (Ok(ended), Ok(started)) = (
                DateTime::parse_from_rfc3339(&ended_str),
                DateTime::parse_from_rfc3339(&started_str),
            ) {
                let duration = ended.signed_duration_since(started);
                if duration.num_seconds() > 0 {
                    total_tokens += tokens;
                    total_secs += duration.num_seconds();
                    count += 1;
                }
            }
        }
        if count > 0 {
            Ok(Some(total_tokens as f64 / total_secs as f64))
        } else {
            Ok(None)
        }
    }

    pub fn get_recent_sessions(&self, limit: usize, since: Option<DateTime<Local>>) -> SqlResult<Vec<Session>> {
        let conn = self.conn.lock().unwrap();
        let mut sessions = Vec::new();

        if let Some(since_dt) = since {
            let since_str = since_dt.to_rfc3339();
            let mut stmt = conn.prepare(
                "SELECT id, agent_type, model, started_at, ended_at, tokens_used, cost_estimate
                 FROM sessions WHERE started_at >= ?1 ORDER BY started_at DESC LIMIT ?2"
            )?;
            let mut rows = stmt.query(params![since_str, limit as i64])?;
            while let Some(row) = rows.next()? {
                sessions.push(Self::row_to_session(row)?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, agent_type, model, started_at, ended_at, tokens_used, cost_estimate
                 FROM sessions ORDER BY started_at DESC LIMIT ?1"
            )?;
            let mut rows = stmt.query(params![limit as i64])?;
            while let Some(row) = rows.next()? {
                sessions.push(Self::row_to_session(row)?);
            }
        }

        Ok(sessions)
    }

    fn row_to_session(row: &rusqlite::Row) -> rusqlite::Result<Session> {
        let id: i64 = row.get(0)?;
        let agent_str: String = row.get(1)?;
        let model: String = row.get(2)?;
        let started_str: String = row.get(3)?;
        let ended_str: Option<String> = row.get(4)?;
        let tokens_used: Option<i64> = row.get(5)?;
        let cost_estimate: Option<f64> = row.get(6)?;

        let agent_type = match agent_str.as_str() {
            "ClaudeCode" => AgentType::ClaudeCode,
            "Codex" => AgentType::Codex,
            "Cursor" => AgentType::Cursor,
            "OpenAI" => AgentType::OpenAI,
            _ => AgentType::ClaudeCode,
        };

        let started_at = DateTime::parse_from_rfc3339(&started_str)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(|_| Local::now());

        let ended_at = ended_str.and_then(|s| {
            DateTime::parse_from_rfc3339(&s)
                .map(|dt| dt.with_timezone(&Local))
                .ok()
        });

        Ok(Session {
            id,
            agent_type,
            model,
            started_at,
            ended_at,
            tokens_used: tokens_used.map(|t| t as u64),
            cost_estimate,
        })
    }

    fn estimate_cost(tokens: u64, agent_type: &AgentType) -> f64 {
        let per_token = match agent_type {
            AgentType::ClaudeCode => 3.0 / 1_000_000.0,  // $3/M input
            AgentType::Codex => 2.5 / 1_000_000.0,       // GPT-4o: $2.50/M input
            AgentType::Cursor => 0.000015,                // ~$15/M (mid-range estimate)
            AgentType::OpenAI => 15.0 / 1_000_000.0,    // o1: $15/M input
        };
        tokens as f64 * per_token
    }
}

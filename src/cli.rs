use clap::{App, SubCommand};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cli {
    pub command: Option<String>,
    pub agent: Option<String>,
    pub tokens: Option<u64>,
    pub json: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStatus {
    pub active: bool,
    pub agent_type: Option<String>,
    pub model: Option<String>,
    pub tokens_used: Option<u64>,
    pub context_window: Option<u64>,
    pub percent_used: Option<f64>,
    pub started_at: Option<String>,
    pub duration_secs: Option<i64>,
    pub alert_level: Option<String>,
}

impl SessionStatus {
    pub fn no_active_session() -> Self {
        SessionStatus {
            active: false,
            agent_type: None,
            model: None,
            tokens_used: None,
            context_window: None,
            percent_used: None,
            started_at: None,
            duration_secs: None,
            alert_level: None,
        }
    }
}

pub fn build_cli() -> App<'static, 'static> {
    App::new("context-budget")
        .version("0.1.0")
        .about("Token budgeting dashboard for AI coding agents")
        .subcommand(
            SubCommand::with_name("start")
                .about("Start a new tracking session")
                .arg(
                    clap::Arg::with_name("agent")
                        .short("a")
                        .long("agent")
                        .default_value("claude-code")
                        .help("Agent type: claude-code, codex, cursor"),
                )
                .arg(
                    clap::Arg::with_name("model")
                        .short("m")
                        .long("model")
                        .default_value("unknown")
                        .help("Model name"),
                ),
        )
        .subcommand(
            SubCommand::with_name("status").about("Show current session status"),
        )
        .subcommand(
            SubCommand::with_name("update")
                .about("Update current token count")
                .arg(
                    clap::Arg::with_name("count")
                        .short("c")
                        .long("count")
                        .required(true)
                        .takes_value(true)
                        .help("Current token count"),
                ),
        )
        .subcommand(SubCommand::with_name("end").about("End current session"))
        .subcommand(
            SubCommand::with_name("predict")
                .about("Predict token usage and session duration")
                .arg(
                    clap::Arg::with_name("hours")
                        .short("h")
                        .long("hours")
                        .default_value("1")
                        .help("Hours to predict ahead"),
                ),
        )
        .subcommand(
            SubCommand::with_name("history")
                .about("Show session history")
                .arg(
                    clap::Arg::with_name("limit")
                        .short("l")
                        .long("limit")
                        .default_value("10")
                        .help("Number of sessions to show"),
                )
                .arg(
                    clap::Arg::with_name("since")
                        .long("since")
                        .default_value("")
                        .help("Filter sessions since YYYY-MM-DD"),
                ),
        )
        .arg(
            clap::Arg::with_name("agent")
                .short("a")
                .long("agent")
                .help("Agent type: claude-code, codex, cursor"),
        )
        .arg(
            clap::Arg::with_name("tokens")
                .short("t")
                .long("tokens")
                .help("Current token count"),
        )
        .arg(
            clap::Arg::with_name("json")
                .short("j")
                .long("json")
                .help("Output JSON format"),
        )
}

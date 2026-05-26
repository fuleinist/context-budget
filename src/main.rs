mod cli;
mod db;

use chrono::{Local, NaiveDate};
use cli::{build_cli, SessionStatus};
use db::{AgentType, Database};

/// Cost per token by agent type (input tokens, USD)
fn cost_per_token(agent_type: &AgentType) -> f64 {
    match agent_type {
        AgentType::ClaudeCode => 3.0 / 1_000_000.0, // $3/M
        AgentType::Codex => 2.5 / 1_000_000.0,    // $2.50/M (GPT-4o)
        AgentType::Cursor => 0.000015,              // ~mid-range estimate
        AgentType::OpenAI => 15.0 / 1_000_000.0,  // o1 at $15/M
    }
}

fn main() {
    let matches = build_cli().get_matches();

    let db_path = dirs::home_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".context-budget")
        .join("db")
        .join("context_budget.db");

    let db = match Database::new(db_path.clone()) {
        Ok(db) => db,
        Err(e) => {
            eprintln!("Failed to open database: {}", e);
            std::process::exit(1);
        }
    };

    let json = matches.is_present("json");

    if let Some(subcommand_name) = matches.subcommand_name() {
        match subcommand_name {
            "start" => {
                let subcommand = matches.subcommand_matches("start").unwrap();
                let agent = subcommand
                    .value_of("agent")
                    .unwrap_or("claude-code")
                    .to_string();
                let model = subcommand.value_of("model").unwrap_or("unknown").to_string();
                let agent_type = AgentType::from_str(&agent).unwrap_or(AgentType::ClaudeCode);
                match db.start_session(agent_type, &model) {
                    Ok(session_id) => {
                        if json {
                            println!("{{\"active\":true,\"session_id\":{}}}", session_id);
                        } else {
                            println!("Session started: ID {}", session_id);
                            println!("Agent: {}", agent_type.display_name());
                            println!("Model: {}", model);
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to start session: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            "update" => {
                let subcommand = matches.subcommand_matches("update").unwrap();
                let tokens: u64 = subcommand
                    .value_of("count")
                    .unwrap()
                    .parse()
                    .unwrap_or(0);
                match db.update_tokens(tokens) {
                    Ok(_) => {
                        if json {
                            println!("{{\"updated\":true,\"tokens\":{}}}", tokens);
                        } else {
                            println!("Updated token count: {}", tokens);
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to update tokens: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            "status" => {
                handle_status(&db, json);
            }
            "end" => {
                handle_end(&db, json);
            }
            "history" => {
                let subcommand = matches.subcommand_matches("history").unwrap();
                let limit = subcommand
                    .value_of("limit")
                    .unwrap_or("10")
                    .parse()
                    .unwrap_or(10);
                let since = subcommand
                    .value_of("since")
                    .filter(|s| !s.is_empty())
                    .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                    .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Local));
                handle_history(&db, limit, since, json);
            }
            "predict" => {
                let subcommand = matches.subcommand_matches("predict").unwrap();
                let hours: f64 = subcommand
                    .value_of("hours")
                    .unwrap_or("1")
                    .parse()
                    .unwrap_or(1.0);
                handle_predict(&db, hours, json);
            }
            _ => {
                eprintln!("Unknown subcommand");
                std::process::exit(1);
            }
        }
    } else {
        let agent_flag = matches.value_of("agent");
        let tokens_flag: Option<u64> = matches.value_of("tokens").and_then(|s| s.parse().ok());

        if let Some(agent_str) = agent_flag {
            let agent_type = AgentType::from_str(agent_str).unwrap_or(AgentType::ClaudeCode);
            let context_window = agent_type.context_window();
            if let Some(tokens) = tokens_flag {
                db.update_tokens(tokens).ok();
                let percent = (tokens as f64 / context_window as f64) * 100.0;
                let alert = get_alert_level(percent);
                if json {
                    println!(
                        "{{\"agent\":\"{}\",\"tokens\":{},\"context_window\":{},\"percent_used\":{}}}",
                        agent_type.display_name(),
                        tokens,
                        context_window,
                        percent
                    );
                } else {
                    print_dashboard(
                        agent_type.display_name(),
                        "via flags",
                        tokens,
                        context_window,
                        percent,
                        0,
                        alert,
                    );
                }
            } else if json {
                println!(
                    "{{\"agent\":\"{}\",\"context_window\":{}}}",
                    agent_type.display_name(),
                    context_window
                );
            } else {
                println!(
                    "Agent: {} | Context window: {} tokens",
                    agent_type.display_name(),
                    context_window
                );
            }
        } else {
            handle_status(&db, json);
        }
    }
}

fn handle_status(db: &Database, json: bool) {
    match db.get_active_session() {
        Ok(Some((_id, agent_type, model, started_at, tokens_used))) => {
            let context_window = agent_type.context_window();
            let percent_used = (tokens_used as f64 / context_window as f64) * 100.0;
            let duration = Local::now().signed_duration_since(started_at);
            let duration_secs = duration.num_seconds();
            let alert = get_alert_level(percent_used);

            if json {
                let status = SessionStatus {
                    active: true,
                    agent_type: Some(agent_type.display_name().to_string()),
                    model: Some(model),
                    tokens_used: Some(tokens_used),
                    context_window: Some(context_window),
                    percent_used: Some(percent_used),
                    started_at: Some(started_at.to_rfc3339()),
                    duration_secs: Some(duration_secs),
                    alert_level: Some(alert.to_string()),
                };
                serde_json::to_writer(std::io::stdout(), &status).ok();
            } else {
                print_dashboard(
                    agent_type.display_name(),
                    &model,
                    tokens_used,
                    context_window,
                    percent_used,
                    duration_secs,
                    alert,
                );
            }
        }
        Ok(None) => {
            if json {
                serde_json::to_writer(std::io::stdout(), &SessionStatus::no_active_session()).ok();
            } else {
                println!("No active session. Run `context-budget start` to begin.");
            }
        }
        Err(e) => {
            eprintln!("Failed to get session status: {}", e);
            std::process::exit(1);
        }
    }
}

fn handle_end(db: &Database, json: bool) {
    if let Some(session) = db.end_session().unwrap_or(None) {
        let duration = session
            .ended_at
            .unwrap_or_else(Local::now)
            .signed_duration_since(session.started_at);
        let duration_secs = duration.num_seconds();

        if json {
            println!(
                "{{\"session_id\":{},\"agent\":\"{}\",\"tokens\":{},\"duration_secs\":{},\"cost_estimate\":{}}}",
                session.id,
                session.agent_type.display_name(),
                session.tokens_used.unwrap_or(0),
                duration_secs,
                session.cost_estimate.unwrap_or(0.0)
            );
        } else {
            println!("Session ended:");
            println!("  Agent: {}", session.agent_type.display_name());
            println!("  Tokens used: {}", session.tokens_used.unwrap_or(0));
            println!("  Duration: {}s", duration_secs);
            println!("  Est. cost: ${:.4}", session.cost_estimate.unwrap_or(0.0));
        }
    } else if json {
        println!("{{\"error\":\"No active session to end\"}}");
    } else {
        println!("No active session to end.");
    }
}

fn handle_history(db: &Database, limit: usize, since: Option<chrono::DateTime<Local>>, json: bool) {
    match db.get_recent_sessions(limit, since) {
        Ok(sessions) => {
            if json {
                serde_json::to_writer(std::io::stdout(), &sessions).ok();
            } else {
                if sessions.is_empty() {
                    println!("No session history.");
                    return;
                }
                println!("Recent Sessions:");
                for s in sessions {
                    let duration = s
                        .ended_at
                        .unwrap_or_else(Local::now)
                        .signed_duration_since(s.started_at);
                    println!(
                        "  [{:>3}] {} | {} | {}s | {} tokens | ${:.4}",
                        s.id,
                        s.agent_type.display_name(),
                        s.model,
                        duration.num_seconds(),
                        s.tokens_used.unwrap_or(0),
                        s.cost_estimate.unwrap_or(0.0)
                    );
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to get session history: {}", e);
            std::process::exit(1);
        }
    }
}

fn handle_predict(db: &Database, hours: f64, json: bool) {
    let (agent_type, current_tokens) = match db.get_active_session() {
        Ok(Some((_, at, _, _, tokens))) => (at, tokens),
        Ok(None) => {
            eprintln!("No active session. Run `context-budget start` first.");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Failed to get session: {}", e);
            std::process::exit(1);
        }
    };
    let context_window = agent_type.context_window();
    let rate = db.get_avg_usage_rate().unwrap_or(None);
    let rate = rate.unwrap_or(1000.0);
    let secs = (hours * 3600.0) as i64;
    let predicted = current_tokens as f64 + (rate * secs as f64);
    let percent = (predicted / context_window as f64) * 100.0;
    let cost = predicted * cost_per_token(&agent_type);
    if json {
        println!(
            "{{\"current_tokens\":{},\"rate_per_sec\":{:.2},\"predicted_tokens\":{:.0},\"context_window\":{},\"percent_used\":{:.1},\"cost_estimate\":{:.4}}}",
            current_tokens,
            rate,
            predicted,
            context_window,
            percent,
            cost
        );
    } else {
        println!();
        println!("+-----------------------------------+");
        println!("|       USAGE PREDICTION             |");
        println!("+-----------------------------------+");
        println!("| Current tokens: {:>15} |", current_tokens);
        println!("| Rate (avg/sec): {:>15.2} |", rate);
        println!("| Predicting:     {:>15.0}h |", hours);
        println!("+-----------------------------------+");
        println!("| Predicted:      {:>15.0} |", predicted as u64);
        println!("| Context window: {:>15} |", context_window);
        println!("| Percent used:   {:>15.1}% |", percent);
        println!("| Est. cost:       {:>15.4} |", cost);
        println!("+-----------------------------------+");
        if percent >= 90.0 {
            println!("\x1b[91mWARNING: Likely to exceed context limit!\x1b[0m");
        } else if percent >= 75.0 {
            println!("\x1b[93mCAUTION: Approaching context limit.\x1b[0m");
        } else {
            println!("\x1b[92mSafe: Within context limits.\x1b[0m");
        }
    }
}

fn get_alert_level(percent: f64) -> &'static str {
    if percent >= 95.0 {
        "EMERGENCY"
    } else if percent >= 90.0 {
        "CRITICAL"
    } else if percent >= 75.0 {
        "WARNING"
    } else {
        "OK"
    }
}

fn print_dashboard(
    agent: &str,
    model: &str,
    tokens: u64,
    context_window: u64,
    percent: f64,
    duration_secs: i64,
    alert: &str,
) {
    let color = match alert {
        "EMERGENCY" => "\x1b[91m",
        "CRITICAL" => "\x1b[91m",
        "WARNING" => "\x1b[93m",
        _ => "\x1b[92m",
    };
    let reset = "\x1b[0m";

    println!();
    println!("+-----------------------------------+");
    println!("|       CONTEXT BUDGET DASHBOARD     |");
    println!("+-----------------------------------+");
    println!("| Agent:      {:<23} |", agent);
    println!("| Model:      {:<23} |", model);
    println!("| Tokens:     {:>21} |", tokens);
    println!("| Limit:      {:>21} |", context_window);
    println!("| Duration:   {:>21}s |", duration_secs);
    println!("+-----------------------------------+");
    println!("| {:>6}: {:>23} |", "Status", alert);
    println!("| {:>6}: {:>24.1}% |", "Used", percent);
    println!("| {:>6}: {:>24.1}% |", "Remaining", 100.0 - percent);
    println!("+-----------------------------------+");

    if alert != "OK" {
        println!();
        let msg = match alert {
            "WARNING" => "WARNING: Approaching context limit. Consider archiving or starting fresh.",
            "CRITICAL" => "CRITICAL: Context window nearly exhausted. Save work and start new session soon.",
            "EMERGENCY" => "EMERGENCY: Context limit imminent! End session immediately to avoid data loss.",
            _ => "",
        };
        println!("{}{}{}", color, msg, reset);
    }
}

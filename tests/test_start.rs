use std::fs;
use std::path::PathBuf;

fn setup_test_db() -> PathBuf {
    let dir = std::env::temp_dir().join("context-budget-test-start");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.join("test.db")
}

#[test]
fn test_start_ends_previous_session() {
    use context_budget::db::{Database, AgentType};

    let db_path = setup_test_db();
    let db = Database::new(db_path.clone()).unwrap();

    // Start first session
    let first_id = db
        .start_session(AgentType::ClaudeCode, "claude-3-5-sonnet")
        .unwrap();
    db.update_tokens(50_000).unwrap();

    // Start second session WITHOUT explicitly ending the first
    let second_id = db.start_session(AgentType::Codex, "gpt-4o").unwrap();
    assert!(second_id > first_id);

    // The first session should be closed gracefully (ended_at, tokens_used, cost_estimate)
    // so it doesn't appear as a ghost row in history.
    let sessions = db.get_recent_sessions(10, None).unwrap();
    assert_eq!(sessions.len(), 2);

    let first_session = sessions
        .iter()
        .find(|s| s.id == first_id)
        .expect("first session should still be in history");
    assert!(
        first_session.ended_at.is_some(),
        "first session should have ended_at after starting new session"
    );
    assert_eq!(
        first_session.tokens_used,
        Some(50_000),
        "first session should preserve last-known token count"
    );
    assert!(
        first_session.cost_estimate.is_some(),
        "first session should have cost_estimate computed"
    );

    // Cleanup
    let _ = fs::remove_dir_all(db_path.parent().unwrap());
}

use std::fs;
use std::path::PathBuf;

fn setup_test_db() -> PathBuf {
    let dir = std::env::temp_dir().join("context-budget-test");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.join("test.db")
}

#[test]
fn test_update_tokens() {
    use context_budget::db::{Database, AgentType};
    
    let db_path = setup_test_db();
    let db = Database::new(db_path.clone()).unwrap();
    
    // Start a session
    let session_id = db.start_session(AgentType::ClaudeCode, "test-model").unwrap();
    assert!(session_id > 0);
    
    // Update tokens
    let result = db.update_tokens(50000);
    assert!(result.is_ok());
    
    // Verify tokens were updated
    let session = db.get_active_session().unwrap();
    assert!(session.is_some());
    let (_, _, _, _, tokens) = session.unwrap();
    assert_eq!(tokens, 50000);
    
    // Cleanup
    let _ = fs::remove_dir_all(db_path.parent().unwrap());
}

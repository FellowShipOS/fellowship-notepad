//! Fellowship Notepad has separate configuration and recovery storage.

use rustxt_core::config::Paths;

#[test]
fn notepad_does_not_share_rustxt_storage() {
    let paths = Paths::discover();
    assert!(paths.config_dir.ends_with("fellowship-notepad"));
    assert!(paths.data_dir.ends_with("fellowship-notepad"));
    assert!(paths
        .session_db()
        .ends_with("fellowship-notepad/session.db"));
}

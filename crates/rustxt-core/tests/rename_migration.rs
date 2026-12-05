//! Sting keeps its own storage, separate from RusTXT's, and adopts the
//! directories it used while it was called Fellowship Notepad.
use std::fs;

#[test]
fn fellowship_notepad_dirs_are_adopted_when_sting_ones_are_missing() {
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("config");
    let data = root.path().join("data");
    fs::create_dir_all(config.join("fellowship-notepad/themes")).unwrap();
    fs::create_dir_all(data.join("fellowship-notepad")).unwrap();
    fs::create_dir_all(config.join("rustxt")).unwrap();
    fs::write(config.join("fellowship-notepad/config.toml"), "x = 1\n").unwrap();
    fs::write(data.join("fellowship-notepad/session.db"), b"db").unwrap();
    std::env::remove_var("STING_DATA_DIR");
    std::env::set_var("APPDATA", &config);
    std::env::set_var("LOCALAPPDATA", &data);
    std::env::set_var("XDG_CONFIG_HOME", &config);
    std::env::set_var("XDG_DATA_HOME", &data);
    std::env::set_var("XDG_CACHE_HOME", root.path().join("cache"));

    let paths = rustxt_core::config::Paths::discover();

    assert_eq!(paths.config_dir, config.join("sting"));
    assert_eq!(fs::read_to_string(paths.config_file()).unwrap(), "x = 1\n");
    assert!(paths.themes_dir().is_dir());
    assert_eq!(fs::read(paths.session_db()).unwrap(), b"db");
    assert!(!config.join("fellowship-notepad").exists());
    assert!(!data.join("fellowship-notepad").exists());
    assert!(
        config.join("rustxt").is_dir(),
        "RusTXT's own storage is untouched"
    );
}

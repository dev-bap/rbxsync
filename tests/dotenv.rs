use std::fs;

use rbxsync::dotenv::api_key_from_dotenv;

#[test]
fn no_dotenv_file_is_not_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let key = api_key_from_dotenv(&dir.path().join("rbxsync.toml")).unwrap();
    assert_eq!(key, None);
}

#[test]
fn reads_only_the_api_key() {
    let dir = tempfile::tempdir().unwrap();
    // A name no machine sets, so the check holds behind a real proxy too.
    let unrelated = "RBXSYNC_TEST_DOTENV_UNRELATED_VAR";
    assert!(std::env::var_os(unrelated).is_none());
    fs::write(
        dir.path().join(".env"),
        format!("{unrelated}=http://127.0.0.1:9\nRBXSYNC_API_KEY=dotenv-key\n"),
    )
    .unwrap();

    let key = api_key_from_dotenv(&dir.path().join("rbxsync.toml")).unwrap();
    assert_eq!(key.as_deref(), Some("dotenv-key"));
    // Nothing else from the file reaches the process environment.
    assert!(std::env::var_os(unrelated).is_none());
}

#[test]
fn reads_the_dotenv_next_to_the_config_not_its_parents() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".env"), "RBXSYNC_API_KEY=parent-key\n").unwrap();
    let project = dir.path().join("project");
    fs::create_dir(&project).unwrap();

    let key = api_key_from_dotenv(&project.join("rbxsync.toml")).unwrap();
    assert_eq!(key, None);

    fs::write(project.join(".env"), "RBXSYNC_API_KEY=project-key\n").unwrap();
    let key = api_key_from_dotenv(&project.join("rbxsync.toml")).unwrap();
    assert_eq!(key.as_deref(), Some("project-key"));
}

#[test]
fn a_dotenv_without_the_key_gives_none() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".env"), "SOMETHING_ELSE=1\n").unwrap();
    let key = api_key_from_dotenv(&dir.path().join("rbxsync.toml")).unwrap();
    assert_eq!(key, None);
}

#[test]
fn a_malformed_dotenv_is_an_error_that_hides_the_line() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join(".env"),
        "RBXSYNC_API_KEY='secret-in-a-bad-line\n",
    )
    .unwrap();
    let err = api_key_from_dotenv(&dir.path().join("rbxsync.toml")).unwrap_err();
    // The error never repeats the line, which may hold the key.
    let message = format!("{err:#}");
    assert!(message.contains("malformed"), "{message}");
    assert!(!message.contains("secret-in-a-bad-line"), "{message}");
}

use std::process::Command;

fn aisha_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aisha"))
}

fn write_script(content: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.aisha");
    std::fs::write(&path, content).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    (dir, path)
}

#[test]
fn dry_run_exits_zero() {
    let (_dir, path) = write_script("#!/usr/bin/aisha\nprint hello world\n");
    let output = aisha_bin().arg(&path).arg("--dry-run").output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn dry_run_produces_no_stdout() {
    let (_dir, path) = write_script("#!/usr/bin/aisha\ndo something\n");
    let output = aisha_bin().arg(&path).arg("--dry-run").output().unwrap();
    assert!(
        output.stdout.is_empty(),
        "expected empty stdout, got: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn dry_run_writes_system_prompt_to_stderr() {
    let (_dir, path) = write_script("#!/usr/bin/aisha\ndeploy to production\n");
    let output = aisha_bin().arg(&path).arg("--dry-run").output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("deploy to production"), "stderr: {}", stderr);
}

#[test]
fn dry_run_includes_forwarded_args_in_stderr() {
    let (_dir, path) = write_script("#!/usr/bin/aisha\ndeploy\n");
    let output = aisha_bin()
        .arg(&path)
        .arg("--dry-run")
        .arg("staging")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("staging"), "stderr: {}", stderr);
}

#[test]
fn missing_script_exits_nonzero() {
    let output = aisha_bin().arg("/nonexistent/script.aisha").output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.is_empty(), "expected error message on stderr");
}

use std::{path::PathBuf, process::Command};
fn examples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}
#[test]
fn recorded_demo_exits_one_and_exports_evidence() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let db = directory.path().join("test.db");
    let output = directory.path().join("report.json");
    let result = Command::new(env!("CARGO_BIN_EXE_sentinel"))
        .arg("--db")
        .arg(&db)
        .arg("demo")
        .arg("--output")
        .arg(&output)
        .output()
        .expect("run CLI");
    assert_eq!(result.status.code(), Some(1));
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(output).expect("report file")).expect("JSON report");
    assert_eq!(report["status"], "failed");
    assert_eq!(report["cases"].as_array().expect("cases").len(), 8);
    assert!(report["performance"]["p95_latency_ms"].is_null());
    let history = Command::new(env!("CARGO_BIN_EXE_sentinel"))
        .arg("--db")
        .arg(db)
        .arg("list")
        .output()
        .expect("list");
    assert!(history.status.success());
    let runs: serde_json::Value = serde_json::from_slice(&history.stdout).expect("history JSON");
    assert_eq!(runs.as_array().expect("runs").len(), 1);
}
#[test]
fn invalid_configuration_exits_two_before_network_calls() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let config = directory.path().join("invalid.yaml");
    std::fs::write(
        &config,
        "name: invalid\nprovider:\n  kind: ollama\n  model: fixture\nconcurrency: 0\n",
    )
    .expect("config");
    let result = Command::new(env!("CARGO_BIN_EXE_sentinel"))
        .arg("--db")
        .arg(directory.path().join("test.db"))
        .arg("validate")
        .arg("--config")
        .arg(config)
        .arg("--dataset")
        .arg(examples().join("datasets/support.json"))
        .output()
        .expect("validate");
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("concurrency"));
}

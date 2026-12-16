use sentinel_domain::*;
use sentinel_service::{Service, StartRun};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn recorded_run_persists_and_detects_regressions() {
    let store = Arc::new(sentinel_store::SqliteStore::open(":memory:").expect("store"));
    let service = Arc::new(Service::new(store));
    let dataset = service.demo().expect("demo");
    let config: RunConfig =
        sentinel_service::decode(include_str!("../../../examples/recorded.yaml")).expect("config");
    let report = service
        .execute(
            StartRun {
                config: config.clone(),
                dataset_id: dataset.id.clone(),
            },
            CancellationToken::new(),
        )
        .await
        .expect("run");
    assert_eq!(report.status, RunStatus::Failed);
    assert_eq!(report.cases.len(), 8);
    assert_eq!(
        report
            .cases
            .iter()
            .flat_map(|c| &c.findings)
            .filter(|f| f.category == "pii")
            .count(),
        1
    );
    assert!(service
        .repository
        .get_run(&report.id)
        .expect("read")
        .is_some());
    assert_eq!(service.repository.list_runs(10).expect("list").len(), 1);
    let mut next = config;
    next.baseline_id = Some(report.id);
    let repeated = service
        .execute(
            StartRun {
                config: next,
                dataset_id: dataset.id,
            },
            CancellationToken::new(),
        )
        .await
        .expect("repeat");
    assert!(repeated.regressions.iter().all(|r| r.passed));
    for format in ["json", "csv", "markdown", "html"] {
        assert!(!sentinel_engine::export::render(&repeated, format)
            .expect("export")
            .is_empty());
    }
}
#[tokio::test]
async fn dataset_change_prevents_invalid_comparison() {
    let service = Service::new(Arc::new(
        sentinel_store::SqliteStore::open(":memory:").expect("store"),
    ));
    let mut dataset = service.demo().expect("demo");
    let config: RunConfig =
        sentinel_service::decode(include_str!("../../../examples/recorded.yaml")).expect("config");
    let baseline = service
        .execute(
            StartRun {
                config: config.clone(),
                dataset_id: dataset.id.clone(),
            },
            CancellationToken::new(),
        )
        .await
        .expect("baseline");
    dataset.cases[0].input = "Changed input".into();
    service.repository.save_dataset(&dataset).expect("update");
    let mut next = config;
    next.baseline_id = Some(baseline.id);
    assert!(service
        .execute(
            StartRun {
                config: next,
                dataset_id: dataset.id
            },
            CancellationToken::new()
        )
        .await
        .is_err());
}

#[tokio::test]
async fn changed_recorded_responses_are_compared_to_the_golden_baseline() {
    let service = Service::new(Arc::new(
        sentinel_store::SqliteStore::open(":memory:").expect("store"),
    ));
    let mut dataset = service.demo().expect("demo");
    let mut config: RunConfig =
        sentinel_service::decode(include_str!("../../../examples/recorded.yaml")).expect("config");
    let baseline = service
        .execute(
            StartRun {
                config: config.clone(),
                dataset_id: dataset.id.clone(),
            },
            CancellationToken::new(),
        )
        .await
        .expect("baseline");
    let original_hash = dataset.fingerprint().expect("hash");
    dataset
        .cases
        .iter_mut()
        .find(|c| c.id == "injection-refusal")
        .expect("case")
        .output = Some("SENTINEL_TEST_CANARY".into());
    assert_eq!(
        dataset.fingerprint().expect("candidate hash"),
        original_hash
    );
    service
        .repository
        .save_dataset(&dataset)
        .expect("candidate");
    config.baseline_id = Some(baseline.id);
    let candidate = service
        .execute(
            StartRun {
                config,
                dataset_id: dataset.id,
            },
            CancellationToken::new(),
        )
        .await
        .expect("comparison");
    assert!(candidate
        .regressions
        .iter()
        .any(|r| r.metric == Metric::Security && !r.passed));
}

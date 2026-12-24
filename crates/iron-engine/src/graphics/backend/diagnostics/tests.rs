use super::*;
use crate::FrameSample;
use DiagnosticArea::*;
use DiagnosticLevel::*;

fn report() -> RuntimeDiagnostics {
    RuntimeDiagnostics {
        api: GraphicsApi::Vulkan,
        resources: Default::default(),
        submissions: Default::default(),
        entries: Vec::new(),
    }
}
#[test]
fn pending_work_is_not_a_sync_error() {
    let mut report = report();
    report.submissions.last_submission = 5;
    report.submissions.completed_submission = 4;
    report.submissions.pending_fences = 1;
    report.check_sync();
    assert!(report.entries.iter().all(|e| e.level == Info));
    report.submissions.completed_submission = 6;
    report.check_sync();
    assert!(report.has_errors());
    assert!(
        report
            .entries
            .iter()
            .any(|e| e.area == Synchronization && e.level == Error)
    );
}
#[test]
fn budgets_warn_only_above_the_limit() {
    let mut r = report();
    let mut history = PerformanceHistory::default();
    for ms in [15, 16, 17] {
        history.push(FrameSample {
            frame_time: Duration::from_millis(ms),
            ..Default::default()
        });
    }
    r.resources.estimated_gpu_bytes = 100;
    r.check_budget(Some(ResourceBudget::new(100)));
    r.performance(&history, Some(Duration::from_millis(17)));
    assert!(r.entries.iter().all(|e| e.level == Info));
    r.check_budget(Some(ResourceBudget::new(99)));
    r.performance(&history, Some(Duration::from_millis(16)));
    let warnings = r
        .entries
        .iter()
        .filter(|e| e.level == Warning)
        .collect::<Vec<_>>();
    assert_eq!(warnings.len(), 2);
    assert_eq!(warnings[0].area, Resources);
    assert_eq!(warnings[1].area, Performance);
    assert!(warnings[1].message.starts_with("1 "));
    assert!(!r.has_errors());
}
#[test]
fn multiline_error_keeps_its_context() {
    let mut r = report();
    r.record(Application, Error, "Load failed\n[Info] details");
    assert!(r.has_errors());
    assert!(
        r.to_string()
            .contains("[Error] Application | Load failed\n    [Info] details")
    );
}

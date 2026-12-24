use super::*;
use crate::{FrameSample, GpuSample};

#[test]
fn overlay_is_opt_in_and_handles_missing_data() {
    let mut overlay = PerformanceOverlay::default();
    let history = PerformanceHistory::default();
    let size = [1280, 720];
    assert!(overlay.draw(size, None, None, &history).lines().is_empty());
    overlay.enabled = true;
    assert!(
        overlay
            .draw([0, 0], None, None, &history)
            .lines()
            .is_empty()
    );
    assert!(!overlay.draw(size, None, None, &history).lines().is_empty());
    let sample = PerformanceSnapshot::default();
    let lines = overlay
        .draw(size, Some(Duration::ZERO), Some(sample), &history)
        .lines();
    assert!(!lines.is_empty());
    assert!(
        lines
            .iter()
            .all(|l| l.start.is_finite() && l.end.is_finite() && l.color != GPU)
    );
}

#[test]
fn pass_pages_wrap_and_ignore_older_frames() {
    let mut history = PerformanceHistory::default();
    let mut overlay = PerformanceOverlay {
        enabled: true,
        origin: [0, 0],
        ..Default::default()
    };
    let dt = Duration::from_millis(16);
    let mut snapshot = PerformanceSnapshot::default();
    for frame_index in 1..=2 {
        snapshot.frame = FrameSample {
            frame_index,
            frame_time: dt,
            cpu_time: dt / 2,
            gpu_time: Some(dt / 4),
            ..Default::default()
        };
        history.push(snapshot.frame);
        history.record_gpu_sample(&GpuSample::new(frame_index, "pass/Geometry", dt / 8));
        history.record_gpu_sample(&GpuSample::new(frame_index, "pass/Lighting", dt / 8));
        history.record_gpu_sample(&GpuSample::new(frame_index, "frame", dt / 4));
    }
    let mut page = |index| {
        overlay.pass_page = index;
        overlay
            .draw([196, 128], Some(dt), Some(snapshot), &history)
            .lines()
            .to_vec()
    };
    let first = page(0);
    assert_ne!(first, page(1));
    assert_eq!(first, page(2));
    assert!(first.iter().any(|l| l.color == GPU && l.start.x != l.end.x));
    assert!(first.iter().all(|line| {
        [line.start, line.end]
            .iter()
            .all(|p| p.x.abs() <= 1. && p.y.abs() <= 1.)
    }));
}

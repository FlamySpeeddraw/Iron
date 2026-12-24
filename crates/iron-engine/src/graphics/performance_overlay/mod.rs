mod font;
mod panel;
#[cfg(test)]
mod tests;

use crate::{DebugDraw, PerformanceHistory, PerformanceSnapshot, Vector3};
use panel::Panel;
use std::time::Duration;

const TEXT: Vector3 = Vector3::new(0.86, 0.93, 1.);
const CPU: Vector3 = Vector3::new(0.26, 0.78, 1.);
const GPU: Vector3 = Vector3::new(0.39, 1., 0.61);
const ACCENT: Vector3 = Vector3::new(1., 0.74, 0.28);
const WIDTH: u32 = 196;

pub struct PerformanceOverlay {
    pub enabled: bool,
    pub origin: [u32; 2],
    pub pass_page: usize,
    draw: DebugDraw,
    text: String,
}

impl Default for PerformanceOverlay {
    fn default() -> Self {
        Self {
            enabled: false,
            origin: [12, 12],
            pass_page: 0,
            draw: DebugDraw::default(),
            text: String::new(),
        }
    }
}

impl PerformanceOverlay {
    #[cfg(feature = "vulkan")]
    pub(crate) fn lines(&self) -> &[crate::DebugLine] {
        if self.enabled { self.draw.lines() } else { &[] }
    }
    pub fn draw(
        &mut self,
        extent: [u32; 2],
        interval: Option<Duration>,
        snapshot: Option<PerformanceSnapshot>,
        history: &PerformanceHistory,
    ) -> &DebugDraw {
        self.draw.clear();
        let w = extent[0].saturating_sub(self.origin[0]);
        let h = extent[1].saturating_sub(self.origin[1]);
        if !self.enabled || w < WIDTH || h < 128 {
            return &self.draw;
        }
        let scale = if w >= WIDTH * 2 && h >= 360 { 2 } else { 1 };
        let mut panel = Panel {
            draw: &mut self.draw,
            text: &mut self.text,
            origin: self.origin,
            extent,
            scale,
        };
        let Some(sample) = snapshot else {
            panel.rect(0, 0, WIDTH, 19, Vector3::new(0.03, 0.06, 0.1));
            panel.label(7, 6, TEXT, format_args!("WAITING FOR FRAME"));
            return &self.draw;
        };
        let passes = || {
            history
                .gpu_samples()
                .rev()
                .take_while(|s| s.frame_index == sample.frame.frame_index)
                .filter_map(|s| {
                    s.name
                        .strip_prefix("pass/")
                        .map(|name| (name, s.milliseconds()))
                })
        };
        let count = passes().count();
        let limit = ((h / scale - 116) / 11) as usize;
        let pages = count.div_ceil(limit).max(1);
        let page = self.pass_page % pages;
        let rows = limit.min(count - page * limit);
        panel.rect(
            0,
            0,
            WIDTH,
            116 + rows as u32 * 11,
            Vector3::new(0.025, 0.045, 0.075),
        );
        panel.rect(0, 0, WIDTH, 2, CPU);
        if let Some(dt) = interval.filter(|d| !d.is_zero()) {
            let seconds = dt.as_secs_f64();
            panel.label(
                7,
                8,
                TEXT,
                format_args!("{:.0} FPS   {:.2} MS FRAME", 1. / seconds, seconds * 1000.),
            );
        } else {
            panel.label(7, 8, TEXT, format_args!("FPS --   FRAME --"));
        }
        panel.label(
            7,
            21,
            CPU,
            format_args!("CPU {:6.2} MS", sample.frame.cpu_milliseconds()),
        );
        if let Some(ms) = sample.frame.gpu_milliseconds() {
            panel.label(100, 21, GPU, format_args!("GPU {:6.2} MS", ms));
        } else {
            panel.label(100, 21, TEXT, format_args!("GPU N/A"));
        }
        chart(&mut panel, history);
        let d = sample.drawing;
        panel.label(
            7,
            66,
            TEXT,
            format_args!("DRAWS {}  TRIS {}", d.draw_calls(), d.submitted_triangles()),
        );
        panel.label(
            7,
            78,
            TEXT,
            format_args!("INSTANCES {}", d.submitted_instances()),
        );
        panel.label(
            7,
            90,
            TEXT,
            format_args!(
                "GPU EST {:.2} MIB",
                sample.resources.memory.estimated_gpu_bytes as f64 / 1048576.
            ),
        );
        if count > 0 {
            panel.label(
                7,
                102,
                ACCENT,
                format_args!("GPU PASSES MS          {}/{}", page + 1, pages),
            );
            let skip = count - page * limit - rows;
            for (i, (name, ms)) in passes().skip(skip).take(rows).enumerate() {
                let y = 114 + (rows - 1 - i) as u32 * 11;
                panel.label(7, y, TEXT, format_args!("{name:.21}"));
                panel.label(141, y, GPU, format_args!("{ms:7.3}"));
            }
        } else {
            panel.label(7, 102, ACCENT, format_args!("GPU PASSES N/A"));
        }
        &self.draw
    }
}

fn chart(panel: &mut Panel<'_>, history: &PerformanceHistory) {
    let samples = || history.samples().rev().take(180);
    let max = samples().fold(16.67_f64, |m, s| {
        m.max(s.cpu_milliseconds())
            .max(s.gpu_milliseconds().unwrap_or_default())
    });
    let y = |ms: f64| 60. - (ms / max) as f32 * 27.;
    panel.rect(7, 60, 180, 1, Vector3::new(0.16, 0.23, 0.3));
    let mut previous = None;
    for (index, s) in samples().enumerate() {
        let x = 187. - index as f32;
        let cpu = y(s.cpu_milliseconds());
        let gpu = s.gpu_milliseconds().map(y);
        if let Some((last_cpu, last_gpu)) = previous {
            panel.line([x, cpu], [x + 1., last_cpu], CPU);
            if let (Some(a), Some(b)) = (gpu, last_gpu) {
                panel.line([x, a], [x + 1., b], GPU);
            }
        }
        previous = Some((cpu, gpu));
    }
}

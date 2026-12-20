use std::time::{Duration, Instant};

use engine::{RenderSortMode, Scene};

#[derive(Debug)]
pub struct RenderBenchmark {
    interval: Duration,
    started_at: Instant,
    frames: u64,
    render_time: Duration,
    minimum: Duration,
    maximum: Duration,
}

impl Default for RenderBenchmark {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(1),
            started_at: Instant::now(),
            frames: 0,
            render_time: Duration::ZERO,
            minimum: Duration::MAX,
            maximum: Duration::ZERO,
        }
    }
}

impl RenderBenchmark {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.started_at = Instant::now();
        self.frames = 0;
        self.render_time = Duration::ZERO;
        self.minimum = Duration::MAX;
        self.maximum = Duration::ZERO;
    }

    pub fn record(&mut self, scene: &Scene, render_time: Duration) {
        self.frames += 1;
        self.render_time += render_time;
        self.minimum = self.minimum.min(render_time);
        self.maximum = self.maximum.max(render_time);

        let elapsed = self.started_at.elapsed();

        if elapsed < self.interval {
            return;
        }

        let fps = self.frames as f64 / elapsed.as_secs_f64();

        let average_ms = self.render_time.as_secs_f64() * 1000.0 / self.frames as f64;

        let minimum_ms = self.minimum.as_secs_f64() * 1000.0;

        let maximum_ms = self.maximum.as_secs_f64() * 1000.0;

        let culling = scene.culling_stats();
        let queue = scene.render_queue_stats();

        println!();
        println!("========== IRON ENGINE BENCHMARK ==========");
        println!(
            "Frustum Culling       : {}",
            scene.frustum_culling_enabled(),
        );
        println!(
            "Automatic Instancing  : {}",
            scene.automatic_instancing_enabled(),
        );
        println!("Sort Mode             : {:?}", scene.render_sort_mode(),);
        println!("-------------------------------------------");
        println!("FPS                   : {:.1}", fps);
        println!("CPU Render Average    : {:.3} ms", average_ms);
        println!("CPU Render Minimum    : {:.3} ms", minimum_ms);
        println!("CPU Render Maximum    : {:.3} ms", maximum_ms);
        println!("-------------------------------------------");
        println!("Tested Models         : {}", culling.tested_models,);
        println!("Visible Models        : {}", culling.rendered_models,);
        println!(
            "Culled Models         : {} ({:.2}%)",
            culling.culled_models,
            culling.culling_percentage(),
        );
        println!("-------------------------------------------");
        println!("Submitted Commands    : {}", queue.submitted_commands,);
        println!("Batches               : {}", queue.batches,);
        println!("Shader Groups         : {}", queue.shader_groups,);
        println!("Material Applications : {}", queue.material_applications,);
        println!("Classic Draw Calls    : {}", queue.classic_draw_calls,);
        println!("Instanced Draw Calls  : {}", queue.instanced_draw_calls,);
        println!("Total Draw Calls      : {}", queue.draw_calls(),);
        println!("Rendered Instances    : {}", queue.rendered_instances,);
        println!(
            "Draw Calls Saved      : {} ({:.2}%)",
            queue.saved_draw_calls(),
            queue.draw_call_reduction_percentage(),
        );
        println!(
            "Average Instances     : {:.1}",
            queue.average_instances_per_draw(),
        );
        println!("===========================================");

        self.reset();
    }

    pub fn next_sort_mode(mode: RenderSortMode) -> RenderSortMode {
        match mode {
            RenderSortMode::SubmissionOrder => RenderSortMode::FrontToBack,

            RenderSortMode::FrontToBack => RenderSortMode::BackToFront,

            RenderSortMode::BackToFront => RenderSortMode::StateOptimized,

            RenderSortMode::StateOptimized => RenderSortMode::SubmissionOrder,
        }
    }
}

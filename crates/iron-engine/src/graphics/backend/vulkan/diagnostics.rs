use super::{GraphicsBackend, RendererBackend, VulkanBackend};
use crate::backend::{DiagnosticArea::*, DiagnosticLevel::*, RuntimeDiagnostics};

impl VulkanBackend {
    pub(super) fn add_diagnostics(&self, report: &mut RuntimeDiagnostics) {
        let device = &self.device;
        report.record(
            Backend,
            Info,
            format!("Recovery state={:?}", self.recovery_state()),
        );
        report.record(
            Configuration,
            Info,
            format!(
                "Vulkan instance extensions={:?} device extensions={:?}",
                device.surface.enabled_extensions, device.enabled_extensions
            ),
        );
        if self.failure.is_none() {
            match self.capabilities() {
                Ok(caps) => {
                    report.record(
                        Configuration,
                        Info,
                        format!(
                            "Scene targets at {:?}: HDR={} geometry={} history={}",
                            caps.extent,
                            caps.targets.hdr,
                            caps.targets.geometry,
                            caps.targets.history
                        ),
                    );
                    report.record(Configuration,Info,format!("Storage limit={} B texture limit={} compute groups={:?} tessellation limit={:?}",caps.max_storage_bytes,caps.max_texture_size,caps.max_compute_groups,caps.max_tessellation_level));
                }
                Err(error) => report.record(Backend, Error, error.to_string()),
            }
        }
        report.record(
            Configuration,
            Info,
            format!(
                "Window system={:?} portability subset={} pixel readback={}",
                self.window_system(),
                device.portability_subset,
                self.chain.capture
            ),
        );
        report.record(
            Configuration,
            Info,
            format!(
                "Device={} queue family={} validation={} timestamp bits={} BC={} tessellation={}",
                self.device_name(),
                device.family,
                self.validation_enabled(),
                device.timestamp_bits,
                device.bc,
                device.tessellation
            ),
        );
        report.record(
            Configuration,
            Info,
            format!(
                "Swapchain={}x{} {:?} vsync={} rebuild requested={} async uploads={}",
                self.chain.size.width,
                self.chain.size.height,
                self.chain.format,
                self.vsync,
                self.rebuild,
                self.asynchronous_uploads
            ),
        );
        if let Some(error) = &self.failure {
            report.record(
                Backend,
                Error,
                format!("Backend requires recreation: {error}"),
            );
        }
        if self.debug_groups > 0 {
            report.record(
                Backend,
                Info,
                format!("Open debug groups={}", self.debug_groups),
            );
        }
        report.record(
            Synchronization,
            Info,
            format!(
                "Frame outstanding={} storage transfer outstanding={} upload outstanding={}",
                self.metrics.pending.is_some(),
                self.metrics.transfer_pending,
                self.upload.is_some()
            ),
        );
        if self
            .metrics
            .pending
            .as_ref()
            .is_some_and(|s| s.frame.frame_index != self.stats.submissions)
        {
            report.record(
                Synchronization,
                Error,
                "Pending frame does not match the latest submission",
            );
        }
        if self.metrics.pending.is_none() && report.submissions.pending_submissions() > 0 {
            report.record(
                Synchronization,
                Warning,
                "Outstanding submission without a pending frame",
            );
        }
        report.check_budget(self.budget);
        let reload = &self.cache.reload;
        report.record(
            Shaders,
            Info,
            format!(
                "Cache hits={} reloads={} failures={} last slot={:?}",
                self.cache.hits, reload.successes, reload.failures, reload.slot
            ),
        );
        if let Some(error) = &reload.last_error {
            report.record(Shaders, Warning, format!("Last reload failed: {error}"));
        }
        if let Some(error) = &self.cache.last_compile_error
            && reload.last_error.as_ref() != Some(error)
        {
            report.record(
                Shaders,
                Info,
                format!("Historical pipeline failure: {error}"),
            );
        }
        let Some(p) = &self.program else {
            report.record(Backend, Info, "No active frame program");
            return;
        };
        let compiled = p.plan.compiled();
        report.record(
            Backend,
            Info,
            format!(
                "Program={} passes={} saved programs={}",
                p.generation,
                compiled.pass_count(),
                self.saved.len()
            ),
        );
        report.record(
            Shaders,
            Info,
            format!(
                "Active pipeline shaders={}",
                p.pipeline_entry.pipelines.shaders.len()
            ),
        );
        let barriers: usize = (0..compiled.pass_count())
            .filter_map(|i| compiled.pass_barriers(i))
            .map(<[_]>::len)
            .sum();
        report.record(
            Synchronization,
            Info,
            format!("Planned resource barriers={barriers}"),
        );
        match p.plan.visualization() {
            Ok(view) => {
                let size = [self.chain.size.width, self.chain.size.height];
                for item in view.inspect_resources(size) {
                    if let Some(warning) = item.warning {
                        report.record(
                            Resources,
                            Warning,
                            format!("{}: {warning:?}", item.resource.name()),
                        );
                    }
                    if item.estimated_bytes.is_none() {
                        report.record(
                            Resources,
                            Warning,
                            format!("Unknown logical size for {}", item.resource.name()),
                        );
                    }
                }
            }
            Err(error) => report.record(Resources, Error, error.to_string()),
        }
    }
}

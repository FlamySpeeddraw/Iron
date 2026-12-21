use crate::ResourceLeakReport;

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn resource_leak_report(&self) -> ResourceLeakReport {
        self.renderer.resource_leak_report()
    }
}

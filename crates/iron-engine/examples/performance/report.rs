use super::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
pub struct Timing {
    pub p50: u64,
    pub p95: u64,
}

impl Timing {
    pub fn from_samples(samples: &mut [u64]) -> Self {
        samples.sort_unstable();
        let rank = |percent: usize| samples[(samples.len() * percent).div_ceil(100) - 1];
        Self {
            p50: rank(50),
            p95: rank(95),
        }
    }
    fn valid(self) -> bool {
        self.p50 > 0 && self.p95 >= self.p50
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Metrics {
    pub name: String,
    pub triangles: u64,
    pub cpu_update_ns: Timing,
    pub gpu_ns: Timing,
    pub estimated_gpu_bytes: u64,
    pub live: usize,
    pub unmeasured: usize,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Report {
    pub workload: u32,
    pub platform: String,
    pub device: String,
    pub validation: bool,
    pub debug: bool,
    pub size: [u32; 2],
    pub warmup: usize,
    pub samples: usize,
    pub scenes: [Metrics; 2],
}

impl Report {
    pub fn validate(&self) -> Result<()> {
        for m in &self.scenes {
            if !m.cpu_update_ns.valid()
                || !m.gpu_ns.valid()
                || m.estimated_gpu_bytes == 0
                || m.live == 0
                || m.triangles == 0
            {
                return Err(format!("Incomplete measurements for {}", m.name).into());
            }
        }
        Ok(())
    }

    pub fn check(&self, reference: &Self) -> Result<()> {
        self.validate()?;
        reference.validate()?;
        if self.workload != reference.workload
            || self.platform != reference.platform
            || self.device != reference.device
            || self.validation != reference.validation
            || self.debug != reference.debug
            || self.size != reference.size
            || self.warmup != reference.warmup
            || self.samples != reference.samples
        {
            return Err("Incompatible benchmark configuration".into());
        }
        let mut errors = Vec::new();
        for (m, r) in self.scenes.iter().zip(&reference.scenes) {
            if m.name != r.name || m.triangles != r.triangles || m.unmeasured != r.unmeasured {
                return Err(
                    format!("Incompatible workload or memory coverage for {}", m.name).into(),
                );
            }
            let mut compare = |label: &str, value: u64, base: u64, percent: u64, floor: u64| {
                let limit = base.saturating_add((base.saturating_mul(percent) / 100).max(floor));
                if value > limit {
                    errors.push(format!(
                        "{} {label} {value} exceeds {limit} (reference {base})",
                        m.name
                    ))
                }
            };
            for (name, current, old, floor) in [
                ("CPU update", m.cpu_update_ns, r.cpu_update_ns, 5000),
                ("GPU", m.gpu_ns, r.gpu_ns, 20000),
            ] {
                compare(&format!("{name} p50 ns"), current.p50, old.p50, 15, floor);
                compare(
                    &format!("{name} p95 ns"),
                    current.p95,
                    old.p95,
                    30,
                    floor * 2,
                );
            }
            compare(
                "estimated GPU bytes",
                m.estimated_gpu_bytes,
                r.estimated_gpu_bytes,
                5,
                65536,
            );
            compare("live resources", m.live as u64, r.live as u64, 0, 0);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join(", ").into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reference() -> Report {
        let timing = Timing {
            p50: 100_000,
            p95: 200_000,
        };
        Report {
            workload: 1,
            platform: "Windows".into(),
            device: "GPU".into(),
            validation: false,
            debug: false,
            size: super::super::SIZE,
            warmup: 40,
            samples: 180,
            scenes: ["Low", "Medium"].map(|name| Metrics {
                name: name.into(),
                triangles: 12,
                cpu_update_ns: timing,
                gpu_ns: timing,
                estimated_gpu_bytes: 1000000,
                live: 12,
                unmeasured: 1,
            }),
        }
    }

    #[test]
    fn nearest_rank() {
        let mut values: Vec<_> = (1..=20).rev().collect();
        let timing = Timing::from_samples(&mut values);
        assert_eq!((timing.p50, timing.p95), (10, 19));
    }
    #[test]
    fn time_limits() {
        let r = reference();
        let mut m = r.clone();
        m.scenes[0].cpu_update_ns.p50 = 115000;
        m.scenes[1].gpu_ns.p95 = 260000;
        m.check(&r).unwrap();
        m.scenes[0].cpu_update_ns.p50 += 1;
        m.scenes[1].gpu_ns.p95 += 1;
        let error = m.check(&r).unwrap_err().to_string();
        assert!(error.contains("CPU update p50") && error.contains("GPU p95"));
    }
    #[test]
    fn memory_limits() {
        let r = reference();
        let mut m = r.clone();
        m.scenes[0].estimated_gpu_bytes += 65536;
        m.check(&r).unwrap();
        m.scenes[0].estimated_gpu_bytes += 1;
        assert!(m.check(&r).is_err());
        let mut m = r.clone();
        m.scenes[1].live += 1;
        assert!(m.check(&r).is_err());
    }
    #[test]
    fn reject_incompatible_or_incomplete_data() {
        let r = reference();
        let mut m = r.clone();
        m.device.push('2');
        assert!(m.check(&r).is_err());
        let mut m = r.clone();
        m.scenes.swap(0, 1);
        assert!(m.check(&r).is_err());
        let mut m = r.clone();
        m.scenes[0].gpu_ns = Timing::default();
        assert!(r.check(&m).is_err());
        assert!(serde_json::from_str::<Report>("{}").is_err());
    }
}

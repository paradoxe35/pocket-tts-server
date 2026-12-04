//! What the machine can give: CPUs and memory as the process sees them (cgroup limits of
//! containers included), physical cores, and SIMD support, and the defaults derived from them.

use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Resources {
    /// CPUs this process may use: the affinity mask, capped by a cgroup CPU quota.
    pub cpus: f64,
    /// Whether a cgroup CPU quota (`docker --cpus`, Kubernetes limits) applies.
    pub cpu_quota: bool,
    pub logical_cpus: usize,
    /// Physical cores among the CPUs this process may use: hyper-threads of one core count once.
    pub physical_cores: usize,
    /// Memory this process may use, in MB: the cgroup limit or the host's available memory.
    pub memory_mb: u64,
    pub simd: &'static str,
}

impl Resources {
    pub fn detect() -> Self {
        let logical_cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
        let quota = cgroup_cpu_quota(Path::new("/sys/fs/cgroup"));
        let cpus = quota.map_or(logical_cpus as f64, |q| q.min(logical_cpus as f64));
        let physical_cores = physical_cores(Path::new("/sys/devices/system/cpu"), &allowed_cpus())
            .unwrap_or(logical_cpus);
        let available =
            meminfo_available_mb(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default());
        let limit = cgroup_memory_limit_mb(Path::new("/sys/fs/cgroup"));
        let memory_mb = match (available, limit) {
            (Some(a), Some(l)) => a.min(l),
            (a, l) => a.or(l).unwrap_or(4096),
        };
        Self {
            cpus,
            cpu_quota: quota.is_some(),
            logical_cpus,
            physical_cores,
            memory_mb,
            simd: simd(),
        }
    }

    /// Physical cores available, which is what this workload scales with: two hyper-threads of
    /// a core share its vector units.
    pub fn cores(&self) -> f64 {
        self.cpus.min(self.physical_cores as f64).max(1.0)
    }
}

/// The CPU budget the server uses: every core on 1 or 2, one left for the host above that.
pub fn default_cpu_budget(cores: f64) -> usize {
    let cores = cores.floor().max(1.0) as usize;
    if cores <= 2 { cores } else { cores - 1 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub threads_per_request: usize,
    pub max_parallel: usize,
}

/// Memory a generation needs beyond the shared model weights, in MB, with headroom: its KV
/// cache, activations, and the decoder's buffers.
pub const MB_PER_GENERATION: u64 = 64;

/// The rule the measurements of `bench/sweep.sh` led to (README, Performance). A single
/// generation is fastest with about three quarters of the budget for its tensor pool, never more
/// than 4 threads (dispatch costs more than it saves past that). Total throughput stops rising at
/// about 0.6 parallel generations per core, where each one still runs at twice real time or more.
pub fn plan(budget: usize, free_memory_mb: u64) -> Plan {
    let budget = budget.max(1);
    let threads_per_request = (budget * 3).div_ceil(4).clamp(1, 4);
    let by_cpu = (budget * 3).div_ceil(5).max(1);
    let by_memory = (free_memory_mb / MB_PER_GENERATION).max(1) as usize;
    Plan {
        threads_per_request,
        max_parallel: by_cpu.min(by_memory).clamp(1, 64),
    }
}

fn cgroup_cpu_quota(root: &Path) -> Option<f64> {
    if let Ok(max) = std::fs::read_to_string(root.join("cpu.max")) {
        let mut parts = max.split_whitespace();
        let quota = parts.next()?;
        let period: f64 = parts.next()?.parse().ok()?;
        if quota == "max" {
            return None;
        }
        return Some(quota.parse::<f64>().ok()? / period);
    }
    let quota: f64 = std::fs::read_to_string(root.join("cpu/cpu.cfs_quota_us"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    let period: f64 = std::fs::read_to_string(root.join("cpu/cpu.cfs_period_us"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    (quota > 0.0).then(|| quota / period)
}

fn cgroup_memory_limit_mb(root: &Path) -> Option<u64> {
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let (limit, usage) = match read("memory.max") {
        Some(max) => (max, read("memory.current")),
        None => (
            read("memory/memory.limit_in_bytes")?,
            read("memory/memory.usage_in_bytes"),
        ),
    };
    let limit: u64 = limit.trim().parse().ok()?;
    if limit >= (1 << 60) {
        return None;
    }
    let usage: u64 = usage.and_then(|u| u.trim().parse().ok()).unwrap_or(0);
    Some(limit.saturating_sub(usage) / 1_048_576)
}

pub fn meminfo_available_mb(meminfo: &str) -> Option<u64> {
    meminfo
        .lines()
        .find(|l| l.starts_with("MemAvailable:"))?
        .split_whitespace()
        .nth(1)?
        .parse::<u64>()
        .ok()
        .map(|kb| kb / 1024)
}

/// Memory available right now, in MB, for the memory guard.
pub fn available_memory_mb() -> Option<u64> {
    let host = meminfo_available_mb(&std::fs::read_to_string("/proc/meminfo").ok()?);
    match (host, cgroup_memory_limit_mb(Path::new("/sys/fs/cgroup"))) {
        (Some(h), Some(l)) => Some(h.min(l)),
        (h, l) => h.or(l),
    }
}

/// The CPUs of this process's affinity mask, from `/proc/self/status`.
fn allowed_cpus() -> Vec<usize> {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find_map(|l| l.strip_prefix("Cpus_allowed_list:"))
        .map(parse_cpu_list)
        .unwrap_or_default()
}

pub fn parse_cpu_list(list: &str) -> Vec<usize> {
    let mut cpus = Vec::new();
    for part in list.trim().split(',').filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                if let (Ok(a), Ok(b)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                    cpus.extend(a..=b);
                }
            }
            None => cpus.extend(part.trim().parse::<usize>().ok()),
        }
    }
    cpus
}

fn physical_cores(sysfs: &Path, cpus: &[usize]) -> Option<usize> {
    let mut cores = std::collections::HashSet::new();
    for cpu in cpus {
        let topology = sysfs.join(format!("cpu{cpu}/topology"));
        let package = std::fs::read_to_string(topology.join("physical_package_id")).ok()?;
        let core = std::fs::read_to_string(topology.join("core_id")).ok()?;
        cores.insert((package.trim().to_string(), core.trim().to_string()));
    }
    (!cores.is_empty()).then_some(cores.len())
}

fn simd() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f") {
            return "avx512";
        }
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma")
        {
            return "avx2";
        }
        "sse4.2 (no avx2: slower)"
    }
    #[cfg(target_arch = "aarch64")]
    {
        "neon"
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        "none"
    }
}

/// Restricts the process to `count` of its CPUs, one per physical core first, so that it can
/// never use more than its budget. Called before any thread exists, which then inherit it.
pub fn pin_to_cpus(count: usize) -> Option<Vec<usize>> {
    let allowed = allowed_cpus();
    if count == 0 || count >= allowed.len() {
        return None;
    }
    let sysfs = Path::new("/sys/devices/system/cpu");
    let mut seen = std::collections::HashSet::new();
    let mut first: Vec<usize> = Vec::new();
    let mut siblings: Vec<usize> = Vec::new();
    for &cpu in &allowed {
        let topology = sysfs.join(format!("cpu{cpu}/topology"));
        let core = (
            std::fs::read_to_string(topology.join("physical_package_id")).unwrap_or_default(),
            std::fs::read_to_string(topology.join("core_id")).unwrap_or_else(|_| cpu.to_string()),
        );
        if seen.insert(core) {
            first.push(cpu)
        } else {
            siblings.push(cpu)
        }
    }
    let chosen: Vec<usize> = first.into_iter().chain(siblings).take(count).collect();
    #[cfg(target_os = "linux")]
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        for &cpu in &chosen {
            libc::CPU_SET(cpu, &mut set);
        }
        if libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set) != 0 {
            return None;
        }
    }
    Some(chosen)
}

/// Lowers the priority of the calling thread, so that generation yields to the rest of the host.
pub fn lower_thread_priority(nice: i32) {
    if nice <= 0 {
        return;
    }
    #[cfg(target_os = "linux")]
    unsafe {
        let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, tid, nice);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cgroup_v2_quotas_and_limits_are_read() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("cpu.max"), "250000 100000\n").unwrap();
        std::fs::write(dir.path().join("memory.max"), "2147483648\n").unwrap();
        std::fs::write(dir.path().join("memory.current"), "1073741824\n").unwrap();
        assert_eq!(cgroup_cpu_quota(dir.path()), Some(2.5));
        assert_eq!(cgroup_memory_limit_mb(dir.path()), Some(1024));
        std::fs::write(dir.path().join("cpu.max"), "max 100000\n").unwrap();
        std::fs::write(dir.path().join("memory.max"), "max\n").unwrap();
        assert_eq!(cgroup_cpu_quota(dir.path()), None);
        assert_eq!(cgroup_memory_limit_mb(dir.path()), None);
    }

    #[test]
    fn cgroup_v1_quotas_are_read() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("cpu")).unwrap();
        std::fs::write(dir.path().join("cpu/cpu.cfs_quota_us"), "-1").unwrap();
        std::fs::write(dir.path().join("cpu/cpu.cfs_period_us"), "100000").unwrap();
        assert_eq!(cgroup_cpu_quota(dir.path()), None);
        std::fs::write(dir.path().join("cpu/cpu.cfs_quota_us"), "400000").unwrap();
        assert_eq!(cgroup_cpu_quota(dir.path()), Some(4.0));
    }

    #[test]
    fn hyper_threads_count_once() {
        let dir = tempfile::tempdir().unwrap();
        for (cpu, core) in [(0, 0), (1, 1), (2, 0), (3, 1), (4, 2)] {
            let t = dir.path().join(format!("cpu{cpu}/topology"));
            std::fs::create_dir_all(&t).unwrap();
            std::fs::write(t.join("physical_package_id"), "0\n").unwrap();
            std::fs::write(t.join("core_id"), format!("{core}\n")).unwrap();
        }
        assert_eq!(physical_cores(dir.path(), &[0, 1, 2, 3]), Some(2));
        assert_eq!(physical_cores(dir.path(), &[0, 1, 2, 3, 4]), Some(3));
        assert_eq!(physical_cores(dir.path(), &[9]), None);
        assert_eq!(parse_cpu_list("0-3,5,8-9\n"), vec![0, 1, 2, 3, 5, 8, 9]);
        let r = Resources {
            cpus: 16.0,
            cpu_quota: false,
            logical_cpus: 16,
            physical_cores: 8,
            memory_mb: 8000,
            simd: "avx2",
        };
        assert_eq!(r.cores(), 8.0);
        let limited = Resources { cpus: 4.0, ..r };
        assert_eq!(limited.cores(), 4.0);
    }

    #[test]
    fn meminfo_is_parsed() {
        assert_eq!(
            meminfo_available_mb("MemTotal: 100 kB\nMemAvailable:    2048000 kB\n"),
            Some(2000)
        );
    }

    #[test]
    fn the_budget_leaves_a_core_free_above_two() {
        assert_eq!(default_cpu_budget(1.0), 1);
        assert_eq!(default_cpu_budget(2.0), 2);
        assert_eq!(default_cpu_budget(2.5), 2);
        assert_eq!(default_cpu_budget(4.0), 3);
        assert_eq!(default_cpu_budget(25.0), 24);
    }

    #[test]
    fn plans_follow_the_measured_rule() {
        assert_eq!(
            plan(1, 8000),
            Plan {
                threads_per_request: 1,
                max_parallel: 1
            }
        );
        assert_eq!(
            plan(2, 8000),
            Plan {
                threads_per_request: 2,
                max_parallel: 2
            }
        );
        assert_eq!(
            plan(3, 8000),
            Plan {
                threads_per_request: 3,
                max_parallel: 2
            }
        );
        assert_eq!(
            plan(7, 8000),
            Plan {
                threads_per_request: 4,
                max_parallel: 5
            }
        );
        assert_eq!(
            plan(15, 8000),
            Plan {
                threads_per_request: 4,
                max_parallel: 9
            }
        );
        assert_eq!(plan(24, 100).max_parallel, 1);
        for budget in 1..128 {
            let p = plan(budget, 100_000);
            assert!(
                p.max_parallel <= budget && p.threads_per_request <= budget.min(4),
                "{budget}: {p:?}"
            );
        }
    }
}

//! Per-collection context and shared, typed caches.
//!
//! A [`Context`] is created for every report. Collectors use it to read files
//! below an optional fixture root and to share expensive work (PCI inventory,
//! hardware ID databases, disk usage, ...) without global mutable state.

use std::any::Any;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use crate::inspect::Targets;
use crate::privacy::Privacy;
use crate::sections::Level;
use crate::time;
use crate::util;

/// Collection parameters and shared state.
pub struct Context {
    pub level: Level,
    pub privacy: Privacy,
    /// Milliseconds to sample `/proc/stat` for CPU utilisation. Zero disables
    /// sampling.
    pub cpu_sample_ms: u64,
    /// Maximum number of inventory devices returned by a collector.
    pub device_limit: usize,
    /// Selected processes/windows for the application inspector.
    pub targets: Targets,
    /// Focused monitor mode (process tree + hardware summary).
    pub monitor: bool,
    /// Fixed timestamp for reproducible reports.
    pub now: SystemTime,
    root: PathBuf,
    cache: Mutex<HashMap<&'static str, Arc<dyn Any + Send + Sync>>>,
}

impl Context {
    pub fn new(level: Level, privacy: Privacy, cpu_sample_ms: u64, device_limit: usize) -> Self {
        Self {
            level,
            privacy,
            cpu_sample_ms,
            device_limit,
            targets: Targets::default(),
            monitor: false,
            now: SystemTime::now(),
            root: PathBuf::from("/"),
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Attach process/window target filters.
    pub fn with_targets(mut self, targets: Targets) -> Self {
        self.targets = targets;
        self
    }

    /// Collect from a fixture root instead of `/`. Used by tests.
    pub fn with_monitor(mut self, monitor: bool) -> Self {
        self.monitor = monitor;
        self
    }

    pub fn with_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.root = root.into();
        self
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve an absolute `/proc` or `/sys` path against the context root.
    pub fn path(&self, absolute: &str) -> PathBuf {
        if self.root.as_os_str().is_empty() || self.root == Path::new("/") {
            PathBuf::from(absolute)
        } else {
            let relative = absolute.trim_start_matches(['/', '\\']);
            self.root.join(relative)
        }
    }

    /// Read a trimmed text file below the context root.
    pub fn read(&self, absolute: &str) -> Option<String> {
        util::read_trimmed(self.path(absolute))
    }

    /// Read a `u64` file below the context root.
    pub fn read_u64(&self, absolute: &str) -> Option<u64> {
        util::read_u64(self.path(absolute))
    }

    /// Read an `i64` file below the context root.
    pub fn read_i64(&self, absolute: &str) -> Option<i64> {
        util::read_i64(self.path(absolute))
    }

    /// Read a hex `u32` file below the context root.
    pub fn read_hex_u32(&self, absolute: &str) -> Option<u32> {
        util::read_hex_u32(self.path(absolute))
    }

    /// Read a decimal `f64` file below the context root.
    pub fn read_f64(&self, absolute: &str) -> Option<f64> {
        util::read_f64(self.path(absolute))
    }

    /// Get or compute a value shared by collectors within this report.
    ///
    /// Keys are namespaced by the caller (for example `"linux.pci"`). Values
    /// must be `Send + Sync + 'static`; the most common use is
    /// `Arc<Vec<T>>`.
    pub fn cached<T, F>(&self, key: &'static str, init: F) -> Arc<T>
    where
        T: Any + Send + Sync,
        F: FnOnce() -> T,
    {
        let guard = self
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(value) = guard.get(key) {
            if let Ok(typed) = value.clone().downcast::<T>() {
                return typed;
            }
        }
        drop(guard);

        let value = Arc::new(init());

        let mut guard = self
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(existing) = guard
            .get(key)
            .and_then(|value| value.clone().downcast::<T>().ok())
        {
            return existing;
        }
        guard.insert(key, value.clone());
        value
    }

    /// The report timestamp in UTC ISO-8601 format.
    pub fn generated_at(&self) -> String {
        time::iso8601(self.now)
    }

    /// Milliseconds to sleep when sampling CPU counters.
    pub fn cpu_sample(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.cpu_sample_ms.min(2_000))
    }
}

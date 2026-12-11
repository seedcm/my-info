//! Linux, Android and OpenHarmony collectors.
//!
//! The implementation reads `/proc` and `/sys` directly. It never invokes a
//! shell, never requires root and degrades gracefully when a file is not
//! available (for example inside an Android application sandbox).

use super::Collector;

mod app;
mod battery;
mod cpu;
mod device;
mod display;
mod driver;
mod gpu;
mod health;
mod inventory;
mod memory;
mod network;
mod problem;
mod sensor;
mod storage;
mod system;

pub fn collectors() -> Vec<Box<dyn Collector>> {
    vec![
        Box::new(system::SystemCollector),
        Box::new(cpu::CpuCollector),
        Box::new(memory::MemoryCollector),
        Box::new(gpu::GpuCollector),
        Box::new(storage::StorageCollector),
        Box::new(network::NetworkCollector),
        Box::new(display::DisplayCollector),
        Box::new(sensor::SensorCollector),
        Box::new(battery::BatteryCollector),
        Box::new(app::AppCollector),
        Box::new(device::DeviceCollector),
        Box::new(driver::DriverCollector),
        Box::new(problem::ProblemCollector),
        Box::new(health::HealthCollector),
    ]
}

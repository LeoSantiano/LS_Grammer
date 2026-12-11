//! Writiq's optional on-device language model.
//!
//! - [`catalog`]: the models Writiq offers, with licences and sources.
//! - [`download`]: resumable downloads verified against published SHA-256 fingerprints.
//! - [`store`]: installed models on this device.
//! - [`runtime`]: text generation with llama.cpp (feature `llama`).
//!
//! Nothing here runs unless the writer chooses to download a model. Writing checks never
//! depend on it.

pub mod catalog;
pub mod download;
#[cfg(feature = "llama")]
pub mod runtime;
pub mod store;

pub use catalog::ModelEntry;

/// Total physical memory in gigabytes, when the platform reports it.
pub fn total_ram_gb() -> Option<f64> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let info = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb: f64 = info.lines().find(|l| l.starts_with("MemTotal:"))?.split_whitespace().nth(1)?.parse().ok()?;
        return Some(kb / 1024.0 / 1024.0);
    }
    #[cfg(windows)]
    {
        #[repr(C)]
        struct MemoryStatusEx {
            length: u32,
            memory_load: u32,
            total_phys: u64,
            avail_phys: u64,
            total_page_file: u64,
            avail_page_file: u64,
            total_virtual: u64,
            avail_virtual: u64,
            avail_extended_virtual: u64,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GlobalMemoryStatusEx(buf: *mut MemoryStatusEx) -> i32;
        }
        let mut m = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            memory_load: 0,
            total_phys: 0,
            avail_phys: 0,
            total_page_file: 0,
            avail_page_file: 0,
            total_virtual: 0,
            avail_virtual: 0,
            avail_extended_virtual: 0,
        };
        // SAFETY: `m` is a correctly sized MEMORYSTATUSEX with `dwLength` set, as the API requires.
        let ok = unsafe { GlobalMemoryStatusEx(&mut m) };
        return (ok != 0).then(|| m.total_phys as f64 / 1024.0 / 1024.0 / 1024.0);
    }
    #[allow(unreachable_code)]
    None
}

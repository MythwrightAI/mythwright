//! This device measured as the daemon runs: how loaded it is and how much
//! memory and room on disk is free (`device.*`), and said as
//! `device.sample`. It came out of the daemon (`api`), which starts it
//! for the life of the node, when that crate was at its ceiling.

use std::path::PathBuf;
use std::time::Duration;

use journal::Journal;
use kernel::Source;

/// How often this device's own load and memory are sampled.
pub const SAMPLE_EVERY: Duration = Duration::from_secs(30);

/// Measures this device: how loaded it is and how much memory is free.
/// Without this, "is the hub struggling?" is a guess.
pub async fn sample(journal: Journal, data: PathBuf) {
    let clock = journal.clock().clone();
    loop {
        let path = data.clone();
        if let Ok(Ok(found)) = tokio::task::spawn_blocking(move || crate::resources(&path)).await {
            let device = journal.device().to_string();
            let labels = [("device", device.as_str())];
            // Quietly: the device is sampled whether or not anything is
            // happening, and a factory at rest is not written to for it.
            journal.measure_quietly("device.free_mem_mb", &labels, found.free_mem_mb as f64, true);
            if let Some(load) = found.load1 {
                journal.measure_quietly(
                    "device.load_per_cpu",
                    &labels,
                    load / found.cpus.max(1) as f64,
                    true,
                );
            }
            if let Some(disk) = found.free_disk_mb {
                journal.measure_quietly("device.free_disk_mb", &labels, disk as f64, true);
            }
            let data = serde_json::to_value(&found).unwrap_or_default();
            journal.emit_ephemeral("device.sample", Source::actor("system"), data);
        }
        clock.sleep(SAMPLE_EVERY).await;
    }
}

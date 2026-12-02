//! What has a file of a test's folder open, for a failure to say: kept apart from `main.rs`, which is at the ceiling of a file.

/// What has a file of `dir` open, for a failure to say: this process,
/// and each process it started that is alive, with the files of the
/// folder each has open. A program started as its holder went away holds
/// what it inherited for as long as it lives.
pub fn holding(dir: &std::path::Path) -> String {
    let opens = |pid: u32| -> Vec<String> {
        let fds = std::fs::read_dir(format!("/proc/{pid}/fd")).into_iter().flatten().flatten();
        let mut open: Vec<String> = fds
            .filter_map(|fd| std::fs::read_link(fd.path()).ok())
            .filter_map(|file| file.strip_prefix(dir).ok().map(|within| within.display().to_string()))
            .collect();
        open.sort();
        open
    };
    // Every process there is, with what started it and what it is.
    let mut all: Vec<(u32, u32, String)> = Vec::new();
    for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|name| name.parse::<u32>().ok()) else {
            continue;
        };
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let parent = stat.rsplit_once(')').and_then(|(_, rest)| rest.split_whitespace().nth(1)?.parse().ok());
        let is = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        let is = String::from_utf8_lossy(&is).replace('\0', " ");
        all.push((pid, parent.unwrap_or(0), is.chars().take(160).collect()));
    }
    let me = std::process::id();
    let mut mine = vec![me];
    while let Some((pid, ..)) =
        all.iter().find(|(pid, parent, _)| mine.contains(parent) && !mine.contains(pid))
    {
        mine.push(*pid);
    }
    let mut said = vec![format!("this process ({me}) has open of {}: {:?}", dir.display(), opens(me))];
    for (pid, parent, is) in all.iter().filter(|(pid, ..)| *pid != me && mine.contains(pid)) {
        said.push(format!(
            "alive, started by {parent}: {pid} `{}`, which has open of it: {:?}",
            is.trim(),
            opens(*pid)
        ));
    }
    said.join("\n")
}

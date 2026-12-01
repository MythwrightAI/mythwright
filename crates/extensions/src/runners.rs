//! What a package says of running a page's blocks of code: a runner for
//! each language, one line of its manifest, the limits every run is held
//! to, and how a GPU is reached for a runner that needs one.
//!
//! ```yaml
//! runners:
//!   c: { languages: [c], file: main.c, build: [cc, -O2, -o, main, main.c], run: [./main] }
//! limits: { seconds: 10, build: 60, memory: 2048, output: 65536, files: 256 }
//! gpu: { devices: [/dev/gpu0], named: [[gpu-info, --name]] }
//! ```
//!
//! The words are the package's: which toolchain a language is run with is
//! said here and nowhere in the application, which only starts what a line
//! says behind a wall (`ran`). A language whose tool is not on the machine
//! has no Run, and a line may say in its own words why (`missing`).
//!
//! Plain values with their checks; nothing here starts anything.

use std::collections::BTreeSet;
use std::path::{Component, Path};

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::extension::Check;

/// How long a block may run, unless the manifest says otherwise, in seconds.
pub const SECONDS: u64 = 10;
/// How long building one may take, in seconds.
pub const BUILD: u64 = 60;
/// How much memory a block's program may write to, in megabytes. A
/// compiler that links with many threads needs more than a gigabyte.
pub const MEMORY: u64 = 2048;
/// How much of what it prints, and of its errors, is kept, in bytes each.
pub const OUTPUT: u64 = 64 * 1024;
/// How large a file it writes may grow, in megabytes.
pub const FILES: u64 = 256;

/// The least and the most each limit may be said to be: a limit that is
/// no limit, or one nothing could run within, is refused.
pub const BOUNDS: &[(&str, u64, u64)] = &[
    ("seconds", 1, 600),
    ("build", 1, 1800),
    ("memory", 64, 65536),
    ("output", 1024, 1024 * 1024),
    ("files", 1, 4096),
];

/// What every run is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Limits {
    /// How long the block's program may run, in seconds.
    pub seconds: u64,
    /// How long building it may take, in seconds.
    pub build: u64,
    /// How much memory it may write to, in megabytes.
    pub memory: u64,
    /// How much of what it prints is kept, in bytes, of each of its output and its errors.
    pub output: u64,
    /// How large a file it writes may grow, in megabytes.
    pub files: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { seconds: SECONDS, build: BUILD, memory: MEMORY, output: OUTPUT, files: FILES }
    }
}

/// One language's runner: one line of the manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Runner {
    /// What the line is called.
    pub name: String,
    /// The languages a block may be written in for it to run, as a block
    /// names its language, in small letters.
    pub languages: Vec<String>,
    /// What the block is written to in the folder it is run in.
    pub file: String,
    /// What builds it there first, where it is built.
    pub build: Vec<String>,
    /// What runs it.
    pub run: Vec<String>,
    /// Whether it needs the GPU.
    pub gpu: bool,
    /// Folders its tool needs beside it, written from the folder the tool
    /// was found in (`../../.toolchains`): shown, to read, behind the wall.
    pub beside: Vec<String>,
    /// Variables its tool is told, each naming one of `beside` (written as
    /// it is there), handed as the whole path it comes to: a toolchain
    /// that finds its folders by a variable, not by where it is.
    pub env: Vec<(String, String)>,
    /// How long it may run, where it needs another limit than the rest.
    pub seconds: Option<u64>,
    /// How much memory it may write to, where it needs another.
    pub memory: Option<u64>,
    /// What is said where its tool is not on the machine, in place of the usual sentence.
    pub missing: Option<String>,
}

impl Runner {
    /// The program that must be on the machine for it to run: what builds
    /// it, or where nothing does, what runs it.
    pub fn tool(&self) -> &str {
        self.build.first().or(self.run.first()).map_or("", String::as_str)
    }

    /// The limits a run of it is held to.
    pub fn limits(&self, all: &Limits) -> Limits {
        Limits {
            seconds: self.seconds.unwrap_or(all.seconds),
            memory: self.memory.unwrap_or(all.memory),
            ..*all
        }
    }

    /// Why it cannot run here, where its tool was not found.
    pub fn missing_said(&self) -> String {
        self.missing.clone().unwrap_or_else(|| {
            format!(
                "`{}`, which runs a block in {}, is not on this machine (it was looked for along the daemon's \
                 path), so a block in {} has no Run here.",
                self.tool(),
                self.languages.first().map_or("it", String::as_str),
                self.languages.first().map_or("it", String::as_str),
            )
        })
    }
}

/// How a runner that needs the GPU reaches one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Gpu {
    /// The devices that are the GPU, given whole behind the wall: a path,
    /// or a path ending in `*` for every device of the folder whose name
    /// begins so. Those that are not there are left out.
    pub devices: Vec<String>,
    /// Folders its libraries are in, to read, where the system's are not shown already.
    pub reads: Vec<String>,
    /// Ways to ask which GPU it is, each a program and its arguments,
    /// tried in turn: the first line of the first that answers names it.
    pub named: Vec<Vec<String>>,
}

/// What a package says of running blocks of code.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Runners {
    pub runners: Vec<Runner>,
    pub limits: Limits,
    pub gpu: Gpu,
}

impl Runners {
    /// The runner of a block written in `language`, as the block names it.
    pub fn of(&self, language: &str) -> Option<&Runner> {
        let language = language.trim().to_lowercase();
        self.runners.iter().find(|runner| runner.languages.contains(&language))
    }

    /// Reads `runners`, `limits` and `gpu` of a manifest; nothing where it says no `runners`.
    pub fn read(check: &mut Check, top: &Map<String, Value>) -> Option<Runners> {
        let said = top.get("runners").filter(|said| !said.is_null());
        let Some(said) = said else {
            for other in ["limits", "gpu"] {
                if top.get(other).is_some_and(|value| !value.is_null()) {
                    check.problem(other, "is said of `runners`, and there are none");
                }
            }
            return None;
        };
        let Some(lines) = said.as_object() else {
            check.problem("runners", "must be a mapping of a runner's name to its line");
            return None;
        };
        let mut runners = Vec::new();
        let mut taken = BTreeSet::new();
        for (name, line) in lines {
            let at = format!("runners.{name}");
            if let Some(runner) = read_line(check, &at, name, line) {
                for language in &runner.languages {
                    if !taken.insert(language.clone()) {
                        check.problem(&at, format!("runs `{language}`, which another runner runs already"));
                    }
                }
                runners.push(runner);
            }
        }
        if runners.is_empty() && lines.is_empty() {
            check.problem("runners", "is empty: say a runner, or leave it out");
        }
        let limits = read_limits(check, top.get("limits"));
        let gpu = read_gpu(check, top.get("gpu"));
        if gpu.devices.is_empty() && runners.iter().any(|runner| runner.gpu) {
            check.problem(
                "gpu.devices",
                "is needed: a runner needs the GPU, and nothing says which devices it is",
            );
        }
        Some(Runners { runners, limits, gpu })
    }

    /// As it is listed: each runner's line, the limits and the GPU's devices.
    pub fn listed(&self) -> Value {
        json!({ "runners": self.runners, "limits": self.limits })
    }
}

const LINE: &[&str] =
    &["languages", "file", "build", "run", "gpu", "beside", "env", "seconds", "memory", "missing"];

fn read_line(check: &mut Check, at: &str, name: &str, line: &Value) -> Option<Runner> {
    let map = check.fields(at, line, LINE)?;
    if name != crate::reading::expr::slug(name) {
        check.problem(at, "is named by small letters, digits and dashes");
    }
    let languages: Vec<String> = words(check, &format!("{at}.languages"), map.get("languages"))
        .into_iter()
        .map(|language| language.to_lowercase())
        .collect();
    if languages.is_empty() {
        check.problem(
            &format!("{at}.languages"),
            "is needed: the languages a block names for it to run, such as [c]",
        );
    }
    for language in &languages {
        if language.chars().any(|ch| ch.is_whitespace() || ch == '`') {
            check.problem(&format!("{at}.languages"), format!("has `{language}`, which no block can name"));
        }
    }
    let file = check.text(&format!("{at}.file"), map.get("file"), true);
    if !file.is_empty() && !plain_file(&file) {
        check.problem(&format!("{at}.file"), format!("`{file}` is not a file's name, such as main.c"));
    }
    let build = words(check, &format!("{at}.build"), map.get("build"));
    let run = words(check, &format!("{at}.run"), map.get("run"));
    if run.is_empty() {
        check.problem(&format!("{at}.run"), "is needed: what runs the block, such as [./main]");
    }
    let built = |word: &str| word.starts_with("./");
    if build.first().is_some_and(|tool| built(tool))
        || (build.is_empty() && run.first().is_some_and(|tool| built(tool)))
    {
        check.problem(at, "runs something built (`./`) that nothing builds: its tool is the first word of `build`, or of `run`");
    }
    let gpu = match map.get("gpu") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(gpu)) => *gpu,
        Some(_) => {
            check.problem(&format!("{at}.gpu"), "is true or false");
            false
        }
    };
    let beside = words(check, &format!("{at}.beside"), map.get("beside"));
    for folder in &beside {
        let fits = Path::new(folder)
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::ParentDir));
        if !fits {
            check.problem(
                &format!("{at}.beside"),
                format!("`{folder}` is not a folder written from where the tool is, such as ../lib"),
            );
        }
    }
    let mut env = Vec::new();
    match map.get("env") {
        None | Some(Value::Null) => {}
        Some(Value::Object(said)) => {
            for (name, folder) in said {
                let named = !name.is_empty()
                    && name.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_');
                match folder.as_str().filter(|folder| beside.iter().any(|one| one == folder)) {
                    Some(folder) if named => env.push((name.clone(), folder.to_string())),
                    _ => check.problem(
                        &format!("{at}.env.{name}"),
                        "is a variable in capitals naming one of `beside`, as it is written there",
                    ),
                }
            }
        }
        Some(_) => check.problem(&format!("{at}.env"), "is a mapping of a variable to one of `beside`"),
    }
    let seconds = bounded(check, &format!("{at}.seconds"), "seconds", map.get("seconds"));
    let memory = bounded(check, &format!("{at}.memory"), "memory", map.get("memory"));
    let missing =
        Some(check.text(&format!("{at}.missing"), map.get("missing"), false)).filter(|said| !said.is_empty());
    Some(Runner {
        name: name.to_string(),
        languages,
        file,
        build,
        run,
        gpu,
        beside,
        env,
        seconds,
        memory,
        missing,
    })
}

/// A file's own name, in the folder a block is run in.
fn plain_file(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(_)), None)) && !name.starts_with('.')
}

/// A list of words, each said as it is: nothing in one is worked out.
fn words(check: &mut Check, at: &str, value: Option<&Value>) -> Vec<String> {
    let items = match value {
        None | Some(Value::Null) => return Vec::new(),
        Some(Value::Array(items)) => items,
        Some(_) => {
            check.problem(at, "must be a list");
            return Vec::new();
        }
    };
    let mut found = Vec::new();
    for item in items {
        let word = match item {
            Value::String(word) => word.clone(),
            Value::Number(number) => number.to_string(),
            _ => {
                check.problem(at, format!("has {}, which is not a word", kernel::text::display(item)));
                continue;
            }
        };
        if word.is_empty() || word.contains("${") {
            check.problem(at, format!("has `{word}`: each is a word said as it is, and none is worked out"));
            continue;
        }
        found.push(word);
    }
    found
}

/// A whole number held to the bounds of the limit it is (`BOUNDS`).
fn bounded(check: &mut Check, at: &str, limit: &str, value: Option<&Value>) -> Option<u64> {
    let value = value.filter(|value| !value.is_null())?;
    let (_, least, most) = BOUNDS.iter().find(|(name, ..)| *name == limit).copied()?;
    match value.as_u64() {
        Some(number) if (least..=most).contains(&number) => Some(number),
        _ => {
            check.problem(at, format!("is a whole number from {least} to {most}"));
            None
        }
    }
}

fn read_limits(check: &mut Check, value: Option<&Value>) -> Limits {
    let mut limits = Limits::default();
    let Some(value) = value.filter(|value| !value.is_null()) else { return limits };
    let names: Vec<&str> = BOUNDS.iter().map(|(name, ..)| *name).collect();
    let Some(map) = check.fields("limits", value, &names) else { return limits };
    let mut take = |name: &str, into: &mut u64| {
        if let Some(number) = bounded(check, &format!("limits.{name}"), name, map.get(name)) {
            *into = number;
        }
    };
    take("seconds", &mut limits.seconds);
    take("build", &mut limits.build);
    take("memory", &mut limits.memory);
    take("output", &mut limits.output);
    take("files", &mut limits.files);
    limits
}

fn read_gpu(check: &mut Check, value: Option<&Value>) -> Gpu {
    let Some(value) = value.filter(|value| !value.is_null()) else { return Gpu::default() };
    let Some(map) = check.fields("gpu", value, &["devices", "reads", "named"]) else { return Gpu::default() };
    let devices = words(check, "gpu.devices", map.get("devices"));
    let reads = words(check, "gpu.reads", map.get("reads"));
    for path in devices.iter().chain(&reads) {
        let star = path.find('*');
        if !path.starts_with('/') || star.is_some_and(|at| at + 1 != path.len()) {
            check.problem("gpu", format!("`{path}` is not a whole path, with `*` at its end alone"));
        }
    }
    let mut named = Vec::new();
    for (index, way) in map.get("named").and_then(Value::as_array).into_iter().flatten().enumerate() {
        let way = words(check, &format!("gpu.named[{index}]"), Some(way));
        if !way.is_empty() {
            named.push(way);
        }
    }
    Gpu { devices, reads, named }
}

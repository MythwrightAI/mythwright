//! The product's name.
//!
//! Every user-visible spelling of the product comes from here, so that a
//! rename is one edit to `brand.toml`. Code never writes the name as a
//! literal; `cargo xtask check` refuses a tree in which it does.

include!(concat!(env!("OUT_DIR"), "/brand.rs"));

/// The version of this build: what a behaviour written for a later one is
/// told it is being read by.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Name of an environment variable in the product's namespace, e.g.
/// `env_var("URL")` is `<PREFIX>_URL`.
pub fn env_var(name: &str) -> String {
    format!("{ENV_PREFIX}_{name}")
}

/// What may follow a text's ending in its file's name: a text of the
/// language that was removed, which a project from before may hold. Its
/// syntax is a strict subset of YAML, and a file called `fleet.bp.yml` is
/// one every editor colours and checks as that with nobody having told it
/// what a text is. Never one of these alone: a project is full of YAML
/// that is no text, and a file is one only by the ending before it.
const AS_YAML: [&str; 2] = ["yml", "yaml"];

/// Every ending a file may have, without its first dot, to be a text whose
/// usual ending is `ending`: the usual first.
pub fn endings_of(ending: &str) -> Vec<String> {
    let mut all = vec![ending.to_string()];
    all.extend(AS_YAML.iter().map(|yaml| format!("{ending}.{yaml}")));
    all
}

/// Every ending a text's file may have, the usual first.
pub fn text_endings() -> Vec<String> {
    endings_of(TEXT_EXT)
}

/// A text's file name for `stem`, as one is usually called: `fleet`
/// becomes `fleet.bp`.
pub fn text_file(stem: &str) -> String {
    format!("{stem}.{TEXT_EXT}")
}

/// Every name the file of the text `stem` may have, the usual first.
pub fn text_files(stem: &str) -> Vec<String> {
    text_endings().iter().map(|ending| format!("{stem}.{ending}")).collect()
}

/// What `path` is without `ending` and the dot before it, where that leaves
/// a file something to be called.
pub fn without_ending<'a>(path: &'a str, ending: &str) -> Option<&'a str> {
    let stem = path.strip_suffix(ending)?.strip_suffix('.')?;
    (!stem.is_empty() && !stem.ends_with(['/', '\\'])).then_some(stem)
}

/// What a text is called by its file: `fleet` of `fleet.bp` and of
/// `fleet.bp.yml`, and nothing of a file that is no text's.
pub fn text_stem(path: &str) -> Option<&str> {
    // The longest first, so that `fleet.bp.yml` is `fleet`.
    text_endings().iter().rev().find_map(|ending| without_ending(path, ending))
}

/// Whether `path` names a text's file.
pub fn is_text_path(path: &str) -> bool {
    text_stem(path).is_some()
}

/// Whether `path` names a text by one of the names that say it is YAML
/// (`fleet.bp.yml`): the names an editor reads a file as YAML by, with
/// nobody having told it what a text is.
pub fn is_text_as_yaml(path: &str) -> bool {
    text_endings().iter().skip(1).any(|ending| without_ending(path, ending).is_some())
}

/// Where the daemon listens unless told otherwise, and so where every
/// client looks for it first.
pub const DEFAULT_URL: &str = "http://127.0.0.1:7700";

/// The command line chooses once, before starting any threads. The daemon,
/// its walls and the client must all see the same folder.
static CONFIG: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn set_config_dir(folder: std::path::PathBuf) {
    CONFIG.set(folder).expect("the settings folder is chosen once");
}

/// An explicit folder is the settings folder itself, wherever the system
/// keeps other programs' settings.
pub fn config_override() -> Option<std::path::PathBuf> {
    CONFIG
        .get()
        .cloned()
        .or_else(|| std::env::var_os(env_var("CONFIG")).filter(|path| !path.is_empty()).map(Into::into))
}

/// Where this user's settings for the product are kept: the saved session,
/// which every client on the machine (command line, desktop app) shares.
pub fn config_dir() -> std::path::PathBuf {
    use std::path::PathBuf;
    if let Some(folder) = config_override() {
        return folder;
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_default();
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from));
    base.unwrap_or_else(|| home.join(".config")).join(ID)
}

//! Secrets: values a program needs and nothing else should see.
//!
//! A program that takes payments needs the payment service's key; one that
//! sends mail, a password. Written in a behaviour, either would be in the
//! text, in every instance's params, in the database and in whatever
//! copies of those there are. So the factory keeps them apart, each under
//! a name, and a behaviour says the name:
//!
//! ```yaml
//! env:
//!   STRIPE_KEY: { secret: stripe }
//! ```
//!
//! The value is kept in a file of its own, sealed with a key made from
//! this installation's secret ([`link::kept`]), readable by its owner
//! alone, in a folder of the data folder that no copy of the factory
//! carries. It is never in the database, an event, a measurement, a log or
//! an argument. It goes from that file into the environment of the program
//! a step or a service runs, as that program is started, and what is kept
//! of a service so that it can be started again is the name.
//!
//! A file that is not sealed is one written by a build that did not seal,
//! or put there by hand: it is read as it is, and sealed where it is as
//! soon as it has been read.
//!
//! A project's environment has secrets of its own, kept here too, apart
//! from the factory's (`@projects/<project>/<environment>/<name>`) and
//! sealed under the name the three make together, which is what they are
//! sought by (`environments::project::sought`): the environment says
//! which it has, and this keeps their values.
//!
//! What a program does with what it is given is the program's: one that
//! prints its environment has printed its secret.

use std::path::PathBuf;

use kernel::{Error, Result};
use serde::Serialize;

/// The secrets a factory keeps: a folder with a file for each, and the
/// key each is sealed with.
#[derive(Clone)]
pub struct Secrets {
    dir: PathBuf,
    seal: link::kept::Seal,
}

/// A secret as it is listed. It never has the value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Kept {
    pub name: String,
    /// When it was last set, in milliseconds since 1970.
    pub set: i64,
}

/// Why `name` may not be a secret's name, if it may not
/// (`environments::project::secret_refused`, where the rule is, so that
/// the runner can refuse a name before a step runs).
pub fn refused(name: &str) -> Option<String> {
    environments::project::secret_refused(name)
}

/// The secrets a behaviour's text names, as far as its text says: each
/// `secret: <name>`, with a name that is a param's (`"${params.key}"`)
/// read from what the instance was given. A name worked out any other
/// way is not known until the step runs, and is left out. A line that is
/// a comment names nothing.
pub fn names_in(source: &str, params: &kernel::Fields) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in source.lines().filter(|line| !line.trim_start().starts_with('#')) {
        let mut rest = line;
        while let Some(at) = rest.find("secret:") {
            // `secret:` as a key, and not the end of a longer word.
            let before = rest[..at].chars().next_back();
            rest = &rest[at + "secret:".len()..];
            if before.is_some_and(|letter| letter.is_alphanumeric() || letter == '_' || letter == '-') {
                continue;
            }
            let written = rest.trim_start().trim_start_matches(['"', '\'']);
            let name = match written.strip_prefix("${") {
                // A param's, and nothing more: `"${params.key}-live"` is
                // worked out, and is not known from the text.
                Some(inner) => {
                    let (inner, after) = inner.split_once('}').unwrap_or_default();
                    let whole = after.trim_start_matches(['"', '\'']).trim_start();
                    let whole = whole.is_empty() || whole.starts_with(['}', ',', '#']);
                    inner
                        .trim()
                        .strip_prefix("params.")
                        .filter(|_| whole)
                        .and_then(|param| params.get(param))
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                }
                None => written.split(['}', ',', '#', '"', '\'']).next().unwrap_or_default().trim(),
            };
            if refused(name).is_none() && !names.iter().any(|known| known == name) {
                names.push(name.to_string());
            }
        }
    }
    names
}

/// The folder a project's environments' secrets are kept in, beside the
/// factory's own: no factory secret can be called it, so it is never
/// listed with them.
const PROJECTS: &str = "@projects";

/// The folder the keys each project's telemetry hashes with are kept in, beside the factory's secrets and never
/// listed with them (card 1122, O8).
const TELEMETRY: &str = "@telemetry";

impl Secrets {
    pub(crate) fn new(dir: PathBuf, seal: link::kept::Seal) -> Secrets {
        Secrets { dir, seal }
    }

    fn file(&self, name: &str) -> Result<PathBuf> {
        match refused(name) {
            Some(why) => Err(Error::invalid(why)),
            None => Ok(self.dir.join(name)),
        }
    }

    /// Keeps `value` under `name`, in place of whatever was kept there.
    pub fn set(&self, name: &str, value: &str) -> Result<()> {
        self.file(name)?;
        self.keep(name, value)
    }

    /// Keeps `value` under the name it is sought by, sealed under that.
    fn keep(&self, name: &str, value: &str) -> Result<()> {
        let file = self.sought(name)?;
        if value.is_empty() {
            return Err(Error::invalid(format!("`{name}` was given nothing to keep")));
        }
        self.sealed_at(&file, name, value, true)
    }

    /// Writes `value` sealed under `name` at `file`: in place of what is there where `replace`, else only where
    /// nothing is, so that of two written at once the first stands.
    fn sealed_at(&self, file: &std::path::Path, name: &str, value: &str, replace: bool) -> Result<()> {
        let dir = file.parent().map(PathBuf::from).unwrap_or_else(|| self.dir.clone());
        std::fs::create_dir_all(&dir)?;
        for folder in dir.ancestors().take_while(|folder| folder.starts_with(&self.dir)) {
            only_owner(folder, true);
        }
        // Written beside it and put in its place, so that what reads it as
        // it is set reads the whole of one or the other; and readable by
        // its owner alone before anything is in it.
        let sealed = self.seal.seal(name, value.as_bytes()).map_err(|err| Error::internal(err.message))?;
        let leaf = file.file_name().map(|leaf| leaf.to_string_lossy().into_owned()).unwrap_or_default();
        let beside = dir.join(format!(".{leaf}.{:x}", kernel::id::random_below(u64::MAX)));
        std::fs::write(&beside, "")?;
        only_owner(&beside, false);
        std::fs::write(&beside, sealed)?;
        let placed = match replace {
            true => std::fs::rename(&beside, file),
            // A link is made only where nothing is called that: one made at the same time stands, and this goes.
            false => std::fs::hard_link(&beside, file).or_else(|err| match file.is_file() {
                true => Ok(()),
                false => Err(err),
            }),
        };
        if !replace || placed.is_err() {
            let _ = std::fs::remove_file(&beside);
        }
        placed?;
        Ok(())
    }

    /// Every value kept for `project`'s environments, which what its telemetry receives is masked by (card 1122, O8).
    pub fn values_of(&self, project: &str) -> Result<Vec<String>> {
        self.environment_dir(project, "x")?;
        let mut values = Vec::new();
        for environment in
            std::fs::read_dir(self.dir.join(PROJECTS).join(project)).into_iter().flatten().flatten()
        {
            let environment = environment.file_name().to_string_lossy().into_owned();
            let Ok(dir) = self.environment_dir(project, &environment) else { continue };
            for kept in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = kept.file_name().to_string_lossy().into_owned();
                if refused(&name).is_none() && kept.path().is_file() {
                    values.push(self.open(&environments::project::sought(project, &environment, &name))?);
                }
            }
        }
        Ok(values)
    }

    /// The key `project`'s telemetry hashes the values it groups by with (card 1122, O8), made the first time it is
    /// asked for: kept sealed beside the secrets and as they are, so that no copy of the factory carries it, and a
    /// value's hash says nothing to whoever reads the rows alone.
    pub fn telemetry_key(&self, project: &str) -> Result<String> {
        self.environment_dir(project, "x")?;
        let (file, name) = (self.dir.join(TELEMETRY).join(project), format!("{TELEMETRY}/{project}"));
        if !file.is_file() {
            self.sealed_at(&file, &name, &kernel::id::secret(), false)?;
        }
        let kept = std::fs::read(&file)?;
        let plain = self.seal.open(&name, &kept).map_err(|err| Error::invalid(err.message))?;
        String::from_utf8(plain).map_err(|_| Error::invalid(format!("what is kept as `{name}` is not text")))
    }

    /// The folder of `project`'s `environment`, refused where either is
    /// not a name that can be.
    fn environment_dir(&self, project: &str, environment: &str) -> Result<PathBuf> {
        let plain = |part: &str| {
            !part.is_empty()
                && !part.starts_with('.')
                && !part.contains(['/', '\\', ':'])
                && part.len() <= 100
        };
        if !plain(project) {
            return Err(Error::invalid(format!("`{project}` cannot be a project's id")));
        }
        environments::project::check_name(environment)?;
        Ok(self.dir.join(PROJECTS).join(project).join(environment))
    }

    /// Where a secret is, by the name it is sought by: one of the
    /// factory's, or `<project>/<environment>/<name>` for one of a
    /// project's environment's (`environments::project::sought`).
    fn sought(&self, sought: &str) -> Result<PathBuf> {
        match sought.split('/').collect::<Vec<_>>()[..] {
            [name] => self.file(name),
            [project, environment, name] => match refused(name) {
                Some(why) => Err(Error::invalid(why)),
                None => Ok(self.environment_dir(project, environment)?.join(name)),
            },
            _ => Err(Error::invalid(format!("`{sought}` is not the name of a secret"))),
        }
    }

    /// Keeps `value` as the secret `name` of `project`'s `environment`,
    /// sealed under the name it is sought by.
    pub fn set_of(&self, project: &str, environment: &str, name: &str, value: &str) -> Result<()> {
        self.keep(&environments::project::sought(project, environment, name), value)
    }

    /// Whether `project`'s `environment` has a value for its secret `name`.
    pub fn has_of(&self, project: &str, environment: &str, name: &str) -> bool {
        let sought = environments::project::sought(project, environment, name);
        self.sought(&sought).is_ok_and(|file| file.is_file())
    }

    /// Takes away the value of `project`'s `environment`'s secret `name`.
    pub fn remove_of(&self, project: &str, environment: &str, name: &str) -> Result<bool> {
        let file = self.sought(&environments::project::sought(project, environment, name))?;
        Ok(std::fs::remove_file(file).is_ok())
    }

    /// Takes away every value of `project`'s `environment`.
    pub fn forget_environment(&self, project: &str, environment: &str) -> Result<()> {
        let _ = std::fs::remove_dir_all(self.environment_dir(project, environment)?);
        Ok(())
    }

    /// Takes away every value of every environment of `project`.
    pub fn forget_project(&self, project: &str) -> Result<()> {
        self.environment_dir(project, "x")?;
        let _ = std::fs::remove_dir_all(self.dir.join(PROJECTS).join(project));
        let _ = std::fs::remove_file(self.dir.join(TELEMETRY).join(project));
        Ok(())
    }

    /// Carries every value kept for the project `from`'s environments,
    /// and the key its telemetry hashes with, to `to`, sealed again under
    /// the names they are sought by now (each is sealed under its name):
    /// for a project whose id was changed, as a start carries it
    /// (`folders::renamed`), before anything reads them. Done again after
    /// a stop it does what was left: what is under `to` is written again
    /// with the same values, and `from`'s are taken away only once each is
    /// under `to`. How many it carried.
    pub fn carry_project(&self, from: &str, to: &str) -> Result<usize> {
        self.environment_dir(from, "x")?;
        self.environment_dir(to, "x")?;
        let mut carried = 0;
        let kept = self.dir.join(PROJECTS).join(from);
        for environment in std::fs::read_dir(&kept).into_iter().flatten().flatten() {
            let environment = environment.file_name().to_string_lossy().into_owned();
            let Ok(dir) = self.environment_dir(from, &environment) else { continue };
            for file in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                if refused(&name).is_some() || !file.path().is_file() {
                    continue;
                }
                let value = self.open(&environments::project::sought(from, &environment, &name))?;
                self.keep(&environments::project::sought(to, &environment, &name), &value)?;
                carried += 1;
            }
        }
        let (was, now) = (self.dir.join(TELEMETRY).join(from), self.dir.join(TELEMETRY).join(to));
        if was.is_file() {
            let sealed = std::fs::read(&was)?;
            let plain = self
                .seal
                .open(&format!("{TELEMETRY}/{from}"), &sealed)
                .map_err(|err| Error::invalid(err.message))?;
            let plain = String::from_utf8(plain)
                .map_err(|_| Error::invalid(format!("what is kept as `{TELEMETRY}/{from}` is not text")))?;
            self.sealed_at(&now, &format!("{TELEMETRY}/{to}"), &plain, true)?;
            carried += 1;
        }
        let _ = std::fs::remove_dir_all(&kept);
        let _ = std::fs::remove_file(&was);
        Ok(carried)
    }

    /// The secrets kept in `dir`, sealed with `seal`: for what works on a
    /// factory's folder with no daemon there (`folders::renamed`).
    pub fn at(dir: PathBuf, seal: link::kept::Seal) -> Secrets {
        Secrets::new(dir, seal)
    }

    /// The value of the factory's secret `name`. Only ever one of the
    /// factory's: a name is what a behaviour says, and may be worked out,
    /// so one that reads as a project's environment's is refused here, and
    /// whoever hands one of those on asks [`Secrets::get_of`] for it by its
    /// three parts, having said which project it is for.
    pub fn get(&self, name: &str) -> Result<String> {
        self.file(name)?;
        self.open(name)
    }

    /// The value of a secret by the one name the runner hands on for it:
    /// the factory's own by its name, or a project's environment's by
    /// the name it is sought by (`project/environment/name`), which the
    /// runner works out from what the environment lists, having refused
    /// a `/` in any name a text writes (`environments::held::Held::sought`).
    pub fn handed(&self, name: &str) -> Result<String> {
        self.open(name)
    }

    /// The value of the secret `name` of `project`'s `environment`.
    pub fn get_of(&self, project: &str, environment: &str, name: &str) -> Result<String> {
        self.open(&environments::project::sought(project, environment, name))
    }

    /// The value kept under `sought`: a name of the factory's, or the name
    /// a project's environment's secret is sought by.
    fn open(&self, sought: &str) -> Result<String> {
        let (file, name) = (self.sought(sought)?, sought);
        let kept = std::fs::read(file).map_err(|_| match sought.split('/').collect::<Vec<_>>()[..] {
            [project, environment, name] => Error::not_found(format!(
                "the environment `{environment}` of `{project}` lists the secret `{name}` and has no value for \
                 it (a copy of a factory carries none): set it again with `{} secret set {name} --project \
                 {project} --environment {environment}`",
                brand::CLI
            )),
            _ => Error::not_found(format!(
                "there is no secret called `{name}`; whoever owns the factory sets it with `{} secret set {name}`",
                brand::CLI
            )),
        })?;
        let sealed = link::kept::Seal::is_sealed(&kept);
        let plain = match sealed {
            true => self.seal.open(name, &kept).map_err(|err| Error::invalid(err.message))?,
            false => kept,
        };
        let value = String::from_utf8(plain)
            .map_err(|_| Error::invalid(format!("what is kept as `{name}` is not text")))?;
        // Written as it is, by a build that did not seal or by hand: it is
        // sealed where it is, now that it has been read.
        if !sealed {
            let _ = self.keep(name, &value);
        }
        Ok(value)
    }

    /// The names there are, in order, and when each was set.
    pub fn list(&self) -> Vec<Kept> {
        let mut kept: Vec<Kept> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let meta = entry.metadata().ok().filter(|meta| meta.is_file() && refused(&name).is_none())?;
                let set = meta
                    .modified()
                    .ok()
                    .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |since| since.as_millis() as i64);
                Some(Kept { name, set })
            })
            .collect();
        kept.sort_by(|one, other| one.name.cmp(&other.name));
        kept
    }

    /// Takes away what is kept under `name`. True when there was something.
    pub fn remove(&self, name: &str) -> Result<bool> {
        Ok(std::fs::remove_file(self.file(name)?).is_ok())
    }
}

/// Lets only its owner read `path`, where the system has such a thing to
/// say. Where it has not, the folder is as private as the data folder is.
fn only_owner(path: &std::path::Path, folder: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if folder { 0o700 } else { 0o600 };
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    {
        let _ = (path, folder);
    }
}

/// What a request `project`'s telemetry receives is redacted by (card 1122, O8): `rules`, every value its environments
/// keep, and its key where it hashes. A factory told nowhere to keep secrets has none to mask, and no key to hash with.
pub fn redaction(
    secrets: Option<&Secrets>,
    project: &str,
    rules: &received::redact::Rules,
) -> Result<received::Redaction> {
    let Some(secrets) = secrets else {
        if !rules.hashed.is_empty() {
            return Err(Error::unavailable(
                "this factory keeps no secrets, so it has no key to hash a project's telemetry with",
            ));
        }
        return Ok(received::Redaction::new(rules.clone(), Vec::new(), &[]));
    };
    let key = match rules.hashed.is_empty() {
        true => String::new(),
        false => secrets.telemetry_key(project)?,
    };
    Ok(received::Redaction::new(rules.clone(), secrets.values_of(project)?, key.as_bytes()))
}

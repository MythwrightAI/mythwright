//! Runs deleted, in the Trash (`Kind::Runs`): a night's runs of a project,
//! listed from the rows of the journal that keeps the project's runs
//! (`runs::archive::deleted`), never from the Trash's own table. What a run
//! kept may be anything any blueprint was handed, and deleting them was the
//! owner's setting: only the factory's owner sees them, gives them back and
//! deletes them for good.

use journal::Journal;
use kernel::trash::goes;
use kernel::{Error, Principal, Result};
use runs::archive::Archive;
use runs::archive::deleted::{Night, nights};
use studio::trash::{Kind, Trashed};

use crate::Trash;

/// What seeing, giving back and deleting deleted runs for good takes.
pub const TAKES: &str = "admin";

const DAY_MS: i64 = 86_400_000;

impl Trash {
    /// The nights of deleted runs in the Trash, each an entry, for whoever may see them.
    pub(crate) async fn nights(&self, by: &Principal) -> Result<Vec<Trashed>> {
        if !by.can(TAKES) {
            return Ok(Vec::new());
        }
        let days = self.kept().await.days;
        let mut found = Vec::new();
        for journal in self.factory.every() {
            for night in nights(&journal).await? {
                let mut entry = entry(&night);
                entry.goes = goes(entry.at, days);
                entry.may = true;
                found.push(entry);
            }
        }
        Ok(found)
    }

    /// A night of deleted runs by its id in the Trash, with the journal that keeps it.
    pub(crate) async fn night(&self, id: &str, by: &Principal) -> Result<Option<(Journal, Trashed)>> {
        let Some((project, night)) = Night::named(id) else { return Ok(None) };
        if by.kind != kernel::PrincipalKind::System && !by.can(TAKES) {
            return Ok(None);
        }
        let journal = self.factory.of(Some(project.as_str()).filter(|one| !one.is_empty()));
        let found =
            nights(&journal).await?.into_iter().find(|one| one.project == project && one.night == night);
        Ok(found.map(|night| (journal, entry(&night))))
    }

    /// Gives back a night's runs: those the spans said now would not delete
    /// again the next night. What is said of it.
    pub(crate) async fn give_back(
        &self,
        journal: &Journal,
        entry: &Trashed,
        by: &Principal,
    ) -> Result<String> {
        by.require(TAKES)?;
        let Some(engine) = &self.engine else {
            return Err(Error::unavailable("runs are given back by a factory that runs them"));
        };
        let cut = self.cut_of(&entry.project).await?;
        let given = Archive::of(&self.factory)
            .give_back((journal, engine.logs()), (&entry.project, &entry.thing), cut)
            .await?;
        let back = match given.runs.len() {
            1 => "1 run".to_string(),
            many => format!("{many} runs"),
        };
        Ok(match given.left {
            0 => format!("{back} given back"),
            left => format!(
                "{back} given back; {left} stay in the Trash, since the spans said now would delete them again the \
                 next night"
            ),
        })
    }

    /// Lets a night's runs go for good.
    pub(crate) async fn erase(&self, journal: &Journal, entry: &Trashed) -> Result<()> {
        Archive::of(&self.factory).erase(journal, (&entry.project, &entry.thing)).await?;
        Ok(())
    }

    /// The nights of deleted runs that have been in the Trash as long as the factory keeps what is deleted, let go.
    pub(crate) async fn empty_nights(&self, days: Option<u32>, now: i64) -> Result<usize> {
        let mut gone = 0;
        for journal in self.factory.every() {
            for night in nights(&journal).await? {
                if kernel::trash::due(night.at, days, now) {
                    self.erase(&journal, &entry(&night)).await?;
                    gone += 1;
                }
            }
        }
        Ok(gone)
    }

    /// Lets go of every night of deleted runs of a project deleted for good.
    pub(crate) async fn forget_nights_of(&self, project: &str) -> Result<()> {
        for journal in self.factory.every() {
            for night in nights(&journal).await?.into_iter().filter(|night| night.project == project) {
                self.erase(&journal, &entry(&night)).await?;
            }
        }
        Ok(())
    }

    /// Before when a run of `project` that ended would be deleted again by
    /// the next night, as its span and the factory's say now, in the days
    /// of its zone: none where it never would.
    async fn cut_of(&self, project: &str) -> Result<Option<i64>> {
        use typed::runs_kept::{ROW, TABLE};
        let factory = self.factory.logs_kept().await.runs_deleted();
        let mut said = typed::runs_kept::Said::default();
        if !project.is_empty() && self.collections.find(project, TABLE).await?.is_some() {
            let rows = self.records.list(project, TABLE, &Principal::system()).await?;
            let row =
                rows.iter().find(|row| row.data.get("title").and_then(|title| title.as_str()) == Some(ROW));
            if let Some(row) = row.or(rows.first()) {
                said = typed::runs_kept::of_row(&row.data);
            }
        }
        let owner = self.identity.owner().await?;
        let Some(days) = said.deleted.days(factory, owner.as_deref()) else { return Ok(None) };
        // The next night's cut, in the days it counts: of the project's `at`, or of the owner's zone (UTC where
        // they keep none), as `conducting::kept` applies the night.
        let zone = match &said.at {
            Some(at) => Some(at.clone()),
            None => match &owner {
                Some(owner) => self.clocked.zone_of(owner).await.map(|zone| format!("03:00 {zone}")),
                None => None,
            },
        };
        let counted = zone
            .and_then(|at| behaviour::at::read(&at).ok())
            .map_or_else(runs::archive::Days::utc, |at| at.days());
        let next = self.factory.now_ms() + DAY_MS;
        Ok(Some(counted.cut(next, days).unwrap_or(next - i64::from(days) * DAY_MS)))
    }
}

/// A night's runs as the Trash lists it.
fn entry(night: &Night) -> Trashed {
    let mut entry = Trashed::new(night.id(), Kind::Runs, &night.night, &night.project, "system", night.at);
    let day = |ms: i64| kernel::flags::day_of(ms);
    entry.called = match night.runs {
        1 => format!("1 run that ended on {}", day(night.first)),
        runs => format!("{runs} runs that ended from {} to {}", day(night.first), day(night.last)),
    };
    entry
}

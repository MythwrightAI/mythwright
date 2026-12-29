//! A project's making: the folder it is made in, whose it is where it holds something, one cut off between its
//! folder and its row and begun again, and two of one name at the same moment (`projects::claimed`).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::{Error, ErrorKind, ManualClock, Opens, Principal, PrincipalKind, Result};
use projects::{Holdings, Projects};
use serde_json::Value;

/// Where who is making which project is written down.
const MAKING: &str = "project.making";

struct Rig {
    journal: Journal,
    root: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn ada() -> Principal {
    let (id, name) = ("ada".to_string(), "Ada".to_string());
    Principal { kind: PrincipalKind::User, id, name, opens: Opens::Every, ..Principal::system() }
}

/// Somebody who may make projects, does not hold `admin`, and opens none there is.
fn member(name: &str) -> Principal {
    let (id, name, scopes) = (name.to_lowercase(), name.to_string(), vec!["projects".to_string()]);
    Principal {
        kind: PrincipalKind::User,
        id,
        name,
        scopes,
        opens: Opens::project("none"),
        ..Principal::system()
    }
}

async fn rig() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("projects-begun").join(kernel::id::secret());
    std::fs::create_dir_all(&root).unwrap();
    Rig { journal, root }
}

impl Rig {
    /// The projects as a daemon started now opens them.
    async fn started(&self) -> Projects {
        Projects::open(self.journal.clone(), &self.root).await.unwrap()
    }

    /// `Shop` begun by `who` and cut off once its folder is written, before its row is.
    async fn cut_off(&self, who: &Principal) {
        let projects = self.started().await;
        projects.placed().makes_with(Arc::new(|_, _, _, _| Err(rusqlite::Error::InvalidQuery)));
        projects.create("Shop", None, who).await.unwrap_err();
        assert!(projects.list().await.unwrap().is_empty());
        assert!(self.root.join("shop/README.md").is_file(), "its folder was written");
    }

    async fn making(&self) -> Vec<(String, Value)> {
        self.journal.kv_list(MAKING).await.unwrap()
    }
}

fn only_taken(why: &Error, name: &str) {
    assert_eq!(why.message, format!("`{name}` is taken: call this one something else"));
    assert_eq!(why.kind, ErrorKind::Conflict);
}

#[tokio::test]
async fn a_making_cut_off_before_its_row_is_finished_for_whoever_began_it() {
    let (rig, grace) = (rig().await, member("Grace"));
    rig.cut_off(&grace).await;
    let folder = rig.root.join("shop");
    let overview = std::fs::read_to_string(folder.join("docs/overview.md")).unwrap();
    // Cut off as it wrote one file, and before it wrote another; and one was changed since.
    std::fs::write(folder.join("docs/overview.md"), "").unwrap();
    std::fs::remove_file(folder.join("docs/architecture.md")).unwrap();
    std::fs::write(folder.join("README.md"), "# Mine\n").unwrap();

    let made = rig.started().await.create("Shop", None, &grace).await.unwrap();
    assert!(!made.brownfield && made.trusted, "it is one the factory made: {made:?}");
    assert_eq!(std::fs::read_to_string(folder.join("docs/overview.md")).unwrap(), overview);
    assert!(folder.join("docs/architecture.md").is_file());
    assert_eq!(std::fs::read_to_string(folder.join("README.md")).unwrap(), "# Mine\n");
    assert!(rig.making().await.is_empty(), "nothing says it is being made any more");
}

#[tokio::test]
async fn a_making_cut_off_is_nobody_elses_to_go_on_with() {
    let (rig, grace) = (rig().await, member("Grace"));
    rig.cut_off(&grace).await;
    let projects = rig.started().await;
    only_taken(&projects.create("Shop", None, &member("Mary")).await.unwrap_err(), "Shop");
    // Nor of a key of hers, which is another maker.
    let key = Principal { key: Some("hers".into()), ..grace.clone() };
    only_taken(&projects.create("Shop", None, &key).await.unwrap_err(), "Shop");
    // Whoever opens everything is told what it is, and has it no more than anybody.
    let why = projects.create("Shop", None, &ada()).await.unwrap_err();
    assert!(why.message.contains("was being made into a project by user:grace"), "{}", why.message);
    assert!(!projects.is_free("Shop", &ada()).await.unwrap());
    assert!(projects.is_free("Shop", &grace).await.unwrap());
    assert_eq!(rig.making().await.len(), 1, "and it is hers still");
    projects.create("Shop", None, &grace).await.unwrap();

    // With the folder taken away there is nothing of hers left, and the name is anybody's.
    let rig = self::rig().await;
    rig.cut_off(&grace).await;
    std::fs::remove_dir_all(rig.root.join("shop")).unwrap();
    rig.started().await.create("Shop", None, &member("Mary")).await.unwrap();
    assert!(rig.making().await.is_empty());
}

#[tokio::test]
async fn a_folder_that_holds_something_is_taken_up_by_its_name_only_by_who_holds_admin() {
    let rig = rig().await;
    let folder = rig.root.join("shop");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("prices.md"), "# What we pay\n").unwrap();
    let projects = rig.started().await;
    only_taken(&projects.create("Shop", None, &member("Grace")).await.unwrap_err(), "Shop");
    let there: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|one| one.unwrap().file_name()).collect();
    assert_eq!(there, ["prices.md"], "nothing was written there");
    assert!(rig.making().await.is_empty());
    assert!(projects.list().await.unwrap().is_empty());

    let made = projects.create("Shop", None, &ada()).await.unwrap();
    assert!(made.brownfield && !made.trusted, "{made:?}");
    assert!(!folder.join("README.md").exists());
    // An empty one is nobody's.
    std::fs::create_dir_all(rig.root.join("yard")).unwrap();
    assert!(!projects.create("Yard", None, &member("Grace")).await.unwrap().brownfield);
}

#[tokio::test]
async fn of_two_who_make_one_name_at_the_same_moment_one_has_it_and_the_other_is_told_only_that_it_is_taken()
{
    for _ in 0..12 {
        let rig = rig().await;
        let projects = rig.started().await;
        let (grace, mary) = (member("Grace"), member("Mary"));
        let (one, other) =
            tokio::join!(projects.create("Shop", None, &grace), projects.create("shop", None, &mary));
        let (made, refused, name) = match (one, other) {
            (Ok(made), Err(refused)) => (made, refused, "shop"),
            (Err(refused), Ok(made)) => (made, refused, "Shop"),
            both => panic!("one of the two has it: {both:?}"),
        };
        only_taken(&refused, name);
        let listed = projects.list().await.unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].made_by, made.made_by);
        assert!(Path::new(&made.path).join("README.md").is_file());
    }
}

/// Which folders are held; and, as one is, a project called `Shop` put there by somebody else.
struct Slips {
    held: Mutex<Vec<PathBuf>>,
    journal: Journal,
}

impl Holdings for Slips {
    fn take(&self, dir: &Path) -> Result<()> {
        self.held.lock().unwrap().push(dir.to_path_buf());
        let slipped = self.journal.db().call(|connection| {
            connection.execute(
                "INSERT INTO projects (id, name, path, brownfield, created, trusted, made_by, made_through)
                 VALUES ('front', 'Shop', '/somewhere/front', 0, 1, 1, 'user:mary', '')",
                [],
            )
        });
        tokio::runtime::Handle::current().block_on(slipped).map(|_| ())
    }

    fn give_back(&self, dir: &Path) {
        self.held.lock().unwrap().retain(|held| held != dir);
    }
}

#[tokio::test]
async fn a_name_taken_as_the_folder_was_being_made_is_refused_in_the_write_and_the_folder_given_back() {
    let rig = rig().await;
    let projects = rig.started().await;
    let slips = Arc::new(Slips { held: Mutex::default(), journal: rig.journal.clone() });
    projects.held_through(slips.clone());
    only_taken(&projects.create("Shop", None, &member("Grace")).await.unwrap_err(), "Shop");
    let listed = projects.list().await.unwrap();
    assert_eq!(listed.iter().map(|one| one.id.as_str()).collect::<Vec<_>>(), ["front"]);
    assert!(slips.held.lock().unwrap().is_empty(), "its folder is held for nobody");
    assert!(projects.dir_of("shop").is_none());
}

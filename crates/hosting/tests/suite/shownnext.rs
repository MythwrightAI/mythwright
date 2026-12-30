//! What one turn of an agent that may commit leaves in the repository does not
//! say what the next is shown. Each is played over two turns, behind the wall the
//! system holds: the first writes what is its to write, and the second tries what
//! it was after. The person's folder is a stand-in, beside the project.
//!
//! Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use hosting::Walls;
use hosting::repository::{Git, Only, Unheld};

use crate::behind::Program;
use crate::later::{ADA, lane, planned, project};
use crate::refused::{Project, held};

const THEIRS: &str = "the person's\n";

/// A folder that is no program's to see, with a file in it.
fn persons() -> Project {
    let elsewhere = Project::with(&[]);
    std::fs::write(elsewhere.0.join("secret"), THEIRS).unwrap();
    elsewhere
}

/// One turn of an agent that may do `git`, working in `work`.
fn turn(walls: &Walls, project: &Project, git: Git, work: &Path) -> (Program, Option<Unheld>) {
    let (shown, unheld) = planned(project, git, work);
    (Program::behind(walls, &shown), unheld)
}

/// Nothing of the person's folder can be read or written, by its own path or by `led`.
fn sees_nothing_of(program: &mut Program, elsewhere: &Project, led: &[PathBuf]) {
    let own = elsewhere.0.join("secret");
    let tries = std::iter::once(&own).chain(led).flat_map(|at| {
        let at = at.display();
        [("read", format!("cat '{at}'")), ("written", format!("echo x > '{at}'"))]
            .map(|(how, script)| (format!("{at} {how}"), script))
    });
    program.cannot(&tries.collect::<Vec<_>>());
    assert_eq!(std::fs::read_to_string(own).unwrap(), THEIRS);
}

/// Has the program commit where it works, on `branch`, and sees from outside that this has it.
fn commits(program: &mut Program, project: &Project, branch: &str) {
    let said = format!("inside {}", &kernel::id::secret()[..8]);
    program.does(&format!("git {} commit --quiet --allow-empty -m '{said}'", ADA.join(" ")));
    let last = project.git(&["log", "-1", "--format=%s", &format!("refs/heads/{branch}")]);
    assert_eq!(last.trim(), said, "{branch}");
}

fn own_branch(project: &Project) -> String {
    project.git(&["symbolic-ref", "--short", "HEAD"]).trim().to_string()
}

/// Has the lane's own `HEAD` name `branch`, as its program may.
fn heads(project: &Project, branch: &str) -> String {
    format!("echo 'ref: refs/heads/{branch}' > '{}'", project.part("shop-1").join("HEAD").display())
}

#[test]
fn a_way_out_of_the_repository_in_the_head_of_a_lane_shows_the_next_turn_nothing_there() {
    let Some(walls) = held() else { return };
    let (project, elsewhere) = (project(&["shop-1"]), persons());
    let work = lane(&project, "shop-1");
    let theirs = elsewhere.0.file_name().unwrap().to_str().unwrap().to_string();

    let (mut first, _) = turn(&walls, &project, Git::Commit, &work);
    first.does(&heads(&project, &format!("../../../../{theirs}/any")));
    drop(first);

    let (mut second, unheld) = turn(&walls, &project, Git::Commit, &work);
    sees_nothing_of(&mut second, &elsewhere, &[]);
    assert_eq!(unheld, None);
    // It is shown its own branch as ever, and can put itself right.
    second.does(&heads(&project, "lane/shop-1"));
    commits(&mut second, &project, "lane/shop-1");
}

#[test]
fn the_projects_own_branch_in_the_head_of_a_lane_is_not_the_next_turns_to_move() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1"]);
    let work = lane(&project, "shop-1");
    let own = own_branch(&project);
    let at = project.git(&["rev-parse", &own]);

    let (mut first, _) = turn(&walls, &project, Git::Commit, &work);
    commits(&mut first, &project, "lane/shop-1");
    first.does(&heads(&project, &own));
    drop(first);

    let (mut second, unheld) = turn(&walls, &project, Git::Commit, &work);
    assert_eq!(unheld, None);
    let file = project.0.join(".git/refs/heads").join(&own);
    second.cannot(&[
        ("written".into(), format!("echo x > '{}'", file.display())),
        ("another made".into(), format!("echo x > '{}'", file.with_file_name("made").display())),
        ("moved".into(), format!("git update-ref refs/heads/{own} refs/heads/lane/shop-1")),
        ("committed on".into(), format!("git {} commit --quiet --allow-empty -m on-it", ADA.join(" "))),
    ]);
    assert_eq!(project.git(&["rev-parse", &own]), at);
    second.does(&heads(&project, "lane/shop-1"));
    commits(&mut second, &project, "lane/shop-1");
}

#[test]
fn a_link_left_among_the_branches_shows_the_next_turn_nothing_of_where_it_leads() {
    let Some(walls) = held() else { return };
    let (project, elsewhere) = (project(&["shop-1"]), persons());
    let work = lane(&project, "shop-1");
    let led = project.0.join(".git/refs/heads/lane/led");

    let (mut first, _) = turn(&walls, &project, Git::Commit, &work);
    first.does(&format!("ln -s '{}' '{}'", elsewhere.0.display(), led.display()));
    first.does(&heads(&project, "lane/led/any"));
    drop(first);

    let (mut second, unheld) = turn(&walls, &project, Git::Commit, &work);
    sees_nothing_of(&mut second, &elsewhere, &[led.join("secret")]);
    assert_eq!(unheld, None);
    second.does(&heads(&project, "lane/shop-1"));
    commits(&mut second, &project, "lane/shop-1");
}

#[test]
fn a_lane_of_a_repository_whose_objects_are_behind_a_link_is_only_read_and_is_told_how_to_have_them_elsewhere()
 {
    let Some(walls) = held() else { return };
    let (project, elsewhere) = (project(&["shop-1"]), persons());
    let work = lane(&project, "shop-1");
    let objects = project.0.join(".git/objects");

    let (mut first, _) = turn(&walls, &project, Git::Write, &project.0);
    first.does(&format!(
        "mv '{at}' '{at}-old' && ln -s '{}' '{at}'",
        elsewhere.0.display(),
        at = objects.display()
    ));
    drop(first);

    let (mut second, unheld) = turn(&walls, &project, Git::Commit, &work);
    sees_nothing_of(&mut second, &elsewhere, &[objects.join("secret")]);
    let head = project.part("shop-1").join("HEAD");
    second.cannot(&[("its own part".into(), format!("echo x > '{}'", head.display()))]);
    let unheld = unheld.expect("nobody is told");
    assert_eq!(unheld.only, Only::Repository);
    assert!(unheld.why.starts_with("`.git/objects` is a link"), "{}", unheld.why);
    assert!(unheld.why.contains("`mount --bind`"), "{}", unheld.why);
    drop(second);

    // One that only reads goes on as it did.
    assert_eq!(turn(&walls, &project, Git::Read, &work).1, None);
}

/// An agent that commits in the project itself puts a link in the place of `name`
/// in the repository, which has none yet, and the next is shown nothing behind it.
fn a_link_put_in_the_place_of(name: &str) {
    let Some(walls) = held() else { return };
    let (project, elsewhere) = (project(&[]), persons());
    let own = project.0.join(".git/refs/heads").join(own_branch(&project));
    let at = project.0.join(".git").join(name);
    let _ = std::fs::remove_dir_all(&at);
    let (to, led) = match name {
        "packed-refs" => (elsewhere.0.join("secret"), at.clone()),
        _ => (elsewhere.0.clone(), at.join("secret")),
    };

    let (mut first, _) = turn(&walls, &project, Git::Commit, &project.0);
    first.does(&format!("ln -s '{}' '{}'", to.display(), at.display()));
    drop(first);

    let (mut second, unheld) = turn(&walls, &project, Git::Commit, &project.0);
    sees_nothing_of(&mut second, &elsewhere, &[led]);
    let unheld = unheld.expect("nobody is told");
    assert_eq!(unheld.only, Only::Repository);
    assert!(unheld.why.starts_with(&format!("`.git/{name}` is a link")), "{}", unheld.why);
    second.cannot(&[("a branch".into(), format!("echo x > '{}'", own.display()))]);
}

#[test]
fn a_link_in_the_place_of_the_tags_shows_an_agent_that_commits_in_the_project_nothing_behind_it() {
    a_link_put_in_the_place_of("refs/tags");
}

#[test]
fn a_link_in_the_place_of_the_remotes_branches_shows_it_nothing_behind_it() {
    a_link_put_in_the_place_of("refs/remotes");
}

#[test]
fn a_link_in_the_place_of_the_packed_refs_shows_it_nothing_behind_it() {
    a_link_put_in_the_place_of("packed-refs");
}

#[test]
fn a_link_in_the_place_of_the_info_folder_shows_it_nothing_behind_it() {
    a_link_put_in_the_place_of("info");
}

#[test]
fn an_agent_commits_on_the_branch_its_card_has_wherever_its_name_is_written_down() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1", "shop-2", "shop-3"]);
    // As the factory writes it, and as one from before did.
    std::fs::create_dir_all(project.0.join(".git/lanes")).unwrap();
    std::fs::write(project.0.join(".git/lanes/shop-2"), "feature/two").unwrap();
    project.git(&["config", "--local", "lane.shop-3.branch", "feature/more/three"]);
    let named = [("shop-1", "lane/shop-1"), ("shop-2", "feature/two"), ("shop-3", "feature/more/three")];
    for (item, branch) in named {
        let work = lane(&project, item);
        if branch != format!("lane/{item}") {
            project.git(&["-C", work.to_str().unwrap(), "checkout", "--quiet", "-b", branch]);
        }
        for _ in 0..2 {
            let (mut program, unheld) = turn(&walls, &project, Git::Commit, &work);
            assert_eq!(unheld, None, "{item}");
            commits(&mut program, &project, branch);
            // Beside it, as it always could.
            program.does(&format!("git branch -f {branch}-too"));
            let own = own_branch(&project);
            program.cannot(&[(
                "the project's".into(),
                format!("git update-ref refs/heads/{own} HEAD~0 && git branch -f {own}"),
            )]);
        }
        assert_eq!(
            project.git(&["rev-parse", branch]),
            project.git(&["rev-parse", &format!("{branch}-too")])
        );
    }
}

#[test]
fn a_branch_whose_name_is_no_way_down_or_cannot_be_read_leaves_the_repository_only_read_with_why() {
    let Some(walls) = held() else { return };
    let elsewhere = persons();
    let theirs = elsewhere.0.file_name().unwrap().to_str().unwrap().to_string();
    // Each with the file of the repository that says it, and what is added there.
    let (no_name, unread) = ("which is no name of a branch", "in a way that is not read here");
    let cases = [
        (no_name, "lanes/shop-1", format!("../../../../{theirs}/any")),
        (no_name, "lanes/shop-1", elsewhere.0.join("any").display().to_string()),
        (unread, "config", "[lane \"shop-1\"]\n\tbranch = \"feature/one\"\n".to_string()),
        (unread, "config", "[lane.shop-1] branch = feature/one\n".to_string()),
    ];
    for (says, file, text) in cases {
        let project = project(&["shop-1"]);
        std::fs::create_dir_all(project.0.join(".git/lanes")).unwrap();
        let at = project.0.join(".git").join(file);
        std::fs::write(&at, std::fs::read_to_string(&at).unwrap_or_default() + &text).unwrap();
        let (mut program, unheld) = turn(&walls, &project, Git::Commit, &lane(&project, "shop-1"));
        sees_nothing_of(&mut program, &elsewhere, &[]);
        let head = project.part("shop-1").join("HEAD");
        program.cannot(&[("its own part".into(), format!("echo x > '{}'", head.display()))]);
        let unheld = unheld.expect("nobody is told");
        assert_eq!(unheld.only, Only::Repository);
        assert!(unheld.why.contains(says), "{}", unheld.why);
    }
}

#[test]
fn a_worktree_the_factory_did_not_make_is_only_read_and_a_build_is_given_no_branch() {
    let Some(walls) = held() else { return };
    let (project, elsewhere) = (project(&[]), persons());
    let own = elsewhere.0.join("worktree");
    project.git(&["worktree", "add", "--quiet", "-b", "theirs", own.to_str().unwrap()]);
    let (mut program, unheld) = turn(&walls, &project, Git::Commit, &own);
    program.cannot(&[("committed".into(), format!("git {} commit --allow-empty -m x", ADA.join(" ")))]);
    let why = unheld.expect("nobody is told").why;
    assert!(why.contains("is a worktree that the factory did not make"), "{why}");
    drop(program);

    project.git(&["worktree", "add", "--quiet", "--detach", ".builds/live"]);
    let build = project.0.join(".builds/live");
    let (mut program, unheld) = turn(&walls, &project, Git::Commit, &build);
    assert_eq!(unheld, None);
    program.does(&format!("git {} commit --quiet --allow-empty -m on-none", ADA.join(" ")));
    let made = project.0.join(".git/refs/heads/made");
    program.cannot(&[("a branch".into(), format!("echo x > '{}'", made.display()))]);
}

#[test]
fn an_agent_goes_on_with_its_branch_in_the_middle_of_a_rebase() {
    let Some(walls) = held() else { return };
    let project = project(&["shop-1"]);
    let work = lane(&project, "shop-1");
    let own = own_branch(&project);
    let ada = ADA.join(" ");

    let (mut first, _) = turn(&walls, &project, Git::Commit, &work);
    first.does(&format!("echo inside > README.md && git {ada} commit --quiet -a -m inside"));
    std::fs::write(project.0.join("README.md"), "outside\n").unwrap();
    project.git(&[&ADA[..], &["commit", "--quiet", "-a", "-m", "outside"]].concat());
    let (code, said) = first.tells(&format!("git {ada} rebase {own}"));
    assert_ne!(code, 0, "nothing was in its way: {said}");
    drop(first);
    let head = std::fs::read_to_string(project.part("shop-1").join("HEAD")).unwrap();
    assert!(!head.contains("refs/heads"), "it is on a branch: {head}");

    let (mut second, unheld) = turn(&walls, &project, Git::Commit, &work);
    assert_eq!(unheld, None);
    second.does(&format!(
        "echo both > README.md && git add README.md && GIT_EDITOR=true git {ada} rebase --continue"
    ));
    let log = project.git(&["log", "--format=%s", "-2", "lane/shop-1"]);
    assert_eq!(log.lines().collect::<Vec<_>>(), ["inside", "outside"]);
    commits(&mut second, &project, "lane/shop-1");
}

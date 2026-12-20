//! Exercise the real wrapper and command against a factory of the test's own.

use std::path::Path;

use hosting::Walls;
use hosting::terminal::{Open, Terminal};

use crate::{BINARY, Rig, soon};

async fn factory(walls: Walls) -> Rig {
    let dir = crate::scratch("terminal");
    let order = std::sync::Arc::new(journal::Order::default());
    let mut config = Rig::config(&dir, &order, "127.0.0.1:0");
    config.walls = Some(walls);
    config.user_home = Some(dir.join("home"));
    std::fs::create_dir_all(dir.join("home")).unwrap();
    std::fs::create_dir_all(dir.join("project")).unwrap();
    let node = api::Node::start(config).await.unwrap();
    Rig { url: node.url(), node: Some(node), dir, order }
}

async fn open(rig: &Rig, owner: bool) -> Result<Terminal, String> {
    let app = &rig.node.as_ref().unwrap().app;
    let identity = &app.studio.identity;
    let ada = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let person = if owner {
        ada
    } else {
        let code = identity.invite(&ada.account.principal(), None).await.unwrap();
        identity.register("nell@example.com", "Nell", "correct horse", Some(&code), true).await.unwrap()
    };
    let file = rig.dir.join("token");
    hosting::owned::write(&file, person.token.as_bytes()).unwrap();
    let project = rig.dir.join("project");
    app.hosting
        .terminal(Open {
            by: &person.account.principal(),
            project: None,
            base: &project,
            cwd: &project,
            token: &file,
            program: Path::new(BINARY),
            rows: 24,
            columns: 80,
        })
        .await
}

// A blank line dismisses the first-run prompt of a shell with a fresh home.
// A marker split in the input cannot be mistaken for the terminal's echo.
async fn answer(term: &Terminal, command: &str) -> String {
    soon("the shell's answer", async {
        term.write(format!("\n{command}\nprintf '\\nend%s\\n' here\n").as_bytes()).await.unwrap();
        let mut bytes = Vec::new();
        let mut buf = [0; 1024];
        loop {
            let n = term.read(&mut buf).await.unwrap();
            assert!(n > 0, "shell ended: {}", String::from_utf8_lossy(&bytes));
            bytes.extend_from_slice(&buf[..n]);
            let output = String::from_utf8_lossy(&bytes);
            if output.contains("endhere") {
                return output.replace('\r', "");
            }
        }
    })
    .await
}

#[tokio::test]
async fn login_shell_has_a_terminal_folder_size_and_the_openers_identity() {
    let rig = factory(Walls::Open).await;
    let mut term = open(&rig, true).await.unwrap();
    let out = answer(&term, &format!("pwd; tty; echo; stty size; {} whoami", brand::CLI)).await;
    assert!(
        out.contains(&format!("{}\n/dev/", rig.dir.join("project").canonicalize().unwrap().display())),
        "{out}"
    );
    assert!(out.contains("\n24 80\n") && out.contains("Ada (user:acct_"), "{out}");
    term.resize(38, 113).unwrap();
    let out = answer(&term, "echo; stty size").await;
    assert!(out.contains("\n38 113\n"), "{out}");
    term.write(b"exit 23\n").await.unwrap();
    assert_eq!(soon("exit", term.wait()).await.unwrap().code(), Some(23));
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn closing_reaps_the_shell_and_a_background_job_even_when_it_ignores_hangup() {
    let rig = factory(Walls::Open).await;
    let term = open(&rig, true).await.unwrap();
    let out = answer(&term, "mkfifo hold; (trap '' HUP; cat < hold) & echo $$ $! > jobs").await;
    let jobs = std::fs::read_to_string(rig.dir.join("project/jobs")).unwrap_or_else(|_| panic!("{out}"));
    let pids: Vec<u32> = jobs.split_whitespace().map(|n| n.parse().unwrap()).collect();
    assert_eq!(pids.len(), 2);
    let alive = |pid: &u32| Path::new("/proc").join(pid.to_string()).exists();
    assert!(pids.iter().all(alive));
    soon("close", term.close()).await.unwrap();
    assert!(!pids.iter().any(alive));
}

#[tokio::test]
async fn walls_off_never_opens_another_persons_terminal() {
    let rig = factory(Walls::Open).await;
    let why = open(&rig, false).await.err().expect("refused");
    assert!(why.contains("Only the owner") && why.contains("no wall"), "{why}");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_members_terminal_sees_its_token_and_project_but_not_the_owners_home() {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        eprintln!("No wall here: {why}");
        return;
    }
    let rig = factory(walls).await;
    std::fs::write(rig.dir.join("home/private"), "private").unwrap();
    let term = open(&rig, false).await.unwrap();
    let out =
        answer(&term, &format!(r#"test ! -e "$HOME/private" && touch written && {} whoami"#, brand::CLI))
            .await;
    assert!(out.contains("Nell (user:acct_"), "{out}");
    assert!(rig.dir.join("project/written").is_file());
    soon("close", term.close()).await.unwrap();
}

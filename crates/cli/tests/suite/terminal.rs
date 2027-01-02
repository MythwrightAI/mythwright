//! Exercise the real wrapper and command against a factory of the test's own.

use std::path::Path;

use hosting::Walls;
use hosting::terminal::{Open, Terminal};

use crate::{BINARY, Rig, soon};

async fn factory(walls: Walls) -> Rig {
    timed_factory(walls, None).await
}
async fn timed_factory(walls: Walls, clock: Option<kernel::ManualClock>) -> Rig {
    let dir = crate::scratch("terminal");
    let order = std::sync::Arc::new(journal::Order::default());
    let mut config = Rig::config(&dir, &order, "127.0.0.1:0");
    config.walls = Some(walls);
    if let Some(clock) = clock {
        config.clock = Some(std::sync::Arc::new(clock));
    }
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
    let giver = ada.account.principal();
    let person = if owner {
        ada
    } else {
        let code = identity.invite(&ada.account.principal(), None).await.unwrap();
        identity.register("nell@example.com", "Nell", "correct horse", Some(&code), true).await.unwrap()
    };
    if !owner {
        identity.give(&person.account.id, "shell", &giver).await.unwrap();
    }
    let person = identity.for_page(person, None).await.unwrap();
    identity.elevate_with_password(&person.token, "correct horse", None).await.unwrap();
    launch(rig, &person.token, person.page.as_deref().unwrap()).await.map_err(|err| err.message)
}

async fn launch(rig: &Rig, cookie: &str, page: &str) -> kernel::Result<Terminal> {
    let app = &rig.node.as_ref().unwrap().app;
    let project = rig.dir.join("project");
    app.hosting
        .terminal(Open {
            identity: &app.studio.identity,
            cookie,
            page,
            project: None,
            base: &project,
            cwd: &project,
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
    // Keep a copy in this test factory to prove that removing the file
    // alone isn't what stops the command working.
    let env = brand::env_var("TOKEN_FILE");
    answer(&term, &format!(r#"cp "${env}" saved"#)).await;
    let file = rig.dir.join("project/saved");
    let saved = std::fs::read_to_string(&file).unwrap();
    let identity = &rig.node.as_ref().unwrap().app.studio.identity;
    let who = identity.authenticate(&saved).await.unwrap();
    assert!(!who.can("elevated:terminal"));
    assert!(identity.elevate_owner(&saved, None).await.is_err());
    term.write(b"exit 23\n").await.unwrap();
    assert_eq!(soon("exit", term.wait()).await.unwrap().code(), Some(23));
    assert!(identity.authenticate(&saved).await.is_err());
    let ran = rig.run_with(&[(&env, file.display().to_string())], &["whoami"]).await;
    assert_ne!(ran.code, 0);
    let journal = &rig.node.as_ref().unwrap().app.journal;
    let events = journal
        .read(journal::EventQuery { topics: "terminal.*".into(), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].topic, "terminal.opened");
    assert_eq!(events[1].topic, "terminal.closed");
    assert_eq!(events[1].data["reason"], "exited");
    assert_eq!(events[0].data["terminal"], events[1].data["terminal"]);
    for event in events {
        assert_eq!(event.source.takes, Some(kernel::principal::own_by(&[&who.actor()], Some("admin"))));
        assert_eq!(event.data["walled"], false);
        let data = event.data.to_string();
        assert!(!data.contains(&saved) && !data.contains("whoami") && !data.contains("endhere"));
    }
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
    let walls = crate::system_walls();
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

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_terminal_makes_no_repository_where_its_project_has_none_and_says_so_as_it_opens() {
    let walls = crate::system_walls();
    if let Err(why) = walls.can() {
        eprintln!("No wall here: {why}");
        return;
    }
    let rig = factory(walls).await;
    let term = open(&rig, false).await.unwrap();
    let out = answer(&term, "git init --quiet . || touch refused; git init --quiet inside").await;
    assert!(out.contains("The project has no repository"), "{out}");
    let project = rig.dir.join("project");
    assert!(project.join("refused").is_file() && !kernel::git::is_repository(&project), "{out}");
    assert!(kernel::git::is_repository(&project.join("inside")), "{out}");
    soon("close", term.close()).await.unwrap();
}

#[tokio::test]
async fn even_with_walls_off_only_an_elevated_page_can_open_a_terminal() {
    let rig = factory(Walls::Open).await;
    let identity = &rig.node.as_ref().unwrap().app.studio.identity;
    let agent = identity
        .issue(people::CredentialKind::Agent, "builder", "Builder", Some(vec!["shell".into()]))
        .await
        .unwrap();
    assert!(identity.authenticate(&agent).await.unwrap().can("shell"));
    assert!(launch(&rig, &agent, "page").await.is_err());
    let ada = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let ada = identity.for_page(ada, None).await.unwrap();
    let page = ada.page.as_deref().unwrap();
    let error = launch(&rig, &ada.token, page).await.err().unwrap();
    assert_eq!(error.kind, kernel::ErrorKind::Elevate);
    assert!(error.message.contains("elevated:terminal") && error.message.contains("Confirm it's you"));
    identity.elevate_with_password(&ada.token, "correct horse", None).await.unwrap();
    assert!(launch(&rig, &ada.token, "wrong").await.is_err());
}

use serde_json::{Value, json};
use std::time::Duration;

struct Page {
    url: String,
    cookie: String,
    key: String,
    token: String,
    id: String,
}
impl Page {
    async fn new(rig: &Rig, member: bool) -> (Self, kernel::Principal) {
        let app = &rig.node.as_ref().unwrap().app;
        app.terminal_program(BINARY.into());
        rig.run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
            .await
            .ok();
        let identity = &app.studio.identity;
        let ada = identity.sign_in("ada@example.com", "correct horse").await.unwrap();
        let by = ada.account.principal();
        app.studio.projects.create("shop", None, &by).await.unwrap();
        let person = if member {
            let code = identity.invite(&by, None).await.unwrap();
            let nell = identity
                .register("nell@example.com", "Nell", "correct horse", Some(&code), true)
                .await
                .unwrap();
            identity.give(&nell.account.id, "shell", &by).await.unwrap();
            nell
        } else {
            ada
        };
        let person = identity.for_page(person, None).await.unwrap();
        identity.elevate_with_password(&person.token, "correct horse", None).await.unwrap();
        (
            Self {
                url: format!("{}/api/terminals", rig.url),
                cookie: format!("{}={}", app.place.cookie, person.token),
                key: person.page.unwrap(),
                token: person.token,
                id: person.account.id,
            },
            by,
        )
    }
    fn request(&self, post: bool, path: &str) -> reqwest::RequestBuilder {
        let url = format!("{}{path}", self.url);
        let http = crate::client();
        let req = if post { http.post(url) } else { http.get(url) };
        req.header("cookie", &self.cookie).header("x-page-key", &self.key)
    }
    async fn open(&self) -> String {
        let response = self
            .request(true, "")
            .json(&json!({"project":"shop","rows":24,"columns":80}))
            .send()
            .await
            .unwrap();
        let status = response.status();
        let result = response.json::<Value>().await.unwrap();
        assert_eq!(status, 200, "{result}");
        result["id"].as_str().unwrap().to_owned()
    }
}

#[tokio::test]
async fn one_stream_carries_two_shells_and_the_command_lists_and_closes_them() {
    let clock = kernel::ManualClock::new();
    let rig = timed_factory(Walls::Open, Some(clock.clone())).await;
    let (page, _) = Page::new(&rig, false).await;
    let mut stream = page.request(false, "/stream").send().await.unwrap().error_for_status().unwrap();
    assert_eq!(page.request(false, "/stream").send().await.unwrap().status(), 409);
    let a = page.open().await;
    let b = page.open().await;
    let list = rig.run(&["terminals"]).await.ok();
    assert!(list.contains(&a) && list.contains(&b), "{list}");
    for id in [&a, &b] {
        page.request(true, &format!("/{id}/resize"))
            .json(&json!({"rows":40,"columns":99}))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
        page.request(true, &format!("/{id}/input"))
            .body("\nprintf 'hi%s' here\n")
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
    }
    let mut data = String::new();
    soon("output from both terminals", async {
        while !data.contains(&a) || !data.contains(&b) {
            data.push_str(std::str::from_utf8(&stream.chunk().await.unwrap().unwrap()).unwrap());
        }
    })
    .await;
    rig.run(&["terminals", "close", &a]).await.ok();
    assert!(!rig.run(&["terminals"]).await.ok().contains(&a));
    clock.advance(Duration::from_secs(29 * 60));
    soon("idle warning", async {
        while !data.contains("warning") {
            data.push_str(std::str::from_utf8(&stream.chunk().await.unwrap().unwrap()).unwrap());
        }
    })
    .await;
    clock.advance(Duration::from_secs(61));
    soon("idle close", async {
        while !data.contains("\"closed\":\"idle\"") {
            data.push_str(std::str::from_utf8(&stream.chunk().await.unwrap().unwrap()).unwrap());
        }
    })
    .await;
    assert!(!rig.run(&["terminals"]).await.ok().contains(&b));
}

async fn withdraw(member: bool) {
    let walls = if member { crate::system_walls() } else { Walls::Open };
    if member && walls.can().is_err() {
        return;
    }
    let rig = factory(walls).await;
    let (page, by) = Page::new(&rig, member).await;
    let app = &rig.node.as_ref().unwrap().app;
    let mut closed = app.journal.follow_every(Default::default(), "terminal.closed");
    let id = page.open().await;
    if member {
        app.studio.identity.take(&page.id, "shell", &by).await.unwrap();
    } else {
        app.studio.identity.sign_out(&page.token).await.unwrap();
    }
    let event = soon("terminal withdrawn", closed.next()).await.unwrap();
    assert_eq!(event.data["terminal"], id);
    assert_eq!(event.data["reason"], "withdrawn");
}
#[tokio::test]
async fn signing_out_ends_a_disconnected_shell() {
    withdraw(false).await
}
#[tokio::test]
async fn taking_shell_ends_a_disconnected_shell() {
    withdraw(true).await
}

#[tokio::test]
async fn a_missing_stream_gets_only_the_grace_and_shutdown_ends_the_rest() {
    let clock = kernel::ManualClock::new();
    let mut rig = timed_factory(Walls::Open, Some(clock.clone())).await;
    let (page, _) = Page::new(&rig, false).await;
    let mut closed =
        rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "terminal.closed");
    page.open().await;
    clock.advance(Duration::from_secs(31));
    assert_eq!(soon("grace", closed.next()).await.unwrap().data["reason"], "disconnected");
    page.open().await;
    drop(closed);
    let tokens = rig.dir.join("data/run/terminal-tokens");
    assert_eq!(std::fs::read_dir(&tokens).unwrap().count(), 1);
    assert!(rig.node.take().unwrap().stop().await.is_empty());
    assert_eq!(std::fs::read_dir(tokens).unwrap().count(), 0);
}

#[tokio::test]
async fn only_the_opening_page_can_type_and_replay_the_output() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let rig = factory(Walls::Open).await;
    let (page, _) = Page::new(&rig, false).await;
    let identity = &rig.node.as_ref().unwrap().app.studio.identity;
    let second = identity.sign_in("ada@example.com", "correct horse").await.unwrap();
    let second = identity.for_page(second, Some(&page.token)).await.unwrap();
    let mut stream = page.request(false, "/stream").send().await.unwrap().error_for_status().unwrap();
    let id = page.open().await;
    let path = format!("/{id}/input");
    let other = crate::client()
        .post(format!("{}{path}", page.url))
        .header("cookie", &page.cookie)
        .header("x-page-key", second.page.unwrap());
    assert_eq!(other.body("ignored").send().await.unwrap().status(), 404);
    page.request(true, &path)
        .body("\nprintf 'replay%s' here\n")
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    async fn marker(stream: &mut reqwest::Response, replay: bool) {
        let mut data = String::new();
        let mut output = Vec::new();
        loop {
            data.push_str(std::str::from_utf8(&stream.chunk().await.unwrap().unwrap()).unwrap());
            while let Some(end) = data.find("\n\n") {
                let frame: String = data.drain(..end + 2).collect();
                if let Some(body) = frame.strip_prefix("data: ") {
                    let value: Value = serde_json::from_str(body).unwrap();
                    if let Some(encoded) = value["data"].as_str() {
                        assert_eq!(value["replay"] == true, replay);
                        output.extend(STANDARD.decode(encoded).unwrap());
                        if String::from_utf8_lossy(&output).contains("replayhere") {
                            return;
                        }
                    }
                }
            }
        }
    }
    soon("output", marker(&mut stream, false)).await;
    drop(stream);
    let mut stream = soon("reconnect", async {
        loop {
            let response = page.request(false, "/stream").send().await.unwrap();
            if response.status() != 409 {
                return response.error_for_status().unwrap();
            }
        }
    })
    .await;
    soon("replayed output", marker(&mut stream, true)).await;
    rig.run(&["terminals", "close", &id]).await.ok();
}

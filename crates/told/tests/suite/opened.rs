//! An ask of a project somebody does not open is not there for them
//! (decision 0012): of a run that waits to be let go on, of a take an
//! agent asked for and of a change of a record. They are not asked, are
//! shown none of it and decide none of it, in the words of an ask that
//! never was; and the line that told them while they opened the project
//! is hidden until they open it again.

use std::sync::Arc;

use behaviour::{Behaviour, Failed, Hears, Meta, Shipped};
use journal::Logs;
use kernel::go::Asking;
use kernel::{Error, Principal, Source};
use runner::{Apply, Engine, Registry};
use serde_json::{Value, json};
use studio::CredentialKind;
use studio::collections::Spec;
use studio::inbox::Line;
use told::goes::Going;
use told::{Ask, Asks, Came};

use crate::{Rig, agent};

const SHOP: &str = "shop";
/// An ask there never was, whose answers an ask that is hidden gives.
const NEVER: &str = "ask_never";

/// A blueprint that stands and does nothing, at one of its versions.
struct Tally(Meta);

impl Behaviour for Tally {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, _: &Value) -> Result<Value, Failed> {
        Ok(json!({ "end": "done" }))
    }
}

fn tally(version: &str) -> Arc<dyn Behaviour> {
    Arc::new(Tally(Meta {
        name: "tally".into(),
        version: version.into(),
        ends: vec!["done".into()],
        hears: vec![Hears { on: "tally.add".into(), ..Hears::default() }],
        ..Meta::default()
    }))
}

/// The rig with a shop only its owner opens, a runner, and a journal that
/// is told who opens what, as the node tells its own.
struct Shop {
    rig: Rig,
    engine: Engine,
}

impl Drop for Shop {
    fn drop(&mut self) {
        self.engine.halt();
    }
}

impl Shop {
    async fn new() -> Shop {
        let rig = Rig::new().await;
        rig.studio.projects.create("Shop", None, &rig.ada).await.unwrap();
        let opener = rig.studio.identity.opener();
        rig.journal.opened_with(journal::Opened {
            actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
            process: Arc::new(|_| None),
        });
        let logs = Logs::new(rig.dir.join("logs"));
        let engine = Engine::new(rig.journal.clone(), logs, Registry::new()).await.unwrap();
        let mut shipped = Shipped::new();
        shipped.add(tally("1"));
        shipped.add(tally("2"));
        engine.set_behaviours(Arc::new(shipped));
        Shop { rig, engine }
    }

    fn asks(&self) -> Asks {
        Asks::new(&self.rig.journal, &self.rig.studio).reading(&self.engine)
    }

    async fn opens(&self, who: &str) {
        self.rig.studio.identity.name_member(SHOP, who, &self.rig.ada).await.unwrap();
    }

    async fn leaves(&self, who: &str) {
        self.rig.studio.identity.unname_member(SHOP, who, &self.rig.ada).await.unwrap();
    }

    /// Somebody as they are let in now, opening what their rows say.
    async fn now(&self, who: &Principal) -> Principal {
        let identity = &self.rig.studio.identity;
        identity.principal_of(&identity.account(&who.id).await.unwrap())
    }

    /// Another member, who opens the shop.
    async fn joins(&self, name: &str) -> Principal {
        let (identity, email) = (&self.rig.studio.identity, format!("{name}@example.com"));
        let code = identity.invite(&self.rig.ada, Some(&email)).await.unwrap();
        let them = identity.register(&email, name, "correct horse", Some(&code), false).await;
        let them = identity.principal_of(&them.unwrap().account);
        self.opens(&them.actor()).await;
        self.now(&them).await
    }

    async fn nell(&self) -> Principal {
        self.joins("Nell").await
    }

    /// Ben, who opens the shop, and may read its records and write none.
    async fn ben(&self) -> Principal {
        reading(&self.joins("Ben").await)
    }

    /// A workspace Grace is not in.
    async fn office(&self) -> String {
        let office = self.rig.studio.workspaces.create("Office", &self.rig.ada).await.unwrap().id;
        assert!(!self.now(&self.rig.grace).await.opens.workspace_opened(&office));
        office
    }

    /// A row called Plans of `table` in `project`, with `cells`: a page's, or an ask of an agent's, say its place.
    async fn row_of(&self, (project, table): (&str, &str), cells: Value) -> String {
        let (studio, ada) = (&self.rig.studio, &self.rig.ada);
        let text = json!({ "type": "text" });
        let fields = json!({
            "title": text, "body": text, "project": text, "workspace": text, "agent_project": text,
        });
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        studio.collections.ensure(project, table, spec, None, ada).await.unwrap();
        let mut row = cells.as_object().unwrap().clone();
        row.insert("title".into(), json!("Plans"));
        studio.records.add(project, table, row, ada, None).await.unwrap().id
    }

    async fn page(&self, place: Value) -> String {
        self.row_of(("@", "topics"), place).await
    }

    /// What `row` is called now.
    async fn title(&self, row: &str) -> Value {
        self.rig.studio.collections.record(row).await.unwrap().1.data["title"].clone()
    }

    /// What asking as `by` for `row` to be called `title` came to.
    async fn titles(&self, by: &Principal, row: &str, title: &str) -> Came {
        let to = json!({ "title": title }).as_object().unwrap().clone();
        self.asks().ask(by, row, to, "", None, json!({})).await.unwrap()
    }

    /// The ask of `by`, who may not write it, for `row` to be called Ours.
    async fn ours(&self, by: &Principal, row: &str) -> Ask {
        match self.titles(by, row, "Ours").await {
            Came::Asked(ask) => ask,
            other => panic!("expected it to be asked, got {other:?}"),
        }
    }

    /// All that `who` learns of `row`, which is called Plans, by asking for
    /// a change of it, otherwise than of a number nobody has, and all that
    /// is kept and told of their asking: nothing, where they do not open its
    /// place. Asked as they are, as one who writes no record, and as one
    /// who reads none.
    async fn learnt_of(&self, who: &Principal, row: &str) -> Vec<String> {
        let who = self.now(who).await;
        let reads_nothing = Principal { scopes: Vec::new(), ..who.clone() };
        let nobodys = format!("{}-999", row.rsplit_once('-').unwrap().0);
        let mut learnt = Vec::new();
        for (held, who) in [("all", &who), ("reading", &reading(&who)), ("nothing", &reads_nothing)] {
            for to in [
                json!({ "title": "Plans" }),
                json!({ "body": "Mine" }),
                json!({ "colour": "red" }),
                json!({ "colour": null }),
                json!({}),
            ] {
                let fields = to.as_object().unwrap().clone();
                let never = self.asks().ask(who, &nobodys, fields.clone(), "", None, json!({})).await;
                let mut here = self.asks().ask(who, row, fields, "", None, json!({})).await;
                if let Err(error) = &mut here {
                    error.message = error.message.replace(row, &nobodys);
                }
                if here.as_ref().err() != Some(&never.unwrap_err()) {
                    learnt.push(format!("holding {held}, {to}: {here:?}"));
                }
            }
        }
        for topic in ["record.asked", "record.updated", "inbox.told"] {
            let said = self.rig.events(topic).await;
            learnt.extend(said.into_iter().map(|event| format!("{topic}: {}", event.data)));
        }
        learnt
    }

    /// The run `run`, started by `by`, waits to be let go on.
    async fn waits(
        &self,
        by: &Principal,
        project: Option<&str>,
        run: &str,
        under: &str,
    ) -> Result<Ask, Error> {
        let asking = Asking {
            says: "Ship the build?".into(),
            behaviour: "ship".into(),
            process: "ins_ship".into(),
            environment: under.into(),
            links: Vec::new(),
            until: self.rig.journal.now_ms() + kernel::approvals::LASTS_MS,
        };
        let going = Going {
            asker: by.clone(),
            project: project.map(str::to_string),
            run: run.into(),
            step: "approve".into(),
            doing: "1".into(),
            asking,
            to: Vec::new(),
            source: Source::actor(by.actor()),
        };
        self.asks().go(going).await
    }

    /// An agent called `name` that opens the shop and may run blueprints.
    async fn agent(&self, name: &str) -> Principal {
        let scopes = ["blueprints:run", "blueprints:read"];
        let held = Some(scopes.iter().map(|scope| scope.to_string()).collect());
        self.rig.studio.identity.issue(CredentialKind::Agent, name, name, held).await.unwrap();
        self.opens(&format!("agent:{name}")).await;
        agent(name, &scopes)
    }

    /// `applier` applies the tally, at the version before the one its name finds.
    async fn applies(&self, applier: &Principal) {
        let mut apply = Apply::new("tally@1", applier.clone());
        apply.project = Some(SHOP.into());
        apply.key = Some("count".into());
        self.engine.apply(apply).await.unwrap();
    }

    /// What an agent asking to take the tally that was applied came to.
    async fn takes(&self) -> Value {
        let helper = self.agent("helper").await;
        self.asks().take(&helper, (SHOP, "tally"), None, json!({})).await.unwrap()
    }

    /// The ask of a take of what an agent applied, which anybody who
    /// holds what that agent holds may decide.
    async fn taken(&self) -> Ask {
        let builder = self.agent("builder").await;
        self.applies(&builder).await;
        let came = self.takes().await;
        let ask = came["asked"][0]["ask"].as_str().unwrap_or_else(|| panic!("it was not asked: {came}"));
        self.asks().one(ask).await.unwrap()
    }

    /// The ask of `by` to change a row of the shop's that only the owner may change.
    async fn changes(&self, by: &Principal) -> Ask {
        let (studio, ada) = (&self.rig.studio, &self.rig.ada);
        let fields = json!({ "title": { "type": "text", "takes": "admin" } });
        let spec = Spec::read(&fields, &Value::Null, None).unwrap();
        studio.collections.ensure(SHOP, "signs", spec, None, ada).await.unwrap();
        let row = json!({ "title": "Open" }).as_object().unwrap().clone();
        let row = studio.records.add(SHOP, "signs", row, ada, None).await.unwrap().id;
        let to = json!({ "title": "Shut" }).as_object().unwrap().clone();
        match self.asks().ask(by, &row, to, "", None, json!({})).await.unwrap() {
            Came::Asked(ask) => ask,
            other => panic!("expected it to be asked, got {other:?}"),
        }
    }

    async fn lines(&self, who: &Principal) -> Vec<Line> {
        self.rig.studio.channels.inbox.list(&self.now(who).await, true).await.unwrap()
    }

    /// The words of every line of `who`'s box.
    async fn says(&self, who: &Principal) -> Vec<String> {
        self.lines(who).await.into_iter().filter_map(|line| line.says).collect()
    }

    async fn unread(&self, who: &Principal) -> u64 {
        self.rig.studio.channels.inbox.unread(&self.now(who).await).await.unwrap()
    }

    /// What each door answers `who` of the ask `id`, by the door's name.
    async fn answers(&self, who: &Principal, id: &str) -> Vec<(&'static str, Result<String, Error>)> {
        let asks = self.asks();
        vec![
            ("shown", asks.shown(who, id).await.map(|shown| shown.to_string())),
            ("withdrawn", asks.withdraw(who, id).await.map(|ask| ask.status)),
            ("declined", asks.decide(who, id, false, "").await.map(|ask| ask.status)),
            ("approved", asks.decide(who, id, true, "").await.map(|ask| ask.status)),
        ]
    }

    /// All that `who` is told of `ask` otherwise than of an ask that
    /// never was: nothing, where it is not there for them.
    async fn told_of(&self, who: &Principal, ask: &Ask) -> Vec<String> {
        let (asks, who) = (self.asks(), self.now(who).await);
        let mut told = Vec::new();
        let never = self.answers(&who, NEVER).await;
        for ((door, here), (_, never)) in self.answers(&who, &ask.id).await.into_iter().zip(never) {
            let mut here = here;
            if let Err(error) = &mut here {
                error.message = error.message.replace(&ask.id, NEVER);
            }
            if here != never || never.is_ok() {
                told.push(format!("{door}: {here:?}"));
            }
        }
        for shown in asks.listed(&who).await.unwrap() {
            told.push(format!("listed: {shown}"));
        }
        // Whoever may read no blueprint is answered nothing for a run that never was, and so for this one.
        let reads_nothing = Principal { scopes: Vec::new(), ..who.clone() };
        for who in [&who, &reads_nothing] {
            let of_run = asks.of_run(who, &ask.record).await;
            if of_run != Ok(Vec::new()) {
                told.push(format!("of its run: {of_run:?}"));
            }
        }
        let status = asks.one(&ask.id).await.unwrap().status;
        if status != "waiting" {
            told.push(format!("it is {status} now"));
        }
        told
    }
}

/// `who`, reading records and writing none.
fn reading(who: &Principal) -> Principal {
    let mut scopes = who.scopes.clone();
    scopes.retain(|scope| scope != "records");
    scopes.push("records:read".into());
    Principal { scopes, ..who.clone() }
}

fn nothing() -> Vec<String> {
    Vec::new()
}

#[tokio::test]
async fn a_run_of_a_project_somebody_does_not_open_asks_them_nothing_and_is_not_there_for_them() {
    let shop = Shop::new().await;
    let nell = shop.nell().await;
    let ask = shop.waits(&shop.rig.ada, Some(SHOP), "run_1", "").await.unwrap();
    let grace = &shop.rig.grace;
    let mut told = shop.told_of(grace, &ask).await;
    told.extend(shop.says(grace).await);
    assert_eq!((told, ask.named), (nothing(), vec![nell.actor()]));
}

#[tokio::test]
async fn a_take_in_a_project_somebody_does_not_open_asks_them_nothing_and_is_not_there_for_them() {
    let shop = Shop::new().await;
    let nell = shop.nell().await;
    let ask = shop.taken().await;
    let grace = &shop.rig.grace;
    let mut told = shop.told_of(grace, &ask).await;
    told.extend(shop.says(grace).await);
    let (mut named, mut may) = (ask.named, vec![shop.rig.ada.actor(), nell.actor()]);
    named.sort();
    may.sort();
    assert_eq!((told, named), (nothing(), may));
}

#[tokio::test]
async fn a_change_in_a_project_somebody_does_not_open_is_not_there_for_them_its_asker_among_them() {
    let shop = Shop::new().await;
    let grace = shop.rig.grace.clone();
    shop.opens(&grace.actor()).await;
    let ask = shop.changes(&shop.now(&grace).await).await;
    assert_eq!(ask.named, [shop.rig.ada.actor()]);
    shop.leaves(&grace.actor()).await;
    assert_eq!(shop.told_of(&grace, &ask).await, nothing());
    // Hers to withdraw again once she opens the shop.
    shop.opens(&grace.actor()).await;
    let back = shop.asks().withdraw(&shop.now(&grace).await, &ask.id).await.unwrap();
    assert_eq!(back.status, "withdrawn");
}

/// Grace is asked while she opens the shop; then she leaves it, and comes back.
async fn hidden_and_back(shop: &Shop, ask: &Ask) {
    let (inbox, grace) = (&shop.rig.studio.channels.inbox, shop.rig.grace.clone());
    assert!(ask.named.contains(&grace.actor()), "{ask:?}");
    let before = shop.lines(&grace).await;
    assert_eq!((before.len(), shop.unread(&grace).await), (1, 1));
    let shown = shop.asks().shown(&shop.now(&grace).await, &ask.id).await.unwrap();
    assert_eq!(shown["may"], true, "{shown}");
    assert_eq!(shop.asks().listed(&shop.now(&grace).await).await.unwrap(), std::slice::from_ref(&shown));

    shop.leaves(&grace.actor()).await;
    let mut told = shop.told_of(&grace, ask).await;
    told.extend(shop.says(&grace).await);
    let one = inbox.one(&shop.now(&grace).await, &before[0].id).await;
    let gone = Error::not_found(format!("there is no line `{}` in your inbox", before[0].id));
    assert_eq!((told, shop.unread(&grace).await, one), (nothing(), 0, Err(gone)));

    shop.opens(&grace.actor()).await;
    assert_eq!((shop.lines(&grace).await, shop.unread(&grace).await), (before, 1));
    assert_eq!(shop.asks().shown(&shop.now(&grace).await, &ask.id).await.unwrap(), shown);
    let decided = shop.asks().decide(&shop.now(&grace).await, &ask.id, true, "").await.unwrap();
    assert_eq!(decided.status, "approved");
}

#[tokio::test]
async fn a_line_about_a_waiting_run_is_hidden_with_its_project_and_is_there_again_as_it_was() {
    let shop = Shop::new().await;
    shop.opens(&shop.rig.grace.actor()).await;
    let ask = shop.waits(&shop.rig.ada, Some(SHOP), "run_1", "").await.unwrap();
    hidden_and_back(&shop, &ask).await;
}

#[tokio::test]
async fn a_line_about_a_take_is_hidden_with_its_project_and_is_there_again_as_it_was() {
    let shop = Shop::new().await;
    shop.opens(&shop.rig.grace.actor()).await;
    let ask = shop.taken().await;
    hidden_and_back(&shop, &ask).await;
}

#[tokio::test]
async fn an_ask_decided_while_its_project_is_closed_to_somebody_puts_their_line_away_and_says_nothing() {
    let shop = Shop::new().await;
    let nell = shop.nell().await;
    let grace = shop.rig.grace.clone();
    shop.opens(&grace.actor()).await;
    let ask = shop.waits(&shop.rig.ada, Some(SHOP), "run_1", "").await.unwrap();
    assert_eq!(shop.unread(&grace).await, 1);
    shop.leaves(&grace.actor()).await;
    shop.asks().decide(&nell, &ask.id, true, "").await.unwrap();
    let away = shop.rig.events("inbox.away").await;
    let owners: Vec<&str> = away.iter().filter_map(|event| event.data["owner"].as_str()).collect();
    assert_eq!(owners, [nell.actor()], "nothing is said of a line that is hidden");
    shop.opens(&grace.actor()).await;
    assert_eq!(shop.unread(&grace).await, 0);
    assert!(shop.lines(&grace).await[0].away.is_some(), "it waits on her no more");
}

#[tokio::test]
async fn where_the_only_person_who_may_approve_does_not_open_the_project_the_run_is_refused_naming_nobody() {
    let shop = Shop::new().await;
    let (ada, grace) = (shop.rig.ada.clone(), shop.rig.grace.clone());
    let source = || Source::actor(ada.actor());
    shop.engine.make_environment(SHOP, "prod", &ada, source()).await.unwrap();
    let rule = vec![grace.actor()];
    let change = |environment: &mut environments::project::Environment| {
        environment.rules.approve = rule;
        Ok(environments::project::Changed { rules: true, ..Default::default() })
    };
    shop.engine.change_environment(SHOP, "prod", change, &ada, source()).await.unwrap();
    for under in ["", "prod"] {
        let refused = shop.waits(&ada, Some(SHOP), "run_1", under).await.err();
        let refused = refused.unwrap_or_else(|| panic!("a run under `{under}` was asked of somebody"));
        assert_eq!(refused.kind, kernel::ErrorKind::Denied, "{refused:?}");
        assert!(refused.message.starts_with("nobody here may let this run go on"), "{refused:?}");
        for name in ["Grace", "grace", "Ada", &grace.id, &ada.id] {
            assert!(!refused.message.contains(name), "{refused:?}");
        }
    }
    assert!(shop.rig.events("project.approval.asked").await.is_empty());
    // Whom the environment names is asked as soon as they open the project.
    shop.opens(&grace.actor()).await;
    let ask = shop.waits(&ada, Some(SHOP), "run_1", "prod").await.unwrap();
    assert_eq!(ask.named, [grace.actor()]);
}

#[tokio::test]
async fn a_take_of_what_somebody_applied_who_no_longer_opens_the_project_is_not_asked_and_names_nobody() {
    let shop = Shop::new().await;
    let grace = shop.rig.grace.clone();
    shop.opens(&grace.actor()).await;
    shop.applies(&shop.now(&grace).await).await;
    shop.leaves(&grace.actor()).await;
    let came = shop.takes().await;
    assert_eq!(came["asked"], json!([]), "{came}");
    let why = came["left"][0]["why"].as_str().unwrap();
    assert!(why.contains("is not asked") && !why.contains("Grace") && !why.contains(&grace.id), "{why}");
    assert!(shop.lines(&grace).await.is_empty());
}

#[tokio::test]
async fn a_run_of_no_project_the_owner_and_whoever_opens_it_by_a_group_are_asked_as_before() {
    let shop = Shop::new().await;
    let (ada, grace) = (shop.rig.ada.clone(), shop.rig.grace.clone());
    // The factory's own run: Grace opens no project, and is asked and decides.
    let ask = shop.waits(&ada, None, "run_own", "").await.unwrap();
    assert_eq!((ask.named.clone(), shop.unread(&grace).await), (vec![grace.actor()], 1));
    assert_eq!(shop.lines(&grace).await[0].project, None);
    assert_eq!(shop.asks().of_run(&shop.now(&grace).await, "run_own").await.unwrap().len(), 1);
    let decided = shop.asks().decide(&shop.now(&grace).await, &ask.id, true, "").await.unwrap();
    assert_eq!(decided.status, "approved");

    // Opened by a group she is in, the shop's runs ask her, and she decides.
    let identity = &shop.rig.studio.identity;
    let group = identity.make_group("crew", &[], &ada).await.unwrap();
    identity.join_group(&group.id, &grace.actor(), &ada).await.unwrap();
    shop.opens(&format!("group:{}", group.id)).await;
    let ask = shop.waits(&ada, Some(SHOP), "run_1", "").await.unwrap();
    assert_eq!(ask.named, [grace.actor()]);
    let decided = shop.asks().decide(&shop.now(&grace).await, &ask.id, false, "not yet").await.unwrap();
    assert_eq!(decided.status, "declined");

    // The owner opens every project by role: named on none, asked, and lets Grace's run go on.
    let ask = shop.waits(&shop.now(&grace).await, Some(SHOP), "run_2", "").await.unwrap();
    assert_eq!(ask.named, [ada.actor()]);
    assert_eq!(shop.asks().decide(&ada, &ask.id, true, "").await.unwrap().status, "approved");
}

#[tokio::test]
async fn an_asker_who_left_the_project_is_told_nothing_of_the_answer() {
    let shop = Shop::new().await;
    let (ada, grace) = (shop.rig.ada.clone(), shop.rig.grace.clone());
    shop.opens(&grace.actor()).await;
    let ask = shop.changes(&shop.now(&grace).await).await;
    shop.leaves(&grace.actor()).await;
    shop.asks().decide(&ada, &ask.id, false, "keep it open").await.unwrap();
    let while_away = shop.says(&grace).await;
    // What was said meanwhile is not told once she is back, nor by a start.
    shop.opens(&grace.actor()).await;
    shop.asks().settle().await.unwrap();
    assert_eq!((while_away, shop.says(&grace).await), (nothing(), nothing()));
    // One who opens it is told, as before.
    let ask = shop.changes(&shop.now(&grace).await).await;
    shop.asks().decide(&ada, &ask.id, false, "keep it open").await.unwrap();
    let says = format!("Ada declined your change of {}: keep it open.", ask.record);
    assert_eq!(shop.says(&grace).await, [says]);
}

#[tokio::test]
async fn asking_about_a_page_somebody_does_not_open_answers_as_a_number_nobody_has() {
    let shop = Shop::new().await;
    let page = shop.page(json!({ "project": SHOP })).await;
    assert_eq!(shop.learnt_of(&shop.rig.grace, &page).await, nothing());
    assert_eq!(shop.title(&page).await, "Plans");
}

#[tokio::test]
async fn asking_about_a_page_of_a_workspace_somebody_is_not_shown_answers_as_a_number_nobody_has() {
    let shop = Shop::new().await;
    let page = shop.page(json!({ "workspace": shop.office().await })).await;
    assert_eq!(shop.learnt_of(&shop.rig.grace, &page).await, nothing());
}

#[tokio::test]
async fn asking_about_an_ask_of_an_agent_somebody_does_not_open_answers_as_a_number_nobody_has() {
    let shop = Shop::new().await;
    // Held by where it was asked, and by the project of the agent asked.
    for place in [json!({ "project": SHOP }), json!({ "project": "@", "agent_project": SHOP })] {
        let row = shop.row_of(("@", "agent-requests"), place).await;
        assert_eq!(shop.learnt_of(&shop.rig.grace, &row).await, nothing());
    }
}

#[tokio::test]
async fn asking_about_a_row_of_a_project_somebody_does_not_open_answers_as_a_number_nobody_has() {
    let shop = Shop::new().await;
    let row = shop.row_of((SHOP, "signs"), json!({})).await;
    assert_eq!(shop.learnt_of(&shop.rig.grace, &row).await, nothing());
}

/// Ben asks for a change of `page`, which Grace does not open: Ada alone is told and decides.
async fn asked_of_ada_alone(shop: &Shop, ben: &Principal, page: &str) {
    let (ada, grace) = (&shop.rig.ada, &shop.rig.grace);
    let ask = shop.ours(ben, page).await;
    let mut told = shop.told_of(grace, &ask).await;
    told.extend(shop.says(grace).await);
    assert_eq!((told, ask.named), (nothing(), vec![ada.actor()]));
    assert_eq!(shop.unread(ada).await, 1);
    assert_eq!(shop.asks().decide(ada, &ask.id, true, "").await.unwrap().status, "approved");
    assert_eq!(shop.title(page).await, "Ours");
}

#[tokio::test]
async fn a_change_asked_of_a_page_is_told_to_and_decided_by_those_alone_who_open_its_project() {
    let shop = Shop::new().await;
    let ben = shop.ben().await;
    let page = shop.page(json!({ "project": SHOP })).await;
    asked_of_ada_alone(&shop, &ben, &page).await;
}

#[tokio::test]
async fn a_change_asked_of_a_workspaces_page_is_told_to_and_decided_by_those_alone_who_are_shown_it() {
    let shop = Shop::new().await;
    let (ben, office) = (shop.ben().await, shop.office().await);
    let named = studio::membered::Reach::Named;
    shop.rig.studio.identity.put_member(&office, &ben.actor(), named, &shop.rig.ada).await.unwrap();
    let page = shop.page(json!({ "workspace": office })).await;
    asked_of_ada_alone(&shop, &reading(&shop.now(&ben).await), &page).await;
}

#[tokio::test]
async fn a_line_about_a_page_is_hidden_with_the_pages_project_and_is_there_again_as_it_was() {
    let shop = Shop::new().await;
    let ben = shop.ben().await;
    shop.opens(&shop.rig.grace.actor()).await;
    let page = shop.page(json!({ "project": SHOP })).await;
    let ask = shop.ours(&ben, &page).await;
    hidden_and_back(&shop, &ask).await;
}

impl Shop {
    /// A second project, which Ben and Grace open.
    async fn yard(&self, ben: &Principal) {
        self.rig.studio.projects.create("Yard", None, &self.rig.ada).await.unwrap();
        for who in [ben, &self.rig.grace] {
            self.rig.studio.identity.name_member("yard", &who.actor(), &self.rig.ada).await.unwrap();
        }
    }

    /// An ask of an agent's, of `place`, asked to be called otherwise by Ben, who is let in where it is.
    async fn of_an_agent(&self, ben: &Principal, place: Value) -> Ask {
        let row = self.row_of(("@", "agent-requests"), place).await;
        self.ours(&reading(&self.now(ben).await), &row).await
    }
}

#[tokio::test]
async fn a_line_about_an_ask_of_an_agent_is_hidden_with_the_agents_project_and_is_there_again_as_it_was() {
    // Asked at no place that says a project of its own, and in another project than the agent's.
    for place in [
        json!({ "project": "@", "agent_project": SHOP }),
        json!({ "project": "yard", "agent_project": SHOP }),
        json!({ "project": SHOP, "agent_project": "yard" }),
        json!({ "project": SHOP, "agent_project": SHOP }),
    ] {
        let shop = Shop::new().await;
        let ben = shop.ben().await;
        shop.yard(&ben).await;
        shop.opens(&shop.rig.grace.actor()).await;
        let ask = shop.of_an_agent(&ben, place).await;
        hidden_and_back(&shop, &ask).await;
    }
}

#[tokio::test]
async fn a_line_about_an_ask_of_an_agent_made_in_a_workspace_is_hidden_with_the_workspace_too() {
    let shop = Shop::new().await;
    let (ada, grace, office) = (shop.rig.ada.clone(), shop.rig.grace.clone(), shop.office().await);
    let ben = shop.ben().await;
    let identity = &shop.rig.studio.identity;
    for who in [&ben, &grace] {
        identity.put_member(&office, &who.actor(), studio::membered::Reach::Named, &ada).await.unwrap();
    }
    shop.opens(&grace.actor()).await;
    shop.of_an_agent(&ben, json!({ "workspace": office, "agent_project": SHOP })).await;
    assert_eq!((shop.lines(&grace).await.len(), shop.unread(&grace).await), (1, 1));
    identity.take_member(&office, &grace.actor(), &ada).await.unwrap();
    assert_eq!((shop.says(&grace).await, shop.unread(&grace).await), (nothing(), 0));
    identity.put_member(&office, &grace.actor(), studio::membered::Reach::Named, &ada).await.unwrap();
    assert_eq!((shop.lines(&grace).await.len(), shop.unread(&grace).await), (1, 1));
}

#[tokio::test]
async fn the_answer_to_an_ask_about_an_agents_is_hidden_with_either_project_and_not_told_to_whoever_left_one()
{
    let shop = Shop::new().await;
    let (ada, ben) = (shop.rig.ada.clone(), shop.ben().await);
    let identity = &shop.rig.studio.identity;
    shop.yard(&ben).await;
    let place = json!({ "project": "yard", "agent_project": SHOP });
    let ask = shop.of_an_agent(&ben, place.clone()).await;
    shop.asks().decide(&ada, &ask.id, false, "").await.unwrap();
    let told = shop.lines(&ben).await;
    assert_eq!((told.len(), shop.unread(&ben).await), (1, 1));
    // What a line is held to is nothing it is handed out with but its project.
    let handed = serde_json::to_value(&told[0]).unwrap();
    assert!(!handed.to_string().contains("held"), "{handed}");
    for project in [SHOP, "yard"] {
        identity.unname_member(project, &ben.actor(), &ada).await.unwrap();
        assert_eq!((shop.says(&ben).await, shop.unread(&ben).await), (nothing(), 0), "{project}");
        identity.name_member(project, &ben.actor(), &ada).await.unwrap();
        assert_eq!(shop.lines(&ben).await, told, "{project}");
    }
    // Answered while the asker is out of either, it is not told them, nor once they are back.
    for project in [SHOP, "yard"] {
        let ask = shop.of_an_agent(&ben, place.clone()).await;
        identity.unname_member(project, &ben.actor(), &ada).await.unwrap();
        shop.asks().decide(&ada, &ask.id, false, "").await.unwrap();
        identity.name_member(project, &ben.actor(), &ada).await.unwrap();
        assert_eq!(shop.lines(&ben).await.len(), 1, "{project}");
    }
}

#[tokio::test]
async fn an_ask_of_a_page_since_taken_away_is_not_there_for_whoever_did_not_open_it() {
    let shop = Shop::new().await;
    let ben = shop.ben().await;
    let page = shop.page(json!({ "project": SHOP })).await;
    let ask = shop.ours(&ben, &page).await;
    shop.rig.studio.records.remove(&page, &shop.rig.ada, None).await.unwrap();
    assert_eq!(shop.told_of(&shop.rig.grace, &ask).await, nothing());
    assert_eq!(shop.asks().decide(&shop.rig.ada, &ask.id, true, "").await.unwrap().status, "stale");
}

#[tokio::test]
async fn a_change_is_not_made_as_an_asker_who_no_longer_opens_the_page_and_may_be_declined() {
    let shop = Shop::new().await;
    let (ada, ben) = (shop.rig.ada.clone(), shop.ben().await);
    let page = shop.page(json!({ "project": SHOP })).await;
    let ask = shop.ours(&ben, &page).await;
    shop.leaves(&ben.actor()).await;
    let refused = shop.asks().decide(&ada, &ask.id, true, "").await.err();
    assert_eq!(shop.title(&page).await, "Plans", "{refused:?}");
    let refused = refused.expect("a change made as nobody");
    assert_eq!(refused.kind, kernel::ErrorKind::Conflict, "{refused:?}");
    assert!(refused.message.starts_with("Ben does not open"), "{refused:?}");
    assert_eq!(shop.told_of(&ben, &ask).await, nothing());
    assert_eq!(shop.asks().decide(&ada, &ask.id, false, "").await.unwrap().status, "declined");
    assert_eq!(shop.says(&ben).await, nothing());
}

#[tokio::test]
async fn a_page_of_the_factory_and_one_of_a_project_somebody_opens_are_asked_about_as_before() {
    let shop = Shop::new().await;
    let ada = shop.rig.ada.clone();
    shop.opens(&shop.rig.grace.actor()).await;
    let grace = shop.now(&shop.rig.grace).await;
    for place in [json!({ "project": "@" }), json!({ "project": SHOP })] {
        let page = shop.page(place).await;
        let same = shop.titles(&grace, &page, "Plans").await;
        assert!(matches!(same, Came::Nothing(_)), "{same:?}");
        assert_eq!(shop.ours(&reading(&grace), &page).await.named, [ada.actor()]);
        let made = shop.titles(&grace, &page, "Mine").await;
        assert!(matches!(made, Came::Made(_)), "{made:?}");
        assert_eq!(shop.title(&page).await, "Mine");
    }
    // One that says no place is the owner's alone, by this door as by the page's own.
    let page = shop.page(json!({})).await;
    let made = shop.titles(&ada, &page, "Mine").await;
    assert!(matches!(made, Came::Made(_)), "{made:?}");
}

#[tokio::test]
async fn a_take_begun_by_somebody_who_does_not_open_the_project_answers_as_one_of_no_such_project() {
    let shop = Shop::new().await;
    let builder = shop.agent("builder").await;
    shop.applies(&builder).await;
    let grace = shop.now(&shop.rig.grace).await;
    let scout = agent("scout", &["blueprints:run", "blueprints:read"]);
    let scout = Principal { opens: kernel::Opens::nothing(), ..scout };
    for who in [&scout, &grace] {
        for project in [SHOP, "never"] {
            let came = shop.asks().take(who, (project, "tally"), None, json!({})).await;
            let none = Error::not_found(format!("there is no project `{project}`"));
            assert_eq!(came, Err(none), "{}", who.name);
        }
    }
    assert!(shop.rig.events("blueprint.take.asked").await.is_empty());
    // What runs was left as it was, for whoever opens the shop to take.
    let came = shop.asks().take(&shop.rig.ada, (SHOP, "tally"), None, json!({})).await.unwrap();
    assert_eq!(came["instances"].as_array().unwrap().len(), 1, "{came}");
}

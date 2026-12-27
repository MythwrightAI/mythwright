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
    async fn nell(&self) -> Principal {
        let identity = &self.rig.studio.identity;
        let code = identity.invite(&self.rig.ada, Some("nell@example.com")).await.unwrap();
        let nell = identity.register("nell@example.com", "Nell", "correct horse", Some(&code), false).await;
        let nell = identity.principal_of(&nell.unwrap().account);
        self.opens(&nell.actor()).await;
        self.now(&nell).await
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

    /// What an agent asking to take the tally `applier` applied came to.
    async fn takes(&self, applier: &Principal) -> Value {
        let mut apply = Apply::new("tally@1", applier.clone());
        apply.project = Some(SHOP.into());
        apply.key = Some("count".into());
        self.engine.apply(apply).await.unwrap();
        let helper = self.agent("helper").await;
        self.asks().take(&helper, (SHOP, "tally"), None, json!({})).await.unwrap()
    }

    /// The ask of a take of what an agent applied, which anybody who
    /// holds what that agent holds may decide.
    async fn taken(&self) -> Ask {
        let builder = self.agent("builder").await;
        let came = self.takes(&builder).await;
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
    let applier = shop.now(&grace).await;
    shop.leaves(&grace.actor()).await;
    let came = shop.takes(&applier).await;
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

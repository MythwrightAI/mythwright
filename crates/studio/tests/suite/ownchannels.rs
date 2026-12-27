//! The inbox and following of somebody who does not open the workspace a channel is the own of: told, shown and counted
//! nothing of it, and as it all was once they open it again (`talk::box_access`). A project's channel is held to the
//! same by `inbox`.

use std::sync::Arc;

use kernel::{Opens, Principal, following::Often};
use studio::Belongs;
use studio::membered::Reach;
use talk::following::{Follow, May, Pended, Setting, Told};
use talk::inbox::{Kind, Line, Tell};
use talk::invited::Invited;

use crate::{Rig, ada, own};

/// Nell, a member of the workspace `lab` and no more than that, and a channel of its own.
async fn lab() -> (Rig, Principal, String) {
    let rig = Rig::new().await;
    let studio = &rig.studio;
    studio.identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    for name in ["Home", "Lab"] {
        studio.workspaces.create(name, &ada()).await.unwrap();
    }
    let invite = studio.identity.invite(&ada(), None).await.unwrap();
    let nell = studio.identity.register("nell@example.com", "Nell", "correct horse", Some(&invite), true);
    let nell = nell.await.unwrap().account.principal();
    let opener = studio.identity.opener();
    rig.journal.opened_with(journal::Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(|_| None),
    });
    let channel = studio.channels.create("lab-talk", None, "", &ada()).await.unwrap();
    let channel =
        studio.workspaces.place_channel(&channel.id, Belongs::Workspace("lab"), &ada()).await.unwrap();
    studio.channels.choose_notice(&nell, "following", None, false, Some(true)).await.unwrap();
    enter(&rig, &nell).await;
    (rig, nell, channel.id)
}

async fn enter(rig: &Rig, nell: &Principal) {
    rig.studio.identity.put_member("lab", &nell.actor(), Reach::Whole, &ada()).await.unwrap();
    assert!(rig.journal.opens_now(&nell.actor()).unwrap().workspace_opened("lab"));
}

async fn leave(rig: &Rig, nell: &Principal) {
    rig.studio.identity.take_member("lab", &nell.actor(), &ada()).await.unwrap();
    assert!(!rig.journal.opens_now(&nell.actor()).unwrap().workspace_opened("lab"));
}

async fn follow(rig: &Rig, nell: &Principal, channel: &str, often: Often) -> Follow {
    let setting = Setting { pages: false, often, at: "09:00".into() };
    rig.studio.channels.follow(nell, "channel", channel, setting).await.unwrap()
}

/// Nell as a request of hers is asked: opening what she opens now.
fn asking(rig: &Rig, nell: &Principal) -> Principal {
    Principal { opens: rig.journal.opens_now(&nell.actor()).unwrap(), ..nell.clone() }
}

fn anybody() -> Arc<May> {
    Arc::new(|_, _, _, _| true)
}

/// Whoever follows the channel is told of a message there: how many were.
async fn spoken(rig: &Rig, channel: &str, seq: u64) -> usize {
    let at = rig.journal.now_ms();
    let pended = Pended {
        seq,
        record: format!("msg_{seq}"),
        noun: "message".into(),
        verb: "said".into(),
        topic: "channel.message".into(),
        takes: None,
        from: ada().actor(),
        at,
    };
    let things = vec![("channel".into(), channel.into(), "#lab-talk".into())];
    let told = Told { things, pended, by: ada().actor(), ts: at };
    rig.studio.channels.tell_things(told, anybody(), None).await.unwrap()
}

/// A question of a message there answered, as whoever asked it is told.
async fn answered(rig: &Rig, nell: &Principal, channel: &str, question: &str) -> Option<Line> {
    let mut tell = Tell::named(&nell.actor(), question, channel, &ada().actor());
    (tell.kind, tell.why, tell.says) =
        (Kind::Decided, "message".into(), Some("Ada answered: the medlar".into()));
    rig.studio.channels.inbox.tell(tell).await.unwrap()
}

/// A line of each kind that opens the channel: followed, named there, replied to, and a question answered.
async fn told_of_all(rig: &Rig, nell: &Principal, channel: &str) -> Vec<Line> {
    let channels = &rig.studio.channels;
    follow(rig, nell, channel, Often::Once).await;
    assert_eq!(spoken(rig, channel, 1).await, 1);
    channels.post(channel, &ada(), "@nell the medlar ledger", None).await.unwrap();
    let hers = channels.post(channel, &asking(rig, nell), "which one?", None).await.unwrap();
    channels.post(channel, &ada(), "the second", Some(&hers.id)).await.unwrap();
    answered(rig, nell, channel, "msg_asked#which").await.expect("told");
    let lines = channels.inbox.list(nell, true).await.unwrap();
    let mut kinds: Vec<(&str, &str)> =
        lines.iter().map(|line| (line.kind.as_str(), line.why.as_str())).collect();
    kinds.sort_unstable();
    assert_eq!(
        kinds,
        [("decided", "message"), ("following", "follows"), ("named", "named"), ("named", "replied")]
    );
    lines
}

/// Nothing of `lines` is there for Nell: not listed, counted, opened, saved, marked read or gone into.
async fn hidden(rig: &Rig, nell: &Principal, lines: &[Line]) {
    let (channels, inbox) = (&rig.studio.channels, &rig.studio.channels.inbox);
    let listed: Vec<String> = inbox
        .list(nell, true)
        .await
        .unwrap()
        .iter()
        .map(|line| format!("{} {}", line.kind.as_str(), line.why))
        .collect();
    assert_eq!(listed, Vec::<String>::new(), "listed");
    assert_eq!(inbox.unread(nell).await.unwrap(), 0, "counted");
    for line in lines {
        let absent = format!("there is no line `{}` in your inbox", line.id);
        let said = [
            inbox.one(nell, &line.id).await.unwrap_err(),
            inbox.read(nell, &line.id).await.unwrap_err(),
            inbox.away(nell, &line.id).await.unwrap_err(),
            channels.save(&line.id, nell).await.unwrap_err(),
            channels.changes_of(nell, &line.id).await.unwrap_err(),
        ];
        assert_eq!(said.map(|refused| refused.message), [(); 5].map(|()| absent.clone()), "{line:?}");
    }
    assert_eq!(inbox.read_in(nell, None).await.unwrap(), 0, "marked read with all the rest");
    assert!(channels.following(nell).await.unwrap().is_empty(), "listed as followed");
}

#[tokio::test]
async fn somebody_who_leaves_a_workspace_is_shown_no_line_of_its_channels_until_they_open_it_again() {
    let (rig, nell, channel) = lab().await;
    let channels = &rig.studio.channels;
    let before = told_of_all(&rig, &nell, &channel).await;
    let unread = channels.inbox.unread(&nell).await.unwrap();
    let following = channels.following(&nell).await.unwrap();
    assert_eq!((unread, following.len()), (4, 1));
    leave(&rig, &nell).await;
    hidden(&rig, &nell, &before).await;
    enter(&rig, &nell).await;
    assert_eq!(channels.inbox.list(&nell, true).await.unwrap(), before, "as they were");
    assert_eq!(channels.inbox.unread(&nell).await.unwrap(), unread);
    assert_eq!(channels.following(&nell).await.unwrap(), following);
}

#[tokio::test]
async fn what_is_said_in_a_workspaces_channel_while_somebody_is_out_of_it_is_never_told_them() {
    let (rig, nell, channel) = lab().await;
    let channels = &rig.studio.channels;
    let before = told_of_all(&rig, &nell, &channel).await;
    let hers = before.iter().find(|line| line.why == "replied").unwrap().about.clone();
    leave(&rig, &nell).await;
    assert_eq!(spoken(&rig, &channel, 2).await, 0, "a follower");
    channels.post(&channel, &ada(), "@nell the quince ledger", None).await.unwrap();
    channels.post(&channel, &ada(), "and the third", Some(&hers)).await.unwrap();
    assert_eq!(answered(&rig, &nell, &channel, "msg_later#which").await, None);
    hidden(&rig, &nell, &before).await;
    enter(&rig, &nell).await;
    assert_eq!(channels.inbox.list(&nell, true).await.unwrap(), before);
}

#[tokio::test]
async fn a_digest_of_a_workspaces_channel_that_waits_as_somebody_leaves_it_tells_nothing() {
    let (rig, nell, channel) = lab().await;
    let channels = &rig.studio.channels;
    follow(&rig, &nell, &channel, Often::Hourly).await;
    assert_eq!(spoken(&rig, &channel, 1).await, 1);
    let (follow, at) = channels.waiting().await.unwrap().pop().unwrap();
    leave(&rig, &nell).await;
    let digest = channels.digest(follow, at + 1, "#lab-talk".into(), anybody()).await.unwrap();
    assert_eq!(digest, None);
    enter(&rig, &nell).await;
    assert!(channels.waiting().await.unwrap().is_empty(), "nor later");
    assert!(channels.inbox.list(&nell, true).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_projects_channel_moved_where_its_follower_does_not_open_is_hidden_and_moved_back_is_there() {
    let (rig, nell, channel) = lab().await;
    let studio = &rig.studio;
    studio.projects.create("Shop", None, &ada()).await.unwrap();
    studio.identity.name_member("shop", &nell.actor(), &ada()).await.unwrap();
    studio.workspaces.place_channel(&channel, Belongs::Project("shop"), &ada()).await.unwrap();
    leave(&rig, &nell).await;
    let before = told_of_all(&rig, &nell, &channel).await;
    studio.workspaces.place_channel(&channel, Belongs::Workspace("lab"), &ada()).await.unwrap();
    hidden(&rig, &nell, &before).await;
    studio.workspaces.place_channel(&channel, Belongs::Project("shop"), &ada()).await.unwrap();
    assert_eq!(studio.channels.inbox.list(&nell, true).await.unwrap(), before);
}

#[tokio::test]
async fn whoever_opens_the_workspace_through_a_group_and_its_owner_go_on_being_told() {
    let (rig, nell, channel) = lab().await;
    let people = &rig.studio.identity;
    let before = told_of_all(&rig, &nell, &channel).await;
    let group = people.make_group("crew", &[], &ada()).await.unwrap();
    people.join_group(&group.id, &nell.actor(), &ada()).await.unwrap();
    people.put_member("lab", &format!("group:{}", group.id), Reach::Whole, &ada()).await.unwrap();
    people.take_member("lab", &nell.actor(), &ada()).await.unwrap();
    assert_eq!(rig.studio.channels.inbox.list(&nell, true).await.unwrap(), before);
    let owner = people.owner().await.unwrap().unwrap();
    let owner = people.account(owner.strip_prefix("user:").unwrap()).await.unwrap().principal();
    rig.studio.channels.choose_notice(&owner, "following", None, false, Some(true)).await.unwrap();
    follow(&rig, &owner, &channel, Often::Once).await;
    assert_eq!(spoken(&rig, &channel, 2).await, 2);
}

#[tokio::test]
async fn a_conversation_is_its_peoples_from_the_write_that_begins_it_whatever_workspace_they_open() {
    let (rig, nell, _) = lab().await;
    leave(&rig, &nell).await;
    let channels = &rig.studio.channels;
    let with = [talk::Member::new(nell.actor(), "Nell")];
    let asked = talk::Conversing { subject: "", text: "a quince for you", people: &with, agents: &[] };
    let (conversation, _) = channels.converse(asked, &ada()).await.unwrap();
    let lines = channels.inbox.list(&nell, true).await.unwrap();
    assert_eq!(
        lines.iter().map(|line| (line.kind, &line.place)).collect::<Vec<_>>(),
        [(Kind::Message, &conversation.id)]
    );
    // Told as it began, with the line counted already.
    let told = rig.events("inbox.told").await;
    assert_eq!(
        (&told.last().unwrap().data["place"], &told.last().unwrap().data["unread"]),
        (&conversation.id.into(), &1.into())
    );
}

/// Nell added to `channel`, or asked first.
async fn invite(rig: &Rig, nell: &Principal, channel: &str) -> Invited {
    let owner = rig.studio.identity.owner().await.unwrap().unwrap();
    let owner = rig.studio.identity.account(owner.strip_prefix("user:").unwrap()).await.unwrap().principal();
    rig.studio.channels.invite(&own(), channel, &nell.actor(), "Nell", &owner).await.unwrap()
}

#[tokio::test]
async fn an_invitation_to_a_place_somebody_does_not_open_waits_unseen_until_they_open_it() {
    let (rig, nell, of_lab) = lab().await;
    let studio = &rig.studio;
    leave(&rig, &nell).await;
    studio.projects.create("Shop", None, &ada()).await.unwrap();
    studio.identity.open_project("shop", false, &ada()).await.unwrap();
    let of_shop = studio.channels.create("shop-talk", Some("shop"), "", &ada()).await.unwrap().id;
    for (place, channel) in [("lab", of_lab), ("shop", of_shop)] {
        let channels = &studio.channels;
        // Asked first, by its line and by its id; and added, where it does not ask.
        channels.ask_first(&own(), &channel, true, &ada()).await.unwrap();
        let Invited::Asked(asked) = invite(&rig, &nell, &channel).await else { panic!("{place} asks first") };
        assert!(channels.inbox.list(&nell, true).await.unwrap().is_empty(), "{place}: listed");
        assert_eq!(channels.inbox.unread(&nell).await.unwrap(), 0, "{place}: counted");
        for refused in [
            channels.invitation(&asked.id, &asking(&rig, &nell)).await.unwrap_err(),
            channels.accept(&asked.id, &asking(&rig, &nell)).await.unwrap_err(),
            channels.decline(&asked.id, &asking(&rig, &nell)).await.unwrap_err(),
        ] {
            assert_eq!(refused.message, format!("there is no invitation `{}`", asked.id), "{place}");
        }
        match place {
            "lab" => enter(&rig, &nell).await,
            _ => studio.identity.name_member("shop", &nell.actor(), &ada()).await.unwrap(),
        }
        let lines = channels.inbox.list(&nell, true).await.unwrap();
        assert_eq!(
            lines.iter().map(|line| (line.kind, line.about.as_str())).collect::<Vec<_>>(),
            [(Kind::Invited, asked.id.as_str())],
            "{place}"
        );
        assert_eq!(channels.inbox.unread(&nell).await.unwrap(), 1, "{place}");
        channels.accept(&asked.id, &asking(&rig, &nell)).await.unwrap();
        let within = channels.get(&own(), &channel).await.unwrap().members;
        assert!(within.iter().any(|member| member.actor == nell.actor()), "{place}");
        for line in channels.inbox.list(&nell, true).await.unwrap() {
            channels.inbox.away(&nell, &line.id).await.unwrap();
        }
        match place {
            "lab" => leave(&rig, &nell).await,
            _ => studio.identity.unname_member("shop", &nell.actor(), &ada()).await.unwrap(),
        }
    }
}

#[tokio::test]
async fn a_channel_of_no_project_and_no_workspace_is_read_by_whoever_opens_everything_until_it_is_placed() {
    let rig = Rig::new().await;
    let channels = &rig.studio.channels;
    let loose = channels.create("loose", None, "", &ada()).await.unwrap().id;
    let nell = |opens: Opens| Principal { id: "nell".into(), name: "Nell".into(), opens, ..ada() };
    let out = nell(Opens::nothing());
    assert!(channels.may_read(&loose, &out).await.is_err());
    assert_eq!(channels.readable(&out).await.unwrap().len(), 0);
    assert!(channels.kept_from(Some(&out)).await.unwrap().contains(&loose));
    assert!(channels.may_read(&loose, &ada()).await.is_ok());
    // As its factory's owner registers, it is a workspace's own, and its members read it.
    let home = rig.studio.workspaces.settle(Some("Ada")).await.unwrap().made.unwrap();
    assert!(channels.may_read(&loose, &out).await.is_err());
    let within = nell(Opens::Only { projects: Default::default(), workspaces: [home].into() });
    assert!(channels.may_read(&loose, &within).await.is_ok());
}

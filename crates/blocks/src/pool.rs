//! `pool.turn`: who is given a place, the one thing a pool works out.
//!
//! `std/pool` keeps who holds a place and who waits for one, hears what
//! asks and what gives a place back, and says who may begin. Working out
//! what its two lists become when one of those things happens is done
//! here: a function of what the pool keeps and what has just happened,
//! which keeps nothing itself (`kernel::pool`, which the runner offers
//! as `runner::pool`). The behaviour says when, keeps the answer
//! and tells those it concerns. The two things asked of anyone are
//! whether each of those the pool names is still there: one that is gone
//! holds nothing and waits for nothing, whether or not the pool was told;
//! and, of a place held by a name, whether whoever speaks of it is the
//! one that asked for it or was started under it (card 1645).

use behaviour::{ActionSpec, ValueType};
use kernel::{BoxFut, Fields};
use runner::pool::{
    Abouts, Came, NAMED, Order, Owners, Priorities, Refused, heeded, kept_about, kept_owners,
    kept_priorities, nobodys, ranked, refusals, told, turn_ranked, who, whose,
};
use runner::{ActionError, ActionResult, Registry};
use serde_json::{Value, json};

/// Adds `pool.turn`, which is [`turn`] for a behaviour.
pub fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "pool.turn",
        "Work out who of those waiting for a place is given one, after something asked, gave one back or ended.",
    )
    .deciding()
    .required("held", ValueType::List, "who holds a place now, each by the instance it is")
    .required("waiting", ValueType::List, "who waits for one, in the order they asked")
    .arg("limit", ValueType::Int, "how many hold a place at once; less than 1 is as many as ask (default 1)")
    .arg("paused", ValueType::String, "why no place is given for now; empty while places are given")
    .arg("order", ValueType::String, "which of those waiting is given a place: `first` to have asked (default), `last`, or the highest `priority` each said as it asked, the first to have asked of those as high")
    .arg("asks", ValueType::String, "an instance that asks for a place, or `key:<name>` for a name one is asked as")
    .arg("gives_back", ValueType::String, "an instance, or such a name, that gives back the place it held")
    .arg("asks_as", ValueType::String, "the name a place is asked as, where it is asked by a name: it is then the name that asks, and not the instance")
    .arg("gives_back_as", ValueType::String, "the name a place is given back as, in the same way")
    .arg("withdraw", ValueType::Bool, "give back only the request still waiting, keeping any place held")
    .arg("ended", ValueType::String, "an instance that has ended, holding a place or waiting for one")
    .arg("about", ValueType::String, "what whoever asks says it asks about: a thing that waits with it, to be said back when it is told that it waits")
    .arg("abouts", ValueType::Object, "what each that holds a place or waits for one asked about, by who it is, as it was kept")
    .arg("priority", ValueType::Any, "the priority whoever asks says it has, a number: what `order: priority` goes by, the higher first; 0 where it says none")
    .arg("priorities", ValueType::Object, "the priority each that holds a place or waits for one said as it asked, by who it is, as it was kept")
    .arg("owners", ValueType::Object, "the instance that asked for each place held or waited for by a name, by the name, as it was kept: only it, or something started under it, asks for that place again or gives it back, and once it is gone the name holds and waits for nothing")
    .arg("refused", ValueType::Object, "who was refused each name held or waited for, by the name, as it was kept: each is told once the name is free, and asks again itself")
    .output("held", "who holds a place after it")
    .output("waiting", "who still waits")
    .output("given", "who was given a place just now, in the order they were given it")
    .output("who", "who it was that asked or gave back, as the pool keeps them; empty where nobody did")
    .output("granted", "each that was given a place: `to`, the name it asked `as` if any, whether it `waited`, which whoever has just asked or given a place back did not, and, for a name, the instance it is `for`, which asked for it")
    .output("waiters", "each that waits and holds no place: `to`, and `about`, what it asked about: what it said when it asked, and otherwise the name it asked as, if any")
    .output("about", "what whoever has just asked, or given a place back, asked about, in the same way")
    .output("abouts", "what each that now holds a place or waits for one asked about, by who it is: to be kept, and handed back the next time")
    .output("priorities", "the priority each that now holds a place or waits for one said, by who it is: to be kept, and handed back the next time")
    .output("owners", "the instance that asked for each name that now holds a place or waits for one: to be kept, and handed back the next time")
    .output("refused", "who was refused each name that still holds a place or waits for one: to be kept, and handed back the next time")
    .output("turned_down", "where whoever has just asked by a name was refused it, another having asked for it: `to`, who asked, the name `as`, and `held_by`, whose the name is; nothing otherwise")
    .output("freed", "each to be told that a name it was refused is free now: `to`, and the name `as`")
    .output("waits", "whether whoever has just asked, or given a place back, now waits for one and holds none: one that asks again while it holds a place is at work, and is told it waits only once it has given that back")
    .idempotent();
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            // A place is held, and waited for, by something that can end,
            // and the pool is told when it does. It also looks for itself,
            // each time: what asked and was gone before the pool heard it
            // ask (a conductor stopped between the two) would otherwise be
            // given a place that nothing would ever give back.
            // A name a place was asked as, by something that looks after
            // many things and asks for each, is no instance: it is there
            // until whoever asked gives its place back, or is gone itself
            // (card 1645), which is asked of whoever asked for it.
            // Asked of the engine once for each that is named, before
            // anything is worked out: one in a conductor that is taking
            // up what it keeps is looked for where it is written.
            let named = |key: &str| args.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
            // Who asked for each name, as it was kept: a pool kept from before it kept them has none.
            let owners: Owners = args
                .get("owners")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(name, by)| {
                    by.as_str().filter(|by| !by.is_empty()).map(|by| (name.clone(), by.into()))
                })
                .collect();
            let mut all: Vec<String> =
                named("held").iter().chain(&named("waiting")).map(kernel::text::display).collect();
            all.extend(text(&args, "asks").map(str::to_string));
            all.extend(owners.values().cloned());
            // Who was refused each name, as it was kept: one that is gone is told nothing.
            let refused: Refused = args
                .get("refused")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(name, all)| {
                    let all =
                        all.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string);
                    (name.clone(), all.collect::<Vec<String>>())
                })
                .collect();
            all.extend(refused.values().flatten().cloned());
            for kept in ["abouts", "priorities"] {
                all.extend(
                    args.get(kept)
                        .and_then(Value::as_object)
                        .into_iter()
                        .flatten()
                        .map(|(who, _)| who.clone()),
                );
            }
            let mut there = std::collections::HashSet::new();
            for who in all {
                if !who.starts_with(NAMED) && !there.contains(&who) && cx.engine().is_there(&who).await {
                    there.insert(who);
                }
            }
            let said = |key: &str| text(&args, key);
            // A name is held by whoever asked for it: where that is gone, or
            // has just ended, the name holds nothing and waits for nothing.
            let ended = said("ended");
            let owners: Owners = owners
                .into_iter()
                .filter(|(_, by)| there.contains(by) && Some(by.as_str()) != ended)
                .collect();
            let retired = |who: &String| {
                args.get("owners").and_then(|kept| kept.get(who)).is_some() && !owners.contains_key(who)
            };
            let here = |who: &String| match who.starts_with(NAMED) {
                true => !retired(who),
                false => there.contains(who),
            };
            let list = |key: &str| -> Vec<String> {
                named(key).iter().map(kernel::text::display).filter(here).collect()
            };
            // Whoever asks, and whoever gives back: each by the name it
            // does so as, where it does so by a name; and the instance that
            // said it, where an instance did. One that asks and is gone asks
            // for nothing.
            let instance = |key: &str| said(key).filter(|said| !said.starts_with(NAMED));
            let (asker, giver) = (instance("asks"), instance("gives_back"));
            let asks =
                who(said("asks"), said("asks_as")).filter(|_| asker.is_none_or(|by| there.contains(by)));
            let gives_back = who(said("gives_back"), said("gives_back_as"));
            let came = match (asks.as_deref(), gives_back.as_deref(), ended) {
                (Some(who), None, None) => Came::Asked(who),
                (None, Some(who), None) if args.get("withdraw") == Some(&Value::Bool(true)) => {
                    Came::Withdrew(who)
                }
                (None, Some(who), None) => Came::GaveBack(who),
                (None, None, Some(who)) => Came::Ended(who),
                (None, None, None) => Came::Nothing,
                _ => {
                    return Err(ActionError::new(
                        "one thing happens at a time: say one of `asks`, `gives_back` and `ended`",
                    ));
                }
            };
            // Of a place held by a name, only whoever asked for it, or what it
            // started, is heard: anybody else that may say the topic is not
            // (card 1645).
            let by = match came {
                Came::Asked(_) => asker,
                Came::GaveBack(_) | Came::Withdrew(_) => giver,
                Came::Ended(_) | Came::Nothing => None,
            };
            let owner = match came {
                Came::Asked(who) | Came::GaveBack(who) | Came::Withdrew(who) => {
                    owners.get(who).map(String::as_str)
                }
                Came::Ended(_) | Came::Nothing => None,
            };
            let under = match (by, owner) {
                (Some(by), Some(owner)) => by == owner || cx.engine().is_within(by, owner).await,
                _ => false,
            };
            let asked = came;
            let came = heeded(came, by, owner, under);
            // An ask by a name another asked for is said, naming whose it is: the one refused is told again
            // once the name is free ([`refusals`]), and asks again itself.
            let turned_down = match (asked, came, by, owner) {
                (Came::Asked(name), Came::Nothing, Some(by), Some(owner)) => {
                    Some((name, by, owner.to_string()))
                }
                _ => None,
            };
            let limit = args.get("limit").and_then(Value::as_i64).unwrap_or(1);
            let order = Order::named(said("order").unwrap_or_default()).map_err(ActionError::new)?;
            // Who waited, holding nothing, before this turn: one of
            // those that asks again and is given a place did wait.
            let (held, waiting) = (list("held"), list("waiting"));
            let sat: Vec<String> = waiting.iter().filter(|who| !held.contains(who)).cloned().collect();
            // An unrelated caller must neither release a legacy place nor
            // queue another turn for it before its stage asks again.
            let came = if nobodys(came, owner, &held, &waiting) {
                match by {
                    Some(by) if cx.engine().of_one_tree(by, cx.process()).await => came,
                    _ => Came::Nothing,
                }
            } else {
                came
            };
            // The priority each said as it asked, as it was kept, of those
            // that are still there, with what whoever asks now says.
            let kept: Priorities = args
                .get("priorities")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter(|(who, _)| here(who))
                .filter_map(|(who, priority)| priority.as_f64().map(|priority| (who.clone(), priority)))
                .collect();
            let says = args.get("priority").and_then(number);
            let priorities = ranked(kept, came, says);
            let open = said("paused").is_none();
            let (held, waiting, given) = turn_ranked(held, waiting, came, limit, open, order, &priorities);
            let priorities = kept_priorities(priorities, &held, &waiting);
            // What each asked about, as it was kept: of those that are still there.
            let kept: Abouts = args
                .get("abouts")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter(|(who, _)| here(who))
                .map(|(who, about)| (who.clone(), kernel::text::display(about)))
                .collect();
            let abouts = kept_about(kept, came, said("about"), &held, &waiting);
            let told = told(&given, &waiting, &held, came, &abouts, &sat);
            let owners = kept_owners(owners, came, by, &held, &waiting);
            let refused: Refused = refused
                .into_iter()
                .map(|(name, all)| {
                    (
                        name,
                        all.into_iter()
                            .filter(|who| there.contains(who) && Some(who.as_str()) != ended)
                            .collect(),
                    )
                })
                .collect();
            let (refused, freed) =
                refusals(refused, turned_down.as_ref().map(|(name, by, _)| (*name, *by)), &held, &waiting);
            let turned_down = turned_down.map(
                |(name, by, owner)| json!({ "to": by, "as": runner::pool::name_of(name), "held_by": owner }),
            );
            let who = match came {
                Came::Asked(who) | Came::GaveBack(who) | Came::Withdrew(who) => who,
                Came::Ended(_) | Came::Nothing => "",
            };
            Ok(json!({
                "held": held,
                "waiting": waiting,
                "given": given,
                "who": who,
                "granted": whose(told.granted, &owners),
                "waiters": told.waiters,
                "waits": told.waits,
                "about": told.about,
                "abouts": abouts,
                "priorities": priorities,
                "owners": owners,
                "refused": refused,
                "turned_down": turned_down,
                "freed": freed,
            }))
        })
    });
}

/// A number, as a priority is said: written as one, or as text that reads
/// as one (a template that is more than one hole is text). Nothing, where
/// it is neither, and whoever said it said no priority.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn text<'a>(args: &'a Fields, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

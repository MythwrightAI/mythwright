//! What a blueprint can do with the search: put something of its own in
//! (`search.put`), take it out (`search.drop`) and find (`search.find`).
//!
//! What it puts in is of a kind of its own and of the project it runs
//! for, never another's, and is read as that project's files are read.
//! What it finds, it finds as the principal it runs as may read.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionCx, ActionResult, Registry};
use kernel::{BoxFut, Fields};
use serde_json::{Map, Value, json};

use crate::own::{self, Putting};
use crate::{MARK_END, MARK_START, Search, Seeking};

fn add<F, Fut>(registry: &mut Registry, search: &Search, spec: ActionSpec, run: F)
where
    F: Fn(Search, ActionCx, Fields) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ActionResult> + Send + 'static,
{
    let search = search.clone();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(run(search.clone(), cx, args))
    });
}

fn text(args: &Fields, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn object(args: &Fields, key: &str) -> Map<String, Value> {
    args.get(key).and_then(Value::as_object).cloned().unwrap_or_default()
}

/// A passage as a blueprint is handed it: without the marks the client draws.
fn unmarked(passage: &str) -> String {
    passage.chars().filter(|c| *c != MARK_START && *c != MARK_END).collect()
}

pub fn register(registry: &mut Registry, search: &Search) {
    add(
        registry,
        search,
        ActionSpec::new("search.put", "Put something of this blueprint's own in the search, or put it again as it is now.")
            .required("kind", T::String, "what kind of thing it is, a word of the blueprint's own (`recipe`): none of the kinds the factory keeps itself")
            .required("id", T::String, "what it is known by among its kind in the project")
            .required("title", T::String, "what it is called: found before what it says")
            .arg("body", T::String, "what it says")
            .arg("link", T::Object, "what the client is handed to open it, beside its id and kind (a `path` opens a file of the project)")
            .arg("fields", T::Object, "what a search may be held to, by name (`cuisine: thai` is found by `cuisine:thai`)")
            .arg("labels", T::List, "its labels (found by `label:`)")
            .capability("projects:write")
            .output("reference", "what the search knows it by")
            .idempotent(),
        |search, cx, args| async move {
            let labels = args.get("labels").and_then(Value::as_array).map(|all| {
                all.iter().filter_map(Value::as_str).map(str::to_string).collect()
            });
            let putting = Putting {
                project: cx.project().map(str::to_string),
                kind: text(&args, "kind"),
                id: text(&args, "id"),
                title: text(&args, "title"),
                body: text(&args, "body"),
                link: object(&args, "link"),
                fields: object(&args, "fields"),
                labels: labels.unwrap_or_default(),
            };
            let entry = own::put(&search.kept, putting, &cx.principal().actor()).await?;
            let reference = entry.reference.clone();
            // Found at once by whoever asks next, before the event that says
            // it was put has come round to the index.
            search.index().put(vec![entry]).await?;
            Ok(json!({ "reference": reference }))
        },
    );
    add(
        registry,
        search,
        ActionSpec::new("search.drop", "Take out of the search what this blueprint put in of a kind: the one an id names, or all of them.")
            .required("kind", T::String, "the kind it was put in as")
            .arg("id", T::String, "the one to take out: every one of the kind in the project where none")
            .capability("projects:write")
            .output("went", "how many went")
            .idempotent(),
        |search, cx, args| async move {
            let (kind, id) = (text(&args, "kind"), text(&args, "id"));
            let id = Some(id.as_str()).filter(|id| !id.is_empty());
            let went = own::drop(&search.kept, cx.project(), &kind, id, &cx.principal().actor()).await?;
            let reference = own::reference(cx.project(), &kind, id.unwrap_or_default());
            let gone = match id {
                Some(_) => crate::Gone::One(reference),
                None => crate::Gone::Under(reference),
            };
            search.index().take_out(vec![gone]).await?;
            Ok(json!({ "went": went }))
        },
    );
    add(
        registry,
        search,
        ActionSpec::new("search.find", "Search everything the principal this runs as may read, as `mw search` does.")
            .required("q", T::String, "what to look for: words, \"phrases\", -words left out, and filters (`kind:`, `project:`, `by:`, `label:`, `before:`, `after:`, `field:value`)")
            .arg("limit", T::Int, "how many at most (10 where not said, 200 at most)")
            .capability("search")
            .output("hits", "what was found, the best first: each `reference`, `kind`, `project`, `title`, `snippet`, `place` and `link`")
            .output("instead", "what was searched instead, where words that found nothing were tried as words near them; empty otherwise")
            .idempotent(),
        |search, cx, args| async move {
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(10) as usize;
            let seeking = Seeking { text: text(&args, "q"), limit, correct: true, ..Seeking::default() };
            let finding = search.find(seeking, Some(cx.principal())).await?;
            let hits: Vec<Value> = finding
                .hits
                .iter()
                .map(|hit| {
                    let mut said = json!(hit);
                    said["snippet"] = json!(unmarked(&hit.snippet));
                    said
                })
                .collect();
            Ok(json!({ "hits": hits, "instead": finding.instead.unwrap_or_default() }))
        },
    );
}

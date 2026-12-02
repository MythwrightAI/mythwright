//! A page made by a blueprint (`page.make`), as a person makes one (`page
//! make`, New page in the Pages panel): a wiki of its own where it is said
//! to be, or a page under another; under a project's library, or a folder
//! of one, a document of the library, a Markdown file of the project's.
//! With a discussion or without one, and with its icon where one is said.
//!
//! It is made by the doors the person's are, as whoever the blueprint runs
//! as, and said as theirs is (`record.created`): `record.add` refuses the
//! page it is under, which only the page's own doors write.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, Registry};
use kernel::{BoxFut, Error, Fields};
use serde_json::{Map, Value, json};

use crate::Topics;

/// What a blueprint makes a page with.
pub(crate) fn register(registry: &mut Registry, topics: Topics) {
    let spec = ActionSpec::new(
        "page.make",
        "Make a page, as `page make` and New page do: a wiki of its own, or a page under another; under a project's \
         library, or a folder of one, a document of the library, kept as a Markdown file of the project.",
    )
    .required("title", T::String, "what it is called")
    .arg("body", T::String, "what it says, in Markdown")
    .arg(
        "under",
        T::String,
        "the page it is made under, by its id or its title: a library's page or a folder's, and it is a document \
         of the library; at the top, a wiki of its own, where it is not said",
    )
    .arg("project", T::String, "the project a wiki of its own is of; or say `workspace`, or `under`")
    .arg("workspace", T::String, "the workspace a wiki of its own is of; the usual one where nothing says where")
    .arg("discussion", T::Bool, "`true`: it has a discussion, with replies; none where it is not said")
    .arg("status", T::String, "`open` or `standing`: it is a question, with a discussion; not of a document")
    .arg(
        "icon",
        T::String,
        "what stands before its title: one emoji, or the name of an icon of the client's set, with `:` and a colour \
         of the theme's after it where it is drawn in one",
    )
    .capability("records:write")
    .output("id", "the page made, by its id")
    .output("title", "what it is called, as it was made")
    .output("file", "of a document of a library, its file, from the top of its project")
    .output("page", "the page as it is handed out");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, conductor::ActionResult> {
        let topics = Topics { engine: Some(cx.engine().clone()), ..topics.clone() };
        Box::pin(async move {
            let made = topics.made(&args, cx.principal()).await.map_err(ActionError::from)?;
            let data = &made["data"];
            Ok(json!({ "id": made["id"], "title": data["title"], "file": data["file"], "page": made }))
        })
    });
}

impl Topics {
    /// A page made as `args` say, by `by`: the page as it is handed out.
    async fn made(&self, args: &Fields, by: &kernel::Principal) -> kernel::Result<Value> {
        let said = |key: &str| args.get(key).and_then(Value::as_str).filter(|said| !said.is_empty());
        let mut more = Map::new();
        if let Some(icon) =
            kernel::topics::icon_said(said("icon").unwrap_or_default()).map_err(Error::invalid)?
        {
            more.insert(kernel::topics::ICON.into(), json!(icon));
        }
        let made = (said("status"), args.get("discussion").and_then(Value::as_bool).unwrap_or(false));
        let (title, body) = (said("title").unwrap_or_default(), said("body").unwrap_or_default());
        let place = (said("workspace"), said("project"));
        match said("under") {
            Some(_) if place != (None, None) => Err(Error::invalid(
                "a page made under another is where that page's wiki is: say `under`, or where it is (`workspace` \
                 or `project`), and not both",
            )),
            Some(under) => self.make_under_with(title, body, under, made, more, by).await,
            None => self.make_with(title, body, place, made, more, by).await,
        }
    }
}

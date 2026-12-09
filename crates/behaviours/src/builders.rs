//! The builders a person makes with **New** beside an environment's
//! Builder: a blueprint of the project's own, written from one of a few
//! shapes ([`SHAPES`]: a command, a service on a port, a static site, a
//! container image) and the few things that shape asks, and then loaded
//! as any blueprint of one's own is (`POST /api/blueprints`), checked as
//! a hand-written one is, its case included.
//!
//! What is written is JavaScript a person can read and change: each shape
//! is a template of the same few lines, the source checked out first (the
//! branch, or its commit where Run hands one, as a worktree of the
//! project's repository in `.builds/<environment>`, which git is told to
//! leave out), then what the shape does there, one decision after the one
//! before has ended. What it runs is handed the environment's variables and
//! the secrets the environment marks for its builder, as the decision's
//! `env` (card 1183; decision 0027: what the factory starts gets what it was
//! granted, and nothing of the daemon's own). The checkout is the daemon's action `place.checkout`,
//! made under the repository's turn as a card's place is (card 914): a
//! builder written before said it with `git worktree` in `shell` steps of
//! its own, which could meet a card's place being made; it is the person's
//! own blueprint, and goes on as it was until it is made again. What was asked of the person is written as the
//! defaults of its settings, so a run may be handed others, and nothing
//! said is ever pasted into the code: each value is written as JSON.
//!
//! Nothing here runs anything: it is text, tested in this crate's suite and
//! loaded and run with a stand-in in the API suite (`builders.rs`).

use serde_json::{Map, Value, json};

/// One thing a shape asks: what it is called in the blueprint's settings,
/// how it is asked, and what it holds where nothing is said.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub sentence: &'static str,
    /// `text` or `number`.
    pub kind: &'static str,
    pub required: bool,
    /// What it holds where nothing is said: text, or for a number its digits.
    pub default: &'static str,
    pub placeholder: &'static str,
}

/// A shape of builder: its word, how it is offered, what it asks, and the
/// part of its blueprint that is its own (`build`, after the checkout).
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub word: &'static str,
    pub title: &'static str,
    pub sentence: &'static str,
    pub fields: &'static [Field],
    /// The actions it decides beside the checkout's, and what it holds.
    does: &'static [&'static str],
    holds: &'static [&'static str],
    build: &'static str,
}

const fn field(name: &'static str, label: &'static str, sentence: &'static str) -> Field {
    Field { name, label, sentence, kind: "text", required: true, default: "", placeholder: "" }
}

const BUILD: Field = Field {
    required: false,
    placeholder: "npm ci && npm run build",
    ..field("build", "Build command", "Run first, in the checked-out branch; nothing where it is left empty.")
};

const PORT: Field = Field {
    kind: "number",
    required: false,
    default: "0",
    placeholder: "a free one",
    ..field("port", "Port", "The port it is given, in `PORT` and as `{port}`; 0 for a free one.")
};

/// Every shape New offers, in the order it offers them.
pub const SHAPES: &[Shape] = &[
    Shape {
        word: "command",
        title: "Run a command",
        sentence: "Checks the branch out and runs one command there: tests, a build, a script of yours.",
        fields: &[Field {
            placeholder: "make test",
            ..field("command", "Command", "Run in the checked-out branch, by the system's shell.")
        }],
        does: &[],
        holds: &[],
        build: r#"
  var ran = then({ key: "ran", do: "shell", with: { run: about.command, cwd: where }, env: handed });
  return { code: ran.code };"#,
    },
    Shape {
        word: "service",
        title: "Build and start a service on a port",
        sentence: "Checks the branch out, builds it, and keeps what was built running on a port.",
        fields: &[
            BUILD,
            Field {
                placeholder: "npm start",
                ..field("start", "Start command", "Started in the checked-out branch, and kept running.")
            },
            PORT,
        ],
        does: &["service.stop", "service.start"],
        holds: &["fleet"],
        build: r#"
  if (about.build) then({ key: "built", do: "shell", with: { run: about.build, cwd: where }, env: handed });
  then({ key: "stopped", do: "service.stop", with: { service: service } });
  var started = { name: service, run: about.start, cwd: where, restart: "on-failure" };
  if (about.port) started.port = about.port;
  var up = then({ key: "started", do: "service.start", with: started, env: handed });
  return { address: "http://" + up.address + "/", port: up.port };"#,
    },
    Shape {
        word: "site",
        title: "A static site",
        sentence: "Checks the branch out, builds it, and serves a folder of it as plain files.",
        fields: &[
            BUILD,
            Field {
                default: "dist",
                placeholder: "dist",
                ..field(
                    "folder",
                    "Folder to serve",
                    "The folder of the branch its pages are in, once it is built.",
                )
            },
            PORT,
        ],
        does: &["service.stop", "service.start"],
        holds: &["fleet"],
        build: r#"
  if (about.build) then({ key: "built", do: "shell", with: { run: about.build, cwd: where }, env: handed });
  then({ key: "stopped", do: "service.stop", with: { service: service } });
  var served = { name: service, cli: ["site", "serve", about.folder], cwd: where, restart: "on-failure" };
  if (about.port) served.port = about.port;
  var up = then({ key: "started", do: "service.start", with: served, env: handed });
  return { address: "http://" + up.address + "/", port: up.port };"#,
    },
    Shape {
        word: "image",
        title: "Build a container image",
        sentence: "Checks the branch out and builds a container image of it, tagged with its commit.",
        fields: &[
            Field {
                default: "Dockerfile",
                placeholder: "Dockerfile",
                ..field("dockerfile", "Dockerfile", "Its path in the branch.")
            },
            Field { placeholder: "shop", ..field("image", "Image name", "What the image is called.") },
            Field {
                default: "docker",
                placeholder: "docker",
                ..field("program", "Program", "What builds it: `docker`, or one that takes the same words.")
            },
        ],
        does: &[],
        holds: &[],
        build: r#"
  var tag = about.image + ":" + (about.commit ? about.commit.slice(0, 12) : "latest");
  then({ key: "built", do: "shell", with: { cmd: [about.program, "build", "-f", about.dockerfile, "-t", tag, "."], cwd: where }, env: handed });
  return { image: tag };"#,
    },
];

/// The shape called `word`.
pub fn shape(word: &str) -> Option<&'static Shape> {
    SHAPES.iter().find(|shape| shape.word == word)
}

/// Every shape as the client asks for them: its word, title, sentence and fields.
pub fn shapes() -> Value {
    let shown = SHAPES.iter().map(|shape| {
        let fields: Vec<Value> = shape
            .fields
            .iter()
            .map(|one| {
                json!({
                    "name": one.name, "label": one.label, "sentence": one.sentence, "kind": one.kind,
                    "required": one.required, "default": default_of(one), "placeholder": one.placeholder,
                })
            })
            .collect();
        json!({ "shape": shape.word, "title": shape.title, "sentence": shape.sentence, "fields": fields })
    });
    Value::Array(shown.collect())
}

fn default_of(field: &Field) -> Value {
    match field.kind {
        "number" => json!(field.default.parse::<i64>().unwrap_or(0)),
        _ => json!(field.default),
    }
}

/// Why `name` cannot be a builder's name, if it cannot: a blueprint of the
/// project's own, so no `/` (a name with one is kept only where something
/// ships under it), and no name that ships (`std`).
pub fn name_refused(name: &str) -> Option<String> {
    let shaped = !name.is_empty()
        && name.len() <= 60
        && name.starts_with(|first: char| first.is_ascii_lowercase())
        && name.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && name != "std";
    (!shaped).then(|| {
        format!(
            "`{name}` cannot be a builder's name: lowercase letters, digits and `-`, beginning with a letter, \
             such as `site` or `build-and-serve`"
        )
    })
}

/// What `said` gives each of `shape`'s fields, or why it cannot: one that
/// is needed and empty, or a number that is none.
fn settings(shape: &Shape, said: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    let mut settings = Map::new();
    for field in shape.fields {
        let given = said.get(field.name).filter(|value| !value.is_null());
        let value = match (field.kind, given) {
            ("number", None) => default_of(field),
            ("number", Some(Value::String(text))) if text.trim().is_empty() => default_of(field),
            ("number", Some(value)) => {
                let number =
                    value.as_i64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));
                match number.filter(|port| (0..=65_535).contains(port)) {
                    Some(number) => json!(number),
                    None => return Err(format!("{} is a number from 0 to 65535", field.label)),
                }
            }
            (_, Some(Value::String(text))) if !text.trim().is_empty() => json!(text.trim()),
            (_, Some(Value::String(_)) | None) => default_of(field),
            (_, Some(_)) => return Err(format!("{} is text", field.label)),
        };
        if field.required && value.as_str().is_some_and(str::is_empty) {
            return Err(format!("{} is needed: {}", field.label, field.sentence));
        }
        settings.insert(field.name.to_string(), value);
    }
    Ok(settings)
}

/// The blueprint New writes for `project` of `shape`, called `name`, with
/// what the person said of each field (`said`); or why it cannot be.
pub fn written(project: &str, shape: &str, name: &str, said: &Map<String, Value>) -> Result<String, String> {
    let Some(shape) = self::shape(shape) else {
        let words: Vec<&str> = SHAPES.iter().map(|shape| shape.word).collect();
        return Err(format!("`{shape}` is no shape of builder: one of {}", words.join(", ")));
    };
    if let Some(why) = name_refused(name) {
        return Err(why);
    }
    let settings = settings(shape, said)?;
    let mut takes = vec![
        json!({ "name": "branch", "kind": "text", "sentence": "The branch to build, as the environment's Run hands it." }),
        json!({ "name": "commit", "kind": "text", "default": "", "sentence": "The commit the branch is at, where Run hands one." }),
    ];
    for field in shape.fields {
        let kind = if field.kind == "number" { "number" } else { "text" };
        takes.push(json!({ "name": field.name, "kind": kind, "default": settings[field.name], "sentence": field.sentence }));
    }
    let mut does = vec!["fs.write", "place.checkout", "shell"];
    does.extend(shape.does);
    let mut holds = vec!["shell", "projects:write", "secrets:use"];
    holds.extend(shape.holds);
    let mut about = settings.clone();
    about.insert("branch".into(), json!("main"));
    about.insert("commit".into(), json!(""));
    let ignored = json!({ "key": "ignored", "do": "fs.write", "with": { "path": ".builds/.gitignore", "content": "*\n" } });
    let checkout =
        json!({ "key": "checked-out", "do": "place.checkout", "with": { "item": "dev", "commit": "main" } });
    let case = json!([
        {
            "name": "the builds' folder is left out of the repository first",
            "view": { "about": about, "environment": { "name": "dev" } },
            "answer": { "do": [ignored] },
        },
        {
            "name": "then the branch is checked out by the daemon, in the builds' folder for the environment",
            "view": { "about": about, "environment": { "name": "dev" }, "done": [{ "key": "ignored", "do": "fs.write", "status": "ended", "output": {} }] },
            "answer": { "do": [ignored, checkout] },
        },
    ]);
    let text = |value: &Value| serde_json::to_string(value).unwrap_or_default();
    let pretty =
        |value: &Value| serde_json::to_string_pretty(value).unwrap_or_default().replace('\n', "\n  ");
    Ok(TEMPLATE
        .replace("{{NAME}}", name)
        .replace("{{TITLE}}", shape.title)
        .replace("{{PROJECT}}", project)
        .replace("{{META_NAME}}", &text(&json!(name)))
        .replace("{{DESCRIPTION}}", &text(&json!(description(shape, &settings))))
        .replace("{{TAKES}}", &pretty(&json!(takes)))
        .replace("{{DOES}}", &text(&json!(does)))
        .replace("{{HOLDS}}", &text(&json!(holds)))
        .replace("{{CASE}}", &pretty(&case))
        .replace("{{SERVICE}}", &text(&json!(format!("{project}-{name}-"))))
        .replace("{{BUILD}}", shape.build))
}

/// What a builder says it does, in a line, from what was said of it.
fn description(shape: &Shape, settings: &Map<String, Value>) -> String {
    let said = |name: &str| settings.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
    let built = |then: String| match said("build") {
        build if build.is_empty() => {
            let mut letters = then.chars();
            letters
                .next()
                .map(|first| first.to_ascii_uppercase().to_string() + letters.as_str())
                .unwrap_or_default()
        }
        build => format!("Builds with `{build}`, then {then}"),
    };
    match shape.word {
        "command" => format!("Runs `{}` in the branch.", said("command")),
        "service" => built(format!("starts `{}` and keeps it running.", said("start"))),
        "site" => built(format!("serves `{}` as plain files.", said("folder"))),
        _ => format!("Builds the container image `{}` from `{}`.", said("image"), said("dockerfile")),
    }
}

/// What every builder is: the checkout, then its shape's own part, each
/// decision after the one before it has ended.
const TEMPLATE: &str = r#"// {{NAME}}: a builder of {{PROJECT}}'s environments ({{TITLE}}), made with New beside an
// environment's Builder. It is a blueprint of the project's own: change it and load it again
// (`blueprint load {{NAME}} {{NAME}}.js --project {{PROJECT}}`), as any of your own.
//
// Run hands it the branch (and its commit). It checks that out as a worktree of the project's
// repository in `.builds/<environment>`, which git is told to leave out, and works there: the
// checkout is the daemon's (`place.checkout`), made in its turn among the project's worktrees.
// What it runs is handed the environment's variables by their names, each secret the environment
// marks for its builder as the variable it is marked with (`secret builder`), BRANCH and COMMIT,
// and nothing else of the factory's.

var meta = {
  name: {{META_NAME}},
  description: {{DESCRIPTION}},
  takes: {{TAKES}},
  does: {{DOES}},
  holds: {{HOLDS}},
  ends: ["done"],
  cases: {{CASE}},
};

function next(view) {
  var about = view.about || {};
  var environment = (view.environment || {}).name || "none";
  var where = ".builds/" + environment;
  var service = {{SERVICE}} + environment;
  var handed = handing(view.environment || {}, about);
  var decided = [];
  // Each in turn, the next once the one before has ended; one that failed ends the run with why.
  function then(decision) {
    decided.push(decision);
    var done = (view.done || []).filter(function (one) { return one.key === decision.key; })[0];
    if (!done || done.status === "in hand") throw decided;
    if (done.status !== "ended") throw { failed: decision.key, why: done.why || decision.key + " failed" };
    return done.output || {};
  }
  try {
    then({ key: "ignored", do: "fs.write", with: { path: ".builds/.gitignore", content: "*\n" } });
    then({ key: "checked-out", do: "place.checkout", with: { item: environment, commit: about.commit || about.branch } });
    return { end: "done", said: build(about, where, service, handed, then) };
  } catch (waiting) {
    if (waiting === decided) return { do: decided };
    if (waiting && waiting.failed) return { do: decided.concat([{ key: waiting.failed + "-failed", do: "fail", with: { message: waiting.why } }]) };
    throw waiting;
  }
}

function build(about, where, service, handed, then) {{{BUILD}}
}

// What its commands and service are handed: the environment's variables, the secrets it marks for
// the builder (by name, never a value: the daemon hands each as it starts the program), then the
// branch and its commit.
function handing(environment, about) {
  var handed = {};
  var vars = environment.vars || {};
  Object.keys(vars).forEach(function (name) { handed[name] = String(vars[name]); });
  var secrets = environment.secrets || {};
  Object.keys(secrets).forEach(function (name) { handed[secrets[name]] = { secret: name }; });
  handed.BRANCH = about.branch;
  handed.COMMIT = about.commit || "";
  return handed;
}
"#;

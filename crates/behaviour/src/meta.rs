//! What a behaviour says of itself.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a behaviour says of itself: given once, when it is loaded, and
/// kept with the version.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    /// What it is called.
    pub name: String,
    /// Which meaning of it this is: one text, or one program's code.
    pub version: String,
    /// What it is for, in a sentence, as a text's `description`: shown
    /// where behaviours are listed and shown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// What its processes are labelled, as people find them (`pipeline`,
    /// `conductor`): beside what a person adds to one or takes from it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    /// What each of its processes is called where a person sees it (a
    /// process's Name), from what it was applied with: a text whose holes
    /// name its settings (`${params.pipeline}`), filled as it is read, so
    /// that a process running is named as its blueprint says now. Where
    /// it says none, or what it says comes to nothing, a process is called
    /// by its blueprint and its key.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub process_name: String,
    /// Its steps laid out, by flow (`main`, or what it hears by name),
    /// each a step's key and a few words, in the order a run comes to
    /// them: what a process's page draws before it has run, and lights
    /// as a run goes (card 904). A key ending in `-` stands for every key
    /// that begins with it. A flow it does not lay out is its
    /// housekeeping. Held to its cases ([`crate::laidout`]).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub steps: std::collections::BTreeMap<String, Vec<crate::laidout::LaidOut>>,
    /// Its settings, each with a kind, a default and a sentence.
    #[serde(default)]
    pub takes: Vec<Setting>,
    /// It is handed settings beside those it names, and is shown only
    /// those it names: called as others are called (a project's own judge,
    /// called with all that the judges that ship take), it need declare
    /// only what it uses. Where not said, a setting it does not name is
    /// refused, so that one misspelt is said and not passed over.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub takes_more: bool,
    /// For a behaviour that stands: what it is begun for.
    #[serde(default)]
    pub hears: Vec<Hears>,
    /// The actions it may decide, by name, beside the runner's own
    /// ([`crate::OWN`]).
    #[serde(default)]
    pub does: Vec<String>,
    /// Those of `does` it uses only where they are here (written `"code.run?"`): one that is not, a package's not
    /// installed, leaves it loaded and started, and deciding it fails that decision, saying so. What one takes is
    /// held by what it `holds`, since it may come after it was loaded, when nobody vouched for it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional: Vec<String>,
    /// The outcomes it may end with.
    #[serde(default)]
    pub ends: Vec<String>,
    /// Words files it reads, by name: each is in the view it is shown.
    #[serde(default)]
    pub words: Vec<String>,
    /// Views and the answer each must give, run when it is loaded.
    #[serde(default)]
    pub cases: Vec<Case>,
    /// What it holds beyond what its actions take (`fleet`, `shell`, …,
    /// as a text's `permissions` says them): what something it calls or
    /// starts may use, at the most.
    #[serde(default)]
    pub holds: Vec<String>,
    /// What whoever applies it must hold beyond what applying takes, for one that needs more than its steps show
    /// (`requires: ["http:send"]`): asked of whoever applies it, a person, a key, a step or what rows of a table
    /// start, before anything is started or changed. Each a scope the system checks, never one held only while
    /// elevated, which nothing that applies holds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// The topics it says itself, each written out (`after.clear`): of one that ships with the program
    /// ([`crate::Behaviours::ships`]) and that another that ships started ([`Meta::starts`]), what it says of its own
    /// project whoever applied that. Said by any other, a copy of one that ships among them, it gives nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub says: Vec<String>,
    /// The blueprints it starts itself whose own words ([`Meta::says`]) are then theirs to say, each by its name with
    /// no version. Said by any other than what ships, it gives nothing, as `says`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starts: Vec<String>,
    /// Whether the runs of what it hears take turns, one after another,
    /// but for those that say what else they take turns by (`turn`).
    #[serde(default)]
    pub one_at_a_time: bool,
    /// It keeps nothing as it goes: a run of it the daemon was stopped in
    /// the middle of is over, and whatever started it starts it again,
    /// which finds done what was done (a text's `durable: false`). Its
    /// steps are kept with its ending, and not each as it goes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keeps_nothing: bool,
    /// It is no longer run, and is found only under a name and version an
    /// instance begun before already names, so that one ends cleanly as
    /// the daemon starts: what does its work now, in a sentence, said as
    /// why each such instance was stopped. It keeps nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired: Option<String>,
    /// What the runner does as a run of it fails, however it fails, as a
    /// text's `on_fail`: each `{ "do": action, "with": { … } }`, whose texts
    /// may name its settings, what it keeps and why the run failed
    /// (`${params.item}`, `${state.row}`, `${run.error}`), and nothing
    /// else. A script's meta says it as a Rust behaviour's does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_fail: Vec<Value>,
    /// The same as a run of it goes well, and then as it has ended however
    /// it went, as a text's `on_success` and `on_finish`; an entry may
    /// say `when` it is done.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_success: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_finish: Vec<Value>,
    /// What is done as its instance is stopped, in order, as a text's
    /// `on_stop` is: each an action of `does` with what it is done with,
    /// which may name a setting or what is kept (`${params.channel}`,
    /// `${state.channel}`), filled as the instance stops. A stop is no
    /// run, so nothing is asked then: what is done is said beforehand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<Stop>,
    /// What is done as the work of its project is stopped for a while
    /// (decision 0048), in order and before what is in hand is ended, as
    /// `stops` is written: it lets go of a machine, say. All that is done
    /// so for a project is given ten seconds together; what is not done by
    /// then is said and passed over, and the stopping goes on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<Stop>,
    /// What is done as that work goes on again, once what was in hand has
    /// been taken up.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goes_on: Vec<Stop>,
    /// It takes its settings changed where it is, as a text that says
    /// `on_update`: an apply over it with other settings brings what it
    /// keeps and its runs under way across, and nothing is asked then; what
    /// changed is its own to see, from what it kept of its settings. Where
    /// not said, its main run is asked again, as a text's steps are run.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carried: bool,
    /// What is done as it is carried over, in place of its steps, each
    /// entry seeing what the one before it set and what it was before as
    /// `was` (`${was.state.n}`), as a text's `on_update`: the first that
    /// cannot be done ends it, and it goes back to what it was. Said, it
    /// is carried over as `carried` says.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_update: Vec<Value>,
    /// It is given another version where it is, with nothing run again
    /// and nothing done in place of its steps: its handlers go over to it
    /// once each is between runs, as a text that began as its own did was
    /// taken. Where not said, its steps run again, or it is carried over.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_place: bool,
    /// Where it is carried over, it is asked as a text's `on_update` was
    /// done: a run of it called `on_update` is shown what it was (`was`)
    /// and decides what is done in place of its steps, after the entries
    /// of `on_update`. Where not said, nothing is asked then.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked_as_carried: bool,
    /// How many of its decisions may be in hand at once in a run, as a
    /// text's `max_parallel`; [`crate::MOST_IN_HAND`] where it says none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_in_hand: Option<usize>,
    /// What its instance keeps as it begins, each with its value, as a
    /// text's `state`: a value may name a setting (`${params.start}`).
    /// What it keeps from then on is what it sets, as it always is.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub keeps: serde_json::Map<String, Value>,
    /// What every step it decides is run with in its environment, as a
    /// text's `env`: each name with a value, or a secret the factory keeps
    /// (`{ "secret": "${params.key}" }`), which may name a setting and
    /// nothing else. So which secret a program is handed is said once,
    /// where it is written, and never decided from what a run heard.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub env: serde_json::Map<String, Value>,
    /// What is attached to its instance and watches it, as a text's
    /// `uses`: each started beside it, keyed by `key`, with what it is
    /// handed (which may name a setting, `${params.project}`), and stopped
    /// with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<Use>,
}

/// Something attached to a behaviour's instance, as a text's `uses`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Use {
    pub key: String,
    #[serde(rename = "blueprint", alias = "behaviour")]
    pub behaviour: String,
    #[serde(default)]
    pub with: serde_json::Map<String, Value>,
}

/// One thing done as a behaviour's instance is stopped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    #[serde(rename = "do")]
    pub does: String,
    #[serde(default)]
    pub with: serde_json::Map<String, Value>,
    /// A condition asked as it is to be done, of the settings and what is
    /// kept (`state.n > 0`): where it does not hold it is not done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

/// One of a behaviour's settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub name: String,
    /// `text`, `number`, `flag`, `list` or `table`.
    pub kind: String,
    /// What it is where nothing is said; none where it must be said.
    #[serde(default)]
    pub default: Option<Value>,
    /// What it is for, in a sentence. Several scripts that ship write it
    /// `says`, which was read as nothing until a page showed it.
    #[serde(default, alias = "says")]
    pub sentence: String,
    /// What a person reads it as where it is asked, in a few words (`How many must approve`); its name, where none.
    /// Its name stays what it is applied with.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// The values it may be, where it is one of a few (a text's `enum`):
    /// any other is refused as it is applied. Any, where none are said.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Value>,
    /// It need not be said, and is nothing where it is not (a script's
    /// `optional: true`, as a text's param with no default that was not
    /// required).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// What it names, where it names something there is, one of [`OFFERS`], in the word a table's field says it by:
    /// `blueprints`, which are begun by what it is handed to. A version said in it is asked for whoever applies it
    /// (`Engine::may_name_in`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<String>,
    /// Where it is handed a row, or a list of them, whole: the cells of a row that name such blueprints, each asked for
    /// the same, and so is what the row's `with` hands them ([`Setting::begins`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offers_in: Vec<String>,
    /// The words said there for something else, by the setting's own name or by the cell of a row: `work` of a stage's
    /// `does`. What takes the setting never looks one up as a blueprint, whoever has one called that.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub words: BTreeMap<String, Vec<String>>,
}

/// What a setting, or a field of a table, may say it names (`offers`).
pub const OFFERS: &[&str] = &[BLUEPRINTS];
/// Blueprints, each by its name or by its name and version.
pub const BLUEPRINTS: &str = "blueprints";

/// Something a behaviour that stands is begun for: a run of it each time
/// an event on `on` is said that has each field of `where` as written.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hears {
    /// What its handler is called, as a text's handler is (`waited`): the
    /// run begun for it is `on.<name>`, and it is the view's `by`. Where
    /// none is said, `heard-1`, `heard-2`, … in the order they are said.
    /// Beside the design, so that a behaviour that stands in for a text has
    /// its handlers called what the text's were.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The topic (`*` one segment of it, `**` any number); nothing for
    /// what is heard at a time of day (`at`).
    #[serde(default)]
    pub on: String,
    /// A time of day with its zone (`02:00 Europe/Zagreb`), which may name
    /// a setting (`${params.at}`): it is begun each day then, and once as
    /// it is back where the time came while the daemon was stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// Whether it hears only what is said from outside (by somebody, or a
    /// program asking), never what the factory says itself.
    #[serde(default)]
    pub outside: bool,
    /// Fields of the event's data and the value each must have: plain
    /// equalities. A value may name a setting (`${params.item}`), filled
    /// once when the behaviour begins to listen.
    #[serde(default, rename = "where")]
    pub matches: serde_json::Map<String, Value>,
    /// What events take their turn by, filled from the event
    /// (`${event.data.card}`); none where it hears one at a time.
    #[serde(default)]
    pub turn: Option<String>,
    /// Whose events: `project` (where nothing is said), `own` (its own
    /// and its children's), `fleet` (the factory's), `target` (those of
    /// the instance it is attached to) or `tree` (those of whatever was
    /// started under the same root as it was, and of nobody else who may
    /// say the topic). Beside the design,
    /// since what an instance says of itself (`instance.active`) carries
    /// nothing to match it by.
    #[serde(default)]
    pub scope: Option<String>,
    /// For something outside that cannot say what changed: an action asked
    /// on a timer, begun for each time what it gives is not what it gave
    /// last (the first reading is only where it begins), as a text's
    /// `poll:`. Its `with` may name settings (`${params.site}`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// Begun so often, as a text's handler on a timer (`every: 1m`): what
    /// it hears is the timer's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<String>,
    /// A condition asked of what it hears as it comes, and again when its
    /// turn comes where its runs take turns, as a text's handler's `when`
    /// (`event.data.n > 0`): where it does not hold, no run is begun.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// How long it waits for quiet, as a text's `debounce`: a burst of what
    /// it hears is one run, begun for the last of it once nothing more has
    /// come for so long.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub debounce: Option<String>,
    /// A condition of its settings (`params.paused`), asked as it begins to
    /// listen: where it holds, it takes nothing and its place among the
    /// events stays where it is, so that applied again with it no longer
    /// holding it is handed what was said meanwhile, in order (card 1637).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<String>,
}

/// An action asked on a timer, for what a behaviour hears by asking.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Poll {
    /// How often: a duration (`1m`), never less than the runner allows.
    pub every: String,
    /// The action asked, one of the behaviour's `does`.
    #[serde(rename = "do")]
    pub does: String,
    #[serde(default)]
    pub with: serde_json::Map<String, Value>,
}

/// A view and the answer a behaviour must give for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Case {
    /// What the case is, in a few words, for the sentence that says it
    /// failed.
    #[serde(default)]
    pub name: String,
    pub view: Value,
    pub answer: Value,
}

impl Meta {
    /// What it was named with and its version, as a cell names it.
    pub fn named(&self) -> String {
        crate::named(&self.name, &self.version)
    }

    /// Runs its cases against `next`: the first that answers otherwise is
    /// said, by its name or its place.
    pub fn check_cases(&self, behaviour: &dyn crate::Behaviour) -> Result<(), String> {
        for (at, case) in self.cases.iter().enumerate() {
            let named = match case.name.is_empty() {
                true => format!("case {}", at + 1),
                false => format!("the case `{}`", case.name),
            };
            match behaviour.next(&case.view) {
                Ok(answer) if answer == case.answer => {}
                Ok(answer) => {
                    return Err(format!(
                        "`{}` answers {named} with {answer}, and the case says {}",
                        self.name, case.answer
                    ));
                }
                Err(failed) => return Err(format!("`{}` failed {named}: {failed}", self.name)),
            }
        }
        crate::laidout::check(self)
    }
}

/// Why deciding an action a behaviour uses only where it is ([`Meta::optional`]) failed where it is not here, with what
/// more is known (`why`: a package not installed, a setting off). It begins alike whatever the action, so that the
/// behaviour, and a case of its meta, can tell it from the action failing.
pub fn not_here(action: &str, why: Option<&str>) -> String {
    let why = why.unwrap_or("nothing installed here brings it");
    format!("`{action}` is not here, and this blueprint uses it only where it is: {why}")
}

/// Whether `scope` may be among what a blueprint `requires` of whoever applies it: a scope the system checks
/// (`kernel::principal::named`), and none held only while elevated, which nothing that applies ever holds.
pub fn requires_well(scope: &str) -> bool {
    kernel::principal::named(scope) && !kernel::principal::elevated(scope)
}

/// Why `scope` may not be among what a blueprint `requires`, in a sentence.
pub fn requires_wrong(scope: &str) -> String {
    match kernel::principal::elevated(scope) {
        true => format!(
            "it requires `{scope}` of whoever applies it, which is held only by a person for a few minutes after \
             they confirm it is them, and never by what applies a blueprint: leave it out"
        ),
        false => format!(
            "it requires `{scope}` of whoever applies it, which is not a scope this factory checks: a scope is an \
             area, such as `http`, or one thing done in it, such as `http:send`"
        ),
    }
}

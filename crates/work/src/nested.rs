//! A board's hierarchy of card kinds, as plain values (card 1032): which
//! kinds a card of each kind may be part of, and what is said where a
//! change would go against it.
//!
//! A kind says the kinds a card of it may be part of (its `parents`, rows
//! of the same table of kinds): a Task part of a Feature, a Bug or an
//! Issue; a Feature part of an Epic. A kind that says none is held to no
//! rule, and that is how every board starts, so nothing changes for a
//! board until its people say so. A rule says what a card may be part of,
//! never that it must be part of something; a card of no kind is held to
//! none; a kind a rule names that is no longer there (taken to the Trash)
//! is passed over, and a rule that names only such kinds is none.
//!
//! What each kind is called and says is handed in (`kinds`), so the same
//! is asked of the rows a write holds and of what a reader was given.

/// A kind of card as the hierarchy reads it: what it is called and the
/// kinds, by id, a card of it may be part of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kind {
    pub title: String,
    pub parents: Vec<String>,
}

/// The kinds, by id, a card of `kind` may be part of, of those that are
/// there (`kinds`): nothing where it is held to no rule.
pub fn rule_of(kind: &Kind, kinds: &impl Fn(&str) -> Option<Kind>) -> Vec<String> {
    kind.parents
        .iter()
        .map(|parent| parent.trim().to_string())
        .filter(|parent| !parent.is_empty() && kinds(parent).is_some())
        .collect()
}

/// Whether a card of kind `kind` may be part of a card of kind `parent`
/// (each by id, `None` for no kind), as the board's kinds say.
pub fn may(kind: Option<&str>, parent: Option<&str>, kinds: &impl Fn(&str) -> Option<Kind>) -> bool {
    let Some(row) = kind.and_then(kinds) else { return true };
    let rule = rule_of(&row, kinds);
    rule.is_empty() || parent.is_some_and(|parent| rule.iter().any(|one| one == parent))
}

/// `Feature`, `Feature or Bug`, `Feature, Bug or Issue`.
pub fn either(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// What a kind is called, by id, as `kinds` has it: its id where it has
/// no title.
fn called(id: &str, kinds: &impl Fn(&str) -> Option<Kind>) -> String {
    kinds(id)
        .map(|kind| kind.title)
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| id.to_string())
}

/// A kind's rule in words: `a card of type Task may be part of only a
/// card of type Feature, Bug or Issue`.
pub fn rule_said(kind: &Kind, kinds: &impl Fn(&str) -> Option<Kind>) -> String {
    let named: Vec<String> = rule_of(kind, kinds).iter().map(|id| called(id, kinds)).collect();
    format!("a card of type {} may be part of only a card of type {}", kind.title, either(&named))
}

/// What a card of a kind is said to be, by its kind's id: `of type Epic`,
/// or `of no type`.
fn of_type(kind: Option<&str>, kinds: &impl Fn(&str) -> Option<Kind>) -> String {
    match kind.filter(|kind| kinds(kind).is_some()) {
        Some(kind) => format!("of type {}", called(kind, kinds)),
        None => "of no type".into(),
    }
}

/// Why card `card`, of kind `kind`, may not be part of card `parent`, of
/// kind `parent_kind`, as the board's kinds say; nothing where it may.
pub fn up_refused(
    (card, kind): (&str, Option<&str>),
    (parent, parent_kind): (&str, Option<&str>),
    kinds: &impl Fn(&str) -> Option<Kind>,
) -> Option<String> {
    if may(kind, parent_kind, kinds) {
        return None;
    }
    let row = kind.and_then(kinds)?;
    Some(format!(
        "{card} cannot be part of {parent}: {} (the board's hierarchy of card types), and {parent} is {}. Make it \
         part of one of those, or change what {} may be part of in the board's settings",
        rule_said(&row, kinds),
        of_type(parent_kind, kinds),
        row.title
    ))
}

/// Why card `card` may not become of kind `kind` while card `part`, of
/// kind `part_kind`, is part of it; nothing where it may.
pub fn down_refused(
    (card, kind): (&str, Option<&str>),
    (part, part_kind): (&str, Option<&str>),
    kinds: &impl Fn(&str) -> Option<Kind>,
) -> Option<String> {
    if may(part_kind, kind, kinds) {
        return None;
    }
    let row = part_kind.and_then(kinds)?;
    Some(format!(
        "{card} cannot be {} while {part} is part of it: {} (the board's hierarchy of card types). Take {part} out \
         of it first, or change what {} may be part of in the board's settings",
        of_type(kind, kinds),
        rule_said(&row, kinds),
        row.title
    ))
}

/// The hierarchy the owner's own board keeps (the owner, 2026-12-06:
/// "tasks should be the child of the features/bugs/issues"), offered as
/// one press: each kind, by the word it ships as, with the kinds it may be
/// part of, by theirs.
pub const TASKS_UNDER: Rules = &[("task", &["feature", "bug", "issue"])];

/// What a hierarchy offered says: each kind, by the word it ships as, with
/// the kinds it may be part of, by theirs.
pub type Rules = &'static [(&'static str, &'static [&'static str])];

/// The hierarchies offered as one press, by name: what each is called
/// where it is offered and what it says of each kind that ships.
pub const PRESETS: &[(&str, &str, Rules)] =
    &[("tasks", "Tasks under features, bugs and issues", TASKS_UNDER)];

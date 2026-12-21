//! The words the blocks here tell an agent, each a file of
//! `behaviours/std/prompts/` with its blanks (`blocks::told`), read as
//! the block is asked: a project's own first, then the factory's, so
//! that words a person changed while the daemon runs are told from the
//! next asking. A block's function is handed what tells them
//! ([`Teller`]): the action hands one that reads them where the runner
//! finds words, and a table of cases one that tells them as they ship.

use blocks::prompt;
use blocks::told::Prompt;

/// What tells a prompt's words with its blanks filled.
pub type Teller<'a> = &'a dyn Fn(&Prompt, &[(&str, &str)]) -> String;

/// The words as this program ships them, whoever changed them since.
pub fn shipped(prompt: &Prompt, with: &[(&str, &str)]) -> String {
    prompt.told(None, None, with)
}

/// The words as they are now for whatever `cx` was asked for: its
/// project's own, else the factory's, else as they ship.
pub fn now<'a>(cx: &'a runner::ActionCx) -> impl Fn(&Prompt, &[(&str, &str)]) -> String + 'a {
    move |prompt, with| prompt.told(Some(cx.engine()), cx.project(), with)
}

// How a piece of work is finished (`finished`): the word for a step and
// what each is said to be are read back from what the agent answers.
pub const FINISH: Prompt = prompt!("finish.md",
    takes: ["item", "steps", "checked", "step", "done", "later", "not_done"],
    needs: ["step", "done", "not_done"]);
pub const LATER: Prompt = prompt!("finish/later.md", takes: ["later"], needs: []);
pub const NAMED: Prompt = prompt!("finish/named.md", takes: ["item", "named"], needs: []);
pub const CUT: Prompt = prompt!("finish/cut.md", takes: ["item", "said"], needs: []);
pub const CUT_PLAIN: Prompt = prompt!("finish/cut-plain.md", takes: [], needs: []);
pub const CUT_TOLD: Prompt = prompt!("finish/cut-told.md", takes: ["checklist"], needs: []);

// Where its branch no longer merges (`reviews`).
pub const BEHIND: Prompt = prompt!("merge/behind.md", takes: ["did", "item", "files", "said"], needs: []);
pub const BEHIND_MORE: Prompt = prompt!("merge/behind-more.md", takes: ["files", "more"], needs: []);
pub const BEHIND_UNMARKED: Prompt =
    prompt!("merge/behind-unmarked.md", takes: ["did", "item", "unmarked", "said"], needs: []);
pub const UNMARKED: Prompt = prompt!("merge/unmarked.md", takes: ["files"], needs: []);
pub const GIT_SAID: Prompt = prompt!("merge/git-said.md", takes: ["conflict"], needs: []);
pub const CONFLICT: Prompt = prompt!("merge/conflict.md", takes: ["did", "item", "conflict"], needs: []);

// What a judge is shown of each entry (`contested::shown`).
pub const ENTRY: Prompt = prompt!("judge/entry.md",
    takes: ["letter", "way", "key", "unhidden", "said", "changed", "patch"],
    needs: []);
pub const WAY: Prompt = prompt!("judge/way.md", takes: ["way"], needs: []);
pub const UNHIDDEN: Prompt = prompt!("judge/unhidden.md", takes: [], needs: []);
pub const UNSAID: Prompt = prompt!("judge/unsaid.md", takes: [], needs: []);
pub const CHANGED: Prompt = prompt!("judge/changed.md", takes: ["changed"], needs: []);
pub const PATCH: Prompt = prompt!("judge/patch.md", takes: ["patch"], needs: []);

/// Every one of them.
pub const PROMPTS: &[Prompt] = &[
    FINISH,
    LATER,
    NAMED,
    CUT,
    CUT_PLAIN,
    CUT_TOLD,
    BEHIND,
    BEHIND_MORE,
    BEHIND_UNMARKED,
    UNMARKED,
    GIT_SAID,
    CONFLICT,
    ENTRY,
    WAY,
    UNHIDDEN,
    UNSAID,
    CHANGED,
    PATCH,
];

//! The words the agents tell an agent themselves, each a file of
//! `behaviours/std/prompts/` with its blanks (`blocks::told`), declared:
//! what fills each blank, and when, is the agents' (`agents::prompts`,
//! which offers each under the name it always had, and lists them all).
//! Declared here, below the agents, to keep that crate under its size
//! (card 1025).

use blocks::prompt;
use blocks::told::Prompt;

// Its brief (`told`), and what it may do (`allowed`).
pub const BRIEF: Prompt = prompt!("brief.md",
    takes: ["name", "product", "cli", "place", "wall", "keys", "memory", "docs", "allowed", "steps", "standing", "working_after"],
    needs: []);
pub const PLACE: Prompt = prompt!("brief/place.md", takes: ["cwd", "project"], needs: []);
pub const PLACE_PROJECT: Prompt = prompt!("brief/place-project.md", takes: ["project"], needs: []);
pub const KEYS: Prompt = prompt!("brief/keys.md", takes: ["keys"], needs: []);
pub const MEMORY: Prompt = prompt!("brief/memory.md", takes: ["most"], needs: []);
pub const WALL: Prompt = prompt!("brief/wall.md", takes: ["git"], needs: []);
pub const GIT_OFF: Prompt = prompt!("brief/git/off.md", takes: [], needs: []);
pub const GIT_READ: Prompt = prompt!("brief/git/read.md", takes: [], needs: []);
pub const GIT_COMMIT: Prompt = prompt!("brief/git/commit.md", takes: [], needs: []);
pub const GIT_WRITE: Prompt = prompt!("brief/git/write.md", takes: [], needs: []);
// What is only read all the same, since what git goes by there could not be held, told after that word.
pub const GIT_UNHELD: Prompt = prompt!("brief/git/unheld.md", takes: ["what", "why"], needs: []);
// Where it works as git has it, told beside what it may do with git (`git` of `brief/wall.md`).
pub const GIT_ON: Prompt = prompt!("brief/git/on.md", takes: ["branch", "tip"], needs: []);
pub const GIT_UNBRANCHED: Prompt = prompt!("brief/git/unbranched.md", takes: ["tip"], needs: []);
pub const WRITTEN: Prompt = prompt!("brief/written.md", takes: [], needs: []);
pub const HANDED: Prompt = prompt!("brief/handed.md", takes: ["name", "product"], needs: []);
// What the project it works in keeps for whoever works there, where the factory tells it (`guides`).
pub const GUIDES: Prompt = prompt!("brief/guides.md", takes: ["guides", "left"], needs: []);
pub const GUIDE: Prompt = prompt!("brief/guides/file.md", takes: ["path", "text"], needs: []);
pub const GUIDES_LEFT: Prompt = prompt!("brief/guides/left.md", takes: ["left"], needs: []);
pub const STEPS: Prompt = prompt!("steps.md", takes: [], needs: []);
pub const ALLOWED: Prompt = prompt!("brief/allowed.md",
    takes: ["held", "nothing", "groups", "device", "mode", "web", "signin", "cli"], needs: []);
pub const NOTHING: Prompt = prompt!("brief/allowed/nothing.md", takes: ["areas"], needs: []);
pub const GROUPS: Prompt = prompt!("brief/allowed/groups.md", takes: ["scopes"], needs: []);
pub const UNWALLED: Prompt = prompt!("brief/allowed/unwalled.md", takes: [], needs: []);
pub const WALLED: Prompt = prompt!("brief/allowed/walled.md", takes: [], needs: []);
pub const SHOWN: Prompt = prompt!("brief/allowed/shown.md", takes: ["reads", "changes"], needs: []);
pub const MODE: Prompt = prompt!("brief/allowed/mode.md", takes: ["mode", "means"], needs: []);
pub const WEB: Prompt = prompt!("brief/allowed/web.md", takes: [], needs: []);
pub const NO_WEB: Prompt = prompt!("brief/allowed/no-web.md", takes: [], needs: []);
pub const SIGNIN: Prompt = prompt!("brief/allowed/signin.md", takes: [], needs: []);
pub const DRAWN: Prompt = prompt!("brief/allowed/drawn.md", takes: ["draws"], needs: []);
pub const SUBSCRIPTION: Prompt = prompt!("brief/allowed/subscription.md", takes: [], needs: []);
pub const KEY: Prompt = prompt!("brief/allowed/key.md", takes: [], needs: []);
pub const NAMED: Prompt = prompt!("brief/allowed/named.md", takes: ["signin"], needs: []);

// How it ends a turn that may end more than one way (`turns`): the word
// and the choice are read back from its answer (`chosen`).
pub const CHOOSE: Prompt =
    prompt!("decision/choose.md", takes: ["decision", "options"], needs: ["decision", "options"]);
pub const CAME: Prompt =
    prompt!("decision/came.md", takes: ["decision", "options"], needs: ["decision", "options"]);

// Where it is asked (`heard`, `discussing`).
pub const ATTACH: Prompt = prompt!("channel/attach.md", takes: ["cli", "channel"], needs: []);
pub const IN_CHANNEL: Prompt = prompt!("channel/in.md", takes: ["channel", "attach"], needs: []);
pub const IN_THREAD: Prompt =
    prompt!("channel/thread.md", takes: ["channel", "cli", "attach", "root"], needs: []);
pub const EARLIER: Prompt = prompt!("channel/earlier.md", takes: [], needs: []);
pub const NEWEST: Prompt = prompt!("channel/newest.md", takes: ["author", "message"], needs: []);
pub const WHOSE: Prompt = prompt!("channel/whose.md", takes: ["agent", "project"], needs: []);
pub const THREAD_SHOWN: Prompt =
    prompt!("channel/thread-shown.md", takes: ["channel", "said", "asked"], needs: []);

// Who else takes part in a channel's discussions (`kernel::discussed::brief`).
pub const LEAD: Prompt = prompt!("discussion/lead.md", takes: ["advisors"], needs: []);
pub const ADVISOR: Prompt = prompt!("discussion/advisor.md", takes: ["lead"], needs: []);
pub const PEERS: Prompt = prompt!("discussion/peers.md", takes: ["peers"], needs: []);
pub const PLANS: Prompt = prompt!("discussion/plans.md", takes: [], needs: []);
pub const TURNS: Prompt = prompt!("discussion/turns.md", takes: ["turns"], needs: []);

// The documents to hand (`docs`).
pub const DESCRIBED: Prompt = prompt!("docs/described.md", takes: ["topic"], needs: []);
pub const KEPT: Prompt = prompt!("docs/kept.md", takes: ["documents"], needs: []);
pub const DOC_FILE: Prompt = prompt!("docs/file.md", takes: ["title", "path", "project", "cli"], needs: []);
pub const DOC_RECORD: Prompt =
    prompt!("docs/record.md", takes: ["title", "doc", "project", "cli"], needs: []);
pub const DOC_TABLE: Prompt =
    prompt!("docs/table.md", takes: ["title", "table", "project", "cli"], needs: []);
pub const ATTACHED: Prompt = prompt!("docs/attached.md", takes: ["card", "attached"], needs: []);
pub const ATTACHMENT: Prompt =
    prompt!("docs/attachment.md", takes: ["name", "media", "size", "who", "cli", "id"], needs: []);

// What a card is, as one asked on it is shown it (`carded`).
pub const IN_COLUMN: Prompt = prompt!("card/in.md", takes: ["status", "columns"], needs: []);
pub const GIVEN: Prompt = prompt!("card/given.md", takes: ["whose"], needs: []);
pub const UNGIVEN: Prompt = prompt!("card/ungiven.md", takes: [], needs: []);
pub const LABELS: Prompt = prompt!("card/labels.md", takes: ["labels"], needs: []);
pub const DUE: Prompt = prompt!("card/due.md", takes: ["due"], needs: []);
pub const REVIEW: Prompt = prompt!("card/review.md", takes: ["cli", "card"], needs: []);
pub const POLICY: Prompt = prompt!("card/policy.md", takes: ["policy", "cli", "card"], needs: []);
pub const WORKED: Prompt =
    prompt!("card/worked.md", takes: ["branch", "commits", "list", "stat", "cli", "card"], needs: []);
pub const UNWORKED: Prompt = prompt!("card/unworked.md", takes: [], needs: []);
pub const UNSAID: Prompt = prompt!("card/unsaid.md", takes: [], needs: []);
pub const UNHAPPENED: Prompt = prompt!("card/unhappened.md", takes: [], needs: []);
pub const UNCOMMENTED: Prompt = prompt!("card/uncommented.md", takes: [], needs: []);

// What a channel to make an extension in is opened with (`channelled`'s `extending`, card 1123): what the factory's
// conductor says there for the person, and what it tells the agent the channel is for.
pub const EXTENSION_EXPLAINED: Prompt = prompt!("conductor/extension.md", takes: ["product", "cli", "name", "agent", "person", "guide"], needs: []);
pub const EXTENSION_ASKED: Prompt = prompt!("conductor/extension-asked.md", takes: ["product", "cli", "name", "agent", "person", "guide"], needs: []);

/// Every one of them, but those told on a page, which are the pages' (`agents::prompts::every`).
pub const PROMPTS: &[Prompt] = &[
    BRIEF,
    PLACE,
    PLACE_PROJECT,
    KEYS,
    MEMORY,
    WALL,
    GIT_OFF,
    GIT_READ,
    GIT_COMMIT,
    GIT_WRITE,
    GIT_UNHELD,
    GIT_ON,
    GIT_UNBRANCHED,
    WRITTEN,
    HANDED,
    GUIDES,
    GUIDE,
    GUIDES_LEFT,
    STEPS,
    ALLOWED,
    NOTHING,
    GROUPS,
    UNWALLED,
    WALLED,
    SHOWN,
    MODE,
    WEB,
    NO_WEB,
    SIGNIN,
    DRAWN,
    SUBSCRIPTION,
    KEY,
    NAMED,
    CHOOSE,
    CAME,
    ATTACH,
    IN_CHANNEL,
    IN_THREAD,
    EARLIER,
    NEWEST,
    WHOSE,
    THREAD_SHOWN,
    LEAD,
    ADVISOR,
    PEERS,
    PLANS,
    TURNS,
    DESCRIBED,
    KEPT,
    DOC_FILE,
    DOC_RECORD,
    DOC_TABLE,
    ATTACHED,
    ATTACHMENT,
    IN_COLUMN,
    GIVEN,
    UNGIVEN,
    LABELS,
    DUE,
    REVIEW,
    POLICY,
    WORKED,
    UNWORKED,
    UNSAID,
    UNHAPPENED,
    UNCOMMENTED,
    EXTENSION_EXPLAINED,
    EXTENSION_ASKED,
];

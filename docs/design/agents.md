# Agents of no project, holding nothing until given, and templates (card 870)

A design for the @agents council (council-opus-1 to -3). It is written
on `review/870-agents` from release `b1436f8af`. Every claim about
today's code is cited by file and line on that commit.

On that commit, 859's C1 to C3 have landed: room made, who looks after
an instance, and conductors that adopt (`git log b1436f8af`, the commits
"card 859, C1" to "C3"). C4 (each project's bot) has not landed. 865 is
approved for G1, G3 and G4 (`review/865-primitives`) and none of it is
built: there is no `crates/resources`.

## The owner's direction

Card 870 holds the owner's words (2026-12-03). The owner had asked why a
page of no project cannot have a visual made:

> lets make agents factory owned by default so we have some able to
> work across projects. if a user wants to make an agent project /
> resource scoped thats fine. and maybe not factory by default just
> assume no permissions at first unless created from some sort of agent
> template

The card and the coordinator's brief add:
- a new agent works in no project unless one is said, and holds no
  scopes unless given them;
- agent templates give a starting set; they are shipped, and also a
  person's own, editable files or rows and never constants;
- Add agent (in the client and `mw agent add`) starts by choosing a
  template or none;
- a page of no project asks any agent the asker may ask that holds what
  visualise takes;
- existing agents keep exactly what they have, and fleets go on making
  their own agents (a fleet's row is their template);
- what an agent of no project may touch is only what its scopes, and the
  groups it is let into, allow. This agrees with 865: an agent scoped to
  a group is a member of it;
- it is built after 859's C4, which touches the same code.

## In one page

- **Much of it is there already.** A slot's project is optional
  (`crates/agents/src/lib.rs:203`). An agent of no project works in a
  folder of its own, `<data>/slots/<name>`, behind its wall
  (`turns.rs:246`-`258`, `walled.rs:281`-`292`). Picking already treats
  an agent of no project as anybody's (`picking.rs:54`, `:82`-`83`).
  What is missing is:
  - the default, which is the project in view in the client;
  - holding nothing: an empty list of scopes means "what an agent usually
    holds" all the way down (`behaviours/src/agent.rs:41`,
    `agents/src/actions.rs:691`-`697`);
  - working in the project of the work it was given: today a turn of an
    agent of no project with a working folder is refused
    (`turns.rs:261`-`266`, asked at `actions.rs:396`-`397`);
  - a home for a visual of a page of no project
    (`topics/src/visuals.rs:78`-`81`).
- **Holding nothing.** A new agent made at any door by hand holds no
  scope unless it is given some, or it is made from a template. A fleet's
  row with no `holds` still gives what an agent usually holds
  (`AGENT_SCOPES`, `kernel/src/principal.rs:307`-`308`): the row is the
  fleet's template. One new param of `std/agent`, `usual`, tells the
  two apart.
- **Templates are files**: parts of the application project
  (`agents/<name>.toml`), as words and settings are today
  (`shaped/src/catalog.rs:1`-`17`).
  - Five ship: project worker, reviewer, visual maker, channel assistant,
    and helper (what a hand-added agent holds today, which the first-run
    story chooses by name).
  - The client's dialog begins on None.
  - A person changes a shipped one or writes their own beside it, and an
    upgrade carries their changes as it carries any part's.
  - A template never says what lets a program past its wall or at a
    secret, and holds at most what a file heard saved may be applied
    with. One written by any hand but the template routes is not used
    until a person holding all it gives vouches for it (§3.6).
- **Where an agent of no project works**: a setting of its slot, `works`.
  - `own` (its own folder): what every agent of no project does today,
    and the value every existing slot keeps.
  - `asked`: the project of what it is asked about (the run's, the
    card's, the channel's, the page's), else its own folder. This is the
    default for a new agent of no project.

  A turn keeps where it works as its `project`, the column that already
  says whose a turn is and which journal keeps it, so a restart works it
  in the same folder and the turn goes with that project.
- **Scoped to a project or group** keeps today's meaning: it works in that
  group's folder, takes that group's work by role, and reports there.
  Scopes stay factory-wide for every agent, as they are today (a
  `Principal` has no project, `kernel/src/principal.rs:22`-`42`).
  Narrowing an agent's scopes to the groups it is let into waits for
  865's per-group access (§11.1 there), where "an agent of a group is a
  member of it" becomes the membership rule. Until then, holding nothing
  by default narrows what new agents can reach.
- **A page of no project** asks for a visual the way a project's page
  does, through `std/visualise` version 7. That version is applied with
  no project and looked after by the factory's conductor. The visual is
  kept as an attachment of the page (`Records::attach`) and played
  through the sandboxed view that already serves a page attached to a
  record (`served/src/attachments.rs:207`-`240`). Work of no project goes
  to agents of no project, or to one named. Agents are passed over where
  the asker does not hold what they hold.
- **Phases**: A0 room in `agents` (at 14,996 of 15,000), A1 holding
  nothing and templates, A2 pages of no project, A3 agents that work where
  they are asked. Every phase comes after 859's C4. A3 is the hard part,
  and it can land later without holding the rest up (§7).

## Contents

1. Today
2. The model
3. Templates
4. What changes at each door
5. Visuals and other asks on pages of no project
6. Carry-over
7. Phasing and sizes
8. Risks and open questions
9. Round 1
10. What was read

## 1. Today

### 1.1 Where an agent's project is assumed

A slot's `project` is an `Option<String>` (`crates/agents/src/lib.rs:203`).
Said empty to `agent.ensure`, it is none (`lib.rs:292`-`294`;
`actions.rs:686`-`688`). Each place below reads it:

| Where | What it reads | An agent of no project today |
|---|---|---|
| **Working folder** (`Agents::workdir`, `crates/agents/src/turns.rs:240`-`283`) | the project's folder, or `cwd` inside it | `<data>/slots/<name>` (`turns.rs:253`; `config.home` is `<data>/slots`, `crates/api/src/lib.rs:255`); in a kept channel, `<data>/slots/<name>/kept/<channel>` (`kept.rs:416`-`418`). **A turn handed a `cwd` is refused**: "`cwd` is a directory of the agent's project, and `<name>` works in none" (`turns.rs:261`-`266`), asked as the step chooses (`actions.rs:396`-`397`) |
| **Home** (`Agents::home_for`, `kept.rs:423`-`428`) | nothing of the project | `<data>/slots/<name>/home`, as every agent; the token beside it at `<data>/slots/<name>/token` (`credential.rs:45`-`46`) |
| **Wall** (`Agents::behind`, `walled.rs:196`-`405`) | the project's folder, its `.lanes`, its `.git`, what its tables keep private (`walled.rs:246`-`306`) | its own folder to change, with `kept/` hidden outside a kept turn (`walled.rs:281`-`292`). The token stays read-only: entries are bound nearest last, and within one folder the stricter (`crates/hosting/src/wall.rs:386`-`388`) |
| **Git** (`repository::show`, `walled.rs:269`-`279`; `kept_is_held`, `repository.rs:15`-`16`) | the project's repository | none: the branch of no project shows no repository (`walled.rs:281`-`292`), and `kept_is_held` answers false |
| **Where it is told it works** (`told.rs:161`-`168`, `brief/place.md`, `brief/place-project.md`) | the project, and `cwd` | nothing is said |
| **Its environment** (`lib.rs:802`-`815`) | `MW_PROJECT` (by `brand::env_var`) | not set |
| **Keys of an environment** (`keys.rs:129`, `:179`) | the slot's project and environment | none |
| **Which words it is told** (`Agents::told(prompt, project, ..)`, e.g. `told.rs:67`, `:88`, `:144`) | a project's own `prompts/` first | the factory's, else what ships |
| **Where its turns are kept** (`together.rs:111`-`116`, `filed.rs:215`-`217`) | the project's journal | the factory's |
| **The project folder held during a turn** (`turns.rs:512`-`515`) | `turn.project` | nothing held |
| **Work asked of a role** (`could_take`, `picking.rs:70`-`103`) | the project asked for | "One that is no project's is anybody's" (`picking.rs:54`): it is a candidate for every project's role, put after that project's own (`picking.rs:99`-`103`) |
| **Being given a card** (`assign.rs:176`-`180`, `ours`) | the card's project | any project's card |
| **A named agent in a step** (`actions.rs:99`-`111`) | named beside a role, it must be of the run's project | of a project run, not "ours": the work goes as if none were named, and it may still be chosen by role |
| **A channel's messages** (`heard.rs:15`-`23`, `told_whose`; `channel/whose.md`) | told it answers "for `<project>` alone" in a channel not its project's | told nothing of whose it is |
| **Handing on when stopped** (`stopping.rs:99`) | another of the same role and project | another of the same role and of no project |
| **A project deleted for good** (`forgotten.rs:47`-`60`, `:111`) | its agents are stopped and taken away | untouched |
| **The fleet** (`std/fleet`, `std/arrangement`, `std/role` to `std/agent`, `crates/behaviours/src/arrangement.rs:238`, `role.rs:133`, `agent.rs:118`-`124`) | each agent applied in the fleet's project | (a fleet has no agents of no project) |
| **Members' Agents tab** (`ui/src/agentbands.ts:10`-`14`) | a band per project | the band `Factory`, shown only under All workspaces |
| **Add agent in the client** (`ui/src/views/addagent.tsx:177`-`179`, `:418`-`419`) | begins on the project the page is narrowed to | "No project" is offered, not chosen first |
| **`mw agent add`** (`crates/cli/src/collab.rs:426`, `"project": args.value("project")`) | `--project` | none where not said |

### 1.2 What a new agent holds today

- `kernel::principal::AGENT_SCOPES` is `projects, channels, board, records,
  blueprints:read, agents:read, fleet:read, search`
  (`crates/kernel/src/principal.rs:303`-`308`). `/api/meta` hands it as
  `agent_scopes` (`crates/api/src/routes/mod.rs:261`). The client
  pre-fills the add dialog with it (`ui/src/views/addagent.tsx:170`) and
  marks it as the usual (`agentlist.tsx:164`, `holds.tsx:115`).
- It is given in four places:
  - `Agents::ensure` gives it to a new slot whose spec says no scopes
    (`ensured.rs:209`-`214`);
  - `agent.ensure` gives it where `scopes` is said empty: "a row whose cell
    was emptied goes back to that" (`actions.rs:691`-`697`);
  - `std/agent`'s `holds` says "what an agent usually holds, if empty"
    (`crates/behaviours/src/agent.rs:37`-`42`), so **an agent added by
    hand cannot be made to hold nothing**: `byhand::give` with an empty
    list applies `holds: []` (`setup/src/byhand.rs:136`-`140`);
  - an external agent is invited with it and `inbox`, unless the inviter
    says (`external.rs:67`-`72`).
- `mw help agent` says the same: "With no `--scope` … a new one what an
  agent usually does" (`crates/manual/src/help_who.rs:28`-`33`). The
  command sends `scopes: null` where none is said (`cli/src/collab.rs:398`-`402`).
- A fleet's first rows say no `holds` (`behaviours/src/tables.rs:244`-`259`),
  so a fleet's architect, worker and reviewer each hold `AGENT_SCOPES`.
  The reviewer is told so in `permission: read` alone.
- `people::issued` falls back to `AGENT_SCOPES` for an agent credential
  issued with none (`crates/people/src/issued.rs:36`-`38`). Every agent's
  credential is issued with its slot's scopes said (`credential.rs:30`,
  `external.rs:240`), so the fallback is never reached for an agent.
- **A slot holding nothing works.** Its credential holds nothing.
  - Its answers are said by the daemon on the asker's leave, without
    asking its own scopes (`docs/working/security.md`, the item "An agent's
    answer to what it was asked …"; `Channels::post_answer`,
    `Records::answer`).
  - Its brief says what it holds by area, and a sentence for what it holds
    nothing of (`agents/src/allowed.rs:23`-`35`,
    `behaviours/std/prompts/brief/allowed/nothing.md`).
  - A people group may still give it scopes (`people::groups`;
    `security.md`, *Scopes, people and groups*).

### 1.3 What this means

- An agent of no project exists and works, in its own folder. The client
  rarely makes one, because the dialog begins on the project in view.
- Such an agent is a candidate for every project's work by role, and
  for every project's cards. Given a card, its turn is refused, since a
  card's turn hands a worktree as `cwd` (`behaviours/src/turn.rs:166`,
  `:184`) and an agent of no project cannot take one. So today "working
  across projects" works only for asks that hand no folder: a channel's
  message, a consult, a page's reply.
- "Holds nothing" cannot be said at any door.
- A visual of a page needs the page's project: to name the agent's role
  among that project's agents, to write the file (`fs.write` requires a
  project, `crates/studio/src/actions.rs:751`-`765`), and to serve it from
  that project's pages.

## 2. The model

### 2.1 An agent of no project

An agent of no project is the factory's. It is listed in the band
`Factory` (`ui/src/agentbands.ts:23`), is applied by its own `std/agent`
instance with no project, and is looked after by the factory's conductor
(`conducting/src/answer.rs:31`-`38`: each place's conductor by its
project, the factory's for none).

**Where it works** is its slot's new setting `works`:

| `works` | Working folder | Wall | Git | Told | Environment |
|---|---|---|---|---|---|
| `own` | `<data>/slots/<name>` (and its kept channels' folders), whatever it is asked about: today's behaviour | as today (`walled.rs:281`-`292`) | none | nothing of a project | no `MW_PROJECT` |
| `asked` | the project of what the turn is about (its **place**: below), as an agent of that project would; with no place, its own folder | as an agent of that project's, with that project's private tables hidden (`walled.rs:246`-`306`, run on the place in place of `slot.project`) | that project's repository, as far as the slot's `git` says (`repository::show`) | `brief/place.md` or `brief/place-project.md` with that project; the channel words of `whose.md` are not said, since it is of none | `MW_PROJECT` = the place; no environment, so no environment's keys (an agent of no project is under none, `keys.rs:179`) |

**Its home** is `<data>/slots/<name>/home` either way, so what its program
keeps of its conversations stays its own. A conversation its program held
in one folder is begun afresh in another, as today for a moved agent
(`agents::remembered`; `docs/working/agents.md`, *Walls, homes and what an
agent is told*). An agent of no project asked in turn about shop and then
lab begins each conversation in the folder it was held in, which is
right.

**A turn's place** is the project of what it is asked about. The daemon
reads it from a row, never from what a request hands in:

| Who asks | Its place |
|---|---|
| a step: `agent.task` and a council's seats through `ask` (`actions.rs:423`; `council.rs:38`), `agent.consult` (`actions.rs:885`) | the run's project (`cx.project()`, the instance's row) |
| a card (`carded.rs:255`) | the card's project |
| a channel's message (`heard.rs:444`) | the channel's project, where it has one |
| a page's reply (`topical.rs:126`) | the page's project (`Topics::project_of`), where it has one |

These five are every place a `TurnRequest` is made (round 1 confirmed it).
`TurnRequest` gains `place`, set only there; no route takes one.

**The place is kept as the turn's `project`**, which the turn already
carries. No new column is needed (round 1, opus-3 4):
- Today the column says whose a turn is: "Its turns are its project's.
  A turn says so in the write that queues it, copied there from what the
  database keeps of its slot" (`slotted/src/apart.rs:10`-`24`). The
  empty text means an agent of no project (`apart.rs:23`-`24`).
- It chooses the journal that keeps the turn (`together.rs:111`,
  `filed.rs:215`-`225`).
- It is what a move of the project apart takes, and what the database
  holds fixed: `turns_project_stays` refuses a change of `project` once
  written, and a change of `slot` once begun (`schema.rs:269`-`274`).

For a turn of an agent of no project with `works = asked` and a place,
`queue` writes the place there in place of the slot's project
(`together.rs:111`-`116`, and `?19`, `:148`). Everything that follows a
turn's `project` then follows its place, as it does a project's own
agent's turn:
- The turn is kept in that project's journal where the project keeps
  turns apart (`filed.rs:215`-`217`).
- It goes with the project when the project is moved apart. The move is
  handed the turns whatever the project's journal keeps
  (`apart.rs:95`-`104`, "a turn that says the project, of an agent that
  was given to another since …").
- It is found by its agent wherever it is kept, through `may_hold` and
  `every_turns` (`filed.rs:232`-`245`).
- It is counted in a card's cost, which reads every journal
  (`kept.rs:697`-`714`).
- It holds that project's folder while it works (`projects::using` on
  `turn.project`, `turns.rs:512`-`515`, unchanged).

The one change to the rule of `apart.rs:12`-`14` is where the value
comes from: for these turns it is the project of what was asked about,
read from that thing's own row. The rule's reason still holds: the agent
cannot take work it did into another project, because the trigger keeps
it fixed.

The turn is worked where its row says, whatever its slot's `works` says
later. `works` decides only what a new turn's row is written with.

**For an agent of a project nothing changes.** Its place is always its
project, as today, whatever asked it: a channel not its project's still
tells it "you answer for `<project>`" (`channel/whose.md`).

**What its turn holds while it works** follows the place:
- the folder in use (`projects::using`, `turns.rs:512`-`515`);
- the hidden folders of other work on the same item (`hidden`);
- what is kept from it (`Projects::kept_from`, `walled.rs:298`-`306`).

**Handed on when its agent is stopped** (`hand_on`,
`stopping.rs:91`-`124`). Today a turn goes to another active agent of the
same role and the same project, where `other.project == slot.project`
(`:99`). After A3, a turn placed in a project, of an agent of no project,
is handed only to an agent of no project with `works = asked` (round 1,
opus-1 4). The trigger lets a waiting turn change its slot and never its
project (`schema.rs:270`-`274`), so it is worked where it was placed.

**A project put in the Trash** (`Projects::forget`; 859 C6): forgetting
takes the project's folder out of what `dir_of` finds
(`projects/src/lib.rs:650`). A turn placed there that begins meanwhile is
refused, "its project `<id>` is gone" (`turns.rs:247`-`252`), exactly as
a turn of that project's own agent is. One given back works again.
Nothing else is done, since a project in the Trash stops nothing
(`docs/working/projects.md`, *Applying what a project lacks, and
forgetting a project*).

**A project deleted for good** (`forgotten.rs`):
- waiting and in-hand turns placed there, of agents of no project, are
  failed in the same pass that stops the project's agents;
- finished turns placed there are left as the project's own agents'
  finished turns are. Removing an agent keeps its turns as text
  (`docs/working/agents.md`, *Removing an agent*: "What stays … turns").
  Where the project kept turns apart they went into its journal with it.

Removing the prompts of every finished turn of a deleted project would be
a change for all turns, not only these: §8, question 15.

### 2.2 Scoped to a project or a resource group

"Scoped" keeps the one meaning a project gives an agent today:
- it works in that project's folder;
- it is asked for that project's work by role, before anybody else
  (`picking.rs:99`-`103`), and never for another project's work by role
  (`picking.rs:82`-`83`);
- it is given that project's cards (`assign.rs:178`-`180`);
- its turns are kept in that project's journal;
- it is applied by an instance in that project, which that project's
  conductor looks after;
- it is taken away with that project when the project is deleted for good.

A resource group is today's project (865 §1, §3: "a person-facing word
only, and every internal tag stays `project`"). Scoping to a group is
therefore `--project <id>`, `mw agent move <name> <project>` and the
client's "Works on", with no new field. 865 §1 already lists an agent's
group as "its slot's project".

**What scoping does not do, today or after this card**: narrow what its
credential reaches. A `Principal` carries scopes and no project
(`kernel/src/principal.rs:22`-`42`). An agent of shop holding `board` may
change lab's board, as may a person holding it. Narrowing is per-group
access, which 865 designed apart (§11.1, "Who is a member: accounts,
agents and people groups, tagged `member:project:<id>`"). When that
lands:
- an agent scoped to a group is a member of it;
- an agent of no project is a member of no group, and reaches a private
  group only where it is made a member.

This card says so plainly where people see an agent's scopes (§4), and
narrows what new agents reach in the meantime by having them hold nothing
until given.

**Work of no project goes to agents of no project.** Today a run of no
project asking a role is answered by any project's agent of that role
(`picking.rs:82`-`83`: `theirs` needs a project asked). After A2, an
agent of a project is a candidate only for work of that project, unless
it is named:
- `theirs` becomes `slot.project.is_some() && slot.project.as_deref() != project`;
- a named agent stays the one asked, as `ours` already lets it be for a
  run of no project (`actions.rs:105`).

This changes what existing setups do (round 1: opus-1 5, opus-2 5,
opus-3 6), so here is exactly where it reaches:
- `could_take` has three callers. `served/src/rules.rs:41` and
  `assign.rs:203` always pass a project. Only `pick`
  (`actions.rs:135`) passes the run's, which may be none, and `pick`
  serves `agent.task`, `agent.consult` and a council's seats.
- **What ships.** Every shipped blueprint that asks by role runs in a
  project:
  - `std/judge`, `std/judge-scores` and `std/feature-round` say
    "The project it works in" (`judge.js:27`, `judge-scores.js:20`,
    `feature-round.js:28`);
  - `std/design` is the project's designer (`design.js:1`-`7`);
  - the Rust stages are a fleet's.

  `std/visualise` asks by role, and is refused before it is applied on a
  page of no project today (`visuals.rs:78`-`81`). So nothing that ships
  is changed by it.
- **What a factory made itself**: a blueprint of its own, applied with no
  project, that asks by role. A2's card lists these on the owner's
  factory before it is installed: the live instances of no project, and
  for each its blueprint's `does`, read with `mw runs` and
  `mw blueprint show`. It says each one's role and who would answer it
  after A2. Where one relies on a project's agent, the owner names that
  agent in it, or gives it an agent of no project in that role.

**Work that hands a folder goes only to an agent that can work there**
(round 1, opus-3 2). Today an agent of no project is offered every
project's cards (`assign.rs:178`-`180`) and every project's role asks
(`picking.rs:82`-`83`). Its turn is then refused when it is handed a
worktree (`turns.rs:261`-`266`, checked at `actions.rs:396`-`397`). From
A1:
- giving a card (`ours`, `assign.rs:178`-`180`, and `freest`,
  `:201`-`209`) leaves out an agent of no project that cannot take a
  folder;
- a step that hands a `cwd` (`ask`, `actions.rs:396`) chooses among
  those that can take one. One named that cannot is refused, with the
  sentence `workdir` says today.

Until A3, "cannot take a folder" is every agent of no project, which is
what today's refusal already means. From A3 it is an agent of no project
with `works = own`. A step that hands no folder (a consult, a channel's
message, a page's reply) offers agents of no project as today.

### 2.3 With 865 and 859

- **865.** An agent's address is `agent:<name>` and its group is its
  slot's project (865 §1). An agent of no project has no group, as a
  process of no project has none (865 §3). The workspace tree (G3) does
  not hold agents. Resource types (G4) do not touch agents. Per-group
  access (§11.1) is where "a member of a group" is designed; §2.2 above
  is what this card says it must keep.
- **859.** An agent's own `std/agent` instance is applied at the top,
  in its project or in none, and is looked after by that place's
  conductor (C2, C3, landed).
  - Moving an agent applies its text in the new place and stops the old
    one (`setup/src/byhand.rs:86`-`92`), so its conductor follows it.
  - A conductor holds only `blueprints:run`, `blueprints:read` and
    `projects:read` (`kernel::CONDUCTOR_SCOPES`; `security.md` lines
    49-63), so it makes and changes no agent: templates are applied by
    people and by blueprints holding `agents:write`.
  - C4 changes `heard.rs` and `discussing.rs` (859's `conductor-cards.md`,
    C4 *Files*), which A3 touches too; so A3 comes after C4, as the card
    says.

### 2.4 Who may give an agent what

Unchanged, and the same at every door, a template included:

| What | Who | Where it is held |
|---|---|---|
| add or change an agent by hand | `agents:write` and `blueprints:run` (it is applying `std/agent`) | `ensured.rs:143`; `byhand::may_apply` (`byhand.rs:441`-`450`) |
| any scope | whoever holds it: "An agent never gets more than the one creating it has" | `ensured.rs:209`-`214`, `external::may_give` (`external.rs:410`-`417`) |
| nothing held only while elevated | nobody | `refuse_kept`, `ensured.rs:146`-`148` |
| a sign-in drawn | `secrets:use` | `ensured.rs:151`-`154` |
| `permission: full` | `shell` | `ensured.rs:235`-`241` |
| no wall, more of the device, outliving the daemon, the web | `shell`; by hand also `elevated:grant` | `Agents::wall_of`, `extensions::unasked::outlives`, `web`; `byhand::past_its_wall` (`byhand.rs:111`-`120`) |
| a project to work in | `agents:write` and holding what the agent holds | `Agents::may_move` (`moving.rs:84`-`95`) |
| a people group's scopes | `admin`, nobody giving through a group what they do not hold | `security.md`, *Scopes, people and groups* |
| its own slot | never the agent | `own::not_its_own` |

And for giving it work:
- whoever asks holds what it holds, and `shell` where it is `full`
  (`actions.rs:142`-`153`);
- on a card, it may read the card (`carded.rs:291`-`312`).

**One change (A2):** where a step chooses by role, an agent the asker
could not ask is passed over, and the next is chosen. Today the first
candidate is chosen and the step then fails on it (`actions.rs:142`-`153`
run after `could_take`).

Where this happens, exactly (round 1, opus-1 5, opus-3 5):
- **Before the factory's own dispatch rule.** The test runs on `could`,
  after `not` is taken out and before `dispatched` (`actions.rs:135`-`137`).
  So a person's rule (`dispatch::chosen`, `:193`) chooses only among
  agents the asker may ask.
- **A conversation's holder is not passed over** (`actions.rs:118`-`124`).
  A conversation is not moved to another agent without anyone saying so,
  so a holder the asker cannot ask fails the step with today's sentence.
- **A named agent** fails the step with today's sentence too.
- **Why, when nobody is left.** Where every candidate was passed over,
  `agent.task` and `agent.consult` with `if_available` answer
  `available: false` with `passed`: each passed-over agent's name and
  why ("holds `records:write`, which `<asker>` does not"). So the blueprint
  can say why, and does not say there is nobody (`std/visualise` 7, §5.1).
  The output is described in the actions' specs, so `passed` is a new
  output field, absent where nobody was passed over.

## 3. Templates

### 3.1 Where they live

Templates are files in the folder `agents/` of the application project:
a new kind of part, `template` (`shaped::catalog::Kind`,
`catalog.rs:40`-`47`; `kind_of`, `:73`-`88`, with `agents/<name>.toml`).

- **The shipped ones** are the texts `behaviours/std/agents/<name>.toml`,
  listed in `behaviours::TEMPLATES` beside `SCRIPTS` and `words::WORDS`,
  and so parts like any other (`catalog::shipped`, `:139`-`169`).
  - A file changed in the application project is the factory's own and
    read first (`Shaped::own`).
  - An upgrade writes a file that was left unchanged again, quietly. A
    changed file whose shipped version changed too gets a card with the
    two put together (`shaped/src/lib.rs:29`-`36`).
- **A person's own** is any other `agents/<name>.toml` there. It is the
  factory's own from the start, never offered an upgrade, and taken away
  by removing the file (into the Trash, as any file of a project).
- **Checked as it is saved.** `shaped::followed` refuses an unfit one, as
  it does a setting or a theme (`followed.rs:107`-`125`, `part.refused`),
  and an unfit one is not offered.
- **A factory without its application project** (it declined the
  workspace, or was never offered it: `shaped/src/lib.rs:78`-`91`) offers
  the shipped templates as they ship. Saving one's own is refused there
  with what to do: "templates of your own are files of the application
  project, which this factory has not got: `mw part set-up` gives it"
  (`cli/src/parted.rs:9`).

**Why files, and not rows as saved setups are**
(`crates/setup/src/setups.rs:1`-`18`):
- A template is a list of settings a person reads and edits whole, as a
  setting's part is (`settings/std/<name>.toml`, "what a behaviour that
  ships in Rust is applied with").
- The parts already carry a person's changes across upgrades with a merge
  offered as a card. Rows would need that built again.
- An agent can write one as it writes any file of the application project.

### 3.2 What one says

TOML, one key per setting, each a param of `std/agent` by its name (as
`std/agent` takes them, `behaviours/src/agent.rs:21`-`87`), plus five of
its own:

```toml
# agents/worker.toml
title = "Project worker"          # what it is offered as
says = "Works the cards of one project's board, one at a time."
project = "ask"                   # "ask": the door asks which group, beginning on the one in view; "none": no project
role = "worker"
holds = ["projects", "channels", "board", "records", "blueprints:read", "agents:read", "fleet:read", "search"]
permission = "edit"
told = "You work the cards of this project's board, one at a time. ..."
```

A template of no project says where its agents work, `works = "asked"`
or `"own"` (§2.1); left out, a new agent of no project's default. The
key is read and kept from A1 and applied from A3. Until A3 the door says
nothing of it, and an agent of no project works in its own folder. So
the shipped files are written once, with `works`, and A3 changes no
shipped file (round 1, opus-3 3).

- **Its own keys**: `title` (needed), `says`, `project` (`ask` or
  `none`; `ask` where it is left out), `offered` (`false` hides a
  shipped one from the doors without changing it), `first` (`true`:
  the one the client's dialog begins on; where several say it, the first
  by name; where none does, None).
- **What it may say of `std/agent`**: `role`, `rank`, `told` (the param
  `instructions`), `permission` (`read` or `edit`), `holds` (within the
  ceiling, §3.6), `git`, `steps`, `on_stop`, `order` and `works`.
- **What it may not say**:
  - `name`, `adapter`, `model` and the channel, which are chosen at the
    door each time, since a template is used for many agents;
  - everything that lets a program past its wall, at a secret, or
    beyond the factory: `wall`, `reads`, `changes`, `outlives`, `web`,
    `secrets`, `signins` and `permission = "full"` (§3.6).

  Any key not listed is refused, by name.
- `holds = []` says nothing is held; leaving it out also says nothing is
  held. A template that means what an agent usually holds says it in full,
  as the worker does: no word hides a list.
- **Read by** a pure function, `shaped::templates::read(text) ->
  Result<Template, String>`, which takes TOML and gives a `SlotSpec` part
  and params, or a sentence naming the line. It has a table of cases in
  the shaped suite. It goes in `shaped` (2,676 lines), which reads TOML
  already (`crates/shaped/Cargo.toml:40`), holds the factory's own text
  or what ships, and hands the result to `setup::byhand::add` (`setup`
  comes before `shaped`).

### 3.3 The ones that ship

| Template | `project` | `works` | `role` | `holds` | `permission` | Why so |
|---|---|---|---|---|---|---|
| **Project worker** (`worker.toml`) | ask | — | `worker` | `AGENT_SCOPES` as listed | `edit` | what a fleet's worker holds today (its row says no `holds`: `tables.rs:251`-`253`, so it holds the usual), told the fleet worker's first row's words |
| **Reviewer** (`reviewer.toml`) | ask | — | `reviewer` | `AGENT_SCOPES` as listed | `read` | what a fleet's reviewer holds today (`tables.rs:254`-`257`), with its words |
| **Visual maker** (`visual-maker.toml`) | none | asked | `tutor` | `records:read`, `records:write` | `read` | what `std/visualise` asks of a maker and what a page's tutor takes (below) |
| **Channel assistant** (`channel-assistant.toml`) | none | asked | (none) | `projects:read`, `channels:read`, `board:read`, `records:read`, `search` | `read` | answers in the channel it is brought into, and reads to answer; changes nothing |
| **Helper** (`helper.toml`) | none | asked | (none) | `AGENT_SCOPES` as listed | `edit` | what an agent added by hand holds today (§1.2), one choice away. The first-run story chooses it by name: its agent, added in `#general` on the built-in assistant, sets up a project when asked, which takes `projects:write` (`builtin.rs:138`-`170`; `ui/scripts/walkthrough.mjs:124`-`141`; `docs/first-run.md`, *2. A channel, and an agent in it*) |

None says `first`. So the client's dialog begins on None, as the owner's
words have it ("assume no permissions at first unless created from some
sort of agent template"). Round 1 asked for this (opus-2 3, opus-3 1).
The owner can make another the beginning by writing `first = true` in
one file (§8, question 14).

What the visual maker needs, and why:
- **For a visual**: to be active, not external, not a kept channel's
  alone, and of the role `tutor` or named (`visualise.js:321`-`325`,
  `:353`-`358`; `pick`, `actions.rs:66`-`158`). It answers with one page of
  HTML, which the blueprint writes, not the agent (`visualise.js:374`), so
  for the visual itself it needs no scope at all.
- **As a page's tutor**, answering replies on a page and asking for a
  visual there: `records:read` and `records:write`. Without both it is not
  told it may ask (`topical.rs:123`-`124`). While it answers, it is given
  `blueprints:run` and `agents:write` for `std/visualise` alone (`GRANTED`,
  `topics/src/asked.rs:36`-`49`).
- **Its `permission: read`** is a wish. A program that cannot be held to
  `read` is refused with the sentence `ensure` says today
  (`ensured.rs:242`-`258`), naming what it can be held to.

### 3.4 Making one's own

Three ways, one store:
- **From an agent**: `mw agent template save <template> --from <agent>`,
  or Save as template… in an agent's menu. It writes the agent's settings
  as a template (`byhand::params_of`, `byhand.rs:259`) with
  `project = "ask"` where it has a project. A program, model, channel or
  name is not written.
- **By hand or by an agent**: write `agents/<name>.toml` in the
  application project (the Library or any file door), or
  `mw agent template save <template> --file t.toml`.
- **A shipped one changed**: edit its file. `mw part show agents/worker.toml`
  says how it stands, as for any part.

Who may save one, by door:
- **The template routes** (`PUT /api/agent/templates/{name}`,
  `mw agent template save`) take `agents:write` as well as the
  application project's `projects:write`. They also take holding every
  scope the template gives, so nobody writes into a template what they do
  not hold (round 1, opus-2 1).
- **A file of the application project written any other way** (an editor,
  an agent, a merge) cannot be asked who wrote it, as a settings file
  heard changed cannot (`settings/src/followed.rs:5`-`13`). It is held to
  the ceiling of §3.6 when it is read, and shown as changed (§3.6).

A template is applied as whoever adds the agent, and every check of §2.4
runs then.

### 3.5 Applying one

The door reads the template, fills a `SlotSpec` and params from it, puts
what the person said at the door over it, and calls `byhand::add` as
today (`setup/src/byhand.rs:47`-`104`). So:
- it is one apply of `std/agent`;
- what is refused is refused before anything is written, in `ensure`'s
  words (`may_ensure`, `byhand.rs:61`);
- the instance's params carry `template = "<name>"`, a new `std/agent`
  param said only for reading: "the template it was made from; nothing
  follows it". The agent's facts show "Made from: Project worker".

An agent made from a template does not follow later changes to that
template. A template is where an agent starts. To change agents
together, people use a fleet's row or a people group.

### 3.6 What a template cannot give, and who sees it

All three seats of round 1 found the same gap. A template is written by
one hand and applied by another. Every agent holding the usual scopes
holds the whole area `projects` (`principal.rs:307`-`308`), and so may
write the application project's files. So an agent could rewrite a
template to say more, and the next person who adds an agent from it would
give that, inside what that person holds. "Applied as whoever adds it"
limits the person adding; it does not limit the author.

So a template is held to what a file heard saved is held to today, and
everything it gives is shown before it is given:
- **Never the device.** `wall`, `reads`, `changes`, `outlives`, `web`,
  `secrets`, `signins` and `permission = "full"` are the door's alone
  (§3.2). Each is what takes `shell`, `secrets:use` or `elevated:grant`
  at the door today (§2.4), and each is said there by the person adding,
  in their own words.
- **Never what a heard file is never applied with.** `holds` may name
  only what `settings::followed::allowed()` lets a file heard saved be
  applied with (`settings/src/followed.rs:28`, `:97`-`115`): never
  `shell`, `secrets:use`, `environments:secrets` or `admin`, and never
  what is held only while elevated (`refuse_kept`). The reader refuses
  the template with the scope named, and `shaped::followed` says
  `part.refused`. A blueprint saved as a file is held the same way, and
  one that needs more is loaded by hand (`shaped/src/followed.rs:8`-`12`,
  `vouch_as` at `:268`-`283`).
- **What it gives is shown before it is given.**
  - In the client, Start from fills the form, and every scope ticked and
    every setting is shown before Add, marked as the template's.
  - `mw agent add --template` prints what the template gives beyond
    holding nothing before it adds. With `--yes` it does not ask, for
    scripts.
- **A changed template says so.** Start from and `mw agent templates`
  mark a shipped template whose file is no longer what ships, and one of
  the factory's own, with when its file last changed. The client does not
  begin on a changed template, since it begins on None.
- **Not applied until vouched for.** A template is used only where its
  text is one somebody vouched for:
  - what ships, unchanged, is vouched for by shipping;
  - saving through the template routes vouches for the text saved, as
    the saver, who holds `agents:write` and every scope it gives (§3.4);
  - `mw agent template vouch <name>` (Use this template… in the client)
    vouches for a text written some other way, held to the same, after
    showing it whole;
  - taking an upgrade's merge of a template (`mw part take`) vouches as
    whoever takes it, held to the same.

  What was vouched for is kept as the text's hash and who vouched, in
  the parts' state (`shaped::State`, beside `loaded`, `lib.rs:105`-`148`).
  A template whose file says anything else is listed as "changed since it
  was vouched for" and refused at every door with what to do: "`worker`
  changed since `<who>` vouched for it: look at it and vouch for it
  (`mw agent template vouch worker`), or put back what ships, which is
  vouched for already". This is how a blueprint saved as a file that
  needs more than a heard file may have is handled today: loaded by hand,
  by somebody holding what it needs (`shaped/src/followed.rs:8`-`12`,
  `vouch_as`).

So an agent holding `projects` may write a template, and nothing it
writes is given until a person holding everything it gives has read it
and said yes. Round 1 asked for one of two fixes (opus-1 1, opus-2 1,
opus-3 7): keys only the door may say, or a stronger hand to save one.
This does both: the ceiling holds what any template can say, and the
vouching holds who decides what a written one gives.

## 4. What changes at each door

| Door | Today | After |
|---|---|---|
| **Add agent in the client** (`AddOrInviteAgent`, `ui/src/views/addagent.tsx`, `agentadded.ts`) | the program form, beginning on the project in view (`:177`-`179`); scopes pre-filled with `agent_scopes` (`:170`) | **first, Start from**: None (holds nothing; it can answer what it is asked, and asks nothing of the factory), then each template offered, with its `says` and whether it changed since it shipped, beginning on None (or on the one that says `first`, where the factory wrote one). A template changed since it was vouched for is listed and cannot be chosen until vouched for (§3.6). Choosing one fills the form and nothing is added yet. Then the program, model and name. The project is chosen as the template says: `ask` begins on the project in view, `none` and None begin on "No project". Scopes, permission and the rest are as the template filled them, and may be changed before Add |
| **The channel's add dialog** (`POST /api/channels/{id}/agents`, `channel_bring_in`) | as above, brought into the channel; with no project said, the channel's (`api/src/routes/talk.rs:431`, `asked.project.or(channel.project)`) | the same choice; the channel stays the door's. The project is sent always, so the fallback is not reached from the client: a template that says `none` sends `""`, which is none (`lib.rs:292`-`294`); `ask` and None send what the form's select shows, which begins on the channel's project in a project's channel. The route's fallback stays for a caller that says nothing (round 1, opus-3 8) |
| **`mw agent add <name>`** (`cli/src/collab.rs:330`-`430`) | no `--scope`: a new one holds the usual | `--template <t>`: its settings, under what the flags say, printed before it adds (§3.6). For a **new** agent, no `--template` and no `--scope`: it holds nothing, and the answer says so with what to do: "`<name>` holds nothing: it answers what it is asked and asks nothing of the factory. Give it scopes (`--scope`) or start from a template (`mw agent templates`)". An agent that is there keeps what it holds where neither is said: `byhand` applies its slot's own scopes (`params_of`, `byhand.rs:259`) (round 1, opus-2 7). `--no-scopes` takes everything away from one that is there (`scopes: []`, `usual: off`) |
| **`mw agent templates`**, **`mw agent template show|save|vouch|remove`** | none | list (name, title, shipped, changed or own, vouched for or not, what it says); one in full; save from an agent or a file; vouch for one written another way; remove one's own |
| **API: `POST /api/agents`** (`byhand::add`) | `scopes` null: the usual for a new one | `template` (a name) beside the fields, which are said over it. `scopes` null and no template: nothing, through `std/agent`'s `usual: off` |
| **API: templates** | none | `GET /api/agent/templates`, `GET /api/agent/templates/{name}`, `PUT /api/agent/templates/{name}` (`{ text }` or `{ from: <agent> }`), `DELETE /api/agent/templates/{name}` (one's own only). Under `/api/agent/`, as `POST /api/agent/join` is, so that an agent called `templates` is not hidden by them. Each is a read or write of the application project's file through `Projects`, so what is said of the file is what is said of any file, and `part.refused` where unfit |
| **`/api/meta`** | `agent_scopes` | kept, for fleets' rows and for the client's "the usual" marks |
| **A fleet** (`std/fleet`, `std/arrangement`, `std/role`, `std/agent`) | each row's `holds`, empty meaning the usual | **unchanged**: `std/agent`'s `usual` is `on` unless said, so an emptied cell still means the usual (`actions.rs:691`-`697`). A fleet's row is its agents' template |
| **A blueprint that brings an agent up**: `std/agent` applied by name (`mw apply std/agent`, `POST /api/apply`), and `agent.ensure` in a blueprint of one's own | `holds` empty: the usual (`agent.rs:37`-`42`); `agent.ensure` with no `scopes`: the usual for a new slot (`Agents::ensure`, `ensured.rs:209`-`214`), with `[]`: the usual (`actions.rs:691`-`697`) | **unchanged** (round 1, opus-1 2, opus-2 4). Holding nothing by default is a property of the doors a person adds an agent at by hand: the client, `mw agent add`, `POST /api/agents`, the channel's route and an invitation. A blueprint that brings agents up says what they hold in its params, as a fleet's row does, and its params are its template. `std/agent`'s `holds` says so, and `usual: off` says "nothing" there too. `Agents::ensure`'s own fallback is reached only through `agent.ensure` with no `scopes` (std/agent always says `holds`, `agent.rs:120`; `byhand.rs:59` and `:69` reach it only for an external agent or one a fleet holds, both slots that are there or an invitation). It stays as it is |
| **A council** (`std/council`, `docs/councils.md`) | seats are agents named `agent:<name>`; an agent's seat works in its project's folder (`behaviours/std/council.js:16`-`18`) | unchanged in what it takes. A seat that is an agent of no project with `works = asked` works in the channel's project, as a seat of that project would (its place is the session's project, §2.1). A seat holding nothing still answers, since its answer is said for it |
| **Invite an external agent** (`external.rs:67`-`72`, `views/external.tsx:67`) | the usual and `inbox` | the same choice of template or none. With none it holds `inbox` alone (§8, question 7) |
| **An agent's facts and Edit…** (`views/agentfacts.tsx`, `agentedit.tsx`) | May do lists areas | an agent holding nothing says "Nothing: it answers what it is asked, and asks nothing of the factory". Every agent's May do ends with "across every project it may read", until 865 §11.1 narrows it (§2.2). Works on offers "No project" and, for that, Works in: its own folder, or where it is asked (A3). "Made from" names its template |
| **Members' Agents tab** (`agentbands.ts:10`-`14`) | `Factory` band only under All workspaces | `Factory` band shown under every workspace's narrowing too, last: such an agent works for any of them |
| **`mw help agent`**, `docs/working/agents.md`, `docs/own-agent.md`, `docs/first-run.md`, `security.md` | "a new one what an agent usually does" | nothing unless given or from a template; templates; `works`; the first-run guide chooses Helper |

**The words people read follow 865** (round 1, opus-3 9). 865's owner-decided
words (`primitives.md:57`-`67`) say "resource group" where people read
"project", and keep `project` in the code, the API and the contract. G1
changes the client's settings and the help pages (`primitives-cards.md`,
G1 item 8).
- Every new text here follows whatever G1 has made the words when each
  phase lands: the client's "No project", "Works on", "Works in", the
  refusals, Start from's lines, and `mw help agent`.
  - Landing before G1, they say "project", and G1's list of words gains
    them, which this design asks of G1's card.
  - Landing after, they say "resource group" ("No resource group", "Works
    in the resource group …").
- A template's key stays `project`, as an API field does. A file people
  edit says it with a comment: `project = "ask"  # its resource group:
  "ask" or "none"`.

865 §11.1's list of what per-group access must answer gains one line,
which this design asks of that design: a turn placed in a private group,
of an agent of no project that is not a member of it, is refused before
it is queued, and the refusal names no group.

## 5. Visuals and other asks on pages of no project

### 5.1 Which agent is asked

A visual of a page of no project is made by `std/visualise` applied with
no project, as whoever asked (or, for an agent answering on the page, as
it with `GRANTED`, `asked.rs:43`-`49`). Its `agent.task` step chooses as
any step does (`pick`, `actions.rs:66`-`158`):
1. **The agent named** (`--agent`, Made again by), if it is active and
   not external, whatever its project or role (`actions.rs:84`-`111`:
   with no project asked, every agent is "ours").
2. **Otherwise one of the role `tutor`**, among agents of no project
   (§2.2 `theirs`, A2) that are active, not leaving, not external and not
   a kept channel's alone (`picking.rs:84`-`94`). The one with least in
   hand comes first, then by order (`picking.rs:99`-`103`).
3. **Passed over**: any the asker could not ask, because the agent holds
   what the asker does not, or is `full` where the asker lacks `shell`
   (§2.4, A2). The next one is asked.
4. **Nobody**: the visual is said not made, in words for a page of no
   project. Today's words name the project (`visualise.js:362`-`364`).
   - Where nobody was passed over: "No agent of the factory's is a tutor
     to make it: add one from the template Visual maker, or ask one by
     its name."
   - Where tutors were passed over (`passed`, §2.4): "The factory's
     tutors hold what you do not, so you cannot ask them: `<name>` holds
     `records:write`. Ask somebody who holds it, or ask another agent by
     its name." This keeps it from saying there is none when there is one
     (round 1, opus-3 5).

A page of a project is unchanged: that project's tutor first, then a
factory tutor (`picking.rs:54`, `:99`-`103`).

### 5.2 Where the visual is kept, and how it is shown

A page of no project has no folder, so its visual is kept as an
**attachment of the page** (`studio::attaching`, `crates/studio/src/attaching.rs:1`-`21`).
That gives it:
- read as the page is read, by whoever may read the page
  (`Records::attachment`, `:336`);
- into the Trash when it is taken away, and given back from there
  (`trash::attached`);
- carried by a copy of the factory, kept where the page's records are
  (`attaching.rs:8`-`13`);
- shown as a page attached to a record already is: in a box with no
  origin of its own, held to `VIEW_POLICY` (sandbox, scripts its own,
  nothing fetched; `served/src/attachments.rs:180`-`187`, `:207`-`240`),
  at `GET /api/attachments/{id}/view` (`crates/api/src/routes/talk.rs:45`),
  which the client draws in `ViewFrame` (`ui/src/views/viewframe.tsx:103`;
  `api.view`, `ui/src/api.ts:821`-`826`).

**That frame is not `LiveFrame`**, and the design does not pretend it is
(round 1, opus-3 10):
- The view puts its own start ahead of the page: 12 px of padding, a
  transparent background, the reader's colours, and messages saying its
  height (`VIEW_START`, `served/src/attachments.rs:196`-`205`).
- `ViewFrame` is `sandbox="allow-scripts"` from `srcdoc`
  (`viewframe.tsx:103`). `LiveFrame` is `sandbox="allow-scripts
  allow-forms allow-modals"` from its way in (`livepage.tsx:59`), and is
  drawn again as the project's files change.

So `Playing` draws an attached visual in `ViewFrame` filling the stage
(its `fill`). The padding is taken off for a visual by a new query on
the view, `?whole=1`, which leaves the 12 px out and nothing else. The play, pause and scrub messages are
the visual's own (`docs/working/visuals.md`) and are answered in either
frame. A visual made for a page of no project is told by `visualise.md`
that it stands alone and fetches nothing, which is what `ViewFrame`
allows. One that leans on forms or `alert` does less there; the words
already ask for neither. The client check plays the same visual in both
frames, and compares its box and what it says of its state.

Limits: at most 100 attachments on a page (`attaching.rs:50`) and 32 MB
each (`talk/src/attachments.rs:60`). A page that has 100 says so when a
visual is asked for, before anything is applied.

### 5.3 What changes

- **`kernel::topics::visual::Visual`** gains `attached: Option<String>`,
  the attachment's id once made (`visual.rs:33`-`69`; `kernel` is 14,881,
  and this is about 6 lines). `project` stays empty for a page of no
  project. `file` keeps the name it is shown by
  (`visuals/<page>-<n>.html`, `visual::file_of`).
- **`Topics::project_of`** (`topics/src/visuals.rs:63`-`82`) becomes
  `Option<String>`: none for a page of no project, where today it is an
  error. Each caller then says what it does with none:
  - **`visualise`** (`:86`-`191`): applies with `apply.project = None`;
    params `project: ""`.
  - **`stop`** (`:215`-`246`) and **`left_making`** (`:254`-`300`) find
    instances with `project: None` already (`:238`, `:272`).
  - **`unvisualise`** (`:312`-`344`): for a visual with `attached`, takes
    the attachment away (`Records::detach`, into the Trash) in place of
    `projects.delete`.
  - **`pick`** (`picked.rs:96`-`140`): a page of no project has no
    project setting (`page-visuals` is a project's table). An explicit
    `--pick` asks for as many as the shipped most (3), and a page written
    or rewritten picks none by itself, since that is the project's
    setting.
- **`topic.visual`** (`visuals.rs:347`-`383`) takes `page` (the HTML)
  with `status: made`. Where the visual's page is of no project:
  - It attaches the page (`Records::attach`, media `text/html`) under a
    name that says which asking it answers:
    `visuals/<page>-<n>@<asked_at>.html`.
  - It writes `attached` and the outcome (`came_out`).
  - It takes the attachment that `attached` named before, if any, into
    the Trash (`Records::detach`, `attaching.rs:362`).

  Its capability stays `records:write`, which attaching and detaching
  take (`collection.may_change`, `attaching.rs:274`, `:370`).

  Making a visual again keeps its id and `file` and gives it a new
  `asked_at` (`visual::again` sets `at`, `kernel/src/topics/visual.rs:222`-`245`).
  So round 1 was right that "same name and same bytes" would attach a
  second file each time (opus-1 3, opus-2 2). Now each asking has a
  name of its own, and the one before goes to the Trash in the same pass.
  - **A repeated step** after a stop is known by the visual and its
    `asked_at`: an attachment of that name is there already, so it is
    used and nothing is attached again.
  - **An outcome that no longer counts** (one taken away, or answered by
    a newer asking, `came_out`'s rule, `visuals.rs:194`-`209`) detaches
    what it attached, so nothing is left behind.
  - **Given back from the Trash**, an old version is an attachment of the
    page again, listed as one, and is not the visual's.
- **An attachment taken away by hand** (`DELETE` of a record's file,
  `api/src/routes/recordfiles.rs:51`-`60`): `attached` then names nothing.
  - `Playing` shows "Its page is no longer attached here: make it again,
    or remove it", with Make again and Remove.
  - The status stays `made`; Ask for changes reads no before-text and
    asks as for a new one.
  - `unvisualise` of it takes away what the page keeps and finds nothing
    to put in the Trash, which is no error (opus-1 3).
- **`topic.visual.before`**, a new action (`records:read`): the HTML of a
  visual made before, for Ask for changes. It is the attachment's bytes,
  or the file's for a page of a project. That makes `fs.read` for the
  before-text the same for both.
- **`std/visualise` version 7** (`behaviours/std/visualise.js`; 6 goes
  into `behaviours::WAS`, `crates/behaviours/src/lib.rs:133`-`149`):
  - with `about.project` empty, it reads the before-text by
    `topic.visual.before` and keeps the page by `topic.visual` with
    `page`, in place of `fs.read` and `fs.write`;
  - in `pick`, it skips `rows.read` and uses `{ on: true, most: 3 }`;
  - it says §5.1's words where nobody could be asked, and "There is no
    agent called `<name>` to make it: ask another" for one named, with no
    project to name;
  - with a project, every step is as version 6's. An instance of 6 is
    answered by 7 with the same steps, and its cases say so: the
    project-page cases of 6 stay as they are.

  A comparison of 6 and 7 on one project page's visual is run once, as
  AGENTS.md asks of a new version, and is expected to come out the same.
- **Words.**
  - `prompts/page/visualise.md` says "an agent of the page's project makes
    it" (`behaviours/std/prompts/page/visualise.md`). A page of no project
    is told `page/visualise-factory.md`, which says "an agent of the
    factory makes it". It is a new `prompt!` in `topics::asked`, a line of
    `behaviours::words::WORDS` and a part (agents.md, *The words an agent
    is told are files*).
  - Telling no longer needs a project: `topical.rs:100`-`105` tells the
    words for every page, with the page's project's own words where it
    has one, else the factory's (`Agents::told(.., None, ..)`).
  - `visualise.md` says "It is kept as `${file}`", which stays true:
    `file` is the name it is shown by.
- **Client.**
  - `Playing` (`ui/src/views/topicvisual.tsx:156`-`200`) draws a visual
    with `attached` in a frame of `/api/attachments/{id}/view`, and one
    with a project in `LiveFrame` as today. The play, pause and scrub bar
    speak the same protocol to either frame (`simproto.ts`).
  - `makers` (`topicvisual.tsx:206`-`207`, "A project's agents") offers, for a
    page of no project, the agents of no project and any agent the asker
    names.
  - The bar's Simulate (`ui/src/write/barbuilt.ts:131`-`135`) is unchanged.
    It is offered on every page today, and on a page of no project the
    daemon refuses it (`visuals.rs:78`-`81`); after A2 it makes one.

### 5.4 Other asks of no project

- **A reply on a page of no project naming an agent** (`topical.rs`) asks
  it today, with no project. After A2 it is told it may ask for a visual
  there, where it holds `records:read` and `records:write`. After A3, an
  agent of no project with `works = asked` works in its own folder there,
  since the turn's place is none.
- **A channel of no project** (a workspace's): its agents are asked as
  today (`heard.rs`, `kernel::shared`). After A3, the turn's place is
  none, so an agent of no project works in its own folder.
- **A run of no project asking a role**: after A2, only agents of no
  project, or one named (§2.2).

## 6. Carry-over

Nothing moves on disk, and no row is rewritten:

| What | After the upgrade |
|---|---|
| every slot's row: scopes, project, wall, git, role, everything | unchanged |
| a new column `slots.works` (A3) | `own` for every existing slot (the column's default), which is what an agent of no project does today; a slot of a project reads it never. A new slot of no project is written `asked` by `ensure` unless said, as a new slot is given a wall while the column's default is none (`docs/working/agents.md`, *Setting an agent up*: "A slot made before walls existed has none until told") |
| each turn's `project` | unchanged. A turn queued after A3 by an agent of no project with `works = asked` says the project it was placed in (§2.1). Every turn from before says its slot's project, so it works where it would have |
| each agent's credential and token file | unchanged; issued again only as today |
| each `std/agent` instance | unchanged: `usual` and `template` are new params, `usual` read as `on` where an instance does not say it, which is what `holds` meant before. Precedent: `on_stop` and `order` came into version 3 the same way (`9fb8cb382`). `Agents::would_be` and `setup::followed` find no difference to apply |
| fleets | unchanged: their rows, their instances, what their agents hold |
| external agents | unchanged; only a new invitation starts from the choice |
| visuals of project pages | unchanged; `attached` is absent and read as none |
| `std/visualise` 6 instances in hand | answered by 7, which does the same steps for a project's page |
| the parts | five new shipped parts, `agents/*.toml`, written into the application project as any new part is at a start (`shaped::upgraded`) |

Migration steps (each at the end of its list, `contract/steps.txt`,
`WRITE_STEPS=1 cargo test -p api the_steps`): one step, `agents` 26 (A3):

```sql
ALTER TABLE slots ADD COLUMN works TEXT NOT NULL DEFAULT 'own';
```

The first version's `turns.place` column is gone: a turn's place is its
`project` (§2.1).

It runs in the factory's database and in each journal that keeps turns,
as every `agents` step does (`slotted/src/apart.rs:67`, `:84`). A1 and A2
add no step.

## 7. Phasing and sizes

Each phase is its own card and lands alone. All come after 859's C4.

**The hard part is A3**, and it can land later without holding the rest
up. A3 changes where a program runs, what its wall shows, the journal a
turn is kept in, handing on, and the migration step: the most code and
the most to play (`ways`, `reinstall`). Nothing in A1 or A2 waits on it:
- A1 keeps an agent of no project away from work that hands it a folder
  (§2.2). Without A3 such an agent is never offered a card, which today
  it is offered and then refused.
- A1's templates carry `works`, read and kept, so A3 changes no shipped
  file.
- A2's visual maker answers with HTML, which the blueprint keeps, so it
  works in its own folder until A3, and as well after.

Without A3, what is missing is only that an agent of no project cannot
yet work a project's cards: the owner's "some able to work across
projects" for card work. Asks that hand no folder (channels, consults,
pages, councils) work across projects from A1.
Sizes are lines of source as the gate counts them (`xtask/src/gates.rs:154`,
`:482`-`505`). Today `agents` is 14,996, `api` 14,636, `cli` 14,605,
`kernel` 14,881, `studio` 14,659, `topics` 5,520, `setup` 2,860 and
`shaped` 2,676.

### A0: room in `agents` (S to M)

`agents` has 4 lines to spare, and A1 to A3 add about 300 there. A0
frees at least 600, as 859's C1 did for `api` and `cli`: a module whose
ties to the rest are few goes out, or a pure part goes down. These were
measured as candidates:
- `assigned.rs` (80 lines), which uses only `journal`, `kernel` and
  `studio`;
- `council.rs` (332), tied to six items of `actions.rs`;
- `builtin.rs` (259), tied to `adapter` and `real`;
- the store half of `signins.rs` (lines 1-266 of 823), before its
  `impl Agents`.

The card measures and names what it moved in its commit. No behaviour
changes, no step, nothing on the owner's factory.

### A1: holding nothing until given, and templates (M to L; about 1,100 to 1,500 lines with the client)

- **What lands**: everything in §3 and §4 except `works`:
  - `agent.ensure`'s `usual` argument, and `std/agent`'s `usual` and
    `template` params;
  - `byhand` sending `usual: off` for an agent added or changed by hand,
    and a template applied at the doors;
  - `shaped::templates::read` with its cases;
  - `Kind::Template` in `shaped`, with `behaviours::TEMPLATES` and the
    five shipped files;
  - the ceiling and vouching of §3.6;
  - the template routes, `mw agent templates|template` (with `vouch`),
    `mw agent add --template|--no-scopes|--yes`, the client's Start from,
    Use this template…, and Save as template…;
  - work that hands a folder going only to agents that can work there
    (`ours` and `freest` in `assign.rs`, and `ask` in `actions.rs`, §2.2);
  - the words of facts, `mw help agent` and the working docs.
- **Files**:
  - `crates/agents/src/actions.rs`, `ensured.rs`, `assign.rs`;
  - `crates/behaviours/src/agent.rs`, `lib.rs`, `behaviours/std/agents/*.toml`;
  - `crates/setup/src/byhand.rs`;
  - `crates/shaped/src/catalog.rs`, `followed.rs`, `lib.rs` (`State`'s
    vouched texts), `templates.rs` (new: the reader, the ceiling, and the
    factory's own or the shipped text);
  - a template router built in `shaped` and merged in `api`, as `served`'s
    plain routes are (`served/src/plain.rs:45`), so `api` grows by a
    few lines;
  - `crates/cli/src/collab.rs`, and a `cli/src/templated.rs` (new) for
    `agent template`;
  - `crates/manual/src/help_who.rs`, `help.rs:54`;
  - `ui/src/views/addagent.tsx`, `agentadded.ts`, `agentfacts.tsx`,
    `agentacts.tsx`, `ui/src/templates.ts` (new), `agentbands.ts`.
- **Migration**: none.
- **Tests and plays**:
  - API suite `templated.rs` (new):
    - adding with each shipped template gives what it says;
    - adding with none holds nothing, and its turn answers a channel all
      the same;
    - a template holding what the adder does not is refused, with
      nothing applied;
    - an emptied fleet row still holds the usual;
    - `--no-scopes` takes everything away;
    - a template changed in the application project is refused at every
      door until vouched for, and is what is applied once vouched for;
    - vouching takes `agents:write` and every scope it gives;
    - a template saying `wall`, `reads`, `changes`, `outlives`, `web`,
      `secrets`, `signins` or `permission = "full"`, or holding `shell`,
      `secrets:use`, `environments:secrets` or `admin`, is `part.refused`
      and not offered;
    - an agent holding `projects` that rewrites `helper.toml` gives
      nothing to the next person who adds from it (round 1's case);
    - a card of shop is not given to an agent of no project, and a step
      handing a `cwd` passes one over (before A3);
    - the channel's door with a template of no project makes an agent of
      no project in a project's channel;
    - a factory without the application project offers the shipped ones
      and refuses saving.
  - `slotted.rs` and `held.rs` extended for "nothing" (an agent holding
    nothing is refused every `mw` command, and says so).
  - Shaped suite: `templates::read` cases, and a shipped template changed
    both sides becomes a card.
  - Client: `ui/scripts/addmember.mjs` and `channel.mjs`, which drive the
    add dialog now (Start from, each template fills the form, None says
    what it means, the dialog begins on None); `agentfacts.mjs`
    ("Nothing"); and `walkthrough.mjs`, whose agent added in `#general`
    is made from Helper, chosen by name, and sets up a project as it does
    today.
  - **The suites' own use of the default.** The API suite posts
    `/api/agents` in 232 places and the suites run `agent add` in 23
    files (`grep` on `b1436f8af`). Each test whose agent acts on the
    factory with its own credential says what it holds, or
    `template: "worker"`. The card runs the suites, and its commit lists
    the tests it changed and why.
- **On the owner's factory**: every agent is as it was. The five
  templates appear under `agents/` in the application project, vouched
  for by shipping. Add agent starts with Start from, on None: an agent
  added by clicking through holds nothing, and Helper gives what one held
  before. `mw agent add` with no template or scopes gives a new agent
  nothing. An agent of no project is no longer offered a project's
  cards; before, it was offered them and its turn was refused.

### A2: pages of no project (M; about 600 to 800 lines with the client)

- **What lands**: §5:
  - `Visual.attached`;
  - `project_of` as an option, and its callers;
  - `topic.visual`'s `page`, and `topic.visual.before`;
  - `std/visualise` 7, with 6 in `WAS`;
  - `page/visualise-factory.md`;
  - telling the visualise words on every page;
  - in picking, `theirs` for work of no project, and passing over agents
    the asker may not ask, before the dispatch rule, with `passed` in
    `agent.task`'s and `agent.consult`'s output (§2.4);
  - the view's `?whole=1`;
  - the client's `Playing` (in `ViewFrame`, with "no longer attached")
    and `makers` for a page of no project.
- **Files**:
  - `crates/kernel/src/topics/visual.rs`;
  - `crates/topics/src/visuals.rs`, `asked.rs`, `picked.rs`;
  - `crates/agents/src/topical.rs`, `picking.rs`, `actions.rs`;
  - `behaviours/std/visualise.js`, `behaviours/std/prompts/page/visualise-factory.md`;
  - `crates/behaviours/src/lib.rs`, `words.rs`;
  - `crates/served/src/attachments.rs` (`?whole=1`);
  - `ui/src/views/topicvisual.tsx`, `viewframe.tsx`, `ui/src/visuals.ts`.
- **Migration**: none.
- **Tests and plays**:
  - API suite `topicvisuals.rs` and `visualasked.rs`, which play visuals
    now, each with the stand-in as a tutor of no project:
    - a page of no project gets a visual from it, kept as an attachment
      and served at its view;
    - Ask for changes reads it back;
    - Remove sends it to the Trash, and it is given back;
    - a stop between the attach and the outcome attaches once;
    - made again, the page has one attachment for it, and the one before
      is in the Trash;
    - an outcome that no longer counts leaves no attachment;
    - its attachment taken away by hand: the visual says so, and Remove
      works;
    - with no tutor of no project it is said not made in §5.1's words;
    - with tutors all passed over it says so, naming what they hold;
    - a dispatch rule of the factory's sees only agents the asker may ask;
    - a project's tutor is not asked for a page of no project;
    - one named is;
    - a tutor holding more than the asker is passed over;
    - a project's page is as before.
  - `std/visualise` 7's cases, with 6's kept.
  - `picking` cases in the agents suite for `theirs`.
  - Client: `ui/scripts/visualise.mjs` and `visualkeys.mjs` play one on a
    page of no project in its frame, with play, pause and scrub, and the
    same visual in `LiveFrame` and in `ViewFrame` comes out the same box
    and says the same state.
- **Before installing on the owner's factory**: list its live instances of
  no project whose blueprint asks by role (§2.2), with who answers each
  after A2, and give the owner the list.
- **On the owner's factory**: Simulate on a page of no project makes a
  visual once the factory has a tutor of no project (from Visual maker).
  Project pages' visuals are unchanged. A run of no project asking by role
  reaches agents of no project only, or one it names.

### A3: agents that work where they are asked (M to L; about 400 to 600 lines)

- **What lands**: §2.1:
  - `slots.works` (step 26);
  - `TurnRequest.place`, said by each of the five places that ask
    (`heard.rs:444`, `actions.rs:423` for `agent.task` and councils,
    `:885` for `agent.consult`, `carded.rs:255`, `topical.rs:126`), and
    written as the turn's `project` by `queue` (`together.rs:111`-`116`)
    for an agent of no project with `works = asked`;
  - `workdir`, `behind`, `repository::kept_is_held`, `told`'s place,
    `environment`'s `MW_PROJECT` and `kept_from`, each reading the turn's
    `project` where the slot has none (`projects::using` reads it already);
  - "can take a folder" (§2.2) becoming "of a project, or `works = asked`";
  - `hand_on` handing a placed turn only to an agent of no project with
    `works = asked` (§2.1);
  - `forget_project` failing waiting and in-hand turns placed in the
    project;
  - the comment of `agents::apart` saying where a placed turn's project
    comes from;
  - `ensure` writing `asked` for a new slot of no project unless said;
  - `std/agent`'s `works` param;
  - the client's Works in; `mw agent add --works own|asked`;
  - the words.
- **Files**:
  - `crates/agents/src/schema.rs`, `lib.rs`, `turns.rs`, `together.rs`,
    `walled.rs`, `repository.rs`, `told.rs`, `heard.rs`, `carded.rs`,
    `actions.rs`, `topical.rs`, `forgotten.rs`, `ensured.rs`,
    `stopping.rs`, `assign.rs`, `apart.rs` (its comment);
  - `crates/behaviours/src/agent.rs`;
  - `crates/setup/src/byhand.rs` (`params_of`, `said`);
  - `crates/cli/src/collab.rs`;
  - `ui/src/views/agentfacts.tsx`, `agentedit.tsx`;
  - `contract/steps.txt`.
- **Migration**: step `agents` 26 (§6).
- **Tests and plays**:
  - Agents suite `placed.rs` (new):
    - an agent of no project with `asked` is given a card of shop and
      works it in the card's worktree (stand-in recording `cwd`);
    - it is walled to that project (stand-in recording what it is
      shown);
    - shop's private table is hidden from it;
    - asked next in lab's channel, it works in lab;
    - asked in a workspace's channel, it works in its own folder;
    - with `own`, it works in its own folder whatever it is asked, as
      today;
    - a turn waiting across a restart works where it was placed;
    - a placed turn is kept in shop's journal where shop keeps turns
      apart, goes with shop when it is moved apart, and is counted in the
      card's cost;
    - stopped with `hand_on`, a placed turn goes only to an agent of no
      project with `asked`, and is worked in shop;
    - shop in the Trash: a placed turn begun meanwhile is refused as
      shop's own agent's is; given back, it works;
    - deleting shop fails the turns placed there that wait.
  - API suite: `upgraded.rs` plays a factory left by the installed build
    with an agent of no project. It keeps `own`, and its waiting turn
    works in its own folder.
  - `cargo xtask ways` (placed turns are kept in a project's journal under
    each way the journal can be set up) and `cargo xtask reinstall` (what
    a wall shows).
- **On the owner's factory**: every existing agent works where it did. A
  new agent of no project works in the project of what it is asked
  about, and can be given any project's cards.

### Later, designed apart

**Narrowing an agent's scopes to the groups it is let into.** This is
865 §11.1's design, which must keep §2.2: an agent of a group is a member
of it, and an agent of no project is a member of none.

## 8. Risks and open questions

| # | Risk or question | Recommendation |
|---|---|---|
| 1 | **"Nothing by default" changes many tests and some scripts.** 232 posts of `/api/agents` in the API suite, `agent add` in 23 test files, the client checks and `mythwright-scripts/demo` (outside this repository) may rely on the usual | Measure it in A1 by running the suites; each test says what its agent holds or names `worker`. A rig helper adds an agent from a template. The demo is its own repository's to follow |
| 2 | **Scoping to a group does not narrow reach**, which a person may assume it does | Say it where scopes are shown ("across every project it may read") and in `mw help agent`. Narrowing waits for 865 §11.1, and holding nothing by default reduces reach meanwhile |
| 3 | **A factory agent with `works = asked` can change any project's folder it is asked about.** The same is true of asking that project's own agents | Keep: who may ask it is held as for every agent (holding what it holds, §2.4). Its wall is that project's, with private tables hidden. `works = own` keeps one to its own folder |
| 4 | **Role words are shared across groups.** A factory agent in the role `reviewer` is a candidate for every project's review that has no reviewer of its own (fleets ship with reviewer count 0, `tables.rs:255`). That is so today for any agent of no project | Shipped templates of no project use roles no fleet ships (`tutor`; none for the assistant); the project worker and reviewer templates ask for a project. The Start from list says it of a template of no project with a role |
| 5 | **Picking passes over an agent the asker may not ask** where today the step fails on it | Do it (A2), before the factory's dispatch rule, never for a conversation's holder or one named, and with `passed` saying why where nobody is left (§2.4). Tested |
| 6 | **A visual kept as an attachment** is limited to 100 a page and 32 MB, and its frame is `ViewFrame`, not `LiveFrame` | One attachment per visual, the one before into the Trash as it is made again (§5.3), so a page reaches the limit only with that many visuals and other attachments; refused before applying where full. The frames' differences are said in §5.2, and the client check compares the two |
| 7 | **External agents' default**: nothing would leave one unable to hear what names it (`external.rs:64`-`72`) | An invitation with no template gives `inbox` alone, its own inbox; the inviter adds the rest |
| 8 | **Templates need the application project.** A factory that declined it has the shipped ones only | Keep (§3.1): every new factory has it, one from before is offered it, and the refusal says `mw part set-up`. Rows as well would be a second store |
| 9 | **A page moved into a project** keeps visuals kept as attachments | Read both (`attached`, else `file` in the project), so nothing is moved |
| 10 | **Should a template name a program or a model?** | No, in A1: a template is used for many agents and on many devices. A program's absence is the most common reason an agent cannot work, and the door asks for it every time. Open to the council |
| 11 | **`agents` is at its ceiling** | A0 first |
| 12 | **859 C4 touches `heard.rs` and `discussing.rs`** | A3 after C4, as the card says. A1 and A2 do not touch them and land after C4 in order. A3 may come any time after A1 (§7) |
| 13 | **The default for a new agent of no project is `asked`.** A person may want it confined | The client and `mw` say the choice where an agent of no project is added (Works in), and a template says it. `own` is one word away |
| 14 | **The first hour.** The first-run story adds an agent in a channel and asks it to set up a project (`walkthrough.mjs:124`-`141`, `docs/first-run.md`), which an agent holding nothing cannot do | Settled as the owner's words say (round 1): the dialog begins on None at every door, and the first-run story and guide choose Helper by name. The owner may make a template the beginning by writing `first = true` in its file. The design ships none so |
| 15 | **A deleted project's finished turns keep their prompts**, which hold its content, wherever they are kept. Round 1 asked that turns placed there be removed (opus-3 4) | Treat placed turns as the project's own agents' turns are, which stay today (`docs/working/agents.md`, *Removing an agent*). Removing the prompts of every turn of a project deleted for good is a change for all turns: its own card, if the owner wants it |
| 16 | **Vouching is one more step** for a person who edits a template as a file | It is the step a blueprint saved as a file that needs more already takes (`shaped/src/followed.rs:8`-`12`). Saving through `mw agent template save` or the client vouches at once |

## 9. Round 1

The thread is `review/round1.txt`. All three seats rejected; each found
the core model sound. Each point, what was checked, and what changed:

| # | Point | Seat | Checked | Changed |
|---|---|---|---|---|
| 1 | A template written by one hand and applied by another lets an agent holding `projects` make the next adder give `shell`, secrets, no wall, the web | opus-1 1, opus-2 1, opus-3 7 | `principal.rs:307`-`308` (the usual holds `projects`); `settings/src/followed.rs:28`, `:97`-`115` (what a heard file never carries); `shaped/src/followed.rs:8`-`12`, `:268`-`283` (blueprints loaded by hand); `packaged.rs:74` (`admin` for packages) | §3.2, §3.4, §3.6: device and secret keys are the door's alone; `holds` capped at `allowed()`; saving by route takes `agents:write` and holding what it gives; a written template is used only once a person holding all it gives vouches for it; what it gives is shown before Add |
| 2 | Making a visual again attaches a second file and leaks the first | opus-1 3, opus-2 2 | `visual::again` keeps id and `file`, sets a new `at` (`visual.rs:222`-`245`) | §5.3: named by `asked_at`; the one before goes to the Trash in the same pass; repeats known by visual and `asked_at`; an outcome that no longer counts detaches |
| 3 | An attachment removed by hand leaves `attached` naming nothing | opus-1 3 | `routes/recordfiles.rs:51`-`60` | §5.3: what `Playing`, Ask for changes and Remove do then |
| 4 | Question 14 must be settled; the dialog should begin on None | opus-2 3, opus-3 1 | `addagent.tsx:177`-`179`; the owner's words | §3.3, §4, §8 q14: begins on None; Helper chosen by name in the first-run story; no template ships `first` |
| 5 | `Agents::ensure`'s own fallback and `std/agent` applied by name are not decided | opus-1 2, opus-2 4 | `ensured.rs:209`-`214`; `agent.rs:37`-`42`, `:120`; `byhand.rs:59`, `:69`; `external.rs:148`-`149` | §4: a row for blueprint doors, unchanged; holding nothing is a property of the doors a person adds an agent at, said plainly |
| 6 | Handing on ignores `works` | opus-1 4 | `stopping.rs:91`-`124`, `:99`; the trigger, `schema.rs:270`-`274` | §2.1: a placed turn is handed only to an agent of no project with `asked`; A3 test |
| 7 | Passing over needs an exact place; the holder; the dispatch rule | opus-1 5 | `actions.rs:118`-`124`, `:135`-`137`, `dispatched` `:179`-`204` | §2.4: filtered before `dispatched`; a holder or one named is not passed over |
| 8 | List the runs of no project that ask by role; `theirs` changes existing setups | opus-1 5, opus-2 5, opus-3 6 | `could_take`'s callers (`rules.rs:41`, `assign.rs:203`, `actions.rs:135`); every shipped role-asking blueprint runs in a project (`judge.js:27`, `judge-scores.js:20`, `feature-round.js:28`, `design.js:1`-`7`) | §2.2: none that ships; A2 lists a factory's own before installing |
| 9 | A project in the Trash (859 C6) | opus-2 6 | `projects/src/lib.rs:650` (forgetting takes the folder out of `dir_of`); `turns.rs:247`-`252` | §2.1: a placed turn is refused as the project's own agent's is, and works once given back |
| 10 | `mw agent add` with neither said: a new agent only | opus-2 7 | `params_of`, `byhand.rs:259` | §4 |
| 11 | The phases leave cards broken: an agent of no project is offered cards it cannot take | opus-3 2 | `assign.rs:178`-`180`, `:201`-`209`; `actions.rs:396`; `turn.rs:166` | §2.2: from A1, work that hands a folder goes only to agents that can work there; §7 says why A3 can come later |
| 12 | Shipped templates say `works`, which A1 cannot read | opus-3 3 | §3.2 as written | §3.2: read and kept from A1, applied from A3; no shipped file changes in A3 |
| 13 | Turns placed in a project kept in the factory's journal: copies, moves, history, deletion | opus-3 4 | `apart.rs:10`-`24`, `:95`-`104`; `together.rs:111`-`116`, `:148`; `filed.rs:215`-`245`; `kept.rs:697`-`714` | §2.1: the place is written as the turn's `project`, so the turn is that project's in every way, and `turns.place` is dropped; §6 has one column; finished turns as q15 |
| 14 | Every passed-over tutor gives a false "there is none" | opus-3 5 | `visualise.js:362`-`364`; `actions.rs:142`-`153` | §2.4: `passed` in the step's output; §5.1: its own words |
| 15 | The channel's door makes the agent the channel's project's | opus-3 8 | `api/src/routes/talk.rs:431` | §4: the client always sends the project, `""` for a template of none; the fallback stays for callers that say nothing |
| 16 | The words should follow 865, and 865 §11.1 should list placed turns in private groups | opus-3 9 | `primitives.md:57`-`67`; `primitives-cards.md` G1 item 8 | §4, *The words people read follow 865*: follow G1 when each phase lands; a template's key stays `project`; the §11.1 line asked of that design |
| 17 | The attachment frame is not `LiveFrame` | opus-3 10 | `VIEW_START`, `attachments.rs:196`-`205`; `viewframe.tsx:103`; `livepage.tsx:59` | §5.2: the differences said, `?whole=1`, the client check compares both |
| 18 | Confirmed: five `TurnRequest` sites; `usual` precedent; step 26; credentials issued with the slot's scopes; `params_of` keeps scopes; 865 and 859 agree | all | as cited | none |

## 10. What was read

- **The card**: `mw record show mythwright-870`.
- **Agents**: `docs/working/agents.md` (whole), `crates/agents/src/lib.rs`,
  `turns.rs`, `kept.rs`, `walled.rs`, `credential.rs`, `picking.rs`,
  `actions.rs`, `assign.rs`, `carded.rs`, `heard.rs`, `topical.rs`,
  `together.rs`, `told.rs`, `ensured.rs`, `external.rs`, `moving.rs`,
  `forgotten.rs`, `allowed.rs`, `schema.rs`, `council.rs` (head);
  `crates/hosting/src/wall.rs`.
- **Setup and behaviours**: `crates/setup/src/byhand.rs`, `setups.rs`;
  `crates/behaviours/src/agent.rs`, `tables.rs`, `lib.rs`, `turn.rs`;
  `behaviours/std/visualise.js`, `council.js`; the prompts
  `visualise.md`, `page/visualise.md`, `brief/place*.md`,
  `brief/allowed/nothing.md`, `channel/whose.md`.
- **Topics and served**: `crates/topics/src/visuals.rs`, `asked.rs`,
  `picked.rs`; `crates/studio/src/attaching.rs`, `actions.rs`
  (`fs.write`, `fs.read`); `crates/served/src/attachments.rs`, `ways.rs`.
- **Shaped**: `crates/shaped/src/lib.rs`, `catalog.rs`, `followed.rs`,
  `offered.rs`; `crates/cli/src/parted.rs`.
- **Scopes and conductors**: `crates/kernel/src/principal.rs`,
  `crates/people/src/issued.rs`, `identity.rs`; `docs/working/security.md`
  (*Principles*, *Scopes, people and groups*, *HTTP and the client*);
  `crates/conducting/src/lib.rs`, `answer.rs`.
- **Doors**: `crates/manual/src/help_who.rs`, `help.rs`;
  `crates/cli/src/collab.rs`; `ui/src/views/addagent.tsx`,
  `topicvisual.tsx`, `ui/src/agentbands.ts`, `ui/src/write/barbuilt.ts`;
  `docs/councils.md`.
- **The gate**: `xtask/src/gates.rs` (sizes, layers), `contract/steps.txt`.
- **The two designs it builds on**: 865
  (`compare/target/work/primitives865/docs/design/primitives.md` §1, §3,
  §8, §11.1, §11.5) and 859's `conductor-cards.md` (C4).

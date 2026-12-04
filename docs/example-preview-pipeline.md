<!-- public -->

# Example: every branch tried before it lands

Say a branch holds a handful of cards your agents finished: a fix, a new
page, a change to a query. Before any of it reaches `main`, you want to
use it: the branch built and running somewhere of its own, the cards it
holds in front of whoever tries it, each passed or failed where they read
about it, and a record of every time that was done. This is how
Mythwright's own work is tried before it lands, and every part of it is a
blueprint or a row of a table that you can read and change.

The shape:

1. A branch is pushed (by you, or by the agents' merge of their cards).
2. The resource group's `dev` environment is **run** for that branch. Its
   blueprint builds the branch and starts what was built at an address of
   its own.
3. The cards the branch holds move to a `staging` column and are given to
   whoever tries the preview.
4. That person is told in their inbox: the address, and the cards, each
   with **Pass** and **Fail** beside it. A card failed goes back to
   `ready` with the reason, which its agent is told when it next has it.
   A card passed goes on to `done`.
5. Each run of the environment is kept as a row of a `deployments` table:
   when, which branch and commit, whether it came up, how long it took
   and where it answers.
6. When everything passes, you land the branch.

## What is yours, and what is the factory's

**Yours**: how your project is built and started. Mythwright does not
know your build system. You give it two commands, as settings of the
blueprint below:

- `build`: a program of yours that checks the branch out (it is handed the
  branch) and builds it.
- `serve`: the program that runs what was built, given the port it is to
  answer on.

**The factory's**: everything around them. Running the blueprint for a
branch, starting and watching what was built as a service, moving and
giving cards, the inbox line and its buttons, the table, and the events
anything else can listen for.

## Set it up

The environment, and the blueprint it is loaded by:

```
mw blueprint load preview.js
mw project environment shop dev add
mw project environment shop dev deploy preview
```

`preview` is the blueprint below, written into a file and loaded into the
factory. Its commands, the port and who tries it are its settings, with
the defaults written in it: change them there and load it again, or say
them as it is started.

Then, each time there is something to try, start it for the environment
with the branch and the cards it holds:

```
mw apply preview --project shop --environment dev \
  --param branch=origin/dev --param 'cards=["shop-12","shop-14"]'
```

**Run** in the environment's drawer in the client (or `mw project
environment shop dev run origin/dev`) does the same with the branch alone:
it hands the blueprint `branch` and nothing more, so the preview is built
and served and no card is moved. To have Run bring the cards too, let the
blueprint find them itself: a `board.list` decision of the column your
merged cards wait in, in place of the `cards` setting.

## The blueprint

```js
// preview.js
var meta = {
  name: "preview",
  takes: [
    { name: "branch", kind: "text", sentence: "The branch to try, as the environment's Run hands it." },
    { name: "cards", kind: "list", default: [], sentence: "The cards the branch holds." },
    { name: "build", kind: "text", default: "./scripts/build-preview", sentence: "Checks the branch out and builds it." },
    { name: "serve", kind: "text", default: "./target/release/shop", sentence: "Runs what was built." },
    { name: "port", kind: "number", default: 7760, sentence: "Where the preview answers." },
    { name: "tried_by", kind: "text", default: "user:you", sentence: "Who tries it." },
  ],
  does: ["collection.ensure", "service.stop", "shell", "service.start", "service.wait_healthy",
    "board.move", "board.update", "inbox.tell", "record.add"],
  holds: ["shell", "fleet", "projects:write", "inbox:write", "records", "board"],
  ends: ["done"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function next(view) {
  var about = view.about;
  var decided = [], at = null;
  // Each in turn, the next once the one before has ended.
  function then(decision) {
    decided.push(decision);
    var one = found(view, decision.key);
    if (!one || one.status === "in hand") throw decided;
    return one;
  }
  // A deploy that failed is kept as a row too, and then the run fails with why.
  function failed(why) {
    decided.push({ key: "kept-failed", do: "record.add", with: { collection: "deployments", fields: {
      title: about.branch, branch: about.branch, result: "failed", why: why,
    } } });
    var kept = found(view, "kept-failed");
    if (!kept || kept.status === "in hand") return { do: decided };
    return { do: decided.concat([{ key: "failed", do: "fail", with: { message: why } }]) };
  }
  try {
    // The table each deploy is kept in, made the first time.
    then({ key: "table", do: "collection.ensure", with: { name: "deployments", by_hand: false, fields: {
      branch: { type: "text" }, result: { type: "choice", of: ["up", "failed"] }, address: { type: "text" },
      why: { type: "text" },
    } } });
    // The preview shown before, put away.
    then({ key: "before", do: "service.stop", with: { service: "preview" } });
    var built = then({ key: "built", do: "shell", with: { cmd: [about.build, about.branch] } });
    if (built.status === "failed") return failed(built.why);
    var serve = then({ key: "serve", do: "service.start", with: {
      name: "preview", cmd: [about.serve, "--port", "{port}"], port: about.port, restart: "never", health: { tcp: true },
    } });
    if (serve.status === "failed") return failed(serve.why);
    var up = then({ key: "up", do: "service.wait_healthy", with: { service: "preview" } });
    if (up.status === "failed") return failed(up.why);
    at = "http://" + serve.output.address + "/";
    // The cards the branch holds, moved to where they are tried from, and given to whoever tries it.
    if (about.cards.length > 0) {
      then({ key: "staged", do: "board.move", each: about.cards.map(function (id) {
        return { id: id, to: "staging", note: "On the preview at " + at };
      }) });
      then({ key: "given", do: "board.update", each: about.cards.map(function (id) {
        return { id: id, assignee: about.tried_by };
      }) });
    }
    // Whoever ran it told that the preview is ready, with the cards to pass or fail.
    then({ key: "told", do: "inbox.tell", with: {
      to: "applier", why: "preview", about: view.instance.id,
      says: "The preview of " + about.branch + " is ready to try at " + at,
      parts: [
        { kind: "cards", column: "staging", pass_to: "done", fail_to: "ready", tab: "To test" },
        { kind: "runs", key: view.instance.key, tab: "Deployment" },
        { kind: "links", links: [at], tab: "Links" },
      ],
    } });
    // This deploy kept as a row of the project's deployments.
    then({ key: "kept", do: "record.add", with: { collection: "deployments", fields: {
      title: about.branch, branch: about.branch, result: "up", address: at,
    } } });
  } catch (waiting) {
    if (waiting === decided) return { do: decided };
    throw waiting;
  }
  return { end: "done", said: { address: at, cards: about.cards } };
}
```

Read it from the top: each decision comes once the one before it has
ended, and what each does is said beside it. `mw blueprint show preview`
says what it takes and may do, and `mw blueprint try preview --view
view.json` what it would decide for a view of your own, before you trust
it with your board.

## What you see

- **Your inbox**: one line, *The preview of origin/dev is ready to try at
  …*. Opened, it has three tabs. **To test** lists the cards with Pass and
  Fail. **Deployment** lists every run of this environment, and each opens
  its steps and what they printed. **Links** holds the address.
- **The board**: the cards in `staging`, given to you, each with a note
  saying where they can be tried.
- **The `deployments` table**: a row for each run, up or failed and why,
  so the recent history of an environment is read in one place.
- **The environment's row** in the resource group's environments: its last run in
  one sentence, and **Run** again for another branch.

## Going further

Everything above is a starting point; each of these is a decision or a
blueprint more:

- **Show what was checked.** Have your CI or your own test command write
  each run as a row of a table (`test-runs`: what was run, on which
  commit, how long, passed or not), and add a `rows` part to the inbox
  line that shows the rows for the branch's commits. Whoever tries the
  preview sees what already passed beside what is left to try.
- **Try it on real data.** When what you build is Mythwright itself, as
  ours is, `factory.snapshot` takes a copy of the factory in use and the
  preview serves that copy: everything you have, nothing you can break.
  For a service of your own, the same place in the blueprint is a
  decision that restores last night's database copy into the preview's.
- **Do something when it is ready.** The load emits
  `project.environment.ready` with the address and the cards
  ([Environments](environments.md), *Events of a load*). A blueprint of
  yours that hears it can have an agent try each card against the
  address and write what it found under the card, before a person looks.
- **Land when everything passes.** A blueprint that hears a card moved to
  `done` can check whether any card of the branch is still in `staging`,
  and when none is, merge the branch (`merge`, as the fleet does) and run
  the next environment for it.
- **Keep several.** `dev` for every branch, `staging` for what is about to
  ship, each its own port, each with its own row in the
  deployments table.

The factory decides none of this on its own: which branch, which cards,
who tries them and what happens when they pass are all in the blueprint above,
so a team that works differently changes it.

See also [Environments](environments.md) for variables, secrets and
loading from a branch, and [Approvals](approvals.md) for a go-ahead a run
waits on.

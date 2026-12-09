<!-- public -->

# Example: a team wiki kept current by agents

Say your team keeps a handbook for a service called `shop`: how it is
deployed, how to roll a deploy back, how branches are named. It is right
the week it is written and drifts after that, because nobody's job is to
read every merge and ask which page it makes wrong. This is how Mythwright
keeps it current: the handbook is a wiki of pages, each merge has an agent
asked to bring the pages it touches up to date, and a reader who wants
something added says so in a reply, which becomes a card on the board.

Each part is a blueprint or a row of a table, and you can read and change
every one of them.

## 1. The wiki

A page has a title, a post and a summary of what is known now kept at its
top, and, with its discussion on, replies under it ([pages.md](pages.md)). A
page may hold pages under it, to any depth, and one with nothing above it is
a wiki.
Make the handbook a wiki of the project's:

```sh
mw page make "Handbook" --project shop --body "How we build, ship and run the shop." --discussion
mw page make "Deploying" --under "Handbook" --body "How the shop is deployed." --discussion
mw page make "Rolling back" --under "Deploying" --discussion
mw page make "Naming branches" --under "Handbook" --discussion
mw page show "Handbook"
```

In the client it is under **Pages** on the rail at the left, and each page
opens as a page of its own, its address its title. The post and the summary
are written in place, as a document is; each change is kept as a revision
of the page. A page may be marked `standing`, kept up to date and never
answered, which is what most handbook pages are:

```sh
mw page list
mw record set @-topics-2 status=standing
```

A page is read by whoever may read records in the factory: write nothing
in the handbook that is not for everybody here.

## 2. Somebody to keep it

Add a role to the project's fleet whose agents keep the handbook and do
nothing else. It is a row of the project's `agents`:

```sh
mw record add shop agents title=writer role=writer count=1 permission=read told="You keep the team's handbook, a wiki of pages, true to the code. You change pages and nothing else."
```

`permission=read` lets its program read the project's files and change
none of them; it changes pages with the factory's own command, which is
held by what its agent may ask of the factory. No stage gives this role
cards, so it is asked only by what is below.

## 3. Ask it after each merge

A pipeline is a blueprint that a row of the table `triggers` names (`mw
project create shop --with pipelines` gives a new project that table).
This one is run when `main` moves: it reads what the merge changed and
asks the writer to bring the pages up to date.

```js
// wiki.js
var meta = {
  name: "wiki",
  takes: [
    { name: "branch", kind: "text", sentence: "The branch that moved." },
    { name: "commit", kind: "text", sentence: "Where it moved to." },
  ],
  does: ["shell", "channel.ensure", "agent.task"],
  holds: ["shell", "channels:write", "agents:write"],
  ends: ["done"],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function next(view) {
  var about = view.about, project = view.instance.project;
  // What the merge changed, and where the writer says what it did.
  var decided = [
    { key: "changed", do: "shell", with: { cmd: ["git", "show", "--stat", "--format=%s", about.commit] }, must: true },
    { key: "channel", do: "channel.ensure", with: { name: project, project: project }, must: true },
  ];
  var changed = found(view, "changed"), channel = found(view, "channel");
  if (!changed || changed.status === "in hand" || !channel || channel.status === "in hand") return { do: decided };
  decided.push({ key: "update", do: "agent.task", with: {
    role: "writer",
    channel: channel.output.id,
    prompt: about.branch + " moved to " + about.commit + ", which changed:\n\n" + changed.output.stdout +
      "\n\nRead the pages of the Handbook wiki (`mw page show Handbook`, and each page under it) and bring " +
      "up to date any that this makes wrong, with `mw record set <page> body=...`. Change nothing else. Say " +
      "which pages you changed and why, or that none needed it.",
  }, must: true });
  var update = found(view, "update");
  return update && update.status !== "in hand" ? { end: "done" } : { do: decided };
}
```

Load it, and add the row that runs it:

```sh
mw blueprint load wiki.js
mw record add shop triggers title=wiki pipeline=wiki on=branch branch=main
```

A row that says `on=branch` has the project's branches followed: when
`main` moves in the project's repository, by a merge of the fleet's or
a commit of anybody's, the pipeline is run and handed the branch and the commit it moved to. The
writer says in the project's channel which pages it changed and why, and
each change of a page is kept as a revision, so one you disagree with is
seen, and can be put back.

Which pages a merge touches is the writer's to work out from what changed
and what the pages say. To make that easier, keep one page for each part
of the service, and say at the top of its post which folders it is about.

## 4. Replies that ask for something become cards

Anybody reading a page can reply under it, its discussion being on. A reply,
on any page, that
begins with `request:` is somebody asking for the page, or the service, to
change: a small blueprint of your own hears it and adds a card.

```js
// wiki-requests.js
var meta = {
  name: "wiki-requests",
  hears: [{ name: "asked", on: "record.commented", scope: "fleet", where: { collection: "topics" } }],
  does: ["board.add"],
  holds: ["board:write"],
  ends: ["done"],
};

function next(view) {
  var said = view.heard ? view.heard.data : null;
  // A reply that does not begin with the word is only a reply.
  if (!said || String(said.body).toLowerCase().indexOf("request:") !== 0) return { end: "done" };
  var add = { key: "add", do: "board.add", with: {
    project: view.instance.project, title: said.body, body: "Asked on the wiki page " + said.id + ".", labels: ["wiki"],
  } };
  var done = (view.done || [])[0];
  return done && done.status !== "in hand" ? { end: "done" } : { do: [add] };
}
```

```sh
mw blueprint load wiki-requests.js
mw apply wiki-requests --project shop
mw page reply "Rolling back" "request: say how long a rollback takes"
mw board shop
```

The card lands in the board's first column, labelled `wiki`, and names the
page it was asked on. From there it is a card like any other: put it in
`ready` and the fleet works it, or answer it yourself. A reply that says
something without `request:` is only a reply.

The word is the team's to choose, and so is what a reply has to say to be
a card: the line of `next` that looks for it is yours to change, loaded
again as a version of its own.

## 5. Readers, and agents, in the pages

- A reply to a page that names an agent with `@` asks that agent: it is
  given the page and the replies above, and answers under the reply that
  asked. `@shop-writer-1 is this page still right after Tuesday's change?`
  is a question the writer can answer.
- A reply can be marked as what answered a page, and a page closed or
  opened again (`mw page answer`, `mw record set @-topics-2
  status=closed`).
- `mw page move` reorders the tree: a page goes under another, before
  one beside it, or to the top as a wiki of its own.

## What it does not do

- It does not read your code and decide what the handbook should say. The
  writer agent does, with a real agent program behind it: out of the box
  agents run on a small built-in assistant that cannot do this work
  ([extensions.md](extensions.md) says how to add one).
- It does not keep any page from anybody who may read records.
- A wiki goes on the web through a project's site: a route of its
  `design/site.json` that names the wiki draws it and every page under
  it. Hosting it for you is planned, as a hosted service.

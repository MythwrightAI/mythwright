// std/watch-workers: tells somebody, once, when a worker the factory does not
// start (an outside agent, on another machine) has work waiting and none
// begun, or is on duty with nothing to do, for so long (card 1633).
//
// The factory keeps no turn of an outside worker, so nothing else notices a
// worker that sits idle. This looks at what the boards say, and only that:
// whose cards are where. It restarts, reassigns and moves nothing, and tells
// only whoever `tell` names: whoever turned it on, where nothing is said.
//
//   ready  a watched worker holds a card in a `waiting` column it can begin
//          (no card it waits on is left), and none in a `working` column,
//          on any board watched, for `ready_for`: one line.
//   idle   a worker `on_duty` holds no card in a `working` column and none
//          it can begin in a `waiting` one, for `idle_for`: one line.
//
// Each is an episode: one a worker and a rule across everything watched,
// begun when it is first seen and over when it is no longer so. It is kept
// with the instance (`episodes`), with when it began and whether it was
// told, so a restart neither forgets it nor tells it again; a line read
// arms nothing. Its time is waited out by a timer of its own (`std/later`,
// `due-<episode>`), which keeps across a stop, and it is looked at again as
// it is turned on, as the daemon starts and as any card it watches moves or
// is given. A line says what was seen: whose, which cards, and how long.
//
// Its time is the time of what it heard (an event's `ts`), so "for 16
// minutes" is how long it has been seen so, not how long it was so before
// it was turned on.
//
//   mw apply std/watch-workers --project shop --key watch-workers \
//       --param workers=box-worker --param on_duty=box-worker \
//       --param boards=shop,shop-client --param tell=agent:<who-looks-after-them>
//
// The rules are `RULES`, below: the next two (a card in a working column on
// which its worker has said nothing for so long; a hand-back waiting in
// review) are each another entry there, their episodes keyed by the
// project, the card and which of its moves it is.

var DAY = 86400000;
// What the cases are played at: an hour into 2026, and so many minutes on.
var T0 = 1767229200000;
function at(minutes) {
  return T0 + minutes * 60000;
}
// And the instance they are asked for.
var INSTANCE = { id: "in_w1", project: "shop" };

var meta = {
  name: "std/watch-workers",
  version: "1",
  process_name: "Watches outside workers",
  description: "Tells somebody once when a worker the factory does not start has a card waiting and none begun, or is on duty with nothing to do, for so long.",
  labels: ["watcher"],
  takes: [
    { name: "workers", kind: "list", default: [], label: "Workers", says: "The workers it watches, by their agents' names: those the factory does not start, such as `box-worker`." },
    { name: "on_duty", kind: "list", default: [], label: "On duty", says: "The workers on duty, by name: one with nothing to do for `idle_for` is said. Each is watched, named in `workers` or not." },
    { name: "boards", kind: "list", default: [], label: "Boards", says: "The projects whose boards it watches, by id; none, the project it is turned on for." },
    { name: "ready_for", kind: "duration", default: "15m", label: "Ready for", says: "How long a worker has a card waiting it can begin and none begun before it is said, as `15m`." },
    { name: "idle_for", kind: "duration", default: "15m", label: "Idle for", says: "How long a worker on duty has nothing waiting it can begin and nothing begun before it is said, as `15m`." },
    { name: "waiting", kind: "list", default: ["ready"], label: "Waiting in", says: "The columns where a card waits to be begun." },
    { name: "working", kind: "list", default: ["doing"], label: "Worked in", says: "The columns where a card is being worked." },
    { name: "tell", kind: "list", default: ["applier"], label: "Tell", says: "Who is told: `applier`, whoever turned it on; or each an actor (`agent:<name>`, `user:<id>`) or a handle." },
  ],
  // Every look reads what is kept and keeps what it found: they take turns.
  one_at_a_time: true,
  hears: [
    // Turned on: what stands already is looked at.
    { name: "first", on: "instance.active", scope: "own" },
    // The daemon started again: what came due while it was away is said once.
    { name: "started", on: "system.started" },
    // An episode's time is over.
    { name: "due", on: "instance.finished", scope: "own", where: { status: "done" } },
    // A card of any board moved, given, added or taken away; those of boards it does not watch are passed by.
    { name: "board", on: "board.item.*", scope: "fleet" },
  ],
  does: ["board.list", "board.after", "inbox.tell"],
  holds: ["board:read", "inbox:write", "blueprints"],
  ends: ["on"],
  cases: [
    {
      name: "turned on, it does nothing until it listens",
      view: { about: about({}), instance: INSTANCE, done: [] },
      answer: { end: "on", said: {} },
    },
    {
      name: "at its own first moment, it reads the columns it watches of each board",
      view: { about: about({}), instance: INSTANCE, by: "first", heard: active("in_w1", 0), done: [] },
      answer: { do: reads() },
    },
    {
      name: "the first moment of its timer is not its own, and does nothing",
      view: { about: about({}), instance: INSTANCE, by: "first", heard: active("in_l1", 0), done: [] },
      answer: { end: "on", said: {} },
    },
    {
      name: "nothing given to a watched worker begins nothing, and is kept as it was",
      view: { about: about({}), instance: INSTANCE, by: "first", heard: active("in_w1", 0),
        done: read([card("shop-1", "ready", "agent:ada-helper")], [], [], []) },
      answer: { end: "on", said: { open: [], told: [] } },
    },
    {
      name: "a card waiting for a watched worker with none begun begins its episode and its timer, and tells nothing yet",
      view: { about: about({}), instance: INSTANCE, by: "first", heard: active("in_w1", 0),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [], []).concat([ended("arm-ready-box-worker", "start", {})]) },
      answer: { do: reads().concat([arm("ready box-worker", "15m"), keep({ "ready box-worker": episode("ready", 0, false) }, ["shop-1"], { open: ["ready box-worker"], told: [] })]) },
    },
    {
      name: "its time over with the card still waiting, it is told once, saying what was seen",
      view: { about: about({}), instance: INSTANCE, by: "due", heard: over(16), kept: kept("ready", false, ["shop-1"]),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [], []) },
      answer: { do: reads().concat([tell("ready", "shop-1", 0, "box-worker has a card in Ready (shop-1) and none in Doing for 16 minutes.")]) },
    },
    {
      name: "told, the same episode is told nothing more however often it is looked at",
      view: { about: about({}), instance: INSTANCE, by: "due", heard: over(40), kept: kept("ready", true, ["shop-1"]),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [], []) },
      answer: { end: "on", said: { open: ["ready box-worker"], told: [] } },
    },
    {
      name: "a card of the worker's begun on another board it watches ends the episode and its timer",
      view: { about: about({}), instance: INSTANCE, by: "board", heard: moved("mill", "mill-3", "ready", "doing", 10), kept: kept("ready", false, ["shop-1"]),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [], [card("mill-3", "doing", "agent:box-worker")]) },
      answer: { do: reads().concat([{ key: "calm-ready-box-worker", do: "stop", with: { instance: "due-ready-box-worker", missing_ok: true } }]) },
    },
    {
      name: "a waiting card that waits on cards not done is no work waiting",
      view: { about: about({}), instance: INSTANCE, by: "first", heard: active("in_w1", 0),
        done: read([card("shop-1", "ready", "agent:box-worker", { after: ["shop-2"] })], [], [], [])
          .concat([ended("after-shop-1", "board.after", { came: "waits", left: ["shop-2"] }), ended("kept", "set", { looked: { open: [], told: [] } })]) },
      answer: { end: "on", said: { open: [], told: [] } },
    },
    {
      name: "two cards waiting at once, on two boards, are one episode said in one line",
      view: { about: about({}), instance: INSTANCE, by: "due", heard: over(16), kept: kept("ready", false, ["shop-1", "mill-3"]),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [card("mill-3", "ready", "box-worker")], []) },
      answer: { do: reads().concat([tell("ready", "shop-1", 0, "box-worker has 2 cards in Ready (shop-1, mill-3) and none in Doing for 16 minutes.")]) },
    },
    {
      name: "a card given away from a watched worker is looked at",
      view: { about: about({}), instance: INSTANCE, by: "board", heard: given("shop", "shop-1", "agent:ada-helper", "agent:box-worker"), done: [] },
      answer: { do: reads() },
    },
    {
      name: "what nobody it watches is given, on a board it watches, and anything of another board, is passed by",
      view: { about: about({}), instance: INSTANCE, by: "board", heard: moved("shop", "shop-9", "review", "done", 5), kept: kept("ready", false, ["shop-1"]), done: [] },
      answer: { end: "on", said: {} },
    },
    {
      name: "a card of a board it does not watch is passed by, whoever has it",
      view: { about: about({}), instance: INSTANCE, by: "board", heard: given("forge", "forge-1", "agent:box-worker", ""), done: [] },
      answer: { end: "on", said: {} },
    },
    {
      name: "a worker on duty with nothing waiting and nothing begun, its time over, is said",
      view: { about: about({ on_duty: ["box-worker"] }), instance: INSTANCE, by: "due", heard: over(16), kept: kept("idle", false, []),
        done: read([], [], [], []) },
      answer: { do: reads().concat([tell("idle", "", 0, "box-worker is on duty and has no card in Ready or Doing for 16 minutes.")]) },
    },
    {
      name: "a worker on duty whose one waiting card waits on others is said with that card",
      view: { about: about({ on_duty: ["box-worker"] }), instance: INSTANCE, by: "due", heard: over(16), kept: kept("idle", false, ["shop-1", "shop-2"]),
        done: read([card("shop-1", "ready", "agent:box-worker", { after: ["shop-2"] })], [], [], []).concat([ended("after-shop-1", "board.after", { came: "waits" })]) },
      answer: { do: reads().concat([
        { key: "after-shop-1", do: "board.after", with: { id: "shop-1", done: "done" } },
        tell("idle", "", 0, "box-worker is on duty and has no card in Doing, and none in Ready it can begin (shop-1 waits on other cards), for 16 minutes."),
      ]) },
    },
    {
      name: "as the daemon starts, an episode whose time came while it was away is told once, with how long it has been",
      view: { about: about({}), instance: INSTANCE, by: "started", heard: { topic: "system.started", ts: at(40), data: {} }, kept: kept("ready", false, ["shop-1"]),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [], []) },
      answer: { do: reads().concat([tell("ready", "shop-1", 0, "box-worker has a card in Ready (shop-1) and none in Doing for 40 minutes.")]) },
    },
    {
      name: "a telling that failed is not kept as told, so the next look tries it again",
      view: { about: about({}), instance: INSTANCE, by: "due", heard: over(16), kept: kept("ready", false, ["shop-1"]),
        done: read([card("shop-1", "ready", "agent:box-worker")], [], [], [])
          .concat([{ key: "tell-ready-box-worker", do: "inbox.tell", status: "failed", why: "`agent:reader` names nobody" }]) },
      answer: { end: "on", said: { open: ["ready box-worker"], told: [] } },
    },
  ],
};

// What the cases are given: its settings with `more` over them.
function about(more) {
  var given = {
    workers: ["box-worker"], on_duty: [], boards: ["shop", "mill"], ready_for: "15m", idle_for: "15m",
    waiting: ["ready"], working: ["doing"], tell: ["agent:reader"],
  };
  for (var key in more) given[key] = more[key];
  return given;
}
function ended(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function card(id, status, assignee, more) {
  return { id: id, title: id, status: status, assignee: assignee, more: more || {} };
}
// The columns read, shop's Ready and Doing, then mill's: as decided, and as each ended with the cards given.
function reads() {
  return [["shop", "ready"], ["shop", "doing"], ["mill", "ready"], ["mill", "doing"]].map(function (one, n) {
    return { key: "read-" + Math.floor(n / 2) + "-" + (n % 2), do: "board.list", with: { project: one[0], status: one[1] } };
  });
}
function read(shopReady, shopDoing, millReady, millDoing) {
  return [shopReady, shopDoing, millReady, millDoing].map(function (items, n) {
    return ended(reads()[n].key, "board.list", { items: items, last: "done" });
  });
}
function active(instance, minutes) {
  return { topic: "instance.active", ts: at(minutes), source: { instance: instance }, data: {} };
}
function over(minutes) {
  return { topic: "instance.finished", ts: at(minutes), source: { instance: "in_l1" }, data: { key: "due-ready-box-worker", status: "done" } };
}
function moved(project, id, from, to, minutes) {
  return { topic: "board.item.moved", ts: at(minutes), data: { project: project, id: id, from: from, to: to } };
}
function given(project, id, now, was) {
  return { topic: "board.item.updated", ts: at(3), data: { project: project, id: id, status: "ready", assignee: now, changed: ["assignee"], was: { assignee: was } } };
}
function episode(rule, minutes, told) {
  return { rule: rule, since: at(minutes), told: told };
}
function kept(rule, told, watching) {
  var episodes = {};
  episodes[rule + " box-worker"] = episode(rule, 0, told);
  return { episodes: episodes, watching: watching };
}
function arm(id, after) {
  return { key: "arm-" + timerOf(id).slice(4), do: "start", with: { blueprint: "std/later", as: timerOf(id), with: { after: after, about: id } } };
}
function keep(episodes, watching, looked) {
  return { key: "kept", do: "set", with: { episodes: episodes, watching: watching, looked: looked } };
}
function tell(rule, place, since, says) {
  return { key: "tell-" + rule + "-box-worker", do: "inbox.tell", with: {
    to: ["agent:reader"], why: rule, about: "agent:box-worker", place: place, once: rule + " box-worker since " + at(since), says: says,
  } };
}

// What has been decided so far: each decided again in every answer, and the
// next only once those before it have ended.
var WAIT = {};
var MOST_AT_ONCE = 8;

function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// Several side by side, at most so many in hand at once: what each gave
// (`null` where it failed), once every one has ended.
Steps.prototype.all = function (wanted) {
  var self = this, gave = [], waiting = 0;
  for (var i = 0; i < wanted.length; i++) {
    var one = wanted[i];
    self.decided.push(one);
    var done = self.done[one.key];
    if (!done || done.status === "in hand" || !done.status) {
      waiting++;
      if (waiting >= MOST_AT_ONCE) throw WAIT;
      gave.push(undefined);
      continue;
    }
    gave.push(done.status === "ended" ? done.output || {} : null);
  }
  if (waiting) throw WAIT;
  return gave;
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function list(value) {
  if (Array.isArray(value)) return value.map(String).map(function (one) { return one.trim(); }).filter(Boolean);
  if (typeof value === "string") return value.split(",").map(function (one) { return one.trim(); }).filter(Boolean);
  return [];
}

function has(all, one) {
  return all.indexOf(one) >= 0;
}

// A worker by its name, however it is said: `box-worker` or `agent:box-worker`.
function named(actor) {
  var said = String(or(actor, "")).trim();
  return said.indexOf("agent:") === 0 ? said.slice(6) : said;
}

// How long a while said as `15m`, `1h30m`, `90s` or `2d` is, in milliseconds.
function ms(said) {
  if (typeof said === "number") return said;
  var total = 0, found = false, re = /(\d+(?:\.\d+)?)\s*(ms|s|m|h|d)/g, part;
  var units = { ms: 1, s: 1000, m: 60000, h: 3600000, d: DAY };
  while ((part = re.exec(String(or(said, ""))))) {
    found = true;
    total += Number(part[1]) * units[part[2]];
  }
  return found ? total : 15 * 60000;
}

// A while in words: `16 minutes`, `1 minute`, `2 hours 5 minutes`.
function lasted(span) {
  var minutes = Math.max(0, Math.floor(span / 60000));
  var hours = Math.floor(minutes / 60), left = minutes % 60;
  var say = function (n, one) { return n + " " + one + (n === 1 ? "" : "s"); };
  if (hours < 2) return say(minutes, "minute");
  return left ? say(hours, "hour") + " " + say(left, "minute") : say(hours, "hour");
}

// A column as people read it: `ready` is Ready.
function column(name) {
  return name.charAt(0).toUpperCase() + name.slice(1);
}
function columns(names) {
  return names.map(column).join(" or ");
}

// What it is told to watch, read once a look.
function settings(view) {
  var about = view.about || {};
  var duty = list(about.on_duty).map(named);
  var workers = list(about.workers).map(named);
  duty.forEach(function (one) { if (!has(workers, one)) workers.push(one); });
  var boards = list(about.boards);
  var own = (view.instance || {}).project;
  if (!boards.length && own) boards = [own];
  return {
    workers: workers, duty: duty, boards: boards,
    waiting: list(or(about.waiting, ["ready"])), working: list(or(about.working, ["doing"])),
    tell: list(or(about.tell, ["applier"])),
    ready_for: ms(or(about.ready_for, "15m")), idle_for: ms(or(about.idle_for, "15m")),
  };
}

// The rules. Each says, of one worker and its cards where they are now,
// the episodes that hold: each an `id` (what keeps it one across looks),
// whom it is `about`, what opens it (`place`) and what is said once it has
// held for its while (`says`, given the while in words). Quiet and Review
// come next, each another entry, keyed by project, card and move.
var RULES = [
  {
    name: "ready", why: "ready", for: "ready_for",
    seen: function (worker, mine, set) {
      var ready = mine.filter(function (card) { return card.waits && !card.held; });
      var begun = mine.filter(function (card) { return card.works; });
      if (!ready.length || begun.length) return [];
      var ids = ready.map(function (card) { return card.id; });
      var where = columns(ready.map(function (card) { return card.status; }).filter(function (one, i, all) { return all.indexOf(one) === i; }));
      return [{
        id: "ready " + worker, about: "agent:" + worker, place: ids[0],
        says: function (span) {
          var cards = ids.length === 1 ? "a card" : ids.length + " cards";
          return worker + " has " + cards + " in " + where + " (" + ids.join(", ") + ") and none in " + columns(set.working) + " for " + span + ".";
        },
      }];
    },
  },
  {
    name: "idle", why: "idle", for: "idle_for",
    seen: function (worker, mine, set) {
      if (!has(set.duty, worker)) return [];
      if (mine.some(function (card) { return card.works || (card.waits && !card.held); })) return [];
      var held = mine.filter(function (card) { return card.waits && card.held; }).map(function (card) { return card.id; });
      return [{
        id: "idle " + worker, about: "agent:" + worker, place: "",
        says: function (span) {
          if (!held.length) {
            return worker + " is on duty and has no card in " + columns(set.waiting) + " or " + columns(set.working) + " for " + span + ".";
          }
          var waits = held.join(", ") + (held.length === 1 ? " waits" : " wait") + " on other cards";
          return worker + " is on duty and has no card in " + columns(set.working) + ", and none in " + columns(set.waiting) +
            " it can begin (" + waits + "), for " + span + ".";
        },
      }];
    },
  },
];

function ruleOf(name) {
  return RULES.filter(function (rule) { return rule.name === name; })[0];
}

// What an episode's timer is called: `due-ready-box-worker`.
function timerOf(id) {
  return "due-" + id.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 60);
}

// Whether what was heard may change what it sees: anything but a card of a
// board it does not watch, or one that is nobody's it watches and comes to
// no column it reads.
function heeds(view, set) {
  var heard = view.heard || {}, data = heard.data || {};
  var kept = view.kept || {}, watching = kept.watching || [];
  switch (view.by) {
    case "first": return (heard.source || {}).instance === (view.instance || {}).id;
    case "due": return String(or(data.key, "")).indexOf("due-") === 0;
    case "started": return true;
    case "board": break;
    default: return false;
  }
  if (!has(set.boards, data.project)) return false;
  var read = set.waiting.concat(set.working);
  var watched = function (actor) { return actor !== undefined && actor !== null && has(set.workers, named(actor)); };
  if (has(watching, data.id)) return true;
  switch (heard.topic) {
    case "board.item.moved": return has(read, data.to);
    case "board.item.created": return has(read, data.status);
    case "board.item.updated": return watched(data.assignee) || watched((data.was || {}).assignee);
    default: return false;
  }
}

// One look: the columns it reads of each board read, the waiting cards of
// its workers that wait on other cards asked whether any is left, each
// rule asked of each worker, and what that changes done and kept.
function look(s, view, set) {
  var now = Number(or((view.heard || {}).ts, 0));
  var read = set.waiting.concat(set.working);
  var reads = [], at = [];
  set.boards.forEach(function (project, i) {
    read.forEach(function (name, j) {
      reads.push({ key: "read-" + i + "-" + j, do: "board.list", with: { project: project, status: name } });
      at.push({ project: project, column: name });
    });
  });
  var lists = s.all(reads);
  var cards = [], last = {};
  lists.forEach(function (gave, n) {
    if (!gave) return;
    var where = at[n];
    if (gave.last) last[where.project] = gave.last;
    (gave.items || []).forEach(function (item) {
      var worker = named(or(item.assignee, (item.more || {}).assignee));
      if (!worker || !has(set.workers, worker) || item.status !== where.column) return;
      cards.push({
        id: item.id, status: item.status, project: where.project, worker: worker,
        waits: has(set.waiting, item.status), works: has(set.working, item.status),
        after: list((item.more || {}).after), held: false,
      });
    });
  });
  // Whether a waiting card waits on cards not yet done, as the board says.
  var asked = cards.filter(function (card) { return card.waits && card.after.length; });
  var answers = s.all(asked.map(function (card) {
    return { key: "after-" + card.id, do: "board.after", with: { id: card.id, done: or(last[card.project], "done") } };
  }));
  asked.forEach(function (card, n) { card.held = !!answers[n] && answers[n].came === "waits"; });

  var kept = view.kept || {};
  var had = kept.episodes || {};
  var episodes = {}, seen = [];
  set.workers.forEach(function (worker) {
    var mine = cards.filter(function (card) { return card.worker === worker; });
    RULES.forEach(function (rule) {
      rule.seen(worker, mine, set).forEach(function (one) {
        one.rule = rule;
        seen.push(one);
      });
    });
  });
  var changes = [], tells = [], told = [];
  seen.forEach(function (one) {
    var was = had[one.id];
    var now_ = was ? { rule: was.rule, since: was.since, told: was.told } : { rule: one.rule.name, since: now, told: false };
    episodes[one.id] = now_;
    if (!was) {
      changes.push({ key: "arm-" + timerOf(one.id).slice(4), do: "start", with: {
        blueprint: "std/later", as: timerOf(one.id), with: { after: lasting(set[one.rule.for]), about: one.id },
      } });
    }
    if (!now_.told && now - now_.since >= set[one.rule.for]) {
      tells.push({ one: one, step: { key: "tell-" + timerOf(one.id).slice(4), do: "inbox.tell", with: {
        to: set.tell, why: one.rule.why, about: one.about, place: one.place,
        once: one.id + " since " + now_.since, says: one.says(lasted(now - now_.since)),
      } } });
    }
  });
  Object.keys(had).forEach(function (id) {
    if (!episodes[id]) changes.push({ key: "calm-" + timerOf(id).slice(4), do: "stop", with: { instance: timerOf(id), missing_ok: true } });
  });
  var did = s.all(changes.concat(tells.map(function (one) { return one.step; })));
  tells.forEach(function (one, n) {
    if (did[changes.length + n]) {
      episodes[one.one.id].told = true;
      told.push(one.one.id);
    }
  });
  var watching = [];
  cards.forEach(function (card) {
    [card.id].concat(card.after).forEach(function (id) { if (!has(watching, id)) watching.push(id); });
  });
  var said = { open: Object.keys(episodes), told: told };
  // What this look found is kept with what it changed, so the look says it once that is set (`next`).
  var keeps = { episodes: episodes, watching: watching, looked: said };
  if (!same([episodes, watching], [had, kept.watching || []])) s.all([{ key: "kept", do: "set", with: keeps }]);
  return said;
}

// Whether two values are the same whatever order their keys are kept in.
function same(a, b) {
  var sorted = function (value) {
    if (Array.isArray(value)) return value.map(sorted);
    if (!value || typeof value !== "object") return value;
    var out = {};
    Object.keys(value).sort().forEach(function (key) { out[key] = sorted(value[key]); });
    return out;
  };
  return JSON.stringify(sorted(a)) === JSON.stringify(sorted(b));
}

// A while as `std/later` takes it: whole minutes where it is, else seconds.
function lasting(span) {
  return span % 60000 === 0 ? span / 60000 + "m" : Math.ceil(span / 1000) + "s";
}

function next(view) {
  // Turned on: nothing to do until it listens (`first`).
  if (!view.heard) return { end: "on", said: {} };
  var s = new Steps(view);
  // What it kept is set last: once it is, the look is over. Asked before anything else, since what it heeds is
  // read from what it keeps.
  if (s.done.kept && s.done.kept.status === "ended") return { end: "on", said: or((s.done.kept.output || {}).looked, {}) };
  var set = settings(view);
  if (!heeds(view, set)) return { end: "on", said: {} };
  try {
    return { end: "on", said: look(s, view, set) };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}

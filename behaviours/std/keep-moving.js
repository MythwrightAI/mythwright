// The grant bounds each effect. The rows decide which visits and names
// matter, how long to wait, and which agent owes the next step.
var meta = {
  name: "std/keep-moving", version: "4",
  description: "Asks agents about unattended work and returns or reports what still waits.",
  one_at_a_time: true,
  hears: [{ name: "due", on: "later.over", scope: "own" }],
  does: ["activity.read", "activity.append", "turn.queue", "board.return", "inbox.tell"],
  holds: ["run:std/later", "emit:later.over", "board:read", "inbox:write"],
  ends: ["on"],
  cases: []
};

function step(key, action, args, optional) {
  return { key: key, do: action, with: args, must: !optional };
}

function timer(minutes, round) {
  return step("timer", "start", { blueprint: "std/later", as: "round-" + round,
    with: { after: minutes + "m", about: "keep-moving", says: { round: round } } });
}

function observe(old, data) {
  var names = Object.assign({}, old.names), activity = Object.assign({}, old.activity);
  var answered = {}, replies = {}, comments = {};
  function named(e, slot) {
    var key = slot + "/" + e.place + "/" + e.at;
    // The channel message can precede the dispatch event for the same name.
    if (names[key] && names[key].since <= e.ts) return;
    names[key] = { id: e.place + " " + e.at, agent: "agent:" + slot, turn: e.turn,
      at: e.at, status: "mention", project: e.project || "", since: e.ts, moves: 0 };
  }
  data.events.forEach(function (e) {
    if (e.topic === "agent.named" && e.place && e.slot) named(e, e.slot);
    if (e.topic === "channel.message") {
      (e.mentions || []).forEach(function (name) {
        if (e.author !== "agent:" + name && data.slots.some(function (s) {
          return s.name === name && s.outside;
        })) named(e, name);
      });
      if (e.reply) replies[e.author + "/" + e.reply] = true;
    }
    if (e.topic === "record.commented") comments[e.author + "/" + e.record] = e.ts;
    if (e.topic === "agent.turn.finished" && e.ok) answered[e.turn] = true;
    if (e.topic === "agent.turn.started") {
      var parts = (e.thread || "").split(":");
      if (parts[1] && parts[0] !== "reminder") {
        var visit = e.slot + "/" + parts[1];
        activity[visit] = Math.max(activity[visit] || 0, e.ts);
      }
    }
  });
  Object.keys(names).forEach(function (k) {
    var n = names[k];
    if (answered[n.turn] || replies[n.agent + "/" + n.at] ||
        comments[n.agent + "/" + n.at.split("#")[0]] >= n.since) delete names[k];
  });
  return { names: names, activity: activity };
}

function choose(rule, item, slots, previous) {
  var named = rule.ask === "assignee" || rule.ask === "named" ? item.agent : rule.ask;
  var eligible = slots.filter(function (s) {
    if (!named) return false;
    if (named.indexOf("agent:") === 0) return named === "agent:" + s.name;
    return s.project === item.project && s.role === named &&
      (item.status !== "ready" || !item.agent || item.agent === "agent:" + s.name);
  });
  // A busy round pauses an existing conversation, including a completed escalation.
  return eligible.filter(function (s) {
    return previous[JSON.stringify([rule.title, item.id, item.moves, "agent:" + s.name])];
  })[0] || eligible.filter(function (s) { return !s.busy; })[0];
}

function plan(data, old) {
  // Existing factories have enabled rules, but have never opted into paid turns.
  var switches = data.rules.filter(function (r) { return r.find === "watcher"; });
  if (switches.length !== 1 || switches[0].on !== true) {
    return { jobs: [], interval: 15, state: {
      pending: [], names: {}, activity: {}, open: {}, cursor: data.cursor
    } };
  }
  var seen = observe(old, data), open = {}, jobs = [], activity = {};
  var items = data.cards.concat(Object.keys(seen.names).map(function (k) { return seen.names[k]; }));
  var interval = 0;
  // The switch's own `asks` is the most it asks in a day (UTC), over every rule. With none, there is no limit.
  var most = switches[0].asks, day = Math.floor(data.now / 86400000), planned = 0, reached = false;
  var spent = { day: day, count: old.spent && old.spent.day === day ? old.spent.count : 0 };
  data.rules.forEach(function (r, at) {
    if (!r.on || r.find === "watcher") return;
    // An agent is asked only by those who open every project it opens.
    var slots = data.slots.filter(function (s) { return (s.not_for || []).indexOf(at) < 0; });
    var every = Math.max(1, Math.floor(r.every || 15));
    interval = interval ? Math.min(interval, every) : every;
    items.forEach(function (item) {
      if (r.find !== item.status) return;
      var slot = choose(r, item, slots, old.open || {});
      if (!slot) return;
      var who = "agent:" + slot.name;
      var key = JSON.stringify([r.title, item.id, item.moves, who]);
      var visit = slot.name + "/" + item.id;
      var progress = seen.activity[visit] || 0;
      if (progress) activity[visit] = progress;
      var prior = (old.open || {})[key];
      var since = Math.max(item.since, progress);
      var episode = open[key] = prior && prior.since >= since ? prior : { since: since, count: 0 };
      if (slot.busy || episode.ended || data.now - since < (r.minutes == null ? 60 : r.minutes) * 60000 ||
          (episode.last != null && data.now - episode.last < every * 60000)) return;
      var ask = episode.count < (r.asks == null ? 2 : r.asks);
      if (ask && most != null && spent.count + planned >= most) { reached = true; return; }
      if (ask) planned++;
      var action = ask ? "asked" : item.status === "doing" ? "returned" : "told";
      var to = ask ? who : (!r.tell || r.tell === "owner" ? data.owners[item.project] || data.owner : r.tell);
      var once = "reminder " + key + "/" + since + "/" + episode.count;
      var prompt = data.prompt.replace(/{where}/g, item.id).replace(/{project}/g, item.project || "the factory")
        .replace(/{work}/g, r.work || r.title);
      var effect;
      if (action === "returned") {
        effect = ["board.return", { id: item.id, moves: item.moves, agent: (item.agent || "").replace(/^agent:/, "") }];
      } else if (ask && !slot.outside) {
        effect = ["turn.queue", { agent: slot.name, thread: item.id, prompt: prompt }];
      } else {
        effect = ["inbox.tell", { to: [to], why: "reminder", about: item.id, once: once,
          says: ask ? prompt : who + " has not acted on " + item.id + " after " + episode.count + " asks." }];
      }
      var next = { since: since, count: episode.count + (ask ? 1 : 0), last: data.now, ended: !ask };
      var fields = {
        title: r.title, agent: who, project: item.project, place: item.id, since: since, at: data.now,
        action: action, recipient: action === "returned" ? "" : to, attempt: next.count,
        moved: action === "returned" ? data.now : 0
      };
      if (action !== "returned") next.lastRow = fields;
      jobs.push({ key: key, effect: effect, next: next, fields: fields, once: once,
        outsideDoing: ask && slot.outside && item.status === "doing" });
    });
  });
  // Record the first observation of progress, even after the owner was told.
  var pending = (old.pending || []).slice();
  Object.keys(old.open || {}).forEach(function (key) {
    var prior = old.open[key], row = prior.lastRow;
    if (!row || open[key] === prior) return;
    var rule = data.rules.filter(function (r) { return r.on && r.title === row.title; })[0];
    if (!rule) return;
    var same = items.some(function (item) {
      return item.id === row.place && item.status === rule.find && item.moves === JSON.parse(key)[2];
    });
    if (same && !open[key]) return;
    pending.push(Object.assign({}, row, { action: "moved", recipient: "", moved: data.now }));
  });
  var notice = reached && { key: "limit", once: "watcher limit " + day,
    says: "Keep-moving has asked " + (spent.count + planned) + " times today, and " + most + " is its limit for a day. " +
      "What still waits is asked about from midnight UTC." };
  return { jobs: jobs, interval: interval || 15, notice: notice, state: {
    pending: pending, names: seen.names, activity: activity, open: open, cursor: data.cursor, spent: spent
  } };
}

function next(view) {
  var old = view.kept || {}, done = {};
  (view.done || []).forEach(function (d) { done[d.key] = d; });
  if (done.saved && done.saved.status === "ended") return { end: "on" };
  var round = view.by === "due" ? view.heard.data.says.round : 0;
  if (view.by === "due" && round !== old.armed) return { end: "on" };
  var steps = [step("read", "activity.read", { after: old.cursor || {} }, true)];
  if (!done.read || done.read.status === "in hand") return { do: steps };
  if (done.read.status !== "ended") {
    steps.push(timer(15, round + 1));
    if (done.timer && done.timer.status === "ended") steps.push(step("saved", "set", { armed: round + 1 }));
    return { do: steps };
  }
  var result = plan(done.read.output, old);
  result.state.armed = round + 1;
  steps.push(timer(result.interval, round + 1));
  // Leave excess work open for the next round. A failed action cannot
  // consume an attempt or prevent the next timer from being started.
  var waiting = !done.timer || done.timer.status !== "ended";
  result.jobs.slice(0, 100).forEach(function (job, i) {
    var key = "act-" + i;
    steps.push(step(key, job.effect[0], job.effect[1], true));
    var act = done[key];
    if (!act || act.status === "in hand") { waiting = true; return; }
    if (act.status !== "ended" || (act.output && act.output.status && act.output.status !== "ready")) return;
    if (act.output && act.output.passed && act.output.passed.length) {
      // An outside assignee can hold board access without an inbox. Record
      // each skipped ask so the pool can reclaim the card after the limit.
      if (!job.outsideDoing) return;
      job.fields.action = "undelivered";
    }
    if (job.fields.action === "asked" && done.read.output.owner) {
      var wake = "wake-" + i;
      steps.push(step(wake, "inbox.tell", {
        to: [done.read.output.owner], why: "wake", about: job.fields.place,
        once: "wake " + job.once + "/" + job.fields.at,
        says: "Keep-moving asked " + job.fields.agent + " about " + job.fields.place + "."
      }, true));
      if (!done[wake] || done[wake].status === "in hand") waiting = true;
    }
    steps.push(step("log-" + i, "activity.append", { fields: job.fields }));
    if (!done["log-" + i] || done["log-" + i].status !== "ended") waiting = true;
    result.state.open[job.key] = job.next;
    if (job.fields.action === "asked") result.state.spent.count++;
  });
  // What the owner is told of the watcher itself, each once.
  var owner = done.read.output.owner, told = Object.assign({}, old.told);
  (done.read.output.notices || []).concat(result.notice || []).forEach(function (notice) {
    if (!owner || told[notice.key] === notice.once) return;
    var key = "notice-" + notice.key;
    steps.push(step(key, "inbox.tell",
      { to: [owner], why: "watcher", once: notice.once, says: notice.says }, true));
    if (!done[key] || done[key].status === "in hand") waiting = true;
    else if (done[key].status === "ended") told[notice.key] = notice.once;
  });
  result.state.told = told;
  result.state.pending.splice(0, 40).forEach(function (fields, i) {
    var key = "progress-" + i;
    steps.push(step(key, "activity.append", { fields: fields }));
    if (!done[key] || done[key].status !== "ended") waiting = true;
  });
  if (!waiting) steps.push(step("saved", "set", result.state));
  return { do: steps };
}

// Fixtures state the expected actions independently of the planner.
function examples() {
  var read = step("read", "activity.read", { after: {} }, true);
  var cases = [
    { name: "only read the watcher's own inputs", view: { done: [] }, answer: { do: [read] } },
    { name: "a refused read cannot be followed by a write", view: {
      done: [{ key: "read", do: "activity.read", status: "failed", why: "outside the grant" }]
    }, answer: { do: [read, timer(15, 1)] } },
    { name: "a superseded timer cannot ask again", view: {
      by: "due", heard: { topic: "later.over", data: { says: { round: 2 } } }, kept: { armed: 3 }, done: []
    }, answer: { end: "on" } }
  ];
  ["doing", "review", "mention", "ready"].forEach(function (kind) {
    var role = kind === "review" ? "reviewer" : "worker";
    var ask = kind === "doing" ? "assignee" : kind === "mention" ? "named" : role;
    var card = { id: "shop-1", status: kind, project: "shop", agent: "agent:ann", moves: 1, since: 0 };
    var id = kind === "mention" ? "channel:shop m1" : card.id;
    var key = JSON.stringify([kind, id, kind === "mention" ? 0 : 1, "agent:ann"]);
    var events = [{ topic: "agent.named", slot: "ann", place: "channel:shop", at: "m1", project: "shop", ts: 0 }];
    ["first ask", "second ask", "return or tell", "already handled", "busy", "off", "too soon", "no opt-in", "watcher off"].forEach(function (what, i) {
      var prior = {}, answer = [read, timer(15, 1)];
      if (i === 1 || i === 2 || i === 3 || i === 6) prior[key] = {
        since: 0, count: i === 1 || i === 6 ? 1 : 2, last: i === 1 || i === 6 ? 3600000 : 4500000, ended: i === 3
      };
      var data = {
        now: i === 6 ? 4499999 : 3600000 + i * 900000, prompt: "{where}", owner: "user:a", owners: {}, cursor: {},
        slots: [{ name: "ann", role: role, project: "shop", busy: i === 4 }],
        cards: kind === "mention" ? [] : [card], events: kind === "mention" ? events : [],
        rules: [{ find: "watcher", on: true }, { title: kind, find: kind, ask: ask, on: i !== 5 }]
      };
      if (i === 7) data.rules.shift();
      if (i === 8) data.rules[0].on = false;
      if (i < 2) answer.push(step("act-0", "turn.queue", { agent: "ann", thread: id, prompt: id }, true));
      else if (i === 2 && kind === "doing") {
        answer.push(step("act-0", "board.return", { id: id, moves: 1, agent: "ann" }, true));
      } else if (i === 2) {
        answer.push(step("act-0", "inbox.tell", { to: ["user:a"], why: "reminder", about: id,
          once: "reminder " + key + "/0/2", says: "agent:ann has not acted on " + id + " after 2 asks." }, true));
      }
      cases.push({ name: kind + " " + what,
        view: { kept: { open: prior }, done: [{ key: "read", do: "activity.read", status: "ended", output: data }] },
        answer: { do: answer } });
    });
  });
  // Two cards wait on two agents: what the switch's `asks` leaves, whom a rule may not ask, and what is said once.
  function two(name, kept, switched, more, acts) {
    var cards = ["ann", "bob"].map(function (who, i) {
      return { id: "shop-" + (i + 1), status: "doing", project: "shop", agent: "agent:" + who, moves: 1, since: 0 };
    });
    var output = Object.assign({ now: 3600000, prompt: "{where}", owner: "user:a", owners: {}, cursor: {}, events: [],
      slots: [{ name: "ann", project: "shop" }, { name: "bob", project: "shop" }], cards: cards,
      rules: [Object.assign({ find: "watcher", on: true }, switched), { title: "doing", find: "doing", ask: "assignee",
        on: true }] }, more);
    cases.push({ name: name,
      view: { kept: kept, done: [{ key: "read", do: "activity.read", status: "ended", output: output }] },
      answer: { do: [read, timer(15, 1)].concat(acts) } });
  }
  function asks(i, who, id) {
    return step("act-" + i, "turn.queue", { agent: who, thread: id, prompt: id }, true);
  }
  function limit(count, most) {
    return step("notice-limit", "inbox.tell", { to: ["user:a"], why: "watcher", once: "watcher limit 0",
      says: "Keep-moving has asked " + count + " times today, and " + most + " is its limit for a day. What still " +
        "waits is asked about from midnight UTC." }, true);
  }
  var ann = asks(0, "ann", "shop-1");
  two("a millisecond before the limit nobody is asked", {}, {}, { now: 3599999 }, []);
  two("no limit for a day asks both", {}, {}, {}, [ann, asks(1, "bob", "shop-2")]);
  two("a limit for a day leaves the second", {}, { asks: 1 }, {}, [ann, limit(1, 1)]);
  two("a limit reached today asks nobody", { spent: { day: 0, count: 3 } }, { asks: 3 }, {}, [limit(3, 3)]);
  two("a limit reached on another day is over", { spent: { day: 9, count: 3 } }, { asks: 3 }, {},
    [ann, asks(1, "bob", "shop-2")]);
  two("a limit is said once", { spent: { day: 0, count: 3 }, told: { limit: "watcher limit 0" } }, { asks: 3 }, {}, []);
  two("an agent its rule's writer may not ask is passed over", {}, {}, { slots: [
    { name: "ann", project: "shop", not_for: [0, 1] }, { name: "bob", project: "shop", not_for: [] }
  ] }, [asks(0, "bob", "shop-2")]);
  var notices = [{ key: "guarded", once: "watcher guarded 1", says: "It is off." }];
  two("the owner is told why it is off", {}, { on: false }, { notices: notices }, [step("notice-guarded",
    "inbox.tell", { to: ["user:a"], why: "watcher", once: "watcher guarded 1", says: "It is off." }, true)]);
  two("the owner is told once why it is off", { told: { guarded: "watcher guarded 1" } }, { on: false },
    { notices: notices }, []);
  var named = { topic: "agent.named", slot: "ann", place: "channel:shop", at: "m1", ts: 0, turn: "t1" };
  var answered = { topic: "agent.turn.finished", turn: "t1", ok: true };
  cases.push({ name: "an answered mention is cleared before asking", view: { done: [
    { key: "read", do: "activity.read", status: "ended", output: { now: 3600000, cards: [],
      events: [named, answered], slots: [{ name: "ann" }], rules: [{ find: "watcher", on: true },
        { find: "mention", ask: "named", on: true }] } }
  ] }, answer: { do: [read, timer(15, 1)] } });
  return cases;
}
Object.defineProperty(meta, "cases", { enumerable: true, get: examples });

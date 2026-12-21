// What a test's text says, played as a blueprint (`texted.rs`): its steps
// decided one after another under their names, each with what it was
// written to be done with, its holes filled from what the run has done.

function truthy(v) {
  if (v === null || v === undefined || v === false || v === 0 || v === "") return false;
  if (Array.isArray(v)) return v.length > 0;
  if (typeof v === "object") return Object.keys(v).length > 0;
  return true;
}

function display(v) {
  if (v === null || v === undefined) return "";
  if (typeof v === "string") return v;
  return JSON.stringify(v);
}

function same(a, b) {
  return JSON.stringify(a === undefined ? null : a) === JSON.stringify(b === undefined ? null : b);
}

var CALLED = {
  len: function (a) { return a === null || a === undefined ? 0 : (typeof a === "object" && !Array.isArray(a) ? Object.keys(a).length : a.length); },
  trim: function (a) { return display(a).trim(); },
  lower: function (a) { return display(a).toLowerCase(); },
  upper: function (a) { return display(a).toUpperCase(); },
  contains: function (a, b) { return Array.isArray(a) ? a.some(function (one) { return same(one, b); }) : display(a).indexOf(display(b)) >= 0; },
  matches: function (a, p) { return new RegExp(p).test(display(a)); },
  int: function (a) { var n = parseInt(display(a), 10); if (isNaN(n)) throw new Error("`" + display(a) + "` is not a whole number"); return n; },
  string: function (a) { return display(a); },
  join: function (a, s) { return (a || []).map(display).join(s === undefined ? "," : s); },
  keys: function (a) { return Object.keys(a || {}); },
};

function Reading(text, scope) { this.s = text; this.i = 0; this.scope = scope; }
Reading.prototype.ws = function () { while (this.i < this.s.length && /\s/.test(this.s[this.i])) this.i++; };
Reading.prototype.eat = function (w) { this.ws(); if (this.s.substr(this.i, w.length) === w) { this.i += w.length; return true; } return false; };
Reading.prototype.peek = function (w) { this.ws(); return this.s.substr(this.i, w.length) === w; };
Reading.prototype.ternary = function () {
  var c = this.or();
  if (this.peek("??")) return c;
  if (this.eat("?")) { var a = this.ternary(); if (!this.eat(":")) throw new Error("a `?` with no `:`"); var b = this.ternary(); return truthy(c) ? a : b; }
  return c;
};
Reading.prototype.or = function () { var a = this.and(); while (this.eat("||")) { var b = this.and(); a = truthy(a) || truthy(b); } return a; };
Reading.prototype.and = function () { var a = this.cmp(); while (this.eat("&&")) { var b = this.cmp(); a = truthy(a) && truthy(b); } return a; };
Reading.prototype.cmp = function () {
  var a = this.coalesce();
  var ops = ["==", "!=", "<=", ">=", "<", ">"];
  for (var k = 0; k < ops.length; k++) {
    if (this.eat(ops[k])) {
      var b = this.coalesce();
      switch (ops[k]) {
        case "==": return same(a, b);
        case "!=": return !same(a, b);
        case "<=": return a <= b;
        case ">=": return a >= b;
        case "<": return a < b;
        case ">": return a > b;
      }
    }
  }
  this.ws();
  if (this.s.substr(this.i, 2) === "in" && !/[A-Za-z0-9_]/.test(this.s[this.i + 2] || "")) {
    this.i += 2; var list = this.coalesce();
    if (Array.isArray(list)) return list.some(function (one) { return same(one, a); });
    if (typeof list === "string") return list.indexOf(display(a)) >= 0;
    return list !== null && typeof list === "object" && Object.prototype.hasOwnProperty.call(list, a);
  }
  return a;
};
Reading.prototype.coalesce = function () { var a = this.sum(); while (this.eat("??")) { var b = this.sum(); a = a === null || a === undefined ? b : a; } return a; };
Reading.prototype.sum = function () {
  var a = this.unary();
  for (;;) {
    if (this.peek("+")) { this.i++; var b = this.unary(); a = (typeof a === "string" || typeof b === "string") ? display(a) + display(b) : (Array.isArray(a) ? a.concat(b) : a + b); }
    else if (this.peek("-") && !this.peek("->")) { this.i++; a = a - this.unary(); }
    else if (this.peek("*")) { this.i++; a = a * this.unary(); }
    else if (this.peek("/")) { this.i++; a = a / this.unary(); }
    else return a;
  }
};
Reading.prototype.unary = function () {
  if (this.peek("!") && !this.peek("!=")) { this.i++; return !truthy(this.unary()); }
  if (this.peek("-")) { this.i++; return -this.unary(); }
  return this.path();
};
Reading.prototype.path = function () {
  var v = this.primary();
  for (;;) {
    if (this.s[this.i] === ".") { this.i++; var n = this.name(); v = v === null || v === undefined ? null : v[n]; }
    else if (this.s[this.i] === "[") { this.i++; var k = this.ternary(); if (!this.eat("]")) throw new Error("a `[` never closed"); if (typeof k === "number" && k < 0 && Array.isArray(v)) k = v.length + k; v = v === null || v === undefined ? null : v[k]; }
    else return v === undefined ? null : v;
  }
};
Reading.prototype.name = function () {
  var m = /^[A-Za-z_][A-Za-z0-9_-]*/.exec(this.s.slice(this.i));
  if (!m) throw new Error("a name is to be at `" + this.s.slice(this.i) + "`");
  var n = m[0].replace(/-+$/, "");
  this.i += n.length;
  return n;
};
Reading.prototype.primary = function () {
  this.ws();
  var c = this.s[this.i];
  if (c === "(") { this.i++; var v = this.ternary(); if (!this.eat(")")) throw new Error("a `(` never closed"); return v; }
  if (c === "[") { this.i++; var list = []; if (!this.eat("]")) { do { list.push(this.ternary()); } while (this.eat(",")); if (!this.eat("]")) throw new Error("a `[` never closed"); } return list; }
  if (c === "'" || c === '"') {
    var out = ""; this.i++;
    while (this.i < this.s.length && this.s[this.i] !== c) { if (this.s[this.i] === "\\") this.i++; out += this.s[this.i]; this.i++; }
    this.i++; return out;
  }
  var num = /^[0-9]+(\.[0-9]+)?/.exec(this.s.slice(this.i));
  if (num) { this.i += num[0].length; return Number(num[0]); }
  var n = this.name();
  if (n === "true") return true;
  if (n === "false") return false;
  if (n === "null") return null;
  if (this.eat("(")) {
    var args = [];
    if (!this.eat(")")) { do { args.push(this.ternary()); } while (this.eat(",")); if (!this.eat(")")) throw new Error("a call never closed"); }
    if (!CALLED[n]) throw new Error("`" + n + "()` is no function a blueprint of the suite's own reads");
    return CALLED[n].apply(null, args);
  }
  var v = this.scope[n];
  return v === undefined ? null : v;
};

function evaluate(text, scope) {
  var reading = new Reading(text, scope);
  var v = reading.ternary();
  reading.ws();
  if (reading.i < text.length) throw new Error("`" + text + "` is not read past `" + text.slice(reading.i) + "`");
  return v;
}

function closing(text, open) {
  var depth = 0;
  for (var i = open; i < text.length; i++) {
    var c = text[i];
    if (c === "{") depth++;
    else if (c === "}") { depth--; if (depth === 0) return i; }
    else if (c === "'" || c === '"') { i++; while (i < text.length && text[i] !== c) { if (text[i] === "\\") i++; i++; } }
  }
  return -1;
}

function filled(text, scope) {
  if (text.indexOf("${") < 0) return text;
  var pieces = [], literal = "", i = 0;
  while (i < text.length) {
    if (text.substr(i, 3) === "$${") { literal += "${"; i += 3; }
    else if (text.substr(i, 2) === "${") {
      var close = closing(text, i + 1);
      if (close < 0) throw new Error("`" + text + "`: a `${` is never closed");
      if (literal) { pieces.push(literal); literal = ""; }
      pieces.push({ hole: evaluate(text.slice(i + 2, close), scope) });
      i = close + 1;
    } else { literal += text[i]; i++; }
  }
  if (literal) pieces.push(literal);
  if (pieces.length === 1 && typeof pieces[0] === "object") return pieces[0].hole;
  return pieces.map(function (p) { return typeof p === "string" ? p : display(p.hole); }).join("");
}

function render(value, scope) {
  if (typeof value === "string") return filled(value, scope);
  if (Array.isArray(value)) return value.map(function (one) { return render(one, scope); });
  if (value !== null && typeof value === "object") {
    var out = {};
    Object.keys(value).forEach(function (key) { out[key] = render(value[key], scope); });
    return out;
  }
  return value;
}

function condition(text, scope) {
  if (typeof text !== "string") return truthy(text);
  var t = text.trim();
  if (t.indexOf("${") === 0 && closing(t, 1) === t.length - 1) t = t.slice(2, -1);
  return truthy(evaluate(t, scope));
}

function next(view) {
  var flow = PLAN;
  if (view.by) {
    flow = null;
    PLAN.on.forEach(function (one) { if (one[0] === view.by) flow = one[1]; });
    if (!flow) return { end: "ok", said: {} };
  }
  var state = {};
  Object.keys(PLAN.state).forEach(function (key) { state[key] = PLAN.state[key]; });
  Object.keys(view.kept || {}).forEach(function (key) { state[key] = view.kept[key]; });
  var scope = { params: view.about, state: state, steps: {}, event: view.heard, instance: view.instance, run: {}, profile: view.profile || null, environment: view.environment || null };
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  if (view.by && flow.when !== null && flow.when !== undefined && (view.done || []).length === 0 && !condition(flow.when, scope)) {
    return { end: "ok", said: {} };
  }
  var steps = flow.steps || [];
  for (var k = 0; k < steps.length; k++) {
    var key = steps[k][0], step = steps[k][1];
    var d = done[key];
    if (d) {
      if (d.status === "in hand") return { do: [] };
      var ok = d.status === "ended";
      scope.steps[key] = { out: d.output, status: ok ? "ok" : "failed", ok: ok, failed: !ok, skipped: false, error: d.why || null, reason: d.why || null };
      scope.self = scope.steps[key];
      continue;
    }
    if (step.when !== undefined && step.when !== null && !condition(step.when, scope)) {
      scope.steps[key] = { out: null, status: "skipped", ok: false, failed: false, skipped: true, error: null };
      continue;
    }
    if (step.do === "noop") {
      scope.steps[key] = { out: {}, status: "ok", ok: true, failed: false, skipped: false, error: null };
      continue;
    }
    var decision = { key: key, must: step.allow_failure !== true };
    if (step.do && step.for_each !== undefined) {
      // A step over a list is one decision, done for each of what it lists.
      var listed = render(step.for_each, scope);
      if (typeof listed === "number") { var n = listed; listed = []; for (var i = 1; i <= n; i++) listed.push(i); }
      decision.do = step.do;
      decision.with = {};
      decision.each = (listed || []).map(function (item, index) {
        scope.item = item; scope.index = index;
        var one = render(step.with || {}, scope);
        delete scope.item; delete scope.index;
        return one;
      });
    } else if (step.do) {
      decision.do = step.do;
      decision.with = render(step.with || {}, scope);
    } else {
      decision.do = step.call ? "call" : "start";
      decision.with = { blueprint: render(step.call || step.spawn, scope), with: render(step.with || {}, scope) };
      if (step.as !== undefined) decision.with.as = render(step.as, scope);
      if (step.environment !== undefined) decision.with.environment = render(step.environment, scope);
    }
    if (step.timeout !== undefined) decision.timeout = render(step.timeout, scope);
    if (step.retry !== undefined) decision.retry = step.retry;
    if (step.env !== undefined) decision.env = render(step.env, scope);
    if (step.device !== undefined) decision.device = render(step.device, scope);
    if (step.labels !== undefined) decision.labels = render(step.labels, scope);
    return { do: [decision] };
  }
  return { end: "ok", said: view.by ? {} : render(PLAN.outputs, scope) };
}

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { blank, exampleOf, fieldsOf, lineOf, scriptOf, slugOf, startedFrom, topicOf } from './insights.ts';

const BUILDS = `# A row for each build.
name = "Build times"
fills = "build-times"

[source]
kind = "event"
topic = "build.ran"

[sync]
when = "each"
history = true

[shape]
blueprint = "insights-shaping"
with = { shapes = "build" }

[[fields]]
from = "title"
to = "title"
kind = "text"

[[fields]]
from = "seconds"
to = "seconds"
kind = "number"

[[fields]]
from = "seconds"
to = "took"
kind = "text"
change = "duration"

[[fields]]
from = "card"
to = "card"
kind = "record"
of = "board"

[[fields]]
from = "result"
to = "result"
kind = "choice"
of = ["passed", "failed"]
`;

test('a starting point is its contract with its shaping left out, called what the reader calls it', () => {
  const started = startedFrom(BUILDS, 'Our builds', ['board']);
  assert.ok(!started.includes('[shape]') && !started.includes('insights-shaping') && !started.includes('shapes = '));
  assert.match(started, /^name = "Our builds"$/m);
  assert.match(started, /^fills = "our-builds"$/m);
  assert.ok(started.includes('[sync]') && started.includes('[[fields]]'), started);
  assert.equal(topicOf(started), 'build.ran');
  // A build's card names a card of the board: where the project has none, it is left out, and nothing else is.
  assert.deepEqual(fieldsOf(started).map((one) => one.from), ['title', 'seconds', 'card', 'result']);
  assert.deepEqual(fieldsOf(startedFrom(BUILDS, 'Our builds', [])).map((one) => one.from), ['title', 'seconds', 'result']);
});

test('a blank starting point keeps a row for each time its script says so, its title what it says', () => {
  const made = blank('Test runs');
  assert.equal(topicOf(made), 'test-runs.happened');
  assert.match(made, /^fills = "test-runs"$/m);
  assert.deepEqual(fieldsOf(made), [{ from: 'title', kind: 'text', of: [] }]);
  assert.equal(slugOf('  Déploiements à Prod! '), 'deploiements-a-prod');
});

test('what a script says is a few of the fields it reads, each once, with a value of its kind, its title first', () => {
  const fields = fieldsOf(BUILDS);
  assert.deepEqual(fields.map((one) => one.from), ['title', 'seconds', 'card', 'result']);
  assert.deepEqual(exampleOf(fields, '2026-12-03'), { title: 'what happened', seconds: 42, result: 'passed' });
});

test('the line a script runs says its key, the topic, what it says and what it is', () => {
  const line = lineOf('mw', 'MW_TOKEN', 'key_abc', 'build.ran', { title: "it's built", seconds: 42 }, scriptOf('build.ran'));
  assert.equal(line, `MW_TOKEN=key_abc mw emit build.ran --data '{"title":"it'\\''s built","seconds":42}' --from build.sh`);
});

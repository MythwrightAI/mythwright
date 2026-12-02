import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Layout } from './graphlayout.ts';

/** Two rings of eight, each thing linked to the next, a thing linked to nothing, and a link between the rings. */
function rings(): { ids: string[]; links: [string, string][] } {
  const ids: string[] = [];
  const links: [string, string][] = [];
  for (const ring of ['a', 'b']) {
    for (let i = 0; i < 8; i++) {
      ids.push(`${ring}${i}`);
      links.push([`${ring}${i}`, `${ring}${(i + 1) % 8}`]);
    }
  }
  ids.push('alone');
  links.push(['a0', 'b0'], ['a0', 'nowhere'], ['b3', 'b3']);
  return { ids, links };
}

const distance = (layout: Layout, a: string, b: string) => {
  const p = layout.at(layout.index.get(a)!);
  const q = layout.at(layout.index.get(b)!);
  return Math.hypot(...p.map((value, d) => value - q[d]!));
};

const mean = (values: number[]) => values.reduce((sum, one) => sum + one, 0) / values.length;

for (const dims of [2, 3] as const) {
  test(`the same graph is laid out the same way each time, in ${dims} dimensions, and comes to rest`, () => {
    const { ids, links } = rings();
    const one = new Layout(ids, links, dims, 7).run();
    const again = new Layout(ids, links, dims, 7).run();
    assert.deepEqual([...one.pos], [...again.pos]);
    assert.ok(one.settled, 'still once cool');
    assert.ok([...one.pos].every(Number.isFinite));
    const other = new Layout(ids, links, dims, 8).run();
    assert.notDeepEqual([...one.pos], [...other.pos], 'another seed lays it out otherwise');
  });

  test(`what is linked ends nearer than what is not, in ${dims} dimensions`, () => {
    const { ids, links } = rings();
    const laid = new Layout(ids, links, dims, 3).run();
    const linked = links.filter(([a, b]) => a !== b && ids.includes(a) && ids.includes(b)).map(([a, b]) => distance(laid, a, b));
    const apart: number[] = [];
    for (let i = 0; i < 8; i++) for (let j = 0; j < 8; j++) if (!(i === 0 && j === 0)) apart.push(distance(laid, `a${i}`, `b${j}`));
    assert.ok(mean(linked) < mean(apart) / 2, `linked ${mean(linked).toFixed(1)}, apart ${mean(apart).toFixed(1)}`);
    // Each ring holds together: its things nearer one another than to the other ring's.
    const within = [1, 2, 3].map((i) => distance(laid, 'a0', `a${i}`));
    assert.ok(mean(within) < mean(apart));
    // Nothing is laid on top of another.
    for (let i = 0; i < ids.length; i++) for (let j = i + 1; j < ids.length; j++) assert.ok(distance(laid, ids[i]!, ids[j]!) > 1, `${ids[i]} and ${ids[j]}`);
  });
}

test('a graph read again keeps where its things stood, and puts a new one beside what it is linked to', () => {
  const { ids, links } = rings();
  const first = new Layout(ids, links, 2, 5).run();
  const was = first.where();
  const more = new Layout([...ids, 'new'], [...links, ['new', 'a4']], 2, 5, was);
  assert.ok(more.alpha < 1, 'warm, not hot: what stood moves little');
  assert.deepEqual(more.at(more.index.get('a4')!), was.get('a4'));
  assert.ok(distance(more, 'new', 'a4') < 40, 'new things start beside what they are linked to');
  more.run();
  const moved = ids.map((id) => Math.hypot(...more.at(more.index.get(id)!).map((v, d) => v - was.get(id)![d]!)));
  assert.ok(mean(moved) < 15, `what stood moved ${mean(moved).toFixed(1)} on the whole`);
});

test('a thousand things are laid out in good time', () => {
  const ids = Array.from({ length: 1000 }, (_, i) => `n${i}`);
  const links: [string, string][] = ids.slice(1).map((id, i) => [id, `n${Math.floor(i / 3)}`]);
  const began = performance.now();
  const laid = new Layout(ids, links, 3, 1).run();
  assert.ok(laid.settled);
  // Generous: a check on a busy machine is not a measurement; a layout one by one would take tens of seconds.
  assert.ok(performance.now() - began < 15_000, `${Math.round(performance.now() - began)} ms`);
});

test('nothing, one thing alone, and things at one place are laid out without failing', () => {
  assert.equal(new Layout([], [], 2).run().pos.length, 0);
  const one = new Layout(['x'], [], 3).run();
  assert.ok(one.at(0).every(Number.isFinite));
  const was = new Map([['p', [0, 0]], ['q', [0, 0]], ['r', [0, 0]]]);
  const piled = new Layout(['p', 'q', 'r'], [], 2, 1, was).run();
  assert.ok(distance(piled, 'p', 'q') > 1 && distance(piled, 'q', 'r') > 1, 'pushed apart');
});

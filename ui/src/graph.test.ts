import assert from 'node:assert/strict';
import { test } from 'node:test';
import { besideOf, drawnOf, holds, KINDS, namedAlways, pagedOf, radiusOf, summaryOf, toward, touched, viaSaid } from './graph.ts';
import type { GraphNode, Read, TableDrawn } from './graph.ts';

const node = (id: string, kind: GraphNode['kind'], title: string, more: Partial<GraphNode> = {}): GraphNode => ({ id, kind, title, project: 'shop', links_in: 9, links_out: 9, ...more });

const read: Read = {
  workspace: 'ada',
  nodes: [
    node('@-topics-1', 'topic', 'Workshop', { project: null }),
    node('@-topics-2', 'topic', 'Tools'),
    node('shop-docs:glazes', 'document', 'Glazes', { table: 'docs', path: 'docs/glazes.md' }),
    node('shop-1', 'card', 'Sell mugs', { table: 'board' }),
    node('shop-2', 'card', 'Glaze them', { table: 'board' }),
    node('shop-parts-1', 'record', 'Stoneware clay', { table: 'parts' }),
  ],
  edges: [
    { from: '@-topics-1', to: '@-topics-2', via: 'link' },
    { from: 'shop-docs:glazes', to: '@-topics-2', via: 'link' },
    { from: 'shop-2', to: 'shop-1', via: 'part_of' },
    { from: 'shop-2', to: 'shop-1', via: 'fixes' },
    { from: 'shop-parts-1', to: 'shop-2', via: 'card' },
  ],
};

test('what is drawn is the kinds shown whose titles hold what was sought, each counted among the links drawn', () => {
  const all = drawnOf(read, KINDS, '');
  assert.equal(all.nodes.length, 6);
  const counts = all.nodes.map((one) => [one.id, one.links_in, one.links_out]);
  assert.deepEqual(counts, [
    ['@-topics-1', 0, 1],
    ['@-topics-2', 2, 0],
    ['shop-docs:glazes', 0, 1],
    ['shop-1', 1, 0],
    ['shop-2', 1, 1],
    ['shop-parts-1', 0, 1],
  ], 'two fields naming the same card are one thing beside it');
  assert.deepEqual([...besideOf(all, all.index.get('shop-2')!)].sort(), [3, 5]);
  assert.deepEqual([...all.ends], [0, 1, 2, 1, 4, 3, 4, 3, 5, 4], 'each edge by the places of its ends');

  const written = drawnOf(read, ['topic', 'document'], '');
  assert.deepEqual(written.nodes.map((one) => one.id), ['@-topics-1', '@-topics-2', 'shop-docs:glazes']);
  assert.equal(written.edges.length, 2);
  const sought = drawnOf(read, KINDS, ' GLAZ');
  assert.deepEqual(sought.nodes.map((one) => one.id), ['shop-docs:glazes', 'shop-2']);
  assert.deepEqual(sought.nodes.map((one) => one.links_in + one.links_out), [0, 0], 'what links to what is not drawn is not counted');
  assert.equal(drawnOf(null, KINDS, '').nodes.length, 0);
  assert.ok(holds({ id: 'shop-1', title: 'Sell mugs' }, 'shop-1'), 'found by its id whole');
});

test('a thing is drawn larger for more links, and only so large; the most linked are named always', () => {
  assert.ok(radiusOf({ links_in: 0, links_out: 0 }) < radiusOf({ links_in: 2, links_out: 2 }));
  assert.equal(radiusOf({ links_in: 5000, links_out: 0 }), 16);
  const hub = drawnOf({ ...read, edges: ['@-topics-1', 'shop-docs:glazes', 'shop-1', 'shop-parts-1'].map((from) => ({ from, to: '@-topics-2', via: 'link' })) }, KINDS, '');
  assert.deepEqual([...namedAlways(hub, 5)], [1], 'with three links or more');
});

test('an arrow goes to the thing beside it nearest that way, and to any thing that way where none beside it is', () => {
  const drawn = drawnOf(read, KINDS, '');
  // Laid out on the screen: down is a larger y.
  const seen: Record<string, [number, number]> = {
    '@-topics-1': [0, 0],
    '@-topics-2': [100, 10],
    'shop-docs:glazes': [30, -5],
    'shop-1': [0, 100],
    'shop-2': [0, 50],
    'shop-parts-1': [-80, 60],
  };
  const at = (i: number) => seen[drawn.nodes[i]!.id]!;
  const go = (from: string, way: Parameters<typeof toward>[2]) => {
    const to = toward(drawn, drawn.index.get(from)!, way, at);
    return to === null ? null : drawn.nodes[to]!.id;
  };
  assert.equal(go('@-topics-1', 'right'), '@-topics-2', 'beside it, though another is nearer that way');
  assert.equal(go('@-topics-1', 'down'), 'shop-2', 'nothing beside it is below: the nearest thing that is');
  assert.equal(go('shop-2', 'down'), 'shop-1');
  assert.equal(go('shop-2', 'left'), 'shop-parts-1');
  assert.equal(go('shop-parts-1', 'left'), null, 'nothing is that way');
});

test('a drawer begins with a few lines of what a thing says, never its title again', () => {
  assert.equal(summaryOf('topic', { summary: 'Where we keep things.', body: 'Long.' }, 'Tools'), 'Where we keep things.');
  assert.equal(summaryOf('document', { body: '# Glazes\n\nFired hot.\n\n- cone six\n- cone ten\n- more' }, 'Glazes'), 'Fired hot. cone six cone ten');
  assert.equal(summaryOf('card', { body: '```\ncode\n```' }, 'x'), 'code');
  assert.equal(summaryOf('record', { title: 'Clay', grade: 'A fine stoneware that fires at cone six' }, 'Clay'), 'A fine stoneware that fires at cone six');
  assert.equal(summaryOf('record', { title: 'Clay' }, 'Clay'), '');
  assert.equal(summaryOf('topic', { body: 'We keep [the tools](topic:@-topics-1) **by** the `door`, ![a picture](p.png) _here_.' }, 'x'), 'We keep the tools by the door, a picture here.');
  assert.ok(summaryOf('topic', { body: 'word '.repeat(200) }, 'x').length <= 280);
});

test('a thing’s page is its page, its card on its board, its row over its table, its document as its file', () => {
  const [wiki, tools, glazes, mugs, , clay] = read.nodes;
  assert.deepEqual(pagedOf(wiki!), { tab: { kind: 'topic', id: '@-topics-1' } });
  assert.deepEqual(pagedOf(tools!), { tab: { kind: 'topic', id: '@-topics-2' } });
  assert.deepEqual(pagedOf(glazes!), { tab: { kind: 'file', project: 'shop', path: 'docs/glazes.md' } });
  assert.deepEqual(pagedOf(mugs!), { tab: { kind: 'board', project: 'shop' }, card: 'shop-1' });
  assert.deepEqual(pagedOf(clay!), { tab: { kind: 'table', project: 'shop', name: 'parts' }, row: 'shop-parts-1' });
  assert.equal(viaSaid('part_of'), 'part of');
  assert.equal(viaSaid('link'), 'links');
});

test('the graph is read again where what is said changes its shape, a thing named anew where only its title changed, and nothing else', () => {
  const shop = ['shop'];
  const tables: TableDrawn[] = [
    { project: '@', name: 'topics', title: 'title', links: ['body', 'summary', 'workspace', 'project'] },
    { project: 'shop', name: 'board', title: 'title', links: ['part_of', 'fixes'] },
    { project: 'shop', name: 'parts', title: 'name', links: ['supplier'] },
  ];
  const shaped = [
    { topic: 'record.created', data: { project: 'shop', collection: 'parts', id: 'shop-parts-2' } },
    { topic: 'record.removed', data: { project: '@', collection: 'topics', id: '@-topics-1' } },
    { topic: 'board.item.created', data: { project: 'shop', id: 'shop-3' } },
    { topic: 'record.updated', data: { project: '@', collection: 'topics', id: '@-topics-1', changed: ['body'] } },
    { topic: 'record.updated', data: { project: 'shop', collection: 'parts', id: 'shop-parts-1', changed: ['name', 'supplier'], now: { name: 'Clay' } } },
    { topic: 'board.item.updated', data: { project: 'shop', id: 'shop-2', changed: ['fixes'] } },
    { topic: 'record.updated', data: { project: 'shop', collection: 'parts', id: 'shop-parts-1', changed: ['name'] } },
    { topic: 'record.updated', data: { project: 'shop', collection: 'parts', id: 'shop-parts-1' } },
    { topic: 'collection.ensured', data: { project: 'shop' } },
    { topic: 'project.file.changed', data: { project: 'shop', path: 'docs/glazes.md' } },
    { topic: 'topic.placed', data: { record: '@-topics-1' } },
    { topic: 'project.placed', data: { project: 'mill' } },
    { topic: 'workspace.renamed', data: {} },
  ];
  for (const event of shaped) assert.equal(touched(event, shop, tables), 'shape', `${event.topic} ${JSON.stringify(event.data)}`);
  assert.deepEqual(touched({ topic: 'record.updated', data: { project: 'shop', collection: 'parts', id: 'shop-parts-1', changed: ['name'], now: { name: 'Clay' } } }, shop, tables), { titled: 'shop-parts-1', title: 'Clay' });
  assert.deepEqual(touched({ topic: 'record.updated', data: { project: '@', collection: 'topics', id: '@-topics-2', changed: ['title'], now: { title: 'Tools' } } }, shop, tables), { titled: '@-topics-2', title: 'Tools' });
  assert.deepEqual(touched({ topic: 'board.item.updated', data: { project: 'shop', id: 'shop-1', changed: ['title', 'body'], title: 'Sell more mugs' } }, shop, tables), { titled: 'shop-1', title: 'Sell more mugs' });
  const nothing = [
    { topic: 'record.updated', data: { project: 'mill', collection: 'parts', changed: ['supplier'] } },
    { topic: 'record.created', data: { project: 'shop', collection: 'costs', id: 'shop-costs-1' } },
    { topic: 'record.updated', data: { project: '@', collection: 'people', id: '@-people-1', changed: ['name'] } },
    { topic: 'board.item.updated', data: { project: 'shop', id: 'shop-1', changed: ['status', 'assignee'] } },
    { topic: 'board.item.moved', data: { project: 'shop', id: 'shop-1' } },
    { topic: 'record.commented', data: { project: 'shop', collection: 'parts' } },
    { topic: 'topic.revised', data: { record: '@-topics-1' } },
    { topic: 'project.file.changed', data: { project: 'shop', path: 'src/till.rs' } },
    { topic: 'agent.turn.started', data: { project: 'shop' } },
  ];
  for (const event of nothing) assert.equal(touched(event, shop, tables), null, `${event.topic} ${JSON.stringify(event.data)}`);
  // A daemon that says nothing of its tables: whatever is written of the workspace's is read again for.
  assert.equal(touched({ topic: 'board.item.updated', data: { project: 'shop', id: 'shop-1', changed: ['status'] } }, shop, undefined), 'shape');
});

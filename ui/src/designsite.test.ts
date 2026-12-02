import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import type { Data } from './designbound.ts';
import { chosen, dataOf, fill, picked } from './designbound.ts';
import type { Breakpoint } from './designbreakpoints.ts';
import { breakpointAt, breakpointsOf, queryOf, styleAt } from './designbreakpoints.ts';
import { fieldOf, fieldWrong } from './designforms.ts';
import { drawTree } from './designrender.ts';
import type { SitePage } from './designsite.ts';
import { checkedSite, matched } from './designsite.ts';
import type { Tokens } from './designtokens.ts';
import { checkedTokens, tokensCss } from './designtokens.ts';
import { checkedComponent, checkedTree } from './designtree.ts';
import type { Component, Node, Style } from './designtree.ts';

// The table the daemon's suite reads too (`crates/design/tests/suite/site.rs`): each case comes to the same thing on both sides.
const table = JSON.parse(readFileSync(new URL('./designsitecases.json', import.meta.url), 'utf8')) as Record<string, unknown[][]> & { tokens: unknown; tokensCss: string };
const cases = (name: string): unknown[][] => {
  const all = table[name];
  assert.ok(Array.isArray(all) && all.length >= 4, `the table has its ${name}`);
  return all;
};

/** Every case that came to something else, said together, so that one run shows them all. */
function held(name: string, came: [unknown, unknown, unknown][]): void {
  const wrong = came.filter(([, got, meant]) => JSON.stringify(got) !== JSON.stringify(meant)).map(([value, got, meant]) => `${JSON.stringify(value)}\n  came: ${JSON.stringify(got)}\n  meant: ${JSON.stringify(meant)}`);
  assert.deepEqual(wrong, [], `${wrong.length} of the ${name} came to something else`);
}

const wrongOf = (came: object): string | null => ('wrong' in came ? (came as { wrong: string }).wrong : null);
const sorted = (value: unknown): unknown => (value && typeof value === 'object' && !Array.isArray(value) ? Object.fromEntries(Object.entries(value).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, v]) => [k, sorted(v)])) : value);

test('breakpoints are the tokens under breakpoint in pixels, narrowest first, case for case with the daemon', () => {
  held('breakpoints', cases('breakpoints').map(([tokens, meant]) => [tokens, breakpointsOf(checkedTokens(tokens) as Tokens), meant]));
});

test('a frame is drawn at the widest breakpoint it is as wide as, and each applies below the next, case for case with the daemon', () => {
  held('widths', [
    ...cases('atWidth').map(([list, width, meant]): [unknown, unknown, unknown] => [[list, width], breakpointAt(list as Breakpoint[], width as number)?.name ?? null, meant]),
    ...cases('queries').map(([list, name, meant]): [unknown, unknown, unknown] => [[list, name], queryOf(list as Breakpoint[], name as string), meant]),
  ]);
});

test('a style cascades from the widest breakpoint down, case for case with the daemon', () => {
  held('cascade', cases('cascade').map(([style, at, list, name, meant]) => [[style, at, name], sorted(styleAt(style as Style, at as Record<string, Style>, list as Breakpoint[], name as string | null)), sorted(meant)]));
});

test('a site is kept or refused in its sentence, case for case with the daemon', () => {
  held('sites', cases('sites').map(([value, screens, meant, components]) => [value, wrongOf(checkedSite(value, screens as string[] | null, (components ?? null) as [string, boolean][] | null)), meant]));
});

test('an address is the page whose route it fits, fixed routes first, case for case with the daemon', () => {
  held(
    'routes',
    cases('routes').map(([pages, path, meant]) => {
      const found = matched(pages as SitePage[], path as string);
      return [path, found ? { route: found.page.route, param: found.param } : null, meant];
    }),
  );
});

test('what a node or a page draws of a table is kept or refused, case for case with the daemon', () => {
  held('data', cases('data').map(([who, key, value, withBy, meant]) => [value, wrongOf(dataOf(who as string, key as string, value, withBy as boolean)), meant]));
});

test('a record fills the fields text names, and the records drawn are filtered, sorted and cut, case for case with the daemon', () => {
  const data = (value: unknown): Data => dataOf('', 'data', value, true) as Data;
  type Rec = Record<string, never>;
  held('bindings', [
    ...cases('fills').map(([text, record, meant]): [unknown, unknown, unknown] => [text, fill(text as string, record as Rec | null), meant]),
    ...cases('chosen').map(([said, records, meant]): [unknown, unknown, unknown] => [said, chosen(data(said), records as Rec[]).map((one) => one.slug), meant]),
    ...cases('picked').map(([said, records, param, meant]): [unknown, unknown, unknown] => [said, picked(data(said), records as Rec[], param as string | null)?.slug ?? null, meant]),
  ]);
});

test('what is sent for a field is refused in a sentence naming it, case for case with the daemon', () => {
  held('fields', cases('fields').map(([node, sent, meant]) => [[node, sent], fieldWrong(fieldOf(node)!, sent as string | null), meant]));
});

test("the client's renderer draws what the daemon's does, case for case", () => {
  const tokens = checkedTokens(table.tokens) as Tokens;
  held(
    'drawn',
    cases('drawn').map(([tree, components, meant]) => {
      const library = { tokens, components: new Map(Object.entries(components as Record<string, unknown>).map(([name, value]) => [name, checkedComponent(name, value, tokens) as Component])) };
      return [tree, drawTree(checkedTree(tree, { props: [], tokens }) as Node, {}, library), meant];
    }),
  );
  assert.equal(tokensCss(tokens), table.tokensCss);
});

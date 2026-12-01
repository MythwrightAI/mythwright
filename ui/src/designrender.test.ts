import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { checkedTokens, tokensCss } from './designtokens.ts';
import type { Tokens } from './designtokens.ts';
import { checkedComponent, readComponent } from './designtree.ts';
import type { Component } from './designtree.ts';
import { cssValue, drawComponent, drawTree, page, variantsPage } from './designrender.ts';
import type { Library } from './designrender.ts';

// The library a project starts with, as the daemon writes it (`crates/design/starter`).
const starter = (path: string): string => readFileSync(new URL(`../../crates/design/starter/${path}`, import.meta.url), 'utf8');
const tokens = checkedTokens(JSON.parse(starter('tokens.json'))) as Tokens;
const component = (name: string): Component => readComponent(name, starter(`components/${name}.json`), tokens) as Component;
const library: Library = { tokens, components: new Map(['button', 'input', 'card', 'nav-bar'].map((name) => [name, component(name)])) };

/** The declarations a drawn node's class is given, by its `data-node`. */
function ruleOf(drawn: { html: string; css: string }, node: string): string {
  const own = new RegExp(`class="(n[0-9]+)[^"]*" data-node="${node}"`).exec(drawn.html)?.[1];
  assert.ok(own, `${node} is drawn: ${drawn.html}`);
  return new RegExp(`\\.${own}(?:\\.${own})? \\{ ([^}]*) \\}`).exec(drawn.css)?.[1] ?? '';
}

test('every token is a custom property, a reference is the variable it names, and dark is the same variables again', () => {
  assert.equal('wrong' in tokens, false, 'the starter tokens check');
  const css = tokensCss(tokens);
  assert.match(css, /:root \{[^}]*--color-accent: #4f46e5;/);
  assert.match(css, /--color-focus: var\(--color-accent\);/, 'a token that stands for another follows it in every mode');
  assert.match(css, /--space-4: 16px;/);
  assert.match(css, /--font-family-sans: system-ui, "Segoe UI", Roboto, sans-serif;/);
  assert.match(css, /--type-body-font-size: var\(--font-size-md\);/, 'a typography is a variable for each of its properties');
  assert.match(css, /--shadow-sm: 0px 1px 3px 0px #0000001a;/);
  const dark = css.slice(css.indexOf(':root[data-theme="dark"]'));
  assert.match(dark, /^:root\[data-theme="dark"\] \{[^}]*--color-accent: #818cf8;/);
  assert.ok(!/--space-4/.test(dark.slice(0, dark.indexOf('}'))), 'what says nothing in dark is not said again');
  assert.match(css, /@media \(prefers-color-scheme: dark\) \{\n:root:not\(\[data-theme="light"\]\) \{[^}]*--color-accent: #818cf8;/, 'the system says where the page does not');
  const placed = tokensCss(tokens, { light: '.x [data-mode]', dark: '.x [data-mode="dark"]', system: null, prefix: '--dt-' });
  assert.match(placed, /\.x \[data-mode\] \{[^}]*--dt-color-focus: var\(--dt-color-accent\);/);
  assert.ok(!placed.includes('@media'));
});

test('a node names its tokens as variables, and a number is pixels where the property is a measure', () => {
  assert.equal(cssValue('padding', '{space.2} {space.4}'), 'var(--space-2) var(--space-4)');
  assert.equal(cssValue('width', 120), '120px');
  assert.equal(cssValue('opacity', 0.5), '0.5');
  assert.equal(cssValue('line-height', 1.5), '1.5');
  assert.equal(cssValue('background', 'transparent'), 'transparent');
});

test('each variant is the base style with what its props match laid over it', () => {
  const button = component('button');
  const primary = drawComponent(button, { tone: 'primary' }, library);
  assert.match(ruleOf(primary, 'root'), /background: var\(--color-accent\)/);
  assert.match(primary.html, /^<button [^>]*data-node="root"><span [^>]*data-node="label">Save<\/span><\/button>$/);
  const secondary = ruleOf(drawComponent(button, { tone: 'secondary', label: 'Back' }, library), 'root');
  assert.match(secondary, /background: var\(--color-surface\)/);
  assert.match(secondary, /border-color: var\(--color-border\)/);
  const small = ruleOf(drawComponent(button, { size: 'sm' }, library), 'root');
  assert.match(small, /padding: var\(--space-1\) var\(--space-3\)/);
  assert.match(small, /background: var\(--color-accent\)/, 'a size leaves the tone as it is');
  const disabled = ruleOf(drawComponent(button, { disabled: true }, library), 'root');
  assert.match(disabled, /cursor: not-allowed;/);
  assert.match(disabled, /opacity: 0\.5;/, 'declarations are in the order of their names, as the daemon draws them');
  assert.match(ruleOf(primary, 'root'), /font-size: var\(--type-label-font-size\)/, 'a typography sets each of its properties');
  assert.match(drawComponent(button, { label: 'Delete <all>' }, library).html, />Delete &lt;all&gt;</, 'what a prop says is text');
});

test('a node drawn only where its props say, and an instance drawing its component with its own props', () => {
  const input = component('input');
  assert.ok(!drawComponent(input, {}, library).html.includes('data-node="hint"'));
  const invalid = drawComponent(input, { invalid: true, hint: 'No.' }, library);
  assert.match(invalid.html, /data-node="hint">No\.</);
  assert.match(invalid.html, /<input [^>]*data-node="field" placeholder="you@example.com" type="email">/);
  assert.match(ruleOf(invalid, 'field'), /border-color: var\(--color-danger\)/);
  const card = drawComponent(component('card'), {}, library);
  assert.match(card.html, /data-slot="actions"><button class="n[0-9]+" data-node="open" data-instance="open" data-component="button"><span [^>]*data-of="open" data-path="label">/);
  assert.match(card.html, />Choose</, 'the instance is drawn with the props it gives');
  const lone: Library = { tokens, components: new Map() };
  assert.match(drawComponent(component('card'), {}, lone).html, /data-missing="button"[^>]*>There is no component called button\.</);
  const looped = checkedComponent('loop', { name: 'loop', root: { id: 'r', kind: 'frame', children: [{ id: 'again', kind: 'instance', props: { component: 'loop' } }] } }, null) as Component;
  assert.match(drawComponent(looped, {}, { tokens, components: new Map([['loop', looped]]) }).html, /loop is drawn inside itself/);
});

test('a page is the tokens, the reset and what is drawn, in the theme it is shown in', () => {
  const drawn = drawTree(component('button').root, { tone: 'primary', label: 'Go' }, library);
  const dark = page(tokens, drawn, 'dark');
  assert.match(dark, /^<!doctype html>\n<html lang="en" data-theme="dark">/);
  assert.ok(dark.includes('--color-accent: #818cf8') && dark.includes(drawn.css) && dark.includes(drawn.html));
  assert.match(page(null, drawn, null), /<html lang="en">/);
  assert.ok(!page(tokens, drawn, 'light').includes('<script'), 'nothing in a page runs');
});

test('a page of variants draws each under its name, and a component that names none in its defaults', () => {
  const shown = variantsPage(component('button'), library, 'light');
  const named = [...shown.matchAll(/data-variant="([^"]+)"/g)].map((found) => found[1]);
  assert.deepEqual(named, ['Primary', 'Secondary', 'Destructive', 'Small', 'Large', 'Disabled']);
  assert.match(shown, /data-theme="light"/);
  assert.match(shown, /data-variant="Destructive"><figcaption>Destructive<\/figcaption><div><button [^>]*><span [^>]*>Delete</);
  const plain = checkedComponent('dot', { name: 'dot', root: { id: 'r', kind: 'frame' } }, null) as Component;
  assert.match(variantsPage(plain, library, 'dark'), /data-variant="Default"/);
});

test('an instance is drawn with its overrides, what is inside it marked by its path, and what it is given in the slot it names', () => {
  const holder = checkedComponent(
    'holder',
    { name: 'holder', root: { id: 'r', kind: 'frame', children: [{ id: 'top', kind: 'slot', props: { name: 'top' } }, { id: 'bottom', kind: 'slot', props: { name: 'bottom' } }] } },
    null,
  ) as Component;
  const lib: Library = { tokens, components: new Map([...library.components, ['holder', holder]]) };
  const screen = {
    id: 'screen',
    kind: 'frame',
    props: {},
    binds: {},
    style: {},
    when: [],
    if: {},
    children: [
      {
        id: 'plan',
        kind: 'instance',
        props: { component: 'card', overrides: { title: { text: 'Pro plan', style: { color: '{color.danger}' } }, 'open/label': { text: 'Pick' }, gone: { text: 'x' } } },
        binds: {},
        style: {},
        when: [],
        if: {},
        children: [],
      },
      {
        id: 'two',
        kind: 'instance',
        props: { component: 'holder' },
        binds: {},
        style: {},
        when: [],
        if: {},
        children: [{ id: 'low', kind: 'text', slot: 'bottom', props: { text: 'Below' }, binds: {}, style: {}, when: [], if: {}, children: [] }],
      },
    ],
  } as unknown as Component['root'];
  const drawn = drawTree(screen, {}, lib);
  assert.match(drawn.html, /<h3 class="(n[0-9]+)" data-of="plan" data-path="title">Pro plan<\/h3>/, 'the text overridden');
  const own = /<h3 class="(n[0-9]+)" data-of="plan" data-path="title">/.exec(drawn.html)![1];
  assert.match(drawn.css, new RegExp(`\\.${own} \\{[^}]*color: var\\(--color-danger\\)`), 'the colour overridden');
  assert.match(drawn.html, /data-of="plan" data-path="open"[^>]*><span [^>]*data-of="plan" data-path="open\/label">Pick</, 'an instance inside one, overridden by its path');
  assert.match(drawn.html, /data-of="two" data-path="bottom"><span class="n[0-9]+" data-node="low">Below<\/span><\/div>/, "a child given to the second slot, drawn as the screen's own");
  assert.match(drawn.html, /data-of="two" data-path="top"><\/div>/, 'and not in the first');
  // Changed in its main component, every instance follows and keeps its overrides.
  const raw = JSON.parse(starter('components/card.json')) as { root: { style: Record<string, string> } };
  raw.root.style.background = '{color.accent}';
  const retitled = checkedComponent('card', raw, tokens) as Component;
  const again = drawTree(screen, {}, { tokens, components: new Map([...lib.components, ['card', retitled]]) });
  assert.match(again.html, /data-path="title">Pro plan</);
  const top = /class="(n[0-9]+)" data-node="plan"/.exec(again.html)![1];
  assert.match(again.css, new RegExp(`\\.${top}\\.${top} \\{[^}]*background: var\\(--color-accent\\)`));
});

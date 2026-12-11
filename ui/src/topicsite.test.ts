import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';
import { TOPIC_SCRIPT, topicScript } from '../scripts/topicscript.ts';
import type { Asked, Drawn } from './topicsite.ts';
import { besideOf, drawTopic } from './topicsite.ts';

const asked = (body: string, more: Partial<Asked> = {}): Asked => ({ id: '@-topics-1', title: 'Frogs', body, ...more });

test('the script the daemon draws a topic with is what the build makes of the client renderer', async () => {
  const kept = readFileSync(TOPIC_SCRIPT, 'utf8');
  assert.equal(kept, await topicScript(), 'crates/design/drawn/topic.js is not what the build makes: run `npm run build` in ui/ and commit it');
});

test('the script draws a topic in an engine with no page and no URL, as the daemon runs it', () => {
  const draw = runInNewContext(`${readFileSync(TOPIC_SCRIPT, 'utf8')}\ndrawTopic`, {}) as (asked: Asked) => Drawn;
  const said = asked('Words.\n\n[Visual: frogs](/shop/repo/visuals/frogs-1.html)');
  const there = JSON.parse(JSON.stringify(draw(said))) as Drawn;
  assert.deepEqual(there, JSON.parse(JSON.stringify(drawTopic(said))));
  assert.deepEqual(there.frames, [{ project: 'shop', path: 'visuals/frogs-1.html' }]);
});

test('a topic on a site is drawn by the blocks the client draws, its title its one h1', () => {
  const { html } = drawTopic(asked('# Kinds\n\nSome **bold** words.\n\n- one\n  - two\n\n> Said.\n\n| a | b |\n|---|--:|\n| 1 | 2 |'));
  assert.match(html, /<h1 class="topic-title">Frogs<\/h1>/);
  assert.equal(html.match(/<h1/g)?.length, 1);
  assert.match(html, /<div class="prose-heading level-1" role="heading" aria-level="3">Kinds<\/div>/);
  assert.match(html, /<div class="prose-text">Some <strong>bold<\/strong> words.<\/div>/);
  assert.match(html, /<div class="prose-item" role="listitem" style="margin-left: 20px"><span class="prose-mark">•<\/span><span>two<\/span><\/div>/);
  assert.match(html, /<blockquote class="prose-quote">Said.<\/blockquote>/);
  assert.match(html, /<th scope="col" class="align-right">b<\/th>/);
});

test('a link to a page leads to where it is on the site, and is its words where it is not there', () => {
  const { html } = drawTopic(asked('See [toads](topic:@-topics-2) and [newts](topic:@-topics-3).', { links: { '@-topics-2': '../toads/' } }));
  assert.match(html, /<a class="page-link" href="..\/toads\/" data-topic="@-topics-2">toads<\/a>/);
  assert.match(html, /and newts\./);
  assert.doesNotMatch(html, /@-topics-3/);
});

test('an address of the factory is no link on a site, and one elsewhere opens with nothing of the page', () => {
  const { html } = drawTopic(asked('Go [home](/shop/board) or [out](https://example.com).'));
  assert.match(html, /Go home or <a href="https:\/\/example.com" rel="noopener noreferrer">out<\/a>/);
});

test("a picture is the topic's as the site holds it, and one it does not hold is its caption, never fetched", () => {
  const drawn = drawTopic(asked('![A frog](attachment:ratt_1)\n\n![Gone](attachment:ratt_2)\n\n![Far](https://example.com/f.png)', { pictures: { ratt_1: '../assets/_topics/f.png' } }));
  assert.match(drawn.html, /<img class="picture-drawn" src="..\/assets\/_topics\/f.png" alt="A frog" loading="lazy"><figcaption>A frog<\/figcaption>/);
  assert.match(drawn.html, /<span class="prose-picture-written">Gone<\/span>/);
  assert.match(drawn.html, /<a class="picture-elsewhere" href="https:\/\/example.com\/f.png" rel="noopener noreferrer">Far<\/a>/);
  assert.deepEqual(drawn.pictures, ['ratt_1']);
});

test('a page of a project run among the words is a frame of its own place, as tall as its link says', () => {
  const drawn = drawTopic(asked('Before.\n[Sim](/shop/repo/sims/a%20b.html?h=480)\nAfter.', { frames: '../_frames/' }));
  assert.match(drawn.html, /<iframe class="live-frame" title="sims\/a b.html running" sandbox="allow-scripts allow-forms allow-modals" src="..\/_frames\/shop\/sims\/a%20b.html" loading="lazy" style="height: 480px"><\/iframe>/);
  assert.doesNotMatch(drawn.html, /allow-same-origin/);
  assert.deepEqual(drawn.frames, [{ project: 'shop', path: 'sims/a b.html' }]);
});

test('nothing a topic says is drawn as markup that runs', () => {
  const { html } = drawTopic(asked('<script>alert(1)</script> <img src=x onerror=alert(1)>\n\n```html\n<script>alert(2)</script>\n```', { title: '<b>Frogs</b>' }));
  assert.doesNotMatch(html, /<script|<img src=x|<b>/);
  assert.match(html, /&lt;script&gt;alert\(1\)&lt;\/script&gt;/);
});

test("an article's boxes stand apart from its words, its sources are its References, and the pages under it are listed", () => {
  const body = '```note\nAbout frogs as animals.\n```\n\nWords.[^1]\n\n```infobox\ntitle: Frog\nOrder: Anura\n```\n\n```series\ntitle: Amphibians\nplace: end\n[Frogs](topic:@-topics-1)\n[Toads](topic:@-topics-2)\n```\n\n[^1]: A book.';
  const { html } = drawTopic(asked(body, { pages: [{ title: 'Tadpoles', href: 'tadpoles/' }] }));
  assert.match(html, /^<article class="topic-article" data-topic="@-topics-1"><section class="topic-head-note" aria-label="Note" data-part="note"><div class="box-note head" role="note">/);
  assert.match(html, /<aside class="topic-article-boxes" data-part="boxes"><section class="info-box" aria-label="Frog">/);
  assert.match(html, /<section class="topic-boxes-end" aria-label="Series" data-part="series"><nav class="series-box place-end" aria-label="Amphibians" data-here="">/);
  assert.match(html, /<li class="here" aria-current="page"><span>Frogs<\/span><\/li>/);
  assert.match(html, /<section class="topic-references" aria-label="References" data-part="references">.*<li value="1" id="source-1" data-note="1">/);
  assert.match(html, /<sup class="cite" data-cite="1"><a class="cite-mark" href="#source-1" aria-label="Source 1">1<\/a><\/sup>/);
  assert.match(html, /<a class="topic-pages-line" href="tadpoles\/"><span class="topic-pages-title">Tadpoles<\/span><\/a>/);
  // The boxes drawn apart are not drawn again among the words.
  assert.equal(html.match(/class="info-box"/g)?.length, 1);
});

test('a layout block is drawn on a site as in the factory, a button leading from where the page is and a component left for the site to draw', () => {
  const body = '````columns\nLeft.\n---\n```button\ntext: Prices\nto: /pricing\n```\n````\n\n```component\nname: card\ntitle: Pro\n```\n\n```form\nname: contact\nfield: Email | email | required\n```\n\n```columns\nalone\n```';
  const drawn = drawTopic(asked(body, { root: '../../' }));
  assert.match(drawn.html, /<div class="laid laid-columns" data-layout="columns" data-count="2"><div class="laid-column"><span>Left.<\/span><\/div><div class="laid-column">/);
  assert.match(drawn.html, /<a class="laid-button-link tone-primary" data-to="\/pricing" href="..\/..\/pricing\/">Prices<\/a>/);
  assert.match(drawn.html, /<div class="laid laid-component" data-layout="component" data-component="card"><div class="laid-embed" data-embed="embed-1"><\/div><\/div>/);
  assert.deepEqual(drawn.embeds.map((one) => [one.id, one.is, one.node.kind]), [['embed-1', 'component', 'instance'], ['embed-2', 'form', 'form']]);
  assert.deepEqual(drawn.embeds[0]!.node.props, { component: 'card', props: { title: 'Pro' } });
  assert.deepEqual(drawn.wrong, ['A `columns` block of “Frogs” is drawn as its code: Columns are two or three, each ended by a line ---: this has 1.']);
});

test('its cover is the page hero, with the title over it and said once where its page settings say so', () => {
  const band = drawTopic(asked('Words.', { cover: { gradient: 'sea' } }));
  assert.equal(band.hero, '<div class="page-hero" data-hero="band"><div class="page-hero-fill" data-gradient="sea"></div></div>');
  assert.match(band.html, /<h1 class="topic-title">Frogs<\/h1>/);
  const titled = drawTopic(asked('Words.', { cover: { picture: '../assets/c.png' }, coverPosition: 20, hero: 'title' }));
  assert.equal(titled.hero, '<div class="page-hero" data-hero="title"><img class="page-hero-picture" src="../assets/c.png" alt="" style="object-position: 50% 20%"><h1 class="page-hero-title">Frogs</h1></div>');
  assert.doesNotMatch(titled.html, /<h1/);
  assert.equal(drawTopic(asked('Words.', { cover: { colour: 'blue' }, hero: 'none' })).hero, '');
  assert.equal(drawTopic(asked('Words.')).hero, '');
});

test("a library's document's picture kept beside its file is that file of its project, put out as a page among its words is", () => {
  const asked: Asked = { id: 'shop-docs:guides:install', title: 'Install', body: '![The shed](install/shed.png "side")\n\n![Far](https://example.org/far.png)', project: 'shop', frames: '../_frames/', document: 'docs/guides/install.md' };
  const drawn = drawTopic(asked);
  assert.match(drawn.html, /<img class="picture-drawn" src="\.\.\/_frames\/shop\/docs\/guides\/install\/shed\.png" alt="The shed"/);
  assert.deepEqual(drawn.frames, [{ project: 'shop', path: 'docs/guides/install/shed.png' }]);
  assert.ok(!drawn.html.includes('src="https://example.org'), 'what is somewhere else is never fetched');
  assert.equal(besideOf({ document: 'docs/guides/install.md' }, '../kiln.jpg'), 'docs/kiln.jpg');
  assert.equal(besideOf({ document: 'docs/install.md' }, '../../out.png'), null, 'above the project');
  assert.equal(besideOf({ document: 'docs/install.md' }, 'attachment:ratt_1'), null);
  assert.equal(besideOf({ document: null }, 'shed.png'), null, "a page of a wiki's pictures are its attachments");
});

test('a layout block that says its id is marked with it on the site, the id no words or prop of it (card 1221)', () => {
  const { html } = drawTopic(asked('```section\nid: hero\n# Who we are\n```\n\n```component\nname: card\nid: price\ntitle: Pro\n```\n\n```section\nWords.\n```'));
  assert.match(html, /<section class="laid laid-section" data-layout="section" data-block="hero">/);
  assert.match(html, /<div class="laid laid-component" data-layout="component" data-block="price" data-component="card">/);
  assert.match(html, /<section class="laid laid-section" data-layout="section">/, 'one that says none is marked with none');
  assert.doesNotMatch(html, /id: /);
});

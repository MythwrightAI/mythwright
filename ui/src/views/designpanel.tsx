// A page's Design panel (card 1221, spec 1246): opened by the Design button in
// the page's top row, where Aa was, and by Alt, Shift and B (`pagedesign.ts`);
// pressed again it closes. It is the page's drawer, on the right of the page
// (the whole screen on a phone, as the drawer is), alone in it, in parts:
//
// - **For you**: how the page reads for you alone, Aa's six as Aa had them,
//   kept with your account (`appearancekept.ts`), nobody else's.
// - **This page**: the page's own, for everyone who reads it, saved as each
//   is changed (no Save for everyone, spec q6): the Web page switch first,
//   then its template, width, cover and colours, the same rows as Details'
//   Page group (`topicpagetab.tsx`).
// - **Blocks**, **The block chosen** and **Branches** say what comes (P5,
//   P7); a block pressed on the page is chosen already, by its id, outlined
//   where it is drawn and named here.
// - **Preview**: the page at a phone's, a tablet's or a desktop's width, drawn
//   in place; yours alone.
//
// `usePageDesign` is what the page does of it: the button, the key, the marks
// its element wears (drawn as a web page, designed, previewed) and a press
// that chooses a block.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import { APPEARANCE, changed as appearanceChanged } from '../appearance.ts';
import type { AppearanceSetting } from '../appearance.ts';
import { appearance, keepAppearance, writesAppearance } from '../appearancekept.ts';
import { chooseBlock, chosenBlock } from '../chosenblock.ts';
import { laidBlocks } from '../laidblocks.ts';
import { blockPressed, DESIGN_ASKED, DESIGN_KEYS, previewAt, PREVIEWS, webWidth } from '../pagedesign.ts';
import type { TopicPane } from '../topicdrawer.ts';
import type { TopicWhole } from '../topicpage.ts';
import { classes } from '../util.ts';
import { PageRows } from './topicpagetab.tsx';

type Setter = (fields: Record<string, unknown>) => Promise<boolean>;

/** What each kind of layout block is called. */
const KINDS: Record<string, string> = { section: 'Section', columns: 'Columns', cards: 'Cards', button: 'Button', gallery: 'Gallery', component: 'Component', form: 'Form' };

/** A small mark saying whose a part is: yours alone, or the page's for everyone. */
function Whose({ everyone }: { everyone: boolean }) {
  return (
    <span class={classes('design-whose', everyone ? 'is-everyone' : 'is-yours')} title={everyone ? "The page's own: everyone who reads it, here and on its site, sees it" : 'Kept with your account: nobody else sees it'}>
      {everyone ? 'Everyone' : 'Only you'}
    </span>
  );
}

/** One part of the panel, with its name, whose it is, and a line of what it is. */
function Part({ name, whose, note, children }: { name: string; whose?: boolean; note?: string; children?: ComponentChildren }) {
  return (
    <section class="details-group design-part" aria-label={name} data-part={name}>
      <h3 class="details-group-head design-part-head">
        <span>{name}</span>
        {whose !== undefined && <Whose everyone={whose} />}
      </h3>
      {note && <p class="faint design-note">{note}</p>}
      {children}
    </section>
  );
}

/** A row of choices, one chosen: as Settings draws Aa's. */
function Pills({ label, value, options, onChoose, mark }: { label: string; value: string; options: readonly [string, string][]; onChoose: (value: string) => void; mark?: (value: string) => Record<string, string> }) {
  return (
    <div class="design-line">
      <span class="design-label">{label}</span>
      <div class="pills" role="radiogroup" aria-label={label}>
        {options.map(([one, said]) => (
          <button type="button" key={one} role="radio" aria-checked={value === one} onClick={() => onChoose(one)} {...(mark?.(one) ?? {})}>
            {said}
          </button>
        ))}
      </div>
    </div>
  );
}

/** The block chosen on the page, named: its kind, its id and its first words; or what to do to choose one. */
function Chosen({ topic }: { topic: TopicWhole }) {
  const chosen = chosenBlock.value;
  const id = chosen && chosen.page === topic.id ? chosen.id : null;
  if (id === null) return <p class="design-chosen-none">Choose a block on the page: press it, and it is outlined and named here.</p>;
  // Named a moment ago, its id is in the editor before the page read again says it.
  const block = laidBlocks(topic.body).find((one) => one.id === id && !one.again) ?? null;
  return (
    <div class="design-chosen" data-chosen-block={id}>
      <p class="design-chosen-name">
        <strong>{block ? (KINDS[block.kind] ?? block.kind) : 'Block'}</strong> <code>{id}</code>
        {block?.words && <span class="faint"> {block.words}</span>}
      </p>
      <button type="button" class="ghost design-chosen-clear" onClick={() => chooseBlock(null, null)}>
        Choose none
      </button>
    </div>
  );
}

/** The panel, as the page's drawer draws it. */
export function DesignPane({ topic, mayChange, set }: { topic: TopicWhole; mayChange: boolean; set: Setter }) {
  const [said, setSaid] = useState<string | null>(null);
  const worn = appearance.value;
  // Each change of the page's own is saved as it is made, and the panel says so.
  const saving: Setter = async (fields) => {
    setSaid('Saving…');
    const done = await set(fields);
    setSaid(done ? 'Saved, live for everyone' : 'Not saved');
    return done;
  };
  return (
    <div class="design-pane topic-details" role="region" aria-label="Design" data-topic={topic.id}>
      <div class="design-pane-head">
        <h2>Design</h2>
        <span class={classes('design-saved', said?.startsWith('Saved') && 'is-saved')} aria-live="polite">
          {said ?? ''}
        </span>
        <kbd class="design-key" title="Opens and closes this panel">
          {DESIGN_KEYS}
        </kbd>
      </div>

      <Part name="For you" whose={false} note="How the page reads for you alone: Aa's six.">
        <div class="stack design-lines">
          {APPEARANCE.filter((one) => !one.settingsOnly).map(({ setting, label, words }) => (
            <Pills
              key={setting}
              label={label}
              value={worn[setting]}
              options={words.map((one): [string, string] => [one.word, one.label])}
              onChoose={(word) => void keepAppearance(appearanceChanged(appearance.peek(), setting as AppearanceSetting, word))}
              mark={(word) => ({ 'data-appearance': `${setting}=${word}` })}
            />
          ))}
          {!writesAppearance() && <p class="faint design-note">Kept in this browser only: keeping it with your account needs `themes:write`.</p>}
        </div>
      </Part>

      <Part name="This page" whose note={mayChange ? "The page's own, saved as you change it, as its words are: everyone sees it here and on its site." : "The page's own: only someone who may write the page changes it."}>
        {!topic.project && <p class="faint design-note">It is of no project, so its template, width and colours are the site's that shows it.</p>}
        <PageRows topic={topic} mayChange={mayChange} set={saving} place="design" />
      </Part>

      <Part name="Blocks" note="Next: the blocks and the components of the project's design library, to put on the page from here. Until then, type / where you write." />

      <Part name="The block chosen" whose note="Next: its layout and style from the library's tokens, written into its own text.">
        <Chosen topic={topic} />
      </Part>

      <Part name="Preview" whose={false} note="The page at each width, drawn in place, as its site lays it out there.">
        <Pills label="Width" value={previewAt.value} options={PREVIEWS.map((one): [string, string] => [one.at, one.label])} onChoose={(at) => (previewAt.value = at as typeof previewAt.value)} />
      </Part>

      <Part name="Branches" note="Later: concepts of this page beside it, each a page of its own, to try side by side and choose one." />
    </div>
  );
}

/** What a page has of its Design panel, given what it knows of its drawer. */
export interface PageDesign {
  /** Whether the panel is open beside the page. */
  designing: boolean;
  /** Opens it, or closes it where it is open. */
  toggle: () => void;
  /** What the page's element wears and hears of it. */
  marks: Record<string, unknown>;
  /** A press on the page: the block pressed chosen while the panel is open. */
  press: (event: MouseEvent) => void;
}

/**
 * The page's side of its Design panel: `open` whether its drawer is open, at `pane`; `openAt` opens it at a pane,
 * `close` puts it away. A page peeked at in the drawer has none of it.
 */
export function usePageDesign({ topic, peek, open, pane, openAt, close, mayChange }: { topic: TopicWhole | null; peek: boolean; open: boolean; pane: TopicPane; openAt: (pane: TopicPane) => void; close: () => void; mayChange: boolean }): PageDesign {
  const designing = !peek && open && pane === 'design';
  const toggle = () => (designing ? close() : openAt('design'));
  const web = topic?.page.web === true;
  const at = designing ? previewAt.value : 'desktop';
  const marks: Record<string, unknown> = peek
    ? {}
    : {
        'data-designable': '',
        'data-designing': designing ? '' : undefined,
        'data-web': web ? '' : undefined,
        'data-preview': at === 'desktop' ? undefined : at,
        [`on${DESIGN_ASKED}`]: toggle,
        ...(web ? { style: { '--web-width': webWidth(topic?.page.width ?? null) } } : {}),
      };
  const press = (event: MouseEvent) => {
    if (!designing || !topic) return;
    const id = blockPressed(event.target as Element | null, mayChange);
    if (id !== null) chooseBlock(topic.id, id);
  };
  return { designing, toggle, marks, press };
}

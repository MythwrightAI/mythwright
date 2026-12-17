// A page's Design panel (card 1221, spec 1246): opened by the Design button in
// the page's top row, where Aa was, and by Alt, Shift and B (`pagedesign.ts`);
// pressed again it closes. It is the page's drawer, on the right of the page
// (the whole screen on a phone, as the drawer is), alone in it, in parts:
//
// - **For you** is no longer here (card 1485): how the page reads for you alone
//   is the first group of the drawer's Details (`ForYou`), under the gear.
// - **This page**: the page's own, for everyone who reads it, saved as each
//   is changed (no Save for everyone, spec q6): the Web page switch first,
//   then its template, width, cover and colours, the same rows as Details'
//   Page group (`topicpagetab.tsx`).
// - **Writing**: what the row of tools that stood over the page offered and
//   the bar over chosen words does not (a block of code), used where the
//   caret is in the page (`askTool`, heard by `topicheld.tsx`); the rest is
//   on that bar, in the `/` menu and by its keys.
// - **Blocks**: what the `/` menu offers and the library's components, put
//   on the page after the block chosen or at the caret (`designblocks.tsx`).
// - **The block chosen**: a block pressed on the page, by its id, outlined
//   where it is drawn, its keys of style as choices of the library's tokens
//   at each width (`designchosen.tsx`).
// - **Branches**: concepts of the page, each a page beside it with a name, made,
//   opened in place or beside it, and one chosen as the page (P7,
//   `designbranches.tsx`).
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
import { chooseBlock } from '../chosenblock.ts';
import { blockPressed, DESIGN_ASKED, DESIGN_KEYS, previewAt, PREVIEWS, webWidth } from '../pagedesign.ts';
import type { TopicPane } from '../topicdrawer.ts';
import type { TopicWhole } from '../topicpage.ts';
import { tokenVariable } from '../layoutdrawn.ts';
import { lookMarks } from '../pagelook.ts';
import { classes } from '../util.ts';
import type { Tool } from '../format.ts';
import { askTool } from '../write/blockasked.ts';
import { DesignBlocks } from './designblocks.tsx';
import { toolSaid } from './formatting.tsx';
import { DesignBranches } from './designbranches.tsx';
import { libraryHeld, MakeLibrary } from './designmake.tsx';
import { ChosenBlock } from './designchosen.tsx';
import { PageRows } from './topicpagetab.tsx';

type Setter = (fields: Record<string, unknown>) => Promise<boolean>;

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

/**
 * How the page reads for you alone: Aa's six as Aa had them, kept with your account (`appearancekept.ts`), nobody
 * else's. The first group of the drawer's Details, under the gear (card 1485), and no part of Design, which is the
 * page's own for everybody.
 */
export function ForYou() {
  const worn = appearance.value;
  return (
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
  );
}

/** What the bar over chosen words does not offer of the tools that stood over the page: used where the caret is. */
const WRITING: Tool[] = ['block'];

/** The Writing part's tools, each used on the page's document where its caret is, as its keys use it. */
function Writing({ topic, mayChange, onSaid }: { topic: TopicWhole; mayChange: boolean; onSaid: (said: string) => void }) {
  return (
    <div class="design-blocks" role="group" aria-label="Writing">
      {WRITING.map((tool) => {
        const { name, keys } = toolSaid(tool);
        return (
          // Pressed, the keyboard stays where it was: the caret, and what is chosen, are the page's.
          <button type="button" key={tool} class="design-block-put" data-tool={tool} disabled={!mayChange} onMouseDown={(event) => event.preventDefault()} onClick={() => askTool(topic.id, tool) || onSaid('Not done: open the page to write in it')}>
            <span>{name}</span>
            {keys && <span class="faint">{keys}</span>}
          </button>
        );
      })}
    </div>
  );
}

/** The panel, as the page's drawer draws it. */
export function DesignPane({ topic, mayChange, set }: { topic: TopicWhole; mayChange: boolean; set: Setter }) {
  const [said, setSaid] = useState<string | null>(null);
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

      <Part name="This page" whose note={mayChange ? "The page's own, saved as you change it, as its words are: everyone sees it here and on its site." : "The page's own: only someone who may write the page changes it."}>
        {!topic.project && <p class="faint design-note">It is of no project, so its template, width and colours are the site's that shows it.</p>}
        {topic.project && libraryHeld(topic.project) === false && <MakeLibrary project={topic.project} mayChange={mayChange} />}
        <PageRows topic={topic} mayChange={mayChange} set={saving} place="design" />
      </Part>

      <Part name="Writing" whose note="Done where the caret is in the page. Bold, a heading, a list, a quote and Comment are on the bar over chosen words, and on their keys.">
        <Writing topic={topic} mayChange={mayChange} onSaid={setSaid} />
      </Part>

      <Part name="Blocks" whose note="The blocks the page's / offers and the components of its design library.">
        <DesignBlocks topic={topic} mayChange={mayChange} onSaid={setSaid} />
      </Part>

      <Part name="The block chosen" whose note="Its style, from the design library's tokens, written into its own text.">
        <ChosenBlock topic={topic} mayChange={mayChange} onSaid={setSaid} />
      </Part>

      <Part name="Preview" whose={false} note="The page at each width, drawn in place, as its site lays it out there.">
        <Pills label="Width" value={previewAt.value} options={PREVIEWS.map((one): [string, string] => [one.at, one.label])} onChoose={(at) => (previewAt.value = at as typeof previewAt.value)} />
      </Part>

      <Part name="Branches" whose note="Concepts of this page, each a page beside it: written, kept and sent to the Trash as a page is, in no tree or site until one is chosen.">
        <DesignBranches topic={topic} mayChange={mayChange} onSaid={setSaid} />
      </Part>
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
  // Its own scheme, typeface and text size (`pagelook.ts`), worn wherever it is drawn, peeked at too.
  const look = lookMarks(topic?.page ?? {}, tokenVariable);
  const style = { ...(web && !peek ? { '--web-width': webWidth(topic?.page.width ?? null) } : {}), ...look.style };
  const marks: Record<string, unknown> = peek
    ? { 'data-look': look['data-look'], style }
    : {
        'data-designable': '',
        'data-designing': designing ? '' : undefined,
        'data-web': web ? '' : undefined,
        'data-preview': at === 'desktop' ? undefined : at,
        'data-look': look['data-look'],
        [`on${DESIGN_ASKED}`]: toggle,
        style,
      };
  const press = (event: MouseEvent) => {
    if (!designing || !topic) return;
    const id = blockPressed(event.target as Element | null, mayChange);
    if (id !== null) chooseBlock(topic.id, id);
  };
  return { designing, toggle, marks, press };
}

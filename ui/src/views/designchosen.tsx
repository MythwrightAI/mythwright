// The Design panel's *The block chosen* (card 1221, the page builder's P5):
// the chosen block's keys of style (`blockstyles.ts`) as choices of the
// tokens of the page's project's library, called as people read them
// (`blockchoices.ts`), each at every width or at one of the library's
// narrower widths (*At …*), each change made in the page's editor as any
// change of the page is (`write/blockkeyed.ts`), live for everyone. A key
// that does not read is shown with its sentence beside it, never left out
// quietly; one the panel has no row for is listed apart, to be taken out.
// A library made before the text sizes and schemes shipped is offered them.

import { useState } from 'preact/hooks';
import { api } from '../api.ts';
import { choicesFor, KEY_LABELS, keyAt, saidAt, SCALES, strayKeys, styleLibrary, widthsOf, withShippedScales } from '../blockchoices.ts';
import { KEYS_OF, keysRead, SHIPPED_BREAKPOINTS } from '../blockstyles.ts';
import type { StyleKey, StyleName, Styled } from '../blockstyles.ts';
import { chooseBlock, chosenBlock } from '../chosenblock.ts';
import { TOKENS } from '../designlib.ts';
import { laidBlocks } from '../laidblocks.ts';
import type { TopicWhole } from '../topicpage.ts';
import { classes } from '../util.ts';
import { askBlockKey, blockTextNow, editorChanged } from '../write/blockkeyed.ts';
import { useDesign } from './layoutblocks.tsx';

/** What each kind of layout block is called. */
const KINDS: Record<string, string> = { section: 'Section', columns: 'Columns', cards: 'Cards', button: 'Button', gallery: 'Gallery', component: 'Component', form: 'Form' };

/** A width as people read it. */
const widthLabel = (at: string | null): string => (at === null ? 'Every width' : at.charAt(0).toUpperCase() + at.slice(1));

/** One key's row: its choices, what holds where it says nothing, and what is wrong with what it says. */
function KeyRow({ name, lang, at, keys, widths, tokens, mayChange, onSet }: { name: StyleName; lang: Styled; at: string | null; keys: StyleKey[]; widths: string[]; tokens: Parameters<typeof choicesFor>[2]; mayChange: boolean; onSet: (key: string, value: string | null) => void }) {
  const key = keyAt(name, at);
  const { own, held } = saidAt(keys, name, at, widths);
  const choices = choicesFor(name, lang, tokens);
  const value = own?.value ?? '';
  const known = choices.some((one) => one.value === value);
  const heldLabel = held === null ? null : (choices.find((one) => one.value === held)?.label ?? held);
  const none = at === null ? 'None' : `As wider${heldLabel ? `: ${heldLabel}` : ''}`;
  return (
    <div class="design-keyed" data-key={key}>
      <label class="design-line">
        <span class="design-label">{KEY_LABELS[name]}</span>
        <select class={classes('design-key-choice', own?.wrong && 'is-wrong')} value={value} disabled={!mayChange} aria-invalid={own?.wrong ? 'true' : undefined} onChange={(event) => onSet(key, (event.target as HTMLSelectElement).value || null)}>
          <option value="">{none}</option>
          {value !== '' && !known && <option value={value}>{value}</option>}
          {choices.map((one) => (
            <option key={one.value} value={one.value}>
              {one.label}
            </option>
          ))}
        </select>
      </label>
      {own?.wrong && (
        <p class="design-key-wrong" role="note">
          {own.wrong}
        </p>
      )}
      {choices.length === 0 && name !== 'align' && name !== 'columns' && <p class="faint design-note">The design library has none to choose.</p>}
    </div>
  );
}

/** The chosen block of the page, its keys, and the widths they are said at. */
export function ChosenBlock({ topic, mayChange, onSaid }: { topic: TopicWhole; mayChange: boolean; onSaid: (said: string) => void }) {
  const [at, setAt] = useState<string | null>(null);
  const [adding, setAdding] = useState<string | null>(null);
  const design = useDesign(topic.project);
  const picked = chosenBlock.value;
  const chosen = picked && picked.page === topic.id ? picked.id : null;
  // Read again as the editor's words change, so that what it shows is what is written now, before the page is saved.
  void editorChanged.value[topic.id];
  if (chosen === null) return <p class="design-chosen-none">Choose a block on the page: press it, and it is outlined and named here.</p>;
  const text = blockTextNow(topic.id, chosen);
  const block = (text === null ? laidBlocks(topic.body).filter((one) => one.id === chosen && !one.again) : laidBlocks(text))[0] ?? null;
  const tokens = design?.library.tokens ?? null;
  const head = (
    <div class="design-chosen" data-chosen-block={chosen}>
      <p class="design-chosen-name">
        <strong>{block ? (KINDS[block.kind] ?? block.kind) : 'Block'}</strong> <code>{chosen}</code>
        {block?.words && <span class="faint"> {block.words}</span>}
      </p>
      <button type="button" class="ghost design-chosen-clear" onClick={() => chooseBlock(null, null)}>
        Choose none
      </button>
    </div>
  );
  if (!block || !(block.kind in KEYS_OF)) {
    return (
      <>
        {head}
        <p class="faint design-note">A {block ? KINDS[block.kind]?.toLowerCase() : 'block'} is drawn as its kind is: sections, columns and cards are styled here.</p>
      </>
    );
  }
  const lang = block.kind as Styled;
  const keys = keysRead(lang, block.keys ?? [], tokens ? styleLibrary(tokens) : null);
  const widths = widthsOf(tokens, SHIPPED_BREAKPOINTS);
  const set = (key: string, value: string | null) => {
    if (askBlockKey(topic.id, chosen, key, value)) onSaid('Saved, live for everyone');
    else onSaid('Not saved: open the page to change it');
  };
  const stray = strayKeys(keys, KEYS_OF[lang]);
  const missing = tokens ? SCALES.filter((group) => ![...tokens.tokens.keys()].some((path) => path.startsWith(`${group}.`))) : [];
  const addScales = async () => {
    if (!topic.project) return;
    setAdding('Adding…');
    try {
      const raw = JSON.parse(await api.readFile(topic.project, TOKENS)) as Record<string, never>;
      const next = withShippedScales(raw);
      if (next) await api.writeFile(topic.project, TOKENS, next.text);
      setAdding(null);
    } catch (error) {
      setAdding(error instanceof Error ? error.message : String(error));
    }
  };
  return (
    <>
      {head}
      <div class="pills design-widths" role="radiogroup" aria-label="At">
        {[null, ...widths].map((one) => (
          <button type="button" key={one ?? 'all'} role="radio" aria-checked={at === one} data-at={one ?? 'all'} onClick={() => setAt(one)}>
            {widthLabel(one)}
          </button>
        ))}
      </div>
      <div class="stack design-lines design-keys" data-at={at ?? 'all'}>
        {KEYS_OF[lang].map((name) => (
          <KeyRow key={name} name={name} lang={lang} at={at} keys={keys} widths={widths} tokens={tokens} mayChange={mayChange} onSet={set} />
        ))}
      </div>
      {stray.length > 0 && (
        <div class="design-stray">
          <p class="faint design-note">Not drawn:</p>
          {stray.map((one) => (
            <div class="design-keyed" key={one.key} data-key={one.key}>
              <p class="design-key-wrong" role="note">
                <code>
                  {one.key}: {one.value}
                </code>{' '}
                {one.wrong}
              </p>
              {mayChange && (
                <button type="button" class="ghost" onClick={() => set(one.key, null)}>
                  Take it out
                </button>
              )}
            </div>
          ))}
        </div>
      )}
      {!topic.project && <p class="faint design-note">A page of no project is drawn with the tokens of the site that shows it.</p>}
      {mayChange && missing.length > 0 && (
        <p class="design-note design-scales">
          <span class="faint">The design library has no {missing.map((group) => (group === 'text' ? 'text sizes' : 'colour schemes')).join(' and no ')}. </span>
          <button type="button" class="ghost" onClick={() => void addScales()}>
            Add those that ship
          </button>
          {adding && <span class="faint"> {adding}</span>}
        </p>
      )}
    </>
  );
}

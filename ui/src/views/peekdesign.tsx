// The Design button of a page peeked at in the drawer beside another (card 1218,
// the drawer's own head row; spec 1246: "the same Design button sits in the
// drawer's head row"), where Aa stood. A page's Design panel is its drawer, and
// the drawer is already the page peeked at, so here it opens a floating tool
// panel at the right of the drawer's head (as the owner asked of Aa: a panel,
// not a dropdown) with what can be done there:
//
// - **For you**: the size of the text read in the drawer, here alone
//   (`drawerread.ts`), as the peek's Aa offered; the rest of Aa is the account's,
//   under the page's own Design.
// - **This page**: the page's own rows, its Web page switch, template, width,
//   cover, colours, scheme, typeface and text (`PageRows`), saved as each is
//   changed, live for everyone.
// - **Design it whole** opens the page in a tab of its own with its whole Design
//   panel beside it: blocks, the block chosen, preview and branches.
//
// Pressed again, or Escape, or a press outside it, puts it away.

import { useEffect, useRef, useState } from 'preact/hooks';
import { APPEARANCE } from '../appearance.ts';
import { appearance } from '../appearancekept.ts';
import { chooseDrawerText, drawerText } from '../drawerread.ts';
import type { TopicWhole } from '../topicpage.ts';
import { classes } from '../util.ts';
import { besideBox, Floating } from './offered.tsx';
import { PageRows } from './topicpagetab.tsx';

type Setter = (fields: Record<string, unknown>) => Promise<boolean>;

/** The Design button in a peeked page's head, and the panel it opens. */
export function PeekDesign({ topic, mayChange, set, onWhole }: { topic: TopicWhole; mayChange: boolean; set: Setter; onWhole: () => void }) {
  const [open, setOpen] = useState(false);
  const [said, setSaid] = useState<string | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (event: Event) => {
      if (event instanceof KeyboardEvent) {
        if (event.key !== 'Escape') return;
        event.stopPropagation();
        setOpen(false);
        button.current?.focus();
        return;
      }
      const inside = button.current?.contains(event.target as Node) || panel.current?.contains(event.target as Node);
      if (!inside) setOpen(false);
    };
    window.addEventListener('pointerdown', away);
    window.addEventListener('keydown', away, true);
    return () => {
      window.removeEventListener('pointerdown', away);
      window.removeEventListener('keydown', away, true);
    };
  }, [open]);
  const saving: Setter = async (fields) => {
    setSaid('Saving…');
    const done = await set(fields);
    setSaid(done ? 'Saved, live for everyone' : 'Not saved');
    return done;
  };
  const text = APPEARANCE.find((one) => one.setting === 'text');
  const worn = drawerText.value ?? appearance.value.text;
  return (
    <>
      <button
        ref={button}
        type="button"
        class={classes('ghost design-button', open && 'on')}
        aria-pressed={open}
        aria-haspopup="dialog"
        aria-expanded={open}
        data-tip="Design: the size of its text here, and its look for everyone"
        onClick={() => setOpen(!open)}
      >
        Design
      </button>
      {open && (
        <Floating
          beside={() => {
            const box = button.current?.getBoundingClientRect();
            // Its right edge under the button's, at the right of the drawer's head.
            return box ? { ...besideBox(box, 'under'), left: box.right - (panel.current?.offsetWidth ?? 0), across: undefined } : null;
          }}
          own={panel}
          class="peek-design"
          role="dialog"
          label="Design"
        >
          <div class="peek-design-head">
            <h2>Design</h2>
            <span class={classes('design-saved', said?.startsWith('Saved') && 'is-saved')} aria-live="polite">
              {said ?? ''}
            </span>
          </div>
          <section class="details-group design-part" aria-label="For you" data-part="For you">
            <h3 class="details-group-head design-part-head">
              <span>For you</span>
              <span class="design-whose is-yours">Only you</span>
            </h3>
            <p class="faint design-note">The size of its text here, in the drawer alone.</p>
            {text && (
              <div class="design-line">
                <span class="design-label">{text.label}</span>
                <div class="pills" role="radiogroup" aria-label={text.label}>
                  {text.words.map((one) => (
                    <button type="button" key={one.word} role="radio" aria-checked={worn === one.word} data-appearance={`text=${one.word}`} onClick={() => chooseDrawerText(one.word)}>
                      {one.label}
                    </button>
                  ))}
                </div>
              </div>
            )}
          </section>
          <section class="details-group design-part" aria-label="This page" data-part="This page">
            <h3 class="details-group-head design-part-head">
              <span>This page</span>
              <span class="design-whose is-everyone">Everyone</span>
            </h3>
            <p class="faint design-note">{mayChange ? "The page's own, saved as you change it: everyone sees it here and on its site." : "The page's own: only someone who may write the page changes it."}</p>
            <PageRows topic={topic} mayChange={mayChange} set={saving} place="peek" />
          </section>
          <button
            type="button"
            class="peek-design-whole"
            onClick={() => {
              setOpen(false);
              onWhole();
            }}
          >
            Design it whole
          </button>
          <p class="faint design-note">Opens it in a tab with its whole Design panel: blocks, the block chosen, preview and branches.</p>
        </Floating>
      )}
    </>
  );
}

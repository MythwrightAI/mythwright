// The + at the end of a channel's Tools panel's tabs, and what it opens:
// a box to type in and a list under it, narrowed as it is typed, of what a
// tab of the panel can be. The panel's own tabs not shown, the channel's
// pins the reader hid, and any page of the factory a tab can show: the
// factory's own (Activity, Measurements, the API), and of the projects of
// the workspace the side panel is of each one's page, board, tables and
// their views, libraries, Analytics and the rest; and, once something is
// typed, what the search finds (documents, a wiki's pages, files, projects,
// runs), as the palette asks it (`useSearched`).
//
// A page picked is pinned for the reader alone, in this channel, unless
// they manage the channel and chose For everyone in it. It is all reached
// by the keyboard: the box has it as it opens, Up and Down choose, Enter
// adds, Escape puts it away and gives the + the keyboard back.

import { Fragment } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import type { Channel, Hit } from '../api.ts';
import { held } from '../chosen.ts';
import { addable } from '../context.ts';
import { hashed } from '../kept.ts';
import type { Offer, Pinned, PublicPin } from '../pinned.ts';
import { drawnInPanel, everyoneId, foundPages, mineId, narrowed, pinKey } from '../pinned.ts';
import { workspaces } from '../spaces.ts';
import { collections, hasBoard, projectName, projects } from '../store.ts';
import { giveOwnTab } from '../toolspanel.ts';
import { asOpened } from '../tab.ts';
import type { Tab } from '../tab.ts';
import { hideForMe, managesPins, pinForEveryone, pinForMe } from '../toolspins.ts';
import { useFocus } from '../ui.tsx';
import { classes } from '../util.ts';
import { holdsProject } from '../workspaces.ts';
import { titleOfTab } from './drawtab.ts';
import { useSearched } from './search.tsx';

interface Props {
  channel: Channel;
  /** The panel's own tabs it shows. */
  own: string[];
  /** The channel's pins the reader hid from themselves. */
  hidden: PublicPin[];
  /** The ids of the tabs the panel shows, to show one picked that is there already. */
  shown: string[];
  /** Shows a tab of the panel by its id. */
  onShow: (id: string) => void;
}

export function AddTab(props: Props) {
  const [open, setOpen] = useState(false);
  const plus = useRef<HTMLButtonElement>(null);
  return (
    <div class="menu-anchor tools-add">
      <button
        ref={plus}
        class="ghost icon"
        aria-label="Add a tab"
        title="Add a tab to this panel: one of its own, or any page pinned here"
        aria-haspopup="dialog"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        +
      </button>
      {open && (
        <Picker
          {...props}
          plus={plus.current}
          onClose={(back) => {
            setOpen(false);
            if (back) plus.current?.focus();
          }}
        />
      )}
    </div>
  );
}

/** What a search found that a tab can show. */
function tabOfHit(hit: Hit): Pinned[] {
  const { link } = hit;
  if ((hit.kind === 'document' || hit.kind === 'file') && hit.project && link.path) return [asOpened({ kind: 'file', project: hit.project, path: link.path }) as Pinned];
  if (hit.kind === 'topic' && link.id && link.reply === undefined) return [{ kind: 'topic', id: link.id, title: hit.title }];
  if (hit.kind === 'project' && link.id) return [{ kind: 'project', id: link.id }];
  if (hit.kind === 'run' && link.run) return [{ kind: 'run', id: link.run }];
  return [];
}

/** A page offered: what it is called, and its project, where it is of one. */
function pageOffer(tab: Pinned, group: Offer['group'] = 'pages'): Offer {
  const project = 'project' in tab && typeof tab.project === 'string' ? tab.project : tab.kind === 'project' ? tab.id : null;
  return { id: `${group}:${pinKey(tab)}`, group, title: titleOfTab(tab).title, where: project ? projectName(project) : 'The factory', tab };
}

/** The pages of the factory a tab can show without anything typed: its own, and those of the workspace's projects. */
function pagesOffered(): Offer[] {
  const pages: Pinned[] = [{ kind: 'activity' }, { kind: 'metrics' }, { kind: 'api' }];
  for (const project of projects.value.filter((one) => holdsProject(held.value, one.id, workspaces.value))) {
    const id = project.id;
    pages.push({ kind: 'project', id });
    if (hasBoard(id)) pages.push({ kind: 'board', project: id }, { kind: 'analytics', project: id, name: 'board' });
    for (const table of collections.value[id] ?? []) {
      if (table.name === 'board') continue;
      const kind = table.store === 'documents' ? 'library' : table.store === 'mockups' ? 'mockups' : 'table';
      pages.push({ kind, project: id, name: table.name });
      // Each of its views but the first, which is the table as it opens.
      for (const view of (table.views ?? []).slice(1)) if (view.name) pages.push({ kind, project: id, name: table.name, view: view.name });
      if (kind !== 'mockups') pages.push({ kind: 'analytics', project: id, name: table.name });
    }
    for (const kind of ['pipelines', 'environments', 'blueprints', 'repo', 'design', 'git'] as const) pages.push({ kind, project: id });
  }
  return pages.map((tab) => {
    const offer = pageOffer(tab);
    return tab.view ? { ...offer, title: `${offer.title}: ${tab.view}` } : offer;
  });
}

function Picker({ channel, own, hidden, shown, onShow, onClose, plus }: Props & { plus: HTMLElement | null; onClose: (back: boolean) => void }) {
  const [typed, setTyped] = useState('');
  const shares = managesPins(channel);
  const [everyone, setEveryone] = useState(false);
  const input = useFocus<HTMLInputElement>();
  const box = useRef<HTMLDivElement>(null);
  const { hits } = useSearched(typed.trim().length >= 2 ? typed : '', null);
  const offers = useMemo(() => {
    const ownOffers: Offer[] = addable(own).map((panel) => ({ id: `own:${panel.id}`, group: 'own', title: panel.name, where: panel.says, panel: panel.id }));
    const hiddenOffers: Offer[] = hidden.map((pin) => ({ ...pageOffer(pin.tab, 'hidden'), where: `Pinned for everyone by ${pin.by_name}, hidden from you` }));
    return [...ownOffers, ...hiddenOffers, ...pagesOffered()];
  }, [own, hidden, projects.value, collections.value, held.value]);
  // A page that is a tab of the panel already is not offered again: it is there to be pressed.
  const here = (tab: Pinned) => shown.includes(everyoneId(pinKey(tab))) || shown.includes(mineId(pinKey(tab)));
  const listed = narrowed(
    offers.filter((offer) => offer.group === 'hidden' || !offer.tab || !here(offer.tab)),
    typed,
  );
  const found = foundPages((hits ?? []).flatMap(tabOfHit), listed)
    .filter((tab) => !here(tab))
    .map((tab) => pageOffer(tab, 'found'));
  const all = [...listed, ...found];
  const [chosen, setChosen] = useState(0);
  useEffect(() => setChosen(0), [typed]);
  const at = Math.min(chosen, Math.max(0, all.length - 1));
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }), [at, all.length]);
  // Put away by a press anywhere else.
  useEffect(() => {
    const away = (event: Event) => {
      const target = event.target as Node;
      if (!box.current?.contains(target) && !plus?.contains(target)) onClose(false);
    };
    window.addEventListener('pointerdown', away);
    return () => window.removeEventListener('pointerdown', away);
  }, []);

  const pick = async (offer: Offer) => {
    onClose(true);
    if (offer.panel) {
      giveOwnTab(offer.panel);
      return onShow(offer.panel);
    }
    const tab = offer.tab!;
    const key = pinKey(tab);
    if (offer.group === 'hidden') {
      void hideForMe(channel.id, tab, false);
      return onShow(everyoneId(key));
    }
    // One that is there already, for everybody or for the reader, is shown.
    const there = [everyoneId(key), mineId(key)].find((id) => shown.includes(id));
    if (there && !(everyone && there === mineId(key))) return onShow(there);
    if (everyone && shares) {
      if (await pinForEveryone(channel.id, tab)) onShow(everyoneId(key));
      return;
    }
    void pinForMe(channel.id, tab);
    onShow(mineId(key));
  };
  const onKey = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      return onClose(true);
    }
    if (!all.length) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      setChosen((at + (event.key === 'ArrowDown' ? 1 : all.length - 1)) % all.length);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      void pick(all[at]!);
    }
  };
  const heads: Record<Offer['group'], string> = { own: "The panel's own", hidden: 'Hidden from you', pages: 'Pages', found: 'Found' };
  return (
    <div class="tools-picker" role="dialog" aria-label="Add a tab" ref={box} onKeyDown={onKey}>
      {shares && (
        <div class="tools-for" role="radiogroup" aria-label="Pin a page">
          <button type="button" role="radio" aria-checked={!everyone} class={classes('ghost', !everyone && 'on')} onClick={() => setEveryone(false)} title="Pinned for you alone, in this channel">
            For me
          </button>
          <button type="button" role="radio" aria-checked={everyone} class={classes('ghost', everyone && 'on')} onClick={() => setEveryone(true)} title="Pinned for everybody in this channel, who sees it where they may read it">
            For everyone in {hashed(channel)}
          </button>
        </div>
      )}
      <input
        ref={input}
        class="tools-find"
        role="combobox"
        aria-expanded="true"
        aria-controls="tools-offers"
        aria-activedescendant={all.length ? `tools-offer-${at}` : undefined}
        aria-label="Find a tab to add"
        placeholder="Find a page to pin here"
        value={typed}
        onInput={(event) => setTyped(event.currentTarget.value)}
      />
      <div class="tools-offers" id="tools-offers" role="listbox" aria-label="Tabs to add" ref={list}>
        {all.length === 0 && <p class="faint tools-none">{typed.trim() ? 'Nothing here is called that.' : 'Every tab there is is here already.'}</p>}
        {all.map((offer, index) => {
          const head = index === 0 || all[index - 1]!.group !== offer.group;
          const wide = offer.tab && !drawnInPanel(offer.tab);
          const glyph = offer.tab ? titleOfTab(offer.tab as Tab).glyph : null;
          return (
            <Fragment key={offer.id}>
              {head && (
                <div class="tools-offers-head faint" role="presentation">
                  {heads[offer.group]}
                </div>
              )}
              <div
                id={`tools-offer-${index}`}
                role="option"
                aria-selected={index === at}
                class="tools-offer"
                onMouseMove={() => index !== at && setChosen(index)}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => void pick(offer)}
              >
                <span class="tools-offer-mark faint" aria-hidden="true">
                  {glyph}
                </span>
                <span class="tools-offer-says">
                  <span class="truncate">{offer.title}</span>
                  {offer.where && <span class="faint truncate tools-offer-where">{offer.where}</span>}
                </span>
                {wide && <span class="faint tools-offer-hint">opens in a tab</span>}
              </div>
            </Fragment>
          );
        })}
      </div>
    </div>
  );
}

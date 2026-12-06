// A project's links in the client (`outlinelinks.ts`, `linksheld.ts`): a
// channel or a page of a wiki shown under a project without being the
// project's. Drawn as the channel or page is drawn where it belongs (its `#`
// or lock, the page's own icon) with a small link mark after its name, and
// opening it there; placed, carried and moved in the project's folders as
// anything is (`outline.tsx`), never renamed (it is called what it links to
// is called) and taken out by Remove link, which leaves the channel or page
// as it is.
//
// Linked from a project's or a folder's New… (Link a channel…, Link a
// page…: a picker of what its reader may read, found by typing), from a
// channel's menu and a page's (Show in a project…), and by `mw project
// outline <id> --link channel:<name>`; the daemon refuses one its asker may
// not read in the words it says of one that is not there. Offered only to
// whoever may arrange projects (`projects:write`).
//
// A link to a channel or page deleted for good names nothing anybody may
// read, and is drawn nowhere in the side panel; whoever may arrange the
// project is shown each under Linked here, as what it was (A channel
// deleted for good), with Remove link (`unlinkGone`). The project's outline
// is read again as its page opens and as something is deleted for good.

import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import type { Project } from '../api.ts';
import { outlineFold, projectFold } from '../folds.ts';
import { linkAsked, linkedPages, linksNow } from '../linksheld.ts';
import { thingFold } from '../linemarks.ts';
import { thingsOf } from '../outline.ts';
import { changeOutline, linksGone, outlineOf, readOutline, unlinkGone } from '../outlined.ts';
import { channelOffers, linkedBy, linkKey, offered, pageOffers } from '../outlinelinks.ts';
import type { LinkDrawn, Linked, Offer } from '../outlinelinks.ts';
import { channels, openTab, projects, toast } from '../store.ts';
import type { Tab } from '../store.ts';
import { topics, wantTopics } from '../topicsread.ts';
import { Modal, useEvents, useFocus } from '../ui.tsx';
import { classes } from '../util.ts';
import type { Offered } from './grouped.tsx';
import { Line } from './navtree.tsx';
import { drawnOf, mayArrange, unfolded } from './outline.tsx';
import { FieldIcon } from './pageicon.tsx';
import { signs } from './signs.tsx';

/** What a link opens: the channel, or the page, where it is. */
export const linkTab = (link: LinkDrawn): Tab => (link.linked.kind === 'channel' ? { kind: 'channel', id: link.linked.id } : { kind: 'topic', id: link.linked.id, title: link.label });

/** What a link's line says: an open channel by its name after its `#`, which is its mark; anything else as it is called. */
const lineSaid = (link: LinkDrawn): string => (link.linked.kind === 'channel' && !link.kept ? link.label.slice(1) : link.label);

/** What stands where a line's mark is: a channel's `#` or lock, a page's own icon. */
function LinkIcon({ link }: { link: LinkDrawn }) {
  if (link.linked.kind === 'page') return <FieldIcon said={link.icon} size={14} />;
  return link.kept ? <span class="kept-lock">{signs.lock(13)}</span> : <>#</>;
}

/** The small mark after a link's name that tells it from what is the project's own. */
export const LinkMark = () => (
  <span class="link-mark" role="img" aria-label="link" title="A link: it belongs elsewhere, and opens where it is">
    {signs.link(11)}
  </span>
);

/**
 * A link's line under a project: drawn as what it links to is, its name opening it where it is. A page that holds pages
 * its reader may read folds them (`children`, drawn as the Pages panel draws them), its fold kept as any line's of the
 * project is; a channel, and a page that holds none, is a leaf, with no toggle.
 */
export function LinkLine({ project, thing, more, children }: { project: string; thing: string; more: ComponentChildren; children?: ComponentChildren }) {
  const link = linksNow(project).find((one) => one.key === thing);
  if (!link) return null;
  const folds = link.linked.kind === 'page' && linkedPages(link.linked.id).length > 0;
  return (
    <Line
      at={folds ? thingFold(project, thing) : undefined}
      place={thing}
      own={{ 'data-link': thing }}
      mark={{ glyph: '#' }}
      icon={<LinkIcon link={link} />}
      label={lineSaid(link)}
      tab={linkTab(link)}
      title={`${link.label}: linked here, and kept where it belongs`}
      after={<LinkMark />}
      more={more}
    >
      {folds && children}
    </Line>
  );
}

/** What a link's menu is called, and its toast says: what it links to is called. */
export const linkCalled = (project: string, thing: string): string => linksNow(project).find((one) => one.key === thing)?.label ?? 'Link';

/** Shows `linked` under `project`, in the folder `into` (the top, where nothing), unfolded where it lands; what the daemon refuses is thrown in its sentence. */
export async function linkTo(project: Project, linked: Linked, into: string | null): Promise<void> {
  const drawn = drawnOf(project);
  await changeOutline(project.id, { op: 'put', node: linkKey(linked), into }, drawn.listed);
  unfolded(projectFold(project.id), ...(into ? [outlineFold(project.id, into)] : []));
}

/** Whether `project` shows `linked` already. */
const shows = (project: string, linked: Linked): boolean => thingsOf(outlineOf(project)?.items ?? []).includes(linkKey(linked));

/**
 * The line of a channel's or a page's menu that shows it under a project
 * too, for whoever may arrange projects: beside it each project, by name,
 * one that shows it already marked.
 */
export function showInProject(linked: Linked, called: string): Offered[] {
  if (!mayArrange()) return [];
  const listed = [...projects.value].sort((a, b) => a.name.localeCompare(b.name));
  if (listed.length === 0) return [];
  const sub = listed.map(
    (project): Offered => ({
      label: project.name,
      chosen: shows(project.id, linked),
      closed: shows(project.id, linked) ? 'It is shown there already' : undefined,
      act: () =>
        void linkTo(project, linked, null).then(
          () => toast(`${called} is shown under ${project.name} too: it stays where it belongs.`),
          (refused: unknown) => toast(said(refused), true),
        ),
    }),
  );
  return [{ label: 'Show in a project…', mark: signs.link(), sub, act: () => {} }];
}

/** What the daemon said, as a page says it: without the marks a terminal reads commands by. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

/** The picker a project's New… opens, while it is open: drawn once, by the frame. */
export function LinkAsked() {
  const now = linkAsked.value;
  if (!now) return null;
  return <LinkPicker key={`${now.project}-${now.kind}-${now.into ?? ''}`} {...now} onClose={() => (linkAsked.value = null)} />;
}

/** Finds a channel or page by what is typed, and links the one chosen (pressed, or Enter on the one marked). */
function LinkPicker({ project, into, kind, onClose }: { project: string; into: string | null; kind: 'channel' | 'page'; onClose: () => void }) {
  const [typed, setTyped] = useState('');
  const [marked, setMarked] = useState(0);
  const [wrong, setWrong] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const box = useFocus<HTMLInputElement>();
  useEffect(() => {
    if (kind === 'page') wantTopics();
  }, [kind]);
  const has = projects.value.find((one) => one.id === project);
  if (!has) return null;
  const offers = kind === 'channel' ? channelOffers(channels.value) : pageOffers(topics.value);
  const shown = offered(offers, typed, thingsOf(outlineOf(project)?.items ?? []));
  const at = Math.min(marked, Math.max(0, shown.length - 1));
  const folder = into ? findFolderName(has, into) : null;
  const pick = async (offer: Offer | undefined) => {
    if (!offer || busy) return;
    setBusy(true);
    setWrong(null);
    try {
      await linkTo(has, offer.linked, into);
      onClose();
    } catch (refused) {
      setBusy(false);
      setWrong(said(refused));
    }
  };
  const keys = (event: KeyboardEvent) => {
    if (event.key === 'ArrowDown') setMarked(Math.min(shown.length - 1, at + 1));
    else if (event.key === 'ArrowUp') setMarked(Math.max(0, at - 1));
    else if (event.key === 'Enter') void pick(shown[at]);
    else return;
    event.preventDefault();
  };
  const what = kind === 'channel' ? 'channel' : 'page';
  return (
    <Modal onClose={onClose} class="link-picker">
      <h2>
        Link a {what} to {folder ?? has.name}
      </h2>
      <p class="faint link-says">It is shown under {has.name} and opens where it is: it stays where it belongs, and who may read it is as it was.</p>
      <input
        ref={box}
        type="search"
        class="link-find"
        aria-label={`Find a ${what}`}
        aria-controls="link-offers"
        aria-activedescendant={shown[at] ? `link-offer-${at}` : undefined}
        placeholder={`Find a ${what}`}
        value={typed}
        onInput={(event) => {
          setTyped(event.currentTarget.value);
          setMarked(0);
          setWrong(null);
        }}
        onKeyDown={keys}
      />
      <div id="link-offers" role="listbox" aria-label={kind === 'channel' ? 'Channels' : 'Pages'} class="link-offers">
        {shown.map((offer, index) => (
          <button
            key={linkKey(offer.linked)}
            id={`link-offer-${index}`}
            type="button"
            role="option"
            tabIndex={-1}
            aria-selected={index === at}
            data-offer={linkKey(offer.linked)}
            class={classes('link-offer', index === at && 'marked')}
            disabled={busy}
            onMouseEnter={() => setMarked(index)}
            onClick={() => void pick(offer)}
          >
            <span class="glyph" aria-hidden="true">
              {offer.linked.kind === 'page' ? <FieldIcon said={offer.icon} size={14} /> : offer.kept ? <span class="kept-lock">{signs.lock(13)}</span> : '#'}
            </span>
            <span class="truncate">{offer.kept || offer.linked.kind === 'page' ? offer.label : offer.label.slice(1)}</span>
          </button>
        ))}
        {shown.length === 0 && <p class="faint link-none">{typed.trim() ? `No ${what} you may read has all of “${typed.trim()}”, or each is shown here already.` : `Every ${what} you may read is shown here already.`}</p>}
      </div>
      {wrong && (
        <p role="alert" class="kept-wrong">
          {wrong}
        </p>
      )}
      <div class="row" style="justify-content:flex-end">
        <button type="button" onClick={onClose}>
          Cancel
        </button>
      </div>
    </Modal>
  );
}

/** What the folder `id` of a project's outline is called, as it is drawn. */
function findFolderName(project: Project, id: string): string | null {
  const walk = (items: ReturnType<typeof drawnOf>['laid']): string | null => {
    for (const one of items) {
      if (!('folder' in one)) continue;
      if (one.folder === id) return one.name;
      const found = walk(one.items);
      if (found) return found;
    }
    return null;
  };
  return walk(drawnOf(project).laid);
}

/** The links of a project on its page, under its tiles, each marked as a link and opening where it is, and those to what was deleted for good with Remove link: nothing where it has none. */
export function LinkedHere({ project }: { project: string }) {
  // Read as the page opens, and again as something is deleted for good: nothing says which projects linked it.
  useEffect(() => void readOutline(project), [project]);
  useEvents(['trash.gone', 'channel.removed'], () => void readOutline(project), [project]);
  const [removing, setRemoving] = useState<string | null>(null);
  const links = linksNow(project);
  const gone = mayArrange() ? (linksGone.value[project] ?? []) : [];
  if (links.length === 0 && gone.length === 0) return null;
  const remove = async (key: string) => {
    setRemoving(key);
    try {
      await unlinkGone(project, key);
      toast('The link is removed.');
    } catch (refused) {
      toast(said(refused), true);
    } finally {
      setRemoving(null);
    }
  };
  return (
    <div class="panel linked-here">
      <div class="panel-head">
        <h2>Linked here</h2>
        <span class="muted">channels and pages that belong elsewhere, shown under it</span>
      </div>
      <div class="linked-lines">
        {links.map((link) => (
          <button key={link.key} type="button" class="ghost linked-line" data-link={link.key} onClick={() => openTab(linkTab(link))}>
            <span class="glyph" aria-hidden="true">
              <LinkIcon link={link} />
            </span>
            <span class="truncate">{lineSaid(link)}</span>
            <LinkMark />
          </button>
        ))}
        {gone.map((key) => (
          <span key={key} class="linked-line linked-gone" data-link={key} title="What it linked to was deleted for good: the link shows nothing, and is yours to remove">
            <span class="glyph" aria-hidden="true">
              {linkedBy(key)?.kind === 'page' ? <FieldIcon said={null} size={14} /> : '#'}
            </span>
            <span class="truncate faint">{linkedBy(key)?.kind === 'page' ? 'A page deleted for good' : 'A channel deleted for good'}</span>
            <button type="button" class="ghost linked-remove" disabled={removing !== null} onClick={() => void remove(key)}>
              Remove link
            </button>
          </span>
        ))}
      </div>
    </div>
  );
}

// Move to… of a wiki's page: a small dialog with a box, and
// under it where the page could go, as `movesFor` says (`wikis.ts`): the
// top, where it is a wiki of its own, and every page of its own project's
// (or workspace's) wikis at its depth, narrowed by what is typed, the page itself and what
// is under it not offered, and where it is now marked and nothing to
// press. Pressed, it is one move to the end of that page. A list of every
// page is too long for a menu beside a line once a wiki has some hundreds,
// so it is a dialog with a box.
//
// A page may be given to another owner too, with every page under it (card
// 905): its workspace, another project of it, or another workspace, each a
// line under a heading (`ownersFor`), never the one it is of; a page under
// another comes out from under it there. Pressing one asks the question a
// project's move asks (`MoveTo` of `spaces.tsx`), which says what goes with
// it. Moving a page never gives it another owner by itself: a page of
// another owner is never offered above. What the daemon refuses is said in
// its sentence, with the dialog staying.

import { useState } from 'preact/hooks';
import { says, wordsOf } from '../matching.ts';
import { documentFoldsMoved, TOPICS } from '../folds.ts';
import { workspaces } from '../spaces.ts';
import { closeTab, openTab, projects, tabKey, tabs, turned, turnedTo } from '../store.ts';
import { lineOf, whereSaid } from '../topicpage.ts';
import type { TopicLine } from '../topicpage.ts';
import { readTopics, topics, topicsApi } from '../topicsread.ts';
import { Modal, useFocus } from '../ui.tsx';
import { documentMovesFor, libraryMovesFor, movesFor, ownersFor, subtreeOf, wikiQuestion } from '../wikis.ts';
import { isShelved, libraryPageOf } from '../shelf.ts';
import type { Move, Owner } from '../wikis.ts';
import { spaceOfTopic } from '../workspaces.ts';
import { unfolded } from './outline.tsx';
import { askMoving } from './spaces.tsx';
import { mayMakeTopic, topicsListedNow } from './topics.tsx';

/** What the daemon said, as a page says it: without the marks a terminal reads commands by. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

/** What the top is said as among the places a page could go. */
const TOP = 'A wiki of its own';

/** What the top is said as for a library: back with the libraries, after the wikis (card 1474). */
const WITH_LIBRARIES = 'With the libraries';

/**
 * A document moved is its file moved (card 735): a tab open on it follows it there, and so do its folds and those of
 * the pages under it, whose ids changed with it. `folds` is what was unfolded before it was moved: since then the pages
 * were read, and the folds of ids that are no page's let go of.
 */
export function followMoved(was: TopicLine | undefined, moved: TopicLine, folds: ReadonlySet<string>): void {
  if (was?.kind !== 'document' || !was.project || !was.file || !moved.file || moved.file === was.file) return;
  const open = documentFoldsMoved(folds, was.id, moved.id);
  if (open.length > 0) turnedTo(new Set([...turned.value, ...open]));
  const old = tabKey({ kind: 'file', project: was.project, path: was.file });
  if (!tabs.value.some((open) => tabKey(open) === old)) return;
  openTab({ kind: 'file', project: was.project, path: moved.file });
  closeTab(old, true);
}

export function WikiMoved({ page, onClose }: { page: TopicLine; onClose: () => void }) {
  const [typed, setTyped] = useState('');
  const [wrong, setWrong] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const input = useFocus<HTMLInputElement>();
  const { tree, listed } = topicsListedNow();
  const titleOf = (id: string) => topics.value.find((one) => one.id === id)?.title ?? id;
  const words = wordsOf(typed);
  // A library's document goes under a page of its library alone, which moves its file there (`topics::carried`).
  const library = page.kind === 'document' && page.project && page.library ? libraryPageOf(topics.value, page.project, page.library) : null;
  // A wiki's page goes into no library, which the daemon would refuse: none is offered.
  const shelved = new Set(topics.value.filter(isShelved).map((one) => one.id));
  // A library goes under any page of the wikis listed here, or back with the libraries (card 1474).
  const placing = page.kind === 'library';
  const top = placing ? WITH_LIBRARIES : TOP;
  const moves = library
    ? documentMovesFor(tree, page.id, library)
    : placing
      ? libraryMovesFor(tree, page.id, listed.map((one) => one.line.id)).filter((move) => move.kind === 'top' || !shelved.has(move.id))
      : movesFor(tree, page.id).filter((move) => move.kind === 'top' || !shelved.has(move.id));
  const offered = moves.filter((move) => words.length === 0 || says(words, [move.kind === 'top' ? top : titleOf(move.id)]));
  const wiki = (tree.above.get(page.id) ?? null) === null;
  const under = Math.max(0, subtreeOf(tree, page.id).length - 1);
  const space = spaceOfTopic(page, workspaces.value, projects.value);
  // A library's document is its project's file, and goes to no other owner; and only whoever may write pages gives
  // one to another owner (`place`), so whoever may only arrange them is offered none (card 905, B1b).
  const elsewhere = library || shelved.has(page.id) || !mayMakeTopic() ? [] : ownersFor(page, space, workspaces.value, projects.value).filter((one) => words.length === 0 || says(words, [one.name]));
  const above = wiki ? null : titleOf(tree.above.get(page.id) ?? '');
  const go = async (move: Move) => {
    if (move.here || busy) return;
    setBusy(true);
    setWrong(null);
    const folds = turned.peek();
    try {
      const into = move.kind === 'top' ? null : move.id;
      const moved = lineOf(await topicsApi.move(page.id, into, null));
      await readTopics();
      followMoved(page, moved, folds);
      // Where it went is unfolded, so that it is in view there.
      if (into) unfolded(TOPICS.page(into));
      onClose();
    } catch (refused) {
      setBusy(false);
      setWrong(said(refused));
    }
  };
  const toOwner = (owner: Owner) => {
    onClose();
    askMoving(wikiQuestion(page.title, under, owner.name, whereSaid(page, projects.value), above), async () => {
      await topicsApi.place(page.id, owner.kind === 'project' ? { project: owner.id } : { workspace: owner.id });
      await readTopics();
    });
  };
  const first = offered.find((move) => !move.here);
  return (
    <Modal onClose={onClose}>
      <h2>Move {page.title} to…</h2>
      <div class="stack wiki-moved">
        <input
          ref={input}
          type="search"
          aria-label="Find a page"
          placeholder="Find a page"
          value={typed}
          onInput={(event) => {
            setTyped(event.currentTarget.value);
            setWrong(null);
          }}
          onKeyDown={(event) => {
            // Enter takes the first place offered.
            if (event.key === 'Enter' && first) {
              event.preventDefault();
              void go(first);
            }
          }}
        />
        <div class="wiki-moves">
          {offered.map((move) => (
            <button
              key={move.kind === 'top' ? 'top' : move.id}
              type="button"
             
              class="wiki-move"
              style={move.kind === 'page' ? `--depth:${move.depth}` : undefined}
              aria-current={move.here || undefined}
              aria-disabled={move.here || busy || undefined}
              title={move.here ? 'It is here already' : undefined}
              onClick={() => void go(move)}
            >
              <span class="truncate">{move.kind === 'top' ? top : titleOf(move.id)}</span>
              {move.here && <span class="nav-hint">here now</span>}
            </button>
          ))}
          {elsewhere.length > 0 && <p class="faint wiki-moves-head">Another project or workspace{under === 1 ? ', with the page under it' : under > 1 ? `, with the ${under} pages under it` : ''}</p>}
          {elsewhere.map((owner) => (
            <button key={`${owner.kind}-${owner.id}`} type="button" class="wiki-move wiki-owner" onClick={() => toOwner(owner)}>
              <span class="truncate">{owner.name}</span>
              <span class="nav-hint">{owner.kind}</span>
            </button>
          ))}
          {offered.length === 0 && elsewhere.length === 0 && <p class="faint">Nothing here says “{typed.trim()}”.</p>}
        </div>
        {wrong && (
          <p role="alert" class="kept-wrong">
            {wrong}
          </p>
        )}
        <div class="row modal-foot" style="justify-content:flex-end">
          <button type="button" onClick={onClose}>
            Cancel
          </button>
        </div>
      </div>
    </Modal>
  );
}

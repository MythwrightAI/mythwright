// The Design panel's *Branches* (card 1221, the page builder's P7; spec 1246 q8): concepts of a page, each a page
// beside it with a name ("Calm", "Bold"), made from the page or from another branch, a copy of its text and settings.
// Each has its own live editing, history and Trash, and is in no tree, route or search (`topics::branched`).
//
// The part lists the page and its branches, the one open here marked. **Make** names one and makes it from the one
// chosen (the one open here, unless another is). Each is opened in place, or **Beside** the one open here, in the same
// view (`pagesbeside.ts`): two editors, each of its own page, so each hears only the asks named by its own page's id
// (`write/blockkeyed.ts`). **Choose…** makes a branch's text and settings the page's, as one revision of the page that
// names it; the others are kept or sent to the Trash, as asked.
//
// `BranchStrip` is what a page says of its branches over its words: a branch, whose it is; a page, the branches it
// has, each opened beside it by a press.

import { useEffect, useState } from 'preact/hooks';
import { hrefOf } from '../address.ts';
import { besides, showBeside } from '../pagesbeside.ts';
import { attempt, openTab } from '../store.ts';
import type { TopicWhole } from '../topicpage.ts';
import { readTopics, topicsApi } from '../topicsread.ts';
import type { BranchLine } from '../topicsread.ts';
import { useEvents } from '../ui.tsx';
import { classes } from '../util.ts';

/** A page and its branches as the part reads them. */
interface Read {
  page: { id: string; title: string };
  branches: BranchLine[];
}

/** The page of `topic` (itself, or the page it is a branch of) and its branches, read again as anything is said of them. */
function useBranches(topic: TopicWhole): [Read | null, () => Promise<void>] {
  const page = topic.branch?.of ?? topic.id;
  const [read, setRead] = useState<Read | null>(null);
  const again = async () => {
    try {
      const got = await topicsApi.branches(page);
      const title = typeof got.page.data?.title === 'string' ? got.page.data.title : page;
      setRead({ page: { id: got.page.id, title }, branches: got.branches });
    } catch {
      setRead(null);
    }
  };
  useEffect(() => void again(), [page]);
  const ids = [page, ...(read?.branches.map((one) => one.id) ?? [])];
  useEvents(
    ['topic.branched', 'topic.chosen', 'record.removed', 'record.restored', 'record.created'],
    (event) => {
      const data = (event.data ?? {}) as Record<string, unknown>;
      const of = typeof data.record === 'string' ? data.record : typeof data.id === 'string' ? data.id : null;
      if (event.topic.startsWith('record.') && event.topic !== 'record.removed' && !(of && ids.includes(of))) return;
      void again();
    },
    [ids.join(' ')],
  );
  return [read, again];
}

/** The Branches part: the page and its branches, made, opened, put beside and chosen. */
export function DesignBranches({ topic, mayChange, onSaid }: { topic: TopicWhole; mayChange: boolean; onSaid: (said: string) => void }) {
  const [read, again] = useBranches(topic);
  const [name, setName] = useState('');
  const [from, setFrom] = useState<string | null>(null);
  const [choosing, setChoosing] = useState<string | null>(null);
  const [trashOthers, setTrashOthers] = useState(false);
  if (!read) return <p class="faint design-note">Reading its branches</p>;
  const pageId = read.page.id;
  const beside = besides.value[topic.id] ?? null;
  const lines = [{ id: pageId, name: 'The page', title: read.page.title, page: true }, ...read.branches.map((one) => ({ ...one, page: false }))];
  const made = from ?? topic.id;
  const make = async () => {
    const said = name.trim();
    if (!said) return;
    const done = await attempt(() => topicsApi.branch(pageId, said, made === pageId ? null : made));
    if (done === undefined) return;
    setName('');
    onSaid(`Made the branch ${said}`);
    void again();
  };
  const choose = async (branch: BranchLine) => {
    const done = await attempt(() => topicsApi.choose(pageId, branch.id, trashOthers));
    if (done === undefined) return;
    setChoosing(null);
    onSaid(done.changed ? `Chose ${branch.name}: it is the page now, live for everyone` : `The page says what ${branch.name} says already`);
    void readTopics();
    void again();
  };
  return (
    <div class="design-branches" role="group" aria-label="Branches">
      <ul class="design-branch-list">
        {lines.map((one) => {
          const here = one.id === topic.id;
          return (
            <li key={one.id} class={classes('design-branch', here && 'is-here', beside === one.id && 'is-beside')} data-branch={one.page ? 'page' : one.name}>
              <span class="design-branch-name" title={one.page ? 'The page itself, on its site and in its tree' : `A branch of ${read.page.title}`}>
                {one.name}
              </span>
              {here ? (
                <span class="faint design-branch-here">Open here</span>
              ) : (
                <>
                  <button type="button" class="ghost" onClick={() => openTab({ kind: 'topic', id: one.id, title: one.page ? one.title : `${one.title} · ${one.name}` })}>
                    Open
                  </button>
                  <button type="button" class={classes('ghost', beside === one.id && 'on')} aria-pressed={beside === one.id} onClick={() => showBeside(topic.id, beside === one.id ? null : one.id)}>
                    Beside
                  </button>
                </>
              )}
              {!one.page && mayChange && (
                <button type="button" class="ghost design-branch-choose" onClick={() => setChoosing(choosing === one.id ? null : one.id)}>
                  Choose…
                </button>
              )}
              {choosing === one.id && (
                <div class="design-branch-ask" role="dialog" aria-label={`Choose ${one.name}`}>
                  <p class="design-note">Make {one.name}'s text and settings the page's? Its history will name {one.name}.</p>
                  {read.branches.length > 1 && (
                    <div class="pills" role="radiogroup" aria-label="The other branches">
                      <button type="button" role="radio" aria-checked={!trashOthers} onClick={() => setTrashOthers(false)}>
                        Keep the others
                      </button>
                      <button type="button" role="radio" aria-checked={trashOthers} onClick={() => setTrashOthers(true)}>
                        Send the others to the Trash
                      </button>
                    </div>
                  )}
                  <div class="design-branch-acts">
                    <button type="button" class="primary" onClick={() => void choose(one)}>
                      Choose {one.name}
                    </button>
                    <button type="button" class="ghost" onClick={() => setChoosing(null)}>
                      Cancel
                    </button>
                  </div>
                </div>
              )}
            </li>
          );
        })}
      </ul>
      {read.branches.length === 0 && <p class="faint design-note">No branches yet: make one to try a concept of the page beside it.</p>}
      {mayChange ? (
        <form
          class="design-branch-make"
          onSubmit={(event) => {
            event.preventDefault();
            void make();
          }}
        >
          <input type="text" aria-label="The new branch's name" placeholder="Calm" value={name} maxLength={60} onInput={(event) => setName((event.target as HTMLInputElement).value)} />
          <select aria-label="Made from" value={made} onChange={(event) => setFrom((event.target as HTMLSelectElement).value)}>
            {lines.map((one) => (
              <option key={one.id} value={one.id}>
                {one.page ? 'From the page' : `From ${one.name}`}
              </option>
            ))}
          </select>
          <button type="submit" disabled={name.trim() === ''}>
            Make
          </button>
        </form>
      ) : (
        <p class="faint design-note">Only someone who may write the page makes or chooses a branch.</p>
      )}
    </div>
  );
}

/** What a page says of its branches over its words: a branch, whose it is and its name; a page, its branches, each opened beside it. */
export function BranchStrip({ topic, branches, onDesign }: { topic: TopicWhole; branches: BranchLine[]; onDesign: () => void }) {
  if (topic.branch) {
    return (
      <div class="branch-strip is-branch" role="note" data-branch-of={topic.branch.of}>
        <span>
          A branch of{' '}
          <a class="page-link" href={hrefOf({ kind: 'topic', id: topic.branch.of })} data-topic={topic.branch.of}>
            {topic.title}
          </a>
          , called <strong>{topic.branch.name}</strong>: in no tree and on no site until it is chosen.
        </span>
        <button type="button" class="ghost" onClick={onDesign}>
          Branches
        </button>
      </div>
    );
  }
  if (branches.length === 0) return null;
  const beside = besides.value[topic.id] ?? null;
  return (
    <div class="branch-strip" role="note">
      <span class="faint">{branches.length === 1 ? '1 branch:' : `${branches.length} branches:`}</span>
      {branches.map((one) => (
        <button type="button" key={one.id} class={classes('ghost', beside === one.id && 'on')} aria-pressed={beside === one.id} title={`${one.name}, beside the page`} onClick={() => showBeside(topic.id, beside === one.id ? null : one.id)}>
          {one.name}
        </button>
      ))}
    </div>
  );
}

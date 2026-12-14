// A card's form: what a card is called, what it says and holds, where it stands, what was said on it and what
// it offers to be pressed. It is the one form of a card, drawn wherever a card is opened: in the drawer beside
// its board (`board.tsx`), and in the Tools panel beside a channel (`context.tsx`), which reads what the form
// has to know of the board for itself (`useAbout`).

import { StampsDetails } from './stamped.tsx';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Board, Item } from '../api.ts';
import { coalesce } from '../events.ts';
import { covers } from '../holds.ts';
import { agents, attempt, draftOf, keepDraft, me, speaker } from '../store.ts';
import { commentsOnWay } from '../onway.ts';
import { wordsBack } from '../sending.ts';
import { Refused, useSender } from './sendingbox.tsx';
import { leftFor } from '../left.ts';
import type { Filled } from '../newcard.ts';
import { RENAMING, asks, extras, flagColumn, inUse, names, planned, renames, sentBack, waitsFor } from '../table.ts';
import { namesPages } from '../pagerelation.ts';
import type { Collection } from '../api.ts';
import type { Field, Named, Row } from '../table.ts';
import { RELEASE } from '../releasing.ts';
import { parentsOf } from '../kinds.ts';
import { useEvents } from '../ui.tsx';
import { saidDeleted } from './trash.tsx';
import { ago } from '../util.ts';
import { addedBy, asker, questionOf, waitingOn } from '../journey.ts';
import { useReview } from './cardreview.tsx';
import { blockersOf, dependsOf } from '../blocked.ts';
import { moveBlocked } from './blockedask.tsx';
import { CardProcess, PROCESS } from './cardprocess.tsx';
import { POLICY } from '../cardreview.ts';
import { closingSent } from '../closing.ts';
import { CardRows } from './cardrows.tsx';
import { CardTabs } from './cardtabs.tsx';
import { ownTab, PROCESS_TAB } from '../cardtabs.ts';
import { CardTalk } from './cardtalk.tsx';
import { answerIn } from '../cardasked.ts';
import { CardInputs } from './cardinputs.tsx';
import { CardMembersField } from './cardmembers.tsx';
import { CardParts } from './cardkind.tsx';
import { AcrossBlocking, useAcross } from './crossblocking.tsx';
import { acrossKnown } from '../crossboard.ts';
import { openNamed } from './relation.tsx';
import { usePagesNamed } from './others.ts';
import { HeldNow } from './holding.tsx';
import { CardHere } from './present.tsx';
import { useJourney } from './journey.tsx';
import { TagBox } from './tagbox.tsx';
import { SendBack, useStages } from './sendback.tsx';
import { backTo } from '../sentback.ts';
import { WaitingOnYou, WorkChanges, useWorked } from './cardwork.tsx';
import { HandedBack } from './handback.tsx';
import { among } from '../cardactions.ts';
import type { Action } from '../cardactions.ts';
import { CardActions } from './cardactions.tsx';
import { useBeside } from './sits.tsx';
import { useKept } from './returned.tsx';
import { sayViewed } from '../analytics.ts';

/** What a card holds of how it is worked (its own review policy and asks), which is its own and not among what else its board keeps. */
/** The tab of how a card is worked, which stands right after Details: called as the client's words say. */
const STAGES = ownTab(PROCESS_TAB);

const ownCell = (item: Item, name: string): unknown => (PROCESS.includes(name) ? (item as unknown as Record<string, unknown>)[name] : undefined);

/** A card as a row of the table it is in. */
export const rowOf = (item: Item): Row => ({
  id: item.id,
  number: item.number,
  // What else its board keeps of it first: a card's own are what they are.
  data: { ...item.more, ...Object.fromEntries(POLICY.map((name) => [name, ownCell(item, name) ?? null])), title: item.title, body: item.body, status: item.status, assignee: item.assignee, labels: item.labels, due: item.due ?? null },
  position: item.position,
  created: item.created,
  updated: item.updated,
  created_by: item.created_by,
  edited: item.edited ?? null,
  edited_by: item.edited_by ?? null,
});

/** What a card's form has to know of its board: its columns, and what else the board keeps of a card. */
export interface About {
  columns: string[];
  /** The board keeps a day for a card. */
  dated: boolean;
  /** The fields its blueprint declared beyond a card's own, each changed by what its kind is changed with. */
  extras: Field[];
  people: { value: string; name: string }[];
  others: Named;
  /** The rows of the project's `stages`, where it has a fleet: which says where a card that is sent back goes. */
  stages: Row[] | null;
  /** What a column offers to be pressed on a card there (`cardactions.ts`). */
  actions: Action[];
  /** The labels there are to pick: those its table declared, then those already on its cards (`inUse`). */
  labels: string[];
  /** What each card of the board is part of, by id, of those in hand and those it left out (`parentsOf`): a circle of parts is said. */
  parents?: Record<string, string>;
}

/** What a card's form is told of the board it is on. */
export function aboutOf(board: Board, fields: Field[], others: Named, stages: Row[] | null, actions: Action[]): About {
  const rows = board.items.map(rowOf);
  return {
    stages,
    actions,
    columns: board.columns,
    dated: fields.some((field) => field.name === 'due' && field.kind === 'date'),
    extras: extras(fields),
    people: agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name })),
    others: { ...others, board: { fields, rows } },
    labels: inUse(fields, 'labels', rows),
    parents: parentsOf(board.items, board.rest),
  };
}

/**
 * What is asked on a card and not yet answered, as it is now. The form is
 * of the card as it was when it was opened; this is read again whenever
 * the card is changed, so that a question that has just been answered
 * leaves, and one that has just been asked arrives.
 */
function useQuestion(item: Item): string {
  const [question, setQuestion] = useState(asks(item.more));
  useEvents(
    ['board.item.updated'],
    (event) => {
      if (event.data?.id !== item.id) return;
      void api.record(item.id).then(
        (card) => setQuestion(asks(card.data)),
        () => undefined,
      );
    },
    [item.id],
  );
  return question;
}

/**
 * A card's form, wherever a card is opened: in the drawer beside its board, and in the Tools panel beside a
 * channel. `onDone` is what is done once it is saved, deleted or sent back (the drawer put away; the panel
 * back at its board). Each part is drawn as far as whoever reads it may see and change it: what changing a
 * card takes (`board:write`), and what a field's table says giving it a value takes beside, is asked of what
 * they hold, and a part they may not change is shown and closed; one they may not read is not drawn.
 */
export function CardForm({ item, about: given, at, onChanged, onDone }: { item: Item; about: About; at?: number; onChanged: () => void; onDone: () => void }) {
  const about = useFilled(given, item.project);
  const { columns, dated } = about;
  // Opened, it was looked at: once a half hour is all that is kept of it (`analytics.ts`).
  useEffect(() => sayViewed(item.project, 'board', item.id), [item.id]);
  const held = me.value?.principal.scopes ?? [];
  const changes = covers(held, 'board:write');
  // What is written in the form is kept by the tab it was opened beside, with the drawer: given back, it is as it was left.
  const [due, setDue] = useKept(`card.due:${item.id}`, item.due ?? '');
  // Where it stands. A card is carried from column to column with a mouse;
  // a finger cannot carry one, so it is also said here, for either.
  const [status, setStatus] = useKept(`card.status:${item.id}`, item.status);
  const [title, setTitle] = useKept(`card.title:${item.id}`, item.title);
  const [body, setBody] = useKept(`card.body:${item.id}`, item.body);
  // A label at a time, so that one may hold a comma.
  const [labels, setLabels] = useKept<string[]>(`card.labels:${item.id}`, item.labels);
  // What else its board keeps of it: only what was changed here, so that
  // saving the form says nothing of a field nobody touched.
  const [more, setMore] = useKept<Record<string, unknown>>(`card.more:${item.id}`, {});
  const [assignee, setAssignee] = useKept(`card.assignee:${item.id}`, item.assignee ?? '');
  // What its inputs say back, a change at a time (`cardinputs.tsx`): each is kept under its own name.
  const fill = (change: Partial<Filled>) => {
    if (change.title !== undefined) setTitle(change.title);
    if (change.body !== undefined) setBody(change.body);
    if (change.labels !== undefined) setLabels(change.labels);
    if (change.status !== undefined) setStatus(change.status);
    if (change.assignee !== undefined) setAssignee(change.assignee);
    if (change.due !== undefined) setDue(change.due);
    if (change.more !== undefined) setMore(change.more);
  };
  // What has happened to the card and what was said on it; and what it
  // is waiting on an answer to, if anything, which the card says itself
  // and its history says whose.
  const lines = useJourney(item.id);
  const added = addedBy(lines, speaker.value?.name ?? null);
  const question = useQuestion(item);
  // What its review is under: said in its Stages tab, and in each review field it leaves empty.
  const review = useReview(item.id, item.project);
  const asked = question ? { who: lines ? asker(lines) : null, words: question } : null;
  // Whether its round left it for a person, and why: what its row keeps, said and not filled in.
  const left = leftFor(item.more?.again, item.moved, item.more?.taken);
  // What its work changed on its branch, read as a pull request is (`cardwork.tsx`); and whether it waits on a person
  // to pass it or send it back where it is: nobody of its stage's role to look at it, or left there for a person.
  const worked = useWorked(item.id);
  const waiting = changes && review !== null && (review.person === true || (left !== null && review.column === item.status)) && Boolean(review.pass);
  // What is being said on the card is kept like what is wrong with it.
  const unsaid = `say:${item.id}`;
  const [saying, setSaying] = useState(draftOf(unsaid)?.text ?? '');
  // Whether it is marked public: it is not unless whoever says it turns
  // that on, and it is off again for the next thing said. It is kept with
  // the words, so that words written to be public do not go private, or
  // the other way, for having looked at another tab meanwhile.
  const [open, setOpen] = useState(draftOf(unsaid)?.public === true);
  const keep = (text: string, marked: boolean) => keepDraft(unsaid, text.trim() ? { text, base: '', public: marked } : null);
  const write = (text: string) => {
    setSaying(text);
    keep(text, open);
  };
  const mark = (marked: boolean) => {
    setOpen(marked);
    keep(saying, marked);
  };
  // Drawn where it lands at once, faint, and the box emptied; refused, its words and its mark back (`onway.ts`).
  const sender = useSender(commentsOnWay);
  const sayIt = async () => {
    const words = saying.trim();
    if (!words || sender.busy) return;
    const marked = open;
    setSaying('');
    setOpen(false);
    keepDraft(unsaid, null);
    const back = (body: string) => {
      const text = wordsBack(body, draftOf(unsaid)?.text ?? '');
      setSaying(text);
      setOpen(marked);
      keep(text, marked);
    };
    const kept = await sender.send({ place: item.id, parent: null, body: words, with: { public: marked } }, () => api.say(item.id, words, marked).then(() => null), back);
    if (kept) onChanged();
  };
  const sayBox = (
    // Where what is asked on the card is answered, outlined in the accent while it waits on one.
    <div class={asked ? 'card-say card-answering' : 'card-say'}>
      {/* Somebody named with @ is told in their box, where they may read the card (`tagbox.tsx`). */}
      <TagBox
        among="card"
        rows={asked ? 3 : 2}
        value={saying}
        label={asked ? 'Your answer' : 'Say something on this card'}
        placeholder={asked ? `What ${asked.who ?? 'whoever asked'} needs to know. It is given the card again with what you say.` : 'Say something on this card. Name somebody with @ and they are told in their inbox; name an agent and it answers here.'}
        onInput={write}
      />
      <div class="row">
        <label class="say-public" title="What is said on a card stays in the factory unless it is marked public. The mark is kept with what was said and shown in the history, and is what anything that keeps this card somewhere else as well goes by.">
          <input type="checkbox" checked={open} onChange={(event) => mark(event.currentTarget.checked)} />
          Public
        </label>
        <span class="grow" />
        <button type="button" disabled={!saying.trim() || sender.busy} aria-busy={sender.busy || undefined} onClick={sayIt}>
          {sender.busy ? (asked ? 'Answering…' : 'Saying…') : asked ? 'Answer' : 'Say'}
        </button>
      </div>
      <Refused failed={sender.failed} />
      {/* Who is writing an answer here, and which agents follow what is said (`cardtalk.tsx`). */}
      <CardTalk id={item.id} may onSaid={onChanged} />
    </div>
  );
  const sent = () => {
    onChanged();
    onDone();
  };

  // What it waits on that is not done (`blocked.ts`): said here, and asked of first or told after where it is moved to Doing.
  const depends = dependsOf(about.extras);
  const across = useAcross(item.id);
  const known = (id: string) => {
    const row = about.others.board?.rows.find((one) => one.id === id);
    // Of another board, as the person may read it (`crossboard.ts`).
    return row ? { title: String(row.data.title ?? id), column: String(row.data.status ?? '') } : acrossKnown(across, id);
  };
  const blockers = blockersOf(item.more, depends, known, columns.at(-1));
  const save = async (event: Event) => {
    event.preventDefault();
    const done = await moveBlocked(item, status, depends, blockers, () => attempt(() =>
      api.changeItem(item.id, {
        title,
        body,
        labels,
        // Why it was closed only where it is to stand in the last column (`closing.ts`).
        ...(Object.keys(closingSent(more, status, columns.at(-1))).length ? { fields: closingSent(more, status, columns.at(-1)) } : {}),
        assignee: assignee || null,
        // Only when it was moved: said again, where it stands would put it at the foot of its own column.
        ...(status !== item.status ? { status } : {}),
        // Only where the board keeps a day for a card: one made before it did has nowhere to put one.
        ...(dated ? { due: due || null } : {}),
      }),
    ));
    if (done) {
      onChanged();
      onDone();
    }
  };

  // How it is worked, in a tab of its own (`STAGES`): its path, its review policy and asks, what it cost (`cardprocess.tsx`).
  const process = (
    <CardProcess item={item} about={about} changes={changes} filled={{ title, body, labels, status, assignee, due, more }} onFill={fill} kept={(name) => item.more?.[name] ?? ownCell(item, name)} review={review} onSave={save} lines={lines} />
  );

  return (
    // One row of tabs: Details, which is this form; Stages, how it is worked; what was said on it, with the box to say more, apart from what
    // happened to it; and a tab for each table whose rows are about a card (a card's
    // A/B tests): `cardtabs.tsx`.
    <CardTabs project={item.project} card={item.id} lines={lines} next={[{ which: STAGES.key, label: STAGES.label, panel: () => process }]} head={<CardHere card={item.id} lines={lines} />} box={changes ? sayBox : <CardTalk id={item.id} may={false} onSaid={onChanged} />} at={at} asking={asked && lines ? questionOf(lines) : null} may={changes} reply={changes ? { record: item.id, among: 'card', onSaid: onChanged } : null}>
    <form class="stack card-form" onSubmit={save} style={flagColumn(about.extras) ? { '--flag-column': flagColumn(about.extras) } : undefined}>
      {waiting && review && (
        <WaitingOnYou
          review={review}
          worked={worked}
          approve={async () => {
            if (await attempt(() => api.changeItem(item.id, { status: review.pass! }))) sent();
          }}
          sendBack={(beside) => (backTo(item.status, columns, about.stages) ? <SendBack item={item} columns={columns} stages={about.stages} onSent={sent} beside={beside} /> : null)}
        />
      )}
      <HandedBack card={item.id} lines={lines} />
      <WorkChanges project={item.project} card={item.id} worked={worked} />
      {asked && (
        // The question is in Comments, said there by whoever asked and naming whom it was put to; it is answered
        // there, and here is only a line that says so and leads there with the box having the keyboard.
        <button type="button" class="card-asks card-waits" onClick={() => answerIn(item.id)}>
          {waitingOn(lines ? (questionOf(lines)?.whom ?? null) : null)}
        </button>
      )}
      {planned(item.more) && (
        // What whoever planned the card said: read here, and changed by saying something on the card.
        <div class="card-plan" role="group" aria-label="How it is to be done">
          <span class="faint">How it is to be done, as was said when it was planned</span>
          <p>{planned(item.more)}</p>
        </div>
      )}
      {left && !asked && (
        <div class="card-asks card-left" role="group" aria-label="Left for a person">
          <span class="faint">
            Nobody is working this card: it was left here for a person{left.from ? `, and is taken up again when it is put back in ${left.from}` : ''}
          </span>
          {left.why && <p>{left.why}</p>}
        </div>
      )}
      {waitsFor(item.more) && <p class="faint">It waits its turn: {waitsFor(item.more)}.</p>}
      {blockers.length > 0 && (
        <div class="card-asks card-blocked-line" role="group" aria-label="Blocked">
          <span class="faint">Blocked: it waits on {blockers.length === 1 ? 'a card' : `${blockers.length} cards`} not done yet</span>
          <ul class="blocked-list">
            {blockers.map((one) => (
              <li key={one.id}>
                <button type="button" class="link" onClick={() => openNamed(item.project, 'board', one.id)}>
                  <span class="id">{one.id}</span> {one.title}
                </button>{' '}
                <span class="faint">in {one.column}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {sentBack(item.more) > 0 && (
        <p class="faint">
          It has been sent back {sentBack(item.more) === 1 ? 'once' : `${sentBack(item.more)} times`}.
        </p>
      )}
      {/* A card that is being looked over can be sent back to whoever worked on it, saying what is wrong: where to is its stage's to say. */}
      <CardActions item={item} actions={about.actions} />
      {changes && !waiting && <SendBack item={item} columns={columns} stages={about.stages} onSent={sent} />}
      {/* What it holds, shown and closed to whoever may not change a card: the inputs a card being added has too (`cardinputs.tsx`). */}
      <CardInputs
        project={item.project}
        about={about}
        changes={changes}
        filled={{ title, body, labels, status, assignee, due, more }}
        onFill={fill}
        stands={item.status}
        has={item.assignee}
        kept={(name) => item.more?.[name] ?? ownCell(item, name)}
        withheld={item.withheld}
        self={item.id}
        review={review}
        omit={PROCESS}
      >
        <HeldNow project={item.project} card={item.id} />
      </CardInputs>
      {/* Everyone on it, under what it holds, and not in its fieldset: who may bring somebody onto a card is not who may change it. */}
      <CardMembersField card={item.id} />
      <AcrossBlocking across={across} />
      <CardParts card={item.id} rows={about.others.board?.rows ?? []} parents={about.parents} finished={columns.at(-1)} onOpen={(id) => openNamed(item.project, 'board', id)} />
      <p class="faint">
        {/* By whoever its history says added it: the factory's bot where a blueprint did, the blueprint after it, and never whoever applied it. */}
        In {item.status} · added {ago(item.created)} by {added?.who ?? item.created_by.split(':')[0]}
        {added?.via && ` · via ${added.via}`}
      </p>
      <StampsDetails row={rowOf(item)} fields={[]} people={about.people} />
      {changes && (
      <div class="row">
        <button
          type="button"
          class="danger"
          onClick={async () => {
            const gone = await attempt(() => api.removeItem(item.id));
            if (gone !== undefined) {
              // Into the Trash, with Undo, which puts it back in its column.
              saidDeleted(gone as { trash?: string; kept?: number | null }, item.title || item.id);
              onChanged();
              onDone();
            }
          }}
        >
          Delete
        </button>
        <span class="grow" />
        <button class="primary" type="submit">
          Save
        </button>
      </div>
      )}
      <CardRows project={item.project} card={item.id} />
    </form>
    </CardTabs>
  );
}

/**
 * What the cards of a board name, where the board's blueprint gave them a field that names a record of
 * another collection: a card's sprint. Another card is already there; anything else is read, and read again
 * when one of its records is added, changed or taken away, when that collection is declared again, or when a
 * file of the project changes, which is how one kept as files is added to by hand. Kept by the tab under `kept`.
 */
export function useOthers(project: string, fields: Field[], kept: string): Named {
  const naming = [...new Set(fields.filter((field) => names(field) && !namesPages(field) && field.of[0] !== 'board').map((field) => field.of[0]!))].sort().join(' ');
  const [others, setOthers] = useKept<Named>(kept, {});
  const pages = usePagesNamed(fields);
  const readOthers = useMemo(
    () =>
      coalesce(() => {
        if (naming === '') return;
        void api
          .collections(project)
          .then(async (all) => {
            const read: Named = {};
            for (const name of naming.split(' ')) {
              const of = all.find((one) => one.name === name);
              if (of) read[name] = { fields: of.fields, rows: await api.records(project, name) };
            }
            setOthers(read);
          })
          .catch(() => undefined);
      }, 50),
    [project, naming],
  );
  useEffect(readOthers, [readOthers]);
  useEvents(RENAMING, (event) => renames(event, project, naming.split(' ')) && readOthers(), [project, readOthers]);
  return pages ? { ...others, ...pages } : others;
}

/**
 * A form's `about` with the records its fields name that the page which opened it had not read yet, read here: a
 * card opened from its board the moment the board is drawn is handed what the board had then, which may be before
 * the board read its kinds, and a picker of none would offer nothing for as long as the form is open.
 */
function useFilled(about: About, project: string): About {
  // The releases are read here too while the board had none, so that one made since is offered (`releasing.ts`).
  const empty = (field: Field) => field.name === RELEASE && about.others[field.of[0]!]?.rows.length === 0;
  const missing = about.extras.filter((field) => names(field) && field.of[0] !== 'board' && (namesPages(field) || !about.others[field.of[0]!] || empty(field)));
  const read = useOthers(project, missing, `card.filled:${project}`);
  const fresh = Object.fromEntries(missing.filter(empty).flatMap((field) => (read[field.of[0]!] ? [[field.of[0]!, read[field.of[0]!]!]] : [])));
  return missing.length === 0 ? about : { ...about, others: { ...read, ...about.others, ...fresh } };
}

/**
 * What a card's form has to know of the board `board` of `project`, read for a card opened away from its
 * board's page (the Tools panel): the board's table as its blueprint declared it, what its cards name, where
 * a card sent back goes and what a column offers to be pressed. Nothing until all of it is read.
 */
export function useAbout(project: string, board: Board | null): About | null {
  const [table, setTable] = useKept<Collection | null>(`card.table:${project}`, null);
  const read = useMemo(() => coalesce(() => project && void api.collections(project).then((all) => setTable(all.find((one) => one.name === 'board') ?? null), () => undefined), 50), [project]);
  useEffect(read, [read]);
  useEvents(['collection.ensured', 'collection.fields'], (event) => event.data?.project === project && read(), [project, read]);
  const fields = table?.fields ?? [];
  const others = useOthers(project, fields, `card.others:${project}`);
  const stages = useStages(project);
  const sat = useBeside(project, 'board');
  if (!board || !table || stages === undefined) return null;
  return aboutOf(board, fields, others, stages, among(sat));
}

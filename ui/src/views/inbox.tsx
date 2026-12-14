// The inbox of whoever is signed in: a place of the rail, directly
// below Resources, with how many lines wait unread on it, which when it
// is pressed makes the side panel the box, as the rail's other places
// make the panel theirs.
//
// A line is who it is from, where it was said and its words; one of a
// conversation, what that is about and who else is in it, with the
// latest thing said there. A notice, news of what happened that they are
// told (a card added, a deployment failed), is a line too: its own words,
// which say who did what, opening what it is of (card 1307, the owner: "just
// make the inbox be the primary notification center"; there is no
// notifications panel apart). At the head is what writes one, the way to
// what the reader saved of what was said (`savedside.tsx`) and to what they
// are told (the gear: System's What you are told), and a line for each other
// workspace where something waits in a channel, which shows it. Pressed,
// a line of something said shows its channel at the message, in the thread
// where it was said in one, and has been read; beside it is what puts it away. A tab it
// opens is opened where the reader is, as anything opened from a search
// is: the box is its owner's in every workspace, and moves nothing.
//
// What a blueprint told is from the factory's bot, in the blueprint's
// own words, each web address in them a link of its own (`linked.ts`),
// opened by the browser in a tab of its own. Pressed anywhere but there,
// it has been read and opens a page of its own (`inboxpage.tsx`): who
// told it and when, its words whole, and what it is about, which that
// page opens (a card on its board with its drawer open, a row of another
// table in the drawer over its table, a channel, something running) as
// anything is asked for, so one that is not the reader's to read, or is
// gone, opens nothing. What a line says whole where the pointer rests on
// it is put beside the panel (`tips.ts`).
//
// The list holds still while it is pointed at, or the keyboard is in
// it: a line told meanwhile would come in at the top and push what is
// under the pointer down. What came is counted at the list's head, which
// is always there, and is listed when the pointer has left.
//
// What a line is and what the list is worked out from is `inbox.ts`;
// what reads and follows the box is `inboxed.ts`. Beside each line's Put
// away is its bookmark, which saves it to Saved (card 992).

import { signal } from '@preact/signals';
import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { drawn } from '../drawer.ts';
import { TIP_MORE, asListed, fromOf, headSays, heldStill, inboxCalled, lineCalled, ofConversation, opens, opensItsPage, opensRecord, tipOf, whereOf, wordsOf } from '../inbox.ts';
import type { Line } from '../inbox.ts';
import { inbox, lines, readsInbox, waiting } from '../inboxed.ts';
import { opensNotice } from '../noticed.ts';
import { elsewhereSays } from '../elsewhere.ts';
import { showSettings } from '../settingsshown.ts';
import { api } from '../api.ts';
import { showReply } from '../topicshown.ts';
import { attempt, openTab, projectName, showCard, showSide, side, turn, turned } from '../store.ts';
import { grab } from '../titlebar.tsx';
import { SideFold, Twist } from '../ui.tsx';
import { ago, classes } from '../util.ts';
import { showThread } from './threadopen.ts';
import { openRow } from './records.tsx';
import { SpaceFoot } from './chosen.tsx';
import { ComposeMark } from './conversed.tsx';
import { Linked } from './inboxpage.tsx';
import { TopicIcon } from './pageicon.tsx';
import { signs } from './signs.tsx';
import { NothingFound, PanelSeek, typedIn } from './panelseek.tsx';
import { linesFound } from '../panelsought.ts';
import { addressesIn, shortOf } from '../linked.ts';
import { RowActs } from './rowacts.tsx';
import { savedIds, savedOnce, savedOpen, toggleSaved } from '../savedmessages.ts';
import { savedIdOfLine } from '../marking.ts';
import { SavedEntry, SavedSide } from './savedside.tsx';
import { elsewhere, hold, outOfSight } from '../chosen.ts';

/**
 * The inbox's place on the rail: whether anything waits, and, pressed, the box in
 * the side panel; pressed again, the panel put away, as the rail's other
 * places do. Not drawn for whoever has no box, since it would open nothing.
 */
export function InboxRail({ icon }: { icon: ComponentChildren }) {
  if (!readsInbox()) return null;
  const [unread, away] = [waiting.value, outOfSight.value];
  const [label, on] = [inboxCalled(unread, away), side.value === 'inbox'];
  return (
    <button class="rail-button rail-inbox" aria-label={label} aria-pressed={on} data-tip={on ? `${label} (click to hide)` : label} onClick={() => showSide('inbox')}>
      {icon}
      {/* A grey dot over the place's corner, no number, while anything waits in the box (a notice as any line, card 1307)
          or in a channel of another workspace; its name says how many. Nothing on the rail moves as one comes. */}
      {(unread > 0 || away > 0) && <span class="inbox-dot" aria-hidden="true" />}
    </button>
  );
}

/**
 * Shows what a line opens, and says it was read: a told line its own
 * page, which says what it is about and opens that; a line of something
 * said its channel at the message; a notice what it is of.
 */
export function openLine(line: Line): void {
  if (line.read === null) void inbox.read(line.id).catch(() => undefined);
  if (line.kind === 'notice') return openNotice(line);
  // A page's question answered opens the page, where the answer is drawn under it; a message's, its channel at the message (card 1372).
  if (line.kind === 'decided' && line.why === 'message') return openTab({ kind: 'channel', id: line.place }, { message: line.about.split('#')[0] });
  if (line.kind === 'decided') return openTab({ kind: 'topic', id: line.place });
  if (opensItsPage(line)) return openTab({ kind: 'inbox', id: line.id });
  // Added to a channel, it opens the channel.
  if (line.kind === 'invited') return openTab({ kind: 'channel', id: line.place });
  const record = opensRecord(line);
  if (record) return showComment(record);
  const to = opens(line);
  if (to?.thread) showThread(to.channel, to.thread);
  if (to) openTab({ kind: 'channel', id: to.channel }, { message: to.message });
}

/**
 * Shows a record at a comment on it: a card on its board, with its drawer
 * at the comment; a row of another table in its form, over its table.
 */
function showComment(to: { project: string; table: string; record: string; at: number | null }): void {
  // A forum's topic has a page of its own, where its replies are: a row of the factory's own table.
  // At the reply that named them, or that raised a line of a page they follow; at its head for any other change.
  if (to.project === '@' && to.table === 'topics') return to.at === null ? openTab({ kind: 'topic', id: to.record }) : showReply(to.record, to.at);
  // A card as a card named anywhere is shown: in the Tools panel beside a channel the reader is in, else on its board.
  if (to.table === 'board') return showCard(to.record, to.project, to.at ?? undefined);
  openTab({ kind: 'table', project: to.project, name: to.table });
  void api.record(to.record).then(
    (row) => openRow(to.project, to.table, row, undefined, to.at ?? undefined),
    () => undefined,
  );
}

/**
 * Opens what a notice is of, by what it is about (`opensNotice`): a card on its board in its drawer, a row in its form,
 * a page, a run, a project, a project's environments, a channel, the notes of the releases. One that opens nothing
 * opens nothing.
 */
function openNotice(line: Line): void {
  const to = opensNotice(line);
  switch (to?.kind) {
    case 'card':
      return showCard(to.id, to.project);
    case 'record':
      void inbox.about(to.id).then(
        (row) => {
          openTab({ kind: 'table', project: row.project, name: row.collection });
          openRow(row.project, row.collection, row);
        },
        () => undefined,
      );
      return;
    case 'page':
      return openTab({ kind: 'topic', id: to.id });
    case 'run':
      return openTab({ kind: 'run', id: to.id });
    case 'project':
      return openTab({ kind: 'project', id: to.id });
    case 'environment':
      return openTab({ kind: 'environments', project: to.project });
    case 'channel':
      return openTab({ kind: 'channel', id: to.id });
    case 'releases':
      return openTab({ kind: 'releases' });
  }
}

/** Under a finger, each address of a told line's words again, a finger's size, under the words: one in the words is a word's size. */
function FingerLinks({ words }: { words: string }) {
  const addresses = addressesIn(words);
  if (addresses.length === 0) return null;
  return (
    <span class="inbox-links">
      {addresses.map((address) => (
        <a key={address} class="inbox-link inbox-link-row" href={address} target="_blank" rel="noopener noreferrer" title={address}>
          {signs.out()}
          <span class="truncate">{shortOf(address)}</span>
        </a>
      ))}
    </span>
  );
}

/** The page of the topics a line is of, by its id, where it is one's. */
const topicOf = (line: Line): string | null => {
  const on = line.on_record;
  return on && on.project === '@' && on.table === 'topics' ? on.record : null;
};

/**
 * Beside a line's Put away, its bookmark (card 992): saves the line to Saved, or takes it off, filled while it is saved.
 * A line of something said is saved as its message (`savedIdOfLine`), so its bookmark is the message's; any other line
 * is saved as itself, and stays on Saved once it is put away. `s` presses it where the keyboard is on the line.
 */
function SaveLine({ line, words }: { line: Line; words: string }) {
  savedOnce();
  const id = savedIdOfLine(line);
  const saved = savedIds.value.has(id);
  return (
    <button
      class={classes('ghost icon inbox-save', saved && 'on')}
      data-act="save"
      aria-pressed={saved}
      aria-label={`${saved ? 'Remove from saved' : 'Save for later'}: ${fromOf(line)}, ${words}`}
      title={saved ? 'Remove from saved (s)' : 'Save for later (s): listed under Saved, kept when put away'}
      onClick={() => void toggleSaved(id)}
    >
      {signs.bookmark(saved)}
    </button>
  );
}

function Row({ line }: { line: Line }) {
  // A notice says where by the project it is of, where it is of one.
  const where = whereOf(line) || (line.kind === 'notice' && line.project ? projectName(line.project) : '');
  // Added to a channel, or invited to one, it opens the channel or its own page (card 278).
  const to = opens(line) ?? opensRecord(line) ?? opensNotice(line) ?? (line.kind === 'invited' || null);
  // What a blueprint told is pressed whatever it is about: it is then read, and its own page opened.
  const told = line.kind === 'told';
  const words = wordsOf(line);
  const head = (
    <>
      <span class="inbox-from truncate">{fromOf(line)}</span>
      <span class="inbox-when">{ago(line.raised)}</span>
      {where && (
        <span class="inbox-where truncate">
          {/* A private channel has its lock where an open one has its `#`, and a conversation its envelope. */}
          {ofConversation(line) ? signs.envelope(11) : line.said?.channel_kept && signs.lock(11)}
          {/* A page's line has the page's icon before where it is, as the page has it everywhere. */}
          {topicOf(line) && <TopicIcon id={topicOf(line)!} size={12} />}
          {where}
        </span>
      )}
    </>
  );
  return (
    // Each in a place of its own: a row directly in a panel's list is what a project's tree is found by.
    <div class={classes('inbox-line', line.read === null && 'unread')} data-line={line.id} data-kind={ofConversation(line) ? 'conversation' : line.kind}>
      {told ? (
        // A link may not be inside a button: the line's press lies under everything of the line but its links, which lie over it.
        <div class="inbox-open inbox-told">
          {/* Pointed at, the start of its words beside the box, and that the whole is on its page; read out, the whole. */}
          <button
            class="inbox-press"
            title={tipOf(line).says}
            data-tip-more={tipOf(line).whole ? undefined : TIP_MORE}
            aria-label={lineCalled(line)}
            onClick={() => openLine(line)}
          />
          {head}
          <span class="inbox-words">
            <Linked words={words} />
          </span>
          <FingerLinks words={words} />
        </div>
      ) : to ? (
        <button
          class="inbox-open"
          title={lineCalled(line)}
          aria-label={lineCalled(line)}
          onClick={() => openLine(line)}
        >
          {head}
          <span class="inbox-words">{words}</span>
        </button>
      ) : (
        // What opens nothing is read where it is, and is nothing to press.
        <div class="inbox-open inbox-said">
          {head}
          <span class="inbox-words">{words}</span>
        </div>
      )}
      <RowActs class="inbox-acts">
        <SaveLine line={line} words={words} />
        <button class="ghost icon inbox-away" aria-label={`Put away: ${fromOf(line)}, ${words}`} title="Put away" onClick={() => void attempt(() => inbox.away(line.id))}>
          {signs.cross()}
        </button>
      </RowActs>
    </div>
  );
}

/** Where the inbox's Archived part's fold is kept: folded until somebody unfolds it. */
const ARCHIVED = 'inbox:archived';

// Whether the pointer is on the list. A finger does not point: it presses, and the list is then as it was left.
const pointed = signal(false);

/** The side panel showing the box: its head with what writes a conversation, the lines, and the foot every side panel has. */
export function InboxSide() {
  const saved = savedOpen.value;
  // A panel of its own in the side panel's place: one put there is at rest as the panel the rail shows is once it is
  // drawn (`drawn`, which the shell asks only as the rail's place changes).
  useLayoutEffect(() => drawn(document.querySelector<HTMLElement>('.shell > .sidebar')), [saved]);
  // What was saved is shown in the box's place, from its line at the head (`savedside.tsx`).
  if (savedOpen.value) return <SavedSide />;
  return <TheBox />;
}

function TheBox() {
  const all = lines.value;
  const [within, setWithin] = useState(false);
  // A panel that is put away while it is pointed at is pointed at no longer.
  useEffect(() => () => void (pointed.value = false), []);
  // What the list showed when somebody began to point at it, or came into it by keyboard; nothing while nobody is there.
  const was = useRef<string[] | null>(null);
  if (!pointed.value && !within) was.current = null;
  else was.current ??= all.map((line) => line.id);
  const held = was.current ? heldStill(was.current, all) : { lines: all, kept: 0 };
  // What is typed in the box leaves out the lines that do not say it, after the list was held still (`panelseek.tsx`).
  const text = typedIn('inbox');
  const shown = { ...held, lines: linesFound(held.lines, text) };
  const parted = asListed(shown.lines);
  // Folded until it is unfolded; held open while something typed found a line in it.
  const archivedOpen = turned.value.has(ARCHIVED) || (text.trim() !== '' && parted.archived.length > 0);
  return (
    <nav class="sidebar inbox-side" aria-label="Inbox">
      <div class="brand" onMouseDown={grab}>
        <span>Inbox</span>
        <span class="brand-acts">
          <ComposeMark />
          {/* What reaches the inbox: System's What you are told, each kind of notice with its switch. */}
          <button class="ghost icon inbox-told-settings" aria-label="What you are told" title="What you are told: which news reaches your inbox" onClick={() => showSettings('told')}>
            {signs.gear()}
          </button>
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      <PanelSeek panel="inbox" />
      <SavedEntry />
      {/* Always there, at one height: what waits, what came while the list was held still, and reading all of it. */}
      <div class="inbox-head">
        <span class="inbox-says truncate" role="status" title={headSays(waiting.value, shown.kept)}>
          {headSays(waiting.value, shown.kept)}
        </span>
        <button class="ghost inbox-all" title="Mark all as read" disabled={waiting.value <= 0} onClick={() => void attempt(() => inbox.readIn())}>
          <span class="truncate">Mark all as read</span>
        </button>
      </div>
      <div
        class="inbox-lines"
        // What a line says of itself where the pointer rests on it is put beside the panel, and never over the rail (`tips.ts`).
        data-tip-beside
        onPointerEnter={(event) => {
          if (event.pointerType === 'mouse') pointed.value = true;
        }}
        onPointerLeave={() => (pointed.value = false)}
        onFocusIn={(event) => setWithin((event.target as Element).matches(':focus-visible'))}
        onFocusOut={(event) => !event.currentTarget.contains(event.relatedTarget as Node | null) && setWithin(false)}
      >
        {/* Each other workspace where something waits in a channel: pressed, the side panel shows it. */}
        {elsewhere.value.map((where) => (
          <button key={where.id} class="inbox-elsewhere" data-space={where.id} onClick={() => hold({ kind: 'space', id: where.id })}>
            <span class="inbox-elsewhere-mark" aria-hidden="true">
              {signs.chat()}
            </span>
            <span class="inbox-elsewhere-what truncate">{elsewhereSays(where)}</span>
            <span class="inbox-elsewhere-go faint">Show it</span>
          </button>
        ))}
        {parted.live.map((line) => (
          <Row key={line.id} line={line} />
        ))}
        {/* A conversation that is archived is listed at the foot, folded, as an archived channel is in the side panel. */}
        {parted.archived.length > 0 && (
          <div class="grouped archived-part inbox-archived">
            <div class="nav-row group-row">
              <button class="nav-twist" aria-label={archivedOpen ? 'Fold Archived' : 'Unfold Archived'} aria-expanded={archivedOpen} onClick={() => turn(ARCHIVED)}>
                <Twist open={archivedOpen} />
              </button>
              <button class="nav-item group-name" title="Archived conversations: read as before, and said nothing in until given back" onClick={() => turn(ARCHIVED)}>
                <span class="glyph">{signs.archive(13)}</span>
                <span class="truncate">Archived</span>
                {!archivedOpen && <span class="hint">{parted.archived.length}</span>}
              </button>
            </div>
            {archivedOpen && parted.archived.map((line) => <Row key={line.id} line={line} />)}
          </div>
        )}
        {all.length > 0 && shown.lines.length === 0 && <NothingFound text={text} />}
        {all.length === 0 && <p class="inbox-none faint">Nothing is here. A message written to you, what names you with @ in a channel or on a card you read, what the factory tells you, and news you chose to be told, waits here until you put it away.</p>}
      </div>
      <SpaceFoot />
    </nav>
  );
}

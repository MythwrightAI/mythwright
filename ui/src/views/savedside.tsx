// What the reader saved of what was said, to come back to (card 707): a
// list of their own (`savedmessages.ts`), shown in the inbox's side panel
// in place of the box. A line at the head of the inbox (`SavedEntry`) and
// one in the bell's log (`BellSaved`) lead to it, and its head leads back.
//
// A line is where the message was said, who said it and when, and its
// words; pressed, it opens the message where it was said, in its thread
// where it was said in one (`openMessage`). A line of the inbox saved as
// itself (card 992) is drawn as the box draws it, who told it, when and its
// words, and opens as it does there (`openLine`), put away or not. Beside
// each is what takes it off Saved. What the reader is no longer shown (a
// message of a channel they left, a line of something kept from them) is
// not listed: the daemon does not hand it.

import { ago, classes } from '../util.ts';
import { isInboxLine, lineOf, savedCalled, savedCount, savedIdOf, whereSaved } from '../marking.ts';
import type { SavedMessage, SavedOfInbox } from '../marking.ts';
import { fromOf, lineCalled, whereOf, wordsOf } from '../inbox.ts';
import { moreSaved, savedIds, savedLines, savedMore, savedOnce, savedOpen, toggleSaved } from '../savedmessages.ts';
import { attempt, showSide } from '../store.ts';
import { grab } from '../titlebar.tsx';
import { SideFold } from '../ui.tsx';
import { openMessage } from './marked.tsx';
import { openLine } from './inbox.tsx';
import { RowActs } from './rowacts.tsx';
import { SpaceFoot } from './chosen.tsx';
import { signs } from './signs.tsx';


/** At the head of the inbox: the way to what was saved, with how many. */
export function SavedEntry() {
  savedOnce();
  const count = savedIds.value.size;
  return (
    <button class="nav-item saved-entry" aria-label={savedCalled(count)} title="What you saved to come back to" onClick={() => (savedOpen.value = true)}>
      <span class="glyph">{signs.bookmark(count > 0)}</span>
      <span class="truncate grow">Saved</span>
      {count > 0 && <span class="hint">{count}</span>}
    </button>
  );
}

/** In the bell's log: the way to what was saved, which shows the inbox's panel at it. */
export function BellSaved({ onGo }: { onGo: () => void }) {
  savedOnce();
  const count = savedIds.value.size;
  return (
    <button
      class="bell-saved"
      aria-label={savedCalled(count)}
      onClick={() => {
        onGo();
        savedOpen.value = true;
        showSide('inbox', false);
      }}
    >
      <span class="bell-mark" aria-hidden="true">
        {signs.bookmark()}
      </span>
      <span class="bell-what truncate">Saved</span>
      <span class="bell-go faint">{savedCount(count)}</span>
    </button>
  );
}

/** A line of the inbox saved as itself: drawn as the box draws it, and opened as it opens there. */
function SavedOfInboxRow({ saved }: { saved: SavedOfInbox }) {
  const { line } = saved;
  const [words, where] = [wordsOf(line), whereOf(line)];
  const called = lineCalled(line);
  return (
    <div class="inbox-line saved-line" data-line={line.id} data-kind={line.kind}>
      <button class="inbox-open" title={called} aria-label={called} onClick={() => openLine(line)}>
        <span class="inbox-from truncate">{fromOf(line)}</span>
        <span class="inbox-when">{ago(line.raised)}</span>
        {where && <span class="inbox-where truncate">{where}</span>}
        <span class="inbox-words">{words}</span>
      </button>
      <RowActs class="inbox-acts">
        <button class="ghost icon saved-unsave" data-act="save" aria-label={`Remove from saved: ${fromOf(line)}, ${words}`} title="Remove from saved (s)" onClick={() => void toggleSaved(line.id)}>
          {signs.bookmark(true)}
        </button>
      </RowActs>
    </div>
  );
}

function SavedRow({ line }: { line: SavedMessage }) {
  const words = lineOf(line.message);
  const called = `${line.message.author_name} in ${whereSaved(line)}: ${words}`;
  return (
    <div class="inbox-line saved-line" data-message={line.message.id}>
      <button class="inbox-open" title={called} aria-label={called} onClick={() => openMessage(line.message)}>
        <span class="inbox-from truncate">{line.message.author_name}</span>
        <span class="inbox-when">{ago(line.message.created)}</span>
        <span class="inbox-where truncate">
          {line.conversation ? signs.envelope(11) : line.channel_title && signs.lock(11)}
          {whereSaved(line)}
          {line.message.thread && ', in a thread'}
        </span>
        <span class="inbox-words">{words}</span>
      </button>
      <RowActs class="inbox-acts">
        <button class="ghost icon saved-unsave" data-act="save" aria-label={`Remove from saved: ${called}`} title="Remove from saved (s)" onClick={() => void toggleSaved(line.message.id)}>
          {signs.bookmark(true)}
        </button>
      </RowActs>
    </div>
  );
}

/** The inbox's panel showing what was saved: its head with the way back to the box, the lines, and the foot every side panel has. */
export function SavedSide() {
  savedOnce();
  // A line taken off Saved here goes at once: the list is read again as that is said, and holds none that is not saved.
  const lines = savedLines.value.filter((line) => savedIds.value.has(savedIdOf(line)));
  return (
    <nav class="sidebar inbox-side saved-side" aria-label="Saved">
      <div class="brand" onMouseDown={grab}>
        <span class="brand-back">
          <button class="ghost icon saved-back" aria-label="Back to the inbox" title="Back to the inbox" onClick={() => (savedOpen.value = false)}>
            ‹
          </button>
          Saved
        </span>
        <span class="brand-acts">
          <SideFold class="ghost icon side-fold" />
        </span>
      </div>
      <div class={classes('inbox-lines', 'saved-lines')}>
        {lines.map((line) => (isInboxLine(line) ? <SavedOfInboxRow key={line.line.id} saved={line} /> : <SavedRow key={line.message.id} line={line} />))}
        {savedMore.value && (
          <button class="ghost link saved-more" onClick={() => void attempt(() => moreSaved())}>
            Show more
          </button>
        )}
        {lines.length === 0 && <p class="inbox-none faint">Nothing is saved. Save a message or a line of your inbox with its bookmark to come back to it here; nobody else sees what you save.</p>}
      </div>
      <SpaceFoot />
    </nav>
  );
}

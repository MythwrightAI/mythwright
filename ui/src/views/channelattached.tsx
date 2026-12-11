// What was attached in a channel, as the groups of its Docs tab show it
// (card 850, which made Media and Docs one tab): Media (pictures to look at,
// videos and sounds to play), Files (anything else, to save a copy of) and
// Artifacts (pages: the visuals, mockups and pages its agents made, and any
// page somebody attached, looked at in place). Newest first. Which group an
// attachment is in is `groupOf` in `context.ts`. Each is taken off its
// message from here by whoever may change the message (Remove from this
// message), and a file of a project that went is drawn as gone, where it
// went, never as a link that hands over nothing (card 1067).

import { api } from '../api.ts';
import type { Attachment, Message } from '../api.ts';
import { groupOf, mediaKind } from '../context.ts';
import type { DocGroup } from '../context.ts';
import { classes, fileSize, when } from '../util.ts';
import { FullBox, FullButton, useFullScreen } from './fullscreen.tsx';
import { GoneNote, RemoveFromMessage, useSeen } from './unattached.tsx';
import { ViewFrame } from './viewframe.tsx';

export interface Attached {
  one: Attachment;
  message: Message;
}

/** Everything attached in the channel, newest first, by the group of Docs it is listed in. */
export function attachedOf(messages: Message[]): Record<Exclude<DocGroup, 'documents'>, Attached[]> {
  const all = [...messages].reverse().flatMap((message) => (message.attachments ?? []).map((one) => ({ one, message })));
  return {
    media: all.filter(({ one }) => groupOf(one.media) === 'media'),
    files: all.filter(({ one }) => groupOf(one.media) === 'files'),
    artifacts: all.filter(({ one }) => groupOf(one.media) === 'artifacts'),
  };
}

const about = ({ one, message }: Attached) => (
  <>
    <span class="truncate grow">{one.name}</span>
    {one.file?.state === 'gone' ? <GoneNote one={one} /> : <span class="faint">{fileSize(one.size)}</span>}
    <span class="faint">{when(message.created)}</span>
  </>
);

/** Whether a file of a project something attached names is there for the reader to look at or save: a copy always is. */
const there = (one: Attachment) => !one.file || one.file.state === 'there';

/**
 * A line of a group, with Remove from this message beside it for whoever may change the message. A file of a project
 * that went is drawn as gone, where it went and Restore beside it, and is no link: pressed, it would hand over nothing.
 * One that is not the reader's to read says so.
 */
function Line({ group, line, onLook }: { group: Exclude<DocGroup, 'documents'>; line: Attached; onLook: (one: Attachment) => void }) {
  const one = useSeen(line.one);
  const seen = { ...line, one };
  const row = !there(one) ? (
    <span class={classes('context-row', 'gone', one.file?.state)} title={one.file?.state === 'kept' ? 'A file of a project that is not yours to read' : `${one.file?.project}/${one.file?.path}`}>
      {about(seen)}
    </span>
  ) : group === 'files' ? (
    <a class="context-row" href={api.attachmentUrl(one.id)} download={one.name} title="Save a copy of it">
      {about(seen)}
    </a>
  ) : (
    <button class="context-row" title={group === 'media' ? 'Play it here' : 'Look at it here'} onClick={() => onLook(one)}>
      {about(seen)}
    </button>
  );
  return (
    <div class="context-line" data-attachment={one.id}>
      {row}
      <RemoveFromMessage message={line.message} one={one} />
    </div>
  );
}

/** A picture of the grid, with Remove from this message over its corner for whoever may change the message. */
function Picture({ line, onPicture }: { line: Attached; onPicture: (one: Attachment) => void }) {
  const { one, message } = line;
  return (
    <span class="context-picture" data-attachment={one.id}>
      <button title={`${one.name} · ${fileSize(one.size)}`} onClick={() => onPicture(one)}>
        <img src={api.attachmentUrl(one.id)} alt={one.name} loading="lazy" />
      </button>
      <RemoveFromMessage message={message} one={one} />
    </span>
  );
}

/** The lines of a group: pictures in a grid, and a line each for what is played, looked at here or saved. A picture of a project that is not there is a line. */
export function AttachedList({ group, lines, onLook, onPicture }: { group: Exclude<DocGroup, 'documents'>; lines: Attached[]; onLook: (one: Attachment) => void; onPicture: (one: Attachment) => void }) {
  const pictured = ({ one }: Attached) => mediaKind(one.media) === 'picture' && there(one);
  const pictures = lines.filter(pictured);
  const rest = lines.filter((line) => !pictured(line));
  return (
    <>
      {pictures.length > 0 && (
        <div class="context-pictures">
          {pictures.map((line) => (
            <Picture key={line.one.id} line={line} onPicture={onPicture} />
          ))}
        </div>
      )}
      {rest.map((line) => (
        <Line key={line.one.id} group={group} line={line} onLook={onLook} />
      ))}
    </>
  );
}

/** An attachment looked at or played in place of the list it was chosen from, with the way back and a copy to save. */
export function AttachedPage({ one, onBack }: { one: Attachment; onBack: () => void }) {
  const full = useFullScreen();
  const kind = mediaKind(one.media);
  return (
    <div class="context-page">
      <div class="row">
        <button class="ghost icon context-back" aria-label="Back to the docs" title="Back to the docs" onClick={onBack}>
          ‹
        </button>
        <strong class="truncate grow">{one.name}</strong>
        {kind === 'page' && <FullButton full={full} class="ghost link" />}
        <a href={api.attachmentUrl(one.id)} download={one.name}>
          Save a copy
        </a>
      </div>
      {kind === 'video' && <video class="context-played" src={api.attachmentUrl(one.id)} controls preload="metadata" />}
      {kind === 'sound' && <audio class="context-played" src={api.attachmentUrl(one.id)} controls preload="metadata" />}
      {kind === 'page' && (
        // As tall as it asks to be, up to what the panel has; in full screen, the screen.
        <FullBox key={one.id} full={full} class="view-box">
          <ViewFrame attachment={one} tallest={Math.max(240, window.innerHeight - 170)} fill={full.on} />
        </FullBox>
      )}
    </div>
  );
}

// What was attached in a channel, as the groups of its Docs tab show it
// (card 850, which made Media and Docs one tab): Media (pictures to look at,
// videos and sounds to play), Files (anything else, to save a copy of) and
// Artifacts (pages: the visuals, mockups and pages its agents made, and any
// page somebody attached, looked at in place). Newest first. Which group an
// attachment is in is `groupOf` in `context.ts`.

import { api } from '../api.ts';
import type { Attachment, Message } from '../api.ts';
import { groupOf, mediaKind } from '../context.ts';
import type { DocGroup } from '../context.ts';
import { fileSize, when } from '../util.ts';
import { FullBox, FullButton, useFullScreen } from './fullscreen.tsx';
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
    <span class="faint">{fileSize(one.size)}</span>
    <span class="faint">{when(message.created)}</span>
  </>
);

/** The lines of a group: pictures in a grid, and a line each for what is played, looked at here or saved. */
export function AttachedList({ group, lines, onLook, onPicture }: { group: Exclude<DocGroup, 'documents'>; lines: Attached[]; onLook: (one: Attachment) => void; onPicture: (one: Attachment) => void }) {
  const pictures = lines.filter(({ one }) => mediaKind(one.media) === 'picture');
  const rest = lines.filter(({ one }) => mediaKind(one.media) !== 'picture');
  return (
    <>
      {pictures.length > 0 && (
        <div class="context-pictures">
          {pictures.map(({ one }) => (
            <button key={one.id} title={`${one.name} · ${fileSize(one.size)}`} onClick={() => onPicture(one)}>
              <img src={api.attachmentUrl(one.id)} alt={one.name} loading="lazy" />
            </button>
          ))}
        </div>
      )}
      {rest.map((line) =>
        group === 'files' ? (
          <a key={line.one.id} class="context-row" href={api.attachmentUrl(line.one.id)} download={line.one.name} title="Save a copy of it">
            {about(line)}
          </a>
        ) : (
          <button key={line.one.id} class="context-row" title={group === 'media' ? 'Play it here' : 'Look at it here'} onClick={() => onLook(line.one)}>
            {about(line)}
          </button>
        ),
      )}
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

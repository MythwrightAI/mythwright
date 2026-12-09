// What is waiting to go with the next message, drawn over the box one
// writes in and outside it, and what a paste into that box comes to.
//
// The strip lies over the foot of what was said and takes no room of its
// own (`.composer-over` in `composer.css`): nothing the reader is looking
// at moves as it comes and goes, and what is written keeps its room
// whatever is attached. Under the channel the list it lies over is given
// as much more room at its foot while it is there, which moves nothing
// either and lets the last thing said be scrolled up clear of it.
//
// What a paste carries is read while the paste is being said, since a
// clipboard's items are gone after it, and is decided by `pasted.ts`. A
// picture of a kind no browser shows (what WSLg hands over from Windows
// may be a BMP or a TIFF) is drawn again here as a PNG before it goes, and
// goes as it came where it cannot be drawn. Nothing is fetched: a picture
// named only by an address somewhere else is said not to be there.

import { useRef, useState } from 'preact/hooks';
import type { Attachment } from '../api.ts';
import { api } from '../api.ts';
import { dataOf, drawnAgain, PICTURES, pasteOf, pasteSaid, pastedName } from '../pasted.ts';
import { fileSize } from '../util.ts';
import { kindOf } from '../filekind.ts';
import { endKept } from '../peeked.ts';
import { Peek } from './peek.tsx';
import { cameSaid, queueSaid } from '../attachmany.ts';
import type { Waiting } from './attachmany.tsx';

export function Clip() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true">
      <path d="M10.6 4.2 5.5 9.3a1.6 1.6 0 0 0 2.3 2.3l5.4-5.4a3 3 0 0 0-4.3-4.3L3.4 7.4a4.4 4.4 0 0 0 6.2 6.2l4.1-4.1" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
    </svg>
  );
}

/**
 * What is waiting to go with the message, each a small square in a row in the box, under what is written (cards 896, 1128): a picture as a small
 * one of itself, anything else as its kind (`PDF`, `TXT`), each called by its name and size where it is pointed at and
 * to a screen reader, with what takes it off on its corner. Under each its name, on one line, cut short with its ending
 * kept (card 932). Pressed, or Enter on it, it opens to be looked at before it goes (`peek.tsx`). Several wrap, and
 * scroll in the row past three lines. Every square is one size, a picture fitted inside it (card 1184).
 *
 * What is still on its way is a square at once, greyed, with how much of it has gone, and its x takes it out of the
 * queue and stops its send; a line over them says which is going of how many (`attachmany.tsx`). With several, Remove
 * all takes off what arrived and empties the queue.
 */
export function Attaching({ attached, waiting = [], arrived = 0, onRemove, onRemoveWaiting, onRemoveAll }: { attached: Attachment[]; waiting?: Waiting[]; arrived?: number; onRemove: (one: Attachment) => void; onRemoveWaiting?: (key: number) => void; onRemoveAll?: () => void }) {
  const strip = useRef<HTMLDivElement>(null);
  const shown = attached.length > 0 || waiting.length > 0;
  const [looked, setLooked] = useState<string | null>(null);
  // Taken off while it is looked at, it is looked at no more.
  const lookedAt = attached.find((one) => one.id === looked) ?? null;
  if (!shown) return null;
  const all = waiting.length > 0 || attached.length > 2;
  return (
    <>
    <div class="attaching" aria-label="Attached" ref={strip}>
      {all && (
        <span class="attaching-line">
          {waiting.length > 0 && (
            <span class="faint attaching-said" role="status">
              {queueSaid(arrived, arrived + waiting.length)}
            </span>
          )}
          {onRemoveAll && (
            <button type="button" class="ghost link attaching-all" onClick={onRemoveAll}>
              Remove all
            </button>
          )}
        </span>
      )}
      {attached.map((one) => {
        const called = `${one.name} (${fileSize(one.size)})`;
        const picture = PICTURES.includes(one.media);
        return (
          <span key={one.id} class="attaching-item">
            <span class={picture ? 'attaching-tile attaching-picture' : 'attaching-tile attaching-one'} title={called}>
              <button type="button" class="attaching-open" aria-label={`Look at ${called}`} onClick={() => setLooked(one.id)}>
                {picture ? (
                  <img src={api.attachmentUrl(one.id)} alt={one.name} />
                ) : (
                  <span class="attaching-kind" role="img" aria-label={called}>
                    <FileMark />
                    <span class="attaching-kind-word">{kindOf(one.name, one.media)}</span>
                  </span>
                )}
              </button>
              <button class="ghost icon attaching-off" aria-label={`Remove ${one.name}`} title="Do not attach it" onClick={() => onRemove(one)}>
                ×
              </button>
            </span>
            <Named name={one.name} />
          </span>
        );
      })}
      {waiting.map((one) => {
        const came = cameSaid(one.sent, one.size, one.going);
        return (
          <span key={`waiting-${one.key}`} class="attaching-item attaching-waiting" data-going={one.going || undefined}>
            <span class="attaching-tile attaching-queued">
              <span class="attaching-kind" role="img" aria-label={`${one.name} (${fileSize(one.size)}): ${came}`}>
                <FileMark />
                <span class="attaching-kind-word">{kindOf(one.name, one.media)}</span>
              </span>
              <progress class="attaching-came" max={Math.max(one.size, 1)} value={one.sent} aria-hidden="true" />
              {onRemoveWaiting && (
                <button class="ghost icon attaching-off" aria-label={`Remove ${one.name}`} title={one.going ? 'Stop sending it' : 'Do not send it'} onClick={() => onRemoveWaiting(one.key)}>
                  ×
                </button>
              )}
            </span>
            <Named name={one.name} />
          </span>
        );
      })}
    </div>
    {/* Beside the strip and not in it, which scrolls and cuts off what is past its edge. */}
    {lookedAt && <Peek one={lookedAt} onClose={() => setLooked(null)} />}
    </>
  );
}

/** Its name under its square, whole where it is pointed at; cut, it keeps its ending (`endKept`). */
function Named({ name }: { name: string }) {
  const [start, end] = endKept(name);
  return (
    <span class="attaching-name" title={name} aria-hidden="true">
      <span class="attaching-name-start">{start}</span>
      {end && <span class="attaching-name-end">{end}</span>}
    </span>
  );
}

/** A sheet with its corner turned: a file that is no picture, over the word for its kind. */
function FileMark() {
  return (
    <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">
      <path d="M4.5 1.8h6l3.6 3.6v10.2a.9.9 0 0 1-.9.9H4.5a.9.9 0 0 1-.9-.9V2.7a.9.9 0 0 1 .9-.9z M10.5 1.8v3.6h3.6" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" />
    </svg>
  );
}

/** A picture of a kind no browser shows, drawn again as a PNG; as it came where it cannot be. */
async function drawn(file: File): Promise<File> {
  if (!drawnAgain(file.type)) return file;
  try {
    const bitmap = await createImageBitmap(file);
    const canvas = document.createElement('canvas');
    canvas.width = bitmap.width;
    canvas.height = bitmap.height;
    const drawing = canvas.getContext('2d');
    if (!drawing) return file;
    drawing.drawImage(bitmap, 0, 0);
    bitmap.close();
    const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/png'));
    return blob ? new File([blob], file.name, { type: 'image/png' }) : file;
  } catch {
    return file;
  }
}

/** Each file as it is to go: drawn again where it must be, and called something worth reading. */
async function prepared(files: File[]): Promise<File[]> {
  const at = new Date();
  const taken: string[] = [];
  const ready: File[] = [];
  for (const file of files) {
    const one = await drawn(file);
    const name = pastedName(one.name, one.type, at, taken);
    taken.push(name);
    ready.push(name === one.name ? one : new File([one], name, { type: one.type, lastModified: one.lastModified }));
  }
  return ready;
}

/**
 * What a paste into the composer does: files and pictures are attached,
 * with no text put in beside them; anything else is the browser's to
 * put in, and the line under the box says what was not there to attach.
 */
export function pasted(event: ClipboardEvent, attach: (files: File[]) => Promise<void>, say: (line: string | null) => void) {
  const clipboard = event.clipboardData;
  if (!clipboard) return;
  const paste = pasteOf({
    files: [...clipboard.files],
    // Asked for now: what the items hold is gone once the paste has been said.
    items: [...clipboard.items].map((item) => ({ kind: item.kind, file: item.kind === 'file' ? item.getAsFile() : null })),
    html: clipboard.getData('text/html'),
    text: clipboard.getData('text/plain'),
  });
  say(pasteSaid(paste));
  if (paste.take === 'files') {
    event.preventDefault();
    void prepared(paste.files).then(attach);
  } else if (paste.take === 'inline') {
    // Decoded here and now, so that where none can be read the text is still the browser's to put in.
    const files = paste.sources.flatMap((src) => {
      const data = dataOf(src);
      return data ? [new File([data.bytes as BlobPart], '', { type: data.type })] : [];
    });
    if (files.length === 0) return;
    event.preventDefault();
    void prepared(files).then(attach);
  }
}

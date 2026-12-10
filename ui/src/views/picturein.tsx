// Where a picture a person puts in a topic's text is kept: attached to the
// topic, which is a record (`POST /api/records/<id>/attachments`), and so
// read by whoever may read the topic and nobody else. The text names it by
// the attachment's id (`attachment:<id>`, `pictures.ts`), which neither a
// revision nor a new title changes. The post's editor takes a picture
// pasted, dropped or chosen (`write/pictured.ts`); a reply's box does the
// same here, putting each on a line of its own where the caret is.

import { useRef, useState } from 'preact/hooks';
import { upload } from '../api.ts';
import { ATTACHED, captionOf, CHOSEN, mediaOf, takenIn, withPictures } from '../pictures.ts';
import { refusedBefore } from '../recordfiles.ts';
import { attempt, toast } from '../store.ts';
import type { Picturing, Put } from '../write/pictured.ts';
import { Clip, pasted } from './attaching.tsx';
import { toAttach } from './attachmany.tsx';

/** What a file attached to a record is, as the daemon hands it back. */
interface Attached {
  id: string;
  name: string;
  media: string;
}

/** Attaches a file to `record`: what it is, or `null` where it was refused, which is said. */
async function attachTo(record: string, file: File): Promise<Attached | null> {
  const refused = refusedBefore(file);
  if (refused) {
    toast(refused, true);
    return null;
  }
  return (await attempt(() => upload<Attached>(`/records/${encodeURIComponent(record)}/attachments`, file))) ?? null;
}

/** How the editor of a text of `record` takes pictures: each attached, and written as the attachment it is. */
export const picturingOf = (record: string): Picturing => ({
  record,
  attach: async (files) => (await attachedAll(record, files)).map((one) => ({ to: `${ATTACHED}${one.id}`, caption: captionOf(one.name, one.media), picture: true, name: one.name })),
});

/**
 * How a box of a record's form takes files (a card's details): each attached to `record`, a picture or a page
 * drawn where it is put, anything else a link to it by its name. A link to one is read by whoever may read the
 * record, as the record's Attachments tab lists it.
 */
export const attachingOf = (record: string): Picturing => ({
  record,
  attach: async (files) => {
    const put: Put[] = [];
    for (const file of await toAttach(files)) {
      const one = await attachTo(record, file);
      if (one) put.push({ to: `${ATTACHED}${one.id}`, caption: captionOf(one.name, one.media), picture: takenIn(one.media || mediaOf(file)), name: one.name });
    }
    return put;
  },
});

/** Those of `files` that are put in a text, attached to `record`; any other is said not to be. */
async function attachedAll(record: string, files: File[]): Promise<Attached[]> {
  const taken: Attached[] = [];
  const pictures = files.filter((file) => {
    if (takenIn(mediaOf(file))) return true;
    toast(`${file.name || 'That file'} is not a picture, a page, a video or a sound, so it is not put in the text.`, true);
    return false;
  });
  // Any too large named in one line, and many asked about first, as everywhere files are attached (card 1184).
  for (const file of await toAttach(pictures)) {
    const one = await attachTo(record, file);
    if (one) taken.push(one);
  }
  return taken;
}

/**
 * What lets a box of plain text (a reply's) take pictures: pasted or
 * dropped on it, or chosen with its button, each is attached to `record`
 * and written in where the caret is. `text` is what the box holds now.
 */
export function usePicturesIn(record: string, text: string, onText: (text: string) => void) {
  const held = useRef<HTMLElement>(null);
  const latest = useRef(text);
  latest.current = text;
  const [arriving, setArriving] = useState(0);
  const take = async (files: File[]) => {
    if (files.length === 0) return;
    setArriving((now) => now + 1);
    const taken = await attachedAll(record, files);
    setArriving((now) => now - 1);
    if (taken.length === 0) return;
    const area = held.current?.querySelector('textarea');
    const at = area ? area.selectionEnd : latest.current.length;
    const done = withPictures(
      latest.current,
      at,
      taken.map((one) => ({ caption: captionOf(one.name, one.media), to: `${ATTACHED}${one.id}`, place: null })),
    );
    onText(done.text);
    if (!area) return;
    // Put in at once with the caret after them, as a name chosen is (`TagBox`).
    area.value = done.text;
    area.setSelectionRange(done.caret, done.caret);
    area.focus();
  };
  const chooser = useRef<HTMLInputElement>(null);
  return {
    held,
    arriving: arriving > 0,
    onPaste: (event: ClipboardEvent) => pasted(event, take, (line) => line && toast(line, true)),
    onDragOver: (event: DragEvent) => {
      if (event.dataTransfer?.types.includes('Files')) event.preventDefault();
    },
    onDrop: (event: DragEvent) => {
      const files = [...(event.dataTransfer?.files ?? [])];
      if (files.length === 0) return;
      event.preventDefault();
      void take(files);
    },
    /** The button that chooses a picture, an SVG, a page, a video or a sound from the device, and the chooser it opens. */
    chooseButton: (
      <>
        <input
          ref={chooser}
          type="file"
          hidden
          multiple
          accept={CHOSEN}
          onChange={(event) => {
            const files = [...(event.currentTarget.files ?? [])];
            event.currentTarget.value = '';
            void take(files);
          }}
        />
        <button type="button" class="ghost topic-reply-picture" title="Put in a picture, a diagram as SVG, a page, a video or a sound" aria-label="Attach a picture, a page, a video or a sound" onClick={() => chooser.current?.click()}>
          <Clip />
        </button>
      </>
    ),
  };
}

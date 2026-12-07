// A file attached, looked at in a dialog of its own and changed by nothing in it (card 932): one waiting to go with
// the next message (`attaching.tsx`), or one posted that is a file and not a picture or a page (`attached.tsx`). A
// picture is shown as itself, a CSV or TSV as a table, text and code as their lines, a PDF as the browser shows one
// where it can, and anything else is said not to be shown here. It is read from the daemon's own copy
// (`api.attachmentUrl`) and only as far as is shown (`peeked.ts`): the page stops reading there.

import { createPortal } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { api, pageKey } from '../api.ts';
import type { Attachment } from '../api.ts';
import { kindOf } from '../filekind.ts';
import { enoughOfTable, linesOf, moreSaid, peekKind, TABLE_MOST, tableOf, tabbed, TEXT_MOST } from '../peeked.ts';
import type { Read } from '../peeked.ts';
import { Modal } from '../ui.tsx';
import { fileSize } from '../util.ts';

/** Reads a file attached until `enough` says so or `most` bytes are read, and no further. */
async function readSome(one: Attachment, most: number, enough: (text: string) => boolean = () => false): Promise<Read> {
  const response = await fetch(api.attachmentUrl(one.id), { credentials: 'same-origin', headers: pageKey() }).catch(() => null);
  if (!response?.ok || !response.body) throw new Error(`${one.name} could not be read.`);
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let [text, bytes, whole] = ['', 0, false];
  for (;;) {
    const { done, value } = await reader.read();
    if (done) {
      whole = true;
      text += decoder.decode();
      break;
    }
    bytes += value.byteLength;
    text += decoder.decode(value, { stream: true });
    // All of it read, it is whole, whether or not the end was yet said.
    if (bytes >= one.size) whole = true;
    if (whole || bytes >= most || enough(text)) {
      void reader.cancel().catch(() => undefined);
      if (whole) text += decoder.decode();
      break;
    }
  }
  return { text, bytes, whole };
}

/** What a file waiting or posted shows of itself, in a dialog with its name, its size and Close; `saves` offers a copy of it to be saved. */
export function Peek({ one, onClose, saves = false }: { one: Attachment; onClose: () => void; saves?: boolean }) {
  // On the page's body: what it is opened from may lie in a layer of its own (the strip over the composer does), under
  // the drawer and the panels.
  return createPortal(
    <Modal wide class="peek" onClose={onClose}>
      <div class="peek-head">
        <strong class="truncate" title={one.name}>
          {one.name}
        </strong>
        <span class="faint peek-size">
          {kindOf(one.name, one.media)} · {fileSize(one.size)}
        </span>
        <span class="grow" />
        {saves && (
          <a class="peek-save" href={api.attachmentUrl(one.id)} download={one.name}>
            Save a copy
          </a>
        )}
        <button type="button" class="ghost peek-close" title="Close (Esc)" onClick={onClose}>
          Close
        </button>
      </div>
      <PeekBody one={one} />
    </Modal>,
    document.body,
  );
}

/** What a file shows of itself, by its kind: also the body of the viewer of what is attached (`carousel.tsx`). */
export function PeekBody({ one }: { one: Attachment }) {
  const kind = peekKind(one.name, one.media);
  return (
    <div class={`peek-body peek-${kind}`}>
      {kind === 'picture' && <img src={api.attachmentUrl(one.id)} alt={one.name} />}
      {kind === 'pdf' && (
        <>
          <iframe src={api.attachmentUrl(one.id)} title={one.name} />
          <p class="faint peek-note">Where the browser shows no PDF here, Save a copy opens it.</p>
        </>
      )}
      {kind === 'table' && <PeekTable one={one} />}
      {kind === 'text' && <PeekText one={one} />}
      {kind === 'none' && (
        <p class="peek-none">
          {one.name} is {kindOf(one.name, one.media) === 'File' ? 'a file' : `a ${kindOf(one.name, one.media)} file`} of {fileSize(one.size)}, which cannot be shown here.
        </p>
      )}
    </div>
  );
}

/** Reads `one` with `read`, saying so meanwhile and what went wrong where it did. */
function useRead<T>(one: Attachment, read: () => Promise<T>): { got: T | null; wrong: string | null } {
  const [got, setGot] = useState<T | null>(null);
  const [wrong, setWrong] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    read().then(
      (done) => !gone && setGot(done),
      (error: unknown) => !gone && setWrong(error instanceof Error ? error.message : String(error)),
    );
    return () => {
      gone = true;
    };
  }, [one.id]);
  return { got, wrong };
}

/** A CSV or TSV: its header, its first rows, and how many more there are; scrolled both ways. */
function PeekTable({ one }: { one: Attachment }) {
  const { got, wrong } = useRead(one, async () => tableOf(await readSome(one, TABLE_MOST, enoughOfTable), one.size, tabbed(one.name, one.media)));
  if (wrong) return <p class="peek-none">{wrong}</p>;
  if (!got) return <p class="faint peek-note">Reading…</p>;
  const more = moreSaid(got);
  return (
    <>
      <div class="peek-scroll" tabIndex={0} aria-label={`The first rows of ${one.name}`}>
        <table class="peek-table">
          <thead>
            <tr>
              {got.head.map((cell, nth) => (
                <th key={nth}>{cell}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {got.rows.map((row, nth) => (
              <tr key={nth}>
                {row.map((cell, at) => (
                  <td key={at}>{cell}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {more && <p class="faint peek-note peek-more">{more}</p>}
    </>
  );
}

/** Text, Markdown, JSON or code: its lines, numbered, as far as `TEXT_MOST` reaches. */
function PeekText({ one }: { one: Attachment }) {
  const { got, wrong } = useRead(one, () => readSome(one, TEXT_MOST));
  if (wrong) return <p class="peek-none">{wrong}</p>;
  if (!got) return <p class="faint peek-note">Reading…</p>;
  const lines = linesOf(got);
  return (
    <>
      <div class="peek-scroll" tabIndex={0} aria-label={`The text of ${one.name}`}>
        <ol class="peek-lines">
          {lines.map((line, nth) => (
            <li key={nth}>{line || '​'}</li>
          ))}
        </ol>
      </div>
      {!got.whole && (
        <p class="faint peek-note peek-more">
          The first {fileSize(got.bytes)} of {fileSize(one.size)} is shown.
        </p>
      )}
    </>
  );
}

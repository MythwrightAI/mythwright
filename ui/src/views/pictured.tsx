// A picture in what somebody wrote, drawn (`pictures.ts` reads it): a
// file attached to what the text is of (a topic), drawn at most as wide as
// the column, with its caption under it where it stands as a figure; an
// SVG the same, which is how a diagram is shown in this version; an
// attached page drawn in place as a channel draws a view, in the same box
// with the same rules (`viewframe.tsx`), and as a figure with Open larger
// and Full screen beside its caption (`viewshown.tsx`). A picture that
// cannot be read (it was removed, or is not the reader's to see) is a
// short line saying so, and one somewhere else is a link that is never
// fetched. A video or a sound attached (or, in a document, a file of the
// project beside it) is played in place in the browser's own player, with
// its controls, reading only how long it is until it is played and never
// playing by itself; the daemon hands it a part at a time as the player
// asks (`Range`), so a long film starts at once and is played from
// anywhere. A picture attached, pressed, opens over the window among the
// pictures attached to what the text is of (`carousel.tsx`, card 994): a
// comment's on a card, a page's.
//
// What is attached to a record is read once for the page, whichever of its
// texts asks first, and again as something is attached to it or taken
// away (`record.attached`, `record.detached`): that is what tells a page
// from a picture. The editor draws a picture by the same function.

import { signal } from '@preact/signals';
import type { Signal } from '@preact/signals';
import { useEffect, useState } from 'preact/hooks';
import { call, projectFileUrl, shown } from '../api.ts';
import { openTab } from '../store.ts';
import type { Filed } from '../write/pictured.ts';
import type { Attachment } from '../api.ts';
import { stream } from '../events.ts';
import { drawnAs, elsewhereSaid, missingSaid, VIEW_MEDIA } from '../pictures.ts';
import type { Picture } from '../pictures.ts';
import { viewedAs } from '../carousel.ts';
import { classes } from '../util.ts';
import { Carousel } from './carousel.tsx';
import { ViewFrame } from './viewframe.tsx';
import { ShownView } from './viewshown.tsx';

/** Something attached to a record, as much of it as drawing a picture needs. */
interface Listed {
  id: string;
  name: string;
  media: string;
  size: number;
}

/** How tall a view in a text may be before it scrolls. */
const VIEW_TALLEST = 480;

/** What is attached to each record a text asked about: `null` until it is read, and nothing where it may not be read. */
const listed = new Map<string, Signal<Listed[] | null>>();
let following = false;

function readListed(record: string): void {
  const kept = listed.get(record);
  if (!kept) return;
  call<{ attachments: Listed[] }>('GET', `/records/${encodeURIComponent(record)}/attachments`).then(
    (read) => (kept.value = read.attachments),
    () => (kept.value = []),
  );
}

/** What is attached to `record`, read the first time a text of it is drawn, and followed from then on. */
function listedOf(record: string): Signal<Listed[] | null> {
  if (!following) {
    following = true;
    stream.on(
      ['record.attached', 'record.detached'],
      (event) => {
        const of = event.data['id'];
        if (typeof of === 'string' && listed.has(of)) readListed(of);
      },
      // Where the stream may have missed some, each is read again.
      () => listed.forEach((_, record) => readListed(record)),
    );
  }
  let kept = listed.get(record);
  if (!kept) {
    kept = signal<Listed[] | null>(null);
    listed.set(record, kept);
    readListed(record);
  }
  return kept;
}

/** A file of the project pressed in a text: opened as itself, in place of whatever a browser would do with its address. */
function opened(event: MouseEvent, project: string, path: string): void {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.button !== 0) return;
  event.preventDefault();
  openTab({ kind: 'file', project, path });
}

/** Where the file of an attachment is fetched from, by the page or its browser. */
export const pictureFile = (id: string) => shown(`/api/attachments/${encodeURIComponent(id)}`);

/** A video or a sound in the browser's own player: its controls, how long it is read first, nothing played unasked. */
function Played({ src, as, caption, figure, onError }: { src: string; as: 'video' | 'sound'; caption: string; figure: boolean; onError: () => void }) {
  const said = { src, controls: true, preload: 'metadata' as const, title: figure ? undefined : caption || undefined, 'aria-label': caption || undefined, onError };
  return as === 'video' ? <video class="picture-video" playsInline {...said} /> : <audio class="picture-sound" {...said} />;
}

/**
 * A picture where it is written: as a figure of its own (`figure`), with
 * its caption under it and standing where it said, or in its line among
 * words. `record` is what the text is of, whose attachments it may name;
 * `still` is for the editor, where pressing it chooses it and opens nothing.
 */
export function Pictured({
  picture,
  record,
  files,
  figure,
  still,
  viewing: opens,
  onViewed,
}: {
  picture: Picture;
  record: string | null;
  files?: Filed | null;
  figure: boolean;
  still?: boolean;
  /** In the editor, where pressing it chooses it: that its bar's Open was pressed, and what is told when it is closed. */
  viewing?: boolean;
  onViewed?: () => void;
}) {
  const attached = record ? listedOf(record).value : null;
  const drawn = drawnAs(picture, attached, files?.document);
  // Which address could not be read, and as what: a picture led elsewhere since is tried anew, and so is one tried as a
  // picture before the record's attachments said it is a film or a sound.
  const [failed, setFailed] = useState<string | null>(null);
  // Which picture is open over the window, by its id, from pressing this one (or its Open, in the editor).
  const [viewing, setViewing] = useState<string | null>(null);
  useEffect(() => {
    if (!opens) return;
    if (drawn.as === 'picture') setViewing(drawn.id);
    // Nothing to look at whole (a page, a file): told at once, so that Open can be pressed again.
    else onViewed?.();
  }, [opens]);
  // Only what is fetched to be drawn or played can fail so; and only as what it failed as (`tried`): one tried as a
  // picture before the record's attachments were read may be a page, a film or a sound.
  const tried = `${drawn.as} ${picture.to}`;
  const missing = failed === tried && (drawn.as === 'picture' || drawn.as === 'here' || drawn.as === 'video' || drawn.as === 'sound');
  const caption = picture.caption.trim();
  let shownAs;
  if (drawn.as === 'written') return <span class="prose-picture-written">{drawn.text}</span>;
  if (drawn.as === 'link') {
    const said = elsewhereSaid(picture);
    shownAs = (
      <a class="picture-elsewhere" href={drawn.to} target="_blank" rel="noopener noreferrer" title={said.title}>
        {said.words}
      </a>
    );
  } else if (missing) {
    shownAs = (
      <span class="faint picture-missing" role="note">
        {missingSaid(picture)}
      </span>
    );
  } else if (drawn.as === 'video' || drawn.as === 'sound') {
    shownAs = <Played src={pictureFile(drawn.id)} as={drawn.as} caption={caption} figure={figure} onError={() => setFailed(tried)} />;
  } else if (drawn.as === 'view') {
    const one = attached?.find((it) => it.id === drawn.id);
    const page = { id: drawn.id, name: caption || one?.name || 'A page', media: VIEW_MEDIA, size: one?.size ?? 0 };
    // As a figure, read, the ways to look at it larger are under it, beside its caption.
    if (figure && !still) return <ViewFigure page={page} place={picture.place ?? 'across'} caption={caption} saved={one?.name ?? page.name} />;
    shownAs = <ViewFrame attachment={page} tallest={VIEW_TALLEST} />;
  } else if (drawn.as === 'here') {
    // Only a text that is a document of a project's is read for paths.
    const project = files?.project ?? '';
    const path = drawn.path;
    const name = path.split('/').pop() ?? path;
    if (drawn.shown === 'video' || drawn.shown === 'sound') {
      shownAs = <Played src={projectFileUrl(project, path)} as={drawn.shown} caption={caption} figure={figure} onError={() => setFailed(tried)} />;
    } else if (drawn.shown === 'picture') {
      const img = <img class="picture-drawn" src={projectFileUrl(project, path)} alt={caption} title={figure ? undefined : caption || undefined} loading="lazy" onError={() => setFailed(tried)} />;
      // Pressed, it opens as itself, full size, among the pictures of its folder.
      shownAs = still ? (
        img
      ) : (
        <a class="picture-open" href={projectFileUrl(project, path)} title={caption ? `${caption}: open it` : `Open ${name}`} onClick={(event) => opened(event, project, path)}>
          {img}
        </a>
      );
    } else {
      shownAs = (
        <a class="picture-file" href={projectFileUrl(project, path)} title={`Open ${name}`} onClick={(event) => opened(event, project, path)}>
          {caption || name}
        </a>
      );
    }
  } else if (drawn.as === 'file') {
    shownAs = (
      <a class="picture-file" href={pictureFile(drawn.id)} download={drawn.name} title="Save a copy of it">
        {caption || drawn.name}
      </a>
    );
  } else {
    const img = <img class="picture-drawn" src={pictureFile(drawn.id)} alt={caption} title={figure ? undefined : caption || undefined} loading="lazy" onError={() => setFailed(tried)} />;
    // Pressed, it opens whole over the window, the other pictures of the text's record a step away: a diagram too wide
    // for the column is read there. With a key held, or by the browser's own ways, it opens in a tab of its own.
    shownAs = still ? (
      img
    ) : (
      <a
        class="picture-open"
        href={pictureFile(drawn.id)}
        target="_blank"
        rel="noopener noreferrer"
        title={caption ? `${caption}: open it whole` : 'Open it whole'}
        onClick={(event) => {
          if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
          event.preventDefault();
          setViewing(drawn.id);
        }}
      >
        {img}
      </a>
    );
    // Drawn the same way whether it is open or not: the picture pressed stays the element it was, and the keyboard goes
    // back to it as the viewer closes.
    const pictures = (attached ?? []).filter((one) => viewedAs(one) === 'picture');
    const items = pictures.some((one) => one.id === drawn.id) ? pictures : [{ id: drawn.id, name: caption || 'A picture', media: 'image/png', size: 0 }];
    shownAs = (
      <>
        {shownAs}
        {viewing && (
          <Carousel
            items={items}
            at={Math.max(0, items.findIndex((one) => one.id === viewing))}
            onAt={(at) => setViewing(items[at]?.id ?? null)}
            onClose={() => {
              setViewing(null);
              onViewed?.();
            }}
          />
        )}
      </>
    );
  }
  if (!figure) return <span class={classes('prose-picture', `drawn-${drawn.as}`)}>{shownAs}</span>;
  // What could not be read is said in its line, and needs no caption under it.
  const captioned = caption && !missing && drawn.as !== 'link';
  return (
    <figure class={classes('prose-figure', `place-${picture.place ?? 'across'}`, `drawn-${drawn.as}`, missing && 'missing')} data-place={picture.place ?? 'across'}>
      {shownAs}
      {captioned && <figcaption>{caption}</figcaption>}
    </figure>
  );
}

/** A view standing as a figure: its box, and under it its caption with Open larger and Full screen beside it. */
function ViewFigure({ page, place, caption, saved }: { page: Attachment; place: string; caption: string; saved: string }) {
  const save = (
    <a href={pictureFile(page.id)} download={saved} title="Save a copy of it">
      Save a copy of it
    </a>
  );
  return (
    <figure class={classes('prose-figure', `place-${place}`, 'drawn-view', 'offers', caption && 'captioned')} data-place={place}>
      <ShownView
        attachment={page}
        tallest={VIEW_TALLEST}
        // Before the caption, which is a figure's last: the grid puts them on one line.
        foot={(offers) => (
          <>
            <div class="prose-view-acts">{offers}</div>
            {caption && <figcaption>{caption}</figcaption>}
          </>
        )}
        opened={() => save}
      />
    </figure>
  );
}

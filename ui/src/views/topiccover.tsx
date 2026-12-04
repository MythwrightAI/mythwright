// A page's cover, as Notion has one: a wide picture across the top of a
// topic's page, above its icon and title, which the icon overlaps at its
// foot. The band is as wide as the page and of a height of its own
// (`pagecovers.css`), and its picture fills it (`object-fit: cover`) from
// where the page keeps it (`cover_position`).
//
// For whoever may change the page, Add cover stands beside Add icon where
// the head is pointed at, and opens the picker (`CoverPicker`): Gallery
// (gradients and colours made of the theme's own, so that each reads in
// the light and the dark), Upload (a picture chosen, pasted or dropped,
// attached to the topic, so that only whoever may read the topic reads
// it) and Library (the pictures of the project's libraries, read as the
// library is). On the cover, where it is pointed at (always under a
// finger): Change cover, Reposition (drag the picture up or down, then
// Save position) and Remove. Each is a change of the topic's `cover` and
// `cover_position` fields through the door any record is changed by, with
// its line of history (`set` of the page). Nothing is fetched from
// anywhere: what the field says is one of its kinds, or no cover.

import { createPortal } from 'preact/compat';
import { tabRound } from '../ui.tsx';
import { useEffect, useRef, useState } from 'preact/hooks';
import { api, projectFileUrl, upload } from '../api.ts';
import { tagOf } from '../pageicon.ts';
import { COVER_COLOURS, coverCalled, coverOf, coverWritten, dragged, GRADIENTS, isPicture, libraryPictures, overOf, positionOf } from '../pagecover.ts';
import type { Cover } from '../pagecover.ts';
import { DRAWN_PICTURES } from '../pictures.ts';
import { refusedBefore } from '../recordfiles.ts';
import type { TopicWhole } from '../topicpage.ts';
import { placed } from '../icons.ts';
import { attempt, toast } from '../store.ts';
import { classes } from '../util.ts';
import { pasted } from './attaching.tsx';
import { SlideMark } from './slidemark.tsx';

/** What changes the page's fields, and says whether it was kept. */
type Set = (fields: Record<string, unknown>) => Promise<unknown>;

/** Where a picture cover is read from: the topic's attachment, or the project's file; nothing for one of the gallery's. */
function pictureUrl(cover: Cover, topic: TopicWhole): string | null {
  if (cover.kind === 'attachment') return api.attachmentUrl(cover.id);
  if (cover.kind === 'library') return topic.project ? projectFileUrl(topic.project, cover.path) : null;
  return null;
}

/** The class a gallery's cover is drawn with: its gradient's, or its colour's tag. */
function fillOf(cover: Cover): string {
  if (cover.kind === 'gradient') return `topic-cover-fill cover-gradient-${cover.name}`;
  if (cover.kind === 'colour') return `topic-cover-fill cover-colour tag-${tagOf(cover.name)}`;
  return 'topic-cover-fill';
}

/** The band across the top of the page, where it has a cover; nothing where it has none. */
export function TopicCover({ topic, mayChange, onSet }: { topic: TopicWhole; mayChange: boolean; onSet: Set }) {
  const cover = coverOf(topic.cover);
  const [picking, setPicking] = useState(false);
  // Where the band is being moved to, while Reposition is on.
  const [moving, setMoving] = useState<number | null>(null);
  const [failed, setFailed] = useState(false);
  const band = useRef<HTMLDivElement>(null);
  const picture = useRef<HTMLImageElement>(null);
  const changer = useRef<HTMLButtonElement>(null);
  const grip = useRef<{ y: number; from: number; over: number } | null>(null);
  const url = cover ? pictureUrl(cover, topic) : null;
  useEffect(() => setFailed(false), [url]);
  useEffect(() => setMoving(null), [topic.cover]);
  if (!cover) return null;
  const at = moving ?? positionOf(topic.coverPosition);
  const over = () => {
    const img = picture.current;
    const box = band.current?.getBoundingClientRect();
    return img && box ? overOf({ width: img.naturalWidth, height: img.naturalHeight }, box) : 0;
  };
  const choose = (chosen: Cover | null) => {
    setPicking(false);
    changer.current?.focus({ preventScroll: true });
    void onSet({ cover: chosen ? coverWritten(chosen) : null, cover_position: null });
  };
  const save = async () => {
    if (moving === null) return;
    await onSet({ cover_position: moving });
    setMoving(null);
  };
  const shown = isPicture(cover) && url && !failed;
  return (
    <div
      ref={band}
      class={classes('topic-cover', moving !== null && 'is-moving')}
      data-cover={coverWritten(cover)}
      tabIndex={moving !== null ? 0 : undefined}
      aria-label={moving !== null ? 'Cover: drag the picture up or down, or use the arrow keys' : undefined}
      onPointerDown={(event) => {
        if (moving === null || event.button !== 0 || (event.target as HTMLElement).closest('button')) return;
        event.preventDefault();
        grip.current = { y: event.clientY, from: moving, over: over() };
        event.currentTarget.setPointerCapture(event.pointerId);
      }}
      onPointerMove={(event) => {
        const held = grip.current;
        if (held) setMoving(dragged(held.from, event.clientY - held.y, held.over));
      }}
      onPointerUp={() => (grip.current = null)}
      onPointerCancel={() => (grip.current = null)}
      onKeyDown={(event) => {
        if (moving === null) return;
        if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
          event.preventDefault();
          setMoving(Math.min(100, Math.max(0, moving + (event.key === 'ArrowUp' ? -5 : 5))));
        } else if (event.key === 'Enter') void save();
        else if (event.key === 'Escape') setMoving(null);
      }}
    >
      {shown ? (
        <img
          ref={picture}
          class="topic-cover-picture"
          src={url}
          alt=""
          draggable={false}
          style={`object-position: 50% ${at}%`}
          onError={() => setFailed(true)}
        />
      ) : (
        <div class={classes(fillOf(cover), isPicture(cover) && 'is-missing')} title={isPicture(cover) ? 'The picture could not be read here' : coverCalled(cover)} />
      )}
      {mayChange && moving === null && (
        <div class="topic-cover-acts">
          <button ref={changer} type="button" class="topic-cover-act" aria-expanded={picking} onClick={() => setPicking(!picking)}>
            Change cover
          </button>
          {shown && (
            <button type="button" class="topic-cover-act" onClick={() => setMoving(at)}>
              Reposition
            </button>
          )}
          <button type="button" class="topic-cover-act" onClick={() => choose(null)}>
            Remove
          </button>
        </div>
      )}
      {moving !== null && (
        <>
          <span class="topic-cover-hint" aria-hidden="true">
            Drag the picture to reposition
          </span>
          <div class="topic-cover-acts is-held">
            <button type="button" class="topic-cover-act topic-cover-save" onClick={() => void save()}>
              Save position
            </button>
            <button type="button" class="topic-cover-act" onClick={() => setMoving(null)}>
              Cancel
            </button>
          </div>
        </>
      )}
      {picking && <CoverPicker topic={topic} opener={changer} onChoose={choose} onClose={() => setPicking(false)} />}
    </div>
  );
}

/** Add cover, beside Add icon at the head of a page that has none, for whoever may change it. */
export function AddCover({ topic, onSet }: { topic: TopicWhole; onSet: Set }) {
  const [picking, setPicking] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  if (coverOf(topic.cover)) return null;
  const close = () => {
    setPicking(false);
    opener.current?.focus({ preventScroll: true });
  };
  return (
    <>
      <button ref={opener} type="button" class="ghost topic-add-cover" aria-expanded={picking} onClick={() => setPicking(!picking)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <rect x="3" y="4" width="18" height="16" rx="2" />
          <path d="m3 16 5-5 4 4 3-3 6 6" />
        </svg>
        Add cover
      </button>
      {picking && (
        <CoverPicker
          topic={topic}
          opener={opener}
          onChoose={(chosen) => {
            close();
            if (chosen) void onSet({ cover: coverWritten(chosen), cover_position: null });
          }}
          onClose={close}
        />
      )}
    </>
  );
}

/** What the picker offers. */
type Tab = 'gallery' | 'upload' | 'library';
const TABS: { tab: Tab; called: string }[] = [
  { tab: 'gallery', called: 'Gallery' },
  { tab: 'upload', called: 'Upload' },
  { tab: 'library', called: 'Library' },
];

/** What a file attached to a record is, as the daemon hands it back. */
interface Attached {
  id: string;
  name: string;
  media: string;
}

/** How wide and tall the picker is, where the window has the room. */
const WIDE = 480;
const TALL = 380;

/**
 * Where a cover is chosen: the gallery's, a picture uploaded, or one of the
 * project's library. It lies over the page under what opened it, kept in
 * the window, until a cover is chosen, something outside it is pressed, or
 * Escape. A picture uploaded is attached to the topic before it is chosen.
 */
export function CoverPicker({ topic, opener, onChoose, onClose }: { topic: TopicWhole; opener: { current: HTMLElement | null }; onChoose: (cover: Cover | null) => void; onClose: () => void }) {
  const panel = useRef<HTMLDivElement>(null);
  const chooser = useRef<HTMLInputElement>(null);
  const [tab, setTab] = useState<Tab>('gallery');
  const [sending, setSending] = useState(false);
  const chosen = coverOf(topic.cover);
  const chosenSaid = chosen ? coverWritten(chosen) : null;
  const where = () => {
    const size = { width: Math.min(WIDE, window.innerWidth - 16), height: Math.min(TALL, window.innerHeight - 16) };
    const at = opener.current?.getBoundingClientRect() ?? { left: 8, top: 8, bottom: 8 };
    return { ...size, ...placed(at, size, { width: window.innerWidth, height: window.innerHeight }) };
  };
  const [place, setPlace] = useState(where);

  const take = async (files: File[]) => {
    const file = files.find((one) => DRAWN_PICTURES.includes(one.type));
    if (!file) {
      toast(`${files[0]?.name || 'That file'} is not a picture, so it cannot be a cover.`, true);
      return;
    }
    const refused = refusedBefore({ name: file.name || 'That picture', size: file.size });
    if (refused) return toast(refused, true);
    setSending(true);
    const kept = await attempt(() => upload<Attached>(`/records/${encodeURIComponent(topic.id)}/attachments`, file));
    setSending(false);
    if (kept) onChoose({ kind: 'attachment', id: kept.id });
  };

  useEffect(() => {
    const inside = (target: EventTarget | null) => target instanceof Node && (panel.current?.contains(target) || opener.current?.contains(target));
    const away = (event: Event) => {
      if (!inside(event.target)) onClose();
    };
    const key = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.stopPropagation();
        onClose();
      }
    };
    const put = (event: Event) => {
      if (event.type === 'scroll' && event.target instanceof Node && panel.current?.contains(event.target)) return;
      setPlace(where());
    };
    window.addEventListener('pointerdown', away, true);
    window.addEventListener('keydown', key);
    window.addEventListener('resize', put);
    window.addEventListener('scroll', put, true);
    panel.current?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')?.focus({ preventScroll: true });
    return () => {
      window.removeEventListener('pointerdown', away, true);
      window.removeEventListener('keydown', key);
      window.removeEventListener('resize', put);
      window.removeEventListener('scroll', put, true);
    };
  }, []);

  // While Upload shows, a picture pasted anywhere is the one taken.
  useEffect(() => {
    if (tab !== 'upload') return;
    const paste = (event: ClipboardEvent) => pasted(event, take, (line) => line && toast(line, true));
    window.addEventListener('paste', paste);
    return () => window.removeEventListener('paste', paste);
  }, [tab]);

  const swatch = (cover: Cover) => {
    const said = coverWritten(cover);
    return (
      <button
        key={said}
        type="button"
        class={classes('coverpick-swatch', fillOf(cover), said === chosenSaid && 'chosen')}
        aria-label={coverCalled(cover)}
        aria-pressed={said === chosenSaid}
        title={coverCalled(cover)}
        data-cover={said}
        onClick={() => onChoose(cover)}
      />
    );
  };

  return createPortal(
    <div ref={panel} onKeyDown={(event) => panel.current && tabRound(event, panel.current)} class="coverpick" role="dialog" aria-label="Cover" style={`left:${place.left}px;top:${place.top}px;width:${place.width}px;height:${place.height}px`}>
      <div class="iconpick-shelves coverpick-tabs" role="tablist" aria-label="Where the cover comes from">
        {TABS.map((one) => (
          <button key={one.tab} type="button" role="tab" class="iconpick-shelf" aria-selected={tab === one.tab} onClick={() => setTab(one.tab)}>
            {one.called}
          </button>
        ))}
        <span class="grow" />
        {chosen && (
          <button type="button" class="ghost iconpick-remove" title="Remove the cover" onClick={() => onChoose(null)}>
            Remove
          </button>
        )}
        <SlideMark />
      </div>
      <div class="coverpick-body" role="tabpanel">
        {tab === 'gallery' && (
          <>
            <p class="coverpick-label">Gradients</p>
            <div class="coverpick-swatches">{GRADIENTS.map((name) => swatch({ kind: 'gradient', name }))}</div>
            <p class="coverpick-label">Colours</p>
            <div class="coverpick-swatches">{COVER_COLOURS.map((name) => swatch({ kind: 'colour', name }))}</div>
          </>
        )}
        {tab === 'upload' && (
          <div
            class={classes('coverpick-drop', sending && 'is-sending')}
            onDragOver={(event) => {
              if (event.dataTransfer?.types.includes('Files')) event.preventDefault();
            }}
            onDrop={(event) => {
              const files = [...(event.dataTransfer?.files ?? [])];
              if (files.length === 0) return;
              event.preventDefault();
              void take(files);
            }}
          >
            <input
              ref={chooser}
              class="coverpick-file"
              type="file"
              accept={DRAWN_PICTURES.join(',')}
              aria-label="A picture for the cover"
              onChange={(event) => {
                const files = [...(event.currentTarget.files ?? [])];
                event.currentTarget.value = '';
                void take(files);
              }}
            />
            <button type="button" class="primary coverpick-upload" disabled={sending} onClick={() => chooser.current?.click()}>
              {sending ? 'Uploading…' : 'Upload a picture'}
            </button>
            <p class="faint">Or paste one, or drop it here. It is attached to this page, and read by whoever may read the page.</p>
          </div>
        )}
        {tab === 'library' && <LibraryPictures topic={topic} chosen={chosenSaid} onChoose={onChoose} />}
      </div>
    </div>,
    document.body,
  );
}

/** The pictures of the page's project's libraries, each a tile: read as the library is. */
function LibraryPictures({ topic, chosen, onChoose }: { topic: TopicWhole; chosen: string | null; onChoose: (cover: Cover) => void }) {
  const project = topic.project;
  const [paths, setPaths] = useState<string[] | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    if (!project) return;
    let gone = false;
    void (async () => {
      try {
        const [tables, entries] = await Promise.all([api.collections(project), api.tree(project)]);
        const folders = tables.filter((one) => one.store === 'documents' && typeof one.at === 'string').map((one) => one.at as string);
        const found = libraryPictures(entries.filter((one) => !one.dir).map((one) => one.path), folders);
        if (!gone) setPaths(found);
      } catch (error) {
        if (!gone) setFailed(error instanceof Error ? error.message : String(error));
      }
    })();
    return () => {
      gone = true;
    };
  }, [project]);
  if (!project) return <p class="coverpick-none faint">This page is in a workspace, which has no library. Upload a picture instead, or move the page into a resource group.</p>;
  if (failed) return <p class="coverpick-none error-text">The library could not be read: {failed}</p>;
  if (paths === null) return <p class="coverpick-none faint">Reading the library</p>;
  if (paths.length === 0) return <p class="coverpick-none faint">The resource group's library has no pictures yet. Put one in it, or upload one here.</p>;
  return (
    <div class="coverpick-library">
      {paths.map((path) => {
        const said = `library:${path}`;
        return (
          <button key={path} type="button" class={classes('coverpick-tile', said === chosen && 'chosen')} title={path} data-cover={said} aria-pressed={said === chosen} onClick={() => onChoose({ kind: 'library', path })}>
            <img src={projectFileUrl(project, path)} alt="" loading="lazy" draggable={false} />
            <span class="coverpick-tile-name">{path.split('/').pop()}</span>
          </button>
        );
      })}
    </div>
  );
}

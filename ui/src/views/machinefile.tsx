// A file of this machine outside every project, in a tab of its own: a
// run's log opened from a table's cell. Its last part is read first, in
// letters of one width; it is searched (a match at a time, the one before
// and the one after), read further back on asking, and followed while it
// is written: the browser hears its size as it changes over a stream of
// its own (`/api/machine/follow`), told by the system and never looked
// for, and what was added is read from where the tab had read to. Kept to
// the end while it is read there; scrolled back, it stays where it was
// left until Jump to end.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { type Held, fileName, followed, held as merged, matches, opened, pieces, readFile, stepped } from '../machinefile.ts';
import { openTab, projects } from '../store.ts';
import { addressOf } from '../tab.ts';
import { classes } from '../util.ts';
import { Titled, copy } from './pagehead.tsx';
import { ApiError } from '../api.ts';

/** Whether long lines are wrapped, as the reader last said, for every file opened after while the page is open. */
let wrapping = false;

/** What is said where it is not read: plainly where it is gone, else the daemon's own sentence (where to add its folder). */
function refusal(err: unknown, path: string): string {
  if (err instanceof ApiError && err.status === 404) return `${fileName(path)} is gone: there is no file at ${path} any more. ${err.message}`;
  return err instanceof Error ? err.message : String(err);
}

/** How much more is read at once when the part before is asked for. */
const EARLIER = 256 * 1024;

/** How a number of bytes is said. */
function bytes(count: number): string {
  if (count < 1024) return `${count} B`;
  if (count < 1024 * 1024) return `${(count / 1024).toFixed(1)} KB`;
  return `${(count / 1024 / 1024).toFixed(1)} MB`;
}

/**
 * A file of this machine, read raw. In the drawer (`drawn`, a button's press: `views/pressed.tsx`) its name is the
 * drawer's title and is not said again.
 */
export function MachineFile({ path, drawn }: { path: string; drawn?: boolean }) {
  const [now, setNow] = useState<Held | null>(null);
  // Long lines wrapped, or scrolled sideways: the reader's, kept for every file while the page is open.
  const [wraps, setWraps] = useState(wrapping);
  const [refused, setRefused] = useState('');
  const [binary, setBinary] = useState<number | null>(null);
  const [follows, setFollows] = useState<'yes' | 'no' | 'gone'>('no');
  const [sought, setSought] = useState('');
  const [at, setAt] = useState(-1);
  const text = useRef<HTMLPreElement>(null);
  const find = useRef<HTMLInputElement>(null);
  // Read where every answer reads it, so that two never undo each other.
  const hand = useRef<Held | null>(null);
  // Kept at its end while it is read there.
  const stuck = useRef(true);
  // Where it was last scrolled to, which says whether a scroll went up.
  const lastTop = useRef(0);
  const take = (next: Held) => {
    hand.current = next;
    setNow(next);
  };

  useEffect(() => {
    let gone = false;
    hand.current = null;
    stuck.current = true;
    setNow(null);
    setRefused('');
    setBinary(null);
    // One reading at a time; a size heard meanwhile is read once it is over.
    let reading = false;
    let wanted = 0;
    const readTo = async (size: number) => {
      wanted = Math.max(wanted, size);
      if (reading) return;
      reading = true;
      try {
        for (;;) {
          const was = hand.current;
          if (was && wanted === was.upto) break;
          // Cut short (written over, or begun again): its last part again.
          const asked = !was || wanted < was.upto ? {} : { from: was.upto };
          const came = await readFile(path, asked);
          if (gone) return;
          if (came.binary) return setBinary(came.size);
          take(merged(asked.from === undefined ? null : hand.current, came));
          // A letter half written is read once the rest of it is.
          if (asked.from !== undefined && came.upto === asked.from) break;
          wanted = Math.max(wanted, came.upto);
          if (came.upto >= came.size && wanted <= came.upto) break;
          wanted = Math.max(wanted, came.size);
        }
      } catch (err) {
        if (!gone) setRefused(refusal(err, path));
      } finally {
        reading = false;
      }
    };
    void readTo(0);
    const stream = new EventSource(followed(path), { withCredentials: true });
    stream.onopen = () => !gone && setFollows('yes');
    stream.onmessage = (event) => {
      const said = JSON.parse(String(event.data)) as { size?: number };
      if (typeof said.size === 'number') {
        wanted = 0;
        void readTo(said.size);
      }
    };
    // Refused (taken off the folders, the file gone): it is read no more, and says so; a file gone from the disk is
    // said plainly, over what was read of it.
    stream.onerror = () => {
      if (stream.readyState !== EventSource.CLOSED || gone) return;
      setFollows('gone');
      readFile(path, { tail: 1 }).then(
        () => undefined,
        (err) => !gone && err instanceof ApiError && err.status === 404 && setRefused(refusal(err, path)),
      );
    };
    return () => {
      gone = true;
      stream.close();
    };
  }, [path]);

  const found = useMemo(() => matches(now?.text ?? '', sought), [now?.text, sought]);
  // Another word sought begins again from no match, said as it is written: an effect ran after the page was drawn, and
  // under load after an Enter pressed at once, which it then undid.
  const seek = (words: string) => {
    setSought(words);
    setAt(-1);
  };
  // Where it is read: at its end while it is read there, else where it was left.
  useLayoutEffect(() => {
    const box = text.current;
    if (box && stuck.current) box.scrollTop = box.scrollHeight;
  }, [now]);
  // And kept at its end as its box comes to another height while it is read there (the drawer it is in laid out
  // again, the window made smaller): a box made shorter under the end would leave the end below it, unfollowed.
  const shown = now !== null;
  useEffect(() => {
    const box = text.current;
    if (!box || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => {
      if (stuck.current) box.scrollTop = box.scrollHeight;
    });
    observer.observe(box);
    return () => observer.disconnect();
  }, [shown]);
  useLayoutEffect(() => {
    if (at < 0) return;
    text.current?.querySelector('.machinefile-match.now')?.scrollIntoView({ block: 'center' });
  }, [at, found]);

  const step = (way: 1 | -1) => {
    const next = stepped(found.length, at, way);
    if (next < 0) return;
    stuck.current = false;
    setAt(next);
  };
  const toEnd = () => {
    stuck.current = true;
    const box = text.current;
    if (box) box.scrollTop = box.scrollHeight;
  };
  const earlier = async () => {
    const was = hand.current;
    if (!was || was.from === 0) return;
    try {
      const came = await readFile(path, { upto: was.from, tail: EARLIER });
      stuck.current = false;
      take(merged(hand.current, came));
    } catch (err) {
      setRefused(refusal(err, path));
    }
  };

  let body: ComponentChildren;
  if (refused) {
    body = (
      <p class="machinefile-refused" role="alert">
        {refused}
      </p>
    );
  } else if (binary !== null) {
    body = <p class="machinefile-refused">This file is not text ({bytes(binary)}), so there is nothing to read here.</p>;
  } else if (!now) {
    body = <div class="empty">Opening {fileName(path)}</div>;
  } else {
    body = (
      <pre
        ref={text}
        class={classes('machinefile-text', wraps && 'wrapped')}
        tabIndex={0}
        aria-label={`What ${fileName(path)} says`}
        onScroll={(event) => {
          // Read there until it is scrolled up from where it was: a box made shorter under its end (the drawer laid out
          // again before the scroll that put it at its end is told) leaves it short of the end and is no reader's leaving.
          const box = event.currentTarget;
          const top = box.scrollTop;
          stuck.current = box.scrollHeight - top - box.clientHeight < 24 || (stuck.current && top >= lastTop.current);
          lastTop.current = top;
        }}
      >
        {now.from > 0 && (
          <button type="button" class="machinefile-earlier" onClick={() => void earlier()}>
            Read the {bytes(now.from)} before
          </button>
        )}
        {pieces(now.text, found, sought.length, at).map((one, nth) =>
          one.match === undefined ? (
            one.text
          ) : (
            <mark key={nth} class={classes('machinefile-match', one.match === at && 'now')}>
              {one.text}
            </mark>
          ),
        )}
      </pre>
    );
  }

  return (
    <div
      class="split machinefile"
      onKeyDown={(event) => {
        if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
          event.preventDefault();
          find.current?.focus();
          find.current?.select();
        }
      }}
    >
      <div class={classes('view-head machinefile-head', drawn && 'drawn')}>
        {drawn ? (
          <span class="faint machinefile-path" title={path}>
            {path}
          </span>
        ) : (
          <Titled>
            <h1 title={path}>{fileName(path)}</h1>
            <span class="faint machinefile-path">{path}</span>
          </Titled>
        )}
        <span class="grow" />
        {now && (
          <span class="faint machinefile-said" role="status">
            {bytes(now.size)}
            {follows === 'yes' ? ' · followed' : follows === 'gone' ? ' · no longer followed' : ''}
          </span>
        )}
        <div class="machinefile-bar">
          <input
            ref={find}
            type="search"
            class="machinefile-find"
            aria-label={`Find in ${fileName(path)}`}
            placeholder="Find"
            value={sought}
            onInput={(event) => seek(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter' || event.key === 'F3') {
                event.preventDefault();
                step(event.shiftKey ? -1 : 1);
              } else if (event.key === 'Escape' && sought) {
                event.stopPropagation();
                seek('');
              }
            }}
          />
          <span class="faint machinefile-count" aria-live="polite">
            {!sought ? '' : found.length === 0 ? 'No match' : at < 0 ? `${found.length} found` : `${at + 1} of ${found.length}`}
          </span>
          <button type="button" class="machinefile-step" aria-label="The match before" title="The match before (Shift+Enter)" disabled={found.length === 0} onClick={() => step(-1)}>
            ↑
          </button>
          <button type="button" class="machinefile-step" aria-label="The match after" title="The match after (Enter)" disabled={found.length === 0} onClick={() => step(1)}>
            ↓
          </button>
          <button type="button" class="machinefile-end" title="Go to the end and stay there as it is written" onClick={toEnd}>
            Jump to end
          </button>
          <button
            type="button"
            class="machinefile-wrap"
            aria-pressed={wraps}
            title={wraps ? 'Long lines are wrapped; pressed, they run on and scroll sideways' : 'Long lines run on and scroll sideways; pressed, they are wrapped'}
            onClick={() => {
              wrapping = !wraps;
              setWraps(wrapping);
            }}
          >
            Wrap
          </button>
          <button type="button" class="machinefile-copy" disabled={!now} title="Copy what is read of it here" onClick={() => now && void copy(now.text, now.from > 0 ? `Copied its last ${bytes(now.upto - now.from)}.` : 'Copied.')}>
            Copy
          </button>
        </div>
      </div>
      {body}
    </div>
  );
}

/**
 * What a cell or a field whose words name a file has beside them: Open, which opens it in a tab of its own (`opened`).
 * In a form it is a link to the tab's address (`link`), which a form closed to its reader does not close: reading the
 * file is not changing the row.
 */
export function OpenFile({ path, project, label, class: name, link }: { path: string; project?: string; label: string; class: string; link?: boolean }) {
  const tab = opened(path, project, projects.value);
  if (!tab) return null;
  const said = { class: name, 'aria-label': `Open ${fileName(path)}`, title: `Open ${path.trim()}, of ${label}, in a tab of its own` };
  const open = (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    openTab(tab);
  };
  if (link) {
    return (
      <a {...said} role="button" href={addressOf(tab) ?? '#'} onClick={open}>
        Open
      </a>
    );
  }
  return (
    <button type="button" {...said} onClick={open}>
      Open
    </button>
  );
}

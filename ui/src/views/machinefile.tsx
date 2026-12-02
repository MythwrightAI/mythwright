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
import { Titled } from './pagehead.tsx';

/** How much more is read at once when the part before is asked for. */
const EARLIER = 256 * 1024;

/** How a number of bytes is said. */
function bytes(count: number): string {
  if (count < 1024) return `${count} B`;
  if (count < 1024 * 1024) return `${(count / 1024).toFixed(1)} KB`;
  return `${(count / 1024 / 1024).toFixed(1)} MB`;
}

export function MachineFile({ path }: { path: string }) {
  const [now, setNow] = useState<Held | null>(null);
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
        if (!gone) setRefused(err instanceof Error ? err.message : String(err));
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
    // Refused (taken off the folders, the file gone): it is read no more, and says so.
    stream.onerror = () => {
      if (stream.readyState === EventSource.CLOSED && !gone) setFollows('gone');
    };
    return () => {
      gone = true;
      stream.close();
    };
  }, [path]);

  const found = useMemo(() => matches(now?.text ?? '', sought), [now?.text, sought]);
  useEffect(() => setAt(-1), [sought]);
  // Where it is read: at its end while it is read there, else where it was left.
  useLayoutEffect(() => {
    const box = text.current;
    if (box && stuck.current) box.scrollTop = box.scrollHeight;
  }, [now]);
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
      setRefused(err instanceof Error ? err.message : String(err));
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
        class="machinefile-text"
        tabIndex={0}
        aria-label={`What ${fileName(path)} says`}
        onScroll={(event) => {
          const box = event.currentTarget;
          stuck.current = box.scrollHeight - box.scrollTop - box.clientHeight < 24;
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
      <div class="view-head machinefile-head">
        <Titled>
          <h1 title={path}>{fileName(path)}</h1>
          <span class="faint machinefile-path">{path}</span>
        </Titled>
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
            onInput={(event) => setSought(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter' || event.key === 'F3') {
                event.preventDefault();
                step(event.shiftKey ? -1 : 1);
              } else if (event.key === 'Escape' && sought) {
                event.stopPropagation();
                setSought('');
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

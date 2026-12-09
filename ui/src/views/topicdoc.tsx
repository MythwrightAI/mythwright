// A topic's documents as its page draws them: its post (the article) and
// its summary, read as they are by anybody, and written in place, always, in
// the block editor a library's document is written in by whoever may change
// the topic (`DocField`): there is no Edit, Done or Cancel. Each saves itself
// (`topicsaving.ts`, through the page: `topicheld.tsx`). The summary is in a
// band of its own (`Summary`), drawn only where it says something or Add
// summary was pressed, which whoever may change it takes away by emptying
// it or by Remove summary.

import type { ComponentChildren } from 'preact';
import { useContext, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { Headed, Prose } from '../ui.tsx';
import { classes } from '../util.ts';
import { editorHere, Writer } from '../write/writer.tsx';
import type { Writer as Handle } from '../write/prosemirror.ts';
import { picturingOf } from './picturein.tsx';
import { BoxesApart } from './boxes.tsx';
import { WordsOf } from './pathlink.tsx';
import { DesignOf, offeredFor, useDesign } from './layoutblocks.tsx';
import { linkedHere } from './namedhere.tsx';
import { openOf } from '../topicediting.ts';
import type { DocName, Editing } from '../topicediting.ts';
import { afterSave, SAVE_AFTER_MS } from '../topicsaving.ts';
import type { SaveState } from '../topicsaving.ts';
import { useKept, useKeptRef } from './returned.tsx';
import { HeldBy } from './topicheld.tsx';
import type { Field } from './topicheld.tsx';
import { LiveOf } from './topiclive.tsx';
import { OnWordsOf, useToWords } from './topicwords.tsx';
import { usePutUnder, VisualsOf } from './topicvisual.tsx';
import { marksOf } from '../visuals.ts';
import type { Live } from './topiclive.tsx';
import type { Choosing, Joined, Version } from '../topicsread.ts';
import { ChooseBetween } from './topicchoose.tsx';
import { useFileOfPage } from './pagefile.tsx';
import { beginReply } from './replies.tsx';
import { besideDocument } from './bringing.tsx';
import { render } from 'preact';
import { atEnd, blockOf, tookOut } from '../pageblocks.ts';
import { PageBlock, subPagesOf, titleNow, TookOutBar, useTablesOffered } from './pageblock.tsx';
import { call } from '../api.ts';
import { topics } from '../topicsread.ts';

/**
 * One of the topic's documents (its summary, its post): read as it is by
 * anybody, and written in place by whoever may change it, saving itself a
 * moment after typing stops.
 *
 * What it began from (`base`, as the daemon keeps it) goes with each save,
 * so that a change made elsewhere meanwhile is put together with it; what
 * it is in the editor's own way of writing (`shown`) says whether anything
 * was typed, so that a text written another way by somebody else is not
 * saved again for that alone. What the daemon keeps that it did not type
 * (somebody else's change while nothing was typed, or what a save was put
 * together as) is put into the editor as a change of only what differs, so
 * that nothing is drawn anew, and the cursor stays. What is typed and not
 * yet saved is kept by the tab.
 */
export function DocField(props: {
  name: DocName;
  /** The topic, whose attachments its pictures are. */
  record: string;
  saved: string;
  editable: boolean;
  /** The press, by number, that asked the cursor into it, where one did. */
  focus?: number;
  /** What is said where it says nothing, to whoever may only read it. */
  empty: string;
  /** What it is kept as, of what the editor writes (what says nothing is kept as nothing). */
  kept?: (markdown: string) => string;
  /** Saved as saying nothing. */
  onEmptied?: () => void;
  /** Left while it says nothing and nothing was typed in it: what was begun to write it is let go of. */
  onLeave?: () => void;
  /** What a button that empties it at once is called, where there is one. */
  remove?: string;
}) {
  // The project its words are of, where they are a project's: a link from the top of it names a page there.
  const own = useContext(WordsOf);
  // A library's document (card 735): what is pasted in it is kept beside its file, and its links are read from where
  // it is, as its file's always were; a page of a wiki's are attached to its row.
  const filed = useFileOfPage();
  const picturing = useMemo(() => (filed ? besideDocument(filed.project, filed.path) : picturingOf(props.record)), [filed?.project, filed?.path, props.record]);
  const pages = filed ? { project: filed.project, document: filed.path, where: `topic:${props.record}` } : { project: own, document: null, where: `topic:${props.record}` };
  // What its `/` menu offers is its project's design library's, read for it here.
  const designOf = useContext(DesignOf);
  useDesign(designOf);
  const holding = useContext(HeldBy);
  const [draft, setDraft] = useKept<string | null>(`draft:${props.name}`, null);
  const base = useKeptRef(`base:${props.name}`, props.saved);
  const showing = useKeptRef(`showing:${props.name}`, draft ?? props.saved);
  const [made] = useKept(`made:${props.name}`, 0);
  const focused = useKeptRef<number | undefined>(`focused:${props.name}`, undefined);
  // What `base` says in the editor's own way of writing, once the editor is made.
  const shown = useRef<string | null>(null);
  const editor = useRef<Handle | null>(null);
  const timer = useRef(0);
  const flying = useRef(false);
  // The save on its way, where one is: what joining afresh waits for before it saves what the page shows (card 1005).
  const inFlight = useRef<Promise<unknown> | null>(null);
  const replacing = useRef(false);
  // Others' steps being taken in: no change of this page's own (card 905, B1).
  const receiving = useRef(false);
  // The article's sub-pages, whose blocks are drawn by their titles; and those whose blocks this page took out by hand,
  // sent with its next steps (`took_out`) and said in the bar until it is put away.
  const isBody = props.name === 'body' && !filed;
  const subPaged = useMemo(
    () =>
      isBody
        ? {
            pages: () => subPagesOf(props.record).map((one) => one.id),
            draw: (host: HTMLElement, page: string) => {
              render(<PageBlock id={page} />, host);
              return () => render(null, host);
            },
            listen: (redraw: () => void) => topics.subscribe(() => queueMicrotask(redraw)),
          }
        : undefined,
    [isBody, props.record],
  );
  const outToSend = useRef<string[]>([]);
  const [outSaid, setOutSaid] = useState<string[]>([]);
  const alive = useRef(true);
  const state = useRef<SaveState>(draft !== null ? 'waiting' : 'saved');
  const writing = props.editable && holding !== null;
  // Tables of the page's project, offered by the `/` menu (card 905, B2).
  const tablesOffered = useTablesOffered(props.record, isBody && writing);
  // Written with others (`topiclive.tsx`): the room it joined, once it has; nothing while it joins, `alone` where it
  // could not (it is written alone then, as a page saves itself).
  const live = useContext(LiveOf);
  // The article's comments on its words (`topicwords.tsx`): marked in it, begun on words chosen, and the page brought to
  // a comment's words from the drawer's Comments.
  // Whether the page round it draws its boxes apart (an article's: beside it, above it and at its end).
  const boxesApart = useContext(BoxesApart);
  const wordsOfPage = useContext(OnWordsOf);
  // The article's and its summary's: each marks what was said on its own words (the summary's say so, as their `part`).
  const onWords = wordsOfPage;
  const ownPart = props.name === 'summary' ? 'summary' : '';
  const ownMarks = onWords?.marked.filter((one) => (one.anchor.part ?? '') === ownPart);
  useToWords(props.record, onWords ? (anchor) => void ((anchor.part ?? '') === ownPart && editor.current?.choose(anchor)) : null);
  // The moving pictures agents make of the article (`topicvisual.tsx`): Visualise on its bar, and a visual put in it.
  const visualsOfPage = useContext(VisualsOf);
  const visuals = props.name === 'body' ? visualsOfPage : null;
  usePutUnder(props.record, visuals ? ({ anchor, heading, line }) => editor.current?.putAfter(anchor, heading, line) : null);
  // A play mark beside each passage that has a visual made (`write/visualmarks.ts`), the same list while they stand.
  const marksKey = (visuals?.all ?? []).map((one) => `${one.id}:${one.status}:${one.at}`).join(' ');
  const visualMarks = useMemo(() => marksOf(visuals?.all ?? []), [marksKey]);
  const [joined, setJoined] = useState<Joined | 'alone' | null>(live && writing ? null : 'alone');
  const together = live !== null && joined !== null && joined !== 'alone';
  // The room it writes through, as it last joined it.
  const room = useRef('');
  if (together && !room.current) room.current = joined.room;
  useEffect(() => {
    if (!writing || !live) return;
    let gone = false;
    void live.join(props.name).then((answer) => gone || setJoined(answer ?? 'alone'));
    return () => {
      gone = true;
    };
  }, [writing, live !== null]);
  const stated = (now: SaveState) => {
    state.current = now;
    holding?.stated(props.name, now);
  };
  const same = () => showing.current === (shown.current ?? base.current);
  // The version of the room a save is of: the one the page has, and, where what it saves holds steps of its own the room
  // has not yet taken (a choice put in, a save the room asked for), what the document says there, which the room goes
  // from (card 1063): from the text saved, a page that joined did those steps again, and saved what came of it. Where
  // that cannot be worked out the save names no version, and the room keeps the text it had.
  const named = useRef<string | null>(null);
  const savedAt = (handle: Handle): Version | undefined => {
    // And where what it saves would be read as another document than the one it has at that version (lists one after
    // another, an empty line in an item or at the end), that document beside it, which a page that joins goes from: from
    // the text alone it held another, and every place said after was another place in it (card 1209).
    const apart = handle.confirmedApart();
    const at = { room: room.current, version: handle.version(), ...(apart ? { doc: apart } : {}) };
    named.current = null;
    if (handle.unsent() === 0) return at;
    const there = handle.confirmedText();
    if (there === null) return undefined;
    named.current = props.kept ? props.kept(there) : there;
    return { ...at, text: named.current };
  };

  /**
   * `force`: saved by whichever page, though it is written with others: to put together what was changed elsewhere, or
   * as the room is joined afresh. Never where it says what it began from (nothing was typed: a sitting with no typing
   * saves nothing), nor while a choice is asked between what was written here and elsewhere.
   */
  const save = async (leaving: boolean, force = false) => {
    window.clearTimeout(timer.current);
    if (!holding || same() || choosingNow.current) return;
    // Written with others, one page saves, of the document as the room has it: its own steps taken first.
    if (together && !force) {
      if (!live.leads()) return stated(editor.current?.sendable() ? 'saving' : 'saved');
      if (editor.current?.sendable()) {
        void push();
        timer.current = window.setTimeout(() => void latest.current(leaving), SAVE_AFTER_MS);
        return;
      }
    }
    if (flying.current) {
      // Saved again as the one on its way is answered.
      timer.current = window.setTimeout(() => void latest.current(false), SAVE_AFTER_MS);
      return;
    }
    flying.current = true;
    stated('saving');
    const sent = showing.current;
    const text = props.kept ? props.kept(sent) : sent;
    const asked = holding.save(props.name, text, base.current, leaving, together && editor.current ? savedAt(editor.current) : undefined);
    inFlight.current = asked;
    const kept = await asked;
    flying.current = false;
    if (!kept) return stated('failed');
    // Both it and somebody else changed the same lines differently: nothing was written, and whoever writes it chooses.
    if (kept.choose) {
      choosingNow.current = kept.choose;
      setChoosing(kept.choose);
      return stated('waiting');
    }
    // What the daemon kept took in whatever was changed elsewhere before it; anything after is read again behind it.
    pending.current = false;
    const after = afterSave(text, props.kept ? props.kept(showing.current) : showing.current, kept.text);
    base.current = after.base;
    const handle = editor.current;
    if (after.show !== null && handle) {
      // Written with others, what the save was put together as is a change of this page's, sent to them as steps.
      replacing.current = true;
      handle.replace(after.show, together);
      replacing.current = false;
      showing.current = handle.written();
      if (together) void push();
    }
    shown.current = handle ? handle.normal(base.current) : null;
    if (after.again || !same()) {
      stated('waiting');
      timer.current = window.setTimeout(() => void latest.current(false), SAVE_AFTER_MS);
    } else {
      if (alive.current) setDraft(null);
      stated('saved');
    }
    if (kept.text === '') props.onEmptied?.();
  };
  const latest = useRef(save);
  latest.current = save;
  // What is chosen between where a save and a change made elsewhere changed the same lines (`topicchoose.tsx`): put in
  // the editor, and saved from what is there now.
  const [choosing, setChoosing] = useState<Choosing | null>(null);
  const choosingNow = useRef<Choosing | null>(null);
  const settle = (text: string) => {
    const there = choosingNow.current?.there;
    if (there === undefined) return;
    choosingNow.current = null;
    setChoosing(null);
    base.current = there;
    const handle = editor.current;
    if (handle) {
      replacing.current = true;
      handle.replace(text, together);
      replacing.current = false;
      showing.current = handle.written();
      shown.current = handle.normal(there);
    } else showing.current = text;
    void latest.current(false, true);
  };
  // What it is written in, held as tall as what was drawn while the room was joined until the editor that has the
  // room's is made (`Joining`).
  const wrap = useRef<HTMLDivElement>(null);
  // The editor drawn while the room is joined, and where the browser's selection was in it as it went.
  const joining = useRef<Handle | null>(null);
  const carried = useRef<{ anchor: number; head: number } | null>(null);

  // Steps the room took after the version the page has, in order: those of this page's own it had not heard taken are
  // taken now, the rest are others', put under what it has not sent.
  const takeIn = (steps: Joined['steps']) => {
    const handle = editor.current;
    if (!handle || !live) return;
    const after = steps.filter((one) => one.version > handle.version());
    let own = 0;
    while (own < after.length && after[own]!.client === live.client) own++;
    if (own > 0) handle.confirm(own);
    const theirs = after.slice(own);
    receiving.current = true;
    // Brought by the steps of the page that saves.
    if (theirs.length > 0) untaken.current = null;
    try {
      if (theirs.length > 0 && !handle.receive(theirs.map((one) => one.step))) void rejoin();
      // Where the room's steps came to what is kept, it is written back as that, byte for byte.
      else handle.keepAs(read.current);
    } finally {
      receiving.current = false;
    }
  };
  // This page's steps, sent to the room one lot at a time.
  const pushing = useRef(false);
  const push = async (): Promise<void> => {
    const handle = editor.current;
    if (!together || pushing.current || rejoining.current || !handle) return;
    const out = handle.sendable();
    if (!out) return;
    pushing.current = true;
    const outNow = outToSend.current;
    outToSend.current = [];
    const answer = await live.send(props.name, room.current, out.version, out.steps, outNow);
    pushing.current = false;
    // Not taken: said again with the steps sent next.
    if (!answer?.taken) outToSend.current = [...outNow, ...outToSend.current];
    const now = editor.current;
    // Not sent (the daemon not answering): sent again with what is typed next.
    if (!now || !answer) return;
    if (answer.taken) {
      if (now.version() < (answer.version ?? 0)) now.confirm(out.steps.length);
    } else if (answer.rejoin) return rejoin();
    else if (answer.save) await latest.current(false, true);
    else if (answer.steps) takeIn(answer.steps);
    if (now.sendable()) void push();
  };
  // The room is gone (the daemon was started again), or went past what the page has seen: what the page shows is saved
  // first, put together with what was saved meanwhile, and the page carries on from the room as it is then.
  const rejoining = useRef(false);
  const rejoin = async () => {
    const was = editor.current;
    if (!was || !live || rejoining.current) return;
    rejoining.current = true;
    try {
      await rejoined(was, live);
    } finally {
      rejoining.current = false;
    }
    if (editor.current?.sendable()) void push();
  };
  const rejoined = async (was: Handle, live: Live) => {
    // What it shows, and how many of its own steps were not yet taken as it did.
    const snapshot = was.written();
    const kept = was.unsent();
    // What it shows and the room had not saved is saved first: by the page that saves, all it shows that is not saved;
    // by any other, what it had not sent (what it had sent, the page that saves has too). A save on its way is waited
    // for first: one that only said it would save once that was answered left what was typed unsaved, and the room
    // joined next took it away (card 1005). What is typed meanwhile is saved too, a few times at most.
    for (let saved = 0; saved < 3 && (live.leads() ? !same() : (saved === 0 ? kept : was.unsent()) > 0); saved++) {
      for (let waited = 0; waited < 3 && flying.current && inFlight.current; waited++) await inFlight.current.catch(() => null);
      const before = showing.current;
      await latest.current(false, true);
      if (flying.current || showing.current === before) break;
    }
    // What the document was saved as, which what is typed from here goes from; and what the save named as the room's
    // text at the page's version, where it held steps the room had not taken.
    const savedAs = base.current;
    const namedAs = named.current;
    const again = await live.join(props.name);
    const now = editor.current;
    if (!again || !now) return;
    room.current = again.room;
    // The room made from what it showed then: it carries on, what was typed since its steps to send. Made from anything
    // else (another page's, a save put together with a change made elsewhere): it takes the room's text, and goes from
    // that, so that the next save is never the room's text written over what was saved. What was saved and the room has
    // not, the page that saves puts in as its own steps, under those of others it takes in next; any other is brought
    // it by that page's, as the document as kept changed.
    const fromOwn = [snapshot, savedAs, ...(namedAs === null ? [] : [namedAs])].some((one) => now.normal(again.base) === now.normal(one));
    if (fromOwn) now.carryOn(again.base, again.based, again.doc);
    else {
      now.restart(again.base, again.based, again.doc);
      base.current = again.base;
      // As it was saved, which holds what was there besides (the daemon put the two together), never what the page
      // shows, which may lack what another saved.
      if (live.leads() && now.normal(savedAs) !== now.normal(again.base)) {
        replacing.current = true;
        now.replace(savedAs, true);
        replacing.current = false;
        base.current = savedAs;
      }
      shown.current = now.normal(base.current);
      showing.current = now.written();
    }
    takeIn(again.steps);
  };
  // Steps of the room a page behind has not seen, asked for by sending none at the version it has: handed them as any
  // page behind is, and not joined afresh, which would put the room's text back over what it typed (card 1005).
  const catchUp = async () => {
    const now = editor.current;
    if (!now || !live) return;
    const answer = await live.send(props.name, room.current, now.version(), []);
    if (!answer) return;
    if (answer.rejoin) return rejoin();
    if (answer.steps) takeIn(answer.steps);
  };
  // Whether the room is still the one it joined, and what it has not seen: the room as it is now asked, and joined
  // afresh where it is another (the daemon was started again since).
  const check = async () => {
    const again = live ? await live.join(props.name) : null;
    const now = editor.current;
    if (!again || !now) return;
    if (again.room !== room.current) return rejoin();
    if (again.based > now.version()) return catchUp();
    takeIn(again.steps);
  };
  // Others' steps as they are taken, and where their cursors are.
  useEffect(() => {
    if (!together) return;
    const hearing = live.hear(props.name, (heard) => {
      const now = editor.current;
      if (!now) return;
      const at = now.version();
      if (heard.room !== room.current) void check();
      else if (heard.from > at) void check();
      else if (heard.from === at && !now.receive(heard.steps)) void rejoin();
      else if (heard.from === at) now.keepAs(read.current);
    });
    const watching = live.watch(() => {
      editor.current?.cursors(live.cursors(props.name));
      takeKept.current();
    });
    return () => {
      hearing();
      watching();
    };
  }, [together]);

  // What the daemon keeps changed, by somebody else, while nothing is typed here: put into the editor where it differs.
  // Only a change of what is read counts: what was read before a save of this page was answered is no change.
  // One that came while something was typed is put in once nothing is (where a save did not take it in first).
  const read = useKeptRef(`read:${props.name}`, props.saved);
  const pending = useRef(false);
  // Written with others, what another door saved (a keeper's blocks, an agent's whole text) while another page was the
  // one that saves is brought by that page's steps; where it went first, this page puts it in once it is the one that
  // saves, so long as nothing was typed here since.
  const untaken = useRef<{ showing: string } | null>(null);
  const takeKept = useRef(() => {});
  takeKept.current = () => {
    const handle = editor.current;
    const was = untaken.current;
    if (!together || !handle || !was || !live.leads()) return;
    if (showing.current !== was.showing || handle.unsent() !== 0 || flying.current || choosingNow.current) return;
    untaken.current = null;
    replacing.current = true;
    handle.replace(read.current, true);
    replacing.current = false;
    showing.current = handle.written();
    shown.current = handle.normal(base.current);
    void push();
  };
  useEffect(() => {
    const fresh = props.saved !== read.current;
    read.current = props.saved;
    // Written with others, the room brings what they typed; what was saved by any other door (an agent's whole text) is
    // put together by the page that saves, as a save, and sent to the others as steps.
    if (together) {
      if (!fresh || props.saved === base.current) return;
      const handle = editor.current;
      // Nothing typed here: the change made elsewhere is taken in as it is, its base with it, and nothing is saved for
      // it. The page that saves puts it into the editor as its own steps, which the room sends to the others; any other
      // is brought it by those, and asks whether the room is still the one it is in.
      if (handle && same() && handle.unsent() === 0 && !flying.current && !choosingNow.current) {
        base.current = props.saved;
        if (live.leads()) {
          replacing.current = true;
          handle.replace(props.saved, true);
          replacing.current = false;
          showing.current = handle.written();
          void push();
        } else {
          untaken.current = { showing: showing.current };
          void check();
        }
        shown.current = handle.normal(props.saved);
        return;
      }
      // Something typed: the page that saves puts it together with what is kept, by a save (or asks whoever writes it to
      // choose, where both changed the same lines); its base stays what its document was begun from.
      if (live.leads()) void latest.current(false, true);
      else void check();
      return;
    }
    if (fresh && props.saved !== base.current) pending.current = true;
    if (!pending.current || draft !== null || flying.current) return;
    pending.current = false;
    if (props.saved === base.current) return;
    base.current = props.saved;
    const handle = editor.current;
    if (!handle) {
      showing.current = props.saved;
      return;
    }
    replacing.current = true;
    handle.replace(props.saved);
    replacing.current = false;
    showing.current = handle.written();
    shown.current = handle.normal(props.saved);
  }, [props.saved, draft]);

  // A press that asked the cursor into it, not yet taken up.
  const fresh = writing && props.focus !== undefined && props.focus !== focused.current;
  const takeUp = () => {
    if (!editor.current || props.focus === undefined || props.focus === focused.current) return;
    focused.current = props.focus;
    editor.current.focus();
  };
  useEffect(() => {
    if (fresh) takeUp();
  }, [fresh]);

  // What the page is handed to save it and use a tool on it, as it is at each drawing.
  const field = useRef<Field>({ state: state.current, save, use: () => {} });
  field.current = { state: state.current, save: (leaving) => latest.current(leaving), use: (tool) => editor.current?.use(tool) };
  useEffect(() => {
    if (!writing) return;
    holding.say(props.name, field);
    holding.stated(props.name, state.current);
    return () => {
      holding.say(props.name, null);
      holding.stated(props.name, 'saved');
    };
  }, [writing]);
  // Gone from the page (another tab shown, the page closed), what was typed is sent and saved as it goes.
  useEffect(
    () => () => {
      alive.current = false;
      void push();
      if (!same()) void latest.current(true);
      window.clearTimeout(timer.current);
    },
    [],
  );

  if (!writing && filed && props.saved.trim()) {
    // A document read by whoever may not write it: its pictures and links are its file's, which the editor reads.
    return (
      <div class="topic-doc-read" data-field={props.name}>
        <Writer readOnly markdown={props.saved} picturing={picturing} pages={pages} boxesApart={boxesApart} onChange={() => {}} onSave={() => {}} />
      </div>
    );
  }
  if (!writing) {
    return props.saved.trim() ? (
      <div class="topic-doc-read" data-field={props.name}>
        {/* The post's sources are its article's References, listed at its end. */}
        <Prose text={props.saved} attached={props.record} notes={props.name === 'body' ? 'apart' : 'here'} pages={`topic:${props.record}`} />
      </div>
    ) : (
      <p class="faint topic-doc-empty">{props.empty}</p>
    );
  }
  return (
    <div
      ref={wrap}
      class={classes('topic-doc', draft !== null && 'unsaved')}
      data-field={props.name}
      onFocusOut={(event) => {
        // Begun and left with nothing in it: it goes, as though it had not been begun.
        const to = event.relatedTarget as Node | null;
        if (to && event.currentTarget.contains(to)) return;
        if (!props.onLeave || props.saved.trim() !== '' || showing.current.trim() !== '' || draft !== null) return;
        if (to instanceof Element && to.closest('.topic-editing-tools, .format-menu, .select-bar')) return;
        props.onLeave();
      }}
    >
      {choosing && <ChooseBetween choosing={choosing} onChosen={settle} />}
      {joined === null && editorHere() ? (
        // Joining the room: the document as it was saved, drawn by an editor as the one that has the room's will draw
        // it, so that nothing moves as that one takes its place (a tab shown again is where it was scrolled from its
        // first frame: `returned.tsx`); not written in until then, so that nothing is typed into what is about to go, and
        // what is pressed or chosen in it is carried into the room's editor as it takes its place.
        <Joining
          holds={wrap}
          onGoing={() => {
            carried.current = joining.current?.chosenInPage() ?? null;
            // Its editor is gone with it: held here, all it drew would be kept for as long as the page is (card 961).
            joining.current = null;
          }}
        >
          <Writer
            key="joining"
            readOnly
            onReady={(handle) => (joining.current = handle)}
            markdown={draft ?? base.current}
            marked={ownMarks}
            pageMargin={onWords !== null}
            boxesApart={boxesApart}
            elsewhere
            picturing={picturing}
            linking={{ page: props.record }}
            pages={pages}
            onChange={() => {}}
            onSave={() => {}}
          />
        </Joining>
      ) : joined === null ? (
        // The editor's code not fetched yet: the document as it was saved, read, until the editor has the room's; its
        // headings no place the article is taken to, since they are about to go.
        <Headed.Provider value={null}>
          <Prose text={props.saved} attached={props.record} notes={props.name === 'body' ? 'apart' : 'here'} pages={`topic:${props.record}`} />
        </Headed.Provider>
      ) : (
        <Writer
          key={made}
          markdown={together ? joined.base : (draft ?? base.current)}
          live={together ? joined.based : undefined}
          liveDoc={together ? joined.doc : undefined}
          onSelect={(anchor, head) => live?.here(props.name, anchor, head, editor.current?.shownAt() ?? 0)}
          onBegin={onWords?.begin}
          onOpen={onWords?.open}
          marked={ownMarks}
          part={ownPart || undefined}
          beside={onWords?.beside}
          opened={onWords?.opened}
          onMargined={onWords?.setMargined}
          pageMargin={onWords !== null}
          boxesApart={boxesApart}
          onVisualise={visuals?.visualise}
          // A block's Comment begins a reply to the page naming the block, in its drawer's Comments.
          onComment={props.name === 'body' ? (begun) => beginReply(props.record, begun) : undefined}
          visual={visuals?.part}
          visuals={visualMarks}
          elsewhere
          picturing={picturing}
          linking={{ page: props.record, subPages: subPaged }}
          offered={() => [...offeredFor(designOf), ...linkedHere(props.record), ...tablesOffered()]}
          pages={pages}
          running={props.name === 'body' ? `topic:${props.record}` : undefined}
          onChange={(markdown) => {
            // Blocks of sub-pages this page took out by hand: sent with its steps, and said (card 905, B1).
            if (subPaged && !replacing.current && !receiving.current) {
              const subs = new Set(subPaged.pages());
              const out = tookOut(showing.current, markdown, (page) => subs.has(page));
              if (out.length > 0) {
                outToSend.current = [...outToSend.current, ...out];
                setOutSaid((was) => [...was.filter((one) => !out.includes(one)), ...out]);
              }
            }
            showing.current = markdown;
            if (together) void push();
            if (replacing.current) return;
            const typed = !same();
            setDraft(typed ? markdown : null);
            window.clearTimeout(timer.current);
            if (!typed) return stated(flying.current ? 'saving' : 'saved');
            stated(flying.current ? 'saving' : 'waiting');
            timer.current = window.setTimeout(() => void latest.current(false), SAVE_AFTER_MS);
          }}
          onSave={() => holding.saveAll()}
          onReady={(handle) => {
            editor.current = handle;
            // What was pressed or chosen while the room was joined, carried in.
            const chosen = carried.current;
            carried.current = null;
            if (chosen) handle.chooseAt(chosen.anchor, chosen.head);
            if (together) {
              takeIn(joined.steps);
              handle.cursors(live.cursors(props.name));
            }
            shown.current = handle.normal(base.current);
            showing.current = handle.written();
            takeUp();
          }}
        />
      )}
      {outSaid.length > 0 && (
        <TookOutBar
          pages={outSaid}
          onDelete={(page) => {
            setOutSaid((was) => was.filter((one) => one !== page));
            void call('DELETE', `/records/${encodeURIComponent(page)}`);
          }}
          onBack={(page) => {
            const handle = editor.current;
            if (!handle) return;
            setOutSaid((was) => was.filter((one) => one !== page));
            handle.replace(atEnd(handle.written(), blockOf(page, titleNow(page) ?? '')), together);
          }}
          onClose={() => setOutSaid([])}
        />
      )}
      {props.remove && (
        <div class="topic-doc-acts">
          <button
            type="button"
            class="ghost topic-doc-remove"
            onClick={() => {
              const handle = editor.current;
              if (!handle) return;
              // Written with others, a change of this page's, sent to them; saved at once by this page, which says it went.
              handle.replace('', together);
              showing.current = handle.written();
              setDraft('');
              void latest.current(false, together);
            }}
          >
            {props.remove}
          </button>
        </div>
      )}
    </div>
  );
}

/**
 * What is known now, in a band of its own: drawn by the page only where it
 * says something or whoever may change it pressed Add summary. Saved empty,
 * removed, or left before anything is typed in it, it goes (`onGone`), and
 * the head offers it again.
 */
export function Summary(props: { record: string; saved: string; editable: boolean; editing: Editing; onGone: () => void }) {
  return (
    <section class="topic-summary" aria-label="Summary">
      <h2 class="topic-part-label">Summary</h2>
      <DocField
        name="summary"
        record={props.record}
        saved={props.saved}
        editable={props.editable}
        {...openOf(props.editing, 'summary')}
        empty="Sum up what is known now, in a few lines."
        // What says nothing is kept as nothing, and not as the empty line an emptied editor gives.
        kept={(summary) => (summary.trim() ? summary : '')}
        onEmptied={props.onGone}
        onLeave={props.onGone}
        remove="Remove summary"
      />
    </section>
  );
}

/**
 * What is drawn while a document's room is joined, not written in: the document as it was, and nothing said of
 * waiting (card 961: a tab shown again shows what it showed, with no loader). As it goes, it tells the document (`onGoing`), which
 * keeps what was chosen in it, and holds what it is in as tall as it was until the editor that takes its place has
 * drawn, a frame or two: nothing on the page is laid out shorter meanwhile, which would bring a page scrolled further
 * than that back up.
 */
function Joining({ holds, onGoing, children }: { holds: { current: HTMLElement | null }; onGoing: () => void; children: ComponentChildren }) {
  const own = useRef<HTMLDivElement>(null);
  const going = useRef(onGoing);
  going.current = onGoing;
  useLayoutEffect(
    () => () => {
      going.current();
      const tall = own.current?.offsetHeight ?? 0;
      const holder = holds.current;
      if (!holder || tall === 0) return;
      holder.style.minHeight = `${tall}px`;
      requestAnimationFrame(() => requestAnimationFrame(() => holder.style.removeProperty('min-height')));
    },
    [],
  );
  return (
    <div ref={own} class="topic-doc-joining">
      {children}
    </div>
  );
}

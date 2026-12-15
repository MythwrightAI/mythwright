// The box something is said in, in a channel or a thread: what is written
// there kept as it is written (over reading the page again, not over closing
// its tab), names offered after `@`, the bot's commands after its name, and
// emoji from the bar's picker or after `:` (card 1168); things attached,
// formatting, and sending. It came out of `channel.tsx` when that file was
// at its ceiling.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Attachment, Member } from '../api.ts';
import { writtenOf } from '../context.ts';
import { newline, toolFor } from '../format.ts';
import { command, commanding, complete, handleOfMember, matching, mention, mentionable, taking, typing, under } from '../mentions.ts';
import type { Mentionable } from '../mentions.ts';
import { phone, touched } from '../phone.ts';
import { OVER } from '../quietwriting.ts';
import { recall, sentHere } from '../recalled.ts';
import type { Recalling } from '../recalled.ts';
import { sayWriting, sentWriting, writingAs } from '../peopletyping.ts';
import { agents, attempt, SAVED_WRITTEN, me, messages, speaker, onChannelRemoved, threads, working } from '../store.ts';
import { Formatting, use, write } from './formatting.tsx';
import { ComposerMore, useComposerFold } from './composerfold.tsx';
import { actorKind, agentState, classes, isBot } from '../util.ts';
import { AgentsPill } from './agentspill.tsx';
import { signs, whoSign } from './signs.tsx';
import { awayNow, reads, runsOn, workingNow } from './who.tsx';
import { Attaching, Clip, pasted } from './attaching.tsx';
import { asMessages, toAttach, useAttachQueue } from './attachmany.tsx';
import { DiscussSend, useAsksToDiscuss } from './discussing.tsx';
import { Offered } from './offered.tsx';
import { EmojiShown } from './ownemoji.tsx';
import { chosenEmoji, colonTyping, putEmoji, shortcodeFound, shortcodeOf, shortcodeWhole } from '../reactions.ts';
import { EmojiButton } from './reactions.tsx';
import { messagesOnWay } from '../onway.ts';
import { lastOf, wordsBack } from '../sending.ts';
import { Refused, useSender } from './sendingbox.tsx';
import { fitTo } from '../fitted.ts';
import { memo } from '../memo.ts';

/** The bar's formatting, drawn again only as what is off the bar changes, not at every key typed in the box (card 1277). */
const Tools = memo(Formatting, (was, now) => was.area === now.area && (was.hide ?? []).join() === (now.hide ?? []).join());

/**
 * What is being written in each channel and thread, and what is attached
 * to go with it. Kept outside the box it is written in: that box is drawn
 * under the channel or in the panel beside it, and is gone while another
 * tab is showing.
 */
const written = new Map<string, { text: string; attached: Attachment[] }>(writtenOf<Attachment>(keptWritten()));
/** What was being written when the page was last read, in this tab of the browser. */
function keptWritten(): string | null {
  try {
    return sessionStorage.getItem(SAVED_WRITTEN);
  } catch {
    return null;
  }
}
/** Keeps what is being written for as long as the browser's tab is there: over reading the page again, not over closing it. */
function keepWritten(): void {
  try {
    sessionStorage.setItem(SAVED_WRITTEN, JSON.stringify([...written]));
  } catch {
    /* it is kept while the page is, as before */
  }
}
// What was being written in a channel that was taken away, or under a message of it, is written to nothing.
/** Where the reader is in what they sent in each channel and thread, as Up takes them back through it, with what they had written before (`recalled.ts`). */
const recalls = new Map<string, Recalling>();
onChannelRemoved((id) => {
  for (const kept of [...written.keys()]) if (kept === id || kept.startsWith(`${id}/`)) written.delete(kept);
  for (const kept of [...recalls.keys()]) if (kept === id || kept.startsWith(`${id}/`)) recalls.delete(kept);
  keepWritten();
});

export type Ask = { current: ((handle: string) => void) | null };

interface ComposerProps {
  channel: string;
  thread?: string;
  members: Member[];
  hint: string;
  ask?: Ask;
  /** How it is given words to begin with, by whatever is outside it. */
  say?: Ask;
  /** Drawn tall, in the panel beside the channel. */
  wide?: boolean;
  /** Moves it between there and under the channel; left out where it cannot be moved. */
  onWide?: () => void;
}

export function Composer({ channel, thread, members, hint, ask, say, wide, onWide }: ComposerProps) {
  const kept = thread ? `${channel}/${thread}` : channel;
  writingAs(me.value?.actor ?? null);
  const [text, setText] = useState(() => written.get(kept)?.text ?? '');
  // The mention being typed, if the caret is in one, and which choice is marked.
  const [at, setAt] = useState<{ from: number; typed: string } | null>(null);
  const [marked, setMarked] = useState(0);
  // What is being written to the factory's bot, if the caret is just after its name: its commands are offered then.
  const [toBot, setToBot] = useState<{ from: number; typed: string } | null>(null);
  // The shortcode being typed after `:`, if the caret is in one: the emoji it finds are offered (card 1168).
  const [colon, setColon] = useState<{ from: number; typed: string } | null>(null);
  const box = useRef<HTMLTextAreaElement>(null);
  // What is offered as it is written is placed by these, on the page's body (`offered.tsx`).
  const boxed = useRef<HTMLDivElement>(null);
  const standing = useRef<HTMLDivElement>(null);
  // The bar folds what does not fit into "…", anew as the box moves into the panel and back and as it is emptied (`composerfold.tsx`).
  const [bar, room] = [useRef<HTMLDivElement>(null), useRef<HTMLDivElement>(null)];
  const folded = useComposerFold(bar, room, !!onWide, `${!!wide} ${text.trim() === ''}`, useAsksToDiscuss(channel, text));
  // Not under a finger: there the caret brings the keyboard up over half of what was opened to be read. Nor from what lies
  // over the page: a channel that shows under a search opened since, as one opened from it may under load, took what was
  // typed for the search (train 190).
  useEffect(() => {
    const area = box.current;
    if (!area) return;
    // What was already written is as tall as it is, and is carried on from its end.
    if (area.value) {
      if (!wide) fit(area);
      area.setSelectionRange(area.value.length, area.value.length);
    }
    if (!touched && !document.activeElement?.closest(OVER)) area.focus();
  }, [channel, thread]);
  // What has been put here to go with the message, and how many more are on their way.
  const [attached, setAttached] = useState<Attachment[]>(() => written.get(kept)?.attached ?? []);
  // Kept as it is written, not a moment after: the page may be read again in that moment.
  useLayoutEffect(() => {
    if (text || attached.length > 0) written.set(kept, { text, attached });
    else written.delete(kept);
    keepWritten();
  }, [kept, text, attached]);
  // What is on its way, a file at a time, each taken out at will; past the reader's setting asked first (card 1184).
  const queue = useAttachQueue(kept, channel, (one) => setAttached((now) => [...now, one]));
  const arriving = queue.waiting.length;
  const [over, setOver] = useState(false);
  // What a paste brought that could not be attached, said in a line under the box until the next key.
  const [note, setNote] = useState<string | null>(null);
  const picker = useRef<HTMLInputElement>(null);
  const attach = async (files: File[]) => queue.add(await toAttach(files));
  // Taken out of the draft, what arrived is let go on the daemon, which would otherwise keep it a day.
  const takeOff = (gone: Attachment[]) => {
    setAttached((now) => now.filter((one) => !gone.includes(one)));
    for (const one of gone) void api.letGo(channel, one.id).catch(() => undefined);
  };

  // Everyone in the channel but whoever is typing; and the factory's bot, which can be written to in any channel
  // and is of it from the first thing said to it there, unless it is here as the project's conductor already.
  const bot = speaker.value;
  const here = members.filter((member) => member.actor !== me.value?.actor);
  const conductor = here.find((member) => actorKind(member.actor) === 'conductor');
  const others = bot && !conductor && !here.some((member) => member.actor === `bot:${bot.name}`) ? [...here, { actor: `bot:${bot.name}`, name: bot.name }] : here;
  const offered: Mentionable[] = at ? matching(mentionable(others), at.typed) : [];
  // What it takes that what was typed could still become. Offered and never taken for the reader: Enter sends, as it does.
  const taken = !at && toBot && bot ? taking(bot.commands, toBot.typed) : [];
  // The box is as tall as what is written, measured once a frame and never as a key is typed (card 1277): writing its
  // height and reading it back laid out the whole channel at every key, as often as the key was heard.
  const fitting = useRef(0);
  // How long the words were as the box was last fitted to them, -1 before it first was (`fitted.ts`).
  const fitted = useRef(-1);
  const fit = (area: HTMLTextAreaElement) => {
    // Drawn tall it has the room of the panel, however much is written.
    if (wide || fitting.current) return;
    fitting.current = requestAnimationFrame(() => {
      fitting.current = 0;
      fitted.current = fitTo(area, fitted.current);
    });
  };
  useEffect(() => () => cancelAnimationFrame(fitting.current), []);
  // Made wider or narrower (the window, the panel beside it), what is written may take more lines or fewer, and its least
  // height may be another (a phone's): it is fitted anew, as it was at the next key before it was fitted once a frame.
  useEffect(() => {
    const area = box.current;
    if (!area || wide || typeof ResizeObserver === 'undefined') return;
    let width = area.clientWidth;
    const resized = new ResizeObserver(() => {
      if (Math.abs(area.clientWidth - width) < 1) return;
      width = area.clientWidth;
      fitted.current = -1;
      fit(area);
    });
    resized.observe(area);
    return () => resized.disconnect();
  }, [wide]);
  const look = (area: HTMLTextAreaElement) => {
    const one = area.selectionStart === area.selectionEnd;
    const now = one ? typing(area.value, area.selectionStart) : null;
    const said = one && !now ? (commanding(area.value, area.selectionStart, speaker.value?.name) ?? commanding(area.value, area.selectionStart, conductor && handleOfMember(conductor))) : null;
    const code = one && !now && !said ? colonTyping(area.value, area.selectionStart) : null;
    if (now?.typed !== at?.typed || now?.from !== at?.from || said?.typed !== toBot?.typed || code?.typed !== colon?.typed) setMarked(0);
    setAt(now);
    setToBot(said);
    setColon(code);
  };
  const take = (written: string) => {
    const area = box.current;
    if (!area || !toBot) return;
    const done = command(area.value, area.selectionStart, toBot.from, written);
    write(area, { text: done.text, from: done.caret, to: done.caret });
    look(area);
  };
  // Words begun outside the composer are put where the caret was last, apart from what is before them.
  const begin = (words: string) => {
    const area = box.current;
    if (!area) return;
    const caret = area.selectionStart;
    const apart = caret > 0 && !/\s/.test(area.value[caret - 1]!) ? ' ' : '';
    const end = caret + apart.length + words.length;
    write(area, { text: area.value.slice(0, caret) + apart + words + area.value.slice(caret), from: end, to: end });
    area.focus();
    look(area);
  };
  useEffect(() => {
    if (!say) return;
    say.current = begin;
    return () => {
      say.current = null;
    };
  }, [say]);
  // An emoji chosen for the shortcode being typed takes its place; one chosen from the bar's picker is put where the caret is.
  const emojiOffered = colon && !at && taken.length === 0 ? shortcodeFound(colon.typed) : [];
  const chooseEmoji = (emoji: string) => {
    const area = box.current;
    if (!area || !colon) return;
    chosenEmoji(emoji);
    setColon(null);
    const done = putEmoji(area.value, area.selectionStart, colon.from, emoji);
    write(area, { text: done.text, from: done.caret, to: done.caret });
  };
  const putIn = (emoji: string) => {
    const area = box.current;
    if (!area) return;
    const [from, to] = [area.selectionStart, area.selectionEnd];
    write(area, { text: area.value.slice(0, from) + emoji + area.value.slice(to), from: from + emoji.length, to: from + emoji.length });
    look(area);
  };
  const choose = (one: Mentionable) => {
    const area = box.current;
    if (!area || !at) return;
    const done = complete(area.value, area.selectionStart, at.from, one.handle);
    setAt(null);
    write(area, { text: done.text, from: done.caret, to: done.caret });
  };
  // A name chosen outside the composer is put where the caret was last.
  const name = (handle: string) => {
    const area = box.current;
    if (!area) return;
    const done = mention(area.value, area.selectionStart, handle);
    write(area, { text: done.text, from: done.caret, to: done.caret });
  };
  useEffect(() => {
    if (!ask) return;
    ask.current = name;
    return () => {
      ask.current = null;
    };
  }, [ask]);

  // A message sent is drawn where it lands at once, faint, until it is read back; Send is busy meanwhile, and one refused
  // is taken back out, its words and what went with it back in the box, and what the daemon said under it (`onway.ts`).
  const sender = useSender(messagesOnWay);
  const mounted = useRef(true);
  useEffect(
    () => () => {
      mounted.current = false;
    },
    [],
  );
  const send = async (mark?: string) => {
    const body = text.trim();
    // With something attached a message need say nothing; while something is still arriving it waits.
    if ((!body && attached.length === 0) || arriving > 0 || sender.busy) return;
    const with_ = attached;
    sentWriting(channel, thread ?? null);
    setText('');
    setAttached([]);
    setNote(null);
    // What was offered was of what was written, which is gone: neither who to name nor what the bot takes stays up.
    setAt(null);
    setToBot(null);
    setColon(null);
    setMarked(0);
    recalls.delete(kept);
    if (box.current) box.current.style.height = 'auto';
    fitted.current = -1;
    // More than a message carries go as several, the words with the first.
    const [first = [], ...more] = asMessages(with_);
    // Kept after the last read where it lands; where nothing was read there, after nothing.
    const after = lastOf(((thread ? threads.value[thread] : messages.value[channel]) ?? []).map((one) => one.id));
    const back = (words: string) => {
      // Gone from the page meanwhile (another channel shown), it is kept as what is being written there.
      if (!mounted.current) {
        const now = written.get(kept);
        written.set(kept, { text: wordsBack(words, now?.text ?? ''), attached: [...with_, ...(now?.attached ?? [])] });
        keepWritten();
        return;
      }
      setText((now) => wordsBack(words, now));
      setAttached((now) => [...with_, ...now]);
    };
    const said = { place: channel, parent: thread ?? null, body, with: { attachments: first, ...(mark ? { mark } : {}) } };
    if (!(await sender.send(said, async () => (await api.post(channel, body, thread, first.map((one) => one.id), mark)).id, back, after))) return;
    for (const [nth, next] of more.entries())
      if (!(await attempt(() => api.post(channel, '', thread, next.map((one) => one.id))))) return setAttached(more.slice(nth).flat());
    // A long message that has been sent is done with: the next is written under the channel again.
    if (wide) onWide?.();
  };

  return (
    <div ref={room} class={classes('composer', wide && 'wide')}>
      <div
        ref={boxed}
        class={classes('composer-box', over && 'over')}
        // A file let go over the composer is attached.
        onDragOver={(event) => {
          if (!event.dataTransfer?.types.includes('Files')) return;
          event.preventDefault();
          setOver(true);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          setOver(false);
          const files = [...(event.dataTransfer?.files ?? [])];
          if (files.length === 0) return;
          event.preventDefault();
          void attach(files);
        }}
      >
        {/* What stands over the box and outside it, taking no room: who can be named and what the bot takes, offered,
            which are drawn on the page's body by where this is (`offered.tsx`), so that nothing they are in cuts them
            off. */}
        <div class="composer-over" ref={standing}>
          {at && offered.length > 0 && (
            <Offered box={boxed} over={standing} area={box} wide={wide} class="names" label="Mention">
              {offered.map((one, index) => (
                <button
                  key={one.handle}
                  role="option"
                  aria-selected={index === marked}
                  class={classes(index === marked && 'marked')}
                  // Before the box loses the caret, which a click would take.
                  onMouseDown={(event) => {
                    event.preventDefault();
                    choose(one);
                  }}
                  onMouseEnter={() => setMarked(index)}
                >
                  <span class={classes('glyph', one.kind)}>{whoSign(one.kind)}</span>
                  {/* What is said of them is under the name and whole, as it is where the pill of the agents lists who can be asked. */}
                  <span class="asked-words">
                    <strong class="asked-name">@{one.handle}</strong>
                    <span class="asked-under">
                      {under(one, {
                        state: one.kind !== 'agent' ? null : !reads(one.handle) ? agentState(one.handle in working.value, agents.value.find((slot) => slot.name === one.handle)) : workingNow(one.handle) ? 'working' : null,
                        on: one.kind === 'agent' ? (reads(one.handle) ?? runsOn(one.handle)) : null,
                        away: one.kind === 'agent' && awayNow(one.handle),
                        takes: speaker.value?.name === one.handle,
                      })}
                    </span>
                  </span>
                </button>
              ))}
            </Offered>
          )}
          {emojiOffered.length > 0 && (
            <Offered box={boxed} over={standing} area={box} wide={wide} class="names emoji-codes" label="Emoji">
              {emojiOffered.map((emoji, index) => (
                <button
                  key={emoji}
                  role="option"
                  aria-selected={index === marked}
                  class={classes(index === marked && 'marked')}
                  onMouseDown={(event) => {
                    event.preventDefault();
                    chooseEmoji(emoji);
                  }}
                  onMouseEnter={() => setMarked(index)}
                >
                  <span class="emoji-offered">
                    <EmojiShown emoji={emoji} />
                  </span>
                  <span class="asked-words">
                    <strong class="asked-name">:{shortcodeOf(emoji)}:</strong>
                  </span>
                </button>
              ))}
            </Offered>
          )}
          {taken.length > 0 && bot && (
            <Offered box={boxed} over={standing} area={box} wide={wide} class="commands" label={`What ${bot.name} takes`}>
              {taken.map((one, index) => (
                <button
                  key={one.written}
                  role="option"
                  aria-selected={index === marked}
                  class={classes(index === marked && 'marked')}
                  // Before the box loses the caret, which a click would take.
                  onMouseDown={(event) => {
                    event.preventDefault();
                    take(one.written);
                  }}
                  onMouseEnter={() => setMarked(index)}
                >
                  <code>{one.written}</code>
                  <span class="muted truncate">{one.does}</span>
                </button>
              ))}
              <span class="faint commands-how">Tab puts the marked one in. Enter sends what is written.</span>
            </Offered>
          )}
        </div>
        <input
          ref={picker}
          type="file"
          multiple
          hidden
          aria-label="Files to attach"
          onChange={(event) => {
            void attach([...(event.currentTarget.files ?? [])]);
            // So that the same file can be chosen again.
            event.currentTarget.value = '';
          }}
        />
        {/* The strip between what was said and the box (card 1176): what waits to go with the message, each a small square
            with its name, and at its end, while any of the channel's agents is at work, words saying how many are, which
            open to each (`agentspill.tsx`). It takes room of its own, so it lies over nothing that was said: the list above,
            made shorter, keeps its newest message in sight where the reader was there, and the tools and the box under it
            stay where they are. Under the channel its room is there whether or not anything is waiting or any agent at
            work, so nothing moves as the words come and go. Who is typing is said in the list, under what was said last. */}
        <div class={thread ? 'composer-strip' : 'composer-strip composer-strip-held'}>
          <Attaching attached={attached} waiting={queue.waiting} arrived={queue.arrived} onRemove={(one) => takeOff([one])} onRemoveWaiting={queue.remove} onRemoveAll={() => (queue.empty(), takeOff(attached))} />
          {!thread && <AgentsPill those={mentionable(others).filter((one) => one.kind === 'agent' || isBot(one.kind) || one.kind === 'council')} onAsk={name} />}
        </div>
        <textarea
          ref={box}
          rows={1}
          value={text}
          placeholder={hint}
          aria-label={thread ? 'Reply' : 'Message'}
          // A picture copied from somewhere, pasted here, is attached; what could not be is said under the box.
          onPaste={(event) => pasted(event, attach, setNote)}
          onInput={(event) => {
            const area = event.currentTarget;
            // A shortcode closed with its colon (`:tada:`) is its emoji at once.
            const whole = area.selectionStart === area.selectionEnd ? shortcodeWhole(area.value, area.selectionStart) : null;
            if (whole) {
              const caret = whole.from + whole.emoji.length;
              chosenEmoji(whole.emoji);
              return write(area, { text: area.value.slice(0, whole.from) + whole.emoji + area.value.slice(area.selectionStart), from: caret, to: caret });
            }
            setText(area.value);
            fit(area);
            look(area);
            // Said to everybody else here while there is something written and not sent.
            if (area.value.trim()) sayWriting(channel, thread ?? null);
          }}
          onClick={(event) => look(event.currentTarget)}
          onKeyUp={(event) => {
            if (['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) look(event.currentTarget);
          }}
          onFocusOut={() => {
            setAt(null);
            setToBot(null);
            setColon(null);
          }}
          onKeyDown={(event) => {
            setNote(null);
            if (taken.length > 0) {
              // While the bot's commands are offered, these keys choose among them; Enter is left to send.
              if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                setMarked((marked + (event.key === 'ArrowDown' ? 1 : taken.length - 1)) % taken.length);
                return;
              }
              if (event.key === 'Tab' && !event.shiftKey) {
                event.preventDefault();
                take((taken[marked] ?? taken[0]!).written);
                return;
              }
              if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                setToBot(null);
                return;
              }
            }
            if (emojiOffered.length > 0) {
              // While emoji are offered for a shortcode, these keys choose among them.
              if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                setMarked((marked + (event.key === 'ArrowDown' ? 1 : emojiOffered.length - 1)) % emojiOffered.length);
                return;
              }
              if ((event.key === 'Enter' && !event.isComposing) || event.key === 'Tab') {
                event.preventDefault();
                chooseEmoji(emojiOffered[marked] ?? emojiOffered[0]!);
                return;
              }
              if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                setColon(null);
                return;
              }
            }
            if (at && offered.length > 0) {
              // While names are offered, these keys choose among them.
              if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                setMarked((marked + (event.key === 'ArrowDown' ? 1 : offered.length - 1)) % offered.length);
                return;
              }
              if ((event.key === 'Enter' && !event.isComposing) || event.key === 'Tab') {
                event.preventDefault();
                choose(offered[marked] ?? offered[0]!);
                return;
              }
              if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                setAt(null);
                return;
              }
            }
            // Up and Down go back and forth through what the reader sent here, where they are not the box's (`recalled.ts`).
            const area = event.currentTarget;
            // What they sent is gone through only for the keys that go back through it, not at every key.
            const sent = event.key === 'ArrowUp' || event.key === 'ArrowDown' ? sentHere(thread ? threads.value[thread] : messages.value[channel], me.value?.actor, thread) : [];
            const asWritten = { text: area.value, from: area.selectionStart, to: area.selectionEnd };
            const back = recall(event.key, asWritten, sent, recalls.get(kept) ?? null, { offered: taken.length > 0 || emojiOffered.length > 0 || (!!at && offered.length > 0), phone: touched || phone.value });
            if (back) {
              event.preventDefault();
              if (back.recalling) recalls.set(kept, back.recalling);
              else recalls.delete(kept);
              write(area, { text: back.text, from: back.text.length, to: back.text.length });
              fit(area);
              look(area);
              return;
            }
            const tool = toolFor(event);
            if (tool) {
              event.preventDefault();
              use(event.currentTarget, tool);
              return;
            }
            // Written at length, Enter ends a line as it does anywhere else something long is written; with Ctrl or ⌘ held it sends.
            if (wide && event.key === 'Enter' && (event.ctrlKey || event.metaKey) && !event.isComposing) {
              event.preventDefault();
              void send();
              return;
            }
            // A keyboard on glass has no Shift to hold: there Enter ends a line, and what sends is the button.
            if (event.key === 'Enter' && (event.shiftKey || touched || wide) && !event.isComposing) {
              // In a list, the next line is the next item.
              const area = event.currentTarget;
              const next = newline({ text: area.value, from: area.selectionStart, to: area.selectionEnd });
              if (next) {
                event.preventDefault();
                write(area, next);
              }
              return;
            }
            if (event.key === 'Enter' && !event.isComposing) {
              event.preventDefault();
              void send();
            }
          }}
        />
        <div ref={bar} class="composer-foot" data-dropped={folded.length}>
        <button class="ghost icon attach" aria-label="Attach a file" data-tip="Attach a picture, a document, anything. Files can also be dropped here or pasted." onClick={() => picker.current?.click()}>
          <Clip />
        </button>
        {/* Under "…" where the bar has no room for it, as the tools after it are (`toolsfold.ts`). */}
        {!folded.includes('emoji') && <EmojiButton label="Emoji" act="emoji" tip="Put an emoji in: or type : and its name" onChoose={putIn} />}
        <Tools area={box} hide={folded} />
        <ComposerMore dropped={folded} area={box} wide={wide} onWide={onWide} onEmoji={putIn} />
        {/* Sending is the last of them, after a rule: beside the other tools, not off by itself at the far edge. */}
        <span class="format-rule" />
        {onWide && !folded.includes('widen') && (
          <button
            type="button"
            class={classes('ghost icon widen', wide && 'on')}
            aria-label={wide ? 'Write under the channel again' : 'Write in the panel at the right, where there is more room'}
            data-tip={wide ? 'Write under the channel again' : 'Open in the panel, with room to write'}
            aria-pressed={!!wide}
            onClick={onWide}
          >
            {signs.openOut()}
          </button>
        )}
        {/* Beside Send, while what is written names two or more of the agents who talk things over here. */}
        <DiscussSend channel={channel} text={text} disabled={arriving > 0} short={folded.includes('discuss')} onDiscuss={() => void send('discuss')} />
        <button
          class="primary icon send"
          aria-label="Send"
          data-tip={sender.busy ? 'Sending…' : wide ? 'Send (Ctrl+Enter)' : 'Send (Enter)'}
          aria-busy={sender.busy || undefined}
          disabled={(!text.trim() && attached.length === 0) || arriving > 0 || sender.busy}
          // Under a finger the caret stays in the box when this is pressed: taking it would put the keyboard away after every message.
          onMouseDown={touched ? (event) => event.preventDefault() : undefined}
          onClick={() => void send()}
        >
          <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">
            <path d="M2.6 15.2 16 9 2.6 2.8l2 6.2zM4.6 9H10" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round" />
          </svg>
        </button>
        </div>
        {note && (
          <div class="composer-note faint" role="status">
            {note}
          </div>
        )}
      </div>
      <Refused failed={sender.failed} />
    </div>
  );
}

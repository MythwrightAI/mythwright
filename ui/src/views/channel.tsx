// A channel: people, agents and bots talking in one place.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Member, Message } from '../api.ts';
import { LEAST_WIDTH } from '../context.ts';
import { countDrawn } from '../drawn.ts';
import { PANEL_WIDTH } from './edge.tsx';
import { Offers } from './offers.tsx';
import { handleOfMember } from '../mentions.ts';
import { touched } from '../phone.ts';
import { writing, writingIn } from '../peopletyping.ts';
import { Typing } from './typing.tsx';
import { effect, signal } from '@preact/signals';
import { agents, attempt, channels, contextFront, contextOpen, contextWidth, contextWidthSaid, foldContext, keepContext, keptContext, loadMessages, loadThread, messages, openTab, projects, takeHint, threads } from '../store.ts';
import { Empty, Prose } from '../ui.tsx';
import { CouncilSaid } from './councilsaid.tsx';
import { SaidIn, WordsOf } from './pathlink.tsx';
import { actorKind, classes, initials, isBot, when } from '../util.ts';
import { AddChannelMember, Participants } from './participants.tsx';
import { Context } from './context.tsx';
import { useSlid } from './toolsslide.ts';
import { useOneAtATime } from './oneside.ts';
import { calledOf, hashed } from '../kept.ts';
import { signs } from './signs.tsx';
import { FollowButton } from './followbutton.tsx';
import { Subject } from './conversed.tsx';
import { learnModels, modelOf, Standing, Who } from './who.tsx';
import { FailedRun } from './failedrun.tsx';
import { isExternal } from '../external.ts';
import { ArchivedHead, ArchivedLine } from './archivedpart.tsx';
import { Topic } from './topic.tsx';
import { ChannelSaid } from './channelsaid.tsx';
import { useKept, useKeptRef } from './returned.tsx';
import { earlierSaid, folded, toggled } from '../folded.ts';
import { standsBy, useKeptSizes } from '../inview.ts';
import { useKeptAtFoot } from '../atfoot.ts';
import { Receipts } from './receipt.tsx';
import { AskedIn, placeAsked } from '../msgdecided.ts';
import { DiscussionHead, MarkTag } from './discussing.tsx';
import { Attached } from './attached.tsx';
import { aboutShown, sameAbout } from '../fleetchannel.ts';
import { TurnsUnder } from './turnsunder.tsx';
import { MessageActs, PinnedHead, PinnedMark } from './marked.tsx';
import { Composer } from './composer.tsx';
import { MessageReactions } from './reactions.tsx';
import { isSendingMessage, keyOfSending, readOfMessages, withMessagesComing } from '../messagesending.ts';
import { messagesOnWay } from '../onway.ts';
// The thread open beside each channel is `threadopen.ts`'s, which what leads to a thread takes without this (card 1321).
import { openThread, showThread } from './threadopen.ts';
export { showThread };
/**
 * The message a finger last touched, by its id. What can be done with a
 * message is shown while it is pointed at, and a finger points at nothing:
 * touching the message shows it, and touching it again puts it away.
 */
const picked = signal<string | null>(null);
/** The channel whose composer is drawn tall in the panel at its right, where a long message has room; none when it is under the channel. */
const writingWide = signal<string | null>(keptContext('writing') || null);
effect(() => keepContext('writing', writingWide.value ?? ''));

export function ChannelView({ id }: { id: string }) {
  const channel = channels.value.find((entry) => entry.id === id);
  const read = messages.value[id];
  // What was sent here and is on its way, drawn after what was read until a reading holds it (`onway.ts`).
  const list = read && withMessagesComing(read, messagesOnWay.still(id, readOfMessages(read)), null);
  useEffect(() => {
    if (read) messagesOnWay.seen(id, readOfMessages(read));
  }, [id, read]);
  const [adding, setAdding] = useState(false);
  const scroller = useRef<HTMLDivElement>(null);
  // Whether it was at its newest message when it was last drawn: kept by its tab, so that it is shown again where it was left.
  const pinned = useKeptRef('channel.pinned', true);
  // Where it was last put at its newest message: a scroll that leaves it there is its own and not the reader's, though
  // what is under it has since come into sight at another height than it stood by (`inview.ts`).
  const putAt = useRef(-1);
  const toFoot = (box: HTMLElement) => {
    box.scrollTop = box.scrollHeight;
    putAt.current = box.scrollTop;
  };
  const [flash, setFlash] = useState<string | undefined>(undefined);
  // What a bot says again and again that the reader has shown, by the first of each run (`folded.ts`): kept by its tab.
  const [unfolded, setUnfolded] = useKept<string[]>('channel.unfolded', []);
  // The message whose press shows or folds what came before it, and where it was in the window: it is kept there as that is drawn.
  const steady = useRef<{ id: string; top: number } | null>(null);

  useEffect(() => {
    if (!messages.value[id]) void attempt(() => loadMessages(id));
    setFlash(takeHint(`channel:${id}`)?.message);
  }, [id]);

  // Stay at the newest message unless the reader has scrolled up to read.
  useLayoutEffect(() => {
    const box = scroller.current;
    if (!box) return;
    const target = flash ? box.querySelector(`[data-id="${flash}"]`) : null;
    if (target) target.scrollIntoView({ block: 'center' });
    else if (pinned.current) toFoot(box);
  }, [list?.length, flash]);
  // What is out of sight is not laid out while an edge is held, and stands as tall as it last was (`inview.ts`).
  useKeptSizes(scroller, [!!channel]);
  // Whatever grows in it (reactions coming under a message, a picture loading, what comes into sight at another height
  // than it stood by) or makes it shorter (the box under it growing, card 1128) leaves it at its newest message if the
  // reader was there (`atfoot.ts`, card 1273).
  useKeptAtFoot(scroller, () => pinned.current && !flash && !steady.current, toFoot, [!!channel, flash]);
  // What was shown or folded under the pointer leaves the press where it was: what came before it is drawn over it.
  useLayoutEffect(() => {
    const held = steady.current;
    const box = scroller.current;
    if (!held || !box) return;
    steady.current = null;
    const now = box.querySelector(`:scope > [data-id="${held.id}"]`);
    if (now) box.scrollTop += now.getBoundingClientRect().top - held.top;
  });

  // Which model each agent here runs on is found out once it is looked at, and what each model its messages name is called.
  const names = channel?.members.map((member) => member.actor).join(',') ?? '';
  const said: Record<string, string[]> = {};
  for (const one of list ?? []) {
    if (!one.model || actorKind(one.author) !== 'agent') continue;
    const of = (said[one.author.slice('agent:'.length)] ??= []);
    if (!of.includes(one.model)) of.push(one.model);
  }
  const ids = Object.entries(said).map(([agent, models]) => `${agent}:${models.join('|')}`).join(',');
  useEffect(() => {
    if (channel) learnModels(channel.members, said);
  }, [names, ids]);

  if (!channel) return <Empty title="This channel is gone" />;
  const members = channel.members;
  // A bot's repeated updates folded under the latest of each (`folded.ts`), one asked for never hidden.
  const drawn = folded(list ?? [], unfolded, flash);
  const keys = drawn.flatMap((one) => (one.earlier ? [one.earlier.key] : []));
  // Those that answer by themselves when asked: agents, bots (a project's conductor among them) and councils.
  const answering = members.filter((member) => ['agent', 'bot', 'conductor', 'council'].includes(actorKind(member.actor)));
  // Those that answer here: one the factory does not start is asked nothing by what is said.
  const agentsHere = members.filter((member) => actorKind(member.actor) === 'agent' && !isExternal(agents.value.find((slot) => slot.name === member.name)));

  // How the composer is given a name to ask, by whatever is outside it.
  const ask = useRef<((handle: string) => void) | null>(null);
  // And how it is given words to begin with, as they are.
  const say = useRef<((words: string) => void) | null>(null);
  const under = openThread.value[id];
  const root = under ? read?.find((message) => message.id === under) : undefined;
  const open = (message: string | null) => {
    const { [id]: _was, ...rest } = openThread.value;
    openThread.value = message ? { ...rest, [id]: message } : rest;
    // It is what is in front in the panel, from the moment it is opened.
    if (message) contextFront.value = 'thread';
    // A thread is read in the panel at the right, so opening one opens the
    // panel, and it stays open: closing the thread closes the thread.
    if (message && !contextOpen.value) foldContext();
  };

  // The panel at the right is there when it was opened, and whenever a thread is, which is read in it.
  const wide = writingWide.value === id;
  const beside = contextOpen.value || !!root || wide;
  // Coming in, it slides into the room it takes; going, a copy of it slides out over the room it gave back (`toolsslide.ts`).
  const slid = useSlid(beside);
  // One thing at a time at the right of the page (card 881): the panel coming puts away a drawer open there, and a
  // drawer opened beside the channel puts the panel away, which comes back as that drawer is put away.
  useOneAtATime(beside, () => foldBeside(), () => !contextOpen.value && foldContext());
  // Writing at length is asked for and given up from the composer: with the
  // panel as it was before, gone again if it was only there for this.
  // It is written there only while its tab is in front in the panel. With
  // another tab in front, a thread say, it is written under the channel as
  // ever, and the tab waits with what has been written so far.
  const writingThere = wide && contextFront.value === 'write';
  const writeWide = () => {
    if (writingThere) {
      writingWide.value = null;
      return;
    }
    writingWide.value = id;
    contextFront.value = 'write';
  };
  const hint =
    agentsHere.length === 1 && answering.length === 1
      ? `Message ${hashed(channel)}. ${agentsHere[0]!.name} answers what you say here.`
      : answering.length > 0
        ? `Message ${hashed(channel)}. Type @ to ask one of them.`
        : `Message ${hashed(channel)}`;
  const foldBeside = () => {
    // Folded away, it takes the thread that was open in it with it, and what is written goes back under the channel.
    if (root) open(null);
    if (wide) writingWide.value = null;
    if (contextOpen.value || !beside) foldContext();
  };

  // What a drag of the panel's edge is held to: this is not drawn again while the edge is held.
  countDrawn('channel');
  return (
    <div
      class="channel"
      ref={slid.box}
      // The channel, then the tools panel when it is there: as wide as it
      // was left, or as much of that as the window has room for once the
      // channel has what it needs.
      // The width is a property of the grid, so that the panel's edge can
      // set it straight onto the layout while it is held, with nothing
      // here drawn again until it is let go (`views/edge.tsx`).
      // Until the reader says otherwise it is the usual width as text is the usual size, and as much wider as text is
      // larger, so that the tabs it begins with are all on its line whatever a theme says of text.
      style={{ [PANEL_WIDTH]: contextWidthSaid.value ? `${contextWidth.value}px` : `calc(${contextWidth.value}px * var(--size))`, gridTemplateColumns: `minmax(360px, 1fr)${beside ? ` minmax(${LEAST_WIDTH}px, var(${PANEL_WIDTH}))` : ''}` }}
    >
    <div class="split" style="grid-template-rows:auto 1fr auto auto">
      <div class="view-head">
        {channel.conversation ? (
          <Subject channel={channel} />
        ) : channel.kept ? (
          <h1>
            <span class="kept-lock" role="img" aria-label="Private" title="Private: read by whoever is in it and nobody else">
              {signs.lock(15)}
            </span>
            {calledOf(channel)}
          </h1>
        ) : (
          <h1># {channel.name}</h1>
        )}
        {channel.topic && <Topic topic={channel.topic} />}
        <ArchivedHead channel={channel} />
        <span class="grow" />
        <PinnedHead channel={channel} />
        {!channel.conversation && <FollowButton thing={{ kind: 'channel', thing: channel.id }} />}
        <Participants members={members} channel={channel} />
        {/* The panel on the right, folded away or brought back, by the gear every page's settings are opened by (the owner,
            2026-12-03: "make the side panel a gear icon. do the same for channels"), lit while the panel is open. */}
        <button
          class="ghost icon context-fold"
          aria-label={beside ? 'Collapse the tools panel' : 'Expand the tools panel'}
          aria-expanded={beside}
          aria-pressed={beside}
          title={beside ? 'Close settings' : 'Settings: threads, what was attached, the channel and its people, the board, the documents'}
          onClick={foldBeside}
        >
          {signs.gear()}
        </button>
      </div>
      <div
        class="messages"
        ref={scroller}
        onScroll={(event) => {
          const box = event.currentTarget;
          if (Math.abs(box.scrollTop - putAt.current) < 1) return;
          pinned.current = box.scrollHeight - box.scrollTop - box.clientHeight < 60;
        }}
      >
        <ChannelSaid id={id} list={list} agentsHere={agentsHere} onAdd={() => setAdding(true)} />
        {drawn.map(({ message, follows, earlier }, index) => (
          <MessageRow
            key={message.id}
            message={message}
            follows={follows}
            far={index < drawn.length - NEAR}
            stop={index === drawn.length - 1}
            earlier={
              earlier && {
                count: earlier.count,
                open: earlier.open,
                onToggle: (event) => {
                  const at = (event.currentTarget as Element).closest('.message');
                  steady.current = at ? { id: message.id, top: at.getBoundingClientRect().top } : null;
                  setUnfolded((was) => toggled(was, earlier.key, !earlier.open, keys));
                },
              }
            }
            flash={flash === message.id}
            onThread={() => open(message.id)}
            // Lit while its thread is what is being read beside it; not while another tab of the panel is in front.
            inThread={under === message.id && contextFront.value === 'thread'}
          />
        ))}
        {/* Who is typing here, as the next line of what is said (card 1176): scrolled with the list and in sight where it
            is at its end. Its room is there whether or not anybody is typing, so nothing moves as they come and go. */}
        {!channel.archived && <Typing names={writingIn(writing.value, id)} log />}
      </div>
      {/* Who can be asked here, over where they are asked: the agents and the bots. The people are in the head.
          Each says by its mark whether it is working, and nothing else on the page does. */}
      {answering.length > 0 && (
        <div class="members" aria-label="Agents and bots in this channel">
          {answering.map((member) => (
            // Pressing one begins asking it: its name goes where the caret is.
            <Participant key={member.actor} member={member} onAsk={() => ask.current?.(handleOfMember(member))} />
          ))}
        </div>
      )}
      {/* Under the channel, unless it is being written in the panel beside it just now. */}
      {/* In an archived channel nothing is said: one line says so where the composer was. */}
      {channel.archived ? <ArchivedLine channel={channel} /> : !writingThere && <Composer key={id} channel={id} members={members} ask={ask} say={say} hint={hint} onWide={writeWide} />}
      {adding && <AddChannelMember begins="agent" channel={channel} onClose={() => setAdding(false)} />}
    </div>
    {beside && (
      <Context
        channel={channel}
        coming={slid.coming}
        messages={read ?? []}
        thread={root ? <Thread channel={id} root={root} members={members} /> : null}
        writing={wide && !channel.archived ? <Composer key={id} channel={id} members={members} ask={ask} say={say} hint={hint} wide onWide={writeWide} /> : null}
        onCloseWriting={() => {
          // The panel stays, as it does when a thread in it is closed.
          if (!contextOpen.value) foldContext();
          writingWide.value = null;
        }}
        onAway={foldBeside}
        // What is begun from the panel (a command of the bot's) is written where the message is.
        onSay={(words) => say.current?.(words)}
        onCloseThread={() => {
          // The panel stays, with the reader's own tabs, even where it was only there for the thread.
          if (!contextOpen.value) foldContext();
          open(null);
        }}
      />
    )}
    </div>
  );
}

/**
 * A thread: one message and what has been said under it. It is read in
 * the tools panel beside the channel, as a tab of it, so that there is
 * one thing at the right of a channel and not two. In a thread an agent that has been talking in it goes on
 * answering without being named again.
 */
function Thread(props: { channel: string; root: Message; members: Member[] }) {
  const { channel, root } = props;
  const read = threads.value[root.id];
  // What was sent under it and is on its way, after what was read until a reading holds it (`onway.ts`).
  const said = read && withMessagesComing(read, messagesOnWay.still(channel, readOfMessages(read)), root.id);
  useEffect(() => {
    if (read) messagesOnWay.seen(channel, readOfMessages(read));
  }, [channel, read]);
  const archivedHere = channels.value.find((one) => one.id === channel && one.archived);
  const scroller = useRef<HTMLDivElement>(null);
  // Whether the reader is at what was said last, where the thread is kept as what is in sight comes to be laid out.
  const atFoot = useRef(true);
  useEffect(() => void attempt(() => loadThread(channel, root.id)), [channel, root.id]);
  useLayoutEffect(() => {
    if (scroller.current) scroller.current.scrollTop = scroller.current.scrollHeight;
  }, [said?.length]);
  useKeptSizes(scroller);
  // Whatever grows in it, or makes it shorter, leaves it at what was said last if the reader was there (`atfoot.ts`).
  useKeptAtFoot(
    scroller,
    () => atFoot.current,
    (box) => (box.scrollTop = box.scrollHeight),
  );
  return (
    <div class="thread">
      <DiscussionHead channel={channel} root={root.id} />
      <div
        class="messages"
        ref={scroller}
        onScroll={(event) => {
          const box = event.currentTarget;
          atFoot.current = box.scrollHeight - box.scrollTop - box.clientHeight < 60;
        }}
      >
        <MessageRow message={root} flash={false} />
        <div class="thread-count faint">{read ? (read.length === 1 ? '1 reply' : `${read.length} replies`) : 'Reading the thread'}</div>
        {said?.map((message, index) => (
          <MessageRow key={message.id} message={message} follows={said[index - 1]} flash={false} far={index < said.length - NEAR} stop={index === said.length - 1} />
        ))}
        {/* Who is writing in the thread, as the next line of it under its last reply, as in the channel. */}
        {!archivedHere && <Typing names={writingIn(writing.value, channel, root.id)} log />}
      </div>
      {!archivedHere && (
        <TurnsUnder
          typingSays
          thread={`thread:${root.id}`}
          last={[root, ...(said ?? [])].findLast((one) => one.author.startsWith('user:'))?.body ?? null}
          again={(words) => attempt(() => api.post(channel, words, root.id))}
        />
      )}
      {archivedHere ? (
        <ArchivedLine channel={archivedHere} />
      ) : (
        <Composer key={root.id} channel={channel} thread={root.id} members={props.members} hint="Reply in the thread. Whoever was answering here goes on answering." />
      )}
    </div>
  );
}

/** An agent or a bot in the channel, in the row over its composer. Pointing at it says what it is. */
function Participant({ member, onAsk }: { member: Member; onAsk?: () => void }) {
  const kind = actorKind(member.actor);
  return (
    <Who member={member} class={classes('badge plain', kind)} onPress={onAsk} says={onAsk && `Ask ${member.name}`}>
      {kind === 'agent' && <Standing agent={member.actor.slice('agent:'.length)} />}
      {member.name}
    </Who>
  );
}

/**
 * How many of the newest messages are always laid out (`inview.ts`): what a reader is most often at and what arrives,
 * so that a list kept at its foot is as tall there as it is, whatever comes into sight above it.
 */
const NEAR = 50;

function MessageRow(props: { message: Message; follows?: Message; flash: boolean; onThread?: () => void; inThread?: boolean; far?: boolean; stop?: boolean; earlier?: { count: number; open: boolean; onToggle: (event: Event) => void } }) {
  const { message, follows, flash, onThread } = props;
  const replies = message.replies ?? 0;
  const kind = actorKind(message.author);
  // What the factory's bot says is the bot's, as anybody's message is theirs: which blueprint's step
  // had it said is kept with the message for whoever reads the journal, and is no part of the channel.
  // One that keeps more than it says (the whole of an error) has that opened under it.
  const more = message.said_by?.detail ? message.said_by : null;
  const [opened, setOpened] = useState(false);
  // What wrote it: the model put down with the message, by the name its provider gives it, else, for one put down with
  // none, what its agent runs on now (`modelOf`).
  const said = (one: Message) => (actorKind(one.author) === 'agent' ? modelOf(one.author.slice('agent:'.length), one.model) : null);
  const model = said(message);
  const author = { actor: message.author, name: message.author_name };
  // Consecutive messages from one author within five minutes read as one,
  // unless a different model wrote the second, as each is said.
  const continued =
    follows &&
    follows.author === message.author &&
    // Said for somebody under a grant is never one with what was said for nobody, or for another.
    follows.for === message.for &&
    message.created - follows.created < 300_000 &&
    said(follows) === model &&
    sameAbout(follows, message);
  // Of which project, where the channel is not that project's own (`fleetchannel.ts`).
  const channelProject = channels.value.find((one) => one.id === message.channel)?.project ?? null;
  const about = aboutShown(message, channelProject, (id) => projects.value.find((one) => one.id === id)?.name);
  // What can be done with the message, shown while it is pointed at or has the keyboard (`marked.tsx`). One that has
  // replies already has the way into its thread: their count.
  // One on its way (`onway.ts`) is drawn faint, saying Sending… where its time will be, with nothing to do with it yet.
  const sending = isSendingMessage(message);
  const actions = sending ? null : <MessageActs message={message} continued={!!continued} onThread={onThread} used={() => (picked.value = null)} />;
  return (
    <div
      class={classes('message', props.far && 'said-far', props.inThread && 'in-thread', picked.value === message.id && 'picked', sending && 'sending')}
      data-id={sending ? undefined : message.id}
      data-sending={sending ? keyOfSending(message) : undefined}
      aria-busy={sending || undefined}
      // The keyboard goes from message to message by the keys of a message (`messagekeys.ts`); Tab comes to the newest.
      tabIndex={props.stop ? 0 : -1}
      // Out of sight it is not laid out, and stands as tall as it was last laid out (`inview.ts`).
      style={`${standsBy(message.id, 60)}${flash ? ';background:var(--accent-soft)' : ''}`}
      onClick={
        touched
          ? (event) => {
              // A touch on something in the message that does something of its own is not a touch on the message.
              if ((event.target as Element).closest('a, button, .who-anchor, .attached')) return;
              picked.value = picked.value === message.id ? null : message.id;
            }
          : undefined
      }
    >
      {continued ? (
        <span />
      ) : (
        <Who member={author}>
          <div class={classes('avatar', kind)}>{kind === 'system' ? '◆' : initials(message.author_name)}</div>
        </Who>
      )}
      <div>
        {!continued && (
          <div>
            {/* Words, and nothing to point at or press: who somebody is, is the card over their picture beside this. */}
            {message.for_name ? (
              // Said for a person under a grant they gave: that person first, through the agent that said it.
              <span class="said-for" title={`Said by ${message.author_name} for ${message.for_name}, under a grant they gave`}>
                <span class="who user">{message.for_name}</span>
                <span class="when through"> · through {message.author_name}</span>
              </span>
            ) : (
              <span class={classes('who', kind)}>{message.author_name}</span>
            )}
            {kind === 'agent' && (
              <span class="when">
                agent
                {model && (
                  <>
                    {' · '}
                    <span class="model" title="The model that wrote this">
                      {model}
                    </span>
                  </>
                )}
              </span>
            )}
            {(isBot(kind) || kind === 'council') && <span class="when">{kind}</span>}
            {about && (
              <span class="when about-project" title={`Of the project ${about}`}>
                {about}
              </span>
            )}
            {sending ? <span class="when sending-said">Sending…</span> : <span class="when">{when(message.created)}</span>}
            {/* After who said it and when, on their line: further along under a long name than a short one. */}
            {actions}
          </div>
        )}
        {!sending && <PinnedMark message={message} />}
        <MarkTag mark={message.mark} />
        {message.body && (
          <div class="body">
            {/* A file named in it is of the channel's project, where it is one's. */}
            <WordsOf.Provider value={channelProject}>
              <SaidIn.Provider value={message.channel}>
                {kind === 'council' ? (
                  <CouncilSaid body={message.body} />
                ) : (
                  // Each question asked in it is drawn read in its place, its choices to press (card 1372, `msgdecided.ts`).
                  <AskedIn.Provider value={message.decided?.length ? { message: message.id, channel: message.channel, blocks: message.decided } : null}>
                    <Prose text={placeAsked(message.body, message.decided)} />
                  </AskedIn.Provider>
                )}
              </SaidIn.Provider>
            </WordsOf.Provider>
          </div>
        )}
        {((message.attachments?.length ?? 0) > 0 || (message.removed?.length ?? 0) > 0) && <Attached attachments={message.attachments ?? []} channel={message.channel} removed={message.removed} />}
        {(message.offers?.length ?? 0) > 0 && <Offers message={message} />}
        {!sending && <MessageReactions message={message} />}
        {!sending && <Receipts message={message.id} />}
        {/* One that keeps more than it says (the whole of an error) says so where it can be seen without pointing. */}
        {more && (
          <button class="ghost link said-more" aria-expanded={opened} onClick={() => setOpened(!opened)}>
            {opened ? 'Hide details' : 'Details'}
          </button>
        )}
        {more && opened && (
          <div class="said-by">
            <pre>{more.detail}</pre>
            {/* What ran is looked at where what runs is, by whoever wants it; the channel does not speak of it. A run the
                message is about (one that failed) is opened first, at the step that failed. */}
            {more.about_run && <FailedRun run={more.about_run} />}
            <button class="ghost link" onClick={() => openTab({ kind: 'instance', id: more.instance })}>
              Open what was running
            </button>
          </div>
        )}
        {onThread && replies > 0 && (
          <button class="ghost link replies" onClick={onThread}>
            {replies === 1 ? '1 reply' : `${replies} replies`}
          </button>
        )}
        {/* The latest of what a bot says again and again: how many like it came before, shown or folded by a press (`folded.ts`). */}
        {props.earlier && (
          <button class="ghost link earlier-updates" aria-expanded={props.earlier.open} onClick={props.earlier.onToggle}>
            {earlierSaid(props.earlier.count, props.earlier.open)}
          </button>
        )}
      </div>
      {/* One that carries on from the last has no such line: there it is on the message's upper edge, where its words start. */}
      {continued && actions}
      {/* And one on its way says so there, over the end of its first line, taking no room. */}
      {continued && sending && <span class="when sending-said sending-over">Sending…</span>}
    </div>
  );
}

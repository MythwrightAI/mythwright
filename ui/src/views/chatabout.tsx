// Chat about this… (card 1105; the owner: "add a chat about this.. line item that opens a new panel (like the
// automations line item) and gives us a list of channels that we can select and if channel is selected open it (with a
// breadcrumb) embedded in that settings panel and when the user messages the channel attach the table as context or
// give an option to attach the table to the channel's docs"): a part of a table's Tools panel (`tabletools.tsx`).
//
// At `chat` it lists the channels the reader may write in, the table's project's first, found by what is typed
// (`chatChannels`); at `chat/<channel>` it shows that channel in the panel under a path back (Settings › Chat ›
// #channel): its latest messages, as the channel shows them, and a box to write in. What is sent there ends with the
// table as its context (`withContext`): a link to it at the view looked at, its address and its filter, read by an
// agent as any message is. Beside the box, once, Add to this channel's Docs keeps the table to hand there (card 1066's
// Docs, as `table:<project>/<name>`). Who may write and read are as they are anywhere: the list offers only channels
// the reader may write in, and the daemon asks whoever adds to Docs whether they may read the table.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { chatChannels, tableDoc, withContext } from '../chatabout.ts';
import type { Looked } from '../chatabout.ts';
import { addDoc, readDocs } from '../channeldocs.ts';
import { hashed } from '../kept.ts';
import { attempt, channels, loadMessages, me, messages, toast } from '../store.ts';
import { Prose } from '../ui.tsx';
import { signs } from './signs.tsx';

/** How many of a channel's latest messages the panel shows: the channel itself has the rest. */
const LATEST = 30;

export function ChatPart({ at, looked, open }: { at: string; looked: Looked; open: (at: string) => void }) {
  const id = at.startsWith('chat/') ? decodeURIComponent(at.slice('chat/'.length)) : null;
  return id ? <ChatIn id={id} looked={looked} open={open} /> : <ChatChannels looked={looked} open={open} />;
}

/** Whoever reads, as far as writing in a channel goes. */
function writer() {
  const who = me.value;
  return who ? { actor: who.actor, scopes: who.principal.scopes, owner: who.account?.role === 'owner' } : null;
}

function ChatChannels({ looked, open }: { looked: Looked; open: (at: string) => void }) {
  const [typed, setTyped] = useState('');
  const by = writer();
  const offered = by ? chatChannels(channels.value, looked.project, by, typed) : [];
  return (
    <div class="stack chat-about">
      <p class="faint tools-said">Talk about {looked.title} in a channel: what you send there names it, at this view.</p>
      <input type="search" class="chat-about-find" aria-label="Find a channel" placeholder="Find a channel" value={typed} onInput={(event) => setTyped(event.currentTarget.value)} data-first />
      <div class="table-details-lines">
        {offered.map((one) => (
          <button key={one.id} type="button" class="ghost table-detail" data-chat-channel={one.name} onClick={() => open(`chat/${encodeURIComponent(one.id)}`)}>
            <span class="table-detail-mark" aria-hidden="true">
              {one.kept ? signs.lock(14) : '#'}
            </span>
            <span class="truncate">{one.kept ? (one.title ?? one.name) : one.name}</span>
            {one.project === looked.project && <span class="hint">this project</span>}
            <span class="table-detail-more" aria-hidden="true">
              {signs.on()}
            </span>
          </button>
        ))}
        {offered.length === 0 && <p class="faint tools-said">{typed.trim() ? 'No channel you may write in is called that.' : 'There is no channel you may write in.'}</p>}
      </div>
    </div>
  );
}

function ChatIn({ id, looked, open }: { id: string; looked: Looked; open: (at: string) => void }) {
  const channel = channels.value.find((one) => one.id === id);
  const list = messages.value[id];
  const [text, setText] = useState('');
  const [sending, setSending] = useState(false);
  // Whether the table is in the channel's Docs: asked once the channel shows, and offered to be added while it is not.
  const [inDocs, setInDocs] = useState<boolean | null>(null);
  const scroller = useRef<HTMLDivElement>(null);
  const doc = tableDoc(looked.project, looked.name);
  useEffect(() => {
    if (!messages.value[id]) void attempt(() => loadMessages(id));
    let stale = false;
    readDocs(id).then(
      (docs) => !stale && setInDocs(docs.some((one) => one.doc === doc)),
      () => !stale && setInDocs(true),
    );
    return () => {
      stale = true;
    };
  }, [id, doc]);
  useLayoutEffect(() => {
    const box = scroller.current;
    if (box) box.scrollTop = box.scrollHeight;
  }, [list?.length]);
  if (!channel) return <p class="faint tools-said">This channel is gone.</p>;
  const called = hashed(channel);
  const send = async () => {
    if (!text.trim() || sending) return;
    setSending(true);
    const sent = await attempt(() => api.post(id, withContext(text, looked)));
    setSending(false);
    if (sent === undefined) return;
    setText('');
    void loadMessages(id);
  };
  const keep = async () => {
    if ((await attempt(() => addDoc(id, doc))) === undefined) return;
    setInDocs(true);
    toast(`${looked.title} is in ${called}'s Docs.`);
  };
  const shown = (list ?? []).filter((one) => !one.thread).slice(-LATEST);
  return (
    <div class="chat-about chat-about-in">
      <nav class="crumbs chat-about-path" aria-label="Where this is">
        <button type="button" class="link" onClick={() => open('')}>
          Settings
        </button>
        <span class="faint" aria-hidden="true">
          ›
        </span>
        <button type="button" class="link" onClick={() => open('chat')}>
          Chat
        </button>
        <span class="faint" aria-hidden="true">
          ›
        </span>
        <span class="truncate" aria-current="page">
          {called}
        </span>
      </nav>
      <div class="chat-about-messages" ref={scroller}>
        {list === undefined && <p class="faint">Reading the channel</p>}
        {list && shown.length === 0 && <p class="faint">Nothing has been said here yet.</p>}
        {shown.map((one) => (
          <div key={one.id} class="chat-about-message" data-id={one.id}>
            <strong class="truncate">{one.author_name}</strong>
            <Prose text={one.body} />
          </div>
        ))}
      </div>
      {channel.archived ? (
        <p class="faint">{called} is archived: nothing is said there.</p>
      ) : (
        <div class="chat-about-write">
          <textarea
            aria-label={`Message ${called}`}
            placeholder={`Message ${called} about ${looked.title}`}
            rows={3}
            value={text}
            data-first
            onInput={(event) => setText(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
                event.preventDefault();
                void send();
              }
            }}
          />
          <div class="row">
            {inDocs === false && (
              <button type="button" class="ghost" title={`Keep ${looked.title} to hand in ${called}'s Docs, for everybody in it and its agents`} onClick={() => void keep()}>
                Add to this channel's Docs
              </button>
            )}
            <span class="grow" />
            <button type="button" class="primary" disabled={!text.trim() || sending} onClick={() => void send()}>
              Send
            </button>
          </div>
          <span class="faint chat-about-says">What you send names {looked.title} at its view {looked.view}.</span>
        </div>
      )}
    </div>
  );
}

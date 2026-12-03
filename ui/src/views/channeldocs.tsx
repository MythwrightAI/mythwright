// The Docs tab of the Tools panel beside a channel (card 850, which made
// Media and Docs one tab), in groups, each folded or open as the reader
// left it and shown only where it holds something: Documents, those the
// channel keeps to hand, the same for everybody in it (`channeldocs.ts`),
// always there for the way to add one; Media, Files and Artifacts, what was
// attached in the channel (`channelattached.tsx`, `groupOf` in `context.ts`).
//
// Each is a line that says what it is called and where it is, or what has
// become of it; pressed, it is read here in place, as a page is among the
// media, with the way back and the way to open it as a tab of its own.
// Whoever may write in the channel adds one from the libraries and files
// of the projects of the channel's workspace, in a list that opens in the
// panel and lies over nothing, and takes one away from its line. It is
// read once and again as the daemon says the list changed. A file of a
// project pressed where it is attached to a message is opened here
// (`docshown.ts`), and added to the list where whoever pressed may write
// in the channel; where they may not, it is read here and not added.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api, shown } from '../api.ts';
import type { Attachment, Channel, Entry, Message } from '../api.ts';
import { addDoc, lineOf, mayChange, offered, readDocs, removeDoc } from '../channeldocs.ts';
import { docAsked } from '../docshown.ts';
import type { ChannelDoc } from '../channeldocs.ts';
import { workspaces } from '../spaces.ts';
import { collections, me, openTab, projects } from '../store.ts';
import { useEvents, useFocus } from '../ui.tsx';
import { holdsProject, spaceOfChannel } from '../workspaces.ts';
import type { ComponentChildren } from 'preact';
import { signal } from '@preact/signals';
import { DOC_GROUPS, foldsOf } from '../context.ts';
import type { DocGroup } from '../context.ts';
import { Modal, Twist } from '../ui.tsx';
import { fileSize } from '../util.ts';
import { AttachedList, AttachedPage, attachedOf } from './channelattached.tsx';
import { PagePreview } from './file.tsx';

/** Where the browser keeps which groups of Docs the reader folded: theirs alone, and for every channel. */
const FOLDS = 'client.docs-folds';
const folded = signal<DocGroup[]>(
  (() => {
    try {
      return foldsOf(localStorage.getItem(FOLDS));
    } catch {
      return [];
    }
  })(),
);
function fold(group: DocGroup) {
  folded.value = folded.value.includes(group) ? folded.value.filter((one) => one !== group) : [...folded.value, group];
  try {
    localStorage.setItem(FOLDS, JSON.stringify(folded.value));
  } catch {
    /* not remembered */
  }
}

/** A group of Docs: its head, pressed to fold or open it, with how many it holds and what more it offers, and its lines. */
function Group({ id, count, acts, children }: { id: DocGroup; count: number | null; acts?: ComponentChildren; children: ComponentChildren }) {
  const group = DOC_GROUPS.find((one) => one.id === id)!;
  const open = !folded.value.includes(id);
  return (
    <section class="docs-group" data-group={id} aria-label={group.name}>
      <div class="docs-group-head">
        <button type="button" class="ghost docs-group-fold" aria-expanded={open} title={group.says} onClick={() => fold(id)}>
          <Twist open={open} />
          <span>{group.name}</span>
          {count !== null && <span class="faint">{count}</span>}
        </button>
        {acts}
      </div>
      {open && children}
    </section>
  );
}

/** Who is signed in, as changing the list goes by. */
function writer() {
  const who = me.value;
  return who ? { actor: who.actor, scopes: who.principal.scopes, owner: who.account?.role === 'owner' } : null;
}

const message = (err: unknown) => (err instanceof Error ? err.message : String(err));

export function Docs({ channel, messages }: { channel: Channel; messages: Message[] }) {
  const [docs, setDocs] = useState<ChannelDoc[] | null>(null);
  // What was attached, looked at or played in place of the list; a picture opened over the page.
  const [looking, setLooking] = useState<Attachment | null>(null);
  const [picture, setPicture] = useState<Attachment | null>(null);
  const attached = attachedOf(messages);
  const [wrong, setWrong] = useState('');
  const [open, setOpen] = useState<ChannelDoc | null>(null);
  const [adding, setAdding] = useState(false);
  // Of two readings on their way, the one asked last is what is drawn.
  const asked = useRef(0);
  const read = () => {
    const nth = ++asked.current;
    readDocs(channel.id).then(
      (now) => nth === asked.current && (setDocs(now), setWrong('')),
      (err) => nth === asked.current && setWrong(message(err)),
    );
  };
  useEffect(read, [channel.id]);
  useEvents('channel.docs', (event) => event.data?.channel === channel.id && read(), [channel.id]);
  const by = writer();
  const changes = by ? mayChange(channel, by) : false;
  const answered = (now: Promise<ChannelDoc[]>) => {
    ++asked.current;
    now.then(
      (list) => (setDocs(list), setWrong('')),
      (err) => setWrong(message(err)),
    );
  };

  // A file pressed where it is attached in this channel: read here, and kept to hand where whoever pressed may.
  // Taken as it is asked when this is run: one pressed again since the channel was drawn is the one taken, and not put away unseen.
  const pressed = docAsked.value;
  useEffect(() => {
    const now = docAsked.peek();
    if (!now || now.channel !== channel.id) return;
    docAsked.value = null;
    const doc = `${now.project}/${now.path}`;
    setOpen({ doc, kind: 'file', project: now.project, path: now.path, title: now.title, state: 'there', by: '', added: 0 });
    if (changes) answered(addDoc(channel.id, doc));
  }, [pressed, channel.id]);

  if (open) return <Opened one={open} onBack={() => setOpen(null)} />;
  if (looking) return <AttachedPage one={looking} onBack={() => setLooking(null)} />;
  return (
    <div class="channel-docs">
      <Group
        id="documents"
        count={docs?.length ?? null}
        acts={
          changes &&
          !adding && (
            <button class="ghost docs-add" onClick={() => setAdding(true)}>
              Add a document
            </button>
          )
        }
      >
      <p class="faint docs-group-says">Kept to hand for everybody in this channel, and told to its agents.</p>
      {wrong && <p class="error-text">{wrong}</p>}
      {adding && (
        <Adding
          channel={channel}
          kept={(docs ?? []).map((one) => one.doc)}
          onAdd={(doc) => answered(addDoc(channel.id, doc))}
          onDone={() => setAdding(false)}
        />
      )}
      {docs === null && !wrong && <p class="faint">Reading the documents</p>}
      {docs?.length === 0 && <p class="faint">This channel keeps no documents to hand yet.{changes ? ' Add one from a library or a project\'s files.' : ''}</p>}
      {docs?.map((one) => {
        const { said, where } = lineOf(one);
        return (
          <div key={one.doc} class={`channel-doc ${one.state}`} data-doc={one.doc}>
            {one.state === 'there' ? (
              <button class="context-row grow" title={`Read ${said} here`} onClick={() => setOpen(one)}>
                <span class="channel-doc-words">
                  <span class="truncate">{said}</span>
                  <span class="faint truncate">{where}</span>
                </span>
              </button>
            ) : (
              <span class="context-row grow nobody-to-open">
                <span class="channel-doc-words">
                  <span class="truncate">{said}</span>
                  <span class="faint truncate">{where}</span>
                </span>
              </span>
            )}
            {changes && (
              <button class="ghost icon" aria-label={`Take ${one.title ?? one.doc} out of this channel's documents`} title="Take it out of this channel's documents" onClick={() => answered(removeDoc(channel.id, one.doc))}>
                ×
              </button>
            )}
          </div>
        );
      })}
      </Group>
      {(['media', 'files', 'artifacts'] as const).map(
        (group) =>
          attached[group].length > 0 && (
            <Group key={group} id={group} count={attached[group].length}>
              <AttachedList group={group} lines={attached[group]} onLook={setLooking} onPicture={setPicture} />
            </Group>
          ),
      )}
      {picture && (
        <Modal wide onClose={() => setPicture(null)}>
          <div class="picture-opened">
            <img src={api.attachmentUrl(picture.id)} alt={picture.name} />
            <div class="row">
              <strong class="truncate">{picture.name}</strong>
              <span class="faint">{fileSize(picture.size)}</span>
            </div>
          </div>
        </Modal>
      )}
    </div>
  );
}

/** What is drawn as a picture where it is read in place, and not as text. */
const PICTURE = /\.(png|jpe?g|gif|webp|avif|svg)$/i;

/** A document read in place: as its page where it is Markdown, else as it is written. */
function Opened({ one, onBack }: { one: ChannelDoc; onBack: () => void }) {
  const [text, setText] = useState<string | null>(null);
  const [wrong, setWrong] = useState('');
  const [project, path] = [one.project ?? '', one.path ?? ''];
  const picture = PICTURE.test(path);
  useEffect(() => {
    if (picture) return;
    let stale = false;
    api.readFile(project, path).then(
      (content) => !stale && setText(content),
      (err) => !stale && setWrong(message(err)),
    );
    return () => {
      stale = true;
    };
  }, [project, path]);
  return (
    <div class="context-page">
      <div class="row">
        <button class="ghost icon context-back" aria-label="Back to the documents" title="Back to the documents" onClick={onBack}>
          ‹
        </button>
        <strong class="truncate grow">{one.title ?? one.doc}</strong>
        <button class="ghost" onClick={() => openTab({ kind: 'file', project, path })}>
          Open as a tab
        </button>
      </div>
      {wrong && <p class="error-text">{wrong}</p>}
      {picture && <img class="channel-doc-picture" src={shown(`/api/projects/${encodeURIComponent(project)}/raw?path=${encodeURIComponent(path)}`)} alt={one.title ?? path} />}
      {!picture && text === null && !wrong && <p class="faint">Reading it</p>}
      {text !== null && (/\.(md|markdown)$/i.test(path) ? <PagePreview source={text} name={path} /> : <pre class="channel-doc-text">{text}</pre>)}
    </div>
  );
}

/** What may be added, of the channel's workspace's projects: their libraries' documents and their files. */
function Adding({ channel, kept, onAdd, onDone }: { channel: Channel; kept: string[]; onAdd: (doc: string) => void; onDone: () => void }) {
  const [typed, setTyped] = useState('');
  const field = useFocus<HTMLInputElement>();
  const [trees, setTrees] = useState<Record<string, Entry[]>>({});
  const space = spaceOfChannel(channel, workspaces.value, projects.value);
  const ofSpace = useMemo(
    () => projects.value.filter((project) => !space || holdsProject({ kind: 'space', id: space.id }, project.id, workspaces.value) || channel.project === project.id),
    [space, channel.project],
  );
  useEffect(() => {
    for (const project of ofSpace) {
      api.tree(project.id).then(
        (entries) => setTrees((now) => ({ ...now, [project.id]: entries })),
        () => setTrees((now) => ({ ...now, [project.id]: [] })),
      );
    }
  }, [ofSpace.map((project) => project.id).join()]);
  const shelves = Object.fromEntries(ofSpace.map((project) => [project.id, collections.value[project.id] ?? []]));
  const shown = offered(ofSpace, trees, shelves, kept, typed);
  const reading = ofSpace.some((project) => !(project.id in trees));
  return (
    <div class="channel-docs-adding" role="group" aria-label="Add a document">
      <div class="row">
        <input
          class="grow"
          aria-label="Find a document to add"
          placeholder="Find a document or a file"
          value={typed}
          onInput={(event) => setTyped(event.currentTarget.value)}
          onKeyDown={(event) => event.key === 'Escape' && (event.stopPropagation(), onDone())}
          ref={field}
        />
        <button class="ghost" onClick={onDone}>
          Done
        </button>
      </div>
      {reading && <p class="faint">Reading the projects' files</p>}
      {!reading && shown.length === 0 && <p class="faint">{typed ? 'Nothing found says that.' : 'Nothing more to add from the projects of this workspace.'}</p>}
      {shown.map((one) => (
        <div key={one.project} class="channel-docs-of" data-project={one.project}>
          <h3>{one.name}</h3>
          {(
            [
              ['Library', one.documents],
              ['Files', one.files],
            ] as const
          ).map(([heading, offers]) =>
            offers.length === 0 ? null : (
              <div key={heading}>
                <h4 class="faint">{heading}</h4>
                {offers.map((offer) => (
                  <button key={offer.doc} class="context-row" data-offer={offer.doc} title={`Add ${offer.where}`} onClick={() => onAdd(offer.doc)}>
                    <span class="channel-doc-words">
                      <span class="truncate">{offer.title}</span>
                      <span class="faint truncate">{offer.where}</span>
                    </span>
                  </button>
                ))}
              </div>
            ),
          )}
        </div>
      ))}
    </div>
  );
}

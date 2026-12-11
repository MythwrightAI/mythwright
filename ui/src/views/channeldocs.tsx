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
// Whoever may write in the channel adds one from a menu under Add a
// document (`docadd.tsx`, card 835: what they opened lately, what the
// search finds, or a new document), and takes one away from its line. It is
// read once and again as the daemon says the list changed. A file of a
// project pressed where it is attached to a message is opened here
// (`docshown.ts`), and added to the list where whoever pressed may write
// in the channel; where they may not, it is read here and not added.

import { useEffect, useRef, useState } from 'preact/hooks';
import { api, shown } from '../api.ts';
import type { Attachment, Channel, Message } from '../api.ts';
import { addDoc, lineOf, mayChange, readDocs, removeDoc } from '../channeldocs.ts';
import { docAsked } from '../docshown.ts';
import type { ChannelDoc } from '../channeldocs.ts';
import { workspaces } from '../spaces.ts';
import { me, openTab, projects } from '../store.ts';
import { Modal, Twist, useEvents } from '../ui.tsx';
import { holdsProject, spaceOfChannel } from '../workspaces.ts';
import type { ComponentChildren } from 'preact';
import { signal } from '@preact/signals';
import { DOC_GROUPS, foldsOf } from '../context.ts';
import type { DocGroup } from '../context.ts';
import { fileSize } from '../util.ts';
import { AttachedList, AttachedPage, attachedOf } from './channelattached.tsx';
import { AddDoc } from './docadd.tsx';
import { PagePreview } from './file.tsx';
import { CodeEditor, languageOf } from '../editor/editor.tsx';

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
  // The projects of the channel's workspace, and its own: where a new document may be made where the channel has no project.
  const space = spaceOfChannel(channel, workspaces.value, projects.value);
  const ofSpace = projects.value.filter((project) => !space || holdsProject({ kind: 'space', id: space.id }, project.id, workspaces.value) || channel.project === project.id).map((project) => project.id);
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
        acts={changes && <AddDoc channel={channel} projects={ofSpace} kept={(docs ?? []).map((one) => one.doc)} onAdd={(doc) => answered(addDoc(channel.id, doc))} />}
      >
      <p class="faint docs-group-says">Kept to hand for everybody in this channel, and told to its agents.</p>
      {wrong && <p class="error-text">{wrong}</p>}
      {docs === null && !wrong && <p class="faint">Reading the documents</p>}
      {docs?.length === 0 && <p class="faint">This channel keeps no documents to hand yet.{changes ? ' Add one from a library or a project\'s files.' : ''}</p>}
      {docs?.map((one) => {
        const { said, where } = lineOf(one);
        return (
          <div key={one.doc} class={`channel-doc ${one.state}`} data-doc={one.doc}>
            {one.state === 'there' ? (
              // A table is opened as its own tab (card 1105); a document or a file is read here.
              <button class="context-row grow" title={one.kind === 'table' ? `Open ${said}` : `Read ${said} here`} onClick={() => (one.kind === 'table' ? openTab({ kind: 'table', project: one.project ?? '', name: one.path ?? '' }) : setOpen(one))}>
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

/**
 * A document read in place: as its page where it is Markdown, else as it is written, drawn by the editor the file's
 * own tab draws it with (card 1066): coloured by its language where the editor knows it and plain where it does not,
 * read only, with line numbers, and a long file drawn a window at a time. The page's keys stay the page's.
 */
function Opened({ one, onBack }: { one: ChannelDoc; onBack: () => void }) {
  const [text, setText] = useState<string | null>(null);
  const [wrong, setWrong] = useState('');
  const [project, path] = [one.project ?? '', one.path ?? ''];
  const picture = PICTURE.test(path);
  const page = /\.(md|markdown)$/i.test(path);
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
    <div class={picture || page ? 'context-page' : 'context-page reads-code'}>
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
      {text !== null &&
        (page ? (
          <PagePreview source={text} name={path} />
        ) : (
          <div class="channel-doc-code" data-language={languageOf(path)}>
            <CodeEditor value={text} language={languageOf(path)} readOnly aside kept={`docs:${project}/${path}`} />
          </div>
        ))}
    </div>
  );
}

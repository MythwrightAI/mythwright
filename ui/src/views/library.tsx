// A project's library: its documents, set out by the folder each is in.
//
// A document is a file, and is written in where files are: choosing one
// opens it there, as blocks or as the page it would be. What this page
// adds is the library itself: what there is, a new document, the library
// read as pages, and which documents something was said on: a mark with
// how many, which opens the document with its comments showing over its
// text. What was said is read there, on the document's own page. Beside
// the documents are the library's other files (pictures and anything
// brought into a document or dropped on a folder, `brought.ts`): a folder
// can be looked at alone, as its files or as a gallery of its pictures
// (and its 3D models),
// and files dropped on a folder go in it.

import { Fragment } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { coalesce } from '../events.ts';
import { galleryIn, isGalleryFile, shownOf } from '../brought.ts';
import type { Shown } from '../brought.ts';
import { CHANGES, changes, fileOf, folderOf, isLibrary, pathOf, placeFor, placeOf, shelves, titleOf } from '../library.ts';
import type { Kept, Shelf } from '../library.ts';
import { agents, attempt, collections, drawer, openTab, projectName, trees } from '../store.ts';
import type { Field as Column, Row } from '../table.ts';
import { columns as columnsOf, titled } from '../table.ts';
import { Empty, Field, Modal, Pills, useEvents, useFocus } from '../ui.tsx';
import { ago, classes, fileSize } from '../util.ts';
import { dropped, useDropping } from './bringing.tsx';
import { Gallery } from './gallery.tsx';
import { FieldIcon } from './pageicon.tsx';
import { kindSign } from './signs.tsx';
import type { Drawn } from '../linemarks.ts';
import { CommentMark, useCommented } from './comments.tsx';
import { Laid, ViewsHead, useViews } from './laid.tsx';
import { TableWith, useTableTools, ViewsTools } from './tabletools.tsx';
import { Bands } from './ordered.tsx';
import { libraryShare } from './shared.tsx';
import { TableActs } from './tablehead.tsx';
import { Titled } from './pagehead.tsx';
import { Turn } from './table.tsx';
import { opensInto, Within } from './within.tsx';
import { useNamed } from './others.ts';
import { useKept } from './returned.tsx';
import { headWord, ThingWas } from './thingwas.tsx';
import { openDocument, peekOf, usePeekKeys } from './docpeek.tsx';

/** How a folder of a library is looked at alone: its documents and files, or its pictures. */
type Look = 'files' | 'gallery';

/** What a file of a library is marked with, by how it is shown. */
const KIND_MARK: Record<Shown, Drawn> = { picture: 'picture', video: 'run', sound: 'sound', pdf: 'page', model: 'package', text: 'page', file: 'sheet' };

export function LibraryView({ project, name }: { project: string; name: string }) {
  const library = (collections.value[project] ?? []).find((one) => one.name === name && isLibrary(one));
  // `null` while they are first being read.
  // What was read is shown at once when its tab shows again, and read again behind.
  const [rows, setRows] = useKept<Row[] | null>(`rows:${project}/${name}`, null);
  const [adding, setAdding] = useState(false);
  const reload = useMemo(() => coalesce(() => void api.records(project, name).then(setRows, () => setRows([])), 120), [project, name]);
  useEffect(reload, [reload]);
  // Read once, and again when something says it may have changed: a
  // document written here, or a file put in its folder by anything.
  useEvents(CHANGES, (event) => library && changes(event, project, library) && reload(), [project, name, library?.at]);

  // How many things were said on each document: read once for the library, and again as something is said.
  const said = useCommented(project, name);
  // The documents that are opened into what names them, where anything does.
  const [opened, setOpened] = useKept<string[]>('library.opened', []);
  // The folder looked at alone (`''` the library's own), and how; every folder where none is.
  const [at, setAt] = useKept<string | null>('library.at', null);
  const [looked, setLook] = useKept<Look>('library.look', 'files');
  // Files dropped on a folder go in it; on the page elsewhere, in the folder looked at.
  const dropping = useDropping((folder, files) => library && void dropped(project, placeOf(library, folder), files));
  const deeper = opensInto(project, name);
  // What its documents name, where a field names records of another table.
  const others = useNamed(project, library?.fields ?? [], name);
  // Its own look is the list, by folder; whoever reads it saves other views
  // of the same documents beside that: a table, a gallery, a calendar.
  const views = useViews(project, library, name, 'list');
  // How it is laid out, filtered and sorted, in a panel beside it that its tab keeps.
  const tools = useTableTools();
  // The document peeked at in the drawer, where it is one of this library's: marked among the rows, and the arrows go
  // from it to the next (`docpeek.tsx`).
  const body = useRef<HTMLDivElement>(null);
  const peekedNow = peekOf(drawer.value);
  const peeked = peekedNow && peekedNow.project === project && peekedNow.library === name ? peekedNow.record : null;
  usePeekKeys(project, library, rows, () => body.current);
  if (!library) {
    return (
      <Empty title="There is no library here">
        A project has one once a blueprint makes it one: <code>std/docs</code> does, of the Markdown files in a folder of the project.
      </Empty>
    );
  }
  const folder = folderOf(library);
  // Peeked at in the drawer beside the library, or in a tab of its own where that is asked (`docpeek.tsx`, card 872).
  const open = (row: Row, apart = false) => openDocument(project, library, row, apart);
  // The same, with what was said on it asked for: all of it shown, and the cursor where a comment is added.
  const comment = (row: Row) => openTab({ kind: 'file', project, path: fileOf(library, row) }, { comments: true });
  // A document named in a table of them is a file where its title says, as one made with the button is.
  const write = async (title: string | null) => {
    const place = title ? placeFor(title, '') : null;
    if (!title || !place) return;
    const fields = library.fields.some((field) => field.name === 'path') ? { title: title.trim(), path: place } : { title: title.trim() };
    const made = await attempt(() => api.addRecord(project, library.name, fields));
    if (made) openTab({ kind: 'file', project, path: fileOf(library, made) });
  };
  const tree = trees.value[project] ?? [];
  // Looking at one folder: its documents and files, or its pictures as a gallery.
  const within = (all: Shelf[]) => (at === null ? all : all.filter((shelf) => at === '' || shelf.folder === at || shelf.folder.startsWith(`${at}/`)));
  // Gathered by a field (tags), each thing it names is a band of the documents that name it, by folder within it;
  // held to some, only the documents that hold one are listed, and none of the other files.
  const gathered = library.fields.find((field) => field.name === views.group);
  const held = views.filter.length > 0;
  const look = (folder: string, how: Look) => {
    setAt(folder);
    setLook(how);
  };
  const shelfOf = (shelf: Shelf) => {
    const pictures = shelf.files.filter((one) => isGalleryFile(one.path)).length;
    return (
      <section key={shelf.folder} class={classes('library-shelf', dropping.over === shelf.folder && 'dropping')} aria-label={shelf.folder || titled(name)} {...dropping.on(shelf.folder)}>
        {shelf.folder && (
          <h2>
            <button type="button" class="ghost link library-folder" title={`Look in ${shelf.folder}/ alone`} onClick={() => look(shelf.folder, 'files')}>
              {shelf.folder}/
            </button>
          </h2>
        )}
        <div class="rows-list">
          {shelf.rows.map((row) => (
            <Fragment key={row.id}>
              <div class={classes('library-line', peeked === row.id && 'peeked')} data-row={row.id}>
                {deeper && (
                  <Turn
                    open={opened.includes(row.id)}
                    called={titleOf(row)}
                    onTurn={() => setOpened(opened.includes(row.id) ? opened.filter((one) => one !== row.id) : [...opened, row.id])}
                  />
                )}
                <button
                  class="rows-line"
                  title={`Open ${fileOf(library, row)}`}
                  onClick={(event) => open(row, event.ctrlKey || event.metaKey)}
                  onAuxClick={(event) => event.button === 1 && open(row, true)}
                >
                  {/* A document is a page (card 734): its icon, where it was given one, stands before its title here too. */}
                  {typeof row.data.icon === 'string' && row.data.icon !== '' && (
                    <span class="glyph library-icon">
                      <FieldIcon said={row.data.icon} size={14} />
                    </span>
                  )}
                  <span class="truncate">{titleOf(row)}</span>
                  <span class="id faint truncate">{pathOf(row).split('/').pop()}</span>
                  <span class="grow" />
                  {row.updated > 0 && <span class="faint">{ago(row.updated)}</span>}
                </button>
                <CommentMark count={said[row.id] ?? 0} title={titleOf(row)} onOpen={() => comment(row)} />
              </div>
              {deeper && opened.includes(row.id) && (
                <div class="rows-within">
                  <Within project={project} name={name} id={row.id} />
                </div>
              )}
            </Fragment>
          ))}
          {shelf.files.map((file) => (
            <div key={file.path} class="library-line">
              <button class="rows-line library-file" title={`Open ${file.path}`} onClick={() => openTab({ kind: 'file', project, path: file.path })}>
                <span class="library-file-kind" aria-hidden="true">
                  {kindSign(KIND_MARK[shownOf(file.path) ?? 'file'], 13)}
                </span>
                <span class="truncate">{file.path.split('/').pop()}</span>
                <span class="grow" />
                <span class="faint">{fileSize(file.size)}</span>
              </button>
            </div>
          ))}
        </div>
        {pictures > 0 && (
          <button type="button" class="ghost library-gallery" title={`The pictures of ${shelf.folder ? `${shelf.folder}/` : 'the library'} as a gallery`} onClick={() => look(shelf.folder, 'gallery')}>
            Gallery ({pictures})
          </button>
        )}
      </section>
    );
  };
  const byFolder = (shown: Row[]) => (
    <div class={classes('rows-page', 'library-folders', dropping.over === (at ?? '') && 'dropping')} {...dropping.on(at ?? '')}>
      {at !== null && (
        <div class="library-at">
          <button type="button" class="ghost" onClick={() => setAt(null)}>
            ← Every folder
          </button>
          <strong class="truncate">{at ? `${at}/` : folder ? `${folder}/` : 'The project'}</strong>
          <Pills
            value={looked}
            options={[
              ['files', 'Files'],
              ['gallery', 'Gallery'],
            ]}
            onChange={setLook}
          />
        </div>
      )}
      {at !== null && looked === 'gallery' ? (
        <Gallery project={project} pictures={galleryIn(tree, placeOf(library, at)).map((one) => one.path)} label={`The pictures of ${at ? `${at}/` : 'the library'}`} />
      ) : (
        <>
          {rows?.length === 0 && shelves([], tree, library).length === 0 && (
            <Empty title="No documents yet">
              Write the first one here, or put a Markdown file in {folder ? <code>{folder}/</code> : 'the project'}: it is in the library as soon as it is there.
            </Empty>
          )}
          {gathered ? (
            <Bands rows={shown} by={gathered} named={{ ...others, [name]: { fields: library.fields, rows: rows ?? [] } }} at={views.at} each={(only) => within(shelves(only ?? shown, held ? [] : tree, library)).map(shelfOf)} />
          ) : (
            within(shelves(shown, held ? [] : tree, library)).map(shelfOf)
          )}
          <p class="faint library-drop-said">Drop pictures or files on a folder to put them in it, or paste them into a document.</p>
        </>
      )}
    </div>
  );
  // The Tools panel takes room beside the whole page, its head too, from the top of the page's area (`tabletools.tsx`).
  return (
    <TableWith
      tools={tools}
      panel={() => (
        <ViewsTools
          own={['list']}
          tools={tools}
          views={views}
          rows={rows}
          what="document"
          details={{ tab: { kind: 'library', project, name }, table: library, rows, what: 'document' }}
        />
      )}
    >
    <div class="split">
      <div class="view-head">
        <Titled>
          <h1>
            {projectName(project)} {headWord(project, `library:${name}`, name)}
          </h1>
          <ThingWas project={project} thing={`library:${name}`} />
          {rows && (
            <span class="faint">
              {rows.length} {rows.length === 1 ? 'document' : 'documents'}
            </span>
          )}
          <span class="faint truncate" title="The Markdown files of this folder of the project, as they are">
            in {folder ? `${folder}/` : 'the project itself'}
          </span>
        </Titled>
        <span class="grow" />
        {/* The library as pages, and written out as pages, is what it is shared by. */}
        <TableActs tab={{ kind: 'library', project, name }} table={library} rows={rows} share={() => libraryShare(project, library)} tool={tools.tool} />
        <ViewsHead views={views} rows={rows} what="document" onPanel={() => tools.show('layout', true)} onTool={(at) => tools.show(at, true)} onNew={() => setAdding(true)} />
      </div>
      <div class="table-body" ref={body}>
      {rows === null ? (
        <div class="rows-page">
          <p class="faint">Reading</p>
        </div>
      ) : (
        <Laid
          views={views}
          own={{ list: byFolder }}
          fields={columnsOf(library.fields, library.order_chosen).filter((field) => field.name !== 'body')}
          rows={rows}
          onAdd={(title) => void write(title)}
          people={agents.value.map((slot) => ({ value: `agent:${slot.name}`, name: slot.name }))}
          named={{ ...others, [name]: { fields: library.fields, rows } }}
          what="document"
          onOpen={open}
          current={peeked}
          within={opensInto(project, name) ? (row) => <Within project={project} name={name} id={row.id} /> : undefined}
          onChange={async (row: Row, field: Column, value: unknown) => {
            await attempt(() => api.setRecord(row.id, { [field.name]: value }));
            reload();
          }}
        />
      )}
      </div>
      {adding && <NewDocument project={project} library={library} canPlace={library.fields.some((field) => field.name === 'path')} onClose={() => setAdding(false)} />}
    </div>
    </TableWith>
  );
}

function NewDocument({ project, library, canPlace, onClose }: { project: string; library: Kept; canPlace: boolean; onClose: () => void }) {
  const [title, setTitle] = useState('');
  const [folder, setFolder] = useState('');
  const [busy, setBusy] = useState(false);
  const focus = useFocus<HTMLInputElement>();
  const place = placeFor(title, canPlace ? folder : '');
  const top = folderOf(library);
  const make = async (event: Event) => {
    event.preventDefault();
    if (!place || busy) return;
    setBusy(true);
    const fields = canPlace ? { title: title.trim(), path: place } : { title: title.trim() };
    const made = await attempt(() => api.addRecord(project, library.name, fields));
    setBusy(false);
    if (made) {
      onClose();
      openTab({ kind: 'file', project, path: fileOf(library, made) });
    }
  };
  return (
    <Modal onClose={onClose}>
      <form class="stack" onSubmit={make}>
        <h2>A new document</h2>
        <Field label="Title">
          <input ref={focus} value={title} aria-label="Title" onInput={(event) => setTitle(event.currentTarget.value)} />
        </Field>
        {canPlace && (
          <Field label="Folder, if it goes in one">
            <input value={folder} aria-label="Folder" placeholder="guides" onInput={(event) => setFolder(event.currentTarget.value)} />
          </Field>
        )}
        <p class="faint">{place ? `It is the file ${top ? `${top}/` : ''}${place}.md, and opens to be written in.` : 'Its file is named by its title.'}</p>
        <div class="row">
          <span class="grow" />
          <button type="button" onClick={onClose}>
            Cancel
          </button>
          <button class="primary" disabled={!place || busy}>
            {busy ? 'Making it' : 'Make it'}
          </button>
        </div>
      </form>
    </Modal>
  );
}

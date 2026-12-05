// A Markdown file of a project that is no library's document, as a page of
// its own with the interface a page has (`pagetop.tsx`). A library's
// document is a page, drawn as every page is (`topicpage.tsx`, card 735):
// what it has of a file beside that is `pagefile.tsx`, whose pieces this
// uses too.
//
// - Its top row: where it is at the left (its project, each folder, and its
//   name, the page's heading), and how saving stands beside that; at the
//   right Pictures where it uses any and Source, then Aa, its address, its
//   pin and the gear.
// - The gear opens the drawer with its Details (`doctools.tsx`): what it is
//   and what can be done with it. Nobody says anything on a file of no
//   library, which keeps no history of its own.
// - It is written in place, always, in the block editor (`Writer`), with no
//   mode to choose and nothing to press to keep it: what is typed is saved
//   a second after typing stops, at once on Ctrl or Cmd and S, and as the
//   page is left (`useSavingItself`). The file is saved as any file of a
//   project is (`api.writeFile`): what another program wrote meanwhile is
//   said, not put together.
// - Its source, the Markdown as the file says it, is an explicit choice: the
//   quiet Source at its top row, pressed again to go back. Seen as the page
//   it would be published as is a line of Details (Preview as published),
//   and Preview at the top row while it is so.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { picturesUsed } from '../brought.ts';
import { CodeEditor, languageOf } from '../editor/editor.tsx';
import { drawer, hints, takeHint } from '../store.ts';
import { goneBy } from '../drawerkept.ts';
import { api } from '../api.ts';
import { cannotKeep } from '../write/blocks.ts';
import { Writer } from '../write/writer.tsx';
import { Empty } from '../ui.tsx';
import { Appearance } from './appearance.tsx';
import { besideDocument, sourceTaking } from './bringing.tsx';
import { GalleryDialog } from './gallery.tsx';
import { KeptFile } from './shownfile.tsx';
import { DocDrawer, forgetDoc, sayDoc } from './doctools.tsx';
import { useFileDoings } from './filehead.tsx';
import { useFileText } from './filetext.tsx';
import { LinkButton, PinButton } from './pagehead.tsx';
import { DrawerGear, openPageDrawer, pageOfDrawer, PageTop, useDrawerGoesWith } from './pagetop.tsx';
import { followed, useSavingItself } from './pagefile.tsx';
import type { Shown } from './pagefile.tsx';
import { useKept } from './returned.tsx';
import { SavedMark } from './topicheld.tsx';
import { Crumbs, PagePreview } from './file.tsx';

export function DocPage({ project, path }: { project: string; path: string }) {
  // Whether a save failed: only then is what is not saved said to the rest of the page (the tab's mark, what is asked before it is left).
  const failed = useRef(false);
  const file = useFileText(project, path, (unsaved) => unsaved && failed.current);
  const saving = useSavingItself(file.save, file.kept, () => void api.writeFileLeaving(project, path, file.text));
  failed.current = saving.state === 'failed';
  const { text, tab } = file;
  const [line, setLine] = useState<number | undefined>(undefined);
  // How it is shown, kept by the tab: it opens written in place.
  const [chosen, setChosen] = useKept<Shown>('doc.shown', 'write');
  const open = pageOfDrawer(drawer.value) === tab;
  useDrawerGoesWith(tab);
  const openDetails = () => {
    if (open) return;
    openPageDrawer(tab, { title: path.split('/').pop() ?? path, body: () => <DocDrawer key={tab} of={tab} />, gone: goneBy(() => api.fileThere(project, path)) });
  };
  // A line asked for (a search hit in its text): its source shows it there.
  useEffect(() => {
    const hint = hints.peek()[tab];
    setLine(hint?.line);
    if (hint) takeHint(tab);
  }, [tab]);

  const unkept = cannotKeep(text);
  const shown: Shown = chosen === 'write' && unkept ? 'source' : chosen;
  // What is pasted or dropped in it is kept beside it, and written where the caret is (`brought.ts`).
  const pictures = useMemo(() => besideDocument(project, path), [project, path]);
  const taking = useMemo(() => sourceTaking(project, path), [project, path]);
  // The pictures it uses, which open as a gallery of their own.
  const used = picturesUsed(text, path);
  const [gallery, setGallery] = useState(false);
  const doings = useFileDoings(project, path, null, saving.now);
  const lines = text === '' ? 0 : text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
  const typed = (next: string) => {
    file.typed(next);
    saving.typed();
  };
  // What it has said to its drawer, let go of as it goes (it holds what the page draws).
  useEffect(() => () => forgetDoc(tab), [tab]);
  // What it has said to its drawer, as it is drawn.
  useEffect(() => {
    sayDoc(tab, {
      project,
      path,
      of: null,
      textLines: lines,
      previewing: shown === 'page',
      onPreview: () => setChosen(shown === 'page' ? 'write' : 'page'),
      duplicate: doings.may ? () => void doings.duplicate() : undefined,
      saveCopy: () => void saving.now().then(doings.save),
      remove: doings.may ? doings.ask : undefined,
    });
  });

  // What turned out not to be text, or too large to read as text, is a file to keep a copy of.
  const { missing } = file;
  if (missing.endsWith('is not text') || missing.includes('too large to open here')) {
    const why = missing.endsWith('is not text') ? 'This file is not text, so there is nothing to read here: download it to open it.' : 'This file is too large to read here: download it to open it.';
    return <KeptFile project={project} path={path} head={<div class="view-head"><Crumbs project={project} path={path} /></div>} why={why} />;
  }
  if (missing) return <Empty title="This file cannot be opened">{missing}</Empty>;
  if (file.saved === null) return <div class="empty">Opening {path}</div>;

  return (
    <div class="split doc-page">
      <PageTop
        class="doc-top"
        where={
          <div class="doc-where">
            <Crumbs project={project} path={path} />
            <SavedMark said={saving.said} />
          </div>
        }
      >
        {used.length > 0 && (
          <button type="button" class="ghost doc-pictures" title="The pictures it uses, large, each opened as itself" onClick={() => setGallery(true)}>
            Pictures ({used.length})
          </button>
        )}
        {shown === 'page' && (
          <button type="button" class="ghost doc-preview" aria-pressed="true" title="Seen as the page it would be published as: press to write in it again" onClick={() => setChosen('write')}>
            Preview
          </button>
        )}
        <button
          type="button"
          class="ghost doc-source"
          aria-pressed={shown === 'source'}
          disabled={Boolean(unkept) && shown === 'source'}
          title={shown === 'source' ? 'Write in it as a page again' : 'Its Markdown, as the file says it'}
          onClick={() => setChosen(shown === 'source' ? 'write' : 'source')}
        >
          Source
        </button>
        <Appearance />
        <LinkButton tab={{ kind: 'file', project, path }} />
        <PinButton tab={{ kind: 'file', project, path }} />
        <DrawerGear open={open} label="Details" onPress={() => (open ? (drawer.value = null) : openDetails())} />
      </PageTop>
      <div class="doc-with">
        <div class="doc-body reading-column" onClickCapture={(event) => followed(event, project, path)}>
          {unkept && (
            <p class="doc-note muted">
              This document has {unkept}, which writing in blocks cannot keep as it is yet, so it is shown as its source.
            </p>
          )}
          {shown === 'write' ? (
            <Writer
              key={`${project}:${path}:${file.loaded}`}
              markdown={text}
              onChange={typed}
              onSave={() => void saving.now()}
              picturing={pictures}
              pages={{ project, document: path, where: tab }}
              running={tab}
            />
          ) : shown === 'page' ? (
            <PagePreview source={text} name={path.split('/').pop() ?? path} files={{ project, document: path }} />
          ) : (
            <CodeEditor value={text} language={languageOf(path)} line={line} onChange={typed} onSave={() => void saving.now()} taking={taking} />
          )}
        </div>
        {gallery && used.length > 0 && <GalleryDialog project={project} pictures={used} title={`The pictures of ${path.split('/').pop() ?? path}`} onClose={() => setGallery(false)} />}
      </div>
      {doings.asked}
    </div>
  );
}

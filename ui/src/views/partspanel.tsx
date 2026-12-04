// Settings → the factory's own workspace: offered to a factory from before
// (Set up, or No thanks, which is kept), saying which projects it makes and
// letting a project of the factory's be its internal one in place of a new
// one, the first already of that kind chosen at first (card 633); and once given, where its parts
// are, how many the factory made its own, and each whose new version waits
// on a word, with what its card says (the new version's change against
// yours, and the two put together) and what becomes of it. What a part is
// and what each answer does is the daemon's (`shaped`); what is here is
// `parts.ts` read and followed.

import { useEffect, useState } from 'preact/hooks';
import { HOWS, changedOf, changesParts, internalFirst, makesSaid, meetsSaid, parts, waitingOf } from '../parts.ts';
import type { Part, Parts } from '../parts.ts';
import { attempt, me, meta, openTab, projects, toast } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** One part whose new version waits: its path, whether the merge is clean, what its card says when opened, and the four answers. */
function Waiting({ part, project, done }: { part: Part; project: string | null; done: () => void }) {
  const [says, setSays] = useState<string | null>(null);
  const [open, setOpen] = useState(false);
  const show = async () => {
    setOpen(!open);
    if (says === null) setSays((await parts.show(part.path)).says ?? '');
  };
  const settle = (how: (typeof HOWS)[number][0]) =>
    void attempt(async () => {
      const said = await parts.settle(part.path, how);
      toast(said.said || `${part.path}: done`);
      done();
    });
  return (
    <li class="part-waiting" data-path={part.path}>
      <div class="row" style="gap:8px;flex-wrap:wrap">
        <button type="button" class="ghost part-path" aria-expanded={open} onClick={() => void show()}>
          <code>{part.path}</code>
        </button>
        <span class="faint">{meetsSaid(part)}</span>
        {part.card && project && (
          <button type="button" class="ghost link" onClick={() => openTab({ kind: 'board', project }, { item: part.card! })}>
            Its card
          </button>
        )}
      </div>
      {open && <pre class="part-says">{says ?? 'Reading it'}</pre>}
      <div class="row part-hows" style="gap:6px;flex-wrap:wrap">
        {HOWS.map(([how, called, does]) => (
          <button key={how} type="button" title={does} onClick={() => settle(how)}>
            {called}
          </button>
        ))}
      </div>
    </li>
  );
}

export function PartsPanel() {
  const who = me.value!;
  const admin = who.principal.scopes.includes('*') || who.principal.scopes.includes('admin');
  const [all, setAll] = useState<Parts | null>(null);
  // Which project is to be the internal one: a project's id, or nothing to make one. Null until the offer is read.
  const [internal, setInternal] = useState<string | null>(null);
  const read = () => void parts.list().then(setAll, () => setAll(null));
  useEffect(read, []);
  useEvents('*', (event) => {
    if (changesParts(event.topic)) read();
  }, [], read);
  if (!admin || !all || !all.gives || all.workspace === 'none') return null;
  const product = meta.value?.name ?? '';
  const chosen = internal ?? internalFirst(all.makes);
  const answer = (yes: boolean) =>
    void attempt(async () => {
      await parts.answer(yes, yes ? chosen : undefined);
      read();
    });
  const called = (id: string) => projects.value.find((one) => one.id === id)?.name ?? id;
  // Any project may be taken but the application project, those of the internal one's kind first.
  const like = all.makes?.internal_like ?? [];
  const takes = projects.value.filter((one) => one.id !== all.application).sort((a, b) => Number(like.includes(b.id)) - Number(like.includes(a.id)));
  const waiting = waitingOf(all);
  return (
    <div class="panel parts-panel">
      <div class="panel-head">
        <h2 class="grow">The {product} workspace</h2>
        <span class="faint">the parts this factory runs, as files you can change</span>
      </div>
      <div class="stack" style="gap:10px;padding:12px 16px">
        {all.workspace === 'offered' || all.workspace === 'declined' ? (
          <>
            <p class="parts-offer">
              {all.workspace === 'offered' ? `Set up the ${product} workspace?` : `The ${product} workspace was turned down.`} It holds the parts this factory runs (its blueprints, the words
              its agents are told, its packages, its themes and its settings) as files you can change, yourself or with an agent, kept across upgrades, and a resource group for your own notes.
            </p>
            {all.makes && (
              <>
                <label class="row parts-internal" style="gap:8px;flex-wrap:wrap">
                  <span>Internal resource group</span>
                  <select value={chosen} onChange={(event) => setInternal((event.target as HTMLSelectElement).value)}>
                    <option value="">{all.makes.internal ? `A new resource group, ${all.makes.internal}` : 'A new resource group'}</option>
                    {takes.map((one) => (
                      <option key={one.id} value={one.id}>
                        {one.name}
                      </option>
                    ))}
                  </select>
                </label>
                <p class="faint parts-makes">{makesSaid(all.makes, chosen, called)}</p>
              </>
            )}
            <div class="row" style="gap:8px">
              <button type="button" class="primary" onClick={() => answer(true)}>
                Set up
              </button>
              {all.workspace === 'offered' && (
                <button type="button" onClick={() => answer(false)}>
                  No thanks
                </button>
              )}
            </div>
          </>
        ) : (
          <>
            <p class="parts-given">
              {all.application ? (
                <button type="button" class="ghost link" onClick={() => openTab({ kind: 'project', id: all.application! })}>
                  {all.application}
                </button>
              ) : (
                'Its application resource group'
              )}{' '}
              holds the {all.parts.length} parts this factory runs; {changedOf(all) === 0 ? 'none is changed yet' : changedOf(all) === 1 ? "1 is this factory's own" : `${changedOf(all)} are this factory's own`}. A file you change there is used from
              then on, and an upgrade never replaces one you changed without your word.
            </p>
            {waiting.length > 0 && (
              <>
                <h3 class="parts-heading">New versions waiting on your word</h3>
                <ul class="parts-waiting">
                  {waiting.map((part) => (
                    <Waiting key={part.path} part={part} project={all.application} done={read} />
                  ))}
                </ul>
              </>
            )}
          </>
        )}
      </div>
    </div>
  );
}

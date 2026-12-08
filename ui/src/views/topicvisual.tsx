// A page's visuals (`visuals.ts`), as its page asks for them and its
// drawer shows them. Visualise on the bar over words of an article asks one
// of the page's project's agents (its tutor, unless another is named) for a
// moving picture of them; a heading's or a diagram's menu asks for a
// simulation that puts its section's ideas to work, and shows one already
// made (See it in action). Each opens the drawer at Visual: while it is
// made, what is being made and by whom; then the visual playing, a motion
// graphic the drawer plays, pauses and scrubs through (it says where it is
// as it plays), a strip of what it is of, who made it, when and what it
// cost, and Ask for changes, Make again, Put in page (a line under the
// passage that draws it running), Full screen and Remove. Words chosen
// again, or a section shown again, open what was made for them.
//
// A visual is a project's page (`livepage.ts`): its file served through a
// way in that is its reader's, in a frame that is a place of its own. A page
// of no project has no folder, and keeps its visuals as attachments of the
// page, made by agents of the factory: each played in the box any attached
// page is shown in (`ViewFrame`), by the same protocol.

import { signal } from '@preact/signals';
import { createContext } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { Anchor } from '../anchors.ts';
import { namesOf } from '../envsheld.ts';
import { agents, attempt, openTab } from '../store.ts';
import type { TopicWhole } from '../topicpage.ts';
import { topicsApi } from '../topicsread.ts';
import { when } from '../util.ts';
import { lineIn, lineOf, makerOf, ofSection, ofWords, pagesOfSection, standing, underOf } from '../visuals.ts';
import { fullSim, heardAt, OPEN_VISUAL, simHeard, takeStageWanted, tellSim } from '../simframes.ts';
import { stateSaid } from '../simproto.ts';
import type { Visual } from '../visuals.ts';
import type { Part } from '../write/handle.ts';
import { LiveFrame, useDrawn } from './livepage.tsx';
import { useKept } from './returned.tsx';
import { AsWritten, Making } from './visualmaking.tsx';
import { ViewFrame } from './viewframe.tsx';

/** What a page holds of its visuals, handed to its article's editor and its drawer. */
export interface Visuals {
  all: Visual[];
  /** The one the drawer shows, by its id. */
  shown: string | null;
  show(id: string): void;
  mayChange: boolean;
  /** Visualise, on words chosen: what was made for them, or a new one asked for. */
  visualise(anchor: Anchor, words: string): void;
  /** The heading's or diagram's menu (`handle.ts`). */
  part: { knows(part: Part): boolean; see(part: Part): void; simulate(part: Part): void };
  /** Made again, with the changes `asked`, by `agent` where one is chosen (its tutor else). */
  again(id: string, asked: string, agent?: string): Promise<void>;
  remove(id: string): Promise<void>;
  putIn(visual: Visual): void;
  /** The environments of the page's project, where it has several: each visual is made under one of them. */
  environments: string[];
  /** The one chosen, where one is; and whether an asking waits for it. */
  under: string;
  waiting: boolean;
  /** Chosen: what waited is asked under it, and so is every visual of the project's from here. */
  choose(environment: string): void;
  dismiss(): void;
}

/** A page's visuals, for its article's editor: Visualise on the bar, and a heading's or diagram's menu. */
export const VisualsOf = createContext<Visuals | null>(null);

/** The heading over the passage that says `words` in a page's Markdown, and the words around it, for the agent to read it in. */
export function placeIn(body: string, words: string): { heading: string; around: string } {
  const flat = words.replace(/\s+/g, ' ').trim();
  const at = body.indexOf(flat.slice(0, 40));
  if (at < 0) return { heading: '', around: '' };
  const before = body.slice(0, at);
  const heading = [...before.matchAll(/^#{1,6}\s+(.+)$/gm)].at(-1)?.[1]?.trim() ?? '';
  return { heading, around: body.slice(Math.max(0, at - 700), Math.min(body.length, at + flat.length + 700)) };
}

const PUT_IN = 'topic-put-visual';

/** Puts a line under a passage of the page `record`'s article, as written there (`topicdoc.tsx` hears it). */
function putUnder(record: string, anchor: Anchor | null, heading: string, line: string): void {
  window.dispatchEvent(new CustomEvent(PUT_IN, { detail: { record, anchor, heading, line } }));
}

/** Told when a line is to be put under a passage, or a section's heading, of the page `record`'s article. */
export function usePutUnder(record: string, then: ((place: { anchor: Anchor | null; heading: string; line: string }) => void) | null): void {
  const latest = useRef(then);
  latest.current = then;
  useEffect(() => {
    const heard = (event: Event) => {
      const { detail } = event as CustomEvent<{ record: string; anchor: Anchor | null; heading: string; line: string }>;
      if (detail.record === record) latest.current?.(detail);
    };
    window.addEventListener(PUT_IN, heard);
    return () => window.removeEventListener(PUT_IN, heard);
  }, [record]);
}

/** The visuals asked for from this page, by their id and when they were asked for: each plays once it is made. */
const fresh = new Set<string>();

/** The environment chosen for each project with several, which its visuals are made under, as chosen on a page's drawer. */
const chosenUnder = signal<Record<string, string>>({});
/** What a page asked for while its project's environment was yet to be chosen, sent once it is. */
const waitingFor = signal<{ topic: string; body: Record<string, unknown> } | null>(null);

/** A page's visuals: `openVisual` opens its drawer at Visual. */
export function useVisuals(topic: TopicWhole | null, mayChange: boolean, openVisual: () => void): Visuals {
  const [shown, setShown] = useKept<string | null>('visual', null);
  const all = topic?.visuals ?? [];
  const show = (id: string) => {
    setShown(id);
    openVisual();
  };
  // A stop of the page opened by keys (`simframes.ts`): one of its visuals, by its id or its file, shown in the drawer.
  const latest = useRef({ all, show });
  latest.current = { all, show };
  useEffect(() => {
    const heard = (event: Event) => {
      const asked = (event as CustomEvent<{ page: string; visual: string; shown: string }>).detail;
      const found = latest.current.all.find((one) => one.status === 'made' && (one.id === asked.visual || `${one.project}:${one.file}` === asked.page));
      if (!found) return;
      asked.shown = found.id;
      latest.current.show(found.id);
    };
    window.addEventListener(OPEN_VISUAL, heard);
    return () => window.removeEventListener(OPEN_VISUAL, heard);
  }, []);
  const linked = (heading: string) => pagesOfSection(topic?.body ?? '', heading, topic?.project ?? null, window.location.origin);
  const project = topic?.project ?? '';
  const environments = namesOf(project);
  const ask = async (body: Record<string, unknown>) => {
    if (!topic) return;
    // A project with several environments makes each visual under one of them, chosen first in the drawer.
    const under = underOf(environments, chosenUnder.value[project]);
    if (under === null) {
      waitingFor.value = { topic: topic.id, body };
      openVisual();
      return;
    }
    const made = await attempt(() => topicsApi.visualise(topic.id, { ...body, ...under }));
    const id = made?.visual?.id;
    // Asked for here, it plays once it is there, however soon that is.
    if (typeof id === 'string') fresh.add(`${id}:${Number(made?.visual?.at)}`);
    if (typeof id === 'string') show(id);
  };
  return {
    all,
    shown,
    show,
    mayChange,
    visualise: (anchor, words) => {
      const made = ofWords(all, anchor);
      if (made) return show(made.id);
      void ask({ kind: 'passage', on: anchor, passage: words, ...placeIn(topic?.body ?? '', words) });
    },
    part: {
      knows: (part) => ofSection(all, part.heading) !== null || linked(part.heading).length > 0,
      // A visual made for the section, or else a page of the project it links to (a simulator beside its ideas).
      see: (part) => {
        const made = ofSection(all, part.heading);
        if (made) return show(made.id);
        const page = linked(part.heading)[0];
        if (page) openTab({ kind: 'livepage', project: page.project, path: page.path });
      },
      simulate: (part) => void ask({ kind: 'simulation', heading: part.heading, passage: part.passage }),
    },
    again: (id, asked, agent) => ask({ again: id, asked, ...(agent ? { agent } : {}) }),
    remove: async (id) => {
      if (!topic) return;
      await attempt(() => topicsApi.unvisualise(topic.id, id));
    },
    putIn: (visual) => {
      if (topic && visual.project) putUnder(topic.id, visual.on, visual.heading, lineIn(visual));
    },
    environments: environments.length > 1 ? environments : [],
    under: chosenUnder.value[project] ?? '',
    waiting: topic !== null && waitingFor.value?.topic === topic.id,
    choose: (environment) => {
      chosenUnder.value = { ...chosenUnder.value, [project]: environment };
      const held = waitingFor.value;
      waitingFor.value = null;
      if (held && topic && held.topic === topic.id) void ask(held.body);
    },
    dismiss: () => {
      waitingFor.value = null;
    },
  };
}

/** The environment a page's visuals are made under, where its project has several: asked before one waiting is sent. */
function Under({ of, project }: { of: Visuals; project: string }) {
  const [picked, setPicked] = useState(of.under || '');
  if (of.environments.length === 0) return null;
  if (!of.waiting) {
    return (
      <label class="visual-maker visual-under">
        <span class="faint">Made under</span>
        <select aria-label="Environment" value={of.under} onChange={(event) => of.choose(event.currentTarget.value)}>
          <option value="" disabled>
            Choose an environment
          </option>
          {of.environments.map((name) => (
            <option key={name} value={name}>
              {name}
            </option>
          ))}
        </select>
      </label>
    );
  }
  return (
    <form
      class="visual-ask visual-under"
      onSubmit={(event) => {
        event.preventDefault();
        if (picked) of.choose(picked);
      }}
    >
      <p>{project} runs everything under one of its environments: choose the one this is made under.</p>
      <select required aria-label="Environment" value={picked} onChange={(event) => setPicked(event.currentTarget.value)}>
        <option value="" disabled>
          Choose an environment
        </option>
        {of.environments.map((name) => (
          <option key={name} value={name}>
            {name}
          </option>
        ))}
      </select>
      <div class="visual-acts">
        <button type="submit" class="primary" disabled={!picked}>
          Make it
        </button>
        <button type="button" class="ghost" onClick={() => of.dismiss()}>
          Not now
        </button>
      </div>
    </form>
  );
}

/**
 * The visual playing: the project's page it is (`LiveFrame`, drawn again as the project's files change, so that one
 * just written is shown once it is there), and the drawer's play, pause and scrub bar, which tell it by the protocol
 * (`simproto.ts`) and follow what it says of itself. The stage takes the keyboard where it was opened by keys, and is
 * played by them there (the `visual` context, `simcommands.ts`).
 */
function Playing({ visual, atOnce }: { visual: Visual; atOnce: boolean }) {
  const stage = useRef<HTMLDivElement>(null);
  // Whether the stage is the full screen now: the button then leaves it, as it said it would enter it.
  const [full, setFull] = useState(false);
  useEffect(() => {
    const said = () => setFull(document.fullscreenElement !== null && document.fullscreenElement === stage.current);
    document.addEventListener('fullscreenchange', said);
    if (takeStageWanted(visual.id)) stage.current?.focus();
    return () => document.removeEventListener('fullscreenchange', said);
  }, []);
  const [drawn] = useDrawn(visual.project);
  void simHeard.value;
  const sim = heardAt(stage.current);
  const at = sim?.state.at ?? 0;
  // Watched as it was made, it plays once it says it is there.
  const started = useRef(false);
  useEffect(() => {
    if (!atOnce || started.current || !sim) return;
    started.current = true;
    if (!sim.state.playing) tellSim(stage.current, 'play');
  }, [atOnce, sim]);
  const playing = sim?.state.playing ?? false;
  return (
    <div class="visual-stage" ref={stage} tabIndex={0} data-keys-apart="" role="group" aria-label="The visual, played by keys">
      <div class="visual-frame">
        {visual.attached ? (
          <ViewFrame
            attachment={{ id: visual.attached, name: visual.file }}
            title={`The visual: ${lineOf(visual, 60)}`}
            tallest={Number.MAX_SAFE_INTEGER}
            fill
            whole
            played
            missing="Its page is no longer attached here: make it again, or remove it."
          />
        ) : (
          <LiveFrame project={visual.project} path={visual.file} drawn={drawn + visual.at} />
        )}
      </div>
      <div class="visual-controls">
        <button type="button" class="ghost visual-play" aria-label={playing ? 'Pause' : 'Play'} onClick={() => tellSim(stage.current, 'toggle')}>
          {playing ? '❚❚' : '▶'}
        </button>
        <input
          type="range"
          class="visual-scrub"
          aria-label="How far through"
          min={0}
          max={1000}
          value={Math.round(at * 1000)}
          disabled={sim !== null && sim.state.at === null}
          onInput={(event) => tellSim(stage.current, 'seek', Number(event.currentTarget.value) / 1000)}
        />
        {sim && <span class="sim-said faint" aria-live="polite">{stateSaid(sim.state)}</span>}
        <button type="button" class="ghost visual-full" aria-pressed={full} onClick={() => fullSim(stage.current)}>
          {full ? 'Exit full screen' : 'Full screen'}
        </button>
      </div>
    </div>
  );
}

/** A project's agents, by their names, any of which may be asked for a visual; for a page of no project, the factory's. */
const makers = (project: string) => agents.value.filter((one) => (one.project ?? '') === project).map((one) => one.name);

/** The drawer's Visual: the page's visuals, the one shown playing, its strip and what may be done with it. */
export function VisualPane({ topic, of }: { topic: TopicWhole; of: Visuals }) {
  const [asking, setAsking] = useState<string | null>(null);
  // Who makes it again: the project's tutor, or another of its agents chosen here.
  const [maker, setMaker] = useState('');
  const visual = of.all.find((one) => one.id === of.shown) ?? of.all.at(-1) ?? null;
  // A visual watched as it was made plays as soon as it is there.
  const watchedMade = useRef(new Set<string>());
  if (visual?.status === 'making') watchedMade.current.add(`${visual.id}:${visual.at}`);
  const project = topic.project ?? '';
  if (!visual || of.waiting) {
    return (
      <div class="visual-pane" role="tabpanel" id={`topic-visual-${topic.id}`}>
        {of.waiting ? <Under of={of} project={project} /> : <p class="faint">Nothing on this page has been simulated yet: choose some of its words and press Simulate.</p>}
      </div>
    );
  }
  // Why none were picked as the page was written is no visual: it is read, and taken away, and never made again.
  const remade = visual.kind !== 'pick';
  const send = async () => {
    if (asking === null) return;
    await of.again(visual.id, asking, maker);
    setAsking(null);
  };
  return (
    <div class="visual-pane" role="tabpanel" id={`topic-visual-${topic.id}`} data-visual={visual.id} data-status={visual.status}>
      {of.all.length > 1 && (
        <div class="visual-list" aria-label="This page's visuals">
          {of.all.map((one) => (
            <button key={one.id} type="button" class="ghost visual-pick" aria-current={one.id === visual.id ? 'true' : undefined} onClick={() => of.show(one.id)}>
              {lineOf(one, 28)}
            </button>
          ))}
        </div>
      )}
      {visual.status === 'made' && (visual.project || visual.attached) ? (
        <Playing key={`${visual.id}:${visual.at}:${visual.attached}`} visual={visual} atOnce={watchedMade.current.has(`${visual.id}:${visual.at}`) || fresh.has(`${visual.id}:${visual.at}`)} />
      ) : visual.status === 'making' ? (
        <Making topic={topic.id} visual={visual} mayStop={of.mayChange} />
      ) : (
        <p class="visual-standing failed" role="status">
          {/* Said as not made first: the why after it is the agent's own words, which may not say so. */}
          {visual.why ? (
            <>
              <strong class="visual-not-made">Not made:</strong> {visual.why}
            </>
          ) : (
            standing(visual)
          )}
        </p>
      )}
      <dl class="visual-strip">
        <dt>Of</dt>
        <dd class="visual-of">{lineOf(visual)}</dd>
        <dt>By</dt>
        <dd>{makerOf(visual)}</dd>
        <dt>When</dt>
        <dd>
          <time dateTime={new Date(visual.at).toISOString()}>{when(visual.at)}</time>
        </dd>
        {visual.shows && (
          <>
            <dt>Shows</dt>
            <dd class="visual-shows">{visual.shows}</dd>
          </>
        )}
        {/* What it cost is not shown here (the owner's word, 2026-12-01): it is kept with the visual, for an advanced view later. */}
      </dl>
      {of.mayChange && remade && visual.status !== 'making' && <Under of={of} project={project} />}
      {of.mayChange && remade && visual.status !== 'making' && makers(visual.project).length > 0 && (
        <label class="visual-maker">
          <span class="faint">Made again by</span>
          <select value={maker} onChange={(event) => setMaker(event.currentTarget.value)}>
            <option value="">the tutor</option>
            {makers(visual.project).map((one) => (
              <option key={one} value={one}>
                {one}
              </option>
            ))}
          </select>
        </label>
      )}
      {of.mayChange && visual.status !== 'making' && (
        <div class="visual-acts">
          {visual.status === 'made' && (
            <button type="button" class="ghost" aria-expanded={asking !== null} onClick={() => setAsking(asking === null ? '' : null)}>
              Ask for changes
            </button>
          )}
          {remade && (
            <button type="button" class="ghost" onClick={() => void of.again(visual.id, '', maker)}>
              Make again
            </button>
          )}
          {/* A line that draws it running is a link into its project's files: a page of no project has none. */}
          {visual.status === 'made' && visual.project && (
            <button type="button" class="ghost" onClick={() => of.putIn(visual)}>
              Put in page
            </button>
          )}
          <button type="button" class="ghost grave" onClick={() => void of.remove(visual.id)}>
            Remove
          </button>
        </div>
      )}
      {of.mayChange && visual.project && <AsWritten project={visual.project} />}
      {asking !== null && (
        <form
          class="visual-ask"
          onSubmit={(event) => {
            event.preventDefault();
            void send();
          }}
        >
          <textarea aria-label="What to change" placeholder="Slower, with the matrix beside each move…" rows={3} value={asking} onInput={(event) => setAsking(event.currentTarget.value)} />
          <button type="submit" class="primary" disabled={!asking.trim()}>
            Ask
          </button>
        </form>
      )}
    </div>
  );
}

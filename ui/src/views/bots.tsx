// The Members page's Bots tab, and every bot as the page knows them.
//
// First the factory's own bot: its face and name, renamed there by
// whoever manages the factory (`POST /system/speaker`, as `mw channel
// speaker <name>`), what it may ask by area (`botholds.tsx`) and what it
// did lately (`botdone.tsx`), as its page under the Tools panel's members
// has them. Then the conductors, in a panel of their own: the factory's
// (`conductor:@`, read from `GET /conductors`), and each project's, which
// is that bot as it speaks in the project's channels (`conductor:<project>`,
// `Shop conductor`), each with its channel, what it answers to, what runs
// it (the project's `std/conductor`) and how much it looks after, first as
// the daemon hands them; pressed, each opens its page (`conductor.tsx`). Then every other bot of a channel whoever reads this reads
// (`std/bot`, or a blueprint of somebody's own that joins a channel as a
// name), each with its channel and project, what it answers to, whether
// what runs it runs and its blueprint; pressed, a channel's bot opens its
// settings (the same form the channel's Running here opens), or what runs
// it, or its page where nothing does. What a line says is `bots.ts`.
//
// The bots are read from the daemon (`GET /bots`) once the stream is
// there and again, once for many, as somebody comes into or leaves a
// channel or something is applied, changed or ended: the Members line in
// the side panel lists the same (`direct.tsx`).

import { signal } from '@preact/signals';
import { useEffect, useMemo, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import { actorNamed } from '../actornamed.ts';
import { FACTORY } from '../conductors.ts';
import type { Conducting } from '../conductors.ts';
import { type Bot, type Bots, conducts, HEARD, heardOf, pressOf, runsSaid, whereSaid } from '../bots.ts';
import { coalesce, stream } from '../events.ts';
import { attempt, channels, me, openTab, projectName, refreshSpeaker, toast } from '../store.ts';
import { Empty, useEvents, useFocus } from '../ui.tsx';
import { tablesOf } from '../council.ts';
import { CouncilTablesOpen } from './addcouncil.tsx';
import { BotAutomations } from './botautomations.tsx';
import { BotDone } from './botdone.tsx';
import { BotHolds } from './botholds.tsx';
import { Face } from './participants.tsx';
import { openSettings } from './runsin.tsx';
import { readAbout } from './seen.tsx';

/** Every bot, as the daemon last said; nothing until that is read, or where it cannot be. */
export const bots = signal<Bots | null>(null);

let reading = false;
let again = false;
/** Reads every bot: asked while a reading is on its way, it is read once more when that is in. */
export async function readBots(): Promise<void> {
  if (reading) {
    again = true;
    return;
  }
  reading = true;
  try {
    do {
      again = false;
      if (!me.value) break;
      bots.value = await call<Bots>('GET', '/bots').catch(() => bots.peek());
    } while (again);
  } finally {
    reading = false;
  }
}
const soon = coalesce(() => void readBots(), 300);
stream.onStatus((up) => {
  if (up && me.value) void readBots();
});
stream.on(HEARD, (event) => heardOf(event.topic, event.source?.instance, bots.peek()) && soon());

/** Opens what a bot is read about by: a channel's bot its settings, or what runs it, or its page; the factory's own its page. */
export function openBot(bot: Bot | null, actor: string, name: string): void {
  // A conductor is read about on its own page: what it looks after, and what of its project failed (`conductor.tsx`).
  if (bot && conducts(bot)) return readAbout(actor, name);
  const scopes = me.value?.principal.scopes ?? [];
  const press = bot ? pressOf(bot, scopes) : 'page';
  const channel = bot ? channels.value.find((one) => one.id === bot.channel) : undefined;
  if (press === 'settings' && bot?.instance && channel) return void openSettings(bot.instance, channel);
  if (press !== 'page' && bot?.instance) return openTab({ kind: 'instance', id: bot.instance.id });
  readAbout(actor, name);
}

/** The Bots tab: the factory's own, then each project's conductor, then every bot of a channel. */
export function BotsTab() {
  useEffect(() => void readBots(), []);
  // Each conductor's process, and how much it looks after (`GET /conductors`), for whoever may read what is applied.
  const [running, setRunning] = useState<Conducting[] | null>(null);
  const readRunning = useMemo(() => coalesce(() => void api.conductors().then(setRunning, () => setRunning(null)), 300), []);
  useEffect(readRunning, [readRunning]);
  useEvents(['process.*', 'instance.started', 'instance.finished'], readRunning, [readRunning], readRunning);
  const all = bots.value;
  if (!all) return <Empty title="Reading the bots" />;
  const conductors = all.bots.filter(conducts);
  const others = all.bots.filter((bot) => !conducts(bot));
  const factory = running?.find((one) => one.project === FACTORY) ?? null;
  const looks = (project: string | null) => running?.find((one) => one.project === project)?.looks_after;
  return (
    <div class="view-body stack bots-page" style="gap:20px">
      <OwnBot speaker={all.speaker} />
      {(conductors.length > 0 || factory) && (
        <div class="panel bots-listed bots-conductors">
          <div class="panel-head">
            <h2 class="grow">Conductors</h2>
            <span class="muted">The factory's, and each project's: the factory's bot as it speaks in that project's channels, in those you read. Each opens what it looks after.</span>
          </div>
          <ul>
            {factory && <FactoryConductor conducting={factory} called={all.speaker.name} />}
            {conductors.map((bot) => (
              <BotRow key={`${bot.actor}@${bot.channel}`} bot={bot} looks={looks(bot.project)} />
            ))}
          </ul>
        </div>
      )}
      <div class="panel bots-listed bots-others">
        <div class="panel-head">
          <h2 class="grow">In channels</h2>
          <span class="muted">Every bot a project or a channel runs, in the channels you read.</span>
        </div>
        {others.length === 0 ? (
          <p class="faint bots-none">No other bot is in a channel you read. One is added from who is in a channel, at its head.</p>
        ) : (
          <ul>
            {others.map((bot) => (
              <BotRow key={`${bot.actor}@${bot.channel}`} bot={bot} />
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

/** The factory's own bot: its face and name, renamed by whoever may, what it may ask and what it did lately. */
function OwnBot({ speaker }: { speaker: Bots['speaker'] }) {
  const scopes = me.value?.principal.scopes ?? [];
  const may = scopes.includes('*') || scopes.includes('admin');
  const [renaming, setRenaming] = useState(false);
  const within = speaker.channels === 1 ? 'one channel you read' : `${speaker.channels} channels you read`;
  return (
    <div class="panel bots-own" data-actor={speaker.actor}>
      <div class="panel-head">
        <Face actor={speaker.actor} name={speaker.name} />
        <h2 class="grow bots-own-name">{speaker.name}</h2>
        <span class="muted">The factory's bot</span>
        {may && !renaming && (
          <button type="button" class="ghost bots-rename" onClick={() => setRenaming(true)}>
            Rename…
          </button>
        )}
      </div>
      {renaming && <Renaming was={speaker.name} done={() => setRenaming(false)} />}
      <div class="bots-own-body">
        <p class="muted bots-own-about">
          What the factory's blueprints say in a channel is said by it, and it takes commands: write @{speaker.name} in a channel. In a project's channels it is that project's conductor, under Conductors. It is in {within}.
        </p>
        <BotAutomations />
        {/* Side by side where there is room, so that the bots of channels are not pushed far under its ceiling. */}
        <div class="bots-own-holds">
          <BotHolds />
        </div>
        <div class="bots-own-done">
          <h3>What it did lately</h3>
          <BotDone />
        </div>
      </div>
    </div>
  );
}

/** Calls the factory's bot something else, as `mw channel speaker <name>` does. */
function Renaming({ was, done }: { was: string; done: () => void }) {
  const [name, setName] = useState(was);
  const box = useFocus<HTMLInputElement>();
  const rename = async () => {
    const called = await attempt(() => call<{ name: string }>('POST', '/system/speaker', { name }));
    if (!called) return;
    await refreshSpeaker();
    void readBots();
    toast(`The factory's bot is called ${called.name} from now. What it said before keeps the name it was said under.`);
    done();
  };
  return (
    <form
      class="bots-renaming"
      onSubmit={(event) => {
        event.preventDefault();
        void rename();
      }}
    >
      <input ref={box} type="text" aria-label="What the factory's bot is called" value={name} onInput={(event) => setName(event.currentTarget.value)} onKeyDown={(event) => event.key === 'Escape' && done()} />
      <button type="submit" class="primary" disabled={!name.trim() || name.trim() === was}>
        Rename
      </button>
      <button type="button" class="ghost" onClick={done}>
        Cancel
      </button>
    </form>
  );
}

/** The factory's own conductor, which no channel has: pressed, its page. */
function FactoryConductor({ conducting, called }: { conducting: Conducting; called: string }) {
  const name = actorNamed(conducting.actor) ?? called;
  return (
    <li class="bot-line" data-actor={conducting.actor} data-kind="conductor">
      <button type="button" class="bot-open" title={`Open ${name}'s page`} onClick={() => readAbout(conducting.actor, name)}>
        <Face actor={conducting.actor} name={name} />
        <strong class="bot-name truncate">{name}</strong>
        <span class="faint bot-where truncate">the factory's conductor</span>
        <span class="faint bot-looks">{looksSaid(conducting.looks_after)}</span>
      </button>
    </li>
  );
}

/** How much a conductor looks after, in words. */
const looksSaid = (count: number): string => (count === 1 ? 'looks after 1' : `looks after ${count}`);

/** One bot of a channel: who, where, what it answers to, whether it runs and its blueprint, pressed to open it; of a conductor, how much it looks after. */
function BotRow({ bot, looks }: { bot: Bot; looks?: number }) {
  const runs = runsSaid(bot);
  // A council's sessions and seats, each a table of its channel's project, beside it.
  const tables = bot.kind === 'council' ? tablesOf(bot) : null;
  return (
    <li class="bot-line" data-actor={bot.actor} data-channel={bot.channel} data-kind={bot.kind ?? 'bot'}>
      <button type="button" class="bot-open" title={`Open ${bot.name}`} onClick={() => openBot(bot, bot.actor, bot.name)}>
        <Face actor={bot.actor} name={bot.name} />
        <strong class="bot-name truncate">{bot.name}</strong>
        <span class="faint bot-where truncate">{whereSaid(bot, projectName)}</span>
        <code class="bot-answers">{bot.answers}</code>
        {runs && <span class={`bot-runs ${bot.running ? 'running' : 'still'}`}>{runs}</span>}
        {bot.blueprint && <span class="faint bot-blueprint truncate">{bot.blueprint}</span>}
        {looks !== undefined && <span class="faint bot-looks">{looksSaid(looks)}</span>}
      </button>
      {tables && <CouncilTablesOpen tables={tables} />}
    </li>
  );
}

// Who is here on a card (`present.ts`): in its Comments, a row of faces and
// how many are here, which opens to the list, as a channel's head shows who
// is in it (`FacesMenu`); on its face on the board, the faces alone, small,
// where somebody has said something on it.

import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { call } from '../api.ts';
import type { HistoryLine } from '../api.ts';
import { commentedOn, Latest, WRITTEN } from '../commented.ts';
import { typingOn } from '../cardtalk.ts';
import { coalesce } from '../events.ts';
import { usePeople } from '../peopleknown.ts';
import { hereAfter, marksOf, presentOn, talkersIn } from '../present.ts';
import type { Present, Talker } from '../present.ts';
import { me, working } from '../store.ts';
import { useEvents } from '../ui.tsx';
import { actorKind } from '../util.ts';
import { useTalking } from './cardtalk.tsx';
import { Face, FacesMenu, peopleFirst } from './participants.tsx';
import { readAbout } from './seen.tsx';

/** An actor's name as the page knows it now: who is signed in, or a person with an account here. Agents are their names. */
function useNameOf(): (actor: string) => string | null {
  const people = usePeople();
  return (actor) => {
    if (actor === me.value?.actor && me.value?.account?.name) return me.value.account.name;
    return people.find((one) => one.actor === actor)?.name.trim() || null;
  };
}

/** What somebody here is, in fewer words, and why they count. */
function kindOf(one: Present): string {
  const kind = actorKind(one.actor);
  const what = kind === 'agent' ? 'agent' : kind === 'bot' ? 'bot' : one.actor === me.value?.actor ? 'human · you' : 'human';
  return `${what} · ${marksOf(one)}`;
}

/** Who is here on a card, at the top of its Comments: nothing until somebody is. */
export function CardHere({ card, lines }: { card: string; lines: HistoryLine[] | null }) {
  const talking = useTalking(card);
  const nameOf = useNameOf();
  const here = presentOn(talkersIn(lines ?? []), talking?.following ?? [], typingOn(working.value, card), nameOf);
  if (here.length === 0) return null;
  // Each pressed opens them, as a name pressed in the card's Comments does, and the way back returns here.
  return <FacesMenu people={here.map((one) => ({ actor: one.actor, name: one.name, kind: kindOf(one) }))} after={hereAfter} label="Members here" class="card-here" pick={(one) => readAbout(one.actor, one.name)} />;
}

/**
 * Who said something on each card of `project`'s board, by the card: read once, and again as something said is written on one of them.
 * Nothing is asked while `there` says the project has no board: nothing was said on a card it does not have.
 */
export function useTalked(project: string, there = true): Record<string, Talker[]> {
  const [talked, setTalked] = useState<Record<string, Talker[]>>({});
  const latest = useRef(new Latest()).current;
  const reload = useMemo(() => {
    const read = () => call<{ talked: Record<string, Talker[]> }>('GET', `/collections/${encodeURIComponent(project)}/board/talked`);
    return coalesce(() => {
      if (there) void latest.read(read).then((got) => got && setTalked(got.read.talked), () => {});
    }, 100);
  }, [project, there]);
  useEffect(reload, [reload]);
  useEvents([WRITTEN], (event) => commentedOn(event, project, 'board') && reload(), [project], reload);
  return talked;
}

/** The faces of who is here on a card, small, on its face: nothing where nobody has said anything on it. */
export function CardFaces({ card, said }: { card: string; said: Talker[] }) {
  const nameOf = useNameOf();
  if (said.length === 0) return null;
  const here = peopleFirst(presentOn(said, [], typingOn(working.value, card), nameOf));
  const names = here.map((one) => one.name).join(', ');
  return (
    <span class="card-faces faces" title={`Here: ${names}`} aria-label={`Here: ${names}`} data-here={here.length}>
      {here.slice(0, 4).map((one) => (
        <span key={one.actor}>
          <Face actor={one.actor} name={one.name} />
        </span>
      ))}
      {here.length > 4 && <span class="faint card-faces-more">+{here.length - 4}</span>}
    </span>
  );
}

// Who is here on a card (`present.ts`): in its Comments, a row of faces and
// how many are here, which opens to the list, as a channel's head shows who
// is in it (`FacesMenu`); on its face on the board, on the line of whom it
// is assigned to, their face first and whoever else is here after them.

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
import { actorKind, classes, isBot } from '../util.ts';
import { facesOf } from '../faced.ts';
import type { Faced } from '../faced.ts';
import { Assignee, useAssigned } from './assignee.tsx';
import { useTalking } from './cardtalk.tsx';
import { Face, FacesMenu, peopleFirst } from './participants.tsx';
import { readAbout } from './seen.tsx';
import { readOfComments } from '../commentsending.ts';
import { comments } from '../journey.ts';
import { commentsOnWay } from '../onway.ts';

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
  const what = kind === 'agent' || isBot(kind) ? kind : one.actor === me.value?.actor ? 'human · you' : 'human';
  return `${what} · ${marksOf(one)}`;
}

/** Who is here on a card, at the top of its Comments: nothing until somebody is. */
export function CardHere({ card, lines }: { card: string; lines: HistoryLine[] | null }) {
  const talking = useTalking(card);
  const nameOf = useNameOf();
  // Whoever is saying something on it is here from the moment it is sent, not once it is kept: nothing under moves then.
  const sending = lines ? commentsOnWay.still(card, readOfComments(comments(lines))).map((one) => ({ topic: 'record.commented', actor: one.by, who: one.who })) : [];
  const here = presentOn(talkersIn([...(lines ?? []), ...sending]), talking?.following ?? [], typingOn(working.value, card), nameOf);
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

/**
 * A card's line of who is on it, on its face wherever it is drawn small:
 * whom it is assigned to, their face first and always where it is assigned
 * to somebody, and whoever else is here (said something, answering now)
 * joining that line to the right, the assignee counted once (`faced.ts`).
 * Nothing where it is assigned to nobody and nobody is here. Each face
 * pressed opens them, and not the card.
 */
export function CardHereLine({ card, assignee, said, class: also }: { card: string; assignee: string | null; said: Talker[]; class?: string }) {
  const nameOf = useNameOf();
  const who = useAssigned(assignee ?? '');
  const here = peopleFirst(presentOn(said, [], typingOn(working.value, card), nameOf));
  const faces = facesOf(assignee, who.name, here);
  if (faces.length === 0) return null;
  const first = assignee ? faces[0]! : null;
  const rest = assignee ? faces.slice(1) : faces;
  const face = (one: Faced) => (
    <button
      key={one.actor}
      type="button"
      class="card-face"
      data-actor={one.actor}
      data-assignee={one.assignee ? 'true' : undefined}
      title={`${one.name}: ${one.marks}`}
      aria-label={`Open ${one.name} (${one.marks})`}
      onClick={(event) => {
        event.stopPropagation();
        readAbout(one.actor, one.name);
      }}
    >
      <Face actor={one.actor} name={one.name} />
    </button>
  );
  return (
    <span class={classes('card-here-line', also)} data-here={faces.length}>
      {first && face(first)}
      {assignee && <Assignee assignee={assignee} said class="card-assigned-said" />}
      {rest.length > 0 && <span class="card-faces faces">{rest.slice(0, 4).map(face)}</span>}
      {rest.length > 4 && <span class="faint card-faces-more">+{rest.length - 4}</span>}
    </span>
  );
}

// What is on its way to each kind of place, as the page holds it: a page's
// replies, what is said on a record (a card's comments among them), and a
// channel's messages, its threads' among them. Each box that sends one hands
// it here (`send`), and whatever draws where it lands draws those still on
// their way after what it read (`still`), until a reading holds them, which
// is told here (`seen`). Which is which is `sending.ts`, with its cases.

import { signal } from '@preact/signals';
import { keptOf, lastOf, stillSending } from './sending.ts';
import type { Id, Read, Sending } from './sending.ts';
import type { Carried as MessageCarried } from './messagesending.ts';
import type { Carried } from './commentsending.ts';
import { me } from './store.ts';

/** What a box says of what it sends: where, under what, in which words, and what else it carries. */
export interface Said<K extends Id, W> {
  place: string;
  parent: K | null;
  body: string;
  with?: W;
}

export class OnWay<K extends Id, W = undefined> {
  /** Those on their way, of every place. */
  readonly list = signal<Sending<K, W>[]>([]);
  private keys = 0;
  /** The largest id read at each place: what is sent there now is kept after it. */
  private readUpTo = new Map<string, K>();

  /**
   * Sends it: drawn on its way from now, until what is read where it lands holds it. `post` is what sends it, and
   * answers with the id it was kept by where it says one. Answers with nothing once it is kept, or with what the
   * daemon said where it refused it, taken back out.
   */
  async send(said: Said<K, W>, post: () => Promise<K | null>, after?: K | null): Promise<string | null> {
    const mine: Sending<K, W> = {
      key: ++this.keys,
      place: said.place,
      parent: said.parent,
      body: said.body,
      by: me.value?.actor ?? '',
      who: me.value?.account?.name || 'You',
      at: Date.now(),
      after: after !== undefined ? after : (this.readUpTo.get(said.place) ?? null),
      id: null,
      ...(said.with !== undefined ? { with: said.with } : {}),
    };
    this.list.value = [...this.list.value, mine];
    try {
      const id = await post();
      // Known by its id from now: what is read back takes its place, and it is drawn once. One that says no id is
      // known by its words until it is read.
      if (id !== null) this.list.value = this.list.value.map((one) => (one.key === mine.key ? { ...one, id } : one));
      return null;
    } catch (error) {
      this.list.value = this.list.value.filter((one) => one.key !== mine.key);
      return error instanceof Error ? error.message : String(error);
    }
  }

  /** Those of `place` still to be drawn, after what is read there. */
  still(place: string, read: readonly Read<K>[]): Sending<K, W>[] {
    return stillSending(this.list.value, place, read);
  }

  /** What is read at `place` now: those it holds are done with, and what is sent there next is kept after it. */
  seen(place: string, read: readonly Read<K>[]): void {
    const last = lastOf(read.map((one) => one.id));
    if (last !== null) this.readUpTo.set(place, last);
    const now = this.list.peek();
    const kept = keptOf(now, place, read);
    if (kept.size > 0) this.list.value = now.filter((one) => !kept.has(one.key));
  }
}

/** A page's replies on their way, by the number each is said at. */
export const repliesOnWay = new OnWay<number>();
/** What is said on a record on its way, by the number of its line of the record's history; whether marked public, and on which words. */
export const commentsOnWay = new OnWay<number, Carried>();
/** A channel's messages on their way, by their ids, the channel's own and its threads' (whose `parent` is the message they are under); what goes with each. */
export const messagesOnWay = new OnWay<string, MessageCarried>();

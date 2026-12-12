/**
 * A channel's invitations (card 278, the daemon's `talk::invited`): how a
 * channel's invitations go, which its managers say (added straight away,
 * as every channel is unless said, or asked first); the invitations that
 * wait; and one accepted or declined by whoever it invites, from the line
 * of their inbox that asks, or withdrawn (Remove) by whoever made it or
 * manages the channel; and the invitations to register that name the
 * channel (card 1349), from which Remove takes it. Whoever made an
 * invitation is told in their inbox once it is declined, or withdrawn by
 * somebody else. What is said of each is here, as plain functions.
 */

import { call } from './api.ts';
import { covers } from './holds.ts';

/** One invitation, as the daemon answers it. */
export interface Invitation {
  id: string;
  channel: string;
  /** What the channel is called: its name, or the title of one kept to its members. */
  channel_name: string;
  kept: boolean;
  invitee: string;
  name: string;
  by: string;
  by_name: string;
  made: number;
  expires: number;
  status: 'waiting' | 'accepted' | 'declined' | 'withdrawn' | 'expired';
  decided?: number;
  decided_by?: string;
}

/**
 * An invitation to register that names a channel (card 1349), as the channel lists it beside its
 * invitations: known by an id that is not its code, its email shown only to whoever reads people's emails.
 */
export interface Registering {
  id: string;
  email?: string;
  /** Whether it is for one email, said where the email is not shown. */
  for_email: boolean;
  by: string;
  by_name: string;
  made: number;
  expires: number;
  /** Whether it names this channel and nothing else: removed, it is withdrawn whole. */
  alone: boolean;
}

/** Who an invitation to register is listed as: its email, or what is said where none is shown. */
export function registeringCalled(one: Registering): string {
  if (one.email) return one.email;
  return one.for_email ? 'Somebody invited by email' : 'Whoever registers with its code';
}

/** What Remove does to an invitation to register, said on the button's title. */
export function unbringSaid(one: Registering, channel: string): string {
  const who = registeringCalled(one);
  return one.alone ? `Withdraw the invitation to register of ${who}, which names ${channel} alone` : `Take ${channel} from the invitation to register of ${who}`;
}

/** What is said once Remove is pressed. */
export function unbroughtSaid(one: Registering, channel: string, withdrawn: boolean): string {
  const who = registeringCalled(one);
  return withdrawn ? `The invitation to register of ${who} is withdrawn` : `Registering no longer brings ${who} into ${channel}`;
}

/** The two ways a channel's invitations go, as its Details offer them. */
export const WAYS = [
  { asks: false, label: 'Added straight away', says: 'Whoever is added is in the channel at once, and told in their inbox.' },
  { asks: true, label: 'Asked first', says: 'Whoever is added is asked in their inbox, and joins once they accept.' },
] as const;

/** What a channel says of how its invitations go. */
export function waySaid(asksFirst: boolean | undefined): string {
  return WAYS.find((way) => way.asks === !!asksFirst)!.says;
}

/** What the button that adds a person says: Add, or Invite where the channel asks first. */
export function addCalled(name: string, asksFirst: boolean | undefined): string {
  return `${asksFirst ? 'Invite' : 'Add'} ${name}`;
}

/** What is said once a person is added: in it, or invited where it asks first. */
export function addedSaid(name: string, channel: string, invited: boolean): string {
  return invited ? `${name} is invited to ${channel}: they join once they accept, in their inbox` : `${name} is now in ${channel}`;
}

/** What an invitation's channel is called, as a line says it. */
export function channelOf(invitation: Pick<Invitation, 'kept' | 'channel_name'>): string {
  return invitation.kept ? invitation.channel_name : `#${invitation.channel_name}`;
}

/** What is said of an invitation, to `actor` who reads it. */
export function statusSaid(invitation: Invitation, actor: string): string {
  const yours = invitation.invitee === actor;
  const channel = channelOf(invitation);
  switch (invitation.status) {
    case 'waiting':
      return yours ? `${invitation.by_name} invited you to ${channel}. You join it once you accept.` : `${invitation.name} is invited to ${channel}, and has not answered yet.`;
    case 'accepted':
      return yours ? `You accepted, and are in ${channel}.` : `${invitation.name} accepted, and is in ${channel}.`;
    case 'declined':
      return yours ? `You declined the invitation to ${channel}.` : `${invitation.name} declined the invitation to ${channel}.`;
    case 'withdrawn':
      return `The invitation to ${channel} was withdrawn.`;
    case 'expired':
      return `The invitation to ${channel} ran out a week after it was made: ${invitation.by_name} may invite ${yours ? 'you' : 'them'} again.`;
  }
}

/** Whether `by` is offered Accept and Decline: their own, while it waits. */
export function mayAnswer(invitation: Invitation, by: { actor: string; scopes: string[] }): boolean {
  return invitation.status === 'waiting' && invitation.invitee === by.actor && covers(by.scopes, 'channels:write');
}

/** Whether `by` is offered Remove: one that waits, made by them or of a channel they manage. */
export function mayWithdraw(invitation: Invitation, by: { actor: string; scopes: string[] }, manages: boolean): boolean {
  return invitation.status === 'waiting' && covers(by.scopes, 'channels:write') && (invitation.by === by.actor || manages);
}

/** Whether `by` is offered Remove of an invitation to register: whoever made it, or manages the channel. */
export function mayUnbring(one: Registering, by: { actor: string; scopes: string[] }, manages: boolean): boolean {
  return covers(by.scopes, 'channels:write') && (one.by === by.actor || manages);
}

/** Has a channel ask first, or add straight away: the channel as it is then. */
export function askFirst<C>(channel: string, asks: boolean): Promise<C> {
  return call('PATCH', `/channels/${encodeURIComponent(channel)}`, { asks_first: asks });
}

/** The invitations of a channel that wait. */
export function waiting(channel: string): Promise<{ asks_first: boolean; invitations: Invitation[]; registering?: Registering[] }> {
  return call('GET', `/channels/${encodeURIComponent(channel)}/invitations`);
}

/** One invitation. */
export function invitation(id: string): Promise<Invitation> {
  return call('GET', `/invitations/${encodeURIComponent(id)}`);
}

/** Accepts or declines one's own invitation. */
export function answer(id: string, accepting: boolean): Promise<{ invitation: Invitation }> {
  return call('POST', `/invitations/${encodeURIComponent(id)}/${accepting ? 'accept' : 'decline'}`, {});
}

/** Takes a channel from an invitation to register, which is withdrawn whole where it named nothing else. */
export function unbring(channel: string, id: string): Promise<{ registering: Registering; withdrawn: boolean }> {
  return call('DELETE', `/channels/${encodeURIComponent(channel)}/registering/${encodeURIComponent(id)}`);
}

/** Withdraws an invitation. */
export function withdraw(id: string): Promise<{ invitation: Invitation }> {
  return call('DELETE', `/invitations/${encodeURIComponent(id)}`);
}

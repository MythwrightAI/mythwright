// How a channel's invitations go, and those that wait (card 278), under
// its Details in the Channel tab: a choice for whoever manages it (Added
// straight away or Asked first), words for anybody else; and each
// invitation that waits, with Remove for whoever made it or manages the
// channel, and each invitation to register that names it (card 1349), whose
// Remove takes the channel from it, or withdraws it where it names nothing else. Read once, and again on what is said of the channel's
// invitations; the setting itself is read with the channel, which the
// store reads again on `channel.invitations`.

import { useEffect, useState } from 'preact/hooks';
import type { Channel } from '../api.ts';
import { WAYS, answer, askFirst, channelOf, invitation, mayAnswer, mayUnbring, mayWithdraw, registeringCalled, statusSaid, unbring, unbringSaid, unbroughtSaid, waiting, waySaid, withdraw } from '../invited.ts';
import type { Invitation, Registering } from '../invited.ts';
import { hashed } from '../kept.ts';
import { manages } from '../managed.ts';
import { me, openTab, toast } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** What the daemon said, as a page says it. */
const said = (refused: unknown) => (refused instanceof Error ? refused.message : String(refused)).replaceAll('`', '');

export function ChannelInvitations({ channel, may }: { channel: Channel; may: boolean }) {
  const [listed, setListed] = useState<Invitation[]>([]);
  const [registering, setRegistering] = useState<Registering[]>([]);
  const [wrong, setWrong] = useState('');
  const read = () => {
    waiting(channel.id).then(
      (answer) => {
        setListed(answer.invitations);
        setRegistering(answer.registering ?? []);
      },
      () => {
        setListed([]);
        setRegistering([]);
      },
    );
  };
  useEffect(read, [channel.id]);
  // Somebody registering with an invitation that names it is added (`channel.joined`) or asked (`channel.invited`).
  useEvents(['channel.invited', 'channel.invitation', 'channel.registering', 'channel.joined'], (event) => event.data?.channel === channel.id && read(), [channel.id], read);
  const who = me.value;
  const by = who ? { actor: who.actor, scopes: who.principal.scopes } : { actor: '', scopes: [] };
  const managing = manages(channel, by);
  const id = `channel-invitations-${channel.id}`;
  const choose = async (asks: boolean) => {
    setWrong('');
    try {
      await askFirst(channel.id, asks);
    } catch (refused) {
      setWrong(said(refused));
    }
  };
  const remove = async (one: Invitation) => {
    setWrong('');
    try {
      await withdraw(one.id);
      setListed((now) => now.filter((other) => other.id !== one.id));
    } catch (refused) {
      setWrong(said(refused));
    }
  };
  const called = hashed(channel);
  const unbrought = async (one: Registering) => {
    setWrong('');
    try {
      const gone = await unbring(channel.id, one.id);
      setRegistering((now) => now.filter((other) => other.id !== one.id));
      toast(unbroughtSaid(one, called, gone.withdrawn));
    } catch (refused) {
      setWrong(said(refused));
    }
  };
  return (
    <div class="channel-invitations stack">
      <label for={id}>Invitations</label>
      {may ? (
        <select id={id} class="channel-invitations-way" value={channel.asks_first ? 'asked' : 'added'} onChange={(event) => void choose((event.target as HTMLSelectElement).value === 'asked')}>
          {WAYS.map((way) => (
            <option key={way.label} value={way.asks ? 'asked' : 'added'}>
              {way.label}
            </option>
          ))}
        </select>
      ) : (
        <span id={id} class="channel-invitations-way">
          {WAYS.find((way) => way.asks === !!channel.asks_first)!.label}
        </span>
      )}
      <p class="faint">{waySaid(channel.asks_first)}</p>
      {listed.length > 0 && (
        <ul class="channel-invited" aria-label="Invited, waiting to accept">
          {listed.map((one) => (
            <li key={one.id} class="row channel-invited-line" data-invitation={one.id}>
              <span class="truncate">
                {one.name} <span class="faint">invited by {one.by_name}</span>
              </span>
              {mayWithdraw(one, by, managing) && (
                <button type="button" class="ghost" title={`Remove the invitation of ${one.name}`} onClick={() => void remove(one)}>
                  Remove
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {registering.length > 0 && (
        <ul class="channel-invited channel-registering" aria-label="Invited to register">
          {registering.map((one) => (
            <li key={one.id} class="row channel-invited-line channel-registering-line" data-registering={one.id}>
              <span class="truncate" title={registeringCalled(one)}>
                {registeringCalled(one)} <span class="faint">to register, invited by {one.by_name}</span>
              </span>
              {mayUnbring(one, by, managing) && (
                <button type="button" class="ghost" title={unbringSaid(one, called)} onClick={() => void unbrought(one)}>
                  Remove
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {wrong && (
        <p role="alert" class="error-text">
          {wrong}
        </p>
      )}
    </div>
  );
}

/**
 * What the page of a line that asks somebody into a channel shows under
 * its words: what came of the invitation, and Accept and Decline to its
 * invitee while it waits; once accepted, a way to the channel. Read once,
 * and again on what is said of it.
 */
export function InvitationActs({ id }: { id: string }) {
  const [one, setOne] = useState<Invitation | null>(null);
  const [wrong, setWrong] = useState('');
  const [busy, setBusy] = useState(false);
  const read = () => {
    invitation(id).then(setOne, (refused) => setWrong(said(refused)));
  };
  useEffect(read, [id]);
  useEvents('channel.invitation', (event) => event.data?.invitation === id && read(), [id], read);
  if (!one) {
    return wrong ? (
      <p role="alert" class="error-text">
        {wrong}
      </p>
    ) : null;
  }
  const who = me.value;
  const by = who ? { actor: who.actor, scopes: who.principal.scopes } : { actor: '', scopes: [] };
  const decide = async (accepting: boolean) => {
    setBusy(true);
    setWrong('');
    try {
      const answered = await answer(one.id, accepting);
      setOne(answered.invitation);
      if (accepting) toast(`You are in ${channelOf(answered.invitation)}`);
    } catch (refused) {
      setWrong(said(refused));
    }
    setBusy(false);
  };
  return (
    <section class="inbox-invitation stack" aria-label="Invitation" data-status={one.status}>
      <p class="inbox-invitation-says">{statusSaid(one, by.actor)}</p>
      <div class="row">
        {mayAnswer(one, by) && (
          <>
            <button type="button" class="primary inbox-invitation-accept" disabled={busy} onClick={() => void decide(true)}>
              Accept
            </button>
            <button type="button" class="inbox-invitation-decline" disabled={busy} onClick={() => void decide(false)}>
              Decline
            </button>
          </>
        )}
        {one.status === 'accepted' && one.invitee === by.actor && (
          <button type="button" class="inbox-invitation-open" onClick={() => openTab({ kind: 'channel', id: one.channel })}>
            Open {channelOf(one)}
          </button>
        )}
      </div>
      {wrong && (
        <p role="alert" class="error-text">
          {wrong}
        </p>
      )}
    </section>
  );
}

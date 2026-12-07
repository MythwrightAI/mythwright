// Settings: a list of sections down the left, the chosen one alone on the right (card 984): who you are and how the
// client looks, the workspace the side panel is of (`spacesettings.tsx`, its removal at the foot of its section), who
// else is here, what is held only once you confirm it's you, and what this machine keeps. The agents are a tab of the
// Members page (`members.tsx`).

import { holdToken } from '../trysent.ts';
import { ExperimentsPanel } from './experiments.tsx';
import { Fragment } from 'preact';
import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import type { Credential, Device, HubLink } from '../api.ts';
import { attempt, me, meta, signOut, signedIn, toast } from '../store.ts';
import { sayShowing, settingsAsked, settingsShowing } from '../settingsshown.ts';
import { Secrets } from './secrets.tsx';
import { Beyond } from './given.tsx';
import { PeopleGroups } from './peoplegroups.tsx';
import type { Listed } from '../given.ts';
import { Badge, Field, useEvents } from '../ui.tsx';
import { ago } from '../util.ts';
import { SpaceRemoval, SpaceSettings } from './spacesettings.tsx';
import { ThemePanel } from './themes.tsx';
import { ClockPanel } from './clocked.tsx';
import { FollowingPanel } from './followingpanel.tsx';
import { NoticesPanel } from './noticespanel.tsx';
import { PartsPanel } from './partspanel.tsx';
import { ViewsPanel } from './viewskept.tsx';
import { AppearancePanel } from './appearance.tsx';
import { KeysPanel } from './keys.tsx';
import { CodePanel } from './codepanel.tsx';
import { IconsPanel } from './iconspanel.tsx';
import { LogsPanel } from './logskept.tsx';
import { TrashPanel } from './trash.tsx';
import { WherePanel } from './where.tsx';
import { KeyActs } from './keyrevoked.tsx';
import { YouPanel } from './you.tsx';
import { ElevationPanel, elevateNow } from './elevated.tsx';
import { FoldersPanel } from './machinefolders.tsx';
import { useInviting } from './invite.tsx';
import { Cardable } from './cardable.tsx';

const TIERS: [string, string][] = [
  ['free', 'One person and their agents.'],
  ['premium', 'A team: invite people to this installation.'],
  ['enterprise', 'A team, with sign-in through your identity provider.'],
];

/** Who is signed in. For now that is all a profile is. */
export function Profile() {
  const who = me.value!;
  return (
    <div>
      <div class="view-head">
        <h1>Profile</h1>
      </div>
      <div class="view-body stack" style="gap:20px;max-width:860px">
        <div class="panel">
          <div class="panel-head">
            <h2 class="grow">You</h2>
            <button
              title="Ends every session of yours: this one, and any in another browser or a terminal. Keys you made go on until each is withdrawn."
              onClick={() => void attempt(() => signOut(true))}
            >
              Sign out everywhere
            </button>
            {/* Elevated access, asked for at once: what reading a kept channel one is not in takes (`elevated.tsx`). */}
            {(who.principal.held_back?.length ?? 0) > 0 && (
              <button title="Hold for a few minutes what is held only once you confirm it's you" onClick={() => void elevateNow()}>
                Confirm it's you
              </button>
            )}
            <button onClick={() => void signOut()}>Sign out</button>
          </div>
          <div class="stack" style="padding:14px">
            <div class="row">
              <strong>{who.principal.name}</strong>
              <span class="muted">{who.account?.email}</span>
              <span class="badge plain">{who.account?.role ?? who.principal.kind}</span>
            </div>
            <p class="faint">
              Signed in to {meta.value?.name} {meta.value?.version} on {meta.value?.device}
              {meta.value?.profile ? `, the ${meta.value.profile} factory` : ''}.
            </p>
          </div>
        </div>
        <YouPanel />
      </div>
    </div>
  );
}

/** One section of Settings: its address word, the name it is listed by, the group it is under, and what it shows. */
interface Section {
  /** One of `SETTINGS_SECTIONS` (`settingsparts.ts`): a test holds the two to each other. */
  key: string;
  name: string;
  group: string;
  draw: () => ComponentChildren;
}

/** The groups the sections are listed under, in order. */
const GROUPS = ['Account', 'Workspace', 'Security', 'This machine'];

/**
 * Settings, as Notion's are (card 984; the owner of the row of links across the top, which card 939 added: "when
 * did i agree to listing all the nav items like this?"): a list of sections down the left under small headings, and
 * the chosen one alone on the right, its address in the bar (`/settings/secrets`) so a link and the palette land on it
 * (`settingsshown.ts`). Up and down move along the list, Enter shows; on a narrow window the list is a menu at the top.
 * Removing the workspace is at the foot of the Workspace section, never in the list.
 */
export function Settings() {
  const who = me.value!;
  const admin = who.principal.scopes.includes('*') || who.principal.scopes.includes('admin');
  const [accounts, setAccounts] = useState<Listed[]>([]);
  const [keys, setKeys] = useState<Credential[]>([]);
  // Inviting somebody, as the Members page's People tab has it too (`invite.tsx`).
  const inviting = useInviting();
  const [issued, setIssued] = useState('');
  // What the key just made holds, as the daemon said.
  const [held, setHeld] = useState<string[]>([]);
  const space = useRef<HTMLDivElement>(null);

  const reload = () => {
    if (!admin) return;
    void api.accounts().then((answer) => setAccounts(answer.accounts)).catch(() => {});
    void api.credentials().then(setKeys).catch(() => {});
  };
  useEffect(reload, [admin]);

  const sections: Section[] = [
    // Theme is a part of Appearance (the owner, 2026-12-07, card 1053); `theme`, asked for by an address from before,
    // shows Appearance at its Theme.
    {
      key: 'appearance',
      name: 'Appearance',
      group: 'Account',
      draw: () => (
        <div class="stack settings-appearance">
          <AppearancePanel />
          <div id="settings-theme">
            <ThemePanel />
          </div>
        </div>
      ),
    },
    { key: 'keys', name: 'Keys', group: 'Account', draw: () => <KeysPanel /> },
    { key: 'code', name: 'Code blocks', group: 'Account', draw: () => <CodePanel /> },
    { key: 'links', name: 'Links', group: 'Account', draw: () => <IconsPanel /> },
    { key: 'time', name: 'Time', group: 'Account', draw: () => <ClockPanel /> },
    { key: 'following', name: 'Following', group: 'Account', draw: () => <FollowingPanel /> },
    { key: 'notifications', name: 'Notifications', group: 'Account', draw: () => <NoticesPanel /> },
    { key: 'views', name: 'Views', group: 'Account', draw: () => <ViewsPanel /> },
    ...(meta.value?.profile ? [{ key: 'profile', name: 'Profile', group: 'Account', draw: () => <WherePanel /> }] : []),
    {
      key: 'workspace',
      name: 'Workspace',
      group: 'Workspace',
      draw: () => (
        <>
          <SpaceSettings at={space} />
          <PartsPanel />
          {/* Last of the section, set apart as what cannot be undone. */}
          <SpaceRemoval />
        </>
      ),
    },
    ...(admin ? [{ key: 'people', name: 'People', group: 'Workspace', draw: () => <People accounts={accounts} setAccounts={setAccounts} inviting={inviting} /> }] : []),
    ...(admin ? [{ key: 'groups', name: 'Groups', group: 'Workspace', draw: () => <PeopleGroups people={accounts} changed={reload} /> }] : []),
    { key: 'plan', name: 'Plan', group: 'Workspace', draw: () => <Plan admin={admin} /> },
    { key: 'experiments', name: 'Experiments', group: 'Workspace', draw: () => <ExperimentsPanel admin={admin} /> },
    { key: 'elevated', name: 'Elevated access', group: 'Security', draw: () => <ElevationPanel /> },
    { key: 'devices', name: 'Devices', group: 'Security', draw: () => <Devices admin={admin} /> },
    ...(admin ? [{ key: 'secrets', name: 'Secrets', group: 'Security', draw: () => <Secrets /> }] : []),
    ...(admin
      ? [
          {
            key: 'credentials',
            name: 'Credentials',
            group: 'Security',
            draw: () => <Credentials keys={keys} issued={issued} held={held} reload={reload} issue={(token, scopes) => (setIssued(token), setHeld(scopes))} />,
          },
        ]
      : []),
    // The owner's to say, so nobody else is shown them.
    ...(admin
      ? [
          { key: 'logs', name: 'Logs of runs', group: 'This machine', draw: () => <LogsPanel /> },
          { key: 'files', name: 'Files of this machine', group: 'This machine', draw: () => <FoldersPanel /> },
          { key: 'trash', name: 'Trash', group: 'This machine', draw: () => <TrashPanel /> },
        ]
      : []),
  ];
  // The section asked for by an address or from elsewhere, once; else the one shown last, else the first.
  const asked = settingsAsked.value;
  const [chosen, choose] = useState<string>(() => asked?.at ?? settingsShowing.peek() ?? sections[0]!.key);
  useEffect(() => {
    if (asked) choose(asked.at);
  }, [asked?.asked]);
  const shown = sections.find((one) => one.key === (chosen === 'theme' ? 'appearance' : chosen)) ?? sections[0]!;
  // Asked for at Theme, Appearance is shown at its Theme part.
  useEffect(() => {
    if (chosen === 'theme') document.getElementById('settings-theme')?.scrollIntoView({ block: 'start' });
  }, [chosen]);
  useEffect(() => sayShowing(shown.key), [shown.key]);
  const list = useRef<HTMLElement>(null);
  // The section scrolls by itself beside the list, which never moves (the owner, 2026-12-07, card 1056): another
  // section chosen is shown from its top, the list where it was.
  const shownBox = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    if (chosen !== 'theme' && shownBox.current) shownBox.current.scrollTop = 0;
  }, [shown.key]);
  const moved = (event: KeyboardEvent) => {
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    const buttons = [...(list.current?.querySelectorAll<HTMLButtonElement>('.settings-nav-item') ?? [])];
    const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const next = buttons[Math.min(buttons.length - 1, Math.max(0, at + (event.key === 'ArrowDown' ? 1 : -1)))];
    if (next) {
      event.preventDefault();
      next.focus();
    }
  };

  return (
    <div class="settings-page">
      <div class="view-head">
        <h1>Settings</h1>
      </div>
      <div class="settings-split">
        <nav class="settings-nav" ref={list} aria-label="Sections of Settings" onKeyDown={moved}>
          {GROUPS.map((group) => {
            const under = sections.filter((one) => one.group === group);
            if (under.length === 0) return null;
            return (
              <div key={group} class="settings-nav-group" role="group" aria-label={group}>
                <span class="settings-nav-heading">{group}</span>
                {under.map((one) => (
                  <button key={one.key} type="button" class={one.key === shown.key ? 'ghost settings-nav-item on' : 'ghost settings-nav-item'} aria-current={one.key === shown.key ? 'page' : undefined} data-section={one.key} onClick={() => choose(one.key)}>
                    {one.name}
                  </button>
                ))}
              </div>
            );
          })}
        </nav>
        <label class="settings-menu">
          <span class="faint">Section</span>
          <select value={shown.key} onChange={(event) => choose((event.target as HTMLSelectElement).value)}>
            {GROUPS.map((group) => (
              <optgroup key={group} label={group}>
                {sections
                  .filter((one) => one.group === group)
                  .map((one) => (
                    <option key={one.key} value={one.key}>
                      {one.name}
                    </option>
                  ))}
              </optgroup>
            ))}
          </select>
        </label>
        {/* Not a region of its own: the panels in it are named, and one named as its section is (the Workspace panel)
            would be two regions of one name, one in the other. Its section is its `data-section` and the list's mark. */}
        <section class="settings-shown settings-panels view-body stack" data-section={shown.key} ref={shownBox}>
          {shown.draw()}
        </section>
      </div>
    </div>
  );
}

/** The plan this installation is on, and switching it, for its owner. */
function Plan({ admin }: { admin: boolean }) {
  const who = me.value!;
  return (
    <div class="panel">
      <div class="panel-head">
        <h2 class="grow">Plan</h2>
        <span class="badge plain">{who.tier}</span>
      </div>
      <div class="stack" style="padding:14px">
        {TIERS.map(([tier, meaning]) => (
          <div key={tier} class="row">
            <strong style="width:90px;text-transform:capitalize">{tier}</strong>
            <span class="muted grow">{meaning}</span>
            {admin && (
              <button
                disabled={who.tier === tier}
                onClick={async () => {
                  if (await attempt(() => api.setTier(tier))) await signedIn();
                }}
              >
                {who.tier === tier ? 'Current' : 'Switch'}
              </button>
            )}
          </div>
        ))}
        <p class="faint">The plan is recorded on this installation. When the account service is connected it decides the plan instead.</p>
      </div>
    </div>
  );
}

/** Who has an account here, and what each holds beyond their role; inviting somebody. */
function People({ accounts, setAccounts, inviting }: { accounts: Listed[]; setAccounts: (change: (all: Listed[]) => Listed[]) => void; inviting: ReturnType<typeof useInviting> }) {
  return (
    <div class="panel people-panel">
      <div class="panel-head">
        <h2 class="grow">People</h2>
        {inviting.button}
      </div>
      {inviting.under}
      <Cardable at={640}>
        <table>
          <tbody>
            {accounts.map((account) => (
              <Fragment key={account.id}>
                <tr class="account-line">
                  <td>
                    <strong>{account.name}</strong>
                  </td>
                  <td class="muted">{account.email}</td>
                  <td>{account.role}</td>
                  <td class="muted">joined {ago(account.created)}</td>
                </tr>
                {/* What they hold, beyond their role, on a line of its own under theirs. */}
                <tr class="account-holds">
                  <td colSpan={4}>
                    <Beyond account={account} changed={(now) => setAccounts((all) => all.map((one) => (one.id === now.id ? now : one)))} />
                  </td>
                </tr>
              </Fragment>
            ))}
          </tbody>
        </table>
      </Cardable>
    </div>
  );
}

/** What agents and scripts sign in with, and a key made for scripts. */
function Credentials({ keys, issued, held, reload, issue }: { keys: Credential[]; issued: string; held: string[]; reload: () => void; issue: (token: string, scopes: string[]) => void }) {
  return (
    <div class="panel credentials-panel">
      <div class="panel-head">
        <h2>Credentials</h2>
        <span class="muted grow">what agents and scripts sign in with</span>
        <button
          onClick={async () => {
            const answer = await attempt(() => api.issueKey('script'));
            if (answer) {
              issue(answer.token, answer.scopes ?? []);
              // The page holds it until it is closed, so that Try can send as it (`trysent.ts`); it is never kept.
              holdToken({ id: answer.id, name: answer.name, scopes: answer.scopes ?? [] }, answer.token);
              reload();
            }
          }}
        >
          Make a key for scripts
        </button>
      </div>
        {issued && (
          <div style="padding:10px 14px 0">
            <Field label="Copy this now: it is shown once and only its hash is kept">
              <code class="code-box" onClick={() => void navigator.clipboard?.writeText(issued).then(() => toast('Copied.'))}>
                {issued}
              </code>
            </Field>
            {/* A key made here names no scopes, so it holds its maker's. */}
            <p class="faint" style="margin:6px 0 0;font-size:calc(12px * var(--size))">
              It can do what you can{held.length > 0 ? ` (${held.join(', ')})` : ''}. For one that can do less, name what it needs:{' '}
              <code>{meta.value?.cli} key ci --scope board:read</code>
            </p>
          </div>
        )}
        <Cardable at={640}>
          <table>
            <thead>
              <tr>
                <th>Kind</th>
                <th>Speaks for</th>
                <th>Name</th>
                <th>Made</th>
                <th />
                <th />
              </tr>
            </thead>
            <tbody>
              {keys
                .filter((key) => !key.revoked)
                .map((key) => (
                <tr key={key.id}>
                  <td>{key.kind}</td>
                  <td>
                    <code>{key.subject}</code>
                  </td>
                  <td>{key.name}</td>
                  <td class="muted">{ago(key.created)}</td>
                  <td>
                    <Badge status="active">in use</Badge>
                  </td>
                  <td class="key-line-acts">{key.kind === 'key' && <KeyActs credential={key} onChanged={reload} />}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Cardable>
        {keys.some((key) => key.revoked) && (
          <p class="faint" style="padding:8px 14px">
            {keys.filter((key) => key.revoked).length} earlier credentials have been revoked and no longer work.
          </p>
        )}
      </div>
  );
}

/** The other devices of this fleet, and this device's own hub if it has one. */
function Devices({ admin }: { admin: boolean }) {
  const [devices, setDevices] = useState<Device[]>([]);
  const [hub, setHub] = useState<HubLink | null>(null);
  const [own, setOwn] = useState('');
  const [added, setAdded] = useState<{ name: string; join: string; note: string | null } | null>(null);
  const [name, setName] = useState('');
  const [at, setAt] = useState('');
  const [invitation, setInvitation] = useState('');

  const reload = () =>
    void api
      .devices()
      .then((answer) => {
        setOwn(answer.id);
        setDevices(answer.devices);
        setHub(answer.hub);
      })
      .catch(() => {});
  useEffect(reload, []);
  useEvents(
    ['device.connected', 'device.disconnected', 'device.changed', 'device.invited', 'device.added', 'device.removed', 'device.joined', 'device.left', 'device.unjoined', 'device.unproven'],
    reload,
  );

  return (
    <div class="panel">
      <div class="panel-head">
        <h2>Devices</h2>
        <span class="muted grow">other machines that do this fleet's work</span>
      </div>
      <div class="stack" style="padding:14px">
        <p class="muted">
          This device runs the blueprints. Invite another and a decision that says <code>device: "its-name"</code> is done there. The other device
          calls this one, so only this one's address needs to be reachable from it; what crosses between them is sealed, and each holds
          the other to its key. To another, this device is <code>{own}</code>.
        </p>
        {admin && (
          <form
            class="row"
            onSubmit={async (event) => {
              event.preventDefault();
              const answer = await attempt(() => api.inviteDevice(name.trim(), at.trim() || undefined));
              if (answer) {
                setAdded(answer);
                setName('');
                reload();
              }
            }}
          >
            <input required placeholder="a name, e.g. builder-1" value={name} onInput={(event) => setName(event.currentTarget.value)} style="max-width:260px" />
            <input
              placeholder="where it reaches this one, if not here"
              title="The address the other device reaches this one at, as http://host:port. Left empty, it is the address this page was opened at."
              value={at}
              onInput={(event) => setAt(event.currentTarget.value)}
              style="max-width:260px"
            />
            <button type="submit">Invite a device</button>
          </form>
        )}
        {added && (
          <Field label={`Run this on ${added.name}. The invitation in it is shown once, and lets one device in, once: pass it on as a password is`}>
            <code class="code-box" onClick={() => void navigator.clipboard?.writeText(added.join).then(() => toast('Copied.'))}>
              {added.join}
            </code>
            {added.note && <span class="faint">Note: {added.note}.</span>}
          </Field>
        )}
      </div>
      {devices.length > 0 && (
        <Cardable at={820}>
          <table>
            <thead>
              <tr>
                <th>Device</th>
                <th>Link</th>
                <th>Its key</th>
                <th>It is</th>
                <th>Running</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {devices.map((device) => (
                <tr key={device.name}>
                  <td>
                    <strong>{device.name}</strong>
                  </td>
                  <td>
                    {device.invited ? (
                      <>
                        <Badge status="idle">invited</Badge>
                        <span class="faint"> has yet to use its invitation</span>
                      </>
                    ) : (
                      <>
                        <Badge status={device.connected ? 'active' : 'failed'}>{device.connected ? 'linked' : 'not linked'}</Badge>
                        {!device.connected && (
                          <span class="faint"> {device.last_seen ? `last heard from ${ago(device.last_seen)}` : 'never heard from'}</span>
                        )}
                      </>
                    )}
                  </td>
                  <td class="muted">
                    <code title="The short name of the key this device proved. It shows the same one as its own.">{device.id ?? ''}</code>
                  </td>
                  <td class="muted">{device.info ? `${device.info.os} ${device.info.arch}, ${device.info.cpus} CPU` : ''}</td>
                  <td class="muted">{device.info ? `${device.info.instances} instances, ${device.info.services.length} services` : ''}</td>
                  <td style="text-align:right">
                    {admin && (
                      <button class="danger" onClick={() => void attempt(() => api.removeDevice(device.name)).then(reload)}>
                        Remove
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </Cardable>
      )}
      <div class="stack" style="padding:14px;border-top:1px solid var(--line)">
        {hub ? (
          <div class="row" style="flex-wrap:wrap">
            <Badge status={hub.connected ? 'active' : 'failed'}>{hub.connected ? 'linked' : 'not linked'}</Badge>
            <span class="grow">
              This device is a member of the fleet at <code>{hub.url}</code>
              {hub.device ? `, as ${hub.device}` : ''}, and holds its hub to the key <code>{hub.id}</code>.
              {!hub.connected && hub.error ? ` ${hub.error}; trying again.` : ''}
            </span>
            {admin && (
              <button class="danger" onClick={() => void attempt(() => api.leaveFleet()).then(reload)}>
                Leave
              </button>
            )}
          </div>
        ) : (
          admin && (
            <form
              class="row"
              style="flex-wrap:wrap"
              onSubmit={async (event) => {
                event.preventDefault();
                if (await attempt(() => api.joinFleet(invitation.trim()))) {
                  setInvitation('');
                  reload();
                }
              }}
            >
              <span class="muted">Or make this device a member of another fleet:</span>
              <input
                required
                type="password"
                autocomplete="off"
                placeholder="the invitation its hub made"
                value={invitation}
                onInput={(event) => setInvitation(event.currentTarget.value)}
                style="max-width:320px"
              />
              <button type="submit">Join</button>
            </form>
          )
        )}
      </div>
    </div>
  );
}

// What each kind of tab shows: the view drawn for it in its group (`workbench.tsx`), and in the Tools panel beside a
// channel a page pinned to it (`drawtab.ts`). Out of `workbench.tsx`, which places the groups, rows and tabs.
//
// Each view is a part of the client fetched the first time a tab of its kind is drawn, not in its first script (card
// 1321: the thirty-seven of them were all in it, whatever the page showed). So that a tab is still drawn in the frame
// it is pressed in (card 961, `tabswitch.mjs`), the views of the tabs that show are fetched before the page is first
// drawn, and those of every other open tab, of what the rail opens and of a tab opened later, as soon as it is
// (`viewsReady`, from `main.tsx`); a view not fetched yet draws nothing for the moment its part takes, then itself.

import type { VNode } from 'preact';
import { signal } from '@preact/signals';
import type { Tab } from '../store.ts';
import { partMissing, tabKey } from '../store.ts';
import { fromOf } from '../tab.ts';

type Kind = Tab['kind'];
type Of<K extends Kind> = Extract<Tab, { kind: K }>;
/** How a tab of a kind is drawn, once its view is fetched. */
type Draws<K extends Kind> = (tab: Of<K>) => VNode;

/** Each kind's view, fetched: what it is drawn as. A kind not here is drawn as the start page is. */
const PARTS: { [K in Kind]?: () => Promise<Draws<K>> } = {
  channel: () => import('./channel.tsx').then(({ ChannelView }) => (tab) => <ChannelView id={tab.id} />),
  file: () => import('./file.tsx').then(({ FileView }) => (tab) => <FileView project={tab.project} path={tab.path} />),
  livepage: () => import('./livepage.tsx').then(({ PageView }) => (tab) => <PageView project={tab.project} path={tab.path} />),
  board: () => import('./board.tsx').then(({ BoardView }) => (tab) => <BoardView project={tab.project} />),
  library: () => import('./library.tsx').then(({ LibraryView }) => (tab) => <LibraryView project={tab.project} name={tab.name} />),
  mockups: () => import('./mockups.tsx').then(({ MockupsView }) => (tab) => <MockupsView project={tab.project} name={tab.name} />),
  // Its project is the path above it, beside which its Tools panel stands (card 1112), where no path is drawn over it.
  table: () => import('./records.tsx').then(({ RecordsView }) => (tab) => <RecordsView project={tab.project} name={tab.name} trail={!fromOf(tab)} />),
  analytics: () => import('./analytics.tsx').then(({ AnalyticsView }) => (tab) => <AnalyticsView project={tab.project} name={tab.name} />),
  project: () => import('./project.tsx').then(({ ProjectHome }) => (tab) => <ProjectHome id={tab.id} />),
  repo: () => import('./repo.tsx').then(({ RepoView }) => (tab) => <RepoView project={tab.project} />),
  git: () => import('./gitpage.tsx').then(({ GitView }) => (tab) => <GitView project={tab.project} />),
  environments: () => import('./projectenvs.tsx').then(({ ProjectEnvironments }) => (tab) => <ProjectEnvironments project={tab.project} />),
  insights: () => import('./insights.tsx').then(({ InsightsView }) => (tab) => <InsightsView project={tab.project} />),
  instance: () => import('./instance.tsx').then(({ InstanceView }) => (tab) => <InstanceView id={tab.id} />),
  run: () => import('./pipelinerun.tsx').then(({ PipelineRun }) => (tab) => <PipelineRun id={tab.id} />),
  pipelines: () => import('./pipelines.tsx').then(({ PipelinesView }) => (tab) => <PipelinesView project={tab.project} at={tab.at} />),
  design: () => import('./design.tsx').then(({ DesignView }) => (tab) => <DesignView project={tab.project} />),
  blueprints: () => import('./blueprints.tsx').then(({ BlueprintsView }) => (tab) => <BlueprintsView project={tab.project} />),
  activity: () => import('./activity.tsx').then(({ Activity }) => () => <Activity />),
  metrics: () => import('./metrics.tsx').then(({ Metrics }) => () => <Metrics />),
  members: () => import('./members.tsx').then(({ MembersView }) => (tab) => <MembersView at={tab.at} />),
  extension: () => import('./extensions.tsx').then(({ ExtensionView }) => (tab) => <ExtensionView name={tab.name} />),
  type: () => import('./typepage.tsx').then(({ TypePage }) => (tab) => <TypePage name={tab.name} />),
  settings: () => import('./settings.tsx').then(({ System }) => () => <System />),
  secrets: () => import('./secrets.tsx').then(({ Secrets }) => () => <Secrets />),
  trash: () => import('./trash.tsx').then(({ TrashView }) => (tab) => <TrashView came={tab.came} />),
  profile: () => import('./settings.tsx').then(({ Profile }) => () => <Profile />),
  releases: () => import('./releases.tsx').then(({ Releases }) => () => <Releases />),
  about: () => import('./about.tsx').then(({ AboutView }) => () => <AboutView />),
  api: () => import('./apipage.tsx').then(({ ApiPage }) => () => <ApiPage />),
  inbox: () => import('./inboxpage.tsx').then(({ InboxPage }) => (tab) => <InboxPage id={tab.id} />),
  topic: () => import('./topicpage.tsx').then(({ TopicPage }) => (tab) => <TopicPage id={tab.id} wiki={tab.wiki} />),
  graph: () => import('./graph.tsx').then(({ GraphView }) => () => <GraphView />),
  machine: () => import('./machinefile.tsx').then(({ MachineFile }) => (tab) => <MachineFile path={tab.path} />),
  form: () => import('./formfill.tsx').then(({ FormPage }) => (tab) => <FormPage project={tab.project} table={tab.table} form={tab.form} />),
  row: () => import('./rowpage.tsx').then(({ RowTab }) => (tab) => <RowTab project={tab.project} name={tab.name} id={tab.id} />),
};
/** The start page, and what a tab of a kind with no view of its own is drawn as. */
const home = () => import('./home.tsx').then(({ Home }) => (tab: Tab) => <Home at={tabKey(tab)} />);

/** What the rail opens as a tab (`app.tsx`): fetched with the open tabs' views, since it is a press away. */
export const RAIL_KINDS: readonly Kind[] = ['profile', 'settings', 'about', 'inbox'];

/** Each kind's view that is fetched, as it draws a tab. */
const drawn = signal<Partial<Record<Kind | 'home', (tab: Tab) => VNode>>>({});
/** Each kind's view on its way, so that it is asked once. */
const coming = new Map<Kind | 'home', Promise<void>>();

/** The kind whose view draws a tab of `kind`: its own, or the start page's. */
const partOf = (kind: Kind): Kind | 'home' => (kind in PARTS ? kind : 'home');

/** Fetches the view of each of `kinds` not fetched yet; done once every one is in (or could not be, which is said). */
export function viewsReady(kinds: Iterable<Kind>): Promise<void> {
  const each = [...new Set([...kinds].map(partOf))].map((part) => {
    const known = coming.get(part);
    if (known) return known;
    const load = (part === 'home' ? home() : (PARTS[part] as () => Promise<(tab: Tab) => VNode>)()).then(
      (draws) => void (drawn.value = { ...drawn.value, [part]: draws }),
      (err: unknown) => {
        // A part that could not be fetched (the build it was of put away) is asked again the next time it is drawn.
        coming.delete(part);
        partMissing(err);
      },
    );
    coming.set(part, load);
    return load;
  });
  return Promise.all(each).then(() => undefined);
}

export function View({ tab }: { tab: Tab }) {
  const draws = drawn.value[partOf(tab.kind)];
  if (!draws) {
    void viewsReady([tab.kind]);
    return null;
  }
  return draws(tab);
}

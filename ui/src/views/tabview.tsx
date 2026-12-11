// What each kind of tab shows: the view drawn for it in its group (`workbench.tsx`), and in the Tools panel beside a
// channel a page pinned to it (`drawtab.ts`). Out of `workbench.tsx`, which places the groups, rows and tabs.

import type { Tab } from '../store.ts';
import { tabKey } from '../store.ts';
import { fromOf } from '../tab.ts';
import { Activity } from './activity.tsx';
import { BoardView } from './board.tsx';
import { LibraryView } from './library.tsx';
import { MockupsView } from './mockups.tsx';
import { RecordsView } from './records.tsx';
import { ChannelView } from './channel.tsx';
import { ExtensionView } from './extensions.tsx';
import { TypePage } from './typepage.tsx';
import { FileView } from './file.tsx';
import { PageView } from './livepage.tsx';
import { Home } from './home.tsx';
import { InstanceView } from './instance.tsx';
import { PipelineRun } from './pipelinerun.tsx';
import { PipelinesView } from './pipelines.tsx';
import { DesignView } from './design.tsx';
import { AnalyticsView } from './analytics.tsx';
import { BlueprintsView } from './blueprints.tsx';
import { Metrics } from './metrics.tsx';
import { ProjectHome } from './project.tsx';
import { GitView } from './gitpage.tsx';
import { RepoView } from './repo.tsx';
import { ProjectEnvironments } from './projectenvs.tsx';
import { InsightsView } from './insights.tsx';
import { Profile, System } from './settings.tsx';
import { MembersView } from './members.tsx';
import { Secrets } from './secrets.tsx';
import { Releases } from './releases.tsx';
import { AboutView } from './about.tsx';
import { ApiPage } from './apipage.tsx';
import { InboxPage } from './inboxpage.tsx';
import { TopicPage } from './topicpage.tsx';
import { GraphView } from './graph.tsx';
import { MachineFile } from './machinefile.tsx';
import { FormPage } from './formfill.tsx';
import { RowTab } from './rowpage.tsx';
import { TrashView } from './trash.tsx';

export function View({ tab }: { tab: Tab }) {
  switch (tab.kind) {
    case 'channel':
      return <ChannelView id={tab.id} />;
    case 'file':
      return <FileView project={tab.project} path={tab.path} />;
    case 'livepage':
      return <PageView project={tab.project} path={tab.path} />;
    case 'board':
      return <BoardView project={tab.project} />;
    case 'library':
      return <LibraryView project={tab.project} name={tab.name} />;
    case 'mockups':
      return <MockupsView project={tab.project} name={tab.name} />;
    case 'table':
      // Its project is the path above it, beside which its Tools panel stands (card 1112), where no path is drawn over it.
      return <RecordsView project={tab.project} name={tab.name} trail={!fromOf(tab)} />;
    case 'analytics':
      return <AnalyticsView project={tab.project} name={tab.name} />;
    case 'project':
      return <ProjectHome id={tab.id} />;
    case 'repo':
      return <RepoView project={tab.project} />;
    case 'git':
      return <GitView project={tab.project} />;
    case 'environments':
      return <ProjectEnvironments project={tab.project} />;
    case 'insights':
      return <InsightsView project={tab.project} />;
    case 'instance':
      return <InstanceView id={tab.id} />;
    case 'run':
      return <PipelineRun id={tab.id} />;
    case 'pipelines':
      return <PipelinesView project={tab.project} at={tab.at} />;
    case 'design':
      return <DesignView project={tab.project} />;
    case 'blueprints':
      return <BlueprintsView project={tab.project} />;
    case 'activity':
      return <Activity />;
    case 'metrics':
      return <Metrics />;
    case 'members':
      return <MembersView at={tab.at} />;
    case 'extension':
      return <ExtensionView name={tab.name} />;
    case 'type':
      return <TypePage name={tab.name} />;
    case 'settings':
      return <System />;
    case 'secrets':
      return <Secrets />;
    case 'trash':
      return <TrashView came={tab.came} />;
    case 'profile':
      return <Profile />;
    case 'releases':
      return <Releases />;
    case 'about':
      return <AboutView />;
    case 'api':
      return <ApiPage />;
    case 'inbox':
      return <InboxPage id={tab.id} />;
    case 'topic':
      return <TopicPage id={tab.id} wiki={tab.wiki} />;
    case 'graph':
      return <GraphView />;
    case 'machine':
      return <MachineFile path={tab.path} />;
    case 'form':
      return <FormPage project={tab.project} table={tab.table} form={tab.form} />;
    case 'row':
      return <RowTab project={tab.project} name={tab.name} id={tab.id} />;
    default:
      return <Home at={tabKey(tab)} />;
  }
}

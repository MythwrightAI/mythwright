// A number given as a style is in pixels, said before anything is drawn (`pixels.ts`).
import './pixels.ts';
import { render } from 'preact';
import { App } from './app.tsx';
import { framed } from './desktop.ts';
import { boot, me, showing, tabKey, tabs } from './store.ts';
import { RAIL_KINDS, viewsReady } from './views/tabview.tsx';
import { booted } from './booting.ts';
// What keeps the open tabs, a set for each workspace, says so to the store before anybody enters.
import './tabsof.ts';
// A flow asked to be played in a tab of its own, read before the address bar follows the tab shown.
import './playasked.ts';
// What reads and follows the themes of whoever signs in, which are kept with their account.
import './themed.ts';
// What reads and follows how a time is written for whoever signs in, which is kept with their account.
import './clockkept.ts';
// What reads and follows how what whoever signs in reads looks for them, which is kept with their account.
import './appearancekept.ts';
// What reads and follows each project's environments, which the side panel and an apply go by.
import './envsheld.ts';
// What reads and follows the factory's own stylesheet, worn after every style of the client's.
import './ownstylekept.ts';
import './startscreenkept.ts';
import './toolstabskept.ts';
import './ownemoji.ts';
// What the factory says of its questions: how many choices a block offers, and when one is drawn with a box to find one.
import './decidelimits.ts';
// What follows the turns that make visuals from the first, for the drawer that shows one being made.
import './watching.ts';
import './panefade.ts';
import { sayTitles } from './tips.ts';
import './themes.css';
import './style.css';
import './writer.css';
import './links.css';
import './dialogs.css';
import './forms.css';
import './rowpage.css';
import './docwith.css';
import './keys.css';
import './edges.css';
import './quietwriting.css';
import './context.css';
import './pinpicker.css';
import './themepanel.css';
import './peoplegroups.css';
import './heldby.css';
import './colourpick.css';
import './drawer.css';
import './tree.css';
import './booting.css';
import './graph.css';
import './talked.css';
import './external.css';
import './projectenvs.css';
import './insights.css';
import './telemetry.css';
import './branchpick.css';
import './flags.css';
import './gitpage.css';
import './linediff.css';
import './about.css';
import './cardrows.css';
import './trash.css';
import './clocked.css';
import './appearance.css';
import './inbox.css';
import './reviewed.css';
import './conversed.css';
import './composer.css';
import './table.css';
import './rowschosen.css';
import './machinefile.css';
import './stamps.css';
import './ticks.css';
import './comments.css';
import './sending.css';
import './handle.css';
import './mockups.css';
import './livepage.css';
import './page.css';
import './where.css';
import './grouped.css';
import './foot.css';
import './spacesettings.css';
import './secrets.css';
import './comparing.css';
import './ordered.css';
import './cardtypes.css';
import './holds.css';
import './sits.css';
import './groups.css';
import './agentlist.css';
import './cardable.css';
import './needskey.css';
import './settingsnav.css';
import './agentedit.css';
import './aboutmark.css';
import './council.css';
import './planbar.css';
import './agentspill.css';
import './settingup.css';
import './channeldocs.css';
import './chatabout.css';
import './posted.css';
import './unattached.css';
import './peek.css';
import './layoutblocks.css';
import './designpanel.css';
import './kept.css';
import './repomade.css';
import './archived.css';
import './topic.css';
import './topicpage.css';
import './pagetop.css';
import './pagewhere.css';
import './sametab.css';
import './contents.css';
import './inks.css';
import './topiclive.css';
import './visuals.css';
import './topichistory.css';
import './pictures.css';
import './files.css';
import './cited.css';
import './bookmarks.css';
import './article.css';
import './boxes.css';
import './decide.css';
import './tabsblock.css';
import './prosetables.css';
import './charts.css';
import './mentioned.css';
import './wikis.css';
import './relation.css';
import './daypick.css';
import './direct.css';
import './members.css';
import './agenthistory.css';
import './outlinelinks.css';
import './cardcost.css';
import './cardpath.css';
import './analytics.css';
import './history.css';
import './tryroute.css';
import './cardtabs.css';
import './cardwork.css';
import './cardmembers.css';
import './recordfiles.css';
import './carousel.css';
import './writebox.css';
import './runs.css';
import './jsonview.css';
import './held.css';
import './pipelines.css';
import './design.css';
import './designtogether.css';
import './designbar.css';
import './designlibrary.css';
import './blueprints.css';
import './activity.css';
import './icons.css';
import './pageicons.css';
import './pagecovers.css';
import './heads.css';
import './rowacts.css';
import './widths.css';
import './shaping.css';
import './takenaway.css';
import './keyrevoked.css';
import './head.css';
import './following.css';
import './parts.css';
import './turning.css';
import './code.css';
import './finder.css';
import './tabletools.css';
import './automations.css';
import './connect.css';
import './buttons.css';
import './tints.css';
import './hues.css';
import './palette.css';
import './commands.css';
import './meter.css';
import './extensions.css';
import './types.css';
import './study.css';
// Last, so that what it says of a narrow screen is said over the rest.
import './panelseek.css';
import './searchside.css';
import './viewfind.css';
import './folding.css';
import './slidemark.css';
import './supertabs.css';
import './phone.css';
import './navhint.css';
import './tabstrip.css';
import './receipt.css';
import './notices.css';
import './marked.css';
import './reactions.css';
import './startsearch.css';
import './startscreen.css';
import './privatenote.css';

// In the desktop app the client draws the top of the window, and everything
// else starts below it.
if (framed) document.documentElement.classList.add('framed');
sayTitles();
const root = document.getElementById('app')!;
// What the page says where it could not start, and tries once more by itself first (`index.html`).
const couldNotStart = (window as { couldNotStart?: (said: string) => void }).couldNotStart;
boot()
  // The views of the tabs that show, fetched before the page is drawn, so that each is drawn whole in its first frame
  // (card 1321: the views are parts of their own); none where nobody is signed in, whom the sign-in is drawn for.
  .then(() => (me.value ? viewsReady(tabs.value.filter((tab) => showing.value.has(tabKey(tab))).map((tab) => tab.kind)) : undefined))
  .then(() => {
    render(<App />, root);
    // The first view drawn whole: the start's quiet screen goes (`booting.ts`).
    booted();
    // And then those of every other open tab and of what the rail opens, so that a tab pressed is drawn in the frame it
    // is pressed in (card 961, `tabswitch.mjs`). Signed in later, the sign-in's own tabs are fetched as they are drawn.
    if (me.value) void viewsReady([...tabs.value.map((tab) => tab.kind), ...RAIL_KINDS]);
    // Started: a page that fails to open later is tried again by itself once more.
    try {
      sessionStorage.removeItem('client.started-again');
    } catch {
      /* nothing was kept */
    }
  })
  .catch((err) => {
    // Nothing over what is said of it.
    booted(true);
    const said = `The daemon is not answering: ${err instanceof Error ? err.message : err}.`;
    if (couldNotStart) return couldNotStart(said);
    root.textContent = `${said} Reload to try again.`;
    root.className = 'empty';
  });

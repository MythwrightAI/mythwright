// Settings › Links: whether the factory fetches the small icons of the sites pages link to (card 963), what a page
// a bookmark links to says of itself (cards 967, 1018), and the article of a link opened beside (cards 966, 1019), off for a new factory, turned by whoever manages it, with one sentence
// saying what it sends and to whom.

import { useEffect } from 'preact/hooks';
import { covers } from '../holds.ts';
import { iconsFetched, readIcons, turnIcons } from '../siteicons.ts';
import { attempt, me } from '../store.ts';

export function IconsPanel() {
  const admin = covers(me.value?.principal.scopes ?? [], 'admin');
  useEffect(() => void readIcons(), []);
  return (
    <div class="panel icons-panel" id="settings-links">
      <div class="panel-head">
        <h2>Links</h2>
        <span class="muted grow">what a page shows of the sites it links to</span>
      </div>
      <div class="stack" style="padding:14px">
        <label class="row">
          <input type="checkbox" role="switch" class="switch" checked={iconsFetched.value} disabled={!admin} onChange={(event) => void attempt(() => turnIcons(event.currentTarget.checked))} />
          Fetch sites' icons, bookmarks' cards and articles for links
        </label>
        <p class="faint">
          On, the factory asks a site for its small icon once, the first time a link to it is written into a page or a library's document, by anybody or any blueprint; asks the page a bookmark links to (a paragraph that is only a link) for its headline, summary, picture and the day it was written once, as the bookmark is written; and the page a link leads to once, as somebody first opens it beside a page. That tells the site a link to it is kept here; nothing is asked as pages are viewed, and nothing goes anywhere else. A page that lets itself be framed is shown beside in a frame, which the reader's browser asks the site for, as a tab would.
          {admin ? '' : ' Whoever manages the factory turns it on or off.'}
        </p>
      </div>
    </div>
  );
}

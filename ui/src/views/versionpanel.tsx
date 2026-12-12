// System › Version (card 1116; the owner: "move question mark to a settings group called version which shows all the
// details of the current install"): what the ? at the top right and the About page's Technical tab said of the install,
// in one place. The install itself (version and commit, where it runs, its data folder, the extensions installed and
// what to say in a report) is the About page's Technical part, drawn the same; then what is new in each release, and
// the guides with the Setup Guide and, where whoever built the product wrote one, the way to ask for support.

import { useEffect, useState } from 'preact/hooks';
import { guidesOf, type Told } from '../about.ts';
import { readAbout, showAbout } from '../aboutshown.ts';
import { supportLink } from '../help.ts';
import { needReleases, releases, sawReleases, showRelease } from '../releases.ts';
import { meta, openTab } from '../store.ts';
import { Technical } from './about.tsx';
import type { Told as Meta } from './help.tsx';
import { signs } from './signs.tsx';

/** How many releases are listed before all of them are a press away, as the ? listed them. */
const LISTED = 5;

export function VersionPanel() {
  const [told, setTold] = useState<Told | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    let stale = false;
    readAbout()
      .then((read) => !stale && setTold(read))
      .catch((err: unknown) => !stale && setFailed(err instanceof Error ? err.message : String(err)));
    return () => {
      stale = true;
    };
  }, []);
  // Read as it is shown, not as the page starts (card 1320).
  useEffect(needReleases, []);
  // Shown the list, what is newest is new no longer, as the ? had it.
  useEffect(() => sawReleases(), [releases.value[0]?.title]);
  const guides = guidesOf(told);
  const support = supportLink((meta.value as Meta | null)?.support);
  const all = releases.value;
  return (
    <div class="stack version-panel">
      {failed && <p class="error">{failed}</p>}
      <Technical told={told} listsNews={false} />
      <section class="panel about-part" data-part="news">
        <div class="panel-head">
          <h2>What's new</h2>
        </div>
        {all.length > 0 && (
          <ul class="version-list">
            {all.slice(0, LISTED).map((one) => (
              <li key={one.at}>
                <button type="button" class="ghost version-line" data-release={one.at} onClick={() => showRelease(one.at)}>
                  {one.title}
                </button>
              </li>
            ))}
          </ul>
        )}
        <div class="row">
          <button type="button" class="ghost" onClick={() => showRelease()}>
            View all releases
          </button>
        </div>
      </section>
      <section class="panel about-part" data-part="guides">
        <div class="panel-head">
          <h2>Guides</h2>
        </div>
        <ul class="version-list">
          <li>
            <button type="button" class="ghost version-line" onClick={() => openTab({ kind: 'home' })}>
              <span class="glyph">{signs.guide()}</span> Setup Guide
            </button>
          </li>
          {guides.map((one) => (
            <li key={one.name}>
              <button type="button" class="ghost version-line" data-guide={one.name} onClick={() => showAbout(`docs/${one.name}`)}>
                {one.title}
              </button>
            </li>
          ))}
        </ul>
        {support && (
          <div class="row">
            {/* Opened by the browser as something pressed is, in a tab of its own: the page itself fetches nothing from there. */}
            <button type="button" class="ghost" onClick={() => (support.toLowerCase().startsWith('mailto:') ? window.location.assign(support) : window.open(support, '_blank', 'noopener'))}>
              {signs.out()} Get support or report a problem
            </button>
          </div>
        )}
      </section>
    </div>
  );
}

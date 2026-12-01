// The Design page's Site tab (D7): the project's site, `design/site.json`,
// as a list of pages (each a route, the screen it draws, its title,
// description and social picture, and the table a page with a param draws
// one record of), its navigation and the screen drawn where no page is.
// Every change is checked as the daemon checks it (`designsite.ts`) before
// it is written; what does not check is said in its sentence.
//
// Live preview opens the site as the factory serves it, through a way in
// of its own: its pages drawn from the design as it is now and from the
// records you may read, its forms kept in their tables. Publish writes it
// out as plain files into the project's `site/` and says what is not right.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { api, ApiError } from '../api.ts';
import type { Data } from '../designbound.ts';
import type { Site, SitePage } from '../designsite.ts';
import { checkedSite, paramOf, readSite, SITE_FILE, siteText } from '../designsite.ts';
import { toast } from '../store.ts';

interface SiteProps {
  project: string;
  /** The site's file as the daemon last said it is: none where the project has none. */
  text: string | null;
  /** The project's screens, by name. */
  screens: string[];
  writes: boolean;
}

/** What a site starts as: its first screen at `/`. */
const started = (screens: string[]): Site => ({ lang: 'en', pages: screens.length ? [{ route: '/', screen: screens[0]! }] : [], nav: [] });

/** A page's data: the table it draws one record of, picked by the field its route's param is. */
const boundTo = (table: string, by: string | null): Data => ({ table, filter: {}, sort: null, limit: null, by });

export function SitePanel({ project, text: told, screens, writes }: SiteProps) {
  // What was written here is shown until the daemon says it back, so that one change after another builds on the last.
  const [mine, setMine] = useState<string | null>(null);
  useEffect(() => {
    if (told !== null && told === mine) setMine(null);
  }, [told]);
  const text = mine ?? told;
  const read = text === null ? null : readSite(text, screens);
  const site = read && !('wrong' in read) ? read : null;
  const [refused, setRefused] = useState<string | null>(null);
  const [tables, setTables] = useState<Collection[]>([]);
  const [published, setPublished] = useState<{ folder: string; files: string[]; removed: string[]; notes: string[] } | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [route, setRoute] = useState('');
  const [screen, setScreen] = useState('');
  useEffect(() => {
    let gone = false;
    api.collections(project).then(
      (all) => !gone && setTables(all.filter((one) => one.name !== 'board')),
      () => undefined,
    );
    return () => void (gone = true);
  }, [project]);

  const latest = useRef<Site | null>(site);
  latest.current = site;
  /** The site as it was last written here: what one change after another builds on. */
  const base = (): Site => latest.current ?? site!;
  /** Writes the site changed, checked first as the daemon checks it. */
  const write = async (next: Site) => {
    const checked = checkedSite(JSON.parse(siteText(next)), screens);
    if ('wrong' in checked) return setRefused(checked.wrong);
    setRefused(null);
    latest.current = next;
    setMine(siteText(next));
    try {
      await api.writeFile(project, SITE_FILE, siteText(next));
    } catch (error) {
      setMine(null);
      setRefused(error instanceof ApiError ? error.message : String(error));
    }
  };
  /** A page changed, over the site as it was last written here. */
  const changePage = (at: number, change: (page: SitePage) => SitePage) => {
    const now = latest.current;
    if (now) void write({ ...now, pages: now.pages.map((one, n) => (n === at ? change(one) : one)) });
  };
  const said = (value: string): string | undefined => (value.trim() === '' ? undefined : value);

  const openPreview = async () => {
    try {
      const way = await api.siteWay(project);
      setPreview(way.path);
      window.open(way.path, '_blank', 'noopener');
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    }
  };
  const publish = async () => {
    setBusy(true);
    try {
      setPublished(await api.publishSite(project));
    } catch (error) {
      toast(error instanceof ApiError ? error.message : String(error), true);
    } finally {
      setBusy(false);
    }
  };

  if (text === null || read === null)
    return (
      <section class="panel design-site" aria-label="Site">
        <p class="muted">This project has no site yet: its screens published as pages, each at a route, with breakpoints, forms and pages drawn from its tables.</p>
        {writes && (
          <button type="button" class="primary" disabled={screens.length === 0} onClick={() => void write(started(screens))}>
            Make a site
          </button>
        )}
      </section>
    );
  if (!site)
    return (
      <section class="panel design-site" aria-label="Site">
        <p class="design-wrong" role="alert">
          {(read as { wrong: string }).wrong}
        </p>
      </section>
    );
  const field = (label: string, value: string, set: (value: string) => void, more: { list?: string; wide?: boolean } = {}) => (
    <label class={`site-field${more.wide ? ' site-field-wide' : ''}`}>
      <span class="inspect-label">{label}</span>
      <input aria-label={label} value={value} list={more.list} readOnly={!writes} spellcheck={false} onChange={(event) => set(event.currentTarget.value)} onKeyDown={(event) => event.stopPropagation()} />
    </label>
  );
  return (
    <section class="panel design-site" aria-label="Site">
      <datalist id="site-screens">
        {screens.map((one) => (
          <option key={one} value={one} />
        ))}
      </datalist>
      <datalist id="site-tables">
        {tables.map((one) => (
          <option key={one.name} value={one.name} />
        ))}
      </datalist>
      <div class="panel-head">
        <h2 class="grow">Site</h2>
        <button type="button" onClick={() => void openPreview()}>
          Live preview
        </button>
        {writes && (
          <button type="button" class="primary" disabled={busy} onClick={() => void publish()}>
            Publish
          </button>
        )}
      </div>
      {preview && (
        <p class="site-preview">
          Live at{' '}
          <a class="site-preview-link" href={preview} target="_blank" rel="noopener">
            {`${location.origin}${preview}`}
          </a>
          : forms there are kept in their tables as you.
        </p>
      )}
      {refused && (
        <p class="design-wrong" role="alert">
          {refused}
        </p>
      )}
      <div class="site-about">
        {field('Site title', site.title ?? '', (value) => void write({ ...base(), title: said(value) }))}
        {field('Language', site.lang, (value) => void write({ ...base(), lang: value.trim() || 'en' }))}
        {field('Address', site.url ?? '', (value) => void write({ ...base(), url: said(value) }), { wide: true })}
      </div>
      <h3>Pages</h3>
      <ul class="site-pages">
        {site.pages.map((page, at) => {
          const param = paramOf(page.route);
          return (
            <li key={page.route} class="site-page" data-route={page.route}>
              {field('Route', page.route, (value) => changePage(at, (one) => ({ ...one, route: value.trim() })))}
              {field('Screen', page.screen, (value) => changePage(at, (one) => ({ ...one, screen: value.trim() })), { list: 'site-screens' })}
              {field('Title', page.title ?? '', (value) => changePage(at, (one) => ({ ...one, title: said(value) })))}
              {field('Description', page.description ?? '', (value) => changePage(at, (one) => ({ ...one, description: said(value) })), { wide: true })}
              {field('Social picture', page.image ?? '', (value) => changePage(at, (one) => ({ ...one, image: said(value) })))}
              {field('Table', page.data?.table ?? '', (value) => changePage(at, (one) => ({ ...one, data: value.trim() ? { ...(one.data ?? boundTo(value.trim(), param)), table: value.trim() } : undefined })), { list: 'site-tables' })}
              {page.data && field(param ? `Record by (:${param})` : 'Record by', page.data.by ?? '', (value) => changePage(at, (one) => ({ ...one, data: { ...one.data!, by: value.trim() || null } })))}
              {writes && (
                <button type="button" class="link" aria-label={`Remove the page ${page.route}`} onClick={() => void write({ ...base(), pages: base().pages.filter((_, n) => n !== at) })}>
                  Remove
                </button>
              )}
            </li>
          );
        })}
      </ul>
      {writes && (
        <form
          class="site-add"
          onSubmit={(event) => {
            event.preventDefault();
            const param = paramOf(route.trim());
            const page: SitePage = { route: route.trim(), screen: screen.trim(), ...(param ? { data: boundTo(tables[0]?.name ?? 'posts', param) } : {}) };
            const next = { ...(latest.current ?? site), pages: [...(latest.current ?? site).pages, page] };
            // Cleared as it is taken, not once it is written: what is typed meanwhile is the next page's.
            if (!('wrong' in checkedSite(JSON.parse(siteText(next)), screens))) (setRoute(''), setScreen(''));
            void write(next);
          }}
        >
          {field('New route', route, setRoute)}
          {field('Its screen', screen, setScreen, { list: 'site-screens' })}
          <button type="submit">Add page</button>
        </form>
      )}
      <h3>Navigation</h3>
      <ul class="site-nav-links">
        {site.nav.map((link, at) => (
          <li key={`${link.label}-${at}`}>
            {field('Label', link.label, (value) => void write({ ...base(), nav: base().nav.map((one, n) => (n === at ? { ...one, label: value } : one)) }))}
            {field('Goes to', link.to, (value) => void write({ ...base(), nav: base().nav.map((one, n) => (n === at ? { ...one, to: value.trim() } : one)) }))}
            {writes && (
              <button type="button" class="link" aria-label={`Remove the link ${link.label}`} onClick={() => void write({ ...base(), nav: base().nav.filter((_, n) => n !== at) })}>
                Remove
              </button>
            )}
          </li>
        ))}
      </ul>
      {writes && (
        <button type="button" onClick={() => void write({ ...base(), nav: [...base().nav, { label: 'Home', to: base().pages.find((one) => paramOf(one.route) === null)?.route ?? '/' }] })}>
          Add link
        </button>
      )}
      <div class="site-about">
        {field('Not found', site.notFound ?? '', (value) => void write({ ...base(), notFound: said(value) }), { list: 'site-screens' })}
      </div>
      {published && (
        <div class="site-published" role="status">
          <p>
            Published {published.files.length} files to <code>{published.folder}/</code>
            {published.removed.length ? `, and put ${published.removed.length} from before in the Trash` : ''}.
          </p>
          {published.notes.length > 0 && (
            <ul class="site-notes">
              {published.notes.map((note) => (
                <li key={note}>{note}</li>
              ))}
            </ul>
          )}
        </div>
      )}
    </section>
  );
}

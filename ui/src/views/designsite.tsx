// The Design page's Site tab (D7): the project's site, `design/site.json`,
// as a list of pages (each a route, the screen it draws, its title,
// description and social picture, and the table a page with a param draws
// one record of), its navigation and the screen drawn where no page is.
// Every change is checked as the daemon checks it (`designsite.ts`) before
// it is written; what does not check is said in its sentence.
//
// A page may draw a topic of the factory's, or a wiki (the page and every
// page under it, each at its own address under the route), in a template:
// a component of the library with a slot for the words (`article-page`
// ships). The topic is drawn there by the renderer that draws it here
// (`prosedrawn.ts`, which the daemon runs as it draws the site).
//
// Live preview opens the site as the factory serves it, through a way in
// of its own: its pages drawn from the design as it is now and from the
// records you may read, its forms kept in their tables; each page's Preview
// opens it there. Publish writes it out as plain files into the project's
// `site/` and says what is not right.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { Collection } from '../api.ts';
import { api, ApiError } from '../api.ts';
import type { Data } from '../designbound.ts';
import type { Site, SitePage, Slotted } from '../designsite.ts';
import { checkedSite, paramOf, readSite, SITE_FILE, siteText } from '../designsite.ts';
import { slotsIn } from '../designinstance.ts';
import { toast } from '../store.ts';
import { topics, wantTopics } from '../topicsread.ts';

/** Each component of these, and whether it has a slot: what a page that draws a topic may be drawn in. */
export function slottedOf(names: string[], texts: Record<string, string>): Slotted {
  return names.map((name) => {
    try {
      return [name, slotsIn((JSON.parse(texts[name] ?? '{}') as { root?: unknown }).root).length > 0];
    } catch {
      return [name, false];
    }
  });
}

/** What a page draws: a screen, a topic, or a wiki. */
type Draws = 'screen' | 'topic' | 'wiki';
const DRAWS: { is: Draws; said: string }[] = [
  { is: 'screen', said: 'Screen' },
  { is: 'topic', said: 'Page' },
  { is: 'wiki', said: 'Wiki' },
];
const drawsOf = (page: SitePage): Draws => (page.topic !== undefined ? 'topic' : page.wiki !== undefined ? 'wiki' : 'screen');

interface SiteProps {
  project: string;
  /** The site's file as the daemon last said it is: none where the project has none. */
  text: string | null;
  /** The project's screens, by name. */
  screens: string[];
  /** The project's components, each and whether it has a slot (what a template is): none where they are not read. */
  components?: Slotted | null;
  writes: boolean;
}

/** What a site starts as: its first screen at `/`. */
const started = (screens: string[]): Site => ({ lang: 'en', pages: screens.length ? [{ route: '/', screen: screens[0]! }] : [], nav: [] });

/** A page's data: the table it draws one record of, picked by the field its route's param is. */
const boundTo = (table: string, by: string | null): Data => ({ table, filter: {}, sort: null, limit: null, by });

export function SitePanel({ project, text: told, screens, components = null, writes }: SiteProps) {
  // What was written here is shown until the daemon says it back, so that one change after another builds on the last.
  const [mine, setMine] = useState<string | null>(null);
  // Let go of only once the daemon says back what is written here now: asked of what `mine` is as it is let go of, never
  // of what it was as this was drawn. A change written between the drawing and this (Enter in a field, before the effect
  // ran) was let go of with the one before it, and the next change was built over the file as it was before it: a nav
  // link's Label saved over its Goes to, the link's address lost (train 101, `designtopic.mjs`).
  useEffect(() => {
    if (told !== null) setMine((now) => (now === told ? null : now));
  }, [told]);
  const text = mine ?? told;
  const read = text === null ? null : readSite(text, screens, components);
  const site = read && !('wrong' in read) ? read : null;
  const [refused, setRefused] = useState<string | null>(null);
  const [tables, setTables] = useState<Collection[]>([]);
  const [published, setPublished] = useState<{ folder: string; files: string[]; removed: string[]; notes: string[] } | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [route, setRoute] = useState('');
  const [screen, setScreen] = useState('');
  const [draws, setDraws] = useState<Draws>('screen');
  const templates = (components ?? []).filter(([, slotted]) => slotted).map(([name]) => name);
  // The template a page of words is given where nothing else is said: the one that ships, where the library has it.
  const usual = templates.includes('article-page') ? 'article-page' : templates[0];
  useEffect(wantTopics, []);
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
  // What was last written here, until the daemon says that very text back: whatever is drawn meanwhile (a read of the
  // file from before it, a drawing whose `mine` was let go of) is never what the next change is built over (train 101:
  // a nav link's Label saved over the file from before its Goes to, the link's address lost).
  const wrote = useRef<{ text: string; site: Site } | null>(null);
  if (wrote.current && told === wrote.current.text) wrote.current = null;
  /** The site as it was last written here: what one change after another builds on. */
  const base = (): Site => wrote.current?.site ?? latest.current ?? site!;
  /** Writes the site changed, checked first as the daemon checks it. */
  const write = async (next: Site) => {
    const checked = checkedSite(JSON.parse(siteText(next)), screens, components);
    if ('wrong' in checked) return setRefused(checked.wrong);
    setRefused(null);
    latest.current = next;
    wrote.current = { text: siteText(next), site: next };
    setMine(siteText(next));
    try {
      await api.writeFile(project, SITE_FILE, siteText(next));
    } catch (error) {
      if (wrote.current?.text === siteText(next)) wrote.current = null;
      setMine(null);
      setRefused(error instanceof ApiError ? error.message : String(error));
    }
  };
  /** A page changed, over the site as it was last written here. */
  const changePage = (at: number, change: (page: SitePage) => SitePage) => {
    const now = wrote.current?.site ?? latest.current;
    if (now) void write({ ...now, pages: now.pages.map((one, n) => (n === at ? change(one) : one)) });
  };
  const said = (value: string): string | undefined => (value.trim() === '' ? undefined : value);

  /** Opens the live preview, at the page of `route` where one is said. */
  const openPreview = async (route = '/') => {
    try {
      const way = await api.siteWay(project);
      setPreview(way.path);
      window.open(`${way.path}${route.replace(/^\//, '')}`, '_blank', 'noopener');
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
      <section class="design-site" aria-label="Site">
        {/* As the client's other empty places are: a line of what is not here, one of what it would be, and a quiet
            button sized to its words (the owner, 2026-12-02: a box with a full-width orange button was too much). */}
        <div class="empty design-site-none">
          <strong>No site yet</strong>
          <span>Publish this project's screens as pages, each at its own address, with breakpoints, forms and pages drawn from its tables.</span>
          {writes && (
            <button type="button" disabled={screens.length === 0} title={screens.length === 0 ? 'Make a screen on the canvas first' : undefined} onClick={() => void write(started(screens))}>
              Make a site
            </button>
          )}
        </div>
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
      <datalist id="site-topics">
        {topics.value.map((one) => (
          <option key={one.id} value={one.id} label={one.title} />
        ))}
      </datalist>
      <datalist id="site-templates">
        {templates.map((one) => (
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
          const kind = drawsOf(page);
          const words = page.topic ?? page.wiki ?? '';
          const titled = topics.value.find((one) => one.id === words)?.title;
          return (
            <li key={page.route} class="site-page" data-route={page.route} data-draws={kind}>
              {field('Route', page.route, (value) => changePage(at, (one) => ({ ...one, route: value.trim() })))}
              {kind === 'screen' && field('Screen', page.screen, (value) => changePage(at, (one) => ({ ...one, screen: value.trim() })), { list: 'site-screens' })}
              {kind !== 'screen' && field(kind === 'topic' ? 'Page' : 'Wiki', words, (value) => changePage(at, (one) => ({ ...one, [kind]: value.trim() })), { list: 'site-topics' })}
              {kind !== 'screen' && field('Template', page.template ?? '', (value) => changePage(at, (one) => ({ ...one, template: said(value) })), { list: 'site-templates' })}
              {titled && (
                <span class="site-page-words faint" title={kind === 'wiki' ? 'This page and every page under it, each at its own address under the route' : undefined}>
                  {kind === 'wiki' ? `${titled} and the pages under it` : titled}
                </span>
              )}
              {field('Title', page.title ?? '', (value) => changePage(at, (one) => ({ ...one, title: said(value) })))}
              {field('Description', page.description ?? '', (value) => changePage(at, (one) => ({ ...one, description: said(value) })), { wide: true })}
              {field('Social picture', page.image ?? '', (value) => changePage(at, (one) => ({ ...one, image: said(value) })))}
              {kind === 'screen' && field('Table', page.data?.table ?? '', (value) => changePage(at, (one) => ({ ...one, data: value.trim() ? { ...(one.data ?? boundTo(value.trim(), param)), table: value.trim() } : undefined })), { list: 'site-tables' })}
              {page.data && field(param ? `Record by (:${param})` : 'Record by', page.data.by ?? '', (value) => changePage(at, (one) => ({ ...one, data: { ...one.data!, by: value.trim() || null } })))}
              {param === null && (
                <button type="button" class="link" aria-label={`Preview the page ${page.route}`} onClick={() => void openPreview(page.route)}>
                  Preview
                </button>
              )}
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
            const page: SitePage =
              draws === 'screen'
                ? { route: route.trim(), screen: screen.trim(), ...(param ? { data: boundTo(tables[0]?.name ?? 'posts', param) } : {}) }
                : { route: route.trim(), screen: '', [draws]: screen.trim(), ...(usual ? { template: usual } : {}) };
            const next = { ...(latest.current ?? site), pages: [...(latest.current ?? site).pages, page] };
            // Cleared as it is taken, not once it is written: what is typed meanwhile is the next page's.
            if (!('wrong' in checkedSite(JSON.parse(siteText(next)), screens, components))) (setRoute(''), setScreen(''));
            void write(next);
          }}
        >
          {field('New route', route, setRoute)}
          <label class="site-field">
            <span class="inspect-label">It draws</span>
            <select aria-label="It draws" value={draws} onChange={(event) => setDraws(event.currentTarget.value as Draws)} onKeyDown={(event) => event.stopPropagation()}>
              {DRAWS.map((one) => (
                <option key={one.is} value={one.is}>
                  {one.said}
                </option>
              ))}
            </select>
          </label>
          {field(draws === 'screen' ? 'Its screen' : draws === 'topic' ? 'Its page' : 'Its wiki', screen, setScreen, { list: draws === 'screen' ? 'site-screens' : 'site-topics' })}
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

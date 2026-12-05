// The site an outside link names (card 963), as the factory keeps its icon by: pure, with its cases.

/** The site an outside link names, as the factory keeps its icon by (`kernel::sites`): its host in lowercase, and its
 *  port where it says one; nothing for a link that is not `http://` or `https://`. */
export function siteOf(href: string): string | null {
  const found = /^https?:\/\/([^/?#\s]+)/i.exec(href.trim());
  if (!found) return null;
  const site = found[1]!.toLowerCase();
  return /^[a-z0-9.-]+(:\d{1,5})?$/.test(site) && !site.startsWith('.') && !site.startsWith('-') ? site : null;
}

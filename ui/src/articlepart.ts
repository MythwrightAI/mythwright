// Which article a comment on an article's words is on (card 1272), as the daemon says it (`kernel::onarticle`): the
// part of the page the words are in is `article:` and the key the factory keeps the article by, FNV-1a of 128 bits
// over its address's bytes (`kernel::bookmarks::key_of`), and the address is found again among the page's words.
// Pure, with its cases (`articlepart.test.ts`).

/** What the part of a page names an article by, before its key. */
export const ARTICLE_PART = 'article:';

const MASK = (1n << 128n) - 1n;
const PRIME = 0x0000000001000000000000000000013bn;

/** The key the factory keeps the article at `url` by. */
export function articleKey(url: string): string {
  let hash = 0x6c62272e07bb014262b821756295c58dn;
  for (const byte of new TextEncoder().encode(url)) {
    hash ^= BigInt(byte);
    hash = (hash * PRIME) & MASK;
  }
  return hash.toString(16).padStart(32, '0');
}

/** The part of a page the words of the article at `url` are, as a comment on them says it. */
export const articlePart = (url: string): string => `${ARTICLE_PART}${articleKey(url)}`;

/** Whether a part of a page is an article's words. */
export const isArticlePart = (part: string | undefined): boolean => Boolean(part?.startsWith(ARTICLE_PART));

/** Each `http://` and `https://` address said in `text`, once, in order: up to a space or what closes a link. */
export function addresses(text: string): string[] {
  const found: string[] = [];
  for (const [address] of text.matchAll(/https?:\/\/[^\s)\]><"'`]+/g)) if (!found.includes(address)) found.push(address);
  return found;
}

/** The address said in any of `texts` whose article the part `part` names; none where the page says no such link. */
export function articleOf(texts: (string | null | undefined)[], part: string): string | null {
  if (!isArticlePart(part)) return null;
  for (const text of texts) for (const url of addresses(text ?? '')) if (articlePart(url) === part) return url;
  return null;
}

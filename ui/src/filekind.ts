// What kind of file something attached is, in a word short enough for a
// small square (`views/attaching.tsx`): what its name ends in, else what
// its type says, else File. With its cases in `filekind.test.ts`.

/** Types whose names say nothing a person would read, by the word they are known by. */
const KNOWN: Record<string, string> = {
  'application/pdf': 'PDF',
  'text/plain': 'TXT',
  'text/csv': 'CSV',
  'text/markdown': 'MD',
  'text/html': 'HTML',
  'application/json': 'JSON',
  'application/zip': 'ZIP',
  'application/gzip': 'GZ',
};

/** The word for a file's kind: `PDF`, `TXT`, `MP4`; `File` where neither its name nor its type says. */
export function kindOf(name: string, media: string): string {
  const ending = /\.([A-Za-z0-9]{1,5})$/.exec(name.trim())?.[1];
  if (ending) return ending.toUpperCase();
  const type = media.toLowerCase().split(';')[0]!.trim();
  if (KNOWN[type]) return KNOWN[type];
  const [top, sub] = type.split('/');
  const plain = sub?.replace(/^(x-|vnd\.)/, '') ?? '';
  if (plain && /^[a-z0-9]{1,5}$/.test(plain)) return plain.toUpperCase();
  if (top === 'video') return 'Video';
  if (top === 'audio') return 'Sound';
  if (top === 'image') return 'Image';
  return 'File';
}

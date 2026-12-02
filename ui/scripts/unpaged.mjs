// A table whose view says nothing is read 50 rows a page (`src/paging.ts`).
// A check of a table drawn and read a window at a time as it is scrolled
// turns that off first as a person would for themselves: Rows per page in
// Settings, kept with their account. `cli` is the command line signed in as
// them.
export async function unpaged(url, cli) {
  const key = JSON.parse((await cli('key', 'unpaged', '--json')).stdout).token;
  const kept = await fetch(`${url}/api/appearance`, { method: 'PUT', headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: JSON.stringify({ rows: 'off' }) });
  if (!kept.ok) throw new Error(`Rows per page was not turned off: ${kept.status} ${await kept.text()}`);
}

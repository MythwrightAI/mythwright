// The script the daemon draws a topic onto a page of a site with
// (`src/topicsite.ts` and what it uses, built into one), so that a topic
// is drawn on a site by the client's own renderer of it. The daemon reads
// it as it is built (`design::topical::SCRIPT`), so it is kept in the
// repository beside the crate: the client's build writes it, and
// `topicsite.test.ts` fails while it is not what the build would write.

import { build } from 'esbuild';
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const UI = fileURLToPath(new URL('..', import.meta.url));

/** Where it is kept. */
export const TOPIC_SCRIPT = fileURLToPath(new URL('../../crates/design/drawn/topic.js', import.meta.url));

/** The script as the build makes it: one function, `drawTopic`, and what it uses, run by an engine with no page. */
export async function topicScript(): Promise<string> {
  const made = await build({
    absWorkingDir: UI,
    entryPoints: ['src/topicsite.ts'],
    bundle: true,
    write: false,
    format: 'iife',
    globalName: 'topicSite',
    // What the daemon's engine reads (QuickJS), whatever the browsers do.
    target: 'es2020',
    minifyWhitespace: true,
    legalComments: 'none',
    charset: 'utf8',
    logLevel: 'silent',
    banner: { js: '// Built by the client from ui/src/topicsite.ts (`npm run build`): never changed by hand.' },
    footer: { js: 'function drawTopic(asked) { return topicSite.drawTopic(asked); }' },
  });
  return made.outputFiles[0]!.text;
}

/** Writes it where it is kept, where it is not that already. */
export async function writeTopicScript(): Promise<boolean> {
  const made = await topicScript();
  const kept = await readFile(TOPIC_SCRIPT, 'utf8').catch(() => '');
  if (kept === made) return false;
  await writeFile(TOPIC_SCRIPT, made);
  return true;
}

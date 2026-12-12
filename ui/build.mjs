// Builds the client into dist/.
//
//   node build.mjs           one production build
//   node build.mjs --watch   rebuild on change, for development
//
// The daemon serves dist/ from disk and people have the client open while
// it is rebuilt, so a build replaces the client without taking anything
// from under them, and without the daemon being touched:
//
//   - new files are written beside the old ones (every name carries a hash
//     of its content);
//   - the entry page is replaced last and in one step. That is the moment
//     the new build exists: the daemon sees it and tells open pages, which
//     offer to reload;
//   - the builds before this one stay, so a page still on one of them can
//     fetch the parts it has not loaded yet: those replaced within a week,
//     twenty at most (`scripts/generations.ts`). Older ones are removed;
//   - one build at a time writes and tidies, holding `dist.lock`
//     (`scripts/publishing.ts`): a build beside it would otherwise take
//     away the files it had just written.
import { build, context } from 'esbuild';
import { createHash } from 'node:crypto';
import { access, mkdir, readFile, readdir, realpath, rename, rm, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { RECORD, hashOf, sourcesOf } from './scripts/built.ts';
import { generations, leftovers } from './scripts/generations.ts';
import { LOCK, whileHolding } from './scripts/publishing.ts';
import { built, moduleOf, reserved } from './scripts/iconset.ts';
import { called, differs, drawnIn, named, records, withinPrebuilt } from './scripts/notices.ts';
import { writeTopicScript } from './scripts/topicscript.ts';
import { shipped, threeSaid } from './threeshipped.mjs';

// The icons a table's column can be given are one set, read here and
// never fetched: the client asks for `icons:set` and is handed what of
// the set is built (`scripts/iconset.ts` says what is left out, and why),
// with the set's notice. It is asked for only where an icon is drawn or
// chosen, so it is a part of its own that most pages never load.
const ICONS = 'node_modules/lucide-static';
const PACKAGES = '../extensions';
let iconsBuilt = '';
const icons = {
  name: 'icons',
  setup(b) {
    b.onResolve({ filter: /^icons:set$/ }, () => ({ path: 'set', namespace: 'icons' }));
    b.onLoad({ filter: /.*/, namespace: 'icons' }, async () => {
      const read = (file) => readFile(file, 'utf8');
      // What may not be named is read where the gate reads it. A build
      // that cannot read it offers no icon it could not check.
      const unread = (err) => {
        throw new Error(`the icons are built only where the packages can be read, since an icon that names one is left out, and ${PACKAGES} could not be: ${err.message}`);
      };
      const folders = (await readdir(PACKAGES, { withFileTypes: true }).catch(unread)).filter((entry) => entry.isDirectory()).map((entry) => entry.name);
      const manifests = await Promise.all(folders.map((folder) => read(`${PACKAGES}/${folder}/extension.yaml`).catch(() => '')));
      const names = reserved(folders, manifests, await read(`${PACKAGES}/reserved`).catch(unread));
      const { version } = JSON.parse(await read(`${ICONS}/package.json`));
      const { icons, left } = built(JSON.parse(await read(`${ICONS}/icon-nodes.json`)), JSON.parse(await read(`${ICONS}/tags.json`)), names);
      iconsBuilt = `icons: ${Object.keys(icons).length} of lucide-static ${version}, ${left.length === 0 ? 'none left out' : `left out: ${left.join(', ')}`}`;
      const notice = `The icons a column can be given are Lucide's (lucide-static ${version}), under these terms:\n\n${(await read(`${ICONS}/LICENSE`)).trim()}`;
      return { contents: moduleOf(icons, notice), loader: 'js', watchFiles: [`${ICONS}/icon-nodes.json`, `${ICONS}/tags.json`, `${PACKAGES}/reserved`] };
    });
  },
};

// The diagram library (mermaid) lays diagrams out with ELK where asked, a
// library under the EPL or the GPL, which `about.toml` does not accept: it
// is never built in. What the diagram library loads of it is this, which
// says so: a diagram that asks for that layout is its code with that line
// under it, and every other is laid out by dagre (`diagramSettings`).
const withoutElk = {
  name: 'without-elk',
  setup(b) {
    b.onResolve({ filter: /^elkjs(\/|$)/ }, () => ({ path: 'elk', namespace: 'without-elk' }));
    b.onLoad({ filter: /.*/, namespace: 'without-elk' }, () => ({
      contents: `export default class { constructor() { throw new Error('The ELK layout is not in this client: take "layout: elk" (or "-elk") out of the diagram and it is laid out by the usual one.'); } }`,
      loader: 'js',
    }));
  },
};

const watch = process.argv.includes('--watch');

// A script run as a worker (`import code from 'worker:./graphwork.ts'`) is
// built on its own, as one script, and handed to what imports it as its
// text, which makes it a worker from a blob: nothing is fetched for it, it
// is always the build of the page that starts it, and it needs no name of
// its own among the files served. What it was built from is noted with
// what the page was (`workerInputs`), so a check knows it was built.
const workerInputs = new Set();
const workers = {
  name: 'workers',
  setup(b) {
    b.onResolve({ filter: /^worker:/ }, (args) => ({ path: join(args.resolveDir, args.path.slice('worker:'.length)), namespace: 'worker' }));
    b.onLoad({ filter: /.*/, namespace: 'worker' }, async (args) => {
      const made = await build({ entryPoints: [args.path], bundle: true, write: false, format: 'iife', target: 'es2022', minify: !watch, metafile: true, logLevel: 'silent' });
      const inputs = Object.keys(made.metafile.inputs);
      for (const input of inputs) workerInputs.add(input);
      return { contents: `export default ${JSON.stringify(made.outputFiles[0].text)};`, loader: 'js', watchFiles: inputs.map((input) => resolve(input)) };
    });
  },
};

const options = {
  plugins: [icons, withoutElk, workers],
  entryPoints: { app: 'src/main.tsx' },
  outdir: 'dist/assets',
  bundle: true,
  format: 'esm',
  // The editor and the Reference are large and not needed to start:
  // they are split out and loaded when first opened.
  splitting: true,
  // Hashed in development too: these files are served as never changing.
  entryNames: '[name]-[hash]',
  chunkNames: 'chunk-[hash]',
  assetNames: '[name]-[hash]',
  minify: !watch,
  sourcemap: watch ? 'inline' : false,
  target: 'es2022',
  jsx: 'automatic',
  jsxImportSource: 'preact',
  // The insights example's contracts, each its text: what a project's Insights starts a table from (card 864).
  loader: { '.toml': 'text' },
  logLevel: 'info',
  metafile: true,
  // The files are written here, not by esbuild: when it rebuilds, esbuild
  // removes what its previous build wrote, which is exactly what a page
  // still on that build needs.
  write: false,
};

/**
 * Writes a file so that a reader sees the old one or the new one, never
 * half. The name it is written under first is this build's alone: two
 * builds writing one name at once would each rename the other's half.
 */
async function replace(path, content) {
  const aside = `${path}.${process.pid}.new`;
  await writeFile(aside, content);
  await rename(aside, path);
}

/**
 * Makes what esbuild just built the client the daemon serves, holding the
 * lock on dist/ throughout. The lock is beside the folder that is written,
 * wherever that is: a dist/ that is a link to another is that one.
 */
const publish = async (result) => {
  const lock = join(dirname(await realpath('dist')), LOCK);
  return whileHolding(lock, () => published(result));
};

async function published({ metafile, outputFiles }) {
  // A name carries the hash of its content, so a file already there is
  // already right.
  await Promise.all(
    outputFiles.map((file) =>
      access(file.path).then(
        () => {},
        () => replace(file.path, file.contents),
      ),
    ),
  );
  const outputs = Object.entries(metafile.outputs);
  const [entry, made] = outputs.find(([, output]) => output.entryPoint === 'src/main.tsx') ?? [];
  if (!entry || !made.cssBundle) throw new Error('the build has no entry script or no stylesheet');
  const served = (path) => path.replace(/^dist\//, '');
  const files = outputs.map(([path]) => served(path)).sort();
  // The names carry the content's hashes, so this changes exactly when
  // something the browser would load does.
  const id = createHash('sha256').update(files.join('\n')).digest('hex').slice(0, 12);

  const before = await readFile('dist/builds.json', 'utf8')
    .then((text) => JSON.parse(text))
    .catch(() => []);
  const kept = generations(Array.isArray(before) ? before : [], { id, at: Date.now(), files });
  await replace('dist/builds.json', JSON.stringify(kept));

  // The parts the entry imports before it runs, however deep: asked for beside it (card 1321), not once it is read.
  const eager = new Set();
  const reach = (path) => {
    for (const one of metafile.outputs[path]?.imports ?? [])
      if (one.kind === 'import-statement' && !eager.has(one.path) && metafile.outputs[one.path]) {
        eager.add(one.path);
        reach(one.path);
      }
  };
  reach(entry);
  const preloads = [...eager].sort().map((path) => `<link rel="modulepreload" href="/${served(path)}" data-opens />`).join('\n    ');
  const template = await readFile('index.html', 'utf8');
  const html = template
    .replace('%PRELOADS%', preloads)
    .replace('%APP_JS%', `/${served(entry)}`)
    .replace('%APP_CSS%', `/${served(made.cssBundle)}`)
    .replace('%BUILD%', id)
    .replace('%LIVE%', watch ? 'yes' : 'no');
  await replace('dist/index.html', html);
  // What it was built from, after the page that loads it: a check holds
  // the files beside it to this before it reads a page (`scripts/built.ts`).
  const sources = sourcesOf([...Object.keys(metafile.inputs), ...workerInputs]);
  const read = await Promise.all(sources.map((path) => readFile(path).then(hashOf)));
  await replace(RECORD, JSON.stringify({ id, files: Object.fromEntries(sources.map((path, at) => [path, read[at]])) }));

  const present = (await readdir('dist/assets')).map((name) => `assets/${name}`);
  await Promise.all(leftovers(kept, present).map((file) => rm(`dist/${file}`, { force: true })));
  return id;
}

// What a view shown in a channel may draw with. A view reaches nothing
// over the network, so what it is given is served from here, under a name
// that does not change: the pages that use it are written by other hands.
const CHARTS = 'node_modules/chart.js';

// The decoders of compressed glTF that three ships, served beside the
// client for the model viewer (`src/model/drawing.ts`), which reads them
// from here and runs each in a worker: nothing of a model is fetched from
// anywhere else. Meshopt's is a module, built into the viewer's part. Read
// by no bundler, they are said in the notices here (`decodersSaid`).
const THREE = 'node_modules/three';
const DECODERS = [
  { to: 'draco', from: 'examples/jsm/libs/draco/gltf', files: ['draco_wasm_wrapper.js', 'draco_decoder.wasm'], notice: 'examples/jsm/libs/draco/README.md' },
  { to: 'basis', from: 'examples/jsm/libs/basis', files: ['basis_transcoder.js', 'basis_transcoder.wasm'], notice: 'examples/jsm/libs/basis/README.md' },
];

/**
 * What three says of the decoders it carries besides its own licence:
 * Draco's and Basis Universal's are under the Apache License 2.0 (whose
 * text is in the notices, for the packages under it), as each one's README
 * says; meshoptimizer's under the MIT licence, as its file's head says.
 */
async function decodersSaid() {
  const { version } = JSON.parse(await readFile(`${THREE}/package.json`, 'utf8'));
  const said = (file, text) => ['%%besides%% ' + file, `%%library%% three ${version}`, '%%text%%', text.trim(), '%%end%%'].join('\n') + '\n';
  const meshopt = 'examples/jsm/libs/meshopt_decoder.module.js';
  const lines = (await readFile(`${THREE}/${meshopt}`, 'utf8')).split('\n');
  const head = lines.slice(0, lines.findIndex((line) => !line.startsWith('//'))).join('\n');
  return [...(await Promise.all(DECODERS.map(async ({ notice }) => said(notice, await readFile(`${THREE}/${notice}`, 'utf8'))))), said(meshopt, head)].join('');
}

// Whose work is in what is served, by the folder of each package: what the
// bundler took a file of that is in what it wrote, and the two this build
// puts there itself, one as its authors built it and one read by the
// plugin above. A third thing served that the bundler does not read is
// named here, or it is handed on with no notice.
const bundled = async (metafile) => [...new Set([...drawnIn(metafile), ...(await withinPrebuilt(CHARTS)), ICONS])].sort();

// Asked by `cargo xtask notices`: the notice of each of those, written out
// for it to read. Nothing is built into dist/ and nothing is served anew.
if (process.argv.includes('--notices')) {
  const result = await build({ ...options, logLevel: 'silent' });
  const folders = await bundled(result.metafile);
  // three's own files served to a page's frame, and whose work besides three's is among them (`threeshipped.mjs`).
  const three = folders.includes(THREE) ? (await decodersSaid()) + (await threeSaid()) : '';
  const said = (await records(folders, await readFile('../about.toml', 'utf8'))) + three;
  // All of it is handed over before this ends: what reads it reads a pipe.
  await new Promise((written) => process.stdout.write(said, written));
  process.exit(0);
}

await mkdir('dist/lib', { recursive: true });
await replace('dist/lib/chart.js', await readFile(`${CHARTS}/dist/chart.umd.min.js`));
for (const { to, from, files } of DECODERS) {
  await mkdir(`dist/lib/${to}`, { recursive: true });
  for (const file of files) await replace(`dist/lib/${to}/${file}`, await readFile(`${THREE}/${from}/${file}`));
}

// three as its authors built it, and its addons, for a page's frame to import (`threeshipped.mjs`; card 910).
// Each put in place as the rest are (`replace`), and what a three before had and this has not taken away after.
const threeFiles = (await shipped()).files;
for (const { from, to } of threeFiles) {
  await mkdir(dirname(`dist/_app/three/${to}`), { recursive: true });
  await replace(`dist/_app/three/${to}`, await readFile(`${THREE}/${from}`));
}
await replace('dist/_app/three/LICENSE', await readFile(`${THREE}/LICENSE`));
// Whose work besides three's is among them, for an exported site to carry beside them (card 910, C9).
const besides = (await threeSaid(THREE, threeFiles))
  .replace(/^%%besides%% (.*)$/gm, '== $1')
  .replace(/^%%(library|text|end)%%.*\n/gm, '');
await replace('dist/_app/three/NOTICES.txt', `What three carries besides its own work (LICENSE), as each says it:\n\n${besides}`);
const threeWanted = new Set([...threeFiles.map(({ to }) => to), 'LICENSE', 'NOTICES.txt']);
for (const entry of await readdir('dist/_app/three', { recursive: true, withFileTypes: true })) {
  const path = join(entry.parentPath ?? entry.path, entry.name).replace(/^dist\/_app\/three\//, '');
  if (entry.isFile() && !threeWanted.has(path)) await rm(`dist/_app/three/${path}`, { force: true });
}

// The viewer a site draws a model block in (card 910, C8): the client's drawing part built a second time, with three
// left to the page's import map, which names it beside it (`_app/three/`): an import of `three/examples/jsm/` is
// written as the map names it, `three/addons/`. No decoder is handed in (`src/model/site.ts`), so it makes no worker.
const threeBeside = {
  name: 'three-beside',
  setup: (b) => b.onResolve({ filter: /^three(\/.*)?$/ }, (args) => ({ path: args.path.replace(/^three\/examples\/jsm\//, 'three/addons/'), external: true })),
};
await mkdir('dist/_app/model', { recursive: true });
const viewer = await build({ entryPoints: ['src/model/site.ts'], bundle: true, write: false, format: 'esm', target: 'es2022', minify: !watch, plugins: [threeBeside], logLevel: 'silent' });
await replace('dist/_app/model/viewer.js', viewer.outputFiles[0].contents);
await replace('dist/_app/model/index.html', await readFile('src/model/site.html'));

await mkdir('dist/assets', { recursive: true });
if (watch) {
  const ctx = await context({
    ...options,
    plugins: [
      icons,
      withoutElk,
      workers,
      {
        name: 'publish',
        setup: (b) =>
          b.onEnd((result) => {
            // A build that failed leaves the last good one being served.
            if (result.errors.length > 0 || !result.metafile) return;
            return publish(result).then(
              (id) => console.log(`client ${id}; open pages reload`),
              (err) => console.error(`could not publish the build: ${err.message}`),
            );
          }),
      },
    ],
  });
  await ctx.watch();
} else {
  const result = await build(options);
  // How the client's check builds: a package that is in what was built and
  // not in the notices a package of the product carries fails it, before
  // anything is served.
  if (process.argv.includes('--held')) {
    const drawn = await Promise.all((await bundled(result.metafile)).map(called));
    const wrong = differs(drawn.sort(), named(await readFile('../THIRD-PARTY-NOTICES.md', 'utf8').catch(() => '')));
    if (wrong) {
      console.error(wrong);
      process.exit(1);
    }
  }
  const id = await publish(result);
  // The daemon draws a topic on a site with the client's renderer: what it reads of it is written beside its crate.
  if (await writeTopicScript()) console.log('the script a site draws a topic with was written again (crates/design/drawn/topic.js): commit it');
  const sizes = Object.entries(result.metafile.outputs)
    .filter(([name]) => name.endsWith('.js') || name.endsWith('.css'))
    .map(([name, out]) => `${name.replace('dist/assets/', '')} ${(out.bytes / 1024).toFixed(0)}kB`);
  console.log(`client ${id}  ${sizes.join('  ')}`);
  if (iconsBuilt) console.log(iconsBuilt);
}

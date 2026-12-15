// Puts the interface into web/, from where tauri.conf.json packs it into the app.
// Runs by itself before every `tauri build` (beforeBuildCommand).
//
// The interface is built in the web repository (Ilya-spein/langflow):
//   FLUENVO_SHELL_DIR=<this folder> npm run build:app
// and is taken from FLUENVO_WEB_DIST, or from ../langflow/build-app next to this folder.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const from = path.resolve(process.env.FLUENVO_WEB_DIST || path.join(root, '../langflow/build-app'));
const to = path.join(root, 'web');
const fail = (message) => {
  console.error(`[web] ${message}`);
  process.exit(1);
};

if (!fs.existsSync(path.join(from, 'index.html')) || !fs.existsSync(path.join(from, 'app-build.json'))) {
  fail(`no interface in ${from}. Run "npm run build:app" in the web repository, or set FLUENVO_WEB_DIST.`);
}
// The page tells the server its version; a page from another release must not get in.
const { version, commit } = JSON.parse(fs.readFileSync(path.join(from, 'app-build.json'), 'utf8'));
const own = fs.readFileSync(path.join(root, 'src-tauri/Cargo.toml'), 'utf8').match(/^version = "(.+)"/m)[1];
if (version !== own) fail(`the interface was built for ${version}, but the app is ${own}. Rebuild it.`);

fs.rmSync(to, { recursive: true, force: true });
fs.cpSync(from, to, { recursive: true });
console.log(`[web] interface ${version}, commit ${commit || 'unknown'}, from ${from}`);

// Builds the `bountylab` CLI and stages it for Tauri's externalBin
// bundling as binaries/bountylab-<target-triple>.exe, so the installer
// ships the CLI next to the app (and the NSIS hook can put it on PATH).
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';

const appDir = process.cwd(); // launcher/app
const launcherDir = join(appDir, '..'); // launcher/

const versionOutput = execFileSync('rustc', ['-vV'], { encoding: 'utf8' });
const host = versionOutput
  .split('\n')
  .find((line) => line.startsWith('host:'))
  ?.slice('host:'.length)
  .trim();
if (!host) {
  console.error('bundle-cli: could not determine the rustc host triple');
  process.exit(1);
}

console.log(`bundle-cli: building bountylab-cli for ${host}…`);
execFileSync('cargo', ['build', '--release', '-p', 'bountylab-cli'], {
  cwd: launcherDir,
  stdio: 'inherit'
});

const ext = host.includes('windows') ? '.exe' : '';
const source = join(launcherDir, 'target', 'release', `bountylab${ext}`);
const destDir = join(appDir, 'src-tauri', 'binaries');
const dest = join(destDir, `bountylab-${host}${ext}`);
mkdirSync(destDir, { recursive: true });
copyFileSync(source, dest);
console.log(`bundle-cli: staged ${dest}`);

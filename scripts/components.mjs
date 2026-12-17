import { execFileSync } from 'node:child_process';
import { dirname } from 'node:path';

// Cargo is the source of truth for revisions and checkout locations. Never
// assume sibling repos, Cargo home, or a particular Git checkout hash.
export function componentRoots() {
  const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version', '1'], {
    encoding: 'utf8', maxBuffer: 16 * 1024 * 1024,
  }));
  const roots = {};
  for (const name of ['radio-comms', 'morse-decoder']) {
    const packages = metadata.packages.filter(p => p.name === name);
    if (packages.length !== 1) throw new Error(`Expected exactly one ${name} dependency`);
    roots[name] = dirname(packages[0].manifest_path);
  }
  return roots;
}

import { spawnSync } from 'node:child_process';
import { readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { componentRoots } from './components.mjs';

const directories = ['tests', ...Object.values(componentRoots()).map(root => resolve(root, 'tests'))];
const files = [];
for (const directory of directories)
  for (const file of await readdir(directory))
    if (file.endsWith('.test.mjs')) files.push(resolve(directory, file));
const result = spawnSync(process.execPath, ['--test', ...files], { stdio: 'inherit' });
if (result.error) throw result.error;
process.exitCode = result.status ?? 1;

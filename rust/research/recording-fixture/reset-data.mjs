import { mkdirSync, rmSync } from 'node:fs';
import { resolve } from 'node:path';

const expected = process.env.WIGOLO_RECORD_DATA_DIR;
const actual = process.env.WIGOLO_DATA_DIR;
if (!expected || !actual || resolve(actual) !== resolve(expected)) {
  throw new Error('Refusing to reset data outside the explicitly isolated recording directory');
}

rmSync(resolve(actual), { recursive: true, force: true });
mkdirSync(resolve(actual), { recursive: true });

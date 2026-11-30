import { strict as assert } from 'node:assert';
import { initDatabase, closeDatabase } from '../../../dist/cache/db.js';
import { SqliteVecStore } from '../../../dist/cache/sqlite-vec-store.js';

const [mode, dbPath] = process.argv.slice(2);
assert.ok(mode === 'seed' || mode === 'verify', 'mode must be seed or verify');
assert.ok(dbPath, 'database path is required');

const db = initDatabase(dbPath);
const store = new SqliteVecStore(db);

if (mode === 'seed') {
  db.prepare(
    `INSERT INTO url_cache (url, normalized_url, title, markdown, fetched_at)
     VALUES (?, ?, ?, ?, ?)`,
  ).run(
    'https://synthetic.invalid/typescript-fts',
    'https://synthetic.invalid/typescript-fts',
    'TypeScript FTS spike',
    'typescriptspike sqlite vector interoperability',
    '2026-01-01T00:00:00.000Z',
  );
  const vector = new Float32Array(384);
  vector[0] = 1;
  await store.upsert([{
    id: 'ts-seed',
    vector,
    metadata: {
      url: 'https://synthetic.invalid/typescript',
      contentHash: 'typescript-hash',
      modelId: 'BGE-small-en-v1.5',
      extra: { origin: 'typescript-spike' },
    },
  }]);
  console.log('Node wrote ts-seed');
} else {
  const query = new Float32Array(384);
  query[1] = 1;
  const results = await store.search(query, 10);
  const rustRecord = results.find((result) => result.id === 'rust-write');
  assert.ok(rustRecord, 'Node could not query the Rust vector');
  assert.equal(rustRecord.metadata.url, 'https://synthetic.invalid/rust');
  assert.equal(rustRecord.metadata.contentHash, 'synthetic-hash');
  assert.equal(rustRecord.metadata.modelId, 'BGE-small-en-v1.5');
  assert.equal(rustRecord.metadata.extra?.origin, 'rust-spike');
  const ftsRow = db.prepare(
    `SELECT title FROM url_cache_fts
     WHERE url_cache_fts MATCH 'rustspike'`,
  ).get();
  assert.equal(ftsRow?.title, 'Rust FTS spike');
  console.log(`Node read Rust vector (${rustRecord.id}, score=${rustRecord.score})`);
}

closeDatabase();

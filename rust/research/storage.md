# SQLite and vector-store feasibility

Status: a narrow TypeScript-to-Rust-to-TypeScript round-trip passed on Windows
using rusqlite and the same sqlite-vec version as the current runtime. This is
not yet proof for existing user databases, earlier schemas, rollback or other
targets.

## Current database contract

`src/cache/db.ts` opens the cache database with better-sqlite3, enables WAL,
`synchronous=NORMAL` and foreign keys, and loads sqlite-vec 0.1.9. If the
extension cannot load, ordinary cache/FTS flows continue while vector search
is disabled. The inline schema includes `url_cache` and its external-content
FTS5 table/triggers; additional migrations are registered in
`src/cache/migrations/runner.ts`.

The vector migration creates a `vec0` table with 384-float embeddings, an
integer-rowid-to-external-ID map and metadata rows. `SqliteVecStore` performs
upserts transactionally, stores model ID/content hash/URL/extra metadata, ranks
by L2 distance mapped to `1 / (1 + distance)`, and post-filters metadata. The
filtered KNN path widens its candidate window up to 4096 before an exact scan.
See `src/cache/db.ts:106-165, 219-245`,
`src/cache/migrations/runner.ts:18-38, 183-214, 313-372`, and
`src/cache/sqlite-vec-store.ts:10-42, 63-112, 121-174, 218-285`.

## Rust candidate and executable evidence

The repository pins npm sqlite-vec 0.1.9 in `package-lock.json`. The matching
[Rust crate 0.1.9](https://crates.io/api/v1/crates/sqlite-vec/0.1.9) is
MIT/Apache-2.0 and exposes the extension entry point; its official
[Rust integration guide](https://alexgarcia.xyz/sqlite-vec/rust.html) documents
embedding the C source and linking it with rusqlite. Registering the extension
uses a small unsafe FFI call, which must remain isolated with a reviewed safety
invariant. The spike resolves rusqlite 0.40.2 with `bundled` SQLite and
sqlite-vec 0.1.9.

On Windows, `rust/research/sqlite-spike/` passed this synthetic round-trip:

1. The TypeScript runtime created the normal schema/migrations and wrote an
   FTS row plus a 384-float vector.
2. Rust opened that database, confirmed WAL mode, queried the TypeScript FTS
   row and exact vector distance, then wrote its own vector, metadata and FTS
   row in a transaction.
3. TypeScript reopened the database, queried the Rust vector through
   `SqliteVecStore` (score 1 for an exact match), verified its metadata, and
   found the Rust-created FTS row.

This proves basic compatibility for a fresh database and these exact crate
versions on this Windows target. It does not prove that existing user data,
older migrations, WAL recovery, concurrent access, rollback, all metadata or
other platform builds are safe.

## Remaining acceptance tests

Use synthetic copies only. Cross-open representative databases produced by
released TypeScript versions; verify all migrations and FTS triggers are
idempotent; test Node -> Rust -> Node and Rust -> Node -> Rust writes; compare
vector bytes/metadata/search ordering; exercise WAL recovery, locks,
transactions, file permissions and rollback. Validate every required target
and test behavior when sqlite-vec is unavailable. Do not recalculate or silently
discard embeddings.

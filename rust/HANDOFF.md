# Migration handoff

## Current state

The approved plan has started with decisions, feasibility evidence and the
original baseline. Read [MAP.md](MAP.md) and its ADR index first.

No unit has been bridged, ported, gated, wired or enabled. The original remains
the only application implementation. Runtime fallback is therefore entirely
original; no replay-derived fallback percentage has been measured.

The SDKs, adapters, runtime source and dependency manifests are unchanged.

## Commands and evidence

| Command | Result |
| --- | --- |
| `rust-anything analyze . --whole-app --json` | Passed; 94 units, 2 blocked, 15 keep, no parse errors |
| `rust-anything analyze src\util --json` | Passed; redact-url.ts is one ready leaf with one bridgeable export |
| `npm test -- tests\unit\util\redact-url.test.ts tests\unit\instructions.test.ts tests\unit\instructions-v3.test.ts tests\unit\server\instructions.test.ts tests\integration\instructions-v3.test.ts` before restore | Failed because Vitest was not installed |
| `npm ci --no-audit --no-fund` with `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1` | Passed; restored locked dependencies without deliberately installing browser assets |
| Same targeted test command after restore | Passed; 5 files, 88 tests |
| `npm run lint` | Passed |
| `npm run build` | Passed |
| `npm run test:unit` | Passed; 672 files, 8,599 passed, 29 skipped and 7 todo |
| `npm test -- tests\integration\daemon-mode.test.ts tests\e2e\mcp-startup.test.ts` | Passed; 2 files, 16 tests |
| `npm --prefix sdks\typescript test -- tests\client.unit.test.ts tests\local.unit.test.ts` | Passed; 28 tests |
| `npm --prefix sdks\typescript test -- tests\runtime-drift.test.ts` with an isolated home | Passed; 31 tests; compared SDK manifest with local daemon OpenAPI |
| `& .\sdks\python\.venv\Scripts\python.exe -m pytest sdks\python\tests\test_unit_async.py sdks\python\tests\test_unit_env_and_surface.py sdks\python\tests\test_unit_local.py sdks\python\tests\test_unit_transport.py -q` | Passed; 47 tests. The venv is ignored by Git. |
| `& .\sdks\python\.venv\Scripts\python.exe -m pytest sdks\python\tests\test_runtime_drift.py -q` with an isolated home | Failed at fixture setup: 2 passed, 3 errors; child `serve` failed to bind on Windows (`listen UNKNOWN: unknown error 127.0.0.1:<port>`) |
| `cargo build --manifest-path rust\research\browser-spike\Cargo.toml` | Passed; ferridriver 0.8.1 compiled on Windows |
| `cargo run --manifest-path rust\research\browser-spike\Cargo.toml -- chromium "$env:LOCALAPPDATA\ms-playwright\chromium-1223\chrome-win64\chrome.exe"` | Passed; hydration, fill, click, PNG screenshot and close; 5,980 PNG bytes |
| `cargo build --manifest-path rust\research\sqlite-spike\Cargo.toml` | Passed; rusqlite 0.40.2 and sqlite-vec 0.1.9 compiled |
| `cargo fmt --manifest-path rust\research\sqlite-spike\Cargo.toml -- --check` and `cargo clippy --manifest-path rust\research\sqlite-spike\Cargo.toml --all-targets -- -D warnings` | Passed |
| Node seed -> `cargo run --manifest-path rust\research\sqlite-spike\Cargo.toml -- <synthetic-db>` -> Node verify | Passed; cross-runtime 384-float vector metadata, FTS5 and WAL checks |
| Local-only `rust-anything app record` from `rust\research\recording-fixture` | Passed; CLI `--help` and MCP stdio initialize/tools-list recorded, no traps or wildcard fields |
| Local-only `rust-anything app record --http` from the same fixture | Passed; GET `/health` and `/openapi.json` recorded, no outbound effects |
| `rust-anything app replay .` with CLI settings, then HTTP settings from `rust\app-cases` | Passed; 2/2 CLI+stdio and 2/2 HTTP cases |
| `rust-anything doctor` | CLI/MCP endpoint, Cargo and Node usable; reports optional runtimes and other editors' setup missing; not a migration gate |

The npm commands report an existing unknown project-config warning for
`onnxruntime-node-install-cuda`. No config change was made to suppress it.
Build output is generated under ignored `dist`.

Full SDK suites, the full documented-example/trap recording, profile and unit
gate have not run. The local-only app recording covers only four cases; it
intentionally omits external examples and semantic traps. `rust/app-cases/`
contains separate CLI and HTTP settings: `rust-anything.json` is currently the
HTTP config; use `rust-anything-cli.json` as the canonical settings file to
replay CLI/stdio, and `rust-anything-http.json` to restore HTTP mode. Both
2/2 replays passed with isolated temporary `WIGOLO_DATA_DIR`,
`WIGOLO_RECORD_DATA_DIR` and `WIGOLO_CONFIG_PATH`. The copied
`reset-data.mjs` refuses to run unless the data and explicit allow-path match.
To replay from the repo root, copy the selected snapshot over
`rust/app-cases/rust-anything.json`, run `rust-anything app replay .`, then
restore the HTTP snapshot. The local-only inputs and docs are in
`research/recording-fixture/`.

The Python SDK runtime-drift test is blocked by its child server's Windows bind
failure; this does not change application code. The SDK integration suite also
contains live `example.com` and search calls, and its shared fixture copies
models from the user home, so it was not run under the synthetic/no-real-data
baseline constraint. The browser spike build and its minimal Chromium smoke
passed, but do not cover proxy/session/download/cancellation parity or other
targets. This environment has a cached Chromium executable only; Firefox and
WebKit binaries are absent. These targeted results do not establish a complete
application baseline.

## Blockers and next work

1. [Browser evidence](research/browser-backends.md): ferridriver 0.8.1 compiled
   and passed its minimal Chromium smoke, but its docs mark WebKit macOS-only
   and Firefox BiDi downloads unsupported. Full wigolo parity is unproven;
   preserve all required engines or block cutover.
2. [MCP transport evidence](research/mcp-transports.md): rmcp 3.12.0 documents
   stdio and Streamable HTTP; its `client-side-sse` feature is not server SSE.
   The existing legacy SSE endpoints need a tested adapter or equivalent before
   migration.
3. [Model evidence](research/models.md): fastembed supports the BGE embedding
   model, but exact outputs are unproved; its listed rerankers do not include
   the default MiniLM. Exact model outputs and the extraction/PDF spike remain
   open; keep dependent search units blocked.
4. [Storage evidence](research/storage.md): fresh synthetic Node -> Rust ->
   Node vector/FTS round-trip passed on Windows with sqlite-vec 0.1.9; older
   schemas, rollback, concurrent WAL and other targets remain unverified.
5. [Extraction evidence](research/extraction.md): routed/site-specific behavior
   and UTF-16 slicing prevent treating an HTML-to-Markdown crate as a drop-in.
   No extraction/PDF parity spike has run.
6. Expand the local-only four-case app recording without running the live
   documentation examples or using user data; do not loosen recorded checks.
7. Complete P1 baseline and hybrid front door before the pilot.
8. First unit remains redactUrl, temporary `scaffold` end state. Its narrow
   bridge arrangement still needs confirmation against the grouped root
   analyzer ID. No permission to move on to another port has been exercised.

Use the rust-anything skill in a new session. Refresh the generated PORT_MAP
and compare it with MAP before claiming a unit.

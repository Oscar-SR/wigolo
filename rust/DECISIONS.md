# Rust migration decisions

Accepted decisions from the migration interview and approved implementation
plan. These are requirements, not claims that the chosen replacements have
already passed compatibility tests. Supersede an ADR with a new numbered ADR;
do not rewrite an old decision to disguise a behavior change.

## ADR-001: Runtime scope

Status: accepted (2026-11-30)

Context: wigolo includes a TypeScript runtime, a site, two SDKs and four framework
adapters.

Decision: rewrite the entire runtime and terminal UI in Rust. Keep the site,
documentation, TypeScript/Python SDKs and LangChain/CrewAI/LlamaIndex/Vercel
adapters in their existing languages.

Consequences: retained client packages and development tools are not evidence
of an incomplete runtime port. They must continue to work with the Rust engine.

## ADR-002: Behavioral equivalence

Status: accepted (2026-11-30)

Context: changing language can change errors, ordering, numeric behavior,
Unicode indexing, model scores and persistence.

Decision: preserve functionality, CLI, protocols, configuration and data
formats. Preserve errors, order and offsets unless an explicit exception is
approved. Start with no float tolerance or accepted differences. Normalize only
specific noise after inspection and approval. Port bugs faithfully first.

Consequences: similar extraction quality or ranking is not proof of parity.
Do not weaken recordings, tests or gates to make a port pass. The JS-plugin
removal and TUI visual differences below are the deliberate exceptions.

## ADR-003: Incremental cutover

Status: accepted (2026-11-30)

Context: the analyzer groups much of the runtime in a strongly connected core;
the application has CLI, MCP stdio and HTTP entry points.

Decision: establish verified boundaries, introduce a Rust front door and use
temporary fallback while units move. Every bridge has end state `scaffold`.
Stop for approval after each unit. Keep rollback until the lift, preserve the
original as reference, and obtain permission before cutover or deleting it.

Consequences: a generated HTTP proxy alone does not cover CLI/MCP. Count
fallback across all surfaces. Never report the app as migrated while any
runtime operation still depends on the original.

## ADR-004: Runtime dependencies

Status: accepted (2026-11-30)

Context: the application uses browsers, native inference and optional SearXNG.

Decision: the default final core requires neither Node nor Python. Chromium,
native ONNX/model assets and optional external SearXNG are allowed.

Consequences: npx or the TS/Python clients may use their own runtimes, but a
directly installed Rust binary must operate without them. A Node-backed
Playwright wrapper is not a native replacement. A single executable is not a
promise that browser/model/native-library assets disappear.

## ADR-005: Browser coverage

Status: accepted (2026-11-30)

Context: the current browser pool supports Chromium, Firefox and WebKit;
chromiumoxide only promises Chrome/Chromium over CDP.

Decision: preserve all three engines. Research native drivers and block final
cutover if equivalence is not demonstrated.

Consequences: do not drop Firefox/WebKit, disguise them as Chromium or retain a
mandatory Node driver. A new lower-level protocol implementation requires a
bounded feasibility spike before the production port.

## ADR-006: Rust plugins

Status: accepted (2026-11-30)

Context: existing plugins are arbitrary Node modules loaded into the process,
which conflicts with a Node-free runtime.

Decision: intentionally remove JS-module plugin support. New plugins are Rust
executables communicating over versioned JSON-RPC on stdio, not native dylibs.

Consequences: define and test the new protocol separately rather than pretending
to replay old JS imports equivalently. Report old plugins clearly without
executing or deleting them. Retain search-engine/extractor extension
capabilities. Subprocess execution is not a security sandbox.

## ADR-007: Terminal UI

Status: accepted (2026-11-30)

Context: wizard/dashboard/shell currently depend on Ink/React and Node.

Decision: rewrite these interfaces in Rust, preserving functionality and
shortcuts. Visual differences are allowed.

Consequences: keep non-interactive/plain/JSON/NDJSON behavior, terminal cleanup,
exit codes and trust prompts. Pixel or ANSI-sequence identity of the TUI is not
required.

## ADR-008: Client SDKs

Status: accepted (2026-11-30)

Context: current TS/Python clients are thin REST clients with local daemon
discovery/startup and ownership-aware shutdown.

Decision: keep their public APIs and add an async REST Rust SDK with equivalent
local mode. Do not expose a new public in-process engine API as part of this
migration.

Consequences: isolate the SDK from engine/browser/SQLite/ONNX dependencies.
Keep wire names, error bodies, tool deadlines and env precedence. Do not add
client-side interpretation or automatic retries absent from current clients.
Test all three SDKs and the retained adapters against the real Rust daemon.

## ADR-009: Targets and distribution

Status: accepted (2026-11-30)

Context: current channels include npm/npx, Homebrew, installers, Docker, MCP
integration bundles and platform binaries.

Decision: preserve existing platforms/channels where compatible with a native
Rust runtime. Required target inventory starts with Windows x64, macOS
x64/arm64, Linux x64/arm64 and Docker amd64/arm64.

Consequences: validate every artifact; do not infer multi-platform support from
a successful Windows build. Any unavoidable channel loss or breaking install
change needs another decision. Signing/notarization and checksums remain
release requirements. Do not publish packages during migration.

## ADR-010: Candidate stack

Status: accepted (2026-11-30)

Context: dependency equivalence and platform support are not yet proved.

Decision: use a Cargo workspace with Tokio/Axum/rmcp, reqwest/serde,
rusqlite/sqlite-vec and ratatui/crossterm as candidates, subject to compatibility
spikes. Select browser/extraction/model crates on evidence. Use stable Rust;
pin toolchain and MSRV after validation.

Consequences: this ADR does not authorize assuming a crate is a drop-in
replacement or inventing a version/MSRV. Keep partial/unknown fits visible.
Avoid unsafe code; isolate and justify any unavoidable native boundary.

## ADR-011: First unit

Status: accepted (2026-11-30)

Context: `src/instructions.ts` exports constants, not recordable functions.
`redactUrl` is a small pure WHATWG-URL helper with existing tests.

Decision: establish the instruction/description/resource-URI contract first,
then port only `src/util/redact-url.ts::redactUrl` with `scaffold` end state.

Consequences: do not claim a function gate from empty cases for instructions.
Resolve the analyzer's grouped util unit before generating the bridge. Record
URL edge cases, run the existing tests through recording, and require diff,
bench and gate evidence before the unit checkpoint.

## ADR-012: Test isolation

Status: accepted (2026-11-30)

Context: initialization and tool calls can change settings, persist credentials,
download assets, write a database or call webhooks.

Decision: use synthetic fixtures and isolated data/config directories for
characterization, with explicit effect sinks and resets/dumps. Maintain one
owner of each mutable subsystem during fallback.

Consequences: do not record against a developer's real home/config/database,
use production credentials or duplicate live effects in shadow mode. Ownership
transfers and rollback must be exercised over copies before cutover.

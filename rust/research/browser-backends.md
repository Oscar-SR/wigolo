# Browser backend feasibility

Status: unresolved; production browser port and final cutover are blocked.

## Required behavior

ADR-004 and ADR-005 require a Node/Python-free default core and support for
Chromium, Firefox and WebKit. Existing `src/fetch/browser-pool.ts` imports all
three Playwright launchers, browser contexts and downloads. It also integrates
actions, sessions, screenshots, proxies, CDP and explicit challenge outcomes.
`src/fetch/browser-selector.ts` selects among configured engines.

## Primary-source evidence

1. [chromiumoxide README](https://github.com/mattsse/chromiumoxide/blob/main/README.md)
   promises Chrome/Chromium automation over CDP. It exposes raw command execution
   for missing high-level functionality and acknowledges API gaps. It is not
   evidence of Firefox or WebKit support.
2. [Playwright Firefox launcher, v1.60.0](https://github.com/microsoft/playwright/blob/v1.60.0/packages/playwright-core/src/server/firefox/firefox.ts)
   starts the default patched Firefox with `-juggler-pipe` and waits for
   "Juggler listening to the pipe". It has a separate path for `moz-` channels
   using BiDi. This is not the Chromium CDP connection path.
3. [Playwright WebKit launcher, v1.60.0](https://github.com/microsoft/playwright/blob/v1.60.0/packages/playwright-core/src/server/webkit/webkit.ts)
   launches with `--inspector-pipe`, connects a WKBrowser and closes with
   `Playwright.close`. Its launch/proxy behavior has separate Windows, macOS
   and Linux handling.
4. [Playwright registry](https://github.com/microsoft/playwright/blob/main/packages/playwright-core/src/server/registry/index.ts)
   lists engine-specific executable artifacts, including Playwright.exe for
   Windows WebKit. A WebDriver-compatible WebKit build cannot be assumed from
   the existence of this artifact.
5. [fantoccini README](https://github.com/jonhoo/fantoccini/blob/main/README.md)
   describes a Rust WebDriver client requiring a conforming driver process;
   its examples use geckodriver. This is evidence for an alternative Firefox
   spike, not proof of parity with the current patched browser or of WebKit
   availability across targets.

The Playwright package is pinned to 1.60.0 in this repository. Evidence from a
moving upstream branch must be rechecked against pinned artifacts before
implementation; main-branch registry data does not fix a release manifest.

## Candidate paths

| Engine | Candidate | Still unproved |
| --- | --- | --- |
| Chromium | chromiumoxide/CDP | Browser pool semantics, actions, cancellation, proxy/session behavior, patched-driver differences |
| Firefox | Rust WebDriver/BiDi client plus native driver, or direct Juggler adapter | Required capabilities, patched vs stock behavior, target binaries and lifecycle |
| WebKit | Native WebDriver where available, or direct inspector-pipe adapter to compatible engine artifacts | Windows/macOS/Linux coverage, framing/protocol contract, complete action/session support and licensing/distribution |

No evidence here establishes that a direct protocol adapter is impossible, or
that a complete existing crate provides one. Do not replace this uncertainty
with either a success claim or a silent removal of engines.

### New candidate: ferridriver 0.8.1

The published crate metadata describes a Playwright-compatible Rust API with
Chromium CDP pipe/WebSocket, Firefox WebDriver BiDi, and Playwright WebKit
inspector-protocol backends. Its published license is MIT OR Apache-2.0 and
edition is 2024. Crates.io leaves `rust_version` unset; the versioned crate
README advertises MSRV 1.97 while the rendered docs.rs README badge says 1.91.
This checkout compiled it with rustc 1.100.1, so the actual minimum remains
unresolved and must be fixed from a tested dependency graph.

Sources: [crates.io version metadata](https://crates.io/api/v1/crates/ferridriver/0.8.1)
and [versioned crate README](https://crates.io/api/v1/crates/ferridriver/0.8.1/readme).

This is a promising candidate, not an accepted replacement. In particular,
the docs describe WebKit through `pw_run.sh`; whether that path needs Node or
other bundled runtime assets remains unresolved. The versioned API docs state
that WebKit launch is macOS-only. The README also lists Firefox BiDi download
interception as unsupported; this conflicts with preserving download behavior
where wigolo uses Firefox. HAR recording and CDP-only tracing are additional
backend gaps. See the [versioned browser API docs](https://docs.rs/ferridriver/0.8.1/ferridriver/browser_type/)
and [backend parity notes](https://docs.rs/crate/ferridriver/0.8.1).

The standalone spike in `research/browser-spike/` checks only local launch,
hydration, fill, click, PNG screenshot and close; it does not demonstrate the
full required behavior or cross-platform support.

The current Windows work environment contains Chromium at
`%LOCALAPPDATA%\ms-playwright\chromium-1223\chrome-win64\chrome.exe`, but no
cached Firefox or WebKit browser directory. Therefore the immediate executable
test can cover Chromium only; Firefox and WebKit cannot be claimed tested
without obtaining their explicit executables in a separately approved setup.

On Windows, `cargo build --manifest-path rust\research\browser-spike\Cargo.toml`
completed successfully. Running the spike with the explicit Chromium executable
passed hydration, fill, click, PNG screenshot and close (5,980 screenshot
bytes). This proves the basic Chromium path can run without a Node driver in
this smoke only; it is not evidence for broader behavior, other engines, or
target platforms.

## Required executable spike

For each target/engine combination, use a local fixture server and a disposable
browser profile. Demonstrate:

- launch/readiness and shutdown, with only owned child processes stopped;
- navigation to a JS-hydrated page and extraction of its final HTML;
- isolated contexts, cookies/storage state, proxy and custom headers;
- click/type/scroll actions, screenshots and downloads;
- cancellation/timeouts, page/browser crash and informative blocked results;
- no Node/Python driver process in the native execution path.

Compare observations with the pinned original driver. Inspect unsupported
capabilities explicitly before writing the production backend. The full
per-target/per-engine spike matrix has not run; the single Chromium smoke above
is preliminary feasibility evidence only.

## Consequence for migration

Keep the original browser subsystem as the sole owner until the spike passes.
Pure-helper or client work does not resolve this blocker. No final lift/cutover
is valid with a missing engine or a mandatory Node browser driver. Changing
this requirement needs a new user-approved ADR.

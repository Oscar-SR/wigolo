# Port rules

Behavior the port must keep exactly, learned from corrections. Every agent prompt rust-anything writes includes these rules. Edit them by hand, or add one with `rust-anything rules --add`.

- Keep the TypeScript and Python SDKs, framework adapters and documentation site in their existing languages.
- Preserve CLI, REST, MCP, configuration, persistence, ordering, errors and source offsets unless a specific difference is approved.
- Do not add float tolerances, accepted differences or weakened recordings without explicit approval.
- The final default core must not require Node or Python; external browser assets, native ONNX and optional external SearXNG are allowed.
- Preserve Chromium, Firefox and WebKit; missing native browser equivalence blocks final cutover.
- Replace JavaScript module plugins with Rust subprocess plugins using versioned JSON-RPC over stdio, not dynamic libraries.
- Reimplement the terminal UI in Rust preserving functions and shortcuts; visual differences are allowed.
- Use temporary scaffold bridges and request approval after each unit; do not enable a unit, cut over or delete the original without authorization.

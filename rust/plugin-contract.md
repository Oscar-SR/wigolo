### Plugin Contract

Three options were considered:

1. **Rust plugins as external processes:** Versioned JSON-RPC protocol over stdio; no dynamic library loading.
2. **WASM plugins:** WebAssembly plugins with a host API and explicit permissions.
3. **Native plugins:** Dynamically loaded libraries (dylib).

**Selected: Option 1 — Rust plugins as external processes.**

This approach provides process isolation, protocol versioning, better fault containment, and flexibility while avoiding ABI compatibility issues associated with dynamic libraries.

However, the feasibility of the other options will be evaluated in the future.
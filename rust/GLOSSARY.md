# Migration glossary

Names below describe the source application. Proposed Rust names are shared
vocabulary, not an already stable public Rust API.

| Term | Meaning | Rust vocabulary |
| --- | --- | --- |
| Tool | One of search, fetch, crawl, cache, extract, find_similar, research, agent, diff, watch | Tool operation; preserve snake_case wire names |
| MCP | JSON-RPC integration through stdio or remote transports, including resources/sampling/progress | MCP transport/session |
| Daemon | Local HTTP process with REST, remote MCP and health/admin surfaces | Daemon |
| Local mode | SDK discovery/reuse/startup of a local daemon, not an in-process engine | Local client / owned daemon |
| Front door | Rust-owned entry point delegating unported operations to the original | App |
| Fallback | Execution delegated to the original during migration | Original fallback |
| Lift | Verified removal of fallback and temporary binding machinery | Lift |
| Scaffold | Temporary bridge end state; bindings are removed at final cutover | Scaffold binding |
| Subsystems | Stateful services initialized and closed together by server.ts | Runtime services |
| Provider | Existing abstraction for embedding, rerank, vector store or LLM implementation | Provider trait |
| Fetch tier | One escalation step such as HTTP, TLS-aware fetch or browser | Fetch tier |
| Browser engine | Chromium, Firefox or WebKit, not an interchangeable browser label | Browser engine |
| CDP | Chrome DevTools Protocol used for Chromium sessions | CDP backend |
| Extraction | Main-content/metadata/schema conversion, including per-site rules | Extraction pipeline |
| Source span | Exact provenance offsets in returned source content | Source span; preserve original offset units |
| Evidence | Excerpts, scores, citations and source provenance returned to the caller | Evidence |
| RRF | Reciprocal-rank fusion of search signals | Rank fusion |
| Embedding | Stored vector from BGE-small-en-v1.5, 384 dimensions in the current native provider | Embedding |
| Reranker | Cross-encoder using query/document pairs and raw MiniLM logits in the current transformer provider | Reranker |
| Vector store | Persisted nearest-neighbor data accessed through sqlite-vec | Vector store |
| SearXNG | Optional external search backend; not required by the default core | External search backend |
| Plugin | Search-engine/extractor extension; old JS imports will be replaced by Rust subprocess JSON-RPC | Plugin process / plugin protocol |
| Gate | rust-anything checks of build, lint, tests and recorded behavior for one port | Unit gate |
| Replay | Comparison of whole-app observations against recorded cases | App replay |
| Drift | Original or port behavior changing relative to recordings | App drift |

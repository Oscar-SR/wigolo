# MCP transport feasibility

Status: Streamable HTTP and stdio have a Rust SDK candidate; legacy SSE needs a
separate adapter or another server implementation before transport parity is
claimed.

## Current runtime contract

`src/daemon/http-server.ts` exposes:

- `/mcp`: POST initializes a session without an `Mcp-Session-Id`; later POSTs,
  GET streams and DELETE close require a valid session ID. Transport requests
  pass through the daemon's MCP origin/auth gate.
- `/sse`: GET starts a legacy SSE session and retains its transport and server
  until the response closes.
- `/messages?sessionId=...`: POST routes messages to that SSE session; absent
  or unknown session IDs return 400.
- MCP stdio is a separate process entry point and must keep stdout protocol-only.

The HTTP integration tests only assert that `/mcp` POST and `/sse` GET are not
404. They do not prove initialization, session lifecycle, tool invocation,
streaming, cancellation or error parity. `tests/e2e/mcp-startup.test.ts`
characterizes stdio initialization and startup behavior, not remote sessions.

## Rust candidate evidence

Versioned [rmcp 3.12.0 docs](https://docs.rs/rmcp/3.12.0/rmcp/) list stdio and
Streamable HTTP as the standard server transports. The version's feature
metadata lists `transport-streamable-http-server` and `server-side-http`, but
not a legacy SSE server transport. It also lists `client-side-sse`, which is
not evidence of server-side SSE support. Crates.io metadata reports Apache-2.0,
edition 2024 and `rust_version` 1.88.

Sources: [rmcp 3.12.0 crate metadata](https://crates.io/api/v1/crates/rmcp/3.12.0)
and [versioned transport docs](https://docs.rs/rmcp/3.12.0/rmcp/transport/).
The repository package manifest currently declares
`@modelcontextprotocol/sdk` as `^1.29.0`; its lockfile resolves the actual
baseline version.

This makes rmcp a candidate for stdio and Streamable HTTP only. It does not
rule out implementing a legacy SSE adapter over the SDK's service/transport
interfaces. That adapter would need explicit framing, session cleanup, request
validation and response behavior tests; it must not be silently omitted.

## Required spike and consequence

Before migrating the MCP server:

1. Exercise initialize, initialized notification, tool/resource discovery,
   tool call, invalid session, transport close and daemon shutdown through the
   real client protocol on both `/mcp` and legacy `/sse` + `/messages`.
2. Verify auth, origin/host checks, headers, event streams, response status and
   JSON-RPC errors against the original. Include cancellation and disconnects.
3. Keep stdio stdout free of logs and verify initialize, tool calls, errors,
   EOF and clean shutdown with an MCP client.

The existing smoke tests are useful startup checks, not a sufficient recording
or acceptance gate. Until the complete tests pass, keep the original transport
as sole owner and leave the MCP parity blocker open.

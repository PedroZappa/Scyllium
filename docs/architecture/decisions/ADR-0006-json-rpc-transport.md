# ADR-0006 — JSON-RPC 2.0 over a local Unix socket

- **Status:** Accepted
- **Date:** 2026-12-05

## Context

`SPEC.md` §7 names JSON-RPC 2.0 over local IPC as the initial protocol and
requires separation between protocol definitions, transport and runtime
operations. High-frequency binary data must not be forced through JSON-RPC.
Phase 1 needs only control messages: status queries and lifecycle requests.
`SPEC.md` §21 requires restricted local socket permissions and no network
service by default.

## Problem

Choose a framing scheme, a versioning strategy and an error model that are
testable headlessly without adding a second protocol or unbounded buffers.

## Considered alternatives

1. Newline-delimited UTF-8 JSON over a Unix domain socket stream, with a
   bounded maximum message size.
2. Length-prefixed binary frames carrying JSON payloads.
3. HTTP over a Unix socket, or a separate protocol for control messages.

## Decision

Alternative 1. Phase 1 uses one JSON-RPC 2.0 message per line (LF terminator)
over a Unix domain socket.

- Messages are UTF-8; JSON escaping means literal newlines cannot occur inside
  a valid message payload.
- A reader buffers partial lines with a fixed maximum of 1 MiB. Oversized or
  malformed input produces an explicit error response where possible, or a
  clean disconnect, and never grows the buffer without bound.
- The socket is created with owner-only permissions (`0600`) in a runtime
  directory. No TCP listener or network endpoint is opened. Phase 1 serves one
  control client at a time; a second connection is rejected explicitly.
- The `jsonrpc` field must be `"2.0"`. Standard JSON-RPC error codes are used:
  -32700 parse error, -32600 invalid request, -32601 method not found, -32602
  invalid params and -32603 internal error. Server-specific errors use the
  -32000..-32099 range.
- Protocol version and capabilities are exposed through a `scyllium.capabilities`
  method returning `protocol_version: 1` and a capability list. A version
  mismatch is an explicit error, never a silent best-effort interpretation.
- Binary frame data is not carried in JSON-RPC in this phase.

## Rationale

Newline framing is simple to implement with the standard library, easy to
inspect during integration tests and safe for JSON because control characters
are escaped. The size bound and explicit error responses satisfy the
validation and resource requirements. A single versioned protocol avoids a
second transport or compatibility-by-guesswork.

## Consequences

- Protocol parsing and socket I/O remain separate crates; the engine performs
  method dispatch.
- Integration tests must cover connect, status query, lifecycle request,
  malformed message, oversized message, version mismatch and disconnect.
- One-client-at-a-time is a deliberate Phase 1 limitation, not a final policy.
- Capability negotiation reports capabilities; it does not gate every method.

## Known limitations

- No authentication beyond local socket permissions.
- No Windows named-pipe transport and no network transport.
- No delivery ordering or latency guarantees beyond the socket stream.
- No binary transport for frames; that needs a later decision.

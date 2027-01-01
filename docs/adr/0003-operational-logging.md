# ADR 0003 — Operational logs and proxy choice

Accepted for [phase 2a](../implementation/02a-operations.md) · Amends [ADR 0001](0001-identity.md) · [LG-01, LG-02 and SW-05](../../PRD.md#operational-logs-and-administrative-audit)

## Context

A request line for `POST /api/login` omits the JSON password. A request line for a share can contain the entire link needed to retrieve a file. The same link can appear in a referrer, a query string or a proxy error. Phase 2 suppressed the generic request tracer and bundled proxy logs. This leaves operators with little evidence when requests fail. Container replacement can also discard the previous service output.

## Decision

Emit each safe operational record as identical JSON to standard output and, by default, to `/app/data/logs/mylink.jsonl`. The Docker data volume already persists this path across container replacement. Rotate in Rust at 10,000,000 bytes, keeping five numbered archives (`.1` through `.5`).

A background worker writes the files from a bounded queue. If the queue fills or a write fails, emit a safe JSON warning to standard output and keep serving requests. Set `MYLINK_LOG_FILES=false` to disable file output when collecting standard output separately.

Log files are outside the share storage quota. Keep diagnostics outside the web UI. [ADR 0005](0005-history-and-audit.md) covers durable product records in SQLite, which have independent retention policies.

```mermaid
flowchart LR
    Browser -->|HTTPS| Proxy[Operator's proxy]
    Proxy -->|Private HTTP| Guard[Axum transport guard]
    Guard --> API[Authorized operation]
    Guard -->|Rejected request| Safe[Allowed fields only]
    API -->|Result and resolved share ID| Safe
    Safe -->|Identical JSON| Stdout[Standard output]
    Safe -->|Identical JSON by default| File[Persistent JSONL file]
    File --> Store[(Five 10 MB archives)]
    Proxy -.-> ProxyLogs[Separate proxy logs]
```

### How to correlate requests

Generate one request ID per request. Attach the [opaque share ID](0004-share-visibility.md) once the server resolves the share. A retry gets a fresh request ID and the same share ID. Unknown routes get a fixed operation name and no share ID. Background cleanup can report the share ID without a request ID.

```json
{
  "time": "2026-12-31T16:30:00Z",
  "level": "INFO",
  "operation": "share.download",
  "request_id": "req_98c21",
  "share_id": "shr_7f3a92",
  "method": "GET",
  "status": 200,
  "duration_ms": 42,
  "result": "sent"
}
```

Use stable error categories for failures. Never serialize raw requests, URLs, headers, bodies, cookies, passwords, tokens, SQL values, file names or sender references. Apply the same exclusions to debug output, exceptional paths and proxy diagnostics. A successful HTTP status alone cannot establish that a stream sent every byte.

### Proxy contract

Keep the base Compose service private. Move Nginx to an optional example. An operator can use Caddy, Nginx Proxy Manager, Traefik or another proxy that satisfies the same contract.

- Terminate TLS, redirect HTTP and overwrite client-supplied forwarding headers. Forward `X-Forwarded-Proto: https` and one client IP in `X-Forwarded-For`.
- Configure `MYLINK_TRUSTED_PROXY` with the exact connecting peer IP. Reject direct and ambiguous requests. Preserve the existing loopback development exception.
- Check both access and error output at the proxy. Disable any channel that cannot omit sensitive fields. MyLink cannot sanitize a record already written upstream.

## Consequences and checks

Operators can investigate a failure by ID even after replacement without installing another service. They lose the ability to reconstruct a raw URL from diagnostics. The share ID can correlate records across different retention periods, so restrict access to log storage and document rotation separately from history retention.

Run T46 and T48 with synthetic sensitive values, including rejected requests and upstream failures. Assert stdout and file records are identical, file rotation keeps five numbered archives at the byte threshold, and records survive replacement on the existing data volume. Verify the external proxy and optional example separately. Verify `MYLINK_LOG_FILES=false` leaves safe stdout records enabled and creates no operational log files.

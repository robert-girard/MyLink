# 2a. Operational logs, audit and deployment

[Plan](README.md) · [Identity](02-identity.md) · [Next phase](03-storage.md) · [PRD §10](../../PRD.md#operational-logs-and-administrative-audit)

The merged identity stack limits request tracing and ships Nginx in Compose. This follow-up adds persistent diagnostics and audit records before storage introduces share routes. It also lets operators bring their own proxy. Application log files use the existing Docker data volume, so no additional host service is required.

## Required UI components

None. [Management](06-management.md) adds the root-only audit view and retention controls. Operational logs stay outside the application UI.

## Implementation

Follow [ADR 0003](../adr/0003-operational-logging.md) and [ADR 0005](../adr/0005-history-and-audit.md). Split the work into reviewable PRs with migration and deployment tests.

1. **Define safe fields.** List allowed fields for each operation, denial and failure. Use synthetic values to test each output. Update the installation guide alongside the deployment changes.
2. **Operational logs.** Emit each structured safe event identically to standard output and, by default, `/app/data/logs/mylink.jsonl` on the existing persistent data volume. Rotate in Rust at 10,000,000 bytes and retain five numbered archives (`.1` through `.5`). Write file records on a bounded background queue. If the queue fills or a write fails, emit a safe JSON warning to standard output and keep serving requests. `MYLINK_LOG_FILES=false` disables file output while preserving standard output. Keep logs outside the share storage quota. Use a fresh request ID and a fixed operation name, including for unmatched routes. Add the share ID only after resolving the share in phase 3. Use safe error categories and exclude raw SQL, request data and secrets at every log level.
3. **Administrative audit.** Migrate SQLite and instrument root setup, recovery and account changes. Identify server operations as such. Commit the audit row with the mutation. Record denials independently of any rolled-back mutation. Enforce root-only access and expiry from the start. Extend this path as settings and cancellation land.
4. **Proxy choice.** Move Nginx into an optional Compose overlay. Preserve the data volume, first-start overlay and private backend. Document the same contract for Caddy, Nginx Proxy Manager and Traefik. Terminate TLS, redirect HTTP, overwrite forwarded headers and omit sensitive data in access and error logs. Configure MyLink to trust only the connecting proxy IP, require HTTPS and accept a single client IP. Keep loopback development separate.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| LG-01, LG-02 | Application records are identical safe JSON on standard output and the persistent JSONL file by default. Operators can retrieve five numbered archives after container replacement. Requests have distinct IDs, methods, status, duration and operation. File logging can be disabled for stdout collection. Errors, denials and proxy output respect the same exclusions. |
| AU-01, AU-02 | Each administrative change records time, actor, role or operator, action, target and result. Failure to write the audit record prevents the change. Denials remain visible. |
| AU-04 | Only root can configure audit retention. Default expiry is 90 days from the event. Clean up expired records during operation and before serving after downtime. |
| SW-05 | The base installation works with an external proxy. Nginx is optional. Spoofed forwarding headers cannot change the client identity or bypass HTTPS. |

## Verification

- **T46** — Exercise successful, failed and unmatched requests with synthetic sensitive data. Compare stdout and file JSON byte for byte, cross the rotation threshold and check the five numbered archives across container replacement. Repeat with `MYLINK_LOG_FILES=false` and real share operations from phases 3–5. Inspect proxy and audit output for the same exclusions.
- **T47** — Exercise interactive and unattended initialization, recovery, account changes and denied actions. Check atomic rollback, persistence and absence of credentials. Restart with existing root and confirm no duplicate setup event.
- **T48** — Deploy twice, with an external proxy and with the example overlay. Verify forwarding, throttling and secure cookies. Confirm no public backend port and repeat root bootstrap and replacement on the same volume.

## Review and verification evidence

| Review order | Implementation | Evidence |
| --- | --- | --- |
| [1. Operational logs](https://github.com/robert-girard/MyLink/pull/19) | JSON service events and HTTP response middleware | [Production binary tests](../../backend/tests/operations.rs) cover fallback paths, untrusted input, errors and denials with verbose logging requested. |
| [2. Audit writes](https://github.com/robert-girard/MyLink/pull/20) | SQLite migration and atomic root and administrator operations | [Startup tests](../../backend/tests/startup.rs) and [audit tests](../../backend/tests/identity/audit.rs) exercise upgrade, rollback, denials and restart. |
| [3. Root access](https://github.com/robert-girard/MyLink/pull/21) | Searchable audit API, retention settings and purge | The controlled clock covers expiry at the exact deadline, downtime and changes to retention. |
| 4. Deployment | [Proxy choice](../../README.md#production-https), [operational logs](../../README.md#operational-logs) and [container CI](../../.github/workflows/ci.yml) | [Deployment test](../../deploy/tests/operations.sh) checks the built image with optional Nginx and a separate Caddy container, including JSONL file creation, rotation and persistence across replacement. |

All 26 locked workspace tests and strict Clippy passed locally. With both Nginx and Caddy, the deployment test compared stdout with the archived and current JSONL files across container replacement. Both deployments preserved the root account and excluded synthetic secrets from the inspected output. Separate Docker checks confirmed that the health endpoint still responds when file logging is disabled or the log directory is read-only.

To repeat the integration checks on a Linux Docker host, run `bash deploy/tests/operations.sh` from the repository root with Docker Compose, ACL tools, OpenSSL, curl and Python 3. The test uses temporary TLS material, loopback ports and disposable volumes. It requires the Nginx example subnet to be available. CI passes the freshly built image tag to the script.

Repeat T46 as shares become available. Administrative cancellation and limit changes follow in phase 3, with history UI and settings controls in phase 6.

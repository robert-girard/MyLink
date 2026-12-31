# 2a. Operational logs, audit and deployment

[Plan](README.md) · [Identity](02-identity.md) · [Next phase](03-storage.md) · [PRD §10](../../PRD.md#operational-logs-and-administrative-audit)

The merged identity stack limits request tracing and ships Nginx in Compose. This follow-up adds persistent diagnostics and audit records before storage introduces share routes. It also lets operators bring their own proxy.

## Required UI components

None. [Management](06-management.md) adds the root-only audit view and retention controls. Operational logs stay outside the application UI.

## Implementation

Follow [ADR 0003](../adr/0003-operational-logging.md) and [ADR 0005](../adr/0005-history-and-audit.md). Split the work into reviewable PRs with migration and deployment tests.

1. **Define safe fields.** List allowed fields for each operation, denial and failure. Use synthetic values to test each output. Update the installation guide alongside the deployment changes.
2. **Operational logs.** Emit structured events to standard output. Document and test a persistent, rotating destination independent of each container. Use a fresh request ID and a fixed operation name, including for unmatched routes. Add the share ID only after resolving the share in phase 3. Use safe error categories and exclude raw SQL, request data and secrets at every log level.
3. **Administrative audit.** Migrate SQLite and instrument root setup, recovery and account changes. Identify server operations as such. Commit the audit row with the mutation. Record denials independently of any rolled-back mutation. Enforce root-only access and expiry from the start. Extend this path as settings and cancellation land.
4. **Proxy choice.** Move Nginx into an optional Compose overlay. Preserve the data volume, first-start overlay and private backend. Document the same contract for Caddy, Nginx Proxy Manager and Traefik. Terminate TLS, redirect HTTP, overwrite forwarded headers and omit sensitive data in access and error logs. Configure MyLink to trust only the connecting proxy IP, require HTTPS and accept a single client IP. Keep loopback development separate.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| LG-01, LG-02 | Operators can retrieve rotated JSON logs after container replacement. Requests have distinct IDs, methods, status, duration and operation. Errors, denials and proxy output respect the same exclusions. |
| AU-01, AU-02 | Each administrative change records time, actor, role or operator, action, target and result. Failure to write the audit record prevents the change. Denials remain visible. |
| AU-04 | Only root can configure audit retention. Default expiry is 90 days from the event. Clean up expired records during operation and before serving after downtime. |
| SW-05 | The base installation works with an external proxy. Nginx is optional. Spoofed forwarding headers cannot change the client identity or bypass HTTPS. |

## Verification

- **T46** — Exercise successful, failed and unmatched requests with synthetic sensitive data. Inspect application, proxy and audit output across rotation and replacement. Repeat with real share operations from phases 3–5.
- **T47** — Exercise interactive and unattended initialization, recovery, account changes and denied actions. Check atomic rollback, persistence and absence of credentials. Restart with existing root and confirm no duplicate setup event.
- **T48** — Deploy twice, with an external proxy and with the example overlay. Verify forwarding, throttling and secure cookies. Confirm no public backend port and repeat root bootstrap and replacement on the same volume.

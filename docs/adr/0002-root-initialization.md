# ADR 0002 — Initialize the root account once

Accepted for [phase 2](../implementation/02-identity.md) · Amends [ADR 0001](0001-identity.md) · [Installation instructions](../../README.md#docker)

## Context

[AC-01 and AC-10](../../PRD.md#6-accounts-and-permissions) give the operator control over the initial root account and its recovery. A replacement container must preserve the installation. An interactive prompt works for a local operator but prevents an unattended first deployment from GitHub Actions.

## Decision

Run migrations, check for an existing root and finish initialization before binding the HTTP listener. The persistent database decides whether setup is required. If a root exists, skip every bootstrap setting, including file access.

On first start, supply `MYLINK_ROOT_USERNAME` and exactly one password source. Prefer a mounted secret in production. Allow direct environment injection for deployment systems that supply credentials that way. Operators can still run `mylink admin init-root NAME` interactively before starting the service.

```mermaid
flowchart TD
    A[Application starts] --> B[Apply database migrations]
    B --> C{Root account exists?}
    C -->|Yes| D[Ignore bootstrap credentials]
    C -->|No| E{Username and exactly one password source?}
    E -->|No| F[Exit before listening with a safe error]
    E -->|Yes| G[Read and validate credentials]
    G -->|Invalid or unreadable| F
    G -->|Valid| H[Hash password with Argon2id and a random salt]
    H --> I[Insert permanent root into SQLite]
    I -->|Conflict or failure| F
    I -->|Committed| J[Start HTTP server]
    D --> J
```

### Credential contract

| Setting | Meaning |
| --- | --- |
| `MYLINK_ROOT_USERNAME` | Case-sensitive name of 1–128 UTF-8 bytes without control characters or surrounding whitespace. |
| `MYLINK_ROOT_PASSWORD_FILE` | Path inside the container to a readable UTF-8 secret. Remove one final LF or CRLF. Preserve spaces. |
| `MYLINK_ROOT_PASSWORD` | Direct UTF-8 password. No trimming or expansion by MyLink. |

Bootstrap passwords are single-line, contain no NUL and require at least 15 characters and at most 1024 UTF-8 bytes. The CLI and server share the name and length checks, hashing and insert operation. A unique index allows one root. Competing attempts cannot overwrite the winner. Errors omit credential values, file contents and raw SQL.

### Deployment scenarios

| Scenario | Expected behavior |
| --- | --- |
| Fresh installation with valid file or environment input | Create root once. Store only the salted password hash. |
| Operator already ran interactive initialization | Start using that account, even with no bootstrap settings. |
| Fresh installation without a name or password | Exit with setup instructions. No public setup endpoint opens. |
| Both password settings supplied, invalid credentials or unreadable file | Exit before serving requests. Correct the input and restart. |
| Restart or replacement with the same volume | Preserve the original account and password. |
| Bootstrap name or password changes | Ignore changes, including invalid or conflicting values. |
| Bootstrap settings and secret mount removed | Continue normally with the original database. |
| Forgotten password | Run the server-only recovery command. It replaces the hash and revokes every root session. Old bootstrap values cannot reverse recovery. |
| Wrong or missing data volume | A fresh database requires initialization. Check the volume before providing new credentials. |

## Consequences

A deployment can start without a terminal. Changing a deployment variable cannot reset an existing installation. Recovery stays an explicit operator action, as shown in the [recovery sequence](0001-identity.md#authority-and-recovery).

A direct environment variable may remain visible to processes and operators with access to container configuration. [Compose secrets](https://docs.docker.com/compose/how-tos/use-secrets/) allow the service to read a mounted file instead. After a successful first start, remove bootstrap inputs and recreate the container on the same volume. This also prevents silently creating a new installation from stale credentials if the volume is lost. The optional Compose overlay requires its host file during container creation even when the application would skip reading it.

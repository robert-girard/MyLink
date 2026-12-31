# ADR 0001 — Installation-owned accounts and revocable browser sessions

Proposed for [phase 2](../implementation/02-identity.md) · [Product rules](../../PRD.md#6-accounts-and-permissions)

## Context

One self-hosted MyLink service owns a persistent SQLite volume. An operator must be able to recover the installation without email or an existing session. Administrators can onboard senders, but an administrator must never take over another administrator's account. The PRD narrows the general administrator powers in Ideation with AC-09 and AC-10. Recipients remain independent of sender accounts.

## Decision

Keep identity in Axum and SQLite. [ADR 0002](0002-root-initialization.md) defines first-start initialization from a mounted secret or an environment variable. An operator may also initialize root interactively before startup. Check SQLite first and ignore all bootstrap settings once root exists. Refuse to serve an uninitialized database. Keep recovery exclusively in the server CLI.

```mermaid
flowchart LR
    B[React browser] -->|HTTPS| P[Trusted reverse proxy]
    P -->|Private HTTP + overwritten scheme and IP| A[Axum transport guard]
    A --> L[Login and delay]
    A --> S[Session and permissions]
    S --> M[Account operations]
    O[Operator terminal] --> C[Initialize or recover root]
    E[First-start configuration] -->|Only if root is absent| I[Initialize root]
    I --> H
    C --> H[Password service]
    L --> H
    M --> H
    H --> D[(SQLite volume)]
    S --> D
    L --> D
    M --> D
```

Production accepts exactly one configured proxy peer. It must overwrite both forwarding headers and redirect HTTP. Phase 2 suppresses request logs. [ADR 0003](0003-operational-logging.md) defines the follow-up for safe operational logging and optional proxy deployment. Direct HTTP is for loopback development only. Require a custom header on mutations and keep cross-origin access disabled. Return non-cacheable API responses. Keep paths, bodies, headers and SQL values out of application logs.

### Persistence and trust

```mermaid
erDiagram
    ACCOUNT ||--o{ SESSION : owns
    ACCOUNT {
        integer id PK
        text name UK
        text role
        text password_hash
        boolean temporary
    }
    SESSION {
        text digest PK
        integer account_id FK
        integer expires_ms
    }
    PASSWORD_DELAY {
        text scope PK
        text ip PK
        text subject PK
        integer seconds
        integer deadline_ms
    }
```

- Store salted Argon2id hashes. Bound simultaneous password work and move it off the async executor. Generate temporary secrets with OS randomness and return a generated value once. Operator passwords are permanent. Administrator-issued passwords always require replacement. Require at least 15 characters for single-factor sign-in and cap input at 1024 UTF-8 bytes. Apply the same rule when setting operator credentials.
- Give the browser a random 256-bit opaque cookie (HttpOnly, SameSite=Strict, Secure in production). Store its SHA-256 digest and a fixed 24-hour expiry. Read the account on every protected request so a role change takes effect immediately. A signed token with embedded roles would still need a revocation lookup for AC-11.
- Make account names case-sensitive and reject surrounding whitespace, control characters and names exceeding 128 UTF-8 bytes. Use a separate delay key for every IP and name, including unknown names. Share checks will supply a separate scope and an opaque share identifier. Delays survive restarts. They retain the last penalty until success, so many distinct failed names can grow this table. Limit request volume at the deployment boundary.
- Serialize checks for the same key in the single server process. Recheck the verified credential before issuing a session, so a concurrent recovery cannot resurrect it. Serialize protected writes in SQLite and check actor and target inside the transaction. Running multiple serving replicas would require coordination across processes.

See OWASP guidance on [password storage](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html), [sessions](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) and [custom request headers](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html#employing-custom-request-headers-for-ajaxapi).

### Sign-in and forced replacement

```mermaid
sequenceDiagram
    actor User
    participant UI as React
    participant API as Axum
    participant DB as SQLite
    User->>UI: Submit account and password
    UI->>API: POST /api/login
    API->>DB: Read delay for login, peer IP and name
    alt Before deadline
        API-->>UI: 429 with unchanged deadline and server time
    else Eligible
        API->>API: Verify password or perform equivalent dummy work
        alt Incorrect
            API->>DB: Persist min(3600, twice previous seconds), initially 1
            API-->>UI: 429 with deadline and server time
        else Correct
            API->>DB: Clear only this delay and create session
            API-->>UI: Cookie and account state
            opt Temporary password
                UI->>API: POST /api/password with different password
                API->>DB: Replace hash, revoke all sessions, issue new session
                API-->>UI: Rotated cookie and unrestricted account state
            end
        end
    end
```

On refresh, React asks for the session. For a failed login it remembers only the attempted name in tab storage and asks for that pair's remaining delay. A server time sample translates the deadline to the browser clock. The server checks every attempt independently of the timer.

### Authority and recovery

| Actor | Allowed operations |
| --- | --- |
| Anonymous | Login, delay lookup, public assets and health |
| Temporary session, any role | Inspect session, replace temporary password or sign out |
| Sender | Inspect session and sign out. Share and My shares follow in later phases |
| Administrator | Sender tasks, list and create accounts, promote, reset or remove a sender |
| Root | Administrator tasks plus demote, reset or remove another administrator |
| Server operator | Choose root at first deployment or through the CLI. Recover its password through the CLI only |

No HTTP operation removes, demotes or resets root. The UI derives destinations from the returned role and temporary flag. Hidden controls confer no authority.

```mermaid
sequenceDiagram
    actor Operator
    participant CLI as mylink admin
    participant DB as SQLite
    participant API as Axum
    Operator->>CLI: reset-root-password and hidden input
    CLI->>CLI: Hash replacement
    CLI->>DB: Update root and delete all its sessions atomically
    DB-->>CLI: Commit
    API->>DB: Resolve old cookie on next request
    DB-->>API: No session
    API-->>API: Reject request
```

Administrator resets use the same replacement operation with the temporary flag set. Account removal has one service entry point. When storage arrives, extend that operation to cancel transfers, disable shares and schedule durable file cleanup before reporting success (AC-12). Never reuse a removed account ID for a new sender.

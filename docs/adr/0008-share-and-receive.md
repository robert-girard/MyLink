# ADR 0008 — Separate permission to see a file from permission to download it

Proposed for [phase 4](../implementation/04-share-and-receive.md) · [Visibility](0004-share-visibility.md) · [Publication](0006-storage.md) · [Removal](0007-removal.md)

## Context

A message preview may visit a link before the recipient does. Two people can know the same password. A sender can cancel a share while the server checks that password. After a cooldown the same words can point to a different file. Which of these events should consume the one available download claim?

Only the recipient's explicit **Download** request can compete for the claim. Phase 4 ends with a file summary. [Phase 5](../implementation/05-downloads.md) will accept the first download, stream the attachment and govern retries.

## Decision

Serve one React application on the same origin as the API. A generated path opens Receive directly, even when a sender is signed in. The browser never needs the sender record to display this page. Give each successful password check a separate database entry for that browser profile and that immutable share ID.

### System boundary

```mermaid
flowchart LR
    S[Signed-in sender] -->|HTTPS| P[Trusted reverse proxy]
    R[Recipient or preview] -->|HTTPS| P
    subgraph Service[MyLink]
        P --> G[Axum transport guard]
        G --> Shell[React HTML and assets]
        G -->|Account cookie| U[Upload and owner APIs]
        G -->|Generated words| V[Recipient API]
        V --> D[Password verification and delays]
        U --> L[Safe operational events]
        V --> L
    end
    subgraph Volume[Persistent volume]
        DB[(SQLite)]
        Files[Private files]
    end
    D --> DB
    V --> DB
    U --> DB
    U -->|Stream upload| Files
```

[The transport guard](../../backend/src/identity/transport.rs) serves the public shell for GET and HEAD on a single path segment of three to five lowercase words separated by hyphens. The title and HTML contain no file details. Assets and API paths keep their normal routing. The response policy prevents caching and suppresses referrers. The proxy must also [omit sensitive request data from logs](0003-operational-logging.md#proxy-contract).

### Publication and cancellation

```mermaid
sequenceDiagram
    actor Sender
    participant Page as Share page
    participant API as Upload API
    participant Store as SQLite and private files
    Page->>API: Read file size and lifetime limits
    Sender->>Page: Select one file and enter optional fields
    Note over Page: Keep the selection local across rotation
    Sender->>Page: Share
    Page->>API: POST /api/uploads with metadata
    API->>Store: Authenticate, validate and reserve capacity
    alt Limit reached
        API-->>Page: 422 with limit and maximum
    else Reserved
        API-->>Page: 201 with upload ID
        Page->>API: PUT raw file
        Note over Page: Display bytes sent and estimated time left
        alt Canceled before commit
            Page->>API: DELETE reservation
            API->>Store: Stop writer and remove partial data
            API-->>Page: 204
        else Complete file
            API->>Store: Commit publication
            API-->>Page: Route, share ID and expiry
            alt Cancel already requested
                Page->>API: DELETE published share by share ID
            else Show result
                Page-->>Sender: Full URL and separate share ID
            end
        end
    end
```

[The browser adapter](../../frontend/src/transfers.ts) sends the File with XMLHttpRequest so progress comes from browser events. Sending the last byte can precede the publication response. The browser waits for that response before displaying a link. Copy sends the absolute URL. Device sharing passes only `{ url }`.

Cancellation first asks the server to delete the reservation. A 404 can mean publication won the race. The browser keeps the PUT response so it can cancel the published share using the owner's authenticated endpoint. If it cannot confirm cleanup, it reports uncertainty. A lost response after commit can leave a live share until cancellation or expiry. Partial uploads follow [the storage cleanup path](0007-removal.md).

### Anonymous inspection and unlock

```mermaid
sequenceDiagram
    actor Visitor
    participant Page as Receive page
    participant API as Recipient API
    participant DB as SQLite
    Visitor->>Page: Open or refresh generated path
    Page->>API: GET /api/receive/{route}
    API->>DB: Resolve live share and check profile
    alt Missing or expired
        API-->>Page: Generic 404
    else Public or previously unlocked
        API-->>Page: Name, size and expiry timing
    else Protected
        API-->>Page: Protected state and delay timing only
        Visitor->>Page: Enter password and select Unlock
        Page->>API: POST password
        API->>DB: Check delay for client IP and share ID
        alt Delay active
            API-->>Page: 429 with unchanged deadline
        else Attempt allowed
            Note over API: Verify Argon2 hash outside the writer transaction
            API->>DB: Recheck ID, route and expiry under writer lock
            alt Removed, expired or replaced
                API-->>Page: Generic 404
            else Incorrect password
                API->>DB: Extend delay and commit
                API-->>Page: 429 with deadline and server time
            else Correct password
                API->>DB: Clear delay and save unlock digest atomically
                API-->>Page: File summary and profile cookie if needed
            end
        end
    end
    Note over Page,DB: No claim and no file stream
```

[The recipient handler](../../backend/src/storage/recipient.rs) selects file name and byte count only after access is allowed. It never reads the private reference. The server can attach a resolved ID to a request event internally without sending it in headers or JSON. The page rechecks access on focus, return to the tab and reload. It derives the local countdown from the difference between server times. The server enforces every deadline independently.

### Data model

```mermaid
erDiagram
    SHARE_RECORDS ||--o| SHARES : retains
    OBJECTS ||--o| SHARES : supplies
    SHARES ||--o{ SHARE_UNLOCKS : grants
    SHARES ||..o{ PASSWORD_DELAYS : "share scope only"
    SHARE_RECORDS {
        text share_id PK
        integer sender_id
        text reference
    }
    OBJECTS {
        text object_id PK
        integer bytes
    }
    SHARES {
        text share_id PK,FK
        text route UK
        text object_id FK
        text file_name
        text password_hash
        integer expires_ms
    }
    SHARE_UNLOCKS {
        text share_id PK,FK
        text digest PK
    }
    PASSWORD_DELAYS {
        text scope PK
        text ip PK
        text subject PK
        integer seconds
        integer deadline_ms
    }
```

The diagram shows selected columns. The dotted association is logical. Login uses the same delay table with a different scope and subject. For a protected share, the subject is the immutable share ID. Each failure doubles the delay from one second to a maximum of one hour. Blocked attempts leave it unchanged. Removal clears share delays and cascades to [unlock rows](../../backend/migration/src/m20270102_000004_unlocks.rs).

## Consequences

- A successful unlock can survive reloads, network changes and container replacement. Production uses a random `__Host-mylink-unlock` session cookie with Secure, HttpOnly, SameSite=Strict and Path=/. SQLite retains only its SHA-256 digest. Loopback development uses a different cookie name.
- A profile can unlock several shares. Reuse a supplied cookie only if its digest already exists on the server. Clearing it requires another password check. A route or IP alone cannot restore the unlock.
- Multiple profiles can see an unlocked summary. The phase 5 transaction must check availability, authorization, expiry and claim ownership again. A prior summary is insufficient evidence for a download.

# ADR 0006 — Reserve capacity in SQLite and publish a private file

Proposed for [phase 3](../implementation/03-storage.md) · [Share visibility](0004-share-visibility.md) · [Removal and recovery](0007-removal.md)

## Context

Two senders can compete for the last slot. A sender may send fewer or more bytes than promised. A cancellation can arrive between the final write and the response. We need a single point at which a complete file becomes available, without holding SQLite's writer lock during a network transfer.

## Decision

One MyLink server owns a persistent volume. SQLite decides admission and visibility. The filesystem holds the bytes under a random name from the first write through deletion. Publishing changes which database row refers to the file. This avoids moving a file between directories while trying to commit a separate database transaction.

### System boundary

```mermaid
flowchart LR
    Sender[Sender browser] -->|HTTPS| Proxy[Trusted reverse proxy]
    Admin[Administrator browser] -->|HTTPS| Proxy
    Proxy -->|Private HTTP| Guard[Axum transport guard]
    subgraph Server[One MyLink server]
        Guard --> Auth[Session and role checks]
        Guard --> Static[Public React assets]
        Auth --> Storage[Storage handlers]
        Auth --> Accounts[Account removal]
        Accounts --> Removal[Removal and cleanup]
        Timer[Startup and periodic maintenance] --> Removal
        Storage --> Removal
        Storage --> Writer[Streaming writer]
        Storage --> Log[Safe events]
        Removal --> Log
    end
    subgraph Volume[Persistent Docker volume]
        DB[(SQLite)]
        Files[Private files]
        Logs[Rotated JSON logs]
    end
    Auth --> DB
    Storage --> DB
    Removal --> DB
    Writer --> Files
    Removal --> Files
    Log --> Logs
    Log --> Stdout[Standard output]
```

Only the public asset directory is mounted in Axum's static service. A file name is display data. It never participates in a path. The production server locks the private directory before startup recovery so a second process cannot discard a live writer's reservation. The recovery CLI can still update credentials. Keep the database, its journal and files together when backing up or replacing the container.

### Data model

```mermaid
erDiagram
    ACCOUNTS ||--o{ SESSIONS : authenticates
    ACCOUNTS ||--o{ RESERVATIONS : owns
    ACCOUNTS o|..o{ SHARE_RECORDS : "historical sender ID"
    OBJECTS ||--o| RESERVATIONS : "before publication"
    OBJECTS ||--o| SHARES : "after publication"
    SHARE_RECORDS ||--o| SHARES : "while active"
    STORAGE_SETTINGS ||..o{ COOLDOWNS : "keys route digest"
    ACCOUNTS o|..o{ AUDIT_EVENTS : "actor snapshot"
    ACCOUNTS {
        int id PK
        string name UK
        string role
    }
    SESSIONS {
        string digest PK
        int account_id FK
        int expires_ms
    }
    OBJECTS {
        string object_id PK
        int bytes
        string share_id UK "optional log correlation"
    }
    RESERVATIONS {
        string upload_id PK
        string object_id FK,UK
        int sender_id FK
        string file_name
        string password_hash
        string reference
        int lifetime_seconds
        int start_by_ms "null while writing"
    }
    SHARE_RECORDS {
        string share_id PK
        int sender_id
        string reference
        int available_ms
        int last_full_ms
        int removed_ms
        string cause
    }
    SHARES {
        string share_id PK,FK
        string object_id FK,UK
        string route UK
        string file_name
        string password_hash
        int expires_ms
        int retries
        int interruption_seconds
    }
    COOLDOWNS {
        blob digest PK
        int until_ms
    }
    STORAGE_SETTINGS {
        int id PK
        int global_slots
        int sender_slots
        int file_bytes
        int total_bytes
        int retries
        int interruption_seconds
        int lifetime_seconds
        int cooldown_seconds
        blob cooldown_key
    }
    AUDIT_EVENTS {
        int id PK
        int actor_id
        string action
        string target
        int previous_value
        int new_value
    }
```

The diagram abbreviates identity and audit columns. Dotted lines indicate logical associations. No cooldown row points back to a share. The [migration](../../backend/migration/src/m20270101_000003_storage.rs) defines the physical constraints.

| Value | Generated when | Where it can appear |
| --- | --- | --- |
| Upload ID | Reservation | Authenticated sender's upload and abort requests |
| Object ID | Reservation, independently | Database and private path only |
| Share ID | Publication, independently | Owner result, permitted management views, audit and operational logs |
| Route | Publication | Owner result and recipient URL |
| Reference | Supplied by sender | Owner result and owner history only |

The three opaque IDs each use 32 independently generated random bytes. The route generator takes five independent 11-bit indices from the OS random source and looks up lowercase words in the 2,048-entry English BIP-39 list. This gives 55 random bits before collision checks. A sender cannot supply candidates. Share passwords use the bounded Argon2id worker pool with a new salt per hash. The account minimum length remains specific to accounts.

### One upload

```mermaid
sequenceDiagram
    actor S as Sender
    participant API as Axum
    participant DB as SQLite
    participant FS as Private storage
    S->>API: POST /api/uploads with metadata and exact byte count
    API->>API: Authenticate, validate and hash optional password
    API->>DB: Acquire writer lock and recheck session
    API->>DB: Check settings, slots and charged bytes
    alt Limit exceeded
        DB-->>API: Roll back
        API-->>S: 422 with limit and maximum
    else Admitted
        API->>DB: Commit object and reservation
        API-->>S: 201 with upload ID and start deadline
        S->>API: PUT raw file to upload ID
        API->>DB: Check owner and mark single writer
        API->>FS: Create exclusive file under object ID
        loop Each body chunk
            API->>API: Check chunk fits remaining bytes
            API->>FS: Write chunk
        end
        alt Short, overrun, interrupted or failed
            API->>DB: Retire reservation
            API->>FS: Attempt deletion
            API-->>S: Failure if connected
        else Exact length
            API->>FS: Flush and sync file and directory
            API->>DB: Lock and recheck session and reservation
            loop Until a route wins
                API->>DB: Check keyed cooldown and insert under unique constraint
            end
            API->>DB: Commit share record, active row and reservation retirement
            API-->>S: Share ID, route, reference and server times
        end
    end
```

**Admission.** SQLite serializes the check and insertion through the existing identity writer transaction. Slots equal reservations plus active records, scoped by immutable sender ID for the personal check. Charged bytes equal the sum of all objects. Publication replaces a reservation with one active record and retains the same object. No floating point values enter either limit check.

**Streaming.** An unstarted reservation expires after ten minutes. A started upload has a 60-second wait limit for the next body chunk. These are upload housekeeping choices, independent of recipient retry timers. The worker owns cleanup even if the HTTP handler disappears. A second PUT cannot become a writer. Other users can reserve, cancel and publish during the transfer.

**Publication.** The commit is the point of visibility. An abort or account deletion that commits first removes the reservation, so publication cannot proceed. If publication wins, an upload abort finds no reservation. Cancellation then uses the share ID and owner permission. A lost response after commit can leave an active share until cancellation or expiry. Phase 6's owner list will make it discoverable.

**Settings.** A reservation freezes its accepted lifetime and capacity. The clock starts at publication, when retry count and interruption duration are also captured for phase 5. Removal reads the current cooldown. Lowering a limit can block new reservations without evicting admitted files. A settings PUT replaces the complete policy and audits each changed field with integer old and new values in one transaction.

## Consequences

This model favors a single self-hosted installation. Running multiple API replicas would require shared coordination for in-flight writers and recovery. A proxy that buffers the full request would create another copy outside this accounting model. Stream requests through the proxy and permit the configured upload size. The server always checks actual bytes.

See the [API contract and tests](../implementation/03-storage.md#server-api) and [ADR 0007](0007-removal.md) for the failure cases.

# ADR 0007 — Disable access in SQLite and retry deletion until the file is gone

Proposed for [phase 3](../implementation/03-storage.md) · [Storage model](0006-storage.md) · [History and audit](0005-history-and-audit.md)

## Context

SQLite cannot roll back a filesystem unlink. Deleting first risks a live link with a missing file on rollback. Deleting last without a durable record risks an untracked file after a crash. Retaining an entire share until the filesystem recovers would keep sensitive metadata and tie up a slot.

## Decision

Use the [objects table](0006-storage.md#data-model) as the storage ledger and the deletion queue. Treat an object with neither a reservation nor an active share as pending deletion. No operation can attach a new reservation to an existing pending object. The queue contains only the opaque object identifier, charged bytes and the published share ID when available for failure correlation. A worker can reconstruct the queue without reading user text or scanning the filesystem.

```mermaid
stateDiagram-v2
    [*] --> Reserved: Commit slot and bytes
    Reserved --> Writing: Owner starts PUT
    Reserved --> Pending: Abort or start deadline
    Writing --> Pending: Failure or abort
    Writing --> Published: Exact length and commit
    Published --> Pending: Cancel or expire
    Pending --> Pending: Removal failed
    Pending --> [*]: Unlinked or already absent
    note right of Pending
        No slot or access
        Byte charge remains
    end note
```

On startup all unfinished reservations move to pending. Removing an account takes every reservation and active share for that account through these same transitions. A writer checks cancellation while waiting for the next chunk. The deletion worker waits for that writer to close before unlinking.

### Example — an administrator cancels a share

```mermaid
sequenceDiagram
    actor A as Administrator
    participant API as Axum
    participant DB as SQLite
    participant W as Cleanup
    participant FS as Private files
    A->>API: DELETE with authenticated session and share ID
    API->>DB: Acquire writer lock and check current role
    alt Denied
        API->>DB: Roll back and record denial separately
        API-->>A: Reject without share details
    else Authorized and active
        API->>DB: Record removal time and cause
        API->>DB: Insert route HMAC and cooldown deadline
        API->>DB: Delete active row and append audit event
        alt Audit fails
            API->>DB: Roll back all changes
            API-->>A: Failure
        else Commit succeeds
            DB-->>API: Link disabled and slot free
            API->>W: Find unreferenced objects
            W->>FS: Unlink opaque object
            alt Removed or already absent
                W->>DB: Delete object and release bytes
            else Filesystem error
                W->>W: Log share ID and retry on later sweeps
            end
            API-->>A: 204
        end
    end
```

### Independent clocks

| Clock | Starts | Effect at the deadline |
| --- | --- | --- |
| Link lifetime | Publication | Access checks reject the share at equality. A sweep retires idle shares. |
| Route cooldown | Logical removal | Delete the digest. A new publication can use those words immediately. |
| Share history | Logical removal | Delete the record including the private reference after seven days. Phase 6 adds controls. |
| Audit retention | Audit event | Apply the independent root policy, 90 days by default. |
| Physical deletion | After commit | Retry failures on each maintenance pass, independent of all retention policies. |

The service runs maintenance before serving, once per second while running and before admission. Owner read and cancellation check the deadline in their transaction. Publication also removes elapsed cooldowns before allocating a route. Timers do not extend access between sweeps.

The cooldown key lives in the persistent SQLite settings row. The two cooldown fields are HMAC-SHA256 over the route words and an absolute deadline. They contain no sender or share ID. A database backup includes the key and needs the same protection as active links.

### Crash and restart

| Last durable action | Recovery |
| --- | --- |
| Reservation committed, file never created | Remove the reservation. A missing file releases the charge. |
| Partial or complete file written without publication | Drop the reservation and its reference. Unlink the object. |
| Publication committed | Keep the original ID, route, file and expiry. Retire if expired. |
| Logical removal committed | Keep access disabled, retry unlink and preserve the existing history entry and deadline. |
| Unlink succeeded, ledger update missing | An absent file counts as success on retry. |

These guarantees cover process failure with one intact persistent volume. They do not restore files lost to disk failure or operator deletion.

### Privacy and later transfer phases

The active row holds the file name, password hash and plaintext route. Its deletion leaves only the share ID, immutable sender ID, private reference, event times and cause in the history record. A non-null last full-send timestamp means MyLink sent a complete file. This remains true if a later retry fails. The history record survives account deletion. A new account using the same name has a different ID.

Phase 4 will bind recipient unlocks to the active share. Phase 5 will bind claims and streams to it, exclude live streams from ordinary expiry sweeps, and pass the retry deadline and retry count outcomes through the same removal transaction. There is no recipient or download API in phase 3. The [lifecycle code](../../backend/src/storage/lifecycle.rs) and [tests](../../backend/src/storage/tests.rs) are the starting points for those changes.

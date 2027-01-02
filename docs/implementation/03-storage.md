# 3. Storage and share lifecycle

[Plan](README.md) · [Next phase](04-share-and-receive.md) · [PRD §3](../../PRD.md#3-file-upload) · [PRD §7](../../PRD.md#7-limits-and-storage) · [PRD §9](../../PRD.md#9-share-removal-and-restart)

Make capacity, publication and removal consistent across simultaneous uploads and process failures. Provide the server operations that the Share page will call under [ADR 0004](../adr/0004-share-visibility.md).

## Required UI components

Finish [roadmap items 18–23](../design/component-roadmap.md#phase-2--authentication-and-file-handoff) through Tested. Build FileSummary before FileDropzone, UploadProgress and DownloadPanel. Add ShareLink and RetryPanel. Exercise synthetic selection, cancellation, copy failure, protected content, active transfer and retry boundaries. Verify App in phases 4 and 5 as the pages consume these patterns.

## Implementation

1. Migrate settings, reservations, shares, file references, cooldowns and history. Expose validated administrator settings through the API. Use integer bytes and server timestamps. Persist the cooldown hash key across container replacement.
2. In one database transaction check limits and reserve a slot and bytes. Require an active sender session. Store only a salted hash for an optional share password. Stream into private storage under a generated identifier. Check the actual length before committing publication. Serialize publication against cancellation and account removal.
3. Allocate the route with a unique database constraint and a cooldown check. Retry collisions automatically. Commit the share, start its lifetime and retire the reservation together. Inject candidate routes in tests to force races.
4. Implement one removal operation for cancellation, expiry and later retry outcomes. Disable access, invalidate authorization, record minimal history and cooldown, and queue physical deletion durably. Keep only the opaque storage reference and accounting needed for pending cleanup. Reconcile failed writes and deletions on startup.
5. Generate a random, unique share ID independently of the route and storage path. Persist the optional sender reference separately from file metadata. Reject references over 100 characters. Drop the reference on upload failure and purge it with the history entry after removal. Key ownership by immutable account ID so a reused name cannot inherit records.
6. Extend phase 2a logging with the resolved share ID on publication, cancellation, expiry and cleanup failures. Audit administrative cancellations and setting changes in the same transaction as each change. Keep sender text and file details out of both logs.
7. Run deadline cleanup and check deadlines on access. Connect account removal to upload and share cancellation now. Apply default history retention from first use and expose its controls in phase 6.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| LM-01, LM-02, LM-03, LM-04 | Administrator-adjustable defaults are 10 installation shares, 3 per sender, 3.0 GB per file and 10.0 GB total. Administrators sharing files consume the same capacity. |
| LM-05, LM-06, LM-07, LM-16 | Administrators can change 3 retries, 10 minutes after interruption, 24 hours maximum lifetime and 15 minutes of cooldown. Verify changed values in the operations that use them. |
| LM-08 | An omitted lifetime uses the maximum. Accept a shorter positive lifetime, reject zero, negative or excessive values. Start timing at publication. |
| LM-09, LM-10, LM-12 | Before receiving bytes, count active shares and reservations once each against both slot limits and reserve storage. Reject excess with the applicable limit. Publication replaces exactly one reservation. |
| LM-11, LM-13, LM-15 | Count received bytes exactly using 1 GB = 1,000,000,000 bytes. Stop and clean up overruns. Release slots on abort or removal. Keep undeleted bytes charged until physically erased. |
| UP-13, UP-14, UP-15, UP-16, SC-02 | The server securely generates 3–5 random lowercase words separated by single hyphens using a cryptographically secure generator. Senders cannot choose them. Links contain no file name, password or cookie secret. Reserve a unique installation-wide route before returning it, skipping active and cooling routes even under contention. |
| UP-17 | Each published share has a distinct ID stable across removal and restart. Return it with the sender’s publication result. Check authorization independently of the ID. |
| SC-05 | Files are outside the web root. A sender-supplied name never becomes a storage path. Direct static requests cannot retrieve files. |
| RM-01, RM-02 | Removal immediately disables link and claim. Delete the file, record any failure safely and retry until successful. Failed deletion never restores access. |
| RM-07, RM-08, RM-09 | Erase file details, route, share password hash and claim. History retains only share ID, sender ID, optional owner-only reference, availability and removal times, last full-send time if any, whether a full send occurred and cause (cancellation, link expiry, retry time limit or retry count limit). |
| RM-13, RM-14, RM-15 | Removal starts a slot-free cooldown containing only a keyed route hash and deadline. Restart preserves it. Erase at the deadline or on startup if elapsed during downtime, permitting reuse. |

## Verification

- **T16, T17** — Race two senders for slot 10, abort the winner and reuse the slot. With 8.0 GB stored, reject 3.0 GB and accept 2.0 GB.
- Set 2.5 GB through the administrator API. Accept 2,500,000,000 bytes and reject one byte more. Check both display as 2.5 GB in FileSummary and repeat on the integrated pages.
- **T33, T34** — Force the same candidate just before and exactly at 15 minutes. Repeat with a five-minute cooldown and restart after three minutes.
- **T49** — Reuse a route after cooldown and restart. Verify two distinct IDs, no access by ID alone and no new data in the cooldown record.
- Simulate a failed unlink, a restart and eventual successful cleanup. Assert the link remains disabled, bytes stay charged until deletion and exactly one history entry exists.

## Server API

See [ADR 0006](../adr/0006-storage.md) for the system, schema and upload sequence. [ADR 0007](../adr/0007-removal.md) covers removal, restart and retention.

All endpoints require an active session after any mandatory password change. Send `X-MyLink: 1` on mutations. JSON inputs use integer bytes and seconds. Server timestamps use Unix milliseconds.

| Request | Permission and result |
| --- | --- |
| `GET /api/storage/settings` | Administrator. Returns the eight limits below. |
| `PUT /api/storage/settings` | Administrator. Replace the complete policy. Audit each change atomically. |
| `POST /api/uploads` | Sender. Reserve one slot and the declared bytes. Returns 201 with `upload_id` and `start_by_ms`. |
| `PUT /api/uploads/{upload_id}` | Owner. Send raw file bytes once. Returns 200 with `share_id`, `route` including the leading slash, `reference`, `available_ms` and `expires_ms` after commit. |
| `DELETE /api/uploads/{upload_id}` | Owner. Abort a reservation or in-flight upload. Returns 204. |
| `GET /api/shares/{share_id}` | Owner. Returns the publication fields plus `file_name` and `bytes` while active. |
| `DELETE /api/shares/{share_id}` | Owner. Cancel an active share. Returns 204. |
| `DELETE /api/admin/shares/{share_id}` | Administrator. Cancel an active share with audit. Returns 204 and no file details. |

Example reservation body

```json
{
  "file_name": "inspection.pdf",
  "bytes": 24000000,
  "reference": "North bridge",
  "lifetime_seconds": 3600
}
```

Only the name and byte count are required. A reference accepts up to 100 Unicode scalar values. Omit `password` for an unprotected share or supply a nonempty string of up to 1,024 UTF-8 bytes. Omit the lifetime to use the configured maximum. The Share page will join the returned route to its own HTTPS origin and keep the ID and reference separate.

Default administrator policy

```json
{
  "global_slots": 10,
  "sender_slots": 3,
  "file_bytes": 3000000000,
  "total_bytes": 10000000000,
  "retries": 3,
  "interruption_seconds": 600,
  "lifetime_seconds": 86400,
  "cooldown_seconds": 900
}
```

Byte limits are positive multiples of 100,000,000 up to the largest safe JavaScript integer. Counts and durations are positive 32-bit unsigned integers, with zero also allowed for retries. A rejected reservation reports 422 with the applicable setting name in `limit` and its exact `maximum`. Other invalid inputs can return 422 without a limit. A missing session returns 401 and insufficient permissions return 403. Owner lookups use 404 for absent, expired and other senders' records.

## Implementation evidence

- [Server tests](../../backend/src/storage/tests.rs) exercise direct Axum requests, SQLite state and real private files with an injected clock and candidate routes. Run `cargo test --workspace --locked` from `backend/`.
- [Deployment checks](../../deploy/tests/operations.sh) send a 2 MiB body through both HTTPS proxies, replace the service, verify the owner's record and check operational and administrative logs for leaks.
- [Component PR #23](https://github.com/robert-girard/MyLink/pull/23) includes the six handoff components, stories and reviewed screenshot references. Physical device and screen reader checks remain open. Integrated pages follow in phases 4 and 5.
- A local release-binary check used an isolated directory and streamed zero-filled bodies. A 2,500,000,000-byte file published and a reservation one byte larger failed. With the per-sender slot limit raised to four, published files of 3, 3 and 2 GB left 2 GB available. A further 3 GB reservation failed. A 2 GB upload succeeded and the files totaled exactly 10,000,000,000 bytes. Cancellation left the directory empty.

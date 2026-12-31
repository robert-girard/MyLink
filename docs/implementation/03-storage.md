# 3. Storage and share lifecycle

[Plan](README.md) · [Next phase](04-share-and-receive.md) · [PRD §3](../../PRD.md#3-file-upload) · [PRD §7](../../PRD.md#7-limits-and-storage) · [PRD §9](../../PRD.md#9-share-removal-and-restart)

Make capacity, publication and removal consistent across simultaneous uploads and process failures. Provide the server operations that the Share page will call.

## Required UI components

Finish [roadmap items 18–23](../design/component-roadmap.md#phase-2--authentication-and-file-handoff) through Tested. Build FileSummary before FileDropzone, UploadProgress and DownloadPanel. Add ShareLink and RetryPanel. Exercise synthetic selection, cancellation, copy failure, protected content, active transfer and retry boundaries. Verify App in phases 4 and 5 as the pages consume these patterns.

## Implementation

1. Migrate settings, reservations, shares, file references, cooldowns and history. Expose validated administrator settings through the API. Use integer bytes and server timestamps. Persist the cooldown hash key across container replacement.
2. In one database transaction check limits and reserve a slot and bytes. Require an active sender session. Store only a salted hash for an optional share password. Stream into private storage under a generated identifier. Check the actual length before committing publication. Serialize publication against cancellation and account removal.
3. Allocate the route with a unique database constraint and a cooldown check. Retry collisions automatically. Commit the share, start its lifetime and retire the reservation together. Inject candidate routes in tests to force races.
4. Implement one removal operation for cancellation, expiry and later retry outcomes. Disable access, invalidate authorization, record minimal history and cooldown, and queue physical deletion durably. Keep only the opaque storage reference and accounting needed for pending cleanup. Reconcile failed writes and deletions on startup.
5. Run deadline cleanup and check deadlines on access. Connect account removal to upload and share cancellation now. Apply default history retention from first use and expose its controls in phase 6.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| LM-01, LM-02, LM-03, LM-04 | Administrator-adjustable defaults are 10 installation shares, 3 per sender, 3.0 GB per file and 10.0 GB total. Administrators sharing files consume the same capacity. |
| LM-05, LM-06, LM-07, LM-16 | Administrators can change 3 retries, 10 minutes after interruption, 24 hours maximum lifetime and 15 minutes of cooldown. Verify changed values in the operations that use them. |
| LM-08 | An omitted lifetime uses the maximum. Accept a shorter positive lifetime, reject zero, negative or excessive values. Start timing at publication. |
| LM-09, LM-10, LM-12 | Before receiving bytes, count active shares and reservations once each against both slot limits and reserve storage. Reject excess with the applicable limit. Publication replaces exactly one reservation. |
| LM-11, LM-13, LM-15 | Count received bytes exactly using 1 GB = 1,000,000,000 bytes. Stop and clean up overruns. Release slots on abort or removal. Keep undeleted bytes charged until physically erased. |
| UP-13, UP-14, UP-15, UP-16, SC-02 | The server securely generates 3–5 random lowercase words separated by single hyphens using a cryptographically secure generator. Senders cannot choose them. Links contain no file name, password or cookie secret. Reserve a unique installation-wide route before returning it, skipping active and cooling routes even under contention. |
| SC-05 | Files are outside the web root. A sender-supplied name never becomes a storage path. Direct static requests cannot retrieve files. |
| RM-01, RM-02 | Removal immediately disables link and claim. Delete the file, record any failure safely and retry until successful. Failed deletion never restores access. |
| RM-07, RM-08, RM-09 | Erase file details, route, share password hash and claim. History retains only sender ID, availability and removal times, last full-send time if any, whether a full send occurred and cause (cancellation, link expiry, retry time limit or retry count limit). |
| RM-13, RM-14, RM-15 | Removal starts a slot-free cooldown containing only a keyed route hash and deadline. Restart preserves it. Erase at the deadline or on startup if elapsed during downtime, permitting reuse. |

## Verification

- **T16, T17** — Race two senders for slot 10, abort the winner and reuse the slot. With 8.0 GB stored, reject 3.0 GB and accept 2.0 GB.
- Set 2.5 GB through the administrator API. Accept 2,500,000,000 bytes and reject one byte more. Check both display as 2.5 GB in FileSummary and repeat on the integrated pages.
- **T33, T34** — Force the same candidate just before and exactly at 15 minutes. Repeat with a five-minute cooldown and restart after three minutes.
- Simulate a failed unlink, a restart and eventual successful cleanup. Assert the link remains disabled, bytes stay charged until deletion and exactly one history entry exists.

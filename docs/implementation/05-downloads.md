# 5. Downloads and recovery

[Plan](README.md) · [Next phase](06-management.md) · [PRD §5](../../PRD.md#5-download-control) · [PRD §9](../../PRD.md#9-share-removal-and-restart)

Complete the browser-to-browser handoff. The server decides who owns the claim, whether a stream may start and when the file must disappear.

## Required UI components

Integrate DownloadPanel, RetryPanel and ReceivePage with FileSummary, Button, Alert, StatusBadge and Countdown. Verify the active, interrupted, sent, retryable, expired and unavailable states. Use browser download progress. Describe a full transfer as “File sent” because the server cannot confirm a local save.

## Implementation

1. Recheck availability, unlock and expiry inside the transaction that accepts an attempt. Bind the first claim to a secret in a Secure, HttpOnly cookie. Scope claims and unlocks to immutable share IDs so route reuse cannot transfer access.
2. Atomically mark one stream active and consume a retry only on accepted retries. Return the attachment from private storage. Track actual send progress, disconnect, idle timeout and explicit cancellation.
3. Persist stop time, outcome and remaining retries. Resolve cancellation, expiry and exhaustion before scheduling another attempt. When retryable, show the earlier of the retry deadline and link expiry. Ignore obsolete timer callbacks after a retry starts.
4. Correlate starts, interruptions, retries and full sends using the same share ID and distinct request IDs. Keep the ID and reference out of recipient responses, including attachment headers and errors. Preserve the last full-send time even if a later retry fails. Record the final removal cause separately.
5. Reconcile incomplete work before accepting traffic after restart. Reuse the removal and history operations that handle live transfers. Connect the live Receive page to server state across reloads and rotation.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| RX-06, RX-07, RX-09, UI-10 | Warn before download that only this browser profile can retry. Show progress and give only the claiming profile **Retry**, remaining count and time limit during its window. **Download** fills phone content width. Long names and links wrap completely. |
| SC-03 | Browser connections use HTTPS. The claim cookie has both Secure and HttpOnly attributes. |
| DL-01, DL-02, DL-03 | Exactly one concurrent initial request wins. The cookie identifies the profile across IP changes. Another profile with link and password cannot retry. Losing the cookie leaves the claim inaccessible to everyone. |
| DL-04, DL-05, DL-06, SC-06 | Reject overlapping streams and ranges. Start each retry at byte zero. Only accepted retries reduce the count. Serve files solely as downloads, with no user-selected host path or directory browsing. |
| DL-07, DL-08, DL-09, DL-10 | Stop after 60 seconds with no file data. A disconnect before completion or stall gives 10 minutes by default from interruption. Sending the last byte without error gives 1 minute. Accepting a retry stops the old timer. Neither outcome resets the count. |
| DL-11, DL-12, DL-13, DL-14 | Accept attempts strictly before applicable deadlines. Remove when the last attempt stops, the retry window closes or an idle link expires. An active stream may finish past expiry, then removal is immediate. Never reopen a claimed share. |
| DL-15 | Sender or administrator cancellation immediately stops the stream, removes the share and denies subsequent retries. |
| RM-03, RM-04, RM-05, RM-06 | Preserve expiry, claim, count and existing retry deadlines. Clean interrupted uploads and remove expired shares and interrupted final attempts before serving. Only an interrupted, still-eligible stream gets a fresh interruption window starting at service availability. |
| RM-16 | A reused URL opens the new share. Old credentials for a prior unlock or claim confer no access to it. |

## Verification

- **T04, T05, T06** — Preview, unlock in two contexts and race Download. Reject the second stream. Change networks, restart from zero with two retries left, then separately test cookie loss.
- **T07, T08, T09, T10** — Assert the last valid second and exact cutoff after full send and stall. End the fourth attempt both ways. Cross a 15-minute expiry during an active stream.
- **T12, T13** — Restart during retry 1 with only four minutes left before expiry, then during a separate stream with time for the full interruption window. Also restart while idle in a retry window and during the final attempt.
- After a full send followed by a failed retry, check history for both the last full transfer and the final cause. Verify the recipient cannot see the ID or reference and that only the ID appears in operational records.
- **T25, T35, T41** — Run picker through download across the [full matrix](07-release.md#interface-verification), reuse a protected route with a new password, and rotate a device during password delay and retry. Check claim, deadlines and count.

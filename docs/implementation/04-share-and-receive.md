# 4. Share and Receive

[Plan](README.md) · [Next phase](05-downloads.md) · [PRD §3](../../PRD.md#3-file-upload) · [PRD §4](../../PRD.md#4-recipient-access) · [PRD §8](../../PRD.md#8-access-control)

Connect a signed-in sender to an anonymous recipient through a working link. The boundary of this phase is the recipient's decision to download. Phase 5 implements the transfer.

## Required UI components

Compose [roadmap items 24–25](../design/component-roadmap.md#phase-3--sender-and-recipient-workflows) from the tested controls. SharePage uses Navigation, FileDropzone, FormField, TextInput, PasswordInput, Select, UploadProgress and ShareLink. ReceivePage uses PasswordInput, PasswordDelay, DownloadPanel and RetryPanel. Both reuse Panel, Button and Alert. Exercise download and retry transitions in stories before connecting them to live streams.

## Implementation

1. Add authenticated reserve, upload and abort handlers. Keep selection and form data independent of layout. Start progress on explicit submit, surface the server's limit errors and handle cancellation, disconnect and failure through the same cleanup path.
2. Add the optional private reference field before submit. Show the share ID separately from the complete URL after publication. Serve the public Receive page on a direct visit to the generated route, including refresh in the Docker build. Keep API and static asset routing distinct.
3. Return only the state the current recipient may see. Keep protected metadata on the server. Scope unlocks to the current share instance and profile. Reuse the login delay logic with the share-specific key.
4. Connect unlocked and unavailable displays. Recheck availability on each request. Keep previews, metadata reads and password checks free of claim side effects.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| UP-01, SC-04 | Reject unauthenticated uploads and sessions still requiring password change. Verify only salted hashes persist for both password types and that application and proxy logs omit passwords, routes and cookie secrets even on errors. |
| UP-02, UP-03, UP-04 | A rounded dotted area supports drop, tap and **Select file**. One activation opens one picker. Reject folders and multiple files. Show name, size and estimated time or “No estimate available”. |
| UP-05, UP-06, UP-07 | Password is optional. Mismatches prevent submission. Only **Share** starts upload. Show progress bar, percentage sent and estimated time remaining. |
| UP-08, UP-09, UI-13 | Only a complete file yields a working Receive link. Show the full link and **Copy link** even without a share menu. Clipboard and any optional device share action receive only the original URL. |
| UP-18, RX-10 | Allow an omitted reference or up to 100 characters. Preserve it on rotation. Keep it and the ID out of the URL, copy and share actions, public UI, headers, previews and recipient API responses even after unlock. |
| UP-10, UI-12 | Progress and **Cancel upload** stay visible throughout upload. Cancel, disconnect or fault stops receipt, removes partial data, releases capacity and produces no link. Faults show an error. |
| RX-01, RX-02, RX-03, RX-04, RX-08 | Public or correctly unlocked shares show name, size and **Download** without sign-in. Otherwise a protected share asks for a password and withholds bytes and details from markup, accessibility tree, title, previews, headers and API. Unavailable links give a generic error. |
| RX-05 | Opening, previewing or unlocking a link leaves it unclaimed. Only the explicit **Download** request can create a claim in phase 5. |
| SC-08, SC-12, SC-13 | Count failures per IP and link. Both login and Receive show server time remaining each second during a delay and allow another attempt at zero without reloading. |

## Verification

- **T01, T02, T20** — Check invalid selections and passwords, both valid selection methods, progress, copy and anonymous access. Exercise upload denial before mandatory password change and success afterward.
- **T03, T18, T28, T29** — Inspect protected responses and claim state after failure. Check independent links and exponential delays. On both forms test the blocked attempt halfway through four seconds, the one-hour cap and reset after success.
- **T30, T31, T32** — Open copied protected and public links, force active-route collisions and synchronize simultaneous publication of identical candidates. Each link resolves to its own file.
- **T50** — Verify absent, 100-character and oversized references in the form and API. Inspect the result, clipboard, device share payload and protected and public responses. Repeat with a real download in phase 5.
- **T38, T40, T42, T43** — Run cancellation across the [full matrix](07-release.md#interface-verification). On devices verify tap, rotation before and during upload, password entry on both screens, clipboard and any share menu.

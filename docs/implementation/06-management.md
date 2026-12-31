# 6. Management

[Plan](README.md) · [Next phase](07-release.md) · [PRD §6](../../PRD.md#6-accounts-and-permissions) · [PRD §7](../../PRD.md#7-limits-and-storage) · [PRD §9](../../PRD.md#9-share-removal-and-restart)

Give senders control of active shares and administrators control of the installation. Apply the [visibility rules](../adr/0004-share-visibility.md) and [history and audit design](../adr/0005-history-and-audit.md) across layouts.

## Required UI components

Build [roadmap items 26–34](../design/component-roadmap.md#phase-4--share-and-account-management) in order. Reuse Navigation, Dialog, EmptyState, Alert, StatusBadge and the shared form controls.

| Work area | Components |
| --- | --- |
| Active shares and sender history | ShareList, MySharesPage, AllSharesPage |
| Accounts | AccountForm, AccountList, AccountsPage |
| Configuration and records | SettingsPage, EventHistory, EventHistoryPage |

## Implementation

1. Return separate sender and administrator response shapes from the API. Render authorized data in one responsive list. Confirm cancellation and account removal with the record name and consequences. Restore focus after dismissal or removal.
2. Connect account creation, generated and manual temporary passwords, reset and role changes. Invalidate sessions and block publication when removing an account. Stop its uploads and streams through the shared cancellation path.
3. Connect every stored limit and retention option to Settings. Validate on the server, preserve input on failure and reload saved values on success. Test effects on new operations.
4. Add **Active** and **History** to My shares. Scope both queries to the signed-in account. Use the same retained share records for **Event history → Share activity**, omitting private references in the administrator query. Filter and search only authorized fields. Apply the same restrictions to counts and direct lookups.
5. Add **Administrative activity** to Event history for root. Search and filter by actor, action, target, time and result. Expose the independent audit retention setting to root only. Enforce permissions on every read and settings write. Offer no individual audit edits or deletions.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| UP-11, UP-12, UI-11 | My shares shows the share ID and optional reference on both tabs. Active includes file name, copyable link, status, expiry and cancellation. History shows times and outcome without active controls. Phones use one card per row and a collapsible administrator menu. |
| AC-06, AC-07, AC-08 | Administrators can see all active shares without a share password and cancel any. Include share ID, sender, name, size, status, start and expiry. Another sender's reference, link, password and contents are absent from UI and API. Administrators use ordinary sender privileges and limits for their own shares. |
| AC-12 | Account removal immediately cancels all its shares and streams, stops uploads, removes partial files and releases reservations. A concurrent completion cannot publish a surviving link. |
| LM-14 | Administrators can edit all eight limits. File and total storage values use decimal GB, one decimal place and 0.1 GB increments. Display rounding never affects byte comparisons. |
| RM-10, RM-11, RM-12 | Senders see their own history. Administrators can search all share activity by share ID, sender, time and outcome and set retention. Erase the record and reference at the deadline, by default seven days after removal. **No time limit** keeps history without delaying file deletion. |
| AU-03 | Only root can read, search or filter audit records in the UI and API. Deny access after a role or session change. No role can manually edit or erase an individual entry. |

## Verification

- **T11, T14, T19** — Cancel midstream as sender and remove the account as administrator in separate runs. Check protected metadata and forbidden fields. Cancel one of three shares and reuse the slot. Also cancel a live stream directly as administrator.
- **T21, T22, T23, T24** — Compare on-disk deletion and minimal history after a full send. Verify owner-only references, denial to unrelated senders, administrator access by ID, default seven-day expiry, unlimited retention after eight days and custom two-day expiry.
- **T27** — Set the limit to 2.5 GB through Settings. Both files display as 2.5 GB. Only the file at exactly 2,500,000,000 bytes succeeds. Reject one byte more.
- **T51, T52** — Verify both history views across roles and the full browser matrix. Attempt unauthorized searches and settings changes directly. Match a cancellation by ID across both tabs. Check audit records for setting changes and denials. Exercise separate expiry schedules across a restart.
- **T36, T37** — Run the [full matrix](07-release.md#interface-verification) with long names and links, copy and cancellation, menu dismissal, account creation and limit changes. Repeat phase 2 permission tests through the UI and verify direct API denial.

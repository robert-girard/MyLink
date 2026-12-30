# 6. Management

[Plan](README.md) · [Next phase](07-release.md) · [PRD §6](../../PRD.md#6-accounts-and-permissions) · [PRD §7](../../PRD.md#7-limits-and-storage) · [PRD §9](../../PRD.md#9-share-removal-and-restart)

Give senders control of active shares and administrators control of the installation. Verify that every action remains bound to the correct record and permission across layouts.

## Required UI components

Build [roadmap items 26–34](../design/component-roadmap.md#phase-4--share-and-account-management) in order. Reuse Navigation, Dialog, EmptyState, Alert, StatusBadge and the shared form controls.

| Work area | Components |
| --- | --- |
| Active shares | ShareList, MySharesPage, AllSharesPage |
| Accounts | AccountForm, AccountList, AccountsPage |
| Configuration and records | SettingsPage, EventHistory, EventHistoryPage |

## Implementation

1. Return separate sender and administrator response shapes from the API. Render authorized data in one responsive list. Confirm cancellation and account removal with the record name and consequences. Restore focus after dismissal or removal.
2. Connect account creation, generated and manual temporary passwords, reset and role changes. Invalidate sessions and block publication when removing an account. Stop its uploads and streams through the shared cancellation path.
3. Connect every stored limit and retention option to Settings. Validate on the server, preserve input on failure and reload saved values on success. Test effects on new operations.
4. Expose only retained history to administrators. Apply time-based purging from removal, including deadlines missed during downtime. Keep history retention independent of file cleanup and route cooldown.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| UP-11, UP-12, UI-11 | My shares lists only the sender's active files with full copyable link, name, status and expiry. Cancellation removes the correct record. Phones use one card per row and an administrator menu that opens and closes. |
| AC-06, AC-07, AC-08 | Administrators can see all active shares without a share password and cancel any. Include sender, name, size, status, start and expiry. Another sender's link, password and contents are absent from UI and API. Administrators use ordinary sender privileges and limits for their own shares. |
| AC-12 | Account removal immediately cancels all its shares and streams, stops uploads, removes partial files and releases reservations. A concurrent completion cannot publish a surviving link. |
| LM-14 | Administrators can edit all eight limits. File and total storage values use decimal GB, one decimal place and 0.1 GB increments. Display rounding never affects byte comparisons. |
| RM-10, RM-11, RM-12 | Only administrators can read history and choose a duration or **No time limit**. Erase entries at the configured deadline, by default seven days after removal. Unlimited retention keeps history indefinitely without delaying file removal. |

## Verification

- **T11, T14, T19** — Cancel midstream as sender and remove the account as administrator in separate runs. Check protected metadata and forbidden fields. Cancel one of three shares and reuse the slot. Also cancel a live stream directly as administrator.
- **T21, T22, T23, T24** — Compare on-disk deletion and minimal history after a full send. Verify access denial, default seven-day expiry, unlimited retention after eight days and custom two-day expiry.
- **T27** — Set the limit to 2.5 GB through Settings. Both files display as 2.5 GB. Only the file at exactly 2,500,000,000 bytes succeeds. Reject one byte more.
- **T36, T37** — Run the [full matrix](07-release.md#interface-verification) with long names and links, copy and cancellation, menu dismissal, account creation and limit changes. Repeat phase 2 permission tests through the UI and verify direct API denial.

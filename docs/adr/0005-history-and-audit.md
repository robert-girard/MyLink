# ADR 0005 — Share history and administrative audit in the UI

Accepted for [phase 2a](../implementation/02a-operations.md) and [phase 6](../implementation/06-management.md) · [History requirements](../../PRD.md#9-share-removal-and-restart) · [Audit requirements](../../PRD.md#operational-logs-and-administrative-audit)

## Context

A sender wants to know whether MyLink sent the whole file. An administrator needs the reason a link stopped working. Root may also need to know who cancelled it or changed a setting. These questions require different records, access checks and expiry dates.

## Decision

Store one final outcome per removed share and a separate SQLite audit record per administrative event. Reuse the existing My shares and Event history navigation. Keep [operational logs](0003-operational-logging.md) outside the product UI.

| Location | Audience | Content |
| --- | --- | --- |
| My shares → Active | Owner | Current shares with copy and cancel actions |
| My shares → History | Owner | [Share ID and private reference](0004-share-visibility.md), available and removed times, last full transfer if any, full-send status and removal cause |
| Event history → Share activity | Administrators and root | Same outcome and times with sender ID and share ID. Search and filter by ID, sender, time and outcome. |
| Event history → Administrative activity | Root only | Time, actor and role or server operator, action, target and result. Search and filter by these fields. Include safe before and after values for setting changes. |

Show transfer outcome separately from removal cause. A share can be fully sent and then cancelled during the retry window. Use **File sent** only when MyLink sent the last byte without error. A local save cannot be confirmed. Distinguish cancellation, link expiry, retry time limit and retry count limit.

### How a cancellation looks

Suppose the server finished sending a file at 14:02 UTC and an administrator cancelled the share at 14:02:30, during the retry window. The owner and the administrator see different fields from one retained outcome. Root can match it to a separate action by ID.

| View | Example entry |
| --- | --- |
| My shares → History | December invoices · `shr_7f3a92` · Available 14:00 · File sent 14:02 · Cancelled 14:02:30 |
| Event history → Share activity | Sender 18 · `shr_7f3a92` · Available 14:00 · File sent 14:02 · Cancelled 14:02:30 |
| Event history → Administrative activity | 14:02:30 · Administrator 7 · Cancel share · `shr_7f3a92` · Succeeded |

Use the same fields in wide tables and narrow cards. Display dates and time zones. Keep filters specific to each tab. Clear restricted data and search state when the session or permissions change. Treat a denied request separately from an empty list.

### Cancellation sequence

```mermaid
sequenceDiagram
    actor Admin as Administrator
    participant API as MyLink
    participant DB as SQLite
    actor Sender
    actor Root
    Admin->>API: Request cancellation by share ID
    API->>DB: Begin transaction and check actor and target
    alt Permission denied
        API->>DB: Roll back attempted change
        API->>DB: Record denial separately
        API-->>Admin: Denied
    else Authorized
        API->>DB: Disable access and record outcome, cooldown and cleanup
        API->>DB: Append audit event with actor and share ID
        alt Write fails
            API->>DB: Roll back all changes
            API-->>Admin: Cancellation failed
        else Commit succeeds
            DB-->>API: Committed
            API->>API: Stop stream immediately and start cleanup
            API-->>Admin: Cancelled
            Sender->>API: My shares history
            API-->>Sender: Own outcome and private reference
            Admin->>API: Share activity
            API-->>Admin: Outcome with share ID and sender ID
            Root->>API: Administrative activity
            API-->>Root: Cancellation with actor and share ID
        end
    end
```

Audit initialization, recovery, account creation and removal, resets, promotions, demotions, administrative cancellations, settings changes and denied administrative actions. Identify CLI and unattended setup as server operations. Never store credentials or personal labels in an audit row. An ordinary sender cancelling their own share produces a share outcome without an administrative action.

### Retention and permissions

- **Share history** defaults to seven days from removal. Administrators can set a duration or **No time limit**. Both views read the same retained record. Purging removes the reference too.
- **Administrative activity** defaults to 90 days from the event. Only root can change its retention in Settings. No role can edit or manually delete individual entries. An audit row can outlive its target. Retain the target ID without copying file details or restoring access.
- Enforce each deadline independently during operation and on restart. Neither policy delays file removal or extends route cooldown. Enforce read and settings permissions in the API, including searches and direct requests.

## Consequences and checks

Transactional recording makes a failed audit write visible to the operator and prevents an unaudited successful change. A single mixed timeline would expose actions to the wrong audience or couple the two retention schedules.

Run T47, T51 and T52. Include loading, empty, no matches, denied, failed and populated views. Exercise tab focus and keyboard navigation, long references, responsive cards and loss of authorization. Verify both expiry schedules with the server clock and a restart.

# ADR 0004 — Share identifiers, private references and visibility

Accepted for [storage](../implementation/03-storage.md), [handoff](../implementation/04-share-and-receive.md) and [management](../implementation/06-management.md) · [UP-17 and UP-18](../../PRD.md#identifying-a-share) · [RM-07 through RM-12](../../PRD.md#9-share-removal-and-restart)

## Context

A sender needs to recognize an old transfer after its file details have been erased. An administrator needs to trace the same transfer without learning a personal label or gaining access to the file. A share route can be reused after cooldown and can grant access while active.

## Decision

Keep three values separate.

| Value | Purpose | Lifetime |
| --- | --- | --- |
| Share route | Opens Receive under the normal password and claim rules | Disable and erase on removal. Only the keyed hash and deadline remain in cooldown. |
| Share ID | Random, unique correlation key independent of the route. Confers no permission. | Stable for one share through restart and removal. Each permitted record retains it for its own lifetime. |
| Sender reference | Optional private text of up to 100 characters. Never derive it from a file name. | Discard on upload failure. Otherwise erase with the sender’s share history record. |

Show the ID separately at publication. Copy and device share actions send only the URL. A sender can choose a reference without changing the link. Explain that the label survives file deletion until history expires.

### Visibility by context

| Context | Share ID | Reference | File details and link |
| --- | --- | --- | --- |
| Sender’s publication result and My shares → Active | Yes | Own only | Active details and link |
| My shares → History | Yes | Own only | Neither |
| All shares, including root | Yes | Hidden | Active metadata under AC-06. No link or contents through admin access |
| Event history → Share activity | Yes | Hidden | Neither |
| Administrative activity and operational records about a resolved share | Yes | Hidden | Neither |
| Recipient, including after claim | Hidden | Hidden | Uses the link. Details follow the Receive permission checks |

Administrators and root use My shares for their own references. Server operators have infrastructure access. This rule governs what MyLink discloses through its interfaces and logs.

```mermaid
flowchart TD
    Request[Request for removed shares] --> Session{Authorized session?}
    Session -->|No| Deny[Deny access]
    Session -->|Yes| View{Requested view}
    View -->|My shares| Own[Filter by signed-in sender ID]
    Own --> Personal[Return retained fields with own reference]
    View -->|Share activity| Admin{Administrator or root?}
    Admin -->|No| Deny
    Admin -->|Yes| Shared[Return retained fields without references]
```

Apply expiry, account scope and field restrictions in the server query before filtering, counting or returning results. Exclude references from administrator search, sorting and response payloads. Use immutable account IDs so reusing a deleted account name cannot expose its history. Never trust an owner ID supplied by the browser.

## Consequences and checks

Senders can recognize a transfer after removal without retaining the original file name. A sender may still type identifying text into a reference. Its privacy and expiry rules apply even then. A new share on a reused route receives a new ID and inherits no reference, claim or unlock.

Run T14, T21–T24 and T49–T51. Inspect API responses, page content, headers, link previews, clipboard and logs. Attempt direct lookup with another sender’s ID and search for a private reference as root. Neither operation may disclose the private record.

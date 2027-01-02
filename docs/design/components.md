# Components and interaction patterns

[Design system](README.md) | [Foundations](foundations.md) | [Responsive design](responsive.md)

Use shared React components for equivalent actions and information. The component names here describe their roles and provide a starting point for the component API. Compose these building blocks for every user role.

See the [component roadmap](component-roadmap.md) for the proposed component inventory, dependency order, individual acceptance criteria and implementation progress.

## Buttons and links

| Variant | Appearance | Examples |
| --- | --- | --- |
| Primary | Solid action background, white text, action hover and pressed colors | Share, Download, Copy link, Unlock, Save changes |
| Secondary | Surface background, outline border, action text, action tint on hover and pressed action text | Select file, Share link, Back |
| Tertiary | Clear background, action text, action tint on hover and pressed action text | Show password, Close menu |
| Destructive | Error text with error border, error tint on hover. Solid error background and white text for an irreversible confirmation, using danger hover and pressed colors. | Cancel share, Remove account |
| Disabled | Disabled background, muted text, no active interaction | Share while required fields are invalid, Unlock during a password delay |

Use a 6px radius, minimum 44px touch target, 12px vertical and 16px horizontal padding, semibold body type and an 8px icon gap. Allow button text to wrap. Use the highest-emphasis variant for the main action in each task. A destructive confirmation is the main action in its dialog.

Use native buttons for actions and underlined links for navigation. Apply visible focus to both. Keep actions keyboard accessible and expose disabled or busy state to assistive technology. When an action is temporarily unavailable, explain the reason near the control. Pending actions retain their position and accessible name, with nearby text describing the operation.

## Form controls

| Element | Specification |
| --- | --- |
| Label | Persistent, semibold body text above the control, 8px gap |
| Input / select | Surface background, 1px outline border, 6px radius, 12px horizontal padding, body type, 44px minimum height |
| Checkbox / radio | Native selection behavior, clear selected indicator and 44px minimum target including label |
| Helper text | Muted detail text, 4px below field |
| Invalid field | Error-colored border and adjacent error text, associated with the control |
| Disabled field | Disabled background, muted text, explanation when relevant |
| Password | Support show/hide, paste and password managers. Give the visibility control its own 44px target and accessible label. Use appropriate autocomplete attributes. |
| Numeric field | Show its unit with the label or control. Present the accepted range or increment in helper text where relevant. |

Use associated labels, `aria-describedby` for helper/error text, and `aria-invalid` for invalid fields. Use placeholders only for an example format. Retain entered values through validation and viewport changes. Keep validation feedback beside the field. After a failed submission, direct focus to the first invalid field or a linked error summary when needed.

Display storage limits in decimal GB with one decimal place. Use server-side exact bytes for comparison in accordance with LM-14 and LM-15. Show lifetime options with clear time units and the server-provided maximum.

## Identity

Use one narrow panel for sign-in or required password replacement. Keep the form near the top of the page and let it scroll when the screen keyboard opens. Pair the account field with current-password autocomplete on sign-in. Use new-password autocomplete on both replacement fields and supply the account name for password managers. On rejection, focus the invalid field after its message renders.

Place PasswordDelay beside the password field. Announce the failure and readiness once, with a separate silent timer. Disable submission for the affected account until zero. Never persist the password. On refresh, obtain the remaining time from the server.

Navigation uses a chain link beside the MyLink name. Public and temporary sessions see the identity alone. Collapse signed-in links below 1024px and restore focus to the menu button on Escape. Show the active destination with action tint and `aria-current`.

## File handoff

The file handoff is the primary visual pattern for both sender and recipient. Use one file panel with a clear current state. Its content changes at the existing position as the task progresses.

### File drop area

- Use a rounded 2px dotted outline, white surface and the 12px panel radius. Give it at least 144px height and responsive padding.
- Include a file icon, the instruction "Drag a file here" and a visible "Select file" control. The whole drop area activates the same native file picker once. Implement one accessible picker trigger to avoid competing nested interactive elements.
- On drag-over, use the action tint and action-colored dotted border.
- Support empty, drag-over, focus, selected and invalid states. Selecting a file reveals its full name, size and upload estimate. Allow replacement before uploading.
- Accept a single file. Show a field-level error if a folder or multiple files are selected. If the file exceeds a limit, identify the applicable limit. Keep the next valid selection available.

### File summary

FileSummary displays decimal sizes. From 1 GB it uses one decimal place, so 2,500,000,000 and 2,500,000,001 bytes both read 2.5 GB. FileDropzone compares the original byte count against the exact server limit. An invalid replacement clears the selection and reports the reason.

Show the file icon, name in semibold 18px type and a separate metadata line for size. Display the estimate for the sender and the appropriate status or browser claim notice for the recipient. Keep the file name left aligned and wrap long names including their extensions. Use a shrinkable text column (for example, `min-width: 0` and `overflow-wrap: anywhere`).

### Upload progress

- Show the file name, progress bar, sent percentage, estimated time remaining and "Cancel upload" together.
- Use an 8px progress track with a rounded end, an outline boundary and a teal fill from the measured byte count. Place the numeric percentage outside the bar in body text with tabular digits.
- Display "No estimate available" when an upload estimate cannot be calculated. An indeterminate indicator is appropriate while waiting for a measurable value. Expose its indeterminate state accessibly.
- While uploading, give the progress panel the space previously occupied by file selection and configuration. Preserve the selected file and form values in application state. Keep progress details and cancellation visible during transfer, including on narrow screens. Allow cancellation immediately before a share link exists.
- Use a native progress element or an equivalent named progressbar with an accessible value. Announce meaningful transitions such as completion or failure without announcing every percentage update.
- After successful upload, replace progress with the link result. Show an actionable error if the upload fails, and allow a new attempt when the server permits it.

### Link result

Show "Link ready", the complete link and a "Copy link" button. Use a selectable read-only text region for the URL that wraps inside the panel. Place expiry information nearby. On successful copy, show and announce "Link copied" without shifting the action. If copying fails, tell the sender to select and copy the link manually. An optional separate "Share link" action uses the device share menu and passes only the link.

Keep the copy action available while the result is available, including when the platform has no share menu or the sender dismisses it. The client must copy the original unmodified link. A link can appear only after the full upload succeeds.

## Transfer status and countdown

Use a compact text label or status pill supported by the semantic colors below. A status pill uses a tint background, contrasting text, pill radius and 4px vertical / 8px horizontal padding. Allow status labels to wrap.

| Status | Color role | Meaning |
| --- | --- | --- |
| Available | Action | Link is ready for a claim |
| Uploading / Downloading | Action | A transfer is active |
| Retry available | Warning | The claiming browser can retry within the deadline |
| File sent / Link ready | Success | The corresponding server operation succeeded |
| Expired / Canceled / Unavailable | Muted | The share is inaccessible |
| Upload interrupted / Invalid password | Error | An operation failed and needs attention |

Show actual time remaining as readable text with tabular digits, such as "Retry within 02:45" and "2 retries remaining." Format longer durations with hours where appropriate. Give the timer an accessible name with explicit units, such as “2 minutes 45 seconds”. Keep per-second live announcements off. Use the effective deadline from the server for the available action. Present dates with an unambiguous date, time and time zone, or identify the displayed time zone globally. Keep absolute expiry and remaining time distinguishable.

A visible password delay countdown updates once per second and enables the appropriate action at zero, without reloading the page. Announce the start of a delay and the availability of a new attempt. Preserve transfer state and deadlines when the viewport changes. For a completed download stream, use "File sent" because the server can confirm sending the last byte. Browser-native download UI reports progress and saving independently.

## Messages and empty states

| Message | Treatment | Example |
| --- | --- | --- |
| Field error | Error text adjacent to field | Passwords must match. |
| Operation error | Error text and icon on error tint, with recovery action where possible | Upload interrupted. Select the file to try again. |
| Warning | Warning text and icon on warning tint | Starting the download reserves this file for this browser profile. Only this profile can retry. |
| Success | Success text and icon on success tint | Link copied. |
| Information | Ink text on action tint | Your link expires in 24 hours. |
| Empty state | Plain heading and one relevant action | No active shares. Share a file to get started. |

Use 12px to 16px padding in banners and an 8px icon gap. Use a persistent message when a person needs to read it before acting. A short-lived confirmation may use a polite live status region. Announce new urgent errors once. Keep all messages within the available width.

Unavailable or protected receive states must use generic text such as "This link is unavailable" or "Enter the share password." Before successful authentication, omit file details, including names, sizes, file icons revealing type and metadata, from the rendered content, accessible names, page titles and server responses as required by RX-02 and RX-03. Keep the password error generic and show the delay beside the field.

## Navigation and page structure

Use a shared header with the MyLink name and an appropriate signed-in navigation. Keep Share and My shares available to senders, and All shares, Accounts, Settings and Event history available to permitted administrators. Group administration links in the expanded or collapsed navigation. Use a labeled menu button for narrow layouts, expose its expanded state, and restore focus on dismissal as described in the responsive guide.

The public Receive page has MyLink identity and its download task. Use semantic landmarks, a single page heading, ordered heading levels and an accessible way to skip repeated navigation.

## Lists, tables and record cards

Use a table when all meaningful columns and actions fit. Use labeled stacked record cards at narrower component widths. Give file name or account name the strongest type, align numeric columns and use dividers between desktop rows. Keep action groups associated with their record in both layouts. Use at least 12px row spacing and 16px card padding.

Use the same record data and permitted actions across layouts. In My shares, keep the share ID and private reference visible across Active and History. Only Active includes file details, a copyable link, status, expiry and cancellation. All shares includes the share ID, sender, file name, size, status and start/expiry times. Apply AC-06 and AC-07.

Event history offers Share activity to administrators and Administrative activity to root. Use the [history view rules](../adr/0005-history-and-audit.md) for fields and filters. Keep references out of both views. Make the selected tab and keyboard focus distinct and preserve the selected view across layout changes.

## Dialogs and irreversible actions

Use a modal confirmation for canceling an active share or removing an account. Name the affected record and state the consequence clearly, including any active download that will stop or shares that will be removed. Place the safe dismissal action first in reading order and the destructive action last. Use a solid destructive button for confirmation. Once the user confirms, apply the requested action promptly.

Use an accessible dialog name, focus containment, Escape dismissal and focus restoration. On a phone, allow the dialog to use the content width and scroll if needed. After success, move focus to a sensible remaining element if the original trigger is gone.

## Storybook coverage

Use the shared tokens in component previews. For each component, cover its applicable visual and interaction states. Preview at phone, tablet and desktop widths and test the 320px edge case.

| Component | Representative states |
| --- | --- |
| Buttons | Default, hover, pressed, focus, disabled, pending, destructive |
| Form fields | Empty, filled, focus, invalid, disabled, password visible, password hidden, password delay |
| Drop area / file summary | Empty, drag-over, keyboard activation, selected, invalid, long file name |
| Progress / countdown | Starting, determinate, indeterminate, near deadline, complete, interrupted, expired |
| Link result | Long link, copied, copy failed, share menu unavailable |
| Status / message | Each semantic role, multiline error, empty state |
| Navigation | Sender, administrator, expanded and collapsed menu, keyboard dismissal |
| Record list / dialog | Table and stacked cards, long data, restricted actions, confirmation, pending and failure |

Use realistic sample data such as `building-inspection-2026-12-30.pdf` and `https://example.test/river-lamp-oak-cloud-moon`. Use synthetic passwords and share links. Keep stories available for accessibility and interaction checks, and verify multi-component flows with Playwright.

## Share and Receive pages

Use the same narrow application shell and Navigation as sign-in. SharePage starts with one file picker. After selection it reveals the private reference, password, conditional confirmation, lifetime and Share action in order. A transfer replaces the form in place. Returning from cancellation preserves the selection and inputs. A successful result separates the selectable URL from the share ID and clears the form.

ReceivePage presents the password form alone while protected. Keep the server delay next to Unlock and show only generic feedback when a link becomes unavailable. DownloadPanel disables Download with a visible explanation until the application supplies the transfer action. Storybook previews the download, active transfer and retry interactions with synthetic callbacks.

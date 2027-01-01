# MyLink responsive design guide

[Design system](README.md) | [Release 1 requirements](../../PRD.md#responsive-design-and-accessibility) | [Acceptance tests](../../PRD.md#responsive-interface-tests)

## Layout

Start with one column at 320 CSS pixels. Use the space available to each component.
A narrow panel on a desktop can use the same layout as a phone.
The widths below guide layout changes. The interface must also work between these widths.
Use the gutter, form width and content width tokens in [Foundations](foundations.md).

| Viewport width in CSS pixels | Layout | Actions and navigation |
| --- | --- | --- |
| 320 to 479 | One column with stacked fields and cards | Full-width primary actions and a collapsible menu |
| 480 to 767 | One column with more space around the form | Full-width **Download** button and a collapsible menu |
| 768 to 1023 | One or two columns, as space permits | Keep related actions together. Collapse the menu if it crowds the content. |
| 1024 to 1439 | Centered content with expanded navigation | Use tables for lists when all columns fit. |
| 1440 and above | Centered content with a maximum width | Keep forms narrow. Give lists more space for names and actions. |

Keep the reading order and keyboard focus order consistent across layouts.
Allow vertical scroll. Wrap long names, links and messages inside their containers.
Show the full file extension. A line break must not change the text that **Copy link** copies.

## Reference layouts

Center the primary file panel on a wide canvas. Align its contents to the start edge and keep the current file and action together. The sender example shows the selected-file state before upload. The recipient example shows an available, unlocked share on a phone.

```text
Desktop / Share
+-----------------------------------------------------------+
| MyLink     Share     My shares                    Account |
+-----------------------------------------------------------+
|                                                           |
|              Share a file                                 |
|              +----------------------------+               |
|              | inspection-report.pdf      |               |
|              | 24 MB                      |               |
|              | About 8 seconds to upload  |               |
|              | [ Select file ]            |               |
|              +----------------------------+               |
|              Password (optional)                          |
|              [                          ]                 |
|              Confirm password                             |
|              [                          ]                 |
|              Link lifetime                                |
|              [ 24 hours                 ]                 |
|              [ Share                    ]                 |
|                                                           |
+-----------------------------------------------------------+

Phone / Receive
+-----------------------------+
| MyLink                      |
+-----------------------------+
| Receive a file              |
| +-------------------------+ |
| | inspection-report.pdf   | |
| | 24 MB                   | |
| +-------------------------+ |
|                             |
| Starting the download      |
| reserves this file for this |
| browser profile. Only this  |
| profile can retry.          |
|                             |
| [ Download                ] |
+-----------------------------+
```

Management pages use the broader content width so records can be compared. When the table can no longer fit, each record becomes a stacked card with its original information and actions.

```text
Wide / My shares
File             Status      Expiry            Link          Actions
-------------------------------------------------------------------
report.pdf       Available   Today, 18:00      https://...   [ Copy link ]
                                                             Cancel share

Narrow / My shares
+-----------------------------+
| report.pdf                  |
| Available                   |
| Expires Today, 18:00        |
| https://example.test/       |
| river-lamp-oak-cloud-moon    |
| [ Copy link ]               |
| Cancel share                |
+-----------------------------+
```

The abbreviated URL in the wide wireframe represents a full link that wraps in the implemented table. Use the same complete URL in each layout.

## Share

1. Show the dotted drop area with rounded corners and a visible **Select file** control.
   A tap anywhere in the area opens the file picker once. Keep drag and drop available on devices that support it.
2. After selection, show the file name, size and upload time estimate.
   Place the optional private reference and password fields and lifetime control before **Share**.
3. During the upload, keep the progress bar, percentage, time estimate and **Cancel upload** together.
   Keep the group visible without covering a field or its error message.
4. After the upload, show the share ID separately from the complete link with a prominent **Copy link** button.
   A separate **Share link** action can open the device share menu.
   Pass only the link to the menu. If the menu is unavailable or the sender closes it, keep the link and copy action available.

**Cancel upload** stops an upload before a link exists.
**Cancel share** removes an active share and stops its stream.
Keep cancellation controls apart from copy and download controls.

## Receive

For a protected share, keep file details out of the page and its accessibility tree until the password check succeeds.
Keep the password field, error message and countdown together.
The screen keyboard must leave the active field visible. Allow the user to scroll to the submit button.

Show the browser claim notice before **Download**. On a phone, give this button the full content width.
The browser can show download progress. During a retry period, place **Retry** beside the remaining time and retry count.
In a narrow layout, stack these items in reading order.

A change of width or orientation must not submit a form, restart a transfer or create a claim.
Keep the same transfer and server deadlines when the layout changes.

## Shares and administration

| View | Narrow layout | Access |
| --- | --- | --- |
| My shares | Stack one card per share. Wrap the ID and private reference in both tabs. | Owners can copy or cancel in Active and review times and outcomes in History. |
| All shares | Group the share ID, sender, file name, size, status and times with **Cancel share**. | Administrator permissions alone give no access to another sender’s reference, link, password or file contents. |
| Accounts | Group each account name and role with its permitted actions. | Apply the root administrator restrictions in [section 6](../../PRD.md#6-accounts-and-permissions). |
| Settings | Stack each label, value, unit and error message together. | Keep audit retention exclusive to root at every width. |
| Event history | Stack search and filters. Group each share outcome or administrative action in one card. | Administrators see Share activity. Only root sees Administrative activity. |

Use a labeled menu button on narrow screens. Indicate whether the menu is open.
When the menu closes, return focus to the button unless the user navigates to another page.
A change between a table and cards must preserve the selected record and available actions.

## Component review

Use the same React components for each layout. Give each component Storybook previews at phone, tablet and desktop widths.
Include the applicable default, focus, progress, error and completion states.
Use long file names, links and validation messages in the previews.

- Give buttons and form controls a target of at least 44 × 44 CSS pixels. The visible icon can be smaller.
- Use persistent field labels and visible keyboard focus. Provide a text explanation for each error.
- Support keyboard, touch and mouse input. Keep each action available without hover or drag.
- Give progress indicators accessible names and values. Announce a change of status without reading each countdown tick.
- Keep the same tasks available in portrait and landscape orientations.

## Verification

Use the [Playwright matrix](../../PRD.md#responsive-interface-tests) for the five viewport sizes and three browser engines.
Resize between test widths and check the layout on each side of a transition.
Check reflow at 400% zoom from a 1280 CSS pixel viewport.
On a phone and tablet, check the file picker, rotation, screen keyboard, password manager and optional share menu.

For the [WCAG 2.2](https://www.w3.org/TR/WCAG22/) review, record the page, state, criterion and result.
Include keyboard and screen reader checks for each user role.
The MyLink target size follows the [enhanced target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html) for buttons and form controls.
The release target for the full interface is Level AA.

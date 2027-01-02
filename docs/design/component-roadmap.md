# MyLink component roadmap

[Design system](README.md) | [Interaction specifications](components.md) | [Responsive layouts](responsive.md) | [Release 1 product requirements](../../PRD.md)

This document defines the planned React components for Release 1, their creation order, the conditions for accepting them in Storybook, and their progress into the application. Component names describe responsibilities and can be refined as the implementation develops.

The inventory covers the agreed foundation and MyLink components, plus the forms and page compositions that exercise them. Release 1 handles one file per share and one browser-profile claim, with retries governed by the server. Account access and administration follow the specific permissions in the PRD.

The HTML showcase and the Vite/Storybook starter examples are design references and scaffolding. Production component and story files live together in [frontend/src/components](../../frontend/src/components/) as `Name.tsx` and `Name.stories.tsx`. Each implementation PR records verification. Leave Tested open until CI and applicable manual checks are confirmed, and App until a consuming workflow is verified.

## Creation checklist

Work through the phases in order. Within a phase, create a component after its listed dependencies are implemented and tested. Independent components can be developed in any order. The **App** milestone may follow later, when a consuming page becomes available.

Update a cell from ☐ to ☑ when its milestone is verified.

| Milestone | Completion condition |
| --- | --- |
| Created | Production React component exists, uses the shared tokens and composes its listed dependencies where applicable. |
| Stories | Storybook previews document its relevant states and responsive layouts. |
| Tested | Common Storybook criteria and the component's individual Storybook criteria pass, including automated interaction tests, visual regression tests and applicable manual component checks. |
| App | The main application uses the same component implementation, and its relevant integrated behavior has been verified using the application and API. |

Record the component source path, story path, test evidence and consuming app location in the implementation PR or beside its acceptance criteria. Keep milestones unchecked until their evidence is available.

### Prerequisites

- [x] Load the design tokens, local font and shared base styles in the application and Storybook.
- [x] Ensure Storybook exposes the 320px small-phone, 390px phone, 768px tablet, 1280px desktop and 1920px wide-desktop previews from the PRD.
- [x] Establish a repeatable Storybook browser-test and accessibility-check command in the existing Vitest setup and run it in CI.
- [x] Establish Playwright screenshot comparisons of Storybook states and run them in CI. See [visual verification](#visual-verification).
- [x] Confirm the production component location and story naming convention. Stories import the same React implementations used by application pages.

[Phase 1 CI](https://github.com/robert-girard/MyLink/actions/runs/52996290595) passed both the Storybook interaction and accessibility checks and the pinned screenshot comparisons for all 13 foundation components. See [Phase 1 verification](../implementation/01-foundations.md#verification-evidence) for the coverage and remaining device checks.

### Phase 1 — Foundation components

Establish the shared controls, visual feedback and basic containers that the sender, recipient and administrator interfaces will compose.

| Order | Component | Dependencies | Created | Stories | Tested | App |
| --- | --- | --- | :---: | :---: | :---: | :---: |
| 1 | [Button](#button) | Shared styles | ☑ | ☑ | ☑ | ☑ |
| 2 | [FormField](#formfield) | Shared styles | ☑ | ☑ | ☑ | ☑ |
| 3 | [TextInput](#textinput) | FormField | ☑ | ☑ | ☑ | ☑ |
| 4 | [PasswordInput](#passwordinput) | TextInput, Button | ☑ | ☑ | ☐ | ☑ |
| 5 | [Select](#select) | FormField | ☑ | ☑ | ☑ | ☑ |
| 6 | [Checkbox](#checkbox) | FormField | ☑ | ☑ | ☑ | ☐ |
| 7 | [Panel](#panel) | Shared styles | ☑ | ☑ | ☑ | ☑ |
| 8 | [Alert](#alert) | Shared styles | ☑ | ☑ | ☑ | ☑ |
| 9 | [StatusBadge](#statusbadge) | Shared styles | ☑ | ☑ | ☑ | ☐ |
| 10 | [ProgressBar](#progressbar) | Shared styles | ☑ | ☑ | ☑ | ☑ |
| 11 | [Countdown](#countdown) | Shared styles | ☑ | ☑ | ☑ | ☑ |
| 12 | [EmptyState](#emptystate) | Button | ☑ | ☑ | ☑ | ☐ |
| 13 | [Dialog](#dialog) | Button, Panel | ☑ | ☑ | ☑ | ☐ |

PasswordInput still needs [T42](../../PRD.md#responsive-interface-tests) password-manager entry on a phone and tablet. The sign-in and password replacement flows verify Button, FormField, TextInput, PasswordInput, Panel, Alert and Countdown in the app. See [phase 2 evidence](../implementation/02-identity.md#review-and-verification-evidence).

### Phase 2 — Authentication and file handoff

Build the reusable MyLink patterns needed for signing in, sharing one file and receiving it.

| Order | Component | Dependencies | Created | Stories | Tested | App |
| --- | --- | --- | :---: | :---: | :---: | :---: |
| 14 | [Navigation](#navigation) | Button | ☑ | ☑ | ☐ | ☑ |
| 15 | [PasswordDelay](#passworddelay) | Countdown, Alert | ☑ | ☑ | ☐ | ☑ |
| 16 | [LoginForm](#loginform) | TextInput, PasswordInput, FormField, Button, Alert, PasswordDelay | ☑ | ☑ | ☐ | ☑ |
| 17 | [ChangePasswordForm](#changepasswordform) | PasswordInput, FormField, Button, Alert | ☑ | ☑ | ☐ | ☑ |
| 18 | [FileSummary](#filesummary) | Shared styles | ☑ | ☑ | ☐ | ☑ |
| 19 | [FileDropzone](#filedropzone) | Button, FormField, FileSummary, Alert | ☑ | ☑ | ☐ | ☑ |
| 20 | [UploadProgress](#uploadprogress) | FileSummary, ProgressBar, Button, Alert | ☑ | ☑ | ☐ | ☑ |
| 21 | [ShareLink](#sharelink) | Button, Alert | ☑ | ☑ | ☐ | ☑ |
| 22 | [DownloadPanel](#downloadpanel) | Panel, FileSummary, Button, Alert, StatusBadge | ☑ | ☑ | ☐ | ☐ |
| 23 | [RetryPanel](#retrypanel) | Countdown, Button, Alert, StatusBadge | ☑ | ☑ | ☐ | ☐ |

[Phase 3](../implementation/03-storage.md) adds 39 file handoff stories and 195 visual references for items 18–23. Each production source and matching story live in [components](../../frontend/src/components/). Tested remains open for manual device and screen reader checks. The [live Share flow](../implementation/04-share-and-receive.md#verification-evidence) verifies items 18–21, Select and ProgressBar. DownloadPanel and RetryPanel need live transfers in phase 5.

[Phase 2 verification](../implementation/02-identity.md) tracks the production components in [frontend/src/components](../../frontend/src/components/). Navigation, PasswordDelay, LoginForm and ChangePasswordForm each have a matching `.stories.tsx` file. Keep Tested open pending manual device and assistive technology checks.

### Phase 3 — Sender and recipient workflows

Compose the first complete application journeys and verify them through Playwright as the corresponding APIs become available.

| Order | Component | Dependencies | Created | Stories | Tested | App |
| --- | --- | --- | :---: | :---: | :---: | :---: |
| 24 | [SharePage](#sharepage) | Navigation, Panel, FileDropzone, FormField, TextInput, PasswordInput, Select, Button, UploadProgress, ShareLink, Alert | ☑ | ☑ | ☐ | ☑ |
| 25 | [ReceivePage](#receivepage) | Panel, PasswordInput, PasswordDelay, DownloadPanel, RetryPanel, Button, Alert | ☑ | ☑ | ☐ | ☐ |

The two page compositions have 19 stories and 95 reviewed visual references. [Phase 4](../implementation/04-share-and-receive.md#verification-evidence) verifies publication, cancellation, inspection and unlock. ReceivePage still needs download and retry verification in phase 5. Physical-device and assistive technology checks remain open.

### Phase 4 — Share and account management

Build the active-share list once, and use its permitted record data and actions in sender and administrator views. Complete the remaining administration tasks.

| Order | Component | Dependencies | Created | Stories | Tested | App |
| --- | --- | --- | :---: | :---: | :---: | :---: |
| 26 | [ShareList](#sharelist) | FileSummary, ShareLink, StatusBadge, Dialog, EmptyState, Button, Alert | ☐ | ☐ | ☐ | ☐ |
| 27 | [MySharesPage](#mysharespage) | Navigation, ShareList, Button, Alert | ☐ | ☐ | ☐ | ☐ |
| 28 | [AllSharesPage](#allsharespage) | Navigation, ShareList, Alert | ☐ | ☐ | ☐ | ☐ |
| 29 | [AccountForm](#accountform) | FormField, TextInput, PasswordInput, Checkbox, Button, Alert | ☐ | ☐ | ☐ | ☐ |
| 30 | [AccountList](#accountlist) | Button, StatusBadge, Dialog, EmptyState, Alert | ☐ | ☐ | ☐ | ☐ |
| 31 | [AccountsPage](#accountspage) | Navigation, AccountForm, AccountList, Dialog, Alert | ☐ | ☐ | ☐ | ☐ |
| 32 | [SettingsPage](#settingspage) | Navigation, Panel, FormField, TextInput, Select, Checkbox, Button, Alert | ☐ | ☐ | ☐ | ☐ |
| 33 | [EventHistory](#eventhistory) | StatusBadge, EmptyState, Alert | ☐ | ☐ | ☐ | ☐ |
| 34 | [EventHistoryPage](#eventhistorypage) | Navigation, EventHistory, FormField, TextInput, Select, Button, Alert | ☐ | ☐ | ☐ | ☐ |

## Acceptance criteria common to every component

Apply these criteria alongside the individual component criteria and the [design specifications](components.md). Only applicable states and interactions need examples.

- **Shared implementation.** Storybook renders the production React component with the shared CSS tokens. Composed components reuse the tested foundation components. Pages supply actual app data and permitted actions through the same interfaces exercised in stories.
- **States.** Stories cover applicable default, populated, empty, focus, hover, pressed, disabled, pending, error, completion and unusual-content states. Meaningful state transitions have interaction tests with assertions on the result.
- **Responsive.** Review phone (390 × 844), tablet (768 × 1024) and desktop (1280 × 720) previews. Check the 320 × 568 edge case, 1920 × 1080 where space influences layout, and narrow containers within wide pages. Content fits without horizontal scrolling or clipped information. Width and orientation changes preserve the current task, data and focus when applicable.
- **Visual regression.** Capture and review reference screenshots of each applicable visual state at the PRD viewport sizes. Compare future Storybook renders against the committed references in CI. Review changes to color, typography, spacing, borders, focus and layout before updating a reference.
- **Interaction.** Support keyboard, mouse and touch with visible keyboard focus. Buttons and form controls have a target of at least 44 × 44 CSS pixels. Test with role- and label-based queries, including successful activation, invalid attempts and duplicate-action prevention where relevant.
- **Accessibility.** Verify semantic HTML, accessible names and values, appropriate status announcements, visible labels and associated errors. Check contrast, reduced motion, screen-reader reading order and reflow. Run automated accessibility checks with manual review of applicable WCAG 2.2 AA criteria.
- **Data.** Use synthetic file names, links, credentials, accounts and server responses. Include long unbroken file names with their extensions, URLs and multiline messages. Mock network, clipboard, time and platform capabilities for deterministic Storybook tests.

Storybook tests can assert whether a component renders the correct authorized state or invokes its supplied handler. The App milestone verifies the consuming application flow with Playwright and the relevant PRD acceptance tests. Real server response enforcement and native browser/device behavior require integration or manual tests. Keep backend authorization, transfer claims, expiry, retry limits, file deletion and storage accounting enforced and tested at the server/API boundary.

### Test workflow

The frontend already has Storybook, its Vitest browser integration, the accessibility addon and a Playwright viewport matrix.

From `frontend/`:

```sh
npm run storybook
npx vitest run --project storybook
npm run build-storybook
npm run test:e2e
```

Use story play functions for interactive assertions and the accessibility addon for automated checks. Use the five-viewport, three-browser Playwright matrix for T25 and T36–T39 and the manual device and accessibility review for T40–T45. Run `npm run test:stories` to apply the CI check to Storybook browser tests and accessibility results. CI also builds Storybook and runs Playwright.

### Visual verification

Use Playwright to compare screenshots of production MyLink component stories against approved reference images stored in Git. The visual suite runs in Chromium at all five PRD viewport sizes (320, 390, 768, 1280 and 1920 CSS pixels wide). The application end-to-end matrix continues to cover Chromium, Firefox and WebKit. Starter stories in the `Example/` namespace and documentation pages are excluded; the suite captures production stories after their play functions finish. The Button variants story also gets native focus, hover and pressed comparisons for each variant.

For every component:

1. Create a story for each meaningful visual state, including focus, hover, pressed, disabled, loading, errors and completion where applicable. Use stable sample data and a fixed clock for changing values.
2. Use the story's interaction test to reach the desired state when necessary. The screenshot is captured after the story has rendered and its play function has completed.
3. Generate reference screenshots for new stories. Review the images for the component's visual acceptance criteria, at every tested width, before committing them.
4. Run the screenshot comparison suite locally and in CI. Review the expected, actual and difference images if a comparison fails.
5. If a visual change is intentional, update only the affected references and review the new images before committing. A visual regression must be resolved before marking the component Tested.

The screenshot suite uses a fixed Chromium version, Linux rendering environment, CSS-pixel scale, reduced motion and hidden text caret to keep reference images reproducible. Capture the full Storybook canvas so overflowing content, focus rings and modal overlays remain visible. Keep visual snapshots independent of production data and live services.

Run the suite from `frontend/` using the same pinned Playwright Docker image as CI:

```sh
npm run test:visual:docker
# Generate missing references for new stories.
npm run test:visual:docker -- --update-snapshots=missing
# Refresh only intentionally changed references for a named component.
npm run test:visual:docker -- --grep 'Button' --update-snapshots=changed
```

The underlying `npm run test:visual` command builds Storybook and executes the visual suite. Use the Docker command for consistent screenshot rendering across development and CI. The suite discovers production stories from the built Storybook index under `src/components/`. It fails if the index omits a production story file or contains no production stories. Committed PNG references live in `frontend/tests/visual/snapshots/` by viewport. Missing or changed references fail a normal run. Review differences in `frontend/playwright-report/visual/` and `frontend/test-results/visual/` or the CI failure artifact. Never update references merely to make a failing comparison pass. When upgrading Playwright, update the pinned Docker image in both the local runner and CI.

Playwright visual comparisons complement Storybook interaction assertions, manual design review and the accessibility checks. They do not replace the PRD's device, accessibility or end-to-end tests.

## Foundation component acceptance criteria

### Button

A native, reusable action control with primary, secondary, tertiary and destructive variants, including the solid destructive confirmation treatment.

- Render all variants and their default, hover, pressed, focus, disabled and pending states with token-defined styles. Long labels wrap inside a 44px minimum target.
- Clicking, pressing Enter or pressing Space activates an enabled button exactly once. Disabled and pending buttons prevent additional activation.
- A submit button submits its form while a non-submit button performs its own action. Pending state preserves the accessible action name and communicates that the operation is in progress.

### FormField

A labeled field wrapper that associates help and validation messages with its control.

- Clicking the visible label focuses or activates the associated input. Multiple instances use distinct IDs and correct accessible names.
- Helper and error text are linked to the input, and the invalid state is exposed through the control. Errors remain readable when long or multiline.
- Required and optional fields are understandable through their labels or instructions. A valid state removes stale error associations.

### TextInput

The shared text or numeric input for account names, settings values and other form data.

- Covers empty, filled, focused, invalid, read-only and disabled examples. Typing and paste update the value, and disabled/read-only inputs preserve their supplied values.
- Numeric inputs expose units, supported range and step where appropriate. Clearing a field remains distinguishable from entering zero, so forms can validate both.
- Combines with FormField to announce the correct visible label, hint and error. At mobile widths, the full field remains accessible.

### PasswordInput

A password field with a keyboard-accessible visibility control.

- Starts masked. Show and Hide toggle visibility while preserving the exact input value, selection where possible, and focus. The control communicates its current action.
- Allows typing, paste and password-manager input with context-appropriate autocomplete attributes. Test actual password-manager entry on the devices specified in T42.
- Retains the value during validation and responsive layout changes. The visibility control remains at least 44 × 44 CSS pixels.

### Select

A native select control for lifetime options and other fixed choices.

- Displays the selected value, supports keyboard and touch selection and emits the correct value once when changed.
- Covers default, focused, disabled, invalid and long-option examples; selection persists when options remain valid following a responsive change.
- Label and helper text remain accessible. Option availability comes from the consuming form or server-provided limits.

### Checkbox

A native toggle for boolean settings and role selection.

- Clicking the control or its associated label or pressing Space toggles the checked state and emits the correct boolean value once.
- Checked, unchecked, focus and disabled states remain distinct. Disabled controls prevent changes; the complete label and control provide a 44px minimum target.
- Long labels wrap and the accessible checked state matches the visible indicator.

### Panel

A content container for the file handoff, forms and related groups.

- Applies the documented surface, panel radius, border and responsive padding. Child content remains inside the container at all test widths.
- Accepts headings, forms and action groups without changing their semantic reading order or imposing extra focus stops.
- Allows natural scrolling and reflow for long content. Supports a narrow panel inside a wide viewport.

### Alert

An inline information, success, warning or error message.

- Each semantic variant has readable text, appropriate token colors and a recognizable icon when used. Meaning remains clear independently of color.
- Long messages and any recovery action wrap without hiding content. Generic messages associate properly with the affected task.
- In a state-transition story, newly inserted feedback receives the intended polite or urgent announcement once. Static content remains readable in its normal reading order.

### StatusBadge

A compact label for share status, transfer outcomes and account roles where appropriate.

- Shows the supplied visible label with the documented semantic color and tint. Include available, uploading, downloading, retry available, file sent, link ready, unavailable, expired, canceled and error examples.
- Long labels remain readable and wrap without truncation. The text conveys status with or without its color.
- Updating the supplied status replaces the previous label. Any announcement belongs to the surrounding task's status feedback.

### ProgressBar

An accessible progress indicator for known and indeterminate amounts.

- Renders 0%, an intermediate value and 100% from the supplied data. The visible fill and accessible progress value agree.
- The indeterminate state exposes an accessible name and indeterminate semantics. It presents no invented percentage.
- Supports a narrow width and reduced motion; changing progress preserves the indicator's location and prevents per-tick announcements from overwhelming the user.

### Countdown

A readable remaining-time display based on the supplied deadline and a testable current clock.

- With a controlled clock, updates once per second, reaches zero at the deadline and stays at zero. Supports hours, minutes and seconds with stable-width digits.
- Re-rendering, resizing, changing orientation or resuming after an inactive period calculates remaining time from the same deadline. A changed server deadline replaces the previous one.
- Signals expiry once per deadline when used by a consuming component; visual ticks do not trigger an announcement each second.

### EmptyState

A brief explanation of an empty or unavailable view and an optional next action.

- Renders the supplied heading and explanation with or without an action. A supplied action is keyboard and touch accessible and invokes its handler once.
- Long text fits at narrow widths. Empty records and unavailable recipient states use the respective copy supplied by the consuming view.
- An empty state has clear semantics and contains only the information authorized for that view.

### Dialog

A modal container for confirming destructive actions and other focused tasks.

- Opening sets focus to an appropriate control, exposes an accessible name, contains Tab/Shift+Tab focus and permits Escape dismissal when applicable.
- Dismissal returns focus to its trigger. If a successful action removes the trigger, focus moves to an appropriate remaining element.
- In a confirmation story, the safe action comes first, confirmation invokes its supplied handler exactly once, and dismissal leaves data intact. Pending and failure states prevent duplicate confirmation and allow appropriate recovery.
- On narrow screens, long content scrolls and both decision controls remain attainable.

## Authentication and handoff acceptance criteria

### Navigation

The MyLink header and role-aware navigation used by signed-in and public flows.

- Sender navigation includes Share and My shares. Administrator navigation also includes All shares, Accounts, Settings and Event history when permitted. Public Receive uses the public identity and task context.
- At narrow widths the menu opens and closes with an accessible labeled button exposing expanded state. Test keyboard dismissal, focus restoration, active route indication and selecting a destination.
- Resizing preserves the current route and access to all permitted tasks. Navigation only offers routes allowed by the supplied session and role.

### PasswordDelay

A feedback group that displays the server-provided delay beside login or share password input.

- A 4-second example counts down from 4 to 0 in one-second steps using a controlled clock. A longer example supports the one-hour cap.
- The consuming form keeps password submission unavailable during the delay. At zero it enables another attempt without reloading; blocked interactions do not reset the deadline.
- Announce the delay and availability of a new attempt once. A changed or restored server deadline is reflected correctly after resize or rotation.

PRD coverage SC-07–SC-13, T18, T28–T29 and T41.

### LoginForm

The sender sign-in form, shared with administrators.

- Displays visible account and password fields and an explicit sign-in action. With mock handlers, valid submission sends the entered credentials once, pending prevents duplicate submission and failed authentication produces readable feedback.
- A password-delay response displays PasswordDelay and blocks attempts until expiry. An incorrect password never initiates authenticated navigation.
- A successful normal login leads to the authorized signed-in flow. A temporary-password response leads to ChangePasswordForm before other operations. There is no public account-registration action.

PRD coverage UP-01, AC-02–AC-04, SC-07–SC-13, T20, T28–T29 and T42.

### ChangePasswordForm

The required password replacement form after signing in with a temporary password.

- Shows new password and confirmation fields using PasswordInput. Mismatch, missing input and server validation errors produce field-level feedback and prevent invalid submission.
- Submitting matching acceptable values invokes the change operation once. Pending prevents repeat requests and failure allows correction.
- The successful response allows progression into the account's permitted app routes. Storybook tests the transition, and application/API tests confirm temporary-password sessions remain restricted until success.

PRD coverage AC-03–AC-04 and T20.

### FileSummary

The common file identity display for a selected upload, recipient or record.

- Renders the authorized file's exact name and size, with a generic file icon. When supplied, displays sender upload estimate or “No estimate available.”
- A long unbroken file name wraps down to 320px with its complete extension visible. Updating the supplied file updates all displayed metadata together.
- The summary's accessible text matches the visible information. It is rendered by consumers only after file details are legitimately available.

PRD coverage UP-04, RX-01–RX-04, UI-10 and T02.

### FileDropzone

A file-picker control for selecting and replacing one file through the native dialog or drag and drop.

- Shows the rounded dotted target and visible **Select file** control. Clicking or tapping either the area or the control, or activating with the keyboard, opens the same picker exactly once.
- Dropping or choosing one file emits one valid selection and displays its FileSummary. Choosing a replacement updates the summary. Selecting a file alone never triggers upload.
- Multiple files or a folder produce an explicit error and no invalid selection is accepted for upload. A subsequent valid selection clears the error. If a supplied size limit is exceeded, identify the limit using exact byte comparison.
- Covers drag-over, empty, selected, focused, invalid and long-file-name examples. Verify the native picker and drag/drop on actual supported browser/device combinations.

PRD coverage UP-02–UP-06, LM-10, LM-15, T01–T02, T25 and T40.

### UploadProgress

The visible transfer group containing the selected file, ProgressBar, real percentage, estimate and **Cancel upload**.

- Supplied progress and ETA values update the bar and text together. Shows “No estimate available” when the estimate is missing; represents an unknown percentage as indeterminate.
- During upload, the progress indicator and cancel action remain visible and reachable on the Share page including at 320px. Cancel invokes the supplied upload cancellation once; no completed link is shown before successful server completion.
- Handles pending, completion, interruption and cancellation responses. Failure shows an actionable error and allows a new attempt when permitted. Resizing preserves the active transfer.

PRD coverage UP-07–UP-10, UI-12, T02, T38 and T40.

### ShareLink

A selectable, wrapping share URL with **Copy link**, feedback and an optional device share action.

- Renders the complete URL exactly as received, including all generated words, even when visually wrapped. Copy writes exactly that URL, with no extra labels, spaces or password information.
- A successful copy shows and announces “Link copied”; a failed copy presents a manual-copy instruction. The original unmodified link remains available.
- If the optional share menu is supported, it receives only the link. If support is absent, the share fails or the menu is dismissed, the copy control remains available.
- The consuming view displays the link only after the server makes a share available, and omits links the current user cannot access.

PRD coverage UP-08–UP-09, UP-11, UP-13–UP-16, SC-02, UI-13, T30–T36 and T43.

### DownloadPanel

The authorized recipient's file summary, browser-profile claim notice and **Download** action.

- Displays file name and size, the claim notice before Download and a full-width Download button at phone widths.
- Rendering, re-rendering and changing width do not invoke the download handler. A Download activation invokes the claim/download request once. Pending or active-stream state prevents additional attempts.
- Reflects the supplied availability or error state, including generic unavailability after a rejected claim. Browser-native progress can satisfy the progress requirement; if custom progress is presented, reuse ProgressBar.
- Reports a server-confirmed full transfer as “File sent.” The browser reports its own saved-file status.

PRD coverage RX-01, RX-04–RX-08, DL-01–DL-04, UI-10 and T04–T06.

### RetryPanel

The claiming browser's retry action, effective deadline and remaining attempt count.

- For a server-authorized retry, shows the effective deadline and current remaining count for either full-send or interrupted results. The effective deadline respects share expiry.
- Retry invokes the handler once before the deadline; pending blocks repeat requests. Rejected requests preserve the server-provided count. Accepted retries display the revised count and transition to the active-stream state.
- At zero time, zero remaining retries, cancellation or loss of authorization, the Retry action is unavailable. Rotation and resizing retain the same deadline and count.
- Covers the default one-minute full-send window and ten-minute interrupted window, changed administrator settings, near-deadline, expired and exhausted examples.

PRD coverage RX-09, DL-05–DL-15, RM-03–RM-06 and T05–T13, T41.

## Sender and recipient workflow acceptance criteria

### SharePage

The signed-in composition of file selection, optional password, lifetime configuration, upload and resulting link.

- A sender can choose or replace one file, see its name, size and estimate, optionally enter a matching password pair and set a positive lifetime up to the provided maximum. The maximum is the default.
- Label the optional reference as private to the sender. Accept up to 100 characters, show a field error beyond that limit and preserve the value across rotation. Display the share ID separately from ShareLink on success.
- Selecting a file never submits the upload. Invalid selection, mismatched password or invalid lifetime prevents a request. A valid **Share** activation starts the upload once.
- The uploading state shows UploadProgress, including **Cancel upload**, while preserving selected file and form data through layout changes. Cancel or interruption produces the appropriate result and displays no link.
- Successful server completion reveals ShareLink, expiry information and copy action. Limit failures name the applicable limit and allow correction. Session failures return the user to the appropriate sign-in or password-change flow.

PRD acceptance coverage T01–T02, T16–T20, T25, T27, T30–T35, T38, T40–T43 and T50.

### ReceivePage

The public composition for a protected, unlocked, active, retryable or unavailable share.

- An available unprotected share shows DownloadPanel without requiring a MyLink account. A protected share initially shows only a password form; the rendered DOM and accessible names contain no file details.
- Correct-password response displays the authorized summary and DownloadPanel. An incorrect password displays generic feedback and the server-provided PasswordDelay without revealing file details.
- Neither share ID nor private reference appears in any recipient state or response, including successful unlock and download.
- Opening the page, previewing the link, checking a password or changing its layout does not invoke a claim. Download is the explicit initial request. Show browser download progress or supplied progress data.
- Reflect active-stream, full-send, interrupted, retry, canceled, expired and unavailable responses. Only an authorized retry state renders RetryPanel. A generic unavailable response reveals no file metadata.

PRD acceptance coverage T02–T13, T18, T21, T25, T28–T29, T35, T41–T42 and T50. API and integration tests verify metadata protection in page titles, responses and link previews, cookie-based claim exclusivity and stream/removal behavior.

## Management component acceptance criteria

### ShareList

The shared responsive list of active shares and sender history, using the permitted record data and the relevant actions for its view.

- The active sender variant shows the share ID, optional reference, file name, complete link, status and expiry. Copy and Cancel share target the correct record.
- The administrator variant shows share ID, sender, file name, size, status, start time and expiry, with permitted cancellation. Private references and another sender's link, password and file contents are absent from its rendered output and supplied data.
- The sender history variant uses share ID, optional reference, times, full-send status and removal cause. Exclude active file details and actions. Wrap long references and show a clear fallback for an absent reference.
- At wider widths show a table when all columns fit; at phone widths show one stacked record per share. Long names and links wrap fully. The selected record and available actions survive responsive changes.
- Cancel share opens a confirmation that identifies the correct file and consequences. Dismissal preserves the record. Confirm invokes its supplied handler once, success removes the canceled record and failure explains the error.
- Covers loading, populated, long-record, empty, failure, pending cancellation and restricted-action examples.

PRD coverage UP-11–UP-12, AC-06–AC-08, DL-15, UI-10–UI-11, T11, T14, T36 and T37.

### MySharesPage

The signed-in page for the sender’s **Active** and **History** tabs.

- Displays ShareList populated with the current sender's records and provides copy and cancellation only for active shares. Test keyboard navigation, focus, selection and loading in both tabs.
- Covers loading, empty, successful cancellation and failed-list/cancellation responses. A removed or expired share is absent when the active list refreshes.
- The same My shares behavior and record actions remain available at phone, tablet and desktop widths.

PRD acceptance coverage T11, T19, T21–T24, T36 and T51.

### AllSharesPage

The administrator's active-share management view.

- Uses the administrator ShareList variant and only exposes its permitted record metadata and cancellation actions.
- Handles denied access with a generic authorized navigation/error state, and keeps private references and other senders' links, passwords and file contents out of the response and view.
- Canceling a selected share reflects the successful server response in the active list; error feedback remains associated with the correct operation.

PRD acceptance coverage T11, T14 and T37.

### AccountForm

The shared administrator form for creating an account or resetting an existing account's password.

- Creation shows account information and a choice to set a temporary password or request one generated by MyLink. Reset uses the same temporary-password procedure.
- Shows only permitted role and password operations. Required-field and server validation errors are associated with the relevant field; pending prevents duplicate creation/reset.
- A successful generated-password response presents the temporary password to the authorized administrator at the intended time. Passwords are never included in the account-list display or event history.
- Both create and reset examples support manual and generated passwords, pending, success and failure. The reset form clearly identifies the affected account.

PRD coverage AC-02–AC-05, AC-09–AC-11, T15 and T20.

### AccountList

The responsive administrator account records, current roles and permitted actions.

- Shows each account name, role and its applicable actions. Ordinary administrators can manage non-administrators as described in AC-05; only the root administrator can remove administrator permissions or reset/remove another administrator under AC-09.
- The root account's removal, administrator-permission removal and browser-based password reset actions are unavailable. The UI reflects server-provided permissions for every actor/target combination.
- Record actions target the correct account. Removal confirmation states that active shares and uploads are affected; dismissal leaves the account intact. Successful and failed operations update the matching record or display its error.
- Covers sender, administrator and root-account records, permission variations, loading, empty, long names, table/card layouts and pending/error operations.

PRD coverage AC-05, AC-09–AC-12, T11, T15 and T37.

### AccountsPage

The administrator composition of account list, account creation, role management, password reset and account removal.

- Each permitted operation opens the correct AccountForm or confirmation and targets the selected record.
- Mock success updates the list and any appropriate temporary-password result. A server rejection leaves the previous state visible and displays the corresponding error.
- Unauthorized sessions cannot access account management. Integration/API tests confirm role enforcement, session revocation after reset/removal and cancellation of the removed account's shares and uploads.

PRD acceptance coverage T11, T15, T20 and T37.

### SettingsPage

The administrator form for storage, share limits, timing and event-history retention.

- Displays current server values for global and per-sender active-share limits, maximum file size, total storage, maximum retries, interruption retry time, maximum lifetime, route cooldown and event-history retention.
- File size and storage use decimal GB with one decimal place and 0.1 GB increments. Time settings show clear units. Share history supports a duration or **No time limit**. Show audit retention separately to root only, with a 90-day default. Invalid values receive field-level feedback based on the allowed setting ranges.
- Save validates the submitted settings and invokes the handler once. Pending blocks repeated submission, success shows the authoritative server values and feedback, and failure preserves editable input for correction.
- Covers default, non-default, no-time-limit, invalid, saving, success, rejected and unauthorized examples. Administrator tasks remain available at every width.

PRD coverage LM-01–LM-16, RM-10–RM-12, AU-04, T16–T19, T23–T24, T27, T34, T37 and T52. Verify actual byte precision and enforcement of changed limits in server/API integration tests.

### EventHistory

The responsive list for **Share activity** and **Administrative activity**.

- Share activity shows the share ID, sender identifier, time the link became available, time of removal, last full-send time when present, full-send outcome and cause of removal.
- Covers removal by cancellation, link expiry, retry time limit and retry count limit. Dates, times and time zones are understandable and long sender identifiers wrap.
- Records contain no references, file names, sizes, links, password hashes or claim data. A missing last-full-send time is represented clearly.
- Administrative activity shows time, actor and role or server operator, action, target and result. Include denied actions and safe setting changes. No row offers edit or delete.
- Includes populated, empty, loading and failed-load examples, with equivalent information in table and stacked layouts.

PRD coverage RM-07–RM-12, AU-01–AU-03, T21–T24 and T51.

### EventHistoryPage

The administrator view that retrieves and displays retained event records through EventHistory.

- Show Share activity to administrators and the Administrative activity tab only to root. Support keyboard tab selection, search, filters and no matches. Clear restricted data on loss of permission and provide generic denial feedback.
- Reflects returned history across loading, populated, empty and failure states. Records removed by retention are absent after refresh.
- Retention settings remain accessible through SettingsPage. Integration/API tests confirm history expiration and **No time limit** operate independently of the original file's removal.

PRD acceptance coverage T21–T24, T37, T51 and T52.

## Release readiness

- [ ] All planned components and compositions have each applicable milestone checked.
- [ ] Storybook interaction tests, accessibility checks and visual reviews pass for the planned states and responsive layouts.
- [ ] Every production component is used in its intended application flow.
- [ ] Playwright verifies the PRD's required user journeys at all specified browser/viewport combinations.
- [ ] Required native device and manual WCAG 2.2 AA reviews are recorded.
- [ ] Server/API tests verify credentials, permissions, metadata protection, claims, transfer behavior, limits and removal rules in the PRD.
- [ ] Component specifications and this roadmap reflect the implemented design.

# Release 1 implementation plan

This folder defines the delivery order and acceptance criteria for MyLink Release 1. Start with phase 1 and work down the table. Each phase builds on the preceding phases and can span several PRs. The [PRD](../../PRD.md) defines product behavior and the [component roadmap](../design/component-roadmap.md) defines component dependencies, individual checks and milestone status.

## Delivery order

| Phase | What works at the end | Roadmap items | PRD acceptance tests |
| --- | --- | --- | --- |
| [1. Foundations](01-foundations.md) | A production React component can be tested in Storybook and an API change can be tested against migrated SQLite. | 1–13 | Establish test infrastructure |
| [2. Identity and access](02-identity.md) | An operator can initialize and recover root. Accounts can sign in, change passwords and perform only authorized operations. | 14–17 | T15 |
| [2a. Operational logs, audit and deployment](02a-operations.md) | Operators can retain diagnostics and choose a proxy. MyLink records administrative changes. | No new UI | T46–T48 |
| [3. Storage and share lifecycle](03-storage.md) | The server can reserve capacity, publish a complete file and remove it safely. Handoff controls work in isolation. | 18–23 | T16, T17, T33, T34, T49 |
| [4. Share and Receive](04-share-and-receive.md) | A sender can upload and copy a link. A recipient can open it and unlock protected details without claiming it. | 24–25 | T01–T03, T18, T20, T28–T32, T38, T40, T42, T43, T50 |
| [5. Downloads and recovery](05-downloads.md) | One profile can download and retry. Deadlines, cancellation and restarts preserve the claim rules. | Reuse 22, 23, 25 | T04–T10, T12, T13, T25, T35, T41 |
| [6. Management](06-management.md) | Senders see their own history. Administrators manage shares, accounts and settings. Root reviews administrative activity. | 26–34 | T11, T14, T19, T21–T24, T27, T36, T37, T51, T52 |
| [7. Release verification and deployment](07-release.md) | The tested Docker image can be installed, replaced and recovered. All roles pass the full interface review. | Verify 1–34 | T26, T39, T44, T45 and full regression |

## Architecture decisions

[ADR 0003 · Operational logging and proxy choice](../adr/0003-operational-logging.md) · [ADR 0004 · Share visibility](../adr/0004-share-visibility.md) · [ADR 0005 · History and audit UI](../adr/0005-history-and-audit.md) · [ADR 0006 · Storage and publication](../adr/0006-storage.md) · [ADR 0007 · Removal and recovery](../adr/0007-removal.md) · [ADR 0008 · Share and Receive](../adr/0008-share-and-receive.md)

## Who can see each record?

| View | Who can use it | Identifying a share | Retention |
| --- | --- | --- | --- |
| My shares → Active and History | Owner, including administrators acting as senders | Share ID and optional private reference | Active until removal, then 7 days by default |
| All shares | Administrators and root | Share ID and active metadata, no reference | Active only |
| Event history → Share activity | Administrators and root | Share ID, sender ID, times and outcome | Same removed records as My shares |
| Event history → Administrative activity | Root | Actor, action, target, time and result. Share targets use the ID | 90 days by default |
| Operational logs | Server operator | Request ID and resolved share ID | One active file and five 10 MB archives on the data volume by default |

Recipients never receive the ID or reference. [The PRD](../../PRD.md#identifying-a-share) distinguishes the private reference from the generated route. A full transfer means the server sent the file. It cannot establish that the recipient saved it.

## How to use the plan

- The acceptance tables give each of the **126 PRD requirements** one primary phase. The delivery table assigns each of the **52 PRD tests** to a phase for verification. Search this folder for an ID to find its check. The [original test conditions and expected results](../../PRD.md#11-acceptance-tests) apply in full.
- Apply permissions, accessibility, privacy and cleanup rules as soon as the relevant code exists. For example, test the login delay in phase 2, then run the shared delay scenarios on both pages in phase 4. The release audit repeats earlier checks.
- Close a phase when its acceptance criteria, assigned tests and shared checks pass for the functionality introduced so far. Repeat cross-cutting checks as later features use them. Link the implementation PRs, automated results and manual evidence from the phase when closing it. Keep unverified milestones open, including when CI is pending. Update affected phases and test assignments alongside any PRD change.

## Shared checks

**Server and integration.** Add new migrations in [backend/migration](../../backend/migration/) and test startup against an empty and an existing database. Use one controllable server clock per scenario, default settings unless specified, isolated data and separate browser contexts for different profiles. Exercise permission failures with direct API requests. For races, synchronize competing requests and inspect persisted results. Verify actual files and capacity after cleanup.

**Components.** Follow the [design system](../design/README.md) and the roadmap's creation order. Reuse tested dependencies. For each production component, cover applicable states, long content and transitions with Storybook previews, interaction assertions, automated accessibility checks and manual keyboard, touch and screen reader review. Follow [visual verification](../design/component-roadmap.md#visual-verification) in pinned Chromium at all five sizes. Capture only production MyLink stories. Review new references and any changes before committing them. Resolve differences before marking a component tested.

**Integration evidence.** Record source, story, test results and consuming location in the implementation PR or roadmap. Update Created, Stories, Tested and App separately as verified. App requires the actual page and API. Run the [browser and device checks](07-release.md#interface-verification) for each applicable flow as it lands. Keep specifications and tokens in sync with design changes.

## Scope decisions

[Ideation](../../Ideation.md) describes multiple files, deletion on completion and several deployment options. [PRD sections 1–5](../../PRD.md#1-purpose) specify one file and one link, with a single browser-profile claim and time to retry even after a full send. A recipient may save multiple copies. Administrators can inspect metadata and cancel another sender's share without receiving another sender’s reference, link, password or file.

[Section 12](../../PRD.md#12-exclusions-from-release-1) limits this release to Docker. Kubernetes, Helm and Flux follow later. Multiple files, folders, compression, QR codes, sender-chosen routes, email or SMS delivery, OIDC and multiple claims remain outside Release 1. Chromatic requires prior discussion and is excluded from this test procedure.

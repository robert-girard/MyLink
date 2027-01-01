# 1. Foundations

[Plan](README.md) · [Next phase](02-identity.md) · [PRD §10](../../PRD.md#10-interface-software-and-installation)

Establish the production component library and a repeatable path from code to verified UI and database behavior. Start from the existing health endpoint, empty migration registry, Vite starter, Storybook setup and Docker build.

## Required UI components

Build [roadmap phase 1](../design/component-roadmap.md#phase-1--foundation-components) in dependency order.

| Purpose | Components |
| --- | --- |
| Actions and fields | Button, FormField, TextInput, PasswordInput, Select, Checkbox |
| Containers and feedback | Panel, Alert, StatusBadge, ProgressBar, Countdown, EmptyState, Dialog |

## Implementation

1. Confirm production source and story conventions. Load the [shared tokens](../design/tokens.css), bundled font and base styles in React and Storybook. Verify the existing five viewport presets against the [responsive guide](../design/responsive.md).
2. Implement the controls above. Exercise keyboard focus, errors, loading, completion and disabled states where applicable. Use deterministic sample data and time. Test dialog focus containment, Escape and focus return.
3. Extend [CI](../../.github/workflows/ci.yml) with Storybook browser tests and accessibility failures, plus Rust tests alongside the existing build, Playwright, visual and container jobs. Verify that production stories enter the screenshot suite.
4. Extend the [axum service](../../backend/src/main.rs) with testable application startup, isolated SQLite and temporary file storage. Provide a controllable clock and a way to run Playwright against the application and real API.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| UI-02 | The shared foundations specify colors, typography and spacing. The same tokens render buttons, fields, progress and errors in both environments. All 13 components pass the roadmap checks through Tested. |
| SW-01 | The Rust/axum API applies pending SeaORM migrations before serving requests and passes a SQLite health check on fresh and repeat startup. Subsequent phases store accounts, shares, share history and administrative audit records in this same database. |

## Verification

Run `cargo test --workspace --locked` from `backend/`. From `frontend/`, run `npm run build`, `npx vitest run --project storybook`, `npm run build-storybook`, `npm run test:visual:docker` and `npm run test:e2e`. Verify CI exercises the same checks. Use the GitHub Actions container job for the Docker image build check to conserve local resources. Review the first production references and record roadmap prerequisite evidence. Leave App open until each component is integrated.

### Verification evidence

[PR #10](https://github.com/robert-girard/MyLink/pull/10) builds on the [initial controls](https://github.com/robert-girard/MyLink/pull/5), [password and choice fields](https://github.com/robert-girard/MyLink/pull/6), [feedback and progress components](https://github.com/robert-girard/MyLink/pull/7) and [empty states and dialogs](https://github.com/robert-girard/MyLink/pull/8). [All four CI jobs passed](https://github.com/robert-girard/MyLink/actions/runs/52996290595) on the implementation revision, including the Docker image build. SW-01 startup checks passed. UI-02 remains open for the PasswordInput device check.

- [Application](../../frontend/src/main.tsx) and [Storybook](../../frontend/.storybook/preview.tsx) load the same [base stylesheet](../../frontend/src/base.css), tokens and bundled font. The five preview dimensions match the PRD. [Component sources and stories](../../frontend/src/components/) follow the roadmap naming convention.
- The production and Storybook builds passed. Vitest and the Storybook CLI passed 68 stories, including 60 production stories. The CLI reported zero accessibility warnings or errors. The [visual suite](../../frontend/tests/visual/storybook.spec.ts) covers those 60 stories at five sizes plus 15 native Button states per size. Review of the [375 existing references](../../frontend/tests/visual/snapshots/) covered focus indicators, wrapping, long dialogs, validation, progress and completion. No references changed.
- Keyboard and emulated touch checks in Chromium, Firefox and WebKit covered labels, field values across resizes, password visibility, checkbox and select controls, actions, countdown updates and dialog focus and dismissal. In Chromium, review of Orca speech output covered labels and errors, control states, reading order, status text, progress, alert recovery and dialog navigation. The updated timer read “1 hour 2 minutes 3 seconds” on navigation. Physical phone and tablet keyboard and password-manager checks remain open for PasswordInput under T42. App milestones await the consuming pages and APIs.
- [Rust startup tests](../../backend/tests/startup.rs) passed on fresh and repeat startup, including persistence, the migration registry, a failed restart with unknown migration history, health responses and clock control. The production registry is empty until the first product schema lands. The [Playwright smoke test](../../frontend/tests/e2e/smoke.spec.ts) passed on all 15 browser and viewport combinations against the built application and SQLite API. See [local test instructions](../../README.md#testing-the-application).

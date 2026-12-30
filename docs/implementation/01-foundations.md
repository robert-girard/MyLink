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
| SW-01 | The Rust/axum API applies pending SeaORM migrations before serving requests and passes a SQLite health check on fresh and repeat startup. Subsequent phases store accounts, shares and event history in this same database. |

## Verification

Run `cargo test --workspace --locked` from `backend/`. From `frontend/`, run `npm run build`, `npx vitest run --project storybook`, `npm run build-storybook`, `npm run test:visual:docker` and `npm run test:e2e`. Verify CI exercises the same checks. Review the first production references and record roadmap prerequisite evidence. Leave App open until each component is integrated.

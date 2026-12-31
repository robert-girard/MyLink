# 7. Release verification and deployment

[Plan](README.md) · [PRD §10](../../PRD.md#10-interface-software-and-installation) · [PRD §11](../../PRD.md#11-acceptance-tests)

Verify the complete product on the candidate Docker image. Prove that an operator can install, replace and recover the service using the published instructions.

## Required UI components

No new components. Verify all 34 [roadmap entries](../design/component-roadmap.md#creation-checklist) in production and Storybook, including login and password change, Share, Receive, both share lists, Accounts, Settings and Event history. Include sender, anonymous recipient, administrator and root permissions.

## Implementation

1. Complete the [GitHub Actions workflow](../../.github/workflows/ci.yml) with backend and integration tests, Storybook interaction and accessibility checks, visual comparisons, Playwright and the [Docker build](../../deploy/docker/Dockerfile). Deploy the tested image through GitHub Actions and verify service health and a complete handoff in a test installation.
2. Document fresh installation with [Compose](../../deploy/docker/compose.yaml), HTTPS and trusted proxy configuration, persistent storage, initial root selection, container replacement and server-only root recovery. Exercise the instructions from a clean host.
3. Repeat all phase checks. Link automated reports, reviewed visual changes, device results, accessibility findings and installation evidence to the release revision. Fix failures and rerun affected checks before closing the roadmap.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| UI-01, UI-03, UI-04, UI-05 | Every page fits from 320 CSS pixels upward, including intermediate widths. Shared React controls and all permitted tasks remain available on phones, tablets and desktops. Storybook covers applicable states including focus, progress, errors and completion. |
| UI-06, UI-07, UI-08 | Portrait and landscape preserve file, form, transfer, claim and deadlines. Keyboard, mouse and touch each suffice without hover or drag. Keyboard focus is visible and button and form targets are at least 44 × 44 CSS pixels. |
| UI-09, UI-14, UI-15 | With a screen keyboard, fields stay visible and actions reachable. Password fields support paste and password managers. All components pass mobile review and have phone, tablet and desktop previews. All pages meet WCAG 2.2 Level AA. |
| SW-02 | Replacing the container with the same persistent storage preserves SQLite, share files and required installation secrets. The restart rules in phase 5 still hold. |
| SW-03, SW-04 | GitHub Actions runs automated tests, builds the Docker image and drives deployment. Playwright exercises the interface. The released image and instructions support persistent installation, root setup and recovery. |

## Interface verification

- **T25, T36, T37, T38, T39, T51** — Run each scenario in Chromium, Firefox and WebKit at **320 × 568**, **390 × 844**, **768 × 1024**, **1280 × 720** and **1920 × 1080** CSS pixels using the [Playwright projects](../../frontend/playwright.config.ts). Check focus, targets and hover independence throughout. Also resize across layout transitions and check reflow at 400% zoom from 1280 CSS pixels.
- **T40, T41, T42, T43** — Repeat phone and tablet checks with real picker, rotation, screen keyboard, paste, password manager, clipboard and optional share menu. Record device, orientation, task and result.
- **T44** — Review each component and applicable state at phone, tablet and desktop widths. Confirm all five viewport comparisons pass in pinned Chromium and review the evidence for every roadmap milestone.
- **T45** — Combine automated accessibility checks with manual keyboard, screen reader, contrast, motion and reflow review across all pages and roles. Record page, state, applicable WCAG 2.2 A or AA criterion and result. Resolve any failures.

## Installation and final regression

- **T26** — Install using Docker, upload a known file, replace the container with the same volume and verify the original root and link. Download and compare the bytes. Separately run root recovery, confirm prior sessions fail and repeat restart cases during uploads, streams, cooldowns and retry windows.
- Repeat the phase 2a checks with real transfers and both proxy deployments. Verify persistence across rotation and replacement, share ID correlation and absence of sensitive values from operational, proxy and audit output. Verify owner-only references and independent history expiry after downtime.
- Require passing evidence for **T01–T52** and the [roadmap release checklist](../design/component-roadmap.md#release-readiness). A built image alone leaves deployment and recovery unverified.

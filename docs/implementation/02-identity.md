# 2. Identity and access

[Plan](README.md) · [Next phase](02a-operations.md) · [PRD §6](../../PRD.md#6-accounts-and-permissions) · [PRD §8](../../PRD.md#8-access-control)

Give the operator a recoverable root account and senders a protected sign-in flow. Establish authorization before exposing file operations.

## Required UI components

Build [roadmap items 14–17](../design/component-roadmap.md#phase-2--authentication-and-file-handoff) in order. Navigation reflects server permissions. PasswordDelay composes Countdown and Alert. LoginForm and ChangePasswordForm reuse the shared fields, PasswordInput and Button. Account management screens follow in phase 6.

## Implementation

1. Migrate accounts, roles, temporary-password state and revocable sessions. Initialize root once from [first-start settings or the operator CLI](../adr/0002-root-initialization.md). Implement the [server command](../../README.md#root-administrator-recovery) `mylink admin reset-root-password` using the same hashing and revocation path.
2. Add login, password change and administrator account APIs. Check session, role and target on every request. Provide one account-removal operation that will also terminate transfers when storage lands.
3. Use salted account password hashes and configure HTTPS through the trusted proxy. Sanitize application and proxy logging, including request paths. Implement reusable password throttling with server deadlines and a separate scope for share passwords.
4. Wire sign-in and mandatory change screens. Restore the remaining delay after refresh. Test narrow navigation and password entry with the on-screen keyboard.

## Acceptance criteria

| PRD | Observable result |
| --- | --- |
| AC-01, AC-10 | The operator selects root at or before first start. Restart preserves it. No account can remove or demote root. Only server-side recovery can reset its password. |
| AC-02, AC-03, AC-04 | Only administrators create accounts. No public signup page or API exists. Creation and reset accept a chosen or generated temporary password. First login blocks other operations until replacement. |
| AC-05, AC-09, AC-11 | Administrators may remove, reset or promote ordinary users. Only root can demote, reset or remove another administrator. Reset and removal invalidate every existing session of the target. |
| SC-01 | Direct requests enforce the same permissions as navigation. Only administrators can manage accounts or inspect another sender's list. Exercise each new endpoint as it lands. |
| SC-07, SC-09, SC-10, SC-11 | Failed logins count per IP and account name. Delays start at 1 second, double and stay capped at 1 hour on further failures. Early attempts skip verification and leave count and deadline unchanged. Success resets only that pair. |

## Verification

- **T15** — Compare administrator and root attempts to reset and remove another administrator through the API. Include attempts against root. Repeat through Accounts in phase 6.
- Verify HTTPS, stored hashes and redacted logs. Test first start, restart, operator recovery, revoked sessions and forced change. Use two clients and two account names to show independent delay counters. Check that untrusted forwarded headers cannot substitute the client IP.

## Delivery plan

Review the stack in order. Each branch builds on the previous one.

1. **Architecture** — [ADR 0001](../adr/0001-identity.md) records the deployment boundary, data model, authorization matrix, sign-in sequence and recovery sequence. Review [ADR 0002](../adr/0002-root-initialization.md) for the initialization flow, deployment scenarios and recovery boundary.
2. **Server and deployment** — migrate SQLite, add operator commands, proxy checks, password delays, sessions and account operations. Test direct requests, concurrent attempts, restart, recovery, revocation and T15.
3. **Production components** — build Navigation, PasswordDelay, LoginForm and ChangePasswordForm in roadmap order. Exercise keyboard and form transitions in Storybook, run accessibility checks and review pinned references at all five sizes.
4. **Browser integration** — connect React to the real API, exercise reload, delay, mandatory replacement, permitted navigation and logout across the Playwright matrix. Record evidence and outstanding manual checks.

[Phase 2a](02a-operations.md) adds persistent logs, transactional audit and a proxy-independent Compose deployment after the identity stack. Account management pages are phase 6. The signed-in shell identifies future destinations until their pages land. Phase 3 extends account removal with storage cleanup. Phase 4 reuses the delay policy for protected shares.

## Review and verification evidence

| Review order | What to check |
| --- | --- |
| [1. ADR and plan](https://github.com/robert-girard/MyLink/pull/11) | Single server, SQLite transactions, trusted proxy and authority matrix |
| [2. Root](https://github.com/robert-girard/MyLink/pull/12) | Schema, password policy, startup refusal and terminal recovery |
| [3. Sessions](https://github.com/robert-girard/MyLink/pull/13) | Deployment boundary, throttling and cookie lifecycle |
| [4. Accounts](https://github.com/robert-girard/MyLink/pull/14) | Actor and target checks, temporary replacement and revocation |
| [5. Components](https://github.com/robert-girard/MyLink/pull/15) | Roadmap items 14–17, Storybook interactions and visual comparisons |
| [6. Browser integration](https://github.com/robert-girard/MyLink/pull/16) | [App](../../frontend/src/App.tsx), [identity client](../../frontend/src/identity.ts) and [Playwright scenarios](../../frontend/tests/e2e/identity.spec.ts) |

The [server checks](https://github.com/robert-girard/MyLink/actions/runs/53004699569) include [startup](../../backend/tests/startup.rs) and [identity](../../backend/tests/identity.rs) tests. Local verification also exercised both hidden CLI prompts and an isolated Compose installation with a temporary certificate. The HTTP redirect, TLS health response and Secure login cookie passed. The proxy and application logs omitted the synthetic path, password and session cookie.

Storybook verified 90 interactions and accessibility results locally. The 22 new stories have 110 reviewed references across the five widths. After fixing focus following server rejection, all 110 comparisons passed in pinned Chromium.

All 60 local Playwright cases passed across Chromium, Firefox and WebKit at all five PRD sizes. The browser tests use the real login API, a fresh database and a controlled server clock. They include narrow menu dismissal, a 300px-high viewport for keyboard space, reloading during forced replacement and restoring a four-second delay after two seconds. The [phone sign-in](identity/app-signin.png), [delay](identity/app-delay.png), [required replacement](identity/app-change.png), [administrator navigation](identity/app-navigation.png) and [desktop replacement](identity/app-desktop.png) show integrated states with synthetic data.

Android 12 emulator checks used the built app in WebView with the Android screen keyboard. The [phone layout](identity/phone-android.png) supported password entry, correction and submission. In the tablet layout, pasting a temporary password reached the replacement form. Rotating with the keyboard open initially hid the confirmation field. After the fix, [landscape mode](identity/tablet-landscape.png) kept both the focused field and submission control visible. Both values survived rotation and the replacement succeeded. The automated regression checks the focused field without scrolling it into view from the test.

Keep final manual verification open for phone and tablet screen keyboards, native password managers, assistive technology announcements, rotation and WCAG review (T42, T44–T45). A short browser viewport approximates available space but cannot verify a device keyboard.

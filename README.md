# MyLink

MyLink is a self-hostable, temporary file sharing service. Product requirements are in [PRD.md](PRD.md), and the design system is in [docs/design](docs/design/README.md). Follow the [Release 1 implementation plan](docs/implementation/README.md) for phase order, acceptance criteria and PRD coverage.

## Local development

- Frontend: `cd frontend && npm install && npm run dev`
- Storybook: `cd frontend && npm run storybook`
- Playwright: `cd frontend && npx playwright install chromium firefox webkit && npm run test:e2e`
- Storybook visual regression: `cd frontend && npm run test:visual:docker` (see [visual verification](docs/design/component-roadmap.md#visual-verification) for creating and reviewing references)
- Backend: `cd backend && cargo run -p backend -- admin init-root operator` once, then `cargo run -p backend` (listens on `127.0.0.1:3000` and creates `data/mylink.db`)

The backend exposes `GET /api/health`. The Vite dev server proxies `/api` requests to the backend. Rust and Cargo 1.94 or newer are required.

## Testing the application

From `backend/`, run `cargo test --workspace --locked`. The startup tests exercise the health route on fresh and existing SQLite databases, failed migrations, unavailable connections and a shared test clock. The server keeps files in `data/files` outside the public asset directory.

From `frontend/`, run `npm run test:stories` for Storybook interactions and accessibility checks. Run `npm run test:e2e` with Rust and the Playwright browsers installed. Playwright builds the React app and the [test server](backend/examples/e2e.rs) once, then starts an isolated Axum server on a loopback port for each test. The test server serves `frontend/dist` and the real API together. Its temporary SQLite database and private files are removed at teardown.

Import `test` and `expect` from [the local fixtures](frontend/tests/e2e/fixtures.ts) in application specs. Use relative URLs for both `page` and `request`. The server clock starts at system time and stays fixed until the test calls `await server.advance(milliseconds)`. The call returns the new Unix time in milliseconds. This controls server time only. The production binary always uses the system clock.

## Database

SeaORM owns database access, and the `backend/migration` crate owns schema migrations. The backend applies pending migrations before it starts accepting requests. Add each schema change as a new migration; do not edit migrations already applied to an installation. The standalone migration command can inspect or apply migrations separately when an operator needs that deployment workflow, for example `cd backend && DATABASE_URL=sqlite://data/mylink.db?mode=rwc cargo run -p mylink-migration -- status`.

## Docker

Install your TLS certificate chain and key as `fullchain.pem` and `privkey.pem` under `/etc/mylink/tls` or export `MYLINK_TLS_DIR` pointing to a directory containing those files outside the repository. From the repository root, build the image and initialize an empty persistent volume before starting the server. Choose the root name in place of `operator`. Enter a password at the hidden terminal prompts. Account names are case-sensitive, up to 128 UTF-8 bytes, without control characters or surrounding whitespace. Passwords require at least 15 characters and at most 1024 UTF-8 bytes. Both root commands check the length before asking for confirmation. If the length is invalid or the entries differ, try again at the next prompt. Leave the first entry blank to cancel.

```sh
docker compose -f deploy/docker/compose.yaml build
docker compose -f deploy/docker/compose.yaml run --rm mylink mylink admin init-root operator
docker compose -f deploy/docker/compose.yaml up -d
```

The service refuses to start without root. Repeating initialization cannot replace that account. Copy `deploy/.env.example` to `deploy/.env` if you want to override the container defaults. The service keeps its SQLite database in the named `mylink-data` volume. Back up this volume to preserve installation data.

### Production HTTPS

Compose publishes only Nginx on ports 80 and 443. It redirects HTTP, terminates TLS and overwrites the scheme and client IP. Keep this proxy at the network edge. The private subnet is `172.30.53.0/24`. If changing it, update both static addresses and `MYLINK_TRUSTED_PROXY` together. The proxy suppresses request and error logs that may contain sensitive paths. Check certificate renewal and service health separately.

For an external proxy, keep Axum private and set `MYLINK_TRUSTED_PROXY` to the exact connecting IP. Overwrite `X-Forwarded-Proto` with `https` and `X-Forwarded-For` with a single client IP as in [nginx.conf](deploy/docker/nginx.conf). Direct HTTP without a trusted proxy is limited to loopback development. It ignores forwarded headers and uses a separate development cookie.

### Identity API

Send JSON with `X-MyLink: 1` on mutations. `POST /api/login` takes `name` and `password`. Success sets a 24-hour session cookie and returns the same account fields as `GET /api/session` (id, name, role and temporary). A 429 response gives `now` and `deadline` as Unix milliseconds. `POST /api/delay` reads those times for a name without checking a password. `POST /api/logout` revokes the current session.

A temporary session can inspect its own state, sign out or send a different `password` to `POST /api/password`. Replacement revokes all old sessions and sets a new cookie. A 422 response means the replacement was invalid.

| Administrator operation | Request | Body |
| --- | --- | --- |
| List accounts | `GET /api/accounts` | None |
| Create sender | `POST /api/accounts` | `{"name":"alex"}` |
| Reset password | `POST /api/accounts/{id}/reset` | `{}` |
| Promote or demote | `POST /api/accounts/{id}/role` | `{"role":"admin"}` or `{"role":"sender"}` |
| Remove account | `DELETE /api/accounts/{id}` | None |

For creation or reset, include a `password` to choose the temporary secret. Otherwise the response supplies it once in `generated`. Follow the [authority matrix](docs/adr/0001-identity.md#authority-and-recovery). Reset and removal revoke the target's sessions immediately.

### Root administrator recovery

Run `docker compose -f deploy/docker/compose.yaml exec -it mylink mylink admin reset-root-password` from the repository root. Enter and confirm a permanent replacement password. This revokes every existing root session on the persistent database. Only an operator with server access can perform recovery. No HTTP endpoint accepts root reset requests.

# MyLink

MyLink is a self-hostable, temporary file sharing service. Product requirements are in [PRD.md](PRD.md), and the design system is in [docs/design](docs/design/README.md). Follow the [Release 1 implementation plan](docs/implementation/README.md) for phase order, acceptance criteria and PRD coverage.

## Local development

- Frontend: `cd frontend && npm install && npm run dev`
- Storybook: `cd frontend && npm run storybook`
- Playwright: `cd frontend && npx playwright install chromium firefox webkit && npm run test:e2e`
- Storybook visual regression: `cd frontend && npm run test:visual:docker` (see [visual verification](docs/design/component-roadmap.md#visual-verification) for creating and reviewing references)
- Backend: `cd backend && cargo run -p backend` (listens on `0.0.0.0:3000` and creates `data/mylink.db`)

The backend exposes `GET /api/health`. The Vite dev server proxies `/api` requests to the backend. Rust and Cargo 1.94 or newer are required.

## Testing the application

From `backend/`, run `cargo test --workspace --locked`. The startup tests exercise the health route on fresh and existing SQLite databases, failed migrations, unavailable connections and a shared test clock. The server keeps files in `data/files` outside the public asset directory.

From `frontend/`, run `npm run test:stories` for Storybook interactions and accessibility checks. Run `npm run test:e2e` with Rust and the Playwright browsers installed. Playwright builds the React app and the [test server](backend/examples/e2e.rs) once, then starts an isolated Axum server on a loopback port for each test. The test server serves `frontend/dist` and the real API together. Its temporary SQLite database and private files are removed at teardown.

Import `test` and `expect` from [the local fixtures](frontend/tests/e2e/fixtures.ts) in application specs. Use relative URLs for both `page` and `request`. The server clock starts at system time and stays fixed until the test calls `await server.advance(milliseconds)`. The call returns the new Unix time in milliseconds. This controls server time only. The production binary always uses the system clock.

## Database

SeaORM owns database access, and the `backend/migration` crate owns schema migrations. The backend applies pending migrations before it starts accepting requests. Add each schema change as a new migration; do not edit migrations already applied to an installation. The standalone migration command can inspect or apply migrations separately when an operator needs that deployment workflow, for example `cd backend && DATABASE_URL=sqlite://data/mylink.db?mode=rwc cargo run -p mylink-migration -- status`.

## Docker

Run `docker compose -f deploy/docker/compose.yaml up --build` for local use. Copy `deploy/.env.example` to `deploy/.env` if you want to override the container defaults. The service listens on `127.0.0.1:3000` and keeps its SQLite database in the named `mylink-data` volume. Back up this volume to preserve installation data.

### Production HTTPS

Terminate HTTPS at an external reverse proxy. Keep MyLink reachable only from that proxy and forward the original scheme and client IP through trusted proxy headers. The current Compose port binding is loopback-only, suitable for a reverse proxy running on the Docker host. If the proxy runs in another container, attach both services to a private Docker network and do not publish MyLink's port publicly. The proxy must handle certificates and redirect HTTP requests to HTTPS. MyLink must only trust forwarded headers from the configured proxy.

### Root administrator recovery

The recovery path will be a server-side command in the MyLink executable, run by an operator with access to the persistent database volume: `docker compose exec -it mylink mylink admin reset-root-password`. It will prompt for a replacement password, update the root account, and revoke that account's existing sessions. It will not expose a public recovery endpoint. The command implementation belongs with the account and session schema so password hashing and session invalidation match normal account operations.

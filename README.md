# MyLink

MyLink is a self-hostable, temporary file sharing service. Product requirements are in [PRD.md](PRD.md), and the design system is in [docs/design](docs/design/README.md). Follow the [Release 1 implementation plan](docs/implementation/README.md) for phase order, acceptance criteria and PRD coverage.

[Storage API](docs/implementation/03-storage.md#server-api) · [System and data model](docs/adr/0006-storage.md) · [Deletion and recovery](docs/adr/0007-removal.md) · [Share and Receive](docs/adr/0008-share-and-receive.md)

**Phase 4** lets you sign in, select a file, optionally add a password and private reference, then choose **Share**. Open the copied link in a private browser window to try the recipient flow. A protected link reveals the file name and size after unlock. **Download** stays disabled until [phase 5](docs/implementation/05-downloads.md).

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

Run commands from the repository root. The base [Compose file](deploy/docker/compose.yaml) runs only MyLink and publishes no port. Keep the `mylink-data` volume and back it up. Copy `deploy/.env.example` to `deploy/.env` for optional service settings.

**Upgrading from the bundled proxy?** Keep the same Compose project and include `nginx.yaml` on every command to retain the existing proxy, addresses and volume. Before moving to a different proxy, stop and remove the old proxy service using the original configuration. Keep the data volume. Never run `down -v` on an installation you want to preserve.

### Production HTTPS

Choose one proxy configuration. Set the variables below in the shell running Compose. The service’s `deploy/.env` is separate from Compose interpolation.

**Existing reverse proxy.** Attach your proxy to a dedicated private Docker network and reserve a stable address for it. Supply the existing network name and the IP MyLink sees on incoming connections. Replace these example values.

```sh
export MYLINK_PROXY_NETWORK=mylink-edge
export MYLINK_TRUSTED_PROXY=172.28.0.2
export MYLINK_EDGE=external
```

Use [external.yaml](deploy/docker/external.yaml) with Caddy, Nginx Proxy Manager, Traefik or another proxy. Direct requests to `http://mylink:3000` over the shared network. For a custom deployment, the base service can join your own network with `MYLINK_TRUSTED_PROXY` in the container environment. A non-loopback listener requires this setting.

- Terminate TLS and redirect HTTP at the public edge. Overwrite incoming forwarding headers. Send exactly one `X-Forwarded-Proto: https` and one `X-Forwarded-For` containing the client IP. MyLink rejects untrusted peers and multiple addresses. The client IP scopes login and share password delays.
- Stream PUT bodies without proxy request buffering and allow the configured file size. MyLink checks each chunk against the authenticated reservation. Keep one running server per persistent volume.
- Check access **and** error output for request URLs, query strings, headers, cookies, bodies and upstream failures. Disable channels that cannot exclude sensitive fields. See the [proxy contract](docs/adr/0003-operational-logging.md#proxy-contract).
- Loopback development without a trusted proxy ignores forwarding headers and uses a separate development cookie.

**Optional Nginx example.** Set `export MYLINK_EDGE=nginx`. Install `fullchain.pem` and `privkey.pem` under `/etc/mylink/tls` or export `MYLINK_TLS_DIR` with their host directory. The [overlay](deploy/docker/nginx.yaml) publishes ports 80 and 443. If the subnet conflicts, change both addresses, subnet and trusted IP together. The [example configuration](deploy/docker/nginx.conf) suppresses access and error logs. Monitor health and certificate renewal separately.

**Compose command.** Define this shell function after choosing a proxy. Reuse it for setup, replacement and recovery.

```sh
mylink_compose() {
    docker compose -f deploy/docker/compose.yaml \
        -f "deploy/docker/${MYLINK_EDGE:?Choose external or nginx}.yaml" "$@"
}
mylink_compose config --services
```

### First installation

Choose **one** of the following setup methods. The operator selects the root name. Names are case-sensitive, up to 128 UTF-8 bytes, without surrounding whitespace or control characters. Use a single-line password of at least 15 characters and at most 1024 UTF-8 bytes.

**Mounted secret (recommended).** Provision a UTF-8 password file outside the repository, readable by the container user (UID 10001). A final LF or CRLF is optional. Supply the host path and account name to the [first-start overlay](deploy/docker/bootstrap.yaml).

```sh
export MYLINK_ROOT_USERNAME=operator
export MYLINK_ROOT_SECRET_PATH=/etc/mylink/secrets/root_password
mylink_compose -f deploy/docker/bootstrap.yaml up -d --build
```

**Environment variables.** Supply `MYLINK_ROOT_USERNAME` and `MYLINK_ROOT_PASSWORD` through the deployment environment of the MyLink container. For Compose, set them in a private `deploy/.env` and run `mylink_compose up -d --build`. A mounted file can also be supplied through `MYLINK_ROOT_PASSWORD_FILE` using its path inside the container. Never provide both password settings.

**Interactive CLI.** To initialize manually, build the image and run the command once on the same volume before serving.

```sh
mylink_compose build
mylink_compose run --rm mylink mylink admin init-root operator
mylink_compose up -d
```

Both root commands check length before confirmation and retry invalid or mismatched entries. Leave the first password entry blank to cancel.

### After setup

Verify that you can sign in, remove the bootstrap settings from your deployment and recreate the service on the same volume with your usual proxy and logging configuration. Run `mylink_compose up -d --force-recreate mylink` without the bootstrap overlay. You can now remove the mounted bootstrap file. MyLink skips setup when root exists. Changing bootstrap values cannot reset its password. See [ADR 0002](docs/adr/0002-root-initialization.md) for restart and error scenarios.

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

Run `mylink_compose exec -it mylink mylink admin reset-root-password` from the repository root. Enter and confirm a permanent replacement password. This revokes every existing root session on the persistent database. Only an operator with server access can perform recovery. No HTTP endpoint accepts root reset requests.

### Operational logs

The server writes each startup result and HTTP response as one JSON line to stdout and to `data/logs/mylink.jsonl`. In Docker, the file lives in the existing `mylink-data` volume at `/app/data/logs/mylink.jsonl`. No host logging service is required. Use `docker logs` for live output or read the files on the volume for earlier containers.

MyLink rotates the file at 10 MB (10,000,000 bytes) and keeps five archives, from `mylink.jsonl.1` (newest) through `mylink.jsonl.5`. Allow about 60 MB on the volume in addition to the database and shared files. Docker manages stdout retention separately. Restrict access to logs and backups. If you already retain stdout elsewhere, set `MYLINK_LOG_FILES=false` to disable file logging.

File output is best effort. If the background queue fills or the file cannot be written, MyLink reports a `logs.write` warning on stdout and continues serving requests. A full queue drops the file copy of that event. After a file error, correct the storage problem and restart MyLink to resume file output.

Service records include Unix time in milliseconds (`time_ms`), `level`, `operation` and a fixed `result`. HTTP records add a fresh random `request_id`, allowlisted `method`, numeric `status` and `duration_ms` to the log line. This timing measures handler completion. A future file transfer needs its own completion event.

| Input | Operations or results |
| --- | --- |
| Service | Storage, bootstrap, listener, serving and panic failures use fixed messages. Successful startup emits `server.start` with `listening`. |
| Requests | Health, login, delay, session, logout, password replacement and account operations use fixed operation names. Static and unknown paths use `http.fallback`. Unknown methods become `OTHER`. |
| Outcomes | `ok`, `redirect`, `missing`, `denied`, `throttled`, `rejected` or `failure` |

The server ignores `RUST_LOG`. Raw URLs, headers, bodies, credentials, SQL and user-supplied labels are excluded. The interactive CLI keeps its terminal prompts and diagnostics. See [ADR 0003](docs/adr/0003-operational-logging.md) for correlation and retention.

### Administrative audit

SQLite records root setup and recovery as server operator actions. Account creation, password resets, promotions, demotions and removals use the actor’s ID and role at the time of the change. Targets use stable IDs. Removing an account preserves the earlier records. Installing the migration on an existing database starts the audit trail at upgrade.

A failed audit insert prevents the administrative mutation and session revocation from committing. Administrative authorization denials are recorded separately after rollback. Unauthenticated callers are marked anonymous. Transport and malformed request failures appear in the operational logs. Ordinary sign-ins and first-login password changes are outside the administrative audit.

#### Root-only audit API

All endpoints use the existing root session. Send `X-MyLink: 1` on mutations. There is no endpoint to edit or delete individual entries.

- `GET /api/audit` returns up to 100 events, newest ID first. Use the last ID as `before_id` for the next page. Combine exact `actor_id`, `actor_role`, `action`, `target` and `result` filters with inclusive `from_ms`, exclusive `until_ms` and case-insensitive substring search `q` across actor, action, target and result. Times are Unix milliseconds.
- `GET /api/audit/retention` returns `{"days":90}` by default. Change the duration with `PUT /api/audit/retention` and a JSON body such as `{"days":30}`. Supply a positive whole number of days. Retention changes record the previous and new values.
- **Shortening retention immediately purges older entries.** Lengthening it never restores expired records. The server excludes expired entries at read time and deletes them at startup and once per minute. Audit expiry is independent of share history.

Audit API operations use `audit.list`, `audit.policy.read` and `audit.policy.update` in the JSON logs. Search values stay out of these records. A failed periodic cleanup emits `audit.purge` and retries on the next sweep.

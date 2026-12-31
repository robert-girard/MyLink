FROM node:22-bookworm-slim AS frontend-build
WORKDIR /workspace/frontend
COPY frontend/package*.json ./
RUN npm ci
COPY frontend/ ./
COPY docs/design/ /workspace/docs/design/
RUN npm run build

FROM rust:1.94-bookworm AS backend-build
WORKDIR /workspace
COPY backend/Cargo.toml backend/Cargo.lock ./backend/
COPY backend/migration/Cargo.toml ./backend/migration/Cargo.toml
COPY backend/src ./backend/src
COPY backend/migration/src ./backend/migration/src
RUN cargo build --release --manifest-path backend/Cargo.toml -p backend

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend-build /workspace/backend/target/release/backend /usr/local/bin/mylink
COPY --from=frontend-build /workspace/frontend/dist ./public
COPY docs/design/fonts/OFL.txt ./public/Atkinson-OFL.txt
RUN mkdir -p /app/data && chown -R 10001:10001 /app
USER 10001:10001
ENV MYLINK_LISTEN_ADDRESS=0.0.0.0:3000
ENV MYLINK_DATABASE_URL=sqlite:///app/data/mylink.db?mode=rwc
EXPOSE 3000
CMD ["/usr/local/bin/mylink"]

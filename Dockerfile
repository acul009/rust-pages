FROM rust:1.95-bookworm AS build

WORKDIR /app
COPY . .
RUN --mount=type=cache,id=it-rahn-pictures,target=/app/.cache/pictures \
    cargo run --release -p site -- build

FROM docker.io/library/caddy:2-alpine AS production
COPY --from=build /app/build /var/www/it-rahn.de
COPY Caddyfile /etc/caddy/Caddyfile
RUN caddy validate --config /etc/caddy/Caddyfile

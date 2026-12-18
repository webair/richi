FROM ghcr.io/pnpm/pnpm:12.30.1 AS builder
WORKDIR /app
COPY pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm fetch
COPY . .
RUN pnpm install --offline --frozen-lockfile
RUN pnpm run verify
RUN pnpm run build

FROM caddy:2.10.0
COPY <<'EOF' /etc/caddy/Caddyfile
:80 {
    root * /srv
    try_files {path} /index.html
    file_server
}
EOF
COPY --from=builder /app/dist /srv
EXPOSE 80

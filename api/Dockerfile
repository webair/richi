FROM alpine:3.25 AS builder

RUN apk add --no-cache rustup gcc musl-dev tzdata

ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
RUN rustup-init -y --no-modify-path --profile minimal --default-toolchain none

WORKDIR /app
COPY rust-toolchain.toml ./
RUN rustup toolchain install

WORKDIR /app/api
COPY api/Cargo.toml api/Cargo.lock ./

RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked \
    && rm -r src

COPY api/src ./src
RUN touch src/main.rs && cargo build --release --locked
RUN mkdir /app/logs

FROM scratch
COPY --from=builder /usr/share/zoneinfo /usr/share/zoneinfo
WORKDIR /app
COPY --from=builder /app/api/target/release/richi-lock-api ./
COPY --from=builder --chown=1000:1000 /app/logs ./logs
EXPOSE 3000
CMD ["./richi-lock-api"]

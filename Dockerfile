# docker build -t mcp-agent-hub -f Dockerfile . && docker run -ti --rm mcp-agent-hub
####################################################################################################
## Chef — install cargo-chef once, reused across stages
####################################################################################################
FROM rust:alpine AS chef

RUN apk add --no-cache lld musl musl-dev clang git make ca-certificates && \
    cargo install cargo-chef --locked

WORKDIR /app

####################################################################################################
## Planner — compute the dependency recipe from the full source tree
####################################################################################################
FROM chef AS planner

COPY . .
RUN cargo chef prepare --recipe-path recipe.json

####################################################################################################
## Builder — cook deps (cached layer), then build the app
####################################################################################################
FROM chef AS builder

# Cook dependencies — this layer is only invalidated when Cargo.toml / Cargo.lock change
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# Build the application — only this layer busts on source changes
COPY . .
ENV SQLX_OFFLINE=true
# RUN cargo build --release && cp target/release/mcp-agent-hub .

####################################################################################################
## Files — collect runtime files and create unprivileged user
####################################################################################################
FROM alpine:latest AS files

RUN apk update && \
    apk upgrade --no-cache && \
    apk add --no-cache ca-certificates mailcap tzdata

RUN update-ca-certificates

ENV USER=mcp-agent-hub
ENV UID=10001
RUN adduser \
    --disabled-password \
    --gecos "" \
    --home "/nonexistent" \
    --shell "/sbin/nologin" \
    --no-create-home \
    --uid "${UID}" \
    "${USER}"

####################################################################################################
## Final image
####################################################################################################
FROM scratch

COPY --from=files --chown=10001:1000 \
    /etc/passwd \
    /etc/group \
    /etc/mime.types \
    /etc/

COPY --from=files --chown=10001:1000 /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=files --chown=10001:1000 /usr/share/zoneinfo /usr/share/zoneinfo

# COPY --from=builder /app/mcp-agent-hub /bin/mcp-agent-hub

USER mcp-agent-hub:mcp-agent-hub

WORKDIR /data
WORKDIR /app

ENV RUST_LOG=info
ENV DATABASE_URL=sqlite:///data/mcp.db
ENV HTTP_PORT=22001

VOLUME /data

ENTRYPOINT ["/bin/mcp-agent-hub"]

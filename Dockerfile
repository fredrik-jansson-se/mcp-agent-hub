# docker build -t myip:scratch -f Dockerfile.scratch . && docker run -ti --rm myip:scratch
####################################################################################################
## Build
####################################################################################################
FROM rust:alpine AS builder

RUN apk update && \
    apk upgrade --no-cache && \
    apk add --no-cache lld musl musl-dev clang git make ca-certificates

WORKDIR /app
COPY . ./
RUN --mount=type=cache,target=/app/target/ \
    --mount=type=cache,target=/usr/local/cargo/git/db \
    --mount=type=cache,target=/usr/local/cargo/registry/ \
    cargo build --release && cp target/release/mcp-mailbox .
# Copy the app from the case, otherwise it's not available below

####################################################################################################
## This stage is used to get the correct files into the final image
####################################################################################################
FROM alpine:latest AS files

# mailcap is used for content type (MIME type) detection
# tzdata is used for timezones info
RUN apk update && \
    apk upgrade --no-cache && \
    apk add --no-cache ca-certificates mailcap tzdata

RUN update-ca-certificates

ENV USER=mcp-mailbox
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

# /etc/mime.types may be used to detect the MIME type of files
COPY --from=files --chown=10001:1000 \
    /etc/passwd \
    /etc/group \
    /etc/mime.types \
    /etc/

COPY --from=files --chown=10001:1000 /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=files --chown=10001:1000 /usr/share/zoneinfo /usr/share/zoneinfo

COPY --from=builder /app/mcp-mailbox /bin/mcp-mailbox

# Use an unprivileged user.
USER mcp-mailbox:mcp-mailbox

WORKDIR /data
WORKDIR /app

ENV RUST_LOG=info
ENV DATABASE_URL=sqlite:///data/mcp.db
ENV HTTP_PORT=22001

VOLUME /data

ENTRYPOINT ["/bin/mcp-mailbox"]

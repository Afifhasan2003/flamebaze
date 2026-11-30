# Multi-stage Dockerfile for Flamebaze Services
# Stage 1: Build Angular Console UI
FROM node:20-alpine AS ui-builder
WORKDIR /app/ui
COPY ui/package.json ui/package-lock.json* ./
RUN npm install
COPY ui/ ./
RUN npm run build

# Stage 2: Build Rust Binaries with musl target for static linking
FROM rust:alpine AS rust-builder
RUN apk add --no-cache musl-dev perl make
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY crates ./crates
COPY bins ./bins
COPY rust-toolchain.toml ./
COPY --from=ui-builder /app/ui/dist ./ui/dist

ARG BIN=flamebaze-auth
RUN cargo build --release --bin ${BIN}
RUN cp /app/target/release/${BIN} /app/target_binary

# Stage 3: Minimal Distroless / Scratch Runtime
FROM alpine:3.20 AS runtime
RUN apk add --no-cache ca-certificates tzdata
RUN addgroup -S -g 1000 flamebaze && adduser -S -u 1000 -G flamebaze flamebaze
WORKDIR /var/lib/flamebaze
RUN chown -R flamebaze:flamebaze /var/lib/flamebaze

COPY --from=rust-builder /app/target_binary /usr/local/bin/flamebaze-service

USER flamebaze
ENV FLAMEBAZE_DATA_DIR=/var/lib/flamebaze
ENTRYPOINT ["/usr/local/bin/flamebaze-service"]

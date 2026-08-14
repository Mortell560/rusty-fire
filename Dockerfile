FROM rust:alpine AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p rusty-fire -p rusty-fire-api

FROM alpine:latest
WORKDIR /app
COPY --from=builder /app/target/release/rusty-fire /usr/local/bin/rusty-fire
COPY --from=builder /app/target/release/rusty-fire-api /usr/local/bin/rusty-fire-api
CMD ["/usr/local/bin/rusty-fire"]

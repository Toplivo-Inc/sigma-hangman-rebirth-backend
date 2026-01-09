FROM rust:alpine AS builder

RUN apk add --no-cache musl-dev openssl-dev pkgconfig

WORKDIR /app

COPY . .

RUN cargo build --release

FROM alpine:3.20

RUN apk add --no-cache ca-certificates

COPY --from=builder /app/target/release/sigma-hangman-rebirth-backend /usr/local/bin/app

EXPOSE 8080
CMD ["/usr/local/bin/app"]


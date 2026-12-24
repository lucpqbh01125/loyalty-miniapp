FROM rust:1-bookworm

RUN rustup component add clippy rustfmt

WORKDIR /app
EXPOSE 8080

CMD ["cargo", "run"]

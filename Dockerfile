FROM rust:1-slim AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY examples examples
RUN cargo build --locked --release --no-default-features --bin modelbench-cli
FROM debian:stable-slim
COPY --from=build /app/target/release/modelbench-cli /usr/local/bin/
COPY examples /examples
USER 65532:65532
ENTRYPOINT ["modelbench-cli"]
CMD ["/examples/demo.json"]

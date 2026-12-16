# One build for the four Rust services; pick one with --build-arg BIN=<service>.
FROM rust:1-slim AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake clang && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY services ./services
COPY fixtures ./fixtures
RUN cargo build --release --workspace

FROM gcr.io/distroless/cc-debian13:nonroot
ARG BIN
COPY --from=build /src/target/release/${BIN} /app/service
COPY --from=build /src/fixtures /app/fixtures
WORKDIR /app
ENV PORT=8080
EXPOSE 8080
ENTRYPOINT ["/app/service"]

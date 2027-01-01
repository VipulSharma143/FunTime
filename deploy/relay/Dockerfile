FROM rust:1.85-bookworm AS builder

RUN apt-get update -qq && apt-get install -y --no-install-recommends libasound2-dev pkg-config && rm -rf /var/lib/apt/lists/*

WORKDIR /src
COPY . .

RUN cd Funtime && cargo build --release -p pixel_raid_launcher --bin funtime

FROM debian:bookworm-slim
RUN apt-get update -qq && apt-get install -y --no-install-recommends libasound2 ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/Funtime/target/release/funtime /usr/local/bin/funtime

EXPOSE 7788
CMD ["sh", "-c", "exec funtime relay --port ${PORT:-7788}"]

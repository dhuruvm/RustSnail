FROM rust:1-slim AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p rust-snail-blog

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/rust-snail-blog /usr/local/bin/rust-snail-blog
COPY --from=build /app/examples/blog/templates /app/templates
COPY --from=build /app/examples/blog/static /app/examples/blog/static
ENV HOST=0.0.0.0 PORT=8080 DATABASE_URL=sqlite:/data/rust_snail.db RUST_SNAIL_ENV=production RUST_LOG=info
RUN mkdir -p /data
EXPOSE 8080
USER nobody
CMD ["rust-snail-blog"]

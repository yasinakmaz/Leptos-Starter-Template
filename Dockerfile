FROM rust:slim-bookworm AS builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL https://deb.nodesource.com/setup_20.x | bash - \
    && apt-get install -y nodejs \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-leptos --locked

RUN rustup target add wasm32-unknown-unknown

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && \
    echo '#[allow(unused)] fn main() {}' > src/main.rs && \
    echo '' > src/lib.rs

RUN cargo build --release --features ssr 2>/dev/null || true

COPY src ./src
COPY public ./public
COPY style ./style
COPY package.json tailwind.config.js ./

RUN npm install

RUN cargo leptos build --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/leptos-ui-project ./leptos-ui-project

COPY --from=builder /app/target/site ./target/site

ENV LEPTOS_SITE_ADDR="0.0.0.0:3000"
ENV LEPTOS_SITE_ROOT="target/site"

EXPOSE 3000

CMD ["./leptos-ui-project"]

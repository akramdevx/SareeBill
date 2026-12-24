FROM node:22-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
RUN npm run build

FROM rust:1.86-slim-bookworm AS backend
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database
COPY lang ./lang
COPY resources/views ./resources/views
RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    chromium \
    fonts-noto-core \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

ENV APP_ENV=production \
    APP_DEBUG=false \
    CHROME_PATH=/usr/bin/chromium

COPY --from=backend /app/target/release/sareebill /usr/local/bin/sareebill
COPY --from=frontend /app/public/build ./public/build
COPY lang ./lang
COPY resources/views ./resources/views

RUN mkdir -p storage/app/private/logos && useradd --system --home /app sareebill && chown -R sareebill:sareebill /app
USER sareebill

EXPOSE 8000
CMD ["sh", "-c", "sareebill migrate --force && sareebill serve --host 0.0.0.0 --port 8000"]

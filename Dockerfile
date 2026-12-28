# Multi-stage build de Venator (100% Rust: Leptos WASM + axum/SeaORM en un único contenedor).
# Construir desde la raíz del repositorio:
#   docker build -t venator:latest .

# ── Etapa 1: compilación del frontend (Leptos CSR → WASM + Tailwind v4 vía Trunk) ────────────────
FROM rust:1.97-bookworm AS front-builder

RUN rustup target add wasm32-unknown-unknown \
    && cargo install --locked trunk --version 0.22.1

WORKDIR /app/Leptos-Front
COPY Leptos-Front/Cargo.toml Leptos-Front/Cargo.lock Leptos-Front/Trunk.toml Leptos-Front/index.html ./
COPY Leptos-Front/public ./public
COPY Leptos-Front/style ./style
COPY Leptos-Front/src ./src

RUN trunk build --release

# ── Etapa 2: compilación del backend (binarios `sea_backend` y CLI `migracion`) ──────────────────
FROM rust:1.97-bookworm AS back-builder

WORKDIR /app/sea_backend
COPY sea_backend/Cargo.toml sea_backend/Cargo.lock ./
COPY sea_backend/crates ./crates

RUN cargo build --release --locked --workspace --bin sea_backend --bin migracion

# ── Etapa 3: imagen final liviana (solo binario + CLI migracion + estáticos del front) ───────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home venator

WORKDIR /srv/venator

COPY --from=back-builder /app/sea_backend/target/release/sea_backend /usr/local/bin/sea_backend
COPY --from=back-builder /app/sea_backend/target/release/migracion /usr/local/bin/migracion
COPY --from=front-builder /app/Leptos-Front/dist /srv/venator/dist

RUN chown -R venator:venator /srv/venator
USER venator

ENV DIRECCION=0.0.0.0:3300 \
    DIR_ESTATICOS=/srv/venator/dist \
    LOG_FORMATO=json \
    RUST_LOG=info,sea_orm=warn,sqlx=warn \
    COOKIE_SEGURA=true

EXPOSE 3300

HEALTHCHECK --interval=30s --timeout=3s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3300/api/salud || exit 1

CMD ["sea_backend"]

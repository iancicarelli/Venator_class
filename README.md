# Venator — Portal de clientes

> *Venator* (lat.): cazador.

Portal web de autogestión postventa para clientes de una multitienda **ficticia**, escrito de punta a punta en **Rust**: frontend en **Leptos 0.8 (WebAssembly)** y backend en **axum 0.8 + SeaORM 2 + PostgreSQL 16**, servidos juntos desde un único binario.

Es un proyecto de **portafolio** diseñado para probarse en **un clic sin registrarse**: el visitante elige uno de 3 perfiles de demostración (`Martina Fuentes · Premium`, `Tomás Herrera · Ultra`, `Javiera Soto · Gratis`) y opera sobre una copia aislada en base de datos, con todos los datos ficticios.

---

## Qué se puede probar

- **Acceso demo sin credenciales (anti-phishing):** 3 perfiles plantilla con escenarios distintos (pedido en camino, plan Ultra sin upgrade, plan Gratis sin teléfono ni cobros pendientes).
- **Inicio (`/portal`):** seguimiento vertical del pedido en curso, métricas calculadas en backend (próximo cobro, compras de los últimos 12 meses y ahorro estimado del plan), compras recientes clicables y tarjeta de suscripción.
- **Pedidos (`/portal/pedidos` y `/portal/pedidos/:numero`):** historial con filtros por estado, detalle completo con productos, desglose (`subtotal`, `descuento`, `despacho`, `total`), dirección histórica de entrega, timeline paso a paso y vínculo a la boleta asociada.
- **Suscripción (`/portal/suscripcion`):** comparador de planes (`Gratis`, `Premium`, `Ultra`) con diferencia mensual, cambio de plan, cancelación y reactivación sincronizados con la boleta pendiente.
- **Facturación (`/portal/facturacion`):** filtros y paginación de boletas, modal de detalle, **descarga de comprobante PDF** generado en memoria en Rust puro, **exportación CSV**, **reintento de cobros rechazados** y gestión de **medios de pago ficticios** (solo marca y últimos 4 dígitos).
- **Mi cuenta (`/portal/cuenta`):** edición de perfil personal, libreta de direcciones (crear, marcar principal, eliminar) y switches inmediatos de preferencias de avisos.
- **Ayuda y notificaciones:** modal informativo con botón **"Reiniciar datos de mi demo"** y acceso directo al contrato `/api/openapi.json`, además de campana de avisos derivados dinámicamente.

---

## Decisiones de arquitectura

| Decisión | Cómo está resuelto |
|---|---|
| **100% Rust full-stack** | Frontend CSR en Leptos 0.8 + Tailwind v4 compilado a WASM (`wasm-opt -z`) y servido como estáticos con fallback SPA desde el mismo binario `sea_backend`. |
| **Monolito modular estricto** | Workspace dividido en `app` → `canales/portal_api` → `dominio/{clientes, cuentas, pagos, pedidos, suscripciones}` + `migracion`, con dependencias en una sola dirección. |
| **Sesiones demo aisladas** | Entrar clona en una transacción la plantilla elegida (`clientes.plantilla_id`), guarda solo el hash SHA-256 del token en `sesiones_demo` (cookie `HttpOnly` + `SameSite=Lax`) y borra todo por `ON DELETE CASCADE` al salir o expirar (purga automática cada 15 min + `pg_advisory_xact_lock` para respetar `MAX_SESIONES_DEMO`). |
| **Demo que no envejece** | Las fechas de la semilla son relativas a hoy (`America/Santiago`) y, además, al clonar cada sesión se desplazan automáticamente al día actual. |
| **Sin dependencias pesadas** | Comprobante PDF 1.4 generado en memoria en Rust puro (`Helvetica` con `WinAnsiEncoding`) y exportación CSV sin librerías del sistema. |
| **Contrato y observabilidad** | `GET /api/openapi.json` autogenerado con `utoipa`, `GET /api/salud` (200/503) para healthcheck, errores uniformes `{ "codigo", "mensaje" }` y logs `tracing` (texto o JSON). |

---

## Stack

| Capa | Tecnología |
|---|---|
| Frontend | Rust · Leptos 0.8 (CSR / WASM) · Trunk · Tailwind CSS v4 (sin Node) |
| Backend | Rust · axum 0.8 · SeaORM 2 · PostgreSQL 16 · utoipa |
| Despliegue | Docker multi-stage · Docker Compose · Caddy 2 (HTTPS automático) |

---

## Ejecución local (3 pasos)

Requisitos: `rustup` (el toolchain `1.97.1` y el target `wasm32-unknown-unknown` se instalan automáticamente), `trunk` (`cargo install trunk --locked`) y Docker.

```bash
# 1. Levantar PostgreSQL 16 de desarrollo (127.0.0.1:5434) y copiar variables
cd sea_backend
docker compose -f docker-compose.dev.yml up -d
cp .env.example .env && chmod 600 .env

# 2. Compilar el frontend (o usar `trunk serve` en otra terminal para hot-reload en :3200)
(cd ../Leptos-Front && trunk build)

# 3. Levantar el servidor (aplica migraciones y semilla automáticamente al arrancar)
cargo run
```

Abrir <http://127.0.0.1:3300> (o <http://127.0.0.1:3200> si usas `trunk serve`, con proxy automático a `/api`).

### Verificación y tests

```bash
# Pruebas de integración contra PostgreSQL real (migraciones + flujo HTTP completo de portal_api)
cd sea_backend && cargo test --workspace

# Linter estricto en backend y frontend
(cd sea_backend && cargo clippy --workspace --all-targets -- -D warnings)
(cd Leptos-Front && cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings)
```

---

## Despliegue con Docker Compose + Caddy

> **En revisión**: `deploy/` levanta su propio Caddy en los puertos 80/443, así que no sirve en un
> servidor que ya tiene un proxy. Faltan además límites por IP y de recursos antes de publicar la demo.

Ver la guía corta en [deploy/README.md](deploy/README.md):

```bash
cd deploy
cp .env.example .env && chmod 600 .env
docker compose up -d --build
```

---

## Capturas

> Agrega aquí tus capturas tomadas en navegador (`docs/capturas/`) para la portada del repositorio:
> - Acceso demo (selector de 3 perfiles)
> - Inicio (seguimiento del pedido activo + métricas)
> - Pedidos y detalle de envío
> - Comparador de suscripción
> - Facturación (boletas, PDF y medios de pago)

---

## Estructura del repositorio

```text
Venator_Class/
├── Leptos-Front/         Front Leptos 0.8 CSR + Tailwind v4 (ver su README)
├── sea_backend/          Backend Rust: app, migracion, canales/portal_api y dominio/*
├── deploy/               Docker Compose de producción, Caddyfile y .env.example
├── Dockerfile            Build multi-stage (Trunk release + Cargo release → bookworm-slim)
└── ROADMAP_MVP.md        Planificación y seguimiento de fases del MVP
```

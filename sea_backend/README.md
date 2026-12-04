# sea_backend — backend Rust + SeaORM de Venator

Monolito modular del portal de clientes (demo). Dependencias en una sola dirección:
`canales → dominio`.

| Crate | Qué es |
|---|---|
| `app` | Binario `sea_backend`: configuración, logs, BD, router y apagado ordenado. Sin lógica de negocio. |
| `migracion` | Esquema PostgreSQL (`src/sql/esquema.sql`), semilla ficticia (`src/sql/semilla.sql`) y CLI. |
| `canales/portal_api` | Rutas HTTP bajo `/api`. |
| `dominio/*` | `clientes`, `pedidos`, `suscripciones`, `pagos`, `cuentas` (sesiones demo). |

## Desarrollo local

```bash
# 1. PostgreSQL 16 en 127.0.0.1:5434 (solo desarrollo)
docker compose -f docker-compose.dev.yml up -d

# 2. Variables
cp .env.example .env && chmod 600 .env

# 3. Front compilado (el binario lo sirve desde DIR_ESTATICOS)
(cd ../Leptos-Front && trunk build)

# 4. Servidor: migra y siembra solo al arrancar
cargo run                      # http://127.0.0.1:3300
```

| Ruta | Qué devuelve |
|---|---|
| `GET /api/salud` | Estado del servicio y de la BD (200 / 503) |
| `GET /api/openapi.json` | Contrato OpenAPI |
| `/api/*` desconocida | 404 en JSON |
| cualquier otra | Estáticos del front, con fallback a `index.html` |

## Base de datos

```bash
cargo run -p migracion -- subir       # migraciones pendientes + semilla si está vacía
cargo run -p migracion -- reiniciar   # borra todos los datos y vuelve a la semilla
cargo run -p migracion -- estado      # migraciones aplicadas
cargo test --workspace                # incluye la prueba de integración contra Postgres
```

- Los clientes de la semilla son **plantillas**: entrar a la demo clona una y la copia queda
  atada a la sesión. Al expirar la sesión se borra la copia.
- Las fechas de la semilla son relativas a hoy, así que la demo no envejece.
- Todos los datos son ficticios: correos `example.com`, teléfonos `+56 9 0000 …` y tarjetas con
  solo 4 dígitos de prueba.
- La prueba de integración crea y borra su propia BD (`venator_prueba_*`) en el servidor de
  `DATABASE_URL`. Si la variable no está definida, se salta.

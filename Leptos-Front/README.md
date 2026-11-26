# Leptos-Front — cómo levantarlo

Front del portal de clientes (Venator): **Leptos 0.8 CSR**, compilado a WebAssembly con
**Trunk** y estilado con **Tailwind v4**. Por ahora es **solo visual**: no hay API ni sesión, y
todos los datos que se ven salen de `src/demo.rs`.

## Requisitos

| Herramienta | Versión | Cómo se obtiene |
|---|---|---|
| Rust (rustup) | 1.97.1 + target `wasm32-unknown-unknown` | automático por `rust-toolchain.toml` |
| Trunk | 0.22.x | `cargo install trunk --locked` |
| Tailwind CLI | 4.1.13 | Trunk lo descarga solo (no hace falta Node) |

1. Instalar rustup si no está: <https://rustup.rs>
2. Instalar Trunk:

   ```bash
   cargo install trunk --locked
   ```

No hay que elegir versión de Rust ni agregar el target de wasm a mano: al ejecutar cualquier
comando de `cargo`/`trunk` dentro de esta carpeta, rustup lee `rust-toolchain.toml` e instala lo
que falte. La primera vez tarda un poco.

## Desarrollo

```bash
cd Leptos-Front
trunk serve
```

Abrir <http://127.0.0.1:3200>. Trunk recompila y recarga el navegador al guardar cambios en
`src/`, `style/` o `index.html`.

- `/` → login (cualquier dato sirve; entra directo al portal)
- `/activar`, `/recuperar` → flujos de acceso
- `/portal` → resumen; también se puede abrir directo, todavía no hay sesión

Para abrirlo desde otro equipo de la red: `trunk serve --address 0.0.0.0`.

## Build de producción

```bash
trunk build --release
```

Deja los estáticos en `dist/` (HTML, JS, `.wasm` optimizado con `wasm-opt -z`, CSS y `public/`).
El perfil `release` de `Cargo.toml` ya está ajustado para tamaño.

## Estructura

```
Leptos-Front/
├── index.html            punto de entrada de Trunk (favicon, Tailwind, crate Rust)
├── Trunk.toml            puerto 3200, versión de Tailwind, proxy /api (comentado)
├── rust-toolchain.toml   fija Rust 1.97.1 + wasm32
├── public/               favicon, se copia tal cual a dist/
├── style/
│   ├── main.css          Tailwind + @theme con los tokens (paleta por defecto borrada)
│   └── tokens.css        colores de marca; único lugar con hex/rgba
└── src/
    ├── main.rs           monta la app
    ├── app.rs            rutas
    ├── navegacion.rs     ítems del menú
    ├── demo.rs           datos falsos (lo que después vendrá de la API)
    ├── componentes/      barra, íconos, piezas de UI reutilizables
    └── paginas/          acceso, resumen, plan, autogestión, marco del portal
```

## Convenciones

- Colores solo vía tokens: `bg-surface`, `text-ink`, `bg-primary`… `bg-blue-500` no existe a
  propósito. Para un color nuevo, agregarlo en `style/tokens.css` y mapearlo en `style/main.css`.
- Identificadores en español (`paginas`, `componentes`, `Tarjeta`).
- Todo dato de ejemplo va en `src/demo.rs`, nunca hardcodeado en una página.

## Cuando exista la API

Descomentar el bloque `[[proxy]]` de `Trunk.toml` para que `trunk serve` reenvíe `/api` al
backend local (`http://127.0.0.1:3300/api/`).

## Problemas comunes

| Síntoma | Causa / solución |
|---|---|
| `can't find crate for 'core'` | Falta el target wasm. Ejecutar desde `Leptos-Front/` (para que aplique `rust-toolchain.toml`) o `rustup target add wasm32-unknown-unknown`. |
| `Address already in use` (3200) | Otro `trunk serve` abierto. Cerrarlo o usar `trunk serve --port 3201`. |
| Una clase de Tailwind no aplica | Las clases se leen de `src/` (`@source "../src"`); revisar que el color exista como token. |
| Falla la descarga de Tailwind | Trunk necesita internet la primera vez; después queda en caché. |
| Una ruta da 404 al recargar en un servidor | Es una SPA: el servidor debe devolver `index.html` para rutas desconocidas (`trunk serve` ya lo hace). |

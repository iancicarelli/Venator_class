# Leptos-Front — cómo levantarlo

Front del portal de clientes (Venator): **Leptos 0.8 CSR**, compilado a WebAssembly con
**Trunk** y estilado con **Tailwind v4**. Todos los datos vienen de la API de `sea_backend`, con una
sesión demo por cookie.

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

Necesita el backend corriendo en `127.0.0.1:3300` (ver `../sea_backend/README.md`); `trunk serve` le
reenvía `/api` (bloque `[[proxy]]` de `Trunk.toml`).

```bash
cd Leptos-Front
trunk serve
```

Abrir <http://127.0.0.1:3200>. Trunk recompila y recarga el navegador al guardar cambios en
`src/`, `style/` o `index.html`.

- `/` → entrada a la demo (un clic, sin credenciales; 3 perfiles)
- `/portal` → Inicio. Sin sesión, todo `/portal/*` vuelve a `/`
- `/portal/pedidos` y `/portal/pedidos/:numero` → historial y detalle con seguimiento
- `/portal/suscripcion` → comparar, cambiar, cancelar y reactivar el plan
- `/portal/facturacion` → boletas, PDF, CSV y medios de pago
- `/portal/cuenta` → datos personales, direcciones y preferencias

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
├── Trunk.toml            puerto 3200, versión de Tailwind, proxy /api → :3300
├── rust-toolchain.toml   fija Rust 1.97.1 + wasm32
├── public/               favicon y fuentes (woff2 + licencias OFL), se copian tal cual a dist/
├── style/
│   ├── main.css          Tailwind + @theme con los tokens, @font-face, botones y clases base
│   └── tokens.css        colores (marca, neutros, estados); único lugar con hex/rgba
└── src/
    ├── main.rs           monta la app
    ├── app.rs            rutas
    ├── navegacion.rs     grupos y secciones del menú (lateral y miga)
    ├── api/              cliente HTTP y tipos de la API
    ├── formato.rs        pesos, fechas, iniciales y estados
    ├── componentes/      marco (barras lateral y superior), seguimiento, íconos, kit de UI
    └── paginas/          acceso, marco del portal y las 5 secciones
```

## Convenciones

- Colores solo vía tokens: `bg-fondo`, `bg-tarjeta`, `text-fuerte` (tinta), `text-debil`,
  `border-borde`, `bg-marca`, `bg-tinta`… `bg-blue-500` no existe a propósito. Para un color nuevo, agregarlo en
  `style/tokens.css` y mapearlo en `style/main.css`.
- **Marca (`marca`) solo en interactivos principales**: botón primario y ítem/enlace activo.
- Títulos con `.titulo` (Inter 400). Texto en Public Sans; rótulos con `.etq` (IBM Plex Mono).
- Botones: `btn btn-1` (primario, uno por zona), `btn btn-2` (secundario), `btn btn-3`
  (terciario); sobre bandas de color, `btn-inverso` y `btn-claro`; `btn-sm` para filas.
- Bandas de marca: componente `Banda` (`Fondo::Profundo` / `Fondo::Medio`), texto en blanco.
- Distribución en embudo: cada bloque más angosto y centrado que el anterior.
- Tarjetas: `.tarjeta` (borde + sombra suave) y `.tarjeta-elevada` (más sombra, métricas y
  listas); `.elevable` para las que se levantan al pasar el mouse. Rótulos en mono: `.etq`. Cifras alineadas: `.cifras`.
- Estados: componente `Insignia` con `Tono::{Ok, Aviso, Error, Neutro}`; siempre texto + punto.
- Listas con celdas combinadas (dato principal + secundario en una celda) en vez de tablas.
- Identificadores en español (`paginas`, `componentes`, `Tarjeta`).
- Los datos vienen de `src/api/`, nunca escritos en una página.

## Problemas comunes

| Síntoma | Causa / solución |
|---|---|
| La entrada muestra un error al cargar los perfiles | El backend no está corriendo en `127.0.0.1:3300`. |
| `can't find crate for 'core'` | Falta el target wasm. Ejecutar desde `Leptos-Front/` (para que aplique `rust-toolchain.toml`) o `rustup target add wasm32-unknown-unknown`. |
| `Address already in use` (3200) | Otro `trunk serve` abierto. Cerrarlo o usar `trunk serve --port 3201`. |
| Una clase de Tailwind no aplica | Las clases se leen de `src/` (`@source "../src"`); revisar que el color exista como token. |
| Falla la descarga de Tailwind | Trunk necesita internet la primera vez; después queda en caché. |
| Una ruta da 404 al recargar en un servidor | Es una SPA: el servidor debe devolver `index.html` para rutas desconocidas (`trunk serve` ya lo hace). |

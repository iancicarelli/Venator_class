# Venator — Portal de clientes

> *Venator* (lat.): cazador.

Portal web de autogestión para clientes de una empresa de servicios **ficticia**, escrito de punta
a punta en **Rust**: front en **Leptos** (WebAssembly) y backend en **axum + SeaORM** con base de
datos propia.

Es un proyecto de portafolio pensado para **probarse sin registrarse**: se entra con una cuenta de
demostración y todos los datos son inventados.

**Estado: en reconstrucción.** El esqueleto viene de un proyecto anterior y se está rehaciendo
como producto genérico (nuevo diseño, nueva base de datos y despliegue propio).

## Stack

| Parte | Tecnología |
|---|---|
| Front | Leptos 0.8 (CSR) · Trunk · Tailwind v4 |
| Backend | Rust · axum 0.8 · SeaORM 2 · monolito modular |
| Despliegue | Docker Compose detrás de un proxy Caddy con HTTPS |

## Estructura

```
Venator_class/
├── Leptos-Front/   front del portal (ver su README para levantarlo)
└── sea_backend/    backend: workspace Rust canales → dominio → integraciones
```

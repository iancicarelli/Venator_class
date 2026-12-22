# Venator — Revisión actual y Roadmap al MVP

> **Documento histórico** (2026-12-16): describe cómo se construyó el MVP; el diagnóstico de la
> sección 1 es anterior a ese trabajo. En la revisión del 2026-12-22 quedaron pendientes los límites
> por IP y cabeceras de seguridad, la adaptación de `deploy/` a una VPS con proxy compartido, la
> prueba de la imagen Docker y la integración continua.

> **Enfoque:** Terminar un **MVP de portafolio** de punta a punta en Rust (`Leptos` + `axum` + `SeaORM` + `PostgreSQL`), ajustado al alcance real que ya proyecta el frontend y manteniendo un **backend pequeño, limpio y demostrable**, sin sobre-ingeniería.

---

## 1. Diagnóstico del estado actual

El proyecto tiene una base sólida (correspondiente a las **Fases 0, 1 y 2** del historial de commits), con una arquitectura clara y un sistema visual bien resuelto, pero **hoy el frontend y el backend todavía no se hablan** y el núcleo funcional del backend está vacío.

### Resumen por capa

| Área | Estado actual | Qué ya existe | Qué falta para el MVP |
|---|---|---|---|
| **Diseño y shell del Front** | ~85% | Sistema de tokens (`tokens.css` / `main.css`), fuentes locales, `BarraSuperior`, `BarraLateral` accesible, `MarcoPortal`, íconos inline y kit UI (`ui.rs`). | Adaptar componentes UI de `&'static str` a strings dinámicos; sumar Modal/Drawer, Toast y estados de carga/error/vacío. |
| **Páginas del Front** | ~35% | `Login` (`/`), `Inicio` (`/portal`) y `Facturacion` (`/portal/facturacion`) visuales con datos estáticos de `demo.rs`. | Conectar a la API; construir `Pedidos`, `Suscripcion` y `Cuenta` (hoy en `<Proximamente/>`); dar acción a los botones pendientes. |
| **Base de datos (`migracion`)** | ~95% | `esquema.sql` completo con constraints e índices parciales; `semilla.sql` con 3 clientes plantilla y fechas relativas a hoy; CLI (`subir`, `reiniciar`, `estado`) y test de integración. | Sin cambios estructurales necesarios: el esquema actual ya soporta todo el alcance del MVP. |
| **Infraestructura HTTP (`app`, `portal_api`)** | ~40% | Configuración por entorno, logs `tracing`, auto-migración/semilla, `GET /api/salud`, `GET /api/openapi.json`, `ErrorApi` uniforme y servicio de estáticos SPA. | Extractor `SesionDemo`, cookie `HttpOnly` con `COOKIE_SEGURA`, limpieza de sesiones expiradas y endpoints `/api/portal/*`. |
| **Dominio (`dominio/*`)** | ~5% | Esqueleto de 5 crates (`clientes`, `cuentas`, `pagos`, `pedidos`, `suscripciones`) con módulos vacíos. | Entidades SeaORM/queries, `selectors`, `services`, DTOs y errores reales en los 5 crates. |
| **Despliegue y QA** | ~20% | `docker-compose.dev.yml` (Postgres local) y test de integración de `migracion`. | Tests HTTP básicos del flujo demo, `Dockerfile` multi-stage, `deploy/` con Caddy y `README.md` final de portafolio. |

### Hallazgos técnicos detectados en la revisión

1. **Props estáticas en `Leptos-Front/src/componentes/ui.rs`:** `Insignia`, `Metrica` y `Encabezado` aceptan `&'static str`. Al consumir JSON del backend (`String`) habrá que migrar esas props a `#[prop(into)] String` (o señales reactivas) para no chocar con lifetimes.
2. **Sin cliente HTTP ni serialización en el front:** `Leptos-Front/Cargo.toml` aún no incluye `serde`, `serde_json` ni un cliente fetch ligero (`gloo-net`), y `Leptos-Front/Trunk.toml` tiene el `[[proxy]]` a `http://127.0.0.1:3300/api/` comentado.
3. **Desalineación menor entre `demo.rs` y `semilla.sql`:** `demo.rs` muestra números/conteos inventados (ej. `VN-2611-4821`, `$612.970`, 23 pedidos, 26 boletas) distintos a `semilla.sql` (`VN-104821`, `$583.471` con descuento, 7 pedidos, 12 boletas). Al conectar la API, la BD pasa a ser la única fuente de verdad y `demo.rs` se elimina.
4. **Botones actualmente sin acción ("dead buttons"):**
   - `BarraSuperior`: `Ayuda` y `Notificaciones`.
   - `Inicio`: `"Centro de ayuda"`; las filas de `ComprasRecientes` no navegan al detalle; `"Ver seguimiento"` y `"Mis pedidos"` apuntan a la misma ruta `/portal/pedidos`.
   - `Facturacion`: `"Descargar boletas 2026"`, `"Medios de pago"`, `"Ver detalle"`, `"Descargar"` y `"Ver todas"`. Además el pie `"Mostrando 5 de 26 boletas"` no refleja el filtro activo.
5. **Falta crate de hashing en `sea_backend/Cargo.toml`:** `esquema.sql` documenta que `sesiones_demo.id` guarda el *hash* del token de la cookie (nunca el token en claro), pero hoy están `rand` y `base64` y falta `sha2` (o `blake3`).
6. **Parámetros operativos faltantes en `app/src/config.rs`:** conviene añadir `COOKIE_SEGURA` (`false` en desarrollo HTTP local, `true` detrás de Caddy HTTPS) y parámetros opcionales con default sano para TTL de sesión (ej. 24 h) y tope de sesiones activas (ej. 200) para evitar abuso en un sitio público.
7. **Potencial desaprovechado de la semilla:** `semilla.sql` ya modela **3 perfiles distintos** (Martina Fuentes · Premium, Tomás Herrera · Ultra, Javiera Soto · Gratis), pero la pantalla `/` solo presenta a Martina. Exponer un selector simple de perfil (con Martina preseleccionada para mantener la entrada en 1 clic) demuestra de inmediato la arquitectura de clonado aislado por sesión.

---

## 2. Alcance del MVP (Pensado para portafolio + backend pequeño)

La regla guía es **cubrir el 100% de lo que promete la interfaz actual** usando exactamente las tablas que ya existen en `esquema.sql`, evitando agregar subsistemas complejos.

### Dentro del alcance (In-Scope)
- **Sesión demo aislada por visitante:** entrar eligiendo una de las 3 plantillas (1 clic por defecto en Martina), clonado completo en BD, cookie `HttpOnly` + `SameSite=Lax`, cierre de sesión con borrado en cascada y limpieza automática de sesiones vencidas.
- **Inicio (`/portal`):** datos reales del cliente activo, pedido en curso con timeline (o estado alternativo limpio si el cliente no tiene pedido en camino, como Javiera), 3 métricas calculadas en backend, últimas compras clicables, resumen del plan y banner de upgrade solo si no está en `Ultra`.
- **Pedidos (`/portal/pedidos` y detalle):** historial con filtros por estado, detalle del pedido (ítems, subtotal/descuento/despacho/total, dirección histórica, línea de tiempo y vínculo a su boleta).
- **Suscripción (`/portal/suscripcion`):** plan actual, comparativa de los 3 planes (`Gratis`, `Premium`, `Ultra`), cambio de plan, cancelación y reactivación con actualización coherente de la boleta pendiente.
- **Facturación (`/portal/facturacion`):** métricas reales, listado de boletas con filtros (`Todas`, `Pendientes`, `Pagadas`), modal de detalle, **descarga de PDF de demostración**, **exportación CSV** (para `"Descargar boletas 2026"`), simulación de **reintento de cobro** sobre boletas rechazadas, y gestión de **medios de pago ficticios** (listar, agregar solo marca+4 dígitos+vencimiento, marcar principal, eliminar).
- **Mi cuenta (`/portal/cuenta`):** editar datos personales, administrar libreta de direcciones (crear, marcar principal, eliminar) y guardar preferencias de avisos.
- **Detalles de cierre del shell:** modal de **Ayuda / Acerca de la demo** (incluye botón `"Reiniciar mi sesión"` y enlace a `/api/openapi.json`) y popover de **Notificaciones** derivado en cliente/resumen de los datos existentes (sin crear tablas nuevas).
- **Contrato OpenAPI actualizado** en `/api/openapi.json` y **despliegue contenedorizado** simple.

### Fuera del alcance (Out-of-Scope para el MVP)
- Autenticación real (contraseñas, registro, recuperación de clave, OAuth/JWT).
- Carrito de compras, catálogo de tienda o creación de nuevos pedidos (Venator es un *portal de autogestión postventa*).
- Pasarela de pagos real, envío real de correos o sistema de tickets/chat de soporte.
- Generación de ZIP pesado o renderizado de PDF con navegador headless (Chromium/wkhtmltopdf).
- SSR/Hydration en Leptos (se mantiene CSR servido por el mismo binario `sea_backend`).
- Modo oscuro, multi-idioma o roles de administrador.

---

## 3. Contrato mínimo de API (`/api/portal/*`)

El backend se mantiene compacto (~18 endpoints claros). El `cliente_id` **nunca** viene por URL ni body: siempre se extrae desde `SesionDemo`.

| Grupo | Método y ruta | Propósito |
|---|---|---|
| **Demo / Sesión** | `GET /api/portal/demo/plantillas` | Lista los 3 perfiles plantilla disponibles para entrar. |
| | `POST /api/portal/demo/entrar` | Clona la plantilla elegida, crea sesión y setea cookie `HttpOnly`. |
| | `POST /api/portal/demo/salir` | Elimina la sesión y borra la copia del cliente (`ON DELETE CASCADE`). |
| | `POST /api/portal/demo/reiniciar` | Re-clona la plantilla original para la sesión actual (útil para pruebas). |
| | `GET /api/portal/demo/yo` | Verifica sesión y devuelve datos básicos para el marco (nombre, iniciales, plan). |
| **Inicio** | `GET /api/portal/resumen` | Payload agregado del dashboard (pedido activo, métricas del año, últimas 3 compras, plan actual y plan sugerido). |
| **Pedidos** | `GET /api/portal/pedidos` | Historial del cliente (soporta `?estado=`). |
| | `GET /api/portal/pedidos/{numero}` | Detalle completo: ítems, montos, dirección snapshot, eventos de seguimiento y boleta asociada. |
| **Suscripción** | `GET /api/portal/suscripcion` | Plan actual del cliente + catálogo completo de los 3 planes y sus beneficios. |
| | `POST /api/portal/suscripcion/cambiar` | Cambia de plan (`gratis` / `premium` / `ultra`) y ajusta la boleta pendiente. |
| | `POST /api/portal/suscripcion/cancelar` | Marca la suscripción como `cancelada` (mantiene beneficios hasta `renueva_el`). |
| | `POST /api/portal/suscripcion/reactivar` | Vuelve una suscripción `cancelada` a `activa`. |
| **Facturación** | `GET /api/portal/facturacion/boletas` | Resumen de montos + listado de boletas (soporta `?filtro=todas\|pendientes\|pagadas`). |
| | `GET /api/portal/facturacion/boletas/{id}/pdf` | Genera en memoria un PDF liviano de comprobante (con marca de agua de demo). |
| | `GET /api/portal/facturacion/boletas/exportar.csv` | Exporta las boletas del año en CSV. |
| | `POST /api/portal/facturacion/boletas/{id}/reintentar` | Simula reintento de cobro para una boleta en estado `rechazada` → `pagada`. |
| | `GET / POST / DELETE /api/portal/facturacion/metodos` (+ `PATCH /{id}/principal`) | Gestión de tarjetas ficticias enmascaradas (máx. 5 por sesión). |
| **Mi cuenta** | `GET /api/portal/cuenta` | Ficha personal, preferencias de avisos y libreta de direcciones. |
| | `PATCH /api/portal/cuenta/perfil` | Actualiza nombre, nombre corto, correo y teléfono. |
| | `PATCH /api/portal/cuenta/preferencias` | Actualiza `aviso_pedidos`, `aviso_facturacion` y `aviso_ofertas`. |
| | `POST / DELETE /api/portal/cuenta/direcciones` (+ `PATCH /{id}/principal`) | Gestión de direcciones de despacho (mín. 1, máx. 5 por sesión). |

---

## 4. Roadmap de mejoras hasta el MVP

Las fases continúan la numeración ya usada en el repositorio (después de **F0, F1 y F2** completadas). Cada fase entrega un incremento funcionando de extremo a extremo.

---

### Fase 3 — Sesiones demo, API de lectura y conexión inicial del Frontend
**Objetivo:** Reemplazar `demo.rs` en las pantallas que ya existen (`Login`, `MarcoPortal`, `Inicio`, `Facturacion`) por datos reales servidos desde PostgreSQL con sesión por cookie.

#### Backend (`sea_backend`)
- [x] Agregar `sha2` en `sea_backend/Cargo.toml` para hashear el token de cookie (`sesiones_demo.id`).
- [x] Ampliar `crates/app/src/config.rs` (y documentar en `sea_backend/.env.example`) con `COOKIE_SEGURA` (default `false`), `SESION_TTL_HORAS` (default `24`) y `MAX_SESIONES_DEMO` (default `200`), pasándolos a `portal_api::EstadoApp`.
- [x] Implementar limpieza periódica en segundo plano en `crates/app/src/main.rs` (ej. cada 15 min borra clientes cuya sesión en `sesiones_demo` haya expirado; `ON DELETE CASCADE` limpia todo lo asociado).
- [x] Implementar dominio `cuentas`:
  - `listar_plantillas`: devuelve las plantillas (`plantilla_id IS NULL`) con su plan actual.
  - `crear_sesion(plantilla_id)`: en una sola transacción purga sesiones vencidas antes de validar `MAX_SESIONES_DEMO` (para no devolver `503` por sesiones muertas), clona `clientes`, `direcciones`, `suscripciones`, `metodos_pago`, `pedidos` (antes que `boletas`, guardando el mapa `id_original -> id_clonado`), `pedido_items`, `pedido_eventos` y `boletas` (remapeando `pedido_id`), y crea `sesiones_demo`.
  - `obtener_sesion(token_hash)` y `cerrar_sesion(token_hash)`.
- [x] Implementar extractor `SesionDemo` en `portal_api/src/sesion.rs` (cookie `venator_sesion` con `HttpOnly` + `SameSite=Lax` + `Secure` según `COOKIE_SEGURA`; devuelve `ErrorApi::SinSesion` → `401` si falta o expiró; en `salir`, limpia la cookie con `Max-Age=0`).
- [x] Implementar `selectors.rs` y `tipos.rs` (lecturas) en los 4 dominios restantes: `clientes`, `suscripciones`, `pedidos` y `pagos`.
- [x] Exponer rutas de lectura en `portal_api/src/rutas/` (`demo`, `resumen`, `pedidos`, `suscripcion`, `facturacion`, `cuenta`) y registrar sus `#[utoipa::path]` en `openapi.rs`.

#### Frontend (`Leptos-Front`)
- [x] Descomentar `[[proxy]]` en `Trunk.toml` apuntando a `http://127.0.0.1:3300/api/`.
- [x] Agregar `serde`, `serde_json` y `gloo-net` a `Leptos-Front/Cargo.toml`.
- [x] Crear módulo `src/api/` (wrapper `fetch` con `credentials: include`, manejo centralizado de `401 sin_sesion` y structs DTO en español).
- [x] Crear módulo `src/formato.rs`: formateo CLP (`$583.471`), fechas en español (`12 dic 2026`), tiempo relativo (`"Se cobra en 9 días"`), iniciales y mapeo de estados a `Tono`.
- [x] Actualizar `componentes/ui.rs`: cambiar `Insignia`, `Metrica` y `Encabezado` para recibir `String` dinámico (`#[prop(into)]`); añadir componentes `Cargando`, `ErrorBloque` (con botón Reintentar) y `EstadoVacio`.
- [x] Implementar contexto de sesión en `app.rs` / `MarcoPortal`: verificar sesión vía `Resource` contra `GET /api/portal/demo/yo` (evitar `ProtectedParentRoute` síncrono que redirige antes de recibir respuesta en CSR), mostrar `<Cargando/>` mientras resuelve, redirigir a `/` si devuelve `401`, mostrar nombre/iniciales/plan reales y conectar el botón `Salir` a `POST /api/portal/demo/salir`.
- [x] Conectar `Login` (`/`): permitir entrar en 1 clic como Martina (por defecto) o elegir Tomás (Ultra) / Javiera (Gratis).
- [x] Conectar `Inicio` (`/portal`) y `Facturacion` (`/portal/facturacion` — listado y filtros reales, con contador dinámico según filtro). Manejar el caso sin pedido en camino (perfil Javiera) y sin plan superior (perfil Tomás) ocultando o adaptando el banner.

**Criterio de hecho (F3):** Se levanta Postgres + `sea_backend` + `trunk serve`, se entra como cualquiera de los 3 perfiles, se navega `Inicio` y `Facturacion` con datos reales de Postgres, y al cerrar sesión se elimina la copia en BD.

---

### Fase 4 — Completar las 3 secciones pendientes del Frontend (vistas de lectura y detalle)
**Objetivo:** Eliminar todos los `<Proximamente/>` de `paginas/secciones.rs` manteniendo la coherencia visual (embudo, bandas, tarjetas elevadas y celdas combinadas).

#### Frontend (`Leptos-Front`)
- [x] Extraer el stepper vertical de seguimiento de `paginas/inicio.rs` a un componente reutilizable (`componentes/seguimiento.rs`) que soporte los estados `confirmado`, `preparado`, `en_camino`, `entregado`, `devuelto` y `cancelado`.
- [x] Crear `paginas/pedidos.rs`:
  - Vista de listado `/portal/pedidos` con filtros por estado (`Todos`, `En curso`, `Entregados`, `Otros`) y lista de celdas combinadas.
  - Vista de detalle `/portal/pedidos/:numero` (o panel/modal dedicado): tabla/lista de productos con cantidades y subtotales, desglose (`Subtotal`, `Descuento`, `Despacho`, `Total`), dirección de entrega registrada al momento de compra, seguimiento paso a paso y acceso directo a la boleta asociada (si tiene).
  - En `Inicio`: hacer clicables las filas de `ComprasRecientes` y apuntar `"Ver seguimiento"` al detalle del pedido activo.
- [x] Crear `paginas/suscripcion.rs`:
  - Banda con el plan actual, precio mensual, estado (`Activa` / `Cancelada`) y fecha de renovación/término.
  - Grilla comparativa de los 3 planes (`Gratis`, `Premium`, `Ultra`) con sus beneficios desde la BD, resaltando el plan vigente y mostrando la diferencia de precio respecto al actual.
- [x] Crear `paginas/cuenta.rs`:
  - Estructura en 3 tarjetas limpias: **Datos personales**, **Direcciones de despacho** (badge `"Principal"` en la activa) y **Preferencias de avisos**.
- [x] Eliminar `paginas/secciones.rs` y actualizar `app.rs` (sumando `<Route path=path!("pedidos/:numero") .../>`) y `navegacion.rs`.

**Criterio de hecho (F4):** Las 5 secciones del menú lateral muestran datos reales para los 3 perfiles demo (incluyendo casos borde: Javiera sin plan pago ni pedido activo, Tomás en Ultra sin banner de upgrade, Martina con pedido en camino y pedido cancelado sin boleta).

---

### Fase 5 — Autogestión interactiva (operaciones de escritura)
**Objetivo:** Que el visitante pueda modificar cosas reales y ver persistencia entre recargas, siempre aislado dentro de su copia de sesión.

#### Backend (`sea_backend`)
- [x] `dominio/suscripciones/services.rs`:
  - `cambiar_plan`: valida que sea distinto al actual; si pasa a `gratis`, borra la boleta `pendiente` de suscripción y deja `renueva_el = NULL`; si pasa a `premium`/`ultra`, actualiza `renueva_el` (+30 días si venía de `gratis`) y crea o actualiza la boleta `pendiente` con el nuevo monto y concepto en una transacción (sin exigir tarjeta registrada si venía de `gratis`, priorizando fluidez de la demo).
  - `cancelar` y `reactivar`: valida transiciones (`gratis` no se cancela; solo `activa` → `cancelada` y `cancelada` → `activa`).
- [x] `dominio/clientes/services.rs`:
  - `actualizar_perfil`: trim + validaciones de largo y formato básico de correo (espejando los `CHECK` de `esquema.sql`).
  - `actualizar_preferencias`: actualiza los 3 booleans de avisos.
  - `crear_direccion`, `marcar_principal`, `eliminar_direccion`: transacción para mantener el índice único parcial `direcciones_una_principal`, tope de 5 direcciones, e impedir borrar si es la única dirección.
- [x] `dominio/pagos/services.rs`:
  - `agregar_metodo` (solo `marca`, `ultimos4` de 4 dígitos y vencimiento futuro; tope de 5), `marcar_principal` y `eliminar_metodo` (impedir borrar si es el único método y el cliente tiene plan pago activo).
  - `reintentar_boleta`: si la boleta está `rechazada`, cambia a `pagada` (simulando cobro exitoso) y, si `folio IS NULL`, le asigna `MAX(folio) + 1` del cliente para que quede emitida y descargable en PDF.
- [x] Conectar todas las rutas de escritura en `portal_api`, mapear errores de dominio a `ErrorApi::Validacion` (`422`) o `ErrorApi::NoEncontrado` (`404`) y actualizar `openapi.rs`.

#### Frontend (`Leptos-Front`)
- [x] Agregar componentes reutilizables en `componentes/ui.rs`: **Modal de diálogo** accesible (`Escape`, foco, velo) y **Toast** flotante para confirmar acciones o mostrar errores de API.
- [x] `Suscripcion`: conectar botones `"Cambiar a …"`, `"Cancelar suscripción"` y `"Reactivar"` con modal de confirmación; al confirmar, refrescar también el estado del plan en `BarraLateral` y `Inicio`.
- [x] `Cuenta`:
  - Formulario editable para datos personales con feedback de guardado.
  - Botón `"Agregar dirección"` (modal o formulario inline), `"Hacer principal"` y `"Eliminar"` con confirmación.
  - Switches interactivos para preferencias de avisos (guardado directo o botón guardar).
- [x] `Facturacion`:
  - Modal/drawer de **Medios de pago** accesible desde el botón de la banda superior (listar, agregar tarjeta ficticia de prueba, cambiar principal, eliminar).
  - En filas de boletas `rechazadas`, mostrar acción `"Reintentar pago"` que actualiza el estado en vivo.

**Criterio de hecho (F5):** Un usuario puede cambiar de plan, editar su nombre/direcciones, agregar una tarjeta ficticia y reintentar el cobro rechazado; al recargar el navegador los cambios persisten, y al abrir una ventana incógnito las plantillas siguen intactas.

---

### Fase 6 — Descargas reales y cierre de todos los botones pendientes
**Objetivo:** Eliminar por completo los botones sin funcionalidad y entregar una experiencia redonda y memorable para quien evalúe el portafolio.

#### Backend (`sea_backend`)
- [x] Implementar `GET /api/portal/facturacion/boletas/{id}/pdf`:
  - Generar un PDF corto y minimalista en memoria (sin dependencias externas del SO, solo para demostrar el flujo de descarga) con: cabecera Venator, folio, fecha de emisión, datos del cliente, concepto, total CLP y pie `"DOCUMENTO DE DEMOSTRACIÓN — SIN VALIDEZ TRIBUTARIA"`. *(Nota técnica: codificar tildes/`ñ` en `WinAnsiEncoding` si se usa `Helvetica` estándar).*
  - Cabeceras `Content-Type: application/pdf` y `Content-Disposition: attachment; filename="boleta-{folio}.pdf"`.
  - Devolver `422` si la boleta aún está `pendiente` (sin folio emitido).
- [x] Implementar `GET /api/portal/facturacion/boletas/exportar.csv`:
  - Genera CSV con `folio,fecha,tipo,concepto,monto_clp,estado` (escapando comillas) y `Content-Disposition: attachment`.
- [x] Implementar `POST /api/portal/demo/reiniciar`: re-clona la plantilla original para la sesión actual (misma cookie, datos limpios).

#### Frontend (`Leptos-Front`)
- [x] `Facturacion`:
  - Botón `"Descargar"` en cada boleta emitida → descarga real del PDF (`/api/portal/facturacion/boletas/{id}/pdf`). *(Nota técnica: preferir `fetch` + `Blob` URL en lugar de `<a href>` directo para poder interceptar un eventual `401` si la sesión expiró en lugar de descargar un JSON).*
  - Botón `"Ver detalle"` → modal con desglose completo de la boleta (y enlace al pedido si `tipo == "pedido"`).
  - Botón `"Descargar boletas 2026"` → renombra a `"Exportar CSV"` (o descarga el CSV del año) conectado al endpoint.
  - Botón `"Ver todas"` → mostrar/ocultar paginación simple en cliente (ej. mostrar 5 primero y expandir al resto, ocultando el botón si no hay más).
- [x] `BarraSuperior` e `Inicio`:
  - Botón **Ayuda** / `"Centro de ayuda"` → abre modal informativo de la demo con: qué acciones se pueden probar, botón `"Reiniciar datos de mi demo"` (`POST /api/portal/demo/reiniciar`) y enlace directo a `/api/openapi.json`.
  - Botón **Notificaciones** (campana) → abre popover con avisos derivados dinámicamente de los datos ya cargados (pedido en camino, próximo cobro de suscripción, cobro rechazado si existe) con punto indicador solo cuando hay avisos relevantes.
- [x] Limpieza: verificar que no quede ningún botón sin `on:click` ni enlace muerto en toda la app (`src/demo.rs` ya fue eliminado al cerrar la Fase 3).

**Criterio de hecho (F6):** Cada botón y enlace visible en la aplicación realiza una acción real y coherente; la descarga de boleta entrega un PDF válido y legible.

---

### Fase 7 — Verificación, empaquetado y presentación de portafolio
**Objetivo:** Dejar el proyecto listo para publicarse en GitHub y desplegarse en una VPS pequeña (o probarse localmente con un solo comando).

- [x] **Pruebas de integración HTTP (`portal_api`):**
  - Suite ligera con `tower::ServiceExt::oneshot` contra BD desechable (mismo patrón de `migracion/tests/semilla.rs`):
    1. Petición a `/api/portal/resumen` sin cookie → `401 sin_sesion`.
    2. `entrar` → leer resumen/pedidos/boletas → editar perfil + cambiar plan + crear dirección → confirmar persistencia → confirmar que el cliente plantilla (`plantilla_id IS NULL`) no cambió.
    3. `salir` → confirmar que la copia y sus filas dependientes fueron borradas y la cookie ya no sirve.
    4. Descargar PDF de boleta emitida (`200`, empieza con `%PDF-`) vs boleta pendiente (`422`).
- [x] **Calidad de código y tamaño de bundle:**
  - `cargo clippy --workspace --all-targets` sin warnings relevantes en `sea_backend` y `Leptos-Front`.
  - `trunk build --release` y revisión de que el `.wasm` optimizado y los estáticos funcionan servidos directamente por `sea_backend` en `http://127.0.0.1:3300`.
- [x] **Empaquetado y despliegue (`deploy/`):**
  - `Dockerfile` multi-stage: compila `Leptos-Front` (`trunk build --release`), compila `sea_backend` (`cargo build --release`) y genera una imagen final liviana (`debian:bookworm-slim`) con el binario y `dist/`.
  - `deploy/docker-compose.yml` (PostgreSQL 16 + `venator` con healthcheck a `/api/salud` + `Caddyfile` con HTTPS y cabeceras básicas de seguridad).
  - Opcional: script/cron documentado para ejecutar `migracion reiniciar` de madrugada si se quiere refrescar fechas relativas en la VPS.
- [x] **Documentación final (`README.md` raíz):**
  - Actualizar estado (quitar *"en reconstrucción"*).
  - Espacio listo para agregar capturas de pantalla manuales en navegador (`docs/capturas/`).
  - Explicar brevemente las decisiones de arquitectura que destacan en un portafolio: 100% Rust full-stack, monolito modular `canales → dominio`, sesiones demo aisladas por clonado de plantillas, fechas relativas para que la demo no envejezca, y OpenAPI autogenerado.

---

## 5. Checklist final de "MVP Terminado"

El MVP se considera listo para publicar en portafolio cuando se cumplen todos estos puntos:

- [x] Un visitante puede entrar a la app en **1 clic** sin registrarse y también cambiar entre los 3 perfiles demo (`Gratis`, `Premium`, `Ultra`).
- [x] Las 5 secciones del portal (`Inicio`, `Pedidos`, `Suscripción`, `Facturación`, `Mi cuenta`) están completas y conectadas a PostgreSQL.
- [x] Todas las acciones de autogestión persisten en BD dentro de la sesión y nunca contaminan las plantillas ni a otros visitantes.
- [x] Se puede descargar una boleta en PDF real (con aviso de demo) y exportar el resumen en CSV.
- [x] No existen botones sin acción, textos `"En construcción"` ni datos hardcodeados en el frontend.
- [x] `GET /api/salud` y `GET /api/openapi.json` reflejan el servicio completo.
- [x] `cargo test --workspace` pasa en verde y la app completa está lista para empaquetarse con Docker Compose sirviendo front + API desde un único binario Rust.

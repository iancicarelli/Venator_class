//! Módulo de dominio `pedidos`: historial, detalle y seguimiento de envío de los pedidos del cliente.
//!
//! Frontera pública = `selectors` (lecturas) + `services` (escrituras) + `tipos` + `error`.
//! Las entidades SeaORM serán `pub(crate)` en un módulo `entidades`: ningún otro crate consulta
//! estas tablas directo. El esquema vive en el crate `migracion`.

pub mod error;
pub mod selectors;
pub mod services;
pub mod tipos;

//! Módulo de dominio `clientes`: ficha del cliente demo (datos personales, direcciones y preferencias de avisos).
//!
//! Frontera pública = `selectors` (lecturas) + `services` (escrituras) + `tipos` + `error`.
//! Las entidades SeaORM serán `pub(crate)` en un módulo `entidades`: ningún otro crate consulta
//! estas tablas directo. El esquema vive en el crate `migracion`.

pub mod error;
pub mod selectors;
pub mod services;
pub mod tipos;

//! Módulo de dominio `pagos`: boletas, métodos de pago enmascarados y cobros simulados.
//!
//! Frontera pública = `selectors` (lecturas) + `services` (escrituras) + `tipos` + `error`.
//! Las entidades SeaORM serán `pub(crate)` en un módulo `entidades`: ningún otro crate consulta
//! estas tablas directo. El esquema vive en el crate `migracion`.

pub mod error;
pub mod selectors;
pub mod services;
pub mod tipos;

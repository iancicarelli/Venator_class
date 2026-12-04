//! Módulo de dominio `contratos`: servicios/planes contratados por el cliente.
//!
//! Frontera pública = `selectors` (lecturas) + `services` (escrituras) + `tipos` + `error`.
//! Las entidades SeaORM serán `pub(crate)` en un módulo `entidades`: ningún otro crate consulta
//! estas tablas directo. El modelo de datos se define en el plan de trabajo.

pub mod error;
pub mod selectors;
pub mod services;
pub mod tipos;

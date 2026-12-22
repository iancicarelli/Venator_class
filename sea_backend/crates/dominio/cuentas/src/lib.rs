//! Módulo de dominio `cuentas`: sesiones de la demo. Entrar clona un cliente plantilla y ata la copia
//! a la sesión; al expirar la sesión se borra la copia.
//!
//! Frontera pública = `selectors` (lecturas) + `services` (escrituras) + `tipos` + `error`.
//! Las entidades SeaORM serán `pub(crate)` en un módulo `entidades`: ningún otro crate consulta
//! estas tablas directo. El esquema vive en el crate `migracion`.

pub mod error;
pub mod selectors;
pub mod services;
pub mod tipos;

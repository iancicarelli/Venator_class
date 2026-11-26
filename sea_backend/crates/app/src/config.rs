//! Configuración leída del entorno (`.env` en desarrollo, variables del contenedor en producción).
//!
//! Qué debe ir: `Config::desde_entorno()` que lea cada variable de `.env.example` y, si falta
//! una, falle diciendo CUÁL (nunca imprimir su valor).

# sea_backend — backend Rust + SeaORM de Venator

Monolito modular (`canales → dominio → integraciones`) del portal de clientes.
Hoy es un esqueleto: cada `.rs` explica con comentarios qué debe ir dentro.

> El esqueleto se heredó de un proyecto anterior y todavía tiene supuestos de ese origen
> (MySQL, integraciones externas, esquema de otra empresa). Se van a reemplazar según el plan de
> trabajo; no tomar los comentarios de los `.rs` como especificación vigente.

```bash
cp .env.example .env && chmod 600 .env
cargo check
```

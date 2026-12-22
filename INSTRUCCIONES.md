# Cómo ejecutar Venator

Guía para levantar el proyecto en tu computador. La primera vez tarda varios minutos, porque se
descargan y compilan las dependencias.

## 1. Instalar lo necesario

| Programa | Para qué | Dónde |
|---|---|---|
| Git | Descargar el proyecto | <https://git-scm.com> |
| Docker | Levantar la base de datos | <https://docs.docker.com/get-docker/> |
| Rust (rustup) | Compilar el proyecto | <https://rustup.rs> |
| Trunk | Preparar la parte visual | `cargo install trunk --locked` |

La versión exacta de Rust se instala sola al compilar. No hace falta Node.

## 2. Descargar el proyecto

```bash
git clone https://github.com/iancicarelli/Venator_class.git
cd Venator_class
```

## 3. Levantarlo

Los comandos son para Linux, macOS o WSL, y parten desde la carpeta `Venator_class`.

```bash
# Preparar la parte visual
cd Leptos-Front
trunk build --release

# Levantar la base de datos
cd ../sea_backend
docker compose -f docker-compose.dev.yml up -d

# Crear la configuración local (solo la primera vez)
cp .env.example .env

# Iniciar el servidor: crea las tablas y carga los datos de ejemplo
cargo run
```

Cuando aparezca `Venator escuchando`, abre **<http://127.0.0.1:3300>** y elige un perfil.

## 4. Detenerlo

Presiona `Ctrl + C` en la terminal del servidor y apaga la base de datos:

```bash
docker compose -f docker-compose.dev.yml down
```

## Otras acciones

Desde `sea_backend`, con la base de datos encendida:

```bash
# Volver a los datos de ejemplo originales (borra los cambios)
cargo run -p migracion -- reiniciar

# Ejecutar las pruebas automáticas
cargo test --workspace
```

Para modificar la parte visual y ver los cambios al instante, deja el servidor corriendo y, en otra
terminal, ejecuta `trunk serve` dentro de `Leptos-Front`. Se abre en <http://127.0.0.1:3200>.

## Si algo falla

| Problema | Solución |
|---|---|
| "no se pudo conectar a la BD" | Revisa que Docker esté abierto y espera unos segundos a que la base termine de iniciar. |
| La página aparece en blanco o no carga | Falta el paso `trunk build --release` en `Leptos-Front`. |
| "Address already in use" | Otro programa usa el puerto 3300. Ciérralo o cambia `DIRECCION` en `sea_backend/.env`. |
| "falta la variable de entorno…" | Falta copiar `.env.example` a `.env` dentro de `sea_backend`. |

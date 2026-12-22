# Despliegue de Venator (Docker Compose + Caddy)

> **No usar todavía en la VPS compartida.** Este compose publica los puertos 80/443 con su propio
> Caddy, no se conecta a la red `proxy` y no limita CPU ni RAM. Se va a rehacer.

## Puesta en marcha

```bash
cd deploy
cp .env.example .env && chmod 600 .env
# Edita DOMINIO, POSTGRES_PASSWORD y COOKIE_SEGURA=true (si usas HTTPS)
docker compose up -d --build
```

Verificación rápida:

```bash
docker compose ps
docker compose exec venator curl -fsS http://127.0.0.1:3300/api/salud
```

## Mantenimiento opcional (reset nocturno de la BD)

Al clonar cada sesión demo, `sea_backend` desplaza automáticamente las fechas respecto al día actual y purga las sesiones expiradas cada 15 minutos, por lo que la demo no envejece ni se acumula basura.

Si además quieres reiniciar por completo la base de datos y refrescar las plantillas de madrugada, puedes agregar una línea al `crontab` del host:

```cron
0 4 * * * docker compose -f /ruta/a/Venator_Class/deploy/docker-compose.yml exec -T venator migracion reiniciar >/dev/null 2>&1
```

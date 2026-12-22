//! Reinicio diario de la BD a la semilla. Borra todo lo que hayan escrito los visitantes y cierra
//! las sesiones abiertas en ese momento.

use std::time::Duration;

use chrono::{DateTime, Days, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::America::Santiago;
use sea_orm::DatabaseConnection;

/// Se duerme por tramos y se vuelve a mirar el reloj: así un ajuste de hora o una suspensión del
/// equipo no corren el reinicio.
const TRAMO_MAXIMO: Duration = Duration::from_secs(10 * 60);

/// Próxima vez que en Chile sean las `hora`, estrictamente después de `ahora`.
fn proximo(ahora: DateTime<Utc>, hora: NaiveTime) -> DateTime<Utc> {
    let hoy = ahora.with_timezone(&Santiago).date_naive();
    (0..=2)
        .filter_map(|dias| {
            let local = hoy.checked_add_days(Days::new(dias))?.and_time(hora);
            Santiago
                .from_local_datetime(&local)
                .earliest()
                // El día en que se adelanta el reloj esa hora puede no existir: se usa la siguiente.
                .or_else(|| {
                    Santiago
                        .from_local_datetime(&(local + TimeDelta::hours(1)))
                        .earliest()
                })
                .map(|fecha| fecha.with_timezone(&Utc))
        })
        .find(|fecha| *fecha > ahora)
        .unwrap_or(ahora + TimeDelta::days(1))
}

/// Tarea de fondo. Un fallo queda en el log y se vuelve a intentar al día siguiente.
pub fn iniciar(bd: DatabaseConnection, hora: NaiveTime) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let objetivo = proximo(Utc::now(), hora);
            tracing::info!(
                cuando = %objetivo.with_timezone(&Santiago),
                "próximo reinicio diario de la BD"
            );
            while let Ok(falta) = (objetivo - Utc::now()).to_std()
                && !falta.is_zero()
            {
                tokio::time::sleep(falta.min(TRAMO_MAXIMO)).await;
            }
            match migracion::reiniciar(&bd).await {
                Ok(()) => tracing::info!("reinicio diario: BD de vuelta a la semilla"),
                Err(error) => tracing::error!(%error, "falló el reinicio diario de la BD"),
            }
        }
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn caso(ahora: &str, hora: &str) -> String {
        proximo(ahora.parse().unwrap(), hora.parse().unwrap()).to_rfc3339()
    }

    #[test]
    fn hoy_si_falta_y_manana_si_ya_paso() {
        // Verano (UTC-3): las 04:00 son las 07:00 UTC.
        assert_eq!(
            caso("2026-12-22T06:59:59Z", "04:00"),
            "2026-12-22T07:00:00+00:00"
        );
        assert_eq!(
            caso("2026-12-22T07:00:00Z", "04:00"),
            "2026-12-23T07:00:00+00:00"
        );
        // 22:00 del 22 en Chile, aunque en UTC ya es 23.
        assert_eq!(
            caso("2026-12-23T01:00:00Z", "04:00"),
            "2026-12-23T07:00:00+00:00"
        );
    }

    #[test]
    fn sigue_el_cambio_de_horario() {
        // Invierno (UTC-4): las 04:00 son las 08:00 UTC.
        assert_eq!(
            caso("2026-07-01T00:00:00Z", "04:00"),
            "2026-07-01T08:00:00+00:00"
        );
        // El 6 de septiembre de 2026 el reloj salta de 00:00 a 01:00: las 00:30 no existen.
        assert_eq!(
            caso("2026-09-05T12:00:00Z", "00:30"),
            "2026-09-06T04:30:00+00:00"
        );
    }
}

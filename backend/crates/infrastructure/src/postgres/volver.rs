//! Los recordatorios para volver: rol `parce_publico`, siempre por funciones de la base.

use application::{
    DestinoDeVolver, ErrorRepositorio, EstadoVolver, Preferencia, RepositorioVolver,
};
use async_trait::async_trait;
use domain::{Fecha, Historial};
use uuid::Uuid;

use super::publico::{RepositorioPublico, fecha};
use super::{fallo, fijar};

#[async_trait]
impl RepositorioVolver for RepositorioPublico {
    async fn ofrece(&self, barberia: Uuid) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query_scalar!(r#"SELECT volver_ofrecido() AS "ofrece!""#)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)
    }

    async fn ficha(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Uuid>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query_scalar!("SELECT ficha_de_cita($1)", cita)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)
    }

    async fn preferencia(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<Preferencia>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let fila = sqlx::query!(
            r#"SELECT ofrece AS "ofrece!", activo AS "activo!", semanas
               FROM volver_de_cita($1)"#,
            cita
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.map(|f| Preferencia {
            ofrece: f.ofrece,
            activo: f.activo,
            semanas: f.semanas.and_then(|s| u8::try_from(s).ok()),
        }))
    }

    async fn guardar_permiso(
        &self,
        barberia: Uuid,
        cita: Uuid,
        si: bool,
        semanas: Option<u8>,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query!(
            r#"SELECT guardar_volver($1, $2, $3)::text AS "hecho""#,
            cita,
            si,
            semanas.map(i16::from)
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn marcar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        sqlx::query!(
            "UPDATE suscripcion_aviso SET volver = true WHERE cita_id = $1 AND token = $2",
            cita,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn estado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Option<EstadoVolver>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let fila = sqlx::query!(
            r#"SELECT activo AS "activo!", barberia AS "barberia!", slug AS "slug!",
                      zona AS "zona!", paga_hasta AS "paga_hasta!",
                      suspendida AS "suspendida!", en_prueba AS "en_prueba!",
                      semanas, visitas AS "visitas!: Vec<i32>", proxima_fin, programado,
                      enviados AS "enviados!: Vec<i32>", ultimo_envio
               FROM volver_de_ficha($1)"#,
            cliente
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(EstadoVolver {
                activo: f.activo,
                barberia: f.barberia,
                slug: f.slug,
                zona_horaria: f.zona,
                paga_hasta: fecha(&f.paga_hasta)?,
                suspendida: f.suspendida,
                en_prueba: f.en_prueba,
                historial: Historial {
                    visitas: f.visitas.into_iter().map(Fecha::desde_dias).collect(),
                    semanas: f.semanas.and_then(|s| u8::try_from(s).ok()),
                    proxima_fin: f.proxima_fin,
                    enviados: f
                        .enviados
                        .into_iter()
                        .filter_map(|n| u8::try_from(n).ok())
                        .collect(),
                    ultimo_envio: f.ultimo_envio,
                },
                programado: f.programado,
            })
        })
        .transpose()
    }

    async fn programado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        cuando: Option<i64>,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query!(
            r#"SELECT programar_volver($1, $2)::text AS "hecho""#,
            cliente,
            cuando
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn destinos(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Vec<DestinoDeVolver>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let filas = sqlx::query!(
            r#"SELECT token AS "token!", cita_id AS "cita!", barbero AS "barbero!",
                      servicios AS "servicios!: Vec<Uuid>"
               FROM destinos_de_volver($1)"#,
            cliente
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| DestinoDeVolver {
                token: f.token,
                cita: f.cita,
                barbero: f.barbero,
                servicios: f.servicios,
            })
            .collect())
    }

    async fn enviado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query!(
            r#"SELECT anotar_envio_volver($1, $2, $3)::text AS "hecho""#,
            cliente,
            ultima.dias(),
            i16::from(numero)
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}

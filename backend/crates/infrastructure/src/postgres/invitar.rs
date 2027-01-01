//! «Por invitar» desde el panel: rol `parce_app`, por funciones que exigen dueño.

use application::{DatosDeInvitar, ErrorRepositorio, Invitable, Miembro, RepositorioInvitar};
use async_trait::async_trait;
use domain::{Fecha, Historial};
use uuid::Uuid;

use super::catalogo::abrir;
use super::publico::fecha;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioInvitar for RepositorioPostgres {
    async fn datos(&self, m: &Miembro) -> Result<DatosDeInvitar, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let activo = sqlx::query_scalar!(
            "SELECT volver_activo FROM barberia WHERE id = $1",
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let mes = sqlx::query!(
            r#"SELECT avisos AS "avisos!", reservaron AS "reservaron!" FROM volver_del_mes()"#
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let filas = sqlx::query!(
            r#"SELECT cliente_id AS "cliente!", nombre AS "nombre!", celular AS "celular!",
                      paga_hasta AS "paga_hasta!", suspendida AS "suspendida!",
                      en_prueba AS "en_prueba!", semanas, visitas AS "visitas!: Vec<i32>",
                      proxima_fin, ultimo_envio, whatsapp AS "whatsapp!: Vec<i32>", cita_id
               FROM por_invitar()"#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let clientes = filas
            .into_iter()
            .map(|f| {
                Ok(Invitable {
                    cliente: f.cliente,
                    nombre: f.nombre,
                    celular: f.celular,
                    paga_hasta: fecha(&f.paga_hasta)?,
                    suspendida: f.suspendida,
                    en_prueba: f.en_prueba,
                    historial: Historial {
                        visitas: f.visitas.into_iter().map(Fecha::desde_dias).collect(),
                        semanas: f.semanas.and_then(|s| u8::try_from(s).ok()),
                        proxima_fin: f.proxima_fin,
                        enviados: Vec::new(),
                        ultimo_envio: f.ultimo_envio,
                    },
                    whatsapp: f
                        .whatsapp
                        .into_iter()
                        .filter_map(|n| u8::try_from(n).ok())
                        .collect(),
                    cita: f.cita_id,
                })
            })
            .collect::<Result<_, ErrorRepositorio>>()?;
        Ok(DatosDeInvitar {
            activo,
            avisos_mes: mes.avisos,
            reservaron_mes: mes.reservaron,
            clientes,
        })
    }

    async fn encender(&self, m: &Miembro, si: bool) -> Result<(), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query!(
            "UPDATE barberia SET volver_activo = $2 WHERE id = $1",
            m.barberia_id,
            si
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn anotar_whatsapp(
        &self,
        m: &Miembro,
        cliente: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query!(
            r#"SELECT anotar_whatsapp_volver($1, $2, $3)::text AS "hecho""#,
            cliente,
            ultima.dias(),
            i16::from(numero)
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn apagar(&self, m: &Miembro, cliente: Uuid) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let hecho = sqlx::query_scalar!(r#"SELECT apagar_volver($1) AS "hecho!""#, cliente)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(hecho)
    }
}

use application::{Anuncio, Avance, ErrorRepositorio, FidelidadPublica};
use async_trait::async_trait;
use domain::Cortesia;
use uuid::Uuid;

use super::publico::RepositorioPublico;
use super::{fallo, fijar};

fn byte(valor: i16) -> Result<u8, ErrorRepositorio> {
    u8::try_from(valor).map_err(|_| ErrorRepositorio("dato ilegible: número".into()))
}

#[async_trait]
impl FidelidadPublica for RepositorioPublico {
    async fn anuncio(&self, barberia: Uuid) -> Result<Option<Anuncio>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let fila = sqlx::query!(
            "SELECT cortes, descuento FROM programa_fidelidad WHERE barberia_id = $1 AND activo",
            barberia
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(Anuncio {
                cortes: byte(f.cortes)?,
                descuento: byte(f.descuento)?,
            })
        })
        .transpose()
    }

    async fn cortesia(&self, barberia: Uuid) -> Result<Option<Cortesia>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let fila = sqlx::query!(
            "SELECT cumple_descuento, cumple_texto FROM programa_fidelidad
             WHERE barberia_id = $1 AND cumple_activo",
            barberia
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        match fila {
            Some(f) => super::fidelidad::cortesia(f.cumple_descuento, f.cumple_texto),
            None => Ok(None),
        }
    }

    async fn avance(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Avance>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        let fila = sqlx::query!(
            r#"SELECT activo AS "activo!", sellos AS "sellos!", cortes AS "cortes!",
                      premio AS "premio?"
               FROM fidelidad_publica()"#
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(Avance {
                activo: f.activo,
                sellos: u32::try_from(f.sellos)
                    .map_err(|_| ErrorRepositorio("dato ilegible: sellos".into()))?,
                cortes: byte(f.cortes)?,
                premio: f.premio.map(byte).transpose()?,
            })
        })
        .transpose()
    }
}

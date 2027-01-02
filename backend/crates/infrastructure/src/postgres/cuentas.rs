//! La cuenta del cliente: rol `parce_publico`, con el uid de la sesión.

use application::{
    Corte, CuentaCliente, ErrorRepositorio, FotoCliente, RepositorioCuentas, TipoFoto,
};
use async_trait::async_trait;
use uuid::Uuid;

use super::publico::RepositorioPublico;
use super::{fallo, fijar};

#[async_trait]
impl RepositorioCuentas for RepositorioPublico {
    async fn cuenta(&self, uid: &str) -> Result<Option<CuentaCliente>, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let fila = sqlx::query!(
            "SELECT id, nombre, celular FROM cuenta_cliente WHERE firebase_uid = $1",
            uid
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.map(|f| CuentaCliente {
            id: f.id,
            nombre: f.nombre,
            celular: f.celular,
        }))
    }

    async fn guardar(
        &self,
        uid: &str,
        nombre: &str,
        celular: Option<&str>,
        version: &str,
    ) -> Result<CuentaCliente, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let f = sqlx::query!(
            "INSERT INTO cuenta_cliente (firebase_uid, nombre, celular, politica_version)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (firebase_uid) DO UPDATE SET nombre = EXCLUDED.nombre,
               celular = EXCLUDED.celular, politica_version = EXCLUDED.politica_version,
               aceptada_en = now()
             RETURNING id, nombre, celular",
            uid,
            nombre,
            celular,
            version
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(CuentaCliente {
            id: f.id,
            nombre: f.nombre,
            celular: f.celular,
        })
    }

    async fn borrar(&self, uid: &str) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!("DELETE FROM cuenta_cliente WHERE firebase_uid = $1", uid)
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn vincular(
        &self,
        uid: &str,
        cuenta: Uuid,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        // La base solo deja vincular la cita fijada aquí.
        fijar(&mut tx, "app.barberia_id", &barberia.to_string()).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        let puestas = sqlx::query!(
            "INSERT INTO cuenta_cita (cita_id, barberia_id, cuenta_id) VALUES ($1, $2, $3)
             ON CONFLICT (cita_id) DO NOTHING",
            cita,
            barberia,
            cuenta
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if puestas.rows_affected() == 0 {
            // Solo se ve lo propio: si está, ya era mía.
            let fila = sqlx::query!(
                r#"SELECT EXISTS (SELECT 1 FROM cuenta_cita WHERE cita_id = $1) AS "mia!""#,
                cita
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
            return Ok(fila.mia);
        }
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }

    async fn vinculos(&self, uid: &str) -> Result<Vec<(Uuid, Uuid)>, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let filas = sqlx::query!("SELECT barberia_id, cita_id FROM cuenta_cita")
            .fetch_all(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| (f.barberia_id, f.cita_id))
            .collect())
    }

    async fn quitar(&self, uid: &str, cita: Uuid) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!("DELETE FROM cuenta_cita WHERE cita_id = $1", cita)
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn favoritas(&self, uid: &str) -> Result<Vec<Uuid>, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let filas = sqlx::query!("SELECT barberia_id FROM cuenta_favorita")
            .fetch_all(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(filas.into_iter().map(|f| f.barberia_id).collect())
    }

    async fn favorita(
        &self,
        uid: &str,
        cuenta: Uuid,
        barberia: Uuid,
        si: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        if si {
            sqlx::query!(
                "INSERT INTO cuenta_favorita (cuenta_id, barberia_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
                cuenta,
                barberia
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        } else {
            sqlx::query!(
                "DELETE FROM cuenta_favorita WHERE cuenta_id = $1 AND barberia_id = $2",
                cuenta,
                barberia
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        }
        tx.commit().await.map_err(fallo)
    }

    async fn corte(&self, uid: &str) -> Result<Corte, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let cuenta = sqlx::query!("SELECT corte_nota, mostrar FROM cuenta_cliente")
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?;
        let fotos =
            sqlx::query!("SELECT id, tipo, archivo FROM cuenta_foto ORDER BY creada_en, id")
                .fetch_all(&mut *tx)
                .await
                .map_err(fallo)?;
        let (nota, mostrar) = cuenta.map_or((String::new(), true), |c| (c.corte_nota, c.mostrar));
        Ok(Corte {
            nota,
            mostrar,
            fotos: fotos
                .into_iter()
                .map(|f| FotoCliente {
                    id: f.id,
                    tipo: tipo_foto(&f.tipo),
                    archivo: f.archivo,
                })
                .collect(),
        })
    }

    async fn cambiar_corte(
        &self,
        uid: &str,
        nota: &str,
        mostrar: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!(
            "UPDATE cuenta_cliente SET corte_nota = $1, mostrar = $2",
            nota,
            mostrar
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn agregar_foto(
        &self,
        uid: &str,
        cuenta: Uuid,
        tipo: TipoFoto,
        archivo: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        // Dos subidas a la vez no pasan del tope.
        sqlx::query!(
            "SELECT id FROM cuenta_cliente WHERE id = $1 FOR UPDATE",
            cuenta
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let puestas = sqlx::query!(
            "INSERT INTO cuenta_foto (cuenta_id, tipo, archivo)
             SELECT $1, $2::text, $3 WHERE $2::text = 'perfil'
               OR (SELECT count(*) FROM cuenta_foto WHERE cuenta_id = $1 AND tipo = 'corte') < 3",
            cuenta,
            texto_foto(tipo),
            archivo
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(puestas.rows_affected() > 0)
    }

    async fn quitar_foto(&self, uid: &str, id: Uuid) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!("DELETE FROM cuenta_foto WHERE id = $1", id)
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn cumple(&self, uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let fila = sqlx::query!("SELECT cumple_dia, cumple_mes FROM cuenta_cliente")
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(fila.and_then(|f| {
            Some((
                u8::try_from(f.cumple_dia?).ok()?,
                u8::try_from(f.cumple_mes?).ok()?,
            ))
        }))
    }

    async fn guardar_cumple(
        &self,
        uid: &str,
        cumple: Option<(u8, u8)>,
        version: &str,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!(
            "UPDATE cuenta_cliente SET cumple_dia = $1, cumple_mes = $2,
               cumple_en = CASE
                 WHEN $1::smallint IS NULL THEN NULL
                 WHEN cumple_dia = $1 AND cumple_mes = $2 THEN cumple_en
                 ELSE now() END,
               politica_version = $3, aceptada_en = now()",
            cumple.map(|(dia, _)| i16::from(dia)),
            cumple.map(|(_, mes)| i16::from(mes)),
            version
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn copiar_cumple(&self, uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        fijar(&mut tx, "app.barberia_id", &barberia.to_string()).await?;
        sqlx::query!(r#"SELECT copiar_cumple_cuenta()::text AS "hecho""#)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}

pub(super) fn tipo_foto(texto: &str) -> TipoFoto {
    if texto == "perfil" {
        TipoFoto::Perfil
    } else {
        TipoFoto::Corte
    }
}

fn texto_foto(tipo: TipoFoto) -> &'static str {
    match tipo {
        TipoFoto::Perfil => "perfil",
        TipoFoto::Corte => "corte",
    }
}

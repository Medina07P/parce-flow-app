use application::{
    Borrado, CitaCliente, CitaConFicha, ClienteFila, ErrorRepositorio, Miembro, Nota, OrdenCliente,
    OrdenNota, RepositorioClientes, ResultadoEdicion, ResultadoNota,
};
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, FilaExportada};
use uuid::Uuid;

use super::admin::Tx;
use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

fn fecha(texto: Option<String>) -> Result<Option<Fecha>, ErrorRepositorio> {
    texto
        .map(|t| Fecha::desde_iso(&t).ok_or_else(|| ilegible("fecha")))
        .transpose()
}

/// `false` si ese envío ya se había aplicado.
async fn anotar_operacion(tx: &mut Tx, m: &Miembro, clave: Uuid) -> Result<bool, ErrorRepositorio> {
    let nueva = sqlx::query!(
        "INSERT INTO operacion (barberia_id, clave) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        m.barberia_id,
        clave
    )
    .execute(&mut **tx)
    .await
    .map_err(fallo)?;
    Ok(nueva.rows_affected() > 0)
}

async fn fichas(
    repo: &RepositorioPostgres,
    m: &Miembro,
    id: Option<Uuid>,
    buscar: &str,
    salto: i64,
    tope: i64,
) -> Result<Vec<ClienteFila>, ErrorRepositorio> {
    // Con letras se busca un nombre; si no, también un pedazo de celular.
    let digitos: String = if buscar.chars().any(char::is_alphabetic) {
        String::new()
    } else {
        buscar.chars().filter(char::is_ascii_digit).collect()
    };
    let mut tx = abrir(repo, m).await?;
    let filas = sqlx::query!(
        r#"SELECT cl.id, cl.nombre, cl.apellido, cl.celular,
                  to_char(max(lower(c.periodo)) FILTER (WHERE c.estado = 'completada')
                          AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS ultima
           FROM cliente cl
           JOIN barberia n ON n.id = cl.barberia_id
           LEFT JOIN cita c ON c.cliente_id = cl.id
           WHERE cl.barberia_id = $1
             AND ($2::uuid IS NULL OR cl.id = $2)
             AND ($3::text = ''
                  OR strpos(translate(lower(cl.nombre || ' ' || cl.apellido), 'áéíóúü', 'aeiouu'),
                            translate(lower($3), 'áéíóúü', 'aeiouu')) > 0
                  OR ($4::text <> '' AND strpos(cl.celular, $4) > 0))
           GROUP BY cl.id, n.zona_horaria
           ORDER BY max(lower(c.periodo)) FILTER (WHERE c.estado = 'completada') DESC NULLS LAST,
                    cl.creado_en DESC, cl.id
           OFFSET $5 LIMIT $6"#,
        m.barberia_id,
        id,
        buscar,
        digitos,
        salto,
        tope
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(fallo)?;
    filas
        .into_iter()
        .map(|f| {
            Ok(ClienteFila {
                id: f.id,
                nombre: f.nombre,
                apellido: f.apellido,
                celular: f.celular,
                ultima_visita: fecha(f.ultima)?,
            })
        })
        .collect()
}

#[async_trait]
impl RepositorioClientes for RepositorioPostgres {
    async fn lista(
        &self,
        m: &Miembro,
        buscar: &str,
        salto: i64,
        tope: i64,
    ) -> Result<Vec<ClienteFila>, ErrorRepositorio> {
        fichas(self, m, None, buscar, salto, tope).await
    }

    async fn total(&self, m: &Miembro) -> Result<i64, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query_scalar!(
            r#"SELECT count(*) AS "total!" FROM cliente WHERE barberia_id = $1"#,
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)
    }

    async fn cliente(
        &self,
        m: &Miembro,
        id: Uuid,
    ) -> Result<Option<ClienteFila>, ErrorRepositorio> {
        Ok(fichas(self, m, Some(id), "", 0, 1).await?.pop())
    }

    async fn historial(&self, m: &Miembro, id: Uuid) -> Result<Vec<CitaCliente>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT c.id, c.barbero_id,
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      (extract(hour FROM lower(c.periodo) AT TIME ZONE n.zona_horaria) * 60
                       + extract(minute FROM lower(c.periodo) AT TIME ZONE n.zona_horaria))::int
                        AS "minuto!",
                      servicios_de_cita(c.id) AS "servicio!", b.nombre AS barbero, c.precio, c.estado,
                      (c.estado IN ('reservada', 'confirmada') AND lower(c.periodo) > now())
                        AS "por_venir!"
               FROM cita c
               JOIN barberia n ON n.id = c.barberia_id
               JOIN barbero b ON b.id = c.barbero_id
               WHERE c.barberia_id = $1 AND c.cliente_id = $2
               ORDER BY lower(c.periodo) DESC, c.id"#,
            m.barberia_id,
            id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                Ok(CitaCliente {
                    id: f.id,
                    barbero_id: f.barbero_id,
                    fecha: Fecha::desde_iso(&f.fecha).ok_or_else(|| ilegible("fecha"))?,
                    minuto: f.minuto.try_into().map_err(|_| ilegible("minuto"))?,
                    servicio: f.servicio,
                    barbero: f.barbero,
                    precio: f.precio,
                    estado: EstadoCita::desde_codigo(&f.estado)
                        .ok_or_else(|| ilegible("estado"))?,
                    por_venir: f.por_venir,
                })
            })
            .collect()
    }

    async fn nota(&self, m: &Miembro, id: Uuid) -> Result<Option<Nota>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            r#"SELECT cl.nota, cl.nota_autor,
                      to_char(cl.nota_en AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS cambiada
               FROM cliente cl
               JOIN barberia n ON n.id = cl.barberia_id
               WHERE cl.barberia_id = $1 AND cl.id = $2"#,
            m.barberia_id,
            id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(Nota {
                texto: f.nota,
                autor: Some(f.nota_autor).filter(|a| !a.is_empty()),
                cambiada: fecha(f.cambiada)?,
            })
        })
        .transpose()
    }

    async fn de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<CitaConFicha>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            r#"SELECT c.cliente_id AS "cliente?", me.usuario_id AS "usuario?"
               FROM cita c
               JOIN barbero b ON b.id = c.barbero_id
               LEFT JOIN membresia me ON me.id = b.membresia_id
               WHERE c.barberia_id = $1 AND c.id = $2"#,
            m.barberia_id,
            cita
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.map(|f| CitaConFicha {
            cliente: f.cliente,
            usuario_del_barbero: f.usuario,
        }))
    }

    async fn guardar_nota(
        &self,
        m: &Miembro,
        id: Uuid,
        orden: &OrdenNota,
    ) -> Result<ResultadoNota, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        if !anotar_operacion(&mut tx, m, orden.clave).await? {
            return Ok(ResultadoNota::Repetido);
        }
        let cambio = sqlx::query!(
            "UPDATE cliente SET nota = $4, nota_en = now(), nota_autor = coalesce(
                 (SELECT b.nombre FROM barbero b JOIN membresia me ON me.id = b.membresia_id
                  WHERE b.barberia_id = $1 AND me.usuario_id = $5 AND me.rol = 'barbero'), '')
             WHERE barberia_id = $1 AND id = $2 AND nota = $3",
            m.barberia_id,
            id,
            orden.vista,
            orden.nueva,
            m.usuario_id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        // Al salir sin confirmar se deshace también la operación anotada.
        if cambio.rows_affected() == 0 {
            let existe = sqlx::query!(
                "SELECT id FROM cliente WHERE barberia_id = $1 AND id = $2",
                m.barberia_id,
                id
            )
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?;
            return Ok(match existe {
                Some(_) => ResultadoNota::Cambio,
                None => ResultadoNota::NoExiste,
            });
        }
        cerrar(tx, m, "nota_cliente", id).await?;
        Ok(ResultadoNota::Hecho)
    }

    async fn exportar(&self, m: &Miembro) -> Result<Vec<FilaExportada>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT cl.nombre, cl.apellido, cl.celular,
                      to_char(max(lower(c.periodo)) FILTER (WHERE c.estado = 'completada')
                              AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS ultima,
                      count(c.id) FILTER (WHERE c.estado = 'completada') AS "visitas!"
               FROM cliente cl
               JOIN barberia n ON n.id = cl.barberia_id
               LEFT JOIN cita c ON c.cliente_id = cl.id
               WHERE cl.barberia_id = $1
               GROUP BY cl.id, n.zona_horaria
               ORDER BY lower(cl.nombre), lower(cl.apellido), cl.id"#,
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "clientes_exportados", m.barberia_id).await?;
        Ok(filas
            .into_iter()
            .map(|f| FilaExportada {
                nombre: f.nombre,
                apellido: f.apellido,
                celular: f.celular,
                ultima_visita: f.ultima,
                visitas: f.visitas,
            })
            .collect())
    }

    async fn editar(
        &self,
        m: &Miembro,
        id: Uuid,
        orden: &OrdenCliente,
    ) -> Result<ResultadoEdicion, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        if !anotar_operacion(&mut tx, m, orden.clave).await? {
            return Ok(ResultadoEdicion::Repetido);
        }
        let fila = sqlx::query!(
            r#"SELECT resultado AS "resultado!", otro FROM editar_cliente($1, $2, $3, $4)"#,
            id,
            orden.nombre,
            orden.apellido,
            orden.celular
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        // Sin confirmar se deshace también la operación anotada.
        match fila.resultado.as_str() {
            "hecho" => {
                cerrar(tx, m, "cliente_editado", id).await?;
                Ok(ResultadoEdicion::Hecho)
            }
            "celular_repetido" => Ok(ResultadoEdicion::CelularDe(fila.otro.unwrap_or_default())),
            _ => Ok(ResultadoEdicion::NoExiste),
        }
    }

    async fn anonimizar(
        &self,
        m: &Miembro,
        id: Uuid,
        clave: Uuid,
    ) -> Result<Borrado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        if !anotar_operacion(&mut tx, m, clave).await? {
            return Ok(Borrado::Repetido);
        }
        let resultado = sqlx::query!(r#"SELECT anonimizar_cliente($1) AS "resultado!""#, id)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        match resultado.resultado.as_str() {
            "hecho" => {
                cerrar(tx, m, "cliente_anonimizado", id).await?;
                Ok(Borrado::Hecho)
            }
            "con_citas" => Ok(Borrado::ConCitas),
            _ => Ok(Borrado::NoExiste),
        }
    }
}

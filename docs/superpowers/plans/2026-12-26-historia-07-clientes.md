# Historia 7: clientes, plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El dueño busca clientes, ve su ficha e historial y los anonimiza; el dueño y el barbero anotan sus gustos.

**Architecture:** Migración `0009` (columnas de la nota, marca de anonimizada y una función `anonimizar_cliente`), reglas puras en `domain`, caso de uso `Clientes` y su puerto en `application`, repositorio en `infrastructure`, router propio `api::clientes` que se une en `main.rs`, y `web/src/features/clientes/`.

**Tech Stack:** Rust (axum, sqlx, utoipa), PostgreSQL 18 con RLS, React + Vite + Tailwind, Vitest, Playwright, lucide-react.

**Spec:** `docs/superpowers/specs/2026-12-26-08a-clientes-design.md`. **Prototipo aprobado:** `docs/prototipos/08a/clientes.html`.

## Global Constraints

- Lista, ficha y anonimizar: solo el dueño. Nota: el dueño de cualquiera; el barbero solo desde una cita suya.
- Nota: máximo 300 caracteres; vacía la quita. Ayuda: «Solo gustos del corte. No anotes datos de salud ni opiniones sobre la persona».
- Errores nuevos: `nota_cambio` y `cliente_con_citas` (409). Ajeno o inexistente: `no_encontrada`.
- Los cambios llevan `Idempotency-Key`.
- Llegan 50 clientes por página. Se busca por nombre, apellido o celular, sin mayúsculas ni tildes.
- La auditoría no lleva datos del cliente.
- Interfaz: sin emojis; iconos de lucide-react o badges. En pantallas, usar las skills `impeccable` y `frontend-design` y seguir el prototipo.
- Rama `feature/spec-clientes`. Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`. Nunca agregar `backend/.sqlx/`.
- Con la API corriendo, compilar con `CARGO_TARGET_DIR=target/agendar`. PostgreSQL local en el puerto 5433. No detener programas del usuario.
- Prettier solo en los archivos tocados: `npx prettier --write --single-quote --print-width 100 <archivos>`.

---

### Task 1: Migración, función de borrado y candado

**Files:**
- Create: `backend/migrations/0009_clientes.sql`
- Create: `backend/crates/infrastructure/tests/esquema_clientes.rs`

**Interfaces:**
- Produces: columnas `cliente.nota`, `cliente.nota_autor`, `cliente.nota_en`, `cita.anonimizada_en`; función `anonimizar_cliente(uuid) RETURNS text` (`hecho`, `con_citas`, `no_existe`); `parce_app` puede `UPDATE (nota, nota_autor, nota_en) ON cliente`.

- [ ] **Step 1: Escribir las pruebas que fallan**

```rust
//! Migración 0009: la nota y el borrado de un cliente. PostgreSQL real.

use sqlx::postgres::{PgConnectOptions, PgConnection, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

/// Una barbería con un cliente que tiene una cita en `cuando`.
async fn sembrar(dueno: &PgPool, cuando: &str) -> (Uuid, Uuid) {
    let barberia = id(
        dueno,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
            .into(),
    )
    .await;
    let sede = id(
        dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let barbero = id(
        dueno,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santiago', 0) RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Camila', 'Rojas', '+573001234567') RETURNING id"
        ),
    )
    .await;
    id(
        dueno,
        format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                 tstzrange('{cuando} 10:00-05', '{cuando} 10:30-05'), 'confirmada',
                 20000, 30, 'Camila', 'Rojas', 'Sin máquina', gen_random_uuid(), 'v')
             RETURNING id"
        ),
    )
    .await;
    (barberia, cliente)
}

async fn anonimizar(opciones: &PgConnectOptions, barberia: Uuid, cliente: Uuid, dueno: &str) -> String {
    let app = opciones.clone().username("parce_app").password("parce_app_local");
    let mut conexion = PgConnection::connect_with(&app).await.unwrap();
    let mut tx = conexion.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.barberia_id', $1, true), set_config('app.dueno', $2, true)")
        .bind(barberia.to_string())
        .bind(dueno)
        .execute(&mut *tx)
        .await
        .unwrap();
    let resultado = sqlx::query_scalar("SELECT anonimizar_cliente($1)")
        .bind(cliente)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    resultado
}

#[sqlx::test(migrations = "../../migrations")]
async fn borra_los_datos_y_deja_la_cita(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cliente) = sembrar(&dueno, "2020-01-06").await;

    assert_eq!(anonimizar(&opciones, barberia, cliente, "").await, "no_existe");
    assert_eq!(anonimizar(&opciones, Uuid::new_v4(), cliente, "si").await, "no_existe");
    assert_eq!(anonimizar(&opciones, barberia, cliente, "si").await, "hecho");

    let fichas: i64 = sqlx::query_scalar("SELECT count(*) FROM cliente")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(fichas, 0);
    let cita: (String, String, String, Option<Uuid>, i64, bool) = sqlx::query_as(
        "SELECT nombre, apellido, nota, cliente_id, precio, anonimizada_en IS NOT NULL FROM cita",
    )
    .fetch_one(&dueno)
    .await
    .unwrap();
    assert_eq!(
        cita,
        ("Cliente eliminado".into(), String::new(), String::new(), None, 20000, true)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn con_una_cita_por_venir_no_borra(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cliente) = sembrar(&dueno, "2099-01-05").await;

    assert_eq!(anonimizar(&opciones, barberia, cliente, "si").await, "con_citas");

    let nombre: String = sqlx::query_scalar("SELECT nombre FROM cita")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(nombre, "Camila");
}
```

- [ ] **Step 2: Ver que fallan**

Run (en `backend/`): `cargo test -p infrastructure --test esquema_clientes`
Expected: FAIL, `function anonimizar_cliente(uuid) does not exist`.

- [ ] **Step 3: Escribir la migración**

```sql
-- Clientes (spec 08a): nota de gustos y anonimización.
ALTER TABLE cliente
  ADD COLUMN nota text NOT NULL DEFAULT '' CHECK (char_length(nota) <= 300),
  -- El nombre del barbero que la cambió; vacío si fue el dueño. Se guarda aquí porque
  -- un barbero no puede leer las membresías de los demás.
  ADD COLUMN nota_autor text NOT NULL DEFAULT '',
  ADD COLUMN nota_en timestamptz;
GRANT UPDATE (nota, nota_autor, nota_en) ON cliente TO parce_app;
-- El mismo alcance de lectura: el barbero, solo los clientes de sus citas.
CREATE POLICY equipo_anotar ON cliente FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia()
    AND (ctx_dueno() OR EXISTS (SELECT 1 FROM cita c WHERE c.cliente_id = cliente.id)))
  WITH CHECK (barberia_id = ctx_barberia());

ALTER TABLE cita ADD COLUMN anonimizada_en timestamptz;
GRANT SELECT (anonimizada_en) ON cita TO parce_publico;

-- Toma el candado por celular de la reserva, para que no se crucen con un borrado.
CREATE OR REPLACE FUNCTION ficha_de_celular(p_nombre text, p_apellido text, p_celular text)
RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE ficha uuid;
BEGIN
  PERFORM pg_advisory_xact_lock(hashtextextended(ctx_barberia()::text || ':' || p_celular, 0));
  INSERT INTO cliente (barberia_id, nombre, apellido, celular)
  VALUES (ctx_barberia(), p_nombre, p_apellido, p_celular)
  ON CONFLICT (barberia_id, celular) DO NOTHING;
  SELECT id INTO ficha FROM cliente
  WHERE barberia_id = ctx_barberia() AND celular = p_celular;
  RETURN ficha;
END $$;

-- La API no puede borrar fichas ni cambiar nombres: solo esto, y solo el dueño.
CREATE FUNCTION anonimizar_cliente(p_cliente uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE numero text;
BEGIN
  IF NOT coalesce(ctx_dueno(), false) THEN RETURN 'no_existe'; END IF;
  SELECT celular INTO numero FROM cliente
  WHERE id = p_cliente AND barberia_id = ctx_barberia();
  IF numero IS NULL THEN RETURN 'no_existe'; END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(ctx_barberia()::text || ':' || numero, 0));
  PERFORM 1 FROM cliente WHERE id = p_cliente FOR UPDATE;
  IF NOT FOUND THEN RETURN 'no_existe'; END IF;
  IF EXISTS (SELECT 1 FROM cita
             WHERE cliente_id = p_cliente AND estado IN ('reservada', 'confirmada')
               AND lower(periodo) > now()) THEN
    RETURN 'con_citas';
  END IF;
  UPDATE cita SET nombre = 'Cliente eliminado', apellido = '', nota = '',
    cliente_id = NULL, anonimizada_en = now()
  WHERE barberia_id = ctx_barberia() AND cliente_id = p_cliente;
  DELETE FROM cliente WHERE id = p_cliente;
  RETURN 'hecho';
END $$;
REVOKE ALL ON FUNCTION anonimizar_cliente(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION anonimizar_cliente(uuid) TO parce_app;
```

- [ ] **Step 4: Ver que pasan, y aplicar a la base de desarrollo**

Run: `cargo test -p infrastructure --test esquema_clientes` → 2 pasan.
Run: `touch crates/infrastructure/src/lib.rs && cargo test -p infrastructure` → todo pasa.
Run (en `backend/`, `sqlx!` compila contra la base local): `sqlx migrate run` → `Applied 9/migrate clientes`.

- [ ] **Step 5: Commit** `feat(clientes): nota de gustos y anonimización en la base`

---

### Task 2: Dominio y caso de uso

**Files:**
- Create: `backend/crates/domain/src/cliente.rs`
- Create: `backend/crates/application/src/clientes.rs`, `backend/crates/application/src/puertos_clientes.rs`
- Modify: `backend/crates/domain/src/lib.rs`, `backend/crates/application/src/lib.rs`, `backend/crates/application/src/identidad.rs` (enum `ErrorAcceso`), `backend/crates/api/src/errores.rs`

**Interfaces:**
- Produces:
  - `domain::{leer_nota(&str) -> Option<String>, resumir(&[Visita]) -> ResumenCliente, Visita, ResumenCliente}`
  - `application::{Clientes, RepositorioClientes, ClienteFila, CitaCliente, Nota, FichaCliente, CitaConFicha, ResultadoNota, Borrado, PaginaClientes, OrdenNota}`
  - `Clientes::new(Arc<Identidades>, Arc<dyn RepositorioClientes>)` y los métodos `lista(token, barberia, buscar, pagina)`, `ficha(token, barberia, cliente)`, `nota_de_cita(token, barberia, cita) -> Option<Nota>`, `guardar_nota(token, barberia, cliente, OrdenNota) -> Nota`, `guardar_nota_de_cita(token, barberia, cita, OrdenNota) -> Nota`, `anonimizar(token, barberia, cliente, clave) -> ()`
  - `ErrorAcceso::{NotaCambio, ClienteConCitas}`

- [ ] **Step 1: Escribir `domain/src/cliente.rs` con sus pruebas primero**

```rust
//! La ficha de un cliente (spec 08a).

use crate::{EstadoCita, Fecha};

pub const MAX_NOTA: usize = 300;

/// La nota sin espacios de sobra; `None` si es demasiado larga.
pub fn leer_nota(texto: &str) -> Option<String> {
    let limpio = texto.trim();
    (limpio.chars().count() <= MAX_NOTA).then(|| limpio.to_owned())
}

pub struct Visita<'a> {
    pub estado: EstadoCita,
    pub barbero: &'a str,
    pub servicio: &'a str,
    pub fecha: Fecha,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResumenCliente {
    pub barbero: Option<String>,
    pub servicio: Option<String>,
    pub ultima_visita: Option<Fecha>,
    pub inasistencias: u32,
}

/// `visitas` va de la más reciente a la más antigua.
pub fn resumir(visitas: &[Visita]) -> ResumenCliente {
    let atendidas: Vec<&Visita> = visitas
        .iter()
        .filter(|v| v.estado == EstadoCita::Completada)
        .collect();
    ResumenCliente {
        barbero: frecuente(atendidas.iter().map(|v| v.barbero)),
        servicio: frecuente(atendidas.iter().map(|v| v.servicio)),
        ultima_visita: atendidas.first().map(|v| v.fecha),
        inasistencias: visitas
            .iter()
            .filter(|v| v.estado == EstadoCita::NoAsistio)
            .count() as u32,
    }
}

/// El más repetido; en empate, el que apareció primero, que es el más reciente.
fn frecuente<'a>(nombres: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut cuenta: Vec<(&str, u32)> = Vec::new();
    for nombre in nombres {
        match cuenta.iter_mut().find(|(n, _)| *n == nombre) {
            Some((_, veces)) => *veces += 1,
            None => cuenta.push((nombre, 1)),
        }
    }
    let mayor = cuenta.iter().map(|(_, v)| *v).max()?;
    cuenta
        .iter()
        .find(|(_, v)| *v == mayor)
        .map(|(n, _)| (*n).to_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn visita<'a>(estado: EstadoCita, barbero: &'a str, dia: &str) -> Visita<'a> {
        Visita {
            estado,
            barbero,
            servicio: "Corte",
            fecha: Fecha::desde_iso(dia).unwrap(),
        }
    }

    #[test]
    fn la_nota_se_recorta_y_tiene_limite() {
        assert_eq!(leer_nota("  tijera  ").as_deref(), Some("tijera"));
        assert_eq!(leer_nota("   ").as_deref(), Some(""));
        assert!(leer_nota(&"ñ".repeat(300)).is_some());
        assert!(leer_nota(&"a".repeat(301)).is_none());
    }

    #[test]
    fn solo_las_atendidas_cuentan_como_visita() {
        use EstadoCita::{Completada, NoAsistio};
        let resumen = resumir(&[
            visita(NoAsistio, "Mateo", "2026-12-20"),
            visita(Completada, "Santiago", "2026-12-12"),
            visita(Completada, "Mateo", "2026-11-12"),
        ]);
        assert_eq!(resumen.barbero.as_deref(), Some("Santiago"));
        assert_eq!(resumen.ultima_visita, Fecha::desde_iso("2026-12-12"));
        assert_eq!(resumen.inasistencias, 1);
    }

    #[test]
    fn sin_atendidas_no_hay_resumen() {
        assert_eq!(resumir(&[]), ResumenCliente::default());
    }
}
```

En `domain/src/lib.rs`, junto a los demás módulos: `mod cliente;` y `pub use cliente::{MAX_NOTA, ResumenCliente, Visita, leer_nota, resumir};`.

Run: `cargo test -p domain cliente` → 3 pasan. (Para verlas fallar antes, dejar `leer_nota` y `resumir` con `todo!()`.)

- [ ] **Step 2: El puerto, `puertos_clientes.rs`**

```rust
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, ResumenCliente};
use uuid::Uuid;

use crate::{ErrorRepositorio, Miembro};

#[derive(Debug, Clone)]
pub struct ClienteFila {
    pub id: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    pub ultima_visita: Option<Fecha>,
}

#[derive(Debug, Clone)]
pub struct CitaCliente {
    pub id: Uuid,
    pub barbero_id: Uuid,
    pub fecha: Fecha,
    pub minuto: u16,
    pub servicio: String,
    pub barbero: String,
    pub precio: i64,
    pub estado: EstadoCita,
    /// Sigue en pie y no ha llegado su hora.
    pub por_venir: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Nota {
    pub texto: String,
    /// El barbero que la cambió; `None` es el dueño.
    pub autor: Option<String>,
    /// `None` si nunca se ha escrito.
    pub cambiada: Option<Fecha>,
}

pub struct FichaCliente {
    pub cliente: ClienteFila,
    pub nota: Nota,
    pub resumen: ResumenCliente,
    /// De la más reciente a la más antigua.
    pub citas: Vec<CitaCliente>,
}

/// La ficha de una cita que el miembro alcanza a ver.
pub struct CitaConFicha {
    pub cliente: Option<Uuid>,
    /// La cuenta del barbero que la atiende.
    pub usuario_del_barbero: Option<Uuid>,
}

pub struct OrdenNota {
    pub clave: Uuid,
    /// Lo que se estaba viendo.
    pub vista: String,
    pub nueva: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoNota {
    Hecho,
    Repetido,
    Cambio,
    NoExiste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Borrado {
    Hecho,
    Repetido,
    ConCitas,
    NoExiste,
}

#[async_trait]
pub trait RepositorioClientes: Send + Sync {
    /// Hasta `tope` fichas desde `salto`, la visitada más recientemente primero.
    async fn lista(
        &self,
        m: &Miembro,
        buscar: &str,
        salto: i64,
        tope: i64,
    ) -> Result<Vec<ClienteFila>, ErrorRepositorio>;
    async fn cliente(&self, m: &Miembro, id: Uuid) -> Result<Option<ClienteFila>, ErrorRepositorio>;
    async fn citas(&self, m: &Miembro, id: Uuid) -> Result<Vec<CitaCliente>, ErrorRepositorio>;
    async fn nota(&self, m: &Miembro, id: Uuid) -> Result<Option<Nota>, ErrorRepositorio>;
    async fn de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<CitaConFicha>, ErrorRepositorio>;
    async fn guardar_nota(
        &self,
        m: &Miembro,
        id: Uuid,
        orden: &OrdenNota,
    ) -> Result<ResultadoNota, ErrorRepositorio>;
    async fn anonimizar(
        &self,
        m: &Miembro,
        id: Uuid,
        clave: Uuid,
    ) -> Result<Borrado, ErrorRepositorio>;
}
```

- [ ] **Step 3: El caso de uso, `clientes.rs`**

```rust
//! Fichas de clientes (spec 08a). El dueño todo; el barbero, la nota de sus citas.

use std::sync::Arc;

use domain::{Rol, Visita, leer_nota, resumir};
use uuid::Uuid;

use crate::{
    Borrado, ClienteFila, ErrorAcceso, FichaCliente, Identidades, Miembro, Nota, OrdenNota,
    RepositorioClientes, ResultadoNota,
};

const POR_PAGINA: usize = 50;

pub struct PaginaClientes {
    pub clientes: Vec<ClienteFila>,
    pub hay_mas: bool,
}

pub struct Clientes {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioClientes>,
}

impl Clientes {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioClientes>) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn lista(
        &self,
        token: &str,
        barberia: Uuid,
        buscar: &str,
        pagina: u32,
    ) -> Result<PaginaClientes, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let buscar = buscar.trim();
        if buscar.chars().count() > 80 {
            return Err(ErrorAcceso::DatoNoValido("buscar"));
        }
        let salto = i64::from(pagina.max(1) - 1) * POR_PAGINA as i64;
        let mut clientes = self
            .repositorio
            .lista(&m, buscar, salto, POR_PAGINA as i64 + 1)
            .await?;
        let hay_mas = clientes.len() > POR_PAGINA;
        clientes.truncate(POR_PAGINA);
        Ok(PaginaClientes { clientes, hay_mas })
    }

    pub async fn ficha(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<FichaCliente, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let fila = self.repositorio.cliente(&m, cliente).await?;
        let fila = fila.ok_or(ErrorAcceso::NoEncontrada)?;
        let nota = self.repositorio.nota(&m, cliente).await?.unwrap_or_default();
        let citas = self.repositorio.citas(&m, cliente).await?;
        let visitas: Vec<Visita> = citas
            .iter()
            .map(|c| Visita {
                estado: c.estado,
                barbero: &c.barbero,
                servicio: &c.servicio,
                fecha: c.fecha,
            })
            .collect();
        let resumen = resumir(&visitas);
        Ok(FichaCliente {
            cliente: fila,
            nota,
            resumen,
            citas,
        })
    }

    /// La ficha detrás de una cita; el barbero, solo si la cita es suya.
    async fn de_cita(&self, m: &Miembro, cita: Uuid) -> Result<Option<Uuid>, ErrorAcceso> {
        let fila = self.repositorio.de_cita(m, cita).await?;
        let fila = fila.ok_or(ErrorAcceso::NoEncontrada)?;
        if m.rol != Rol::Dueno && fila.usuario_del_barbero != Some(m.usuario_id) {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(fila.cliente)
    }

    pub async fn nota_de_cita(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<Nota>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match self.de_cita(&m, cita).await? {
            Some(cliente) => Ok(self.repositorio.nota(&m, cliente).await?),
            None => Ok(None),
        }
    }

    pub async fn guardar_nota(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        orden: OrdenNota,
    ) -> Result<Nota, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        self.anotar(&m, cliente, orden).await
    }

    pub async fn guardar_nota_de_cita(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        orden: OrdenNota,
    ) -> Result<Nota, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let cliente = self.de_cita(&m, cita).await?;
        let cliente = cliente.ok_or(ErrorAcceso::NoEncontrada)?;
        self.anotar(&m, cliente, orden).await
    }

    async fn anotar(
        &self,
        m: &Miembro,
        cliente: Uuid,
        mut orden: OrdenNota,
    ) -> Result<Nota, ErrorAcceso> {
        orden.nueva = leer_nota(&orden.nueva).ok_or(ErrorAcceso::DatoNoValido("nota"))?;
        match self.repositorio.guardar_nota(m, cliente, &orden).await? {
            ResultadoNota::Hecho | ResultadoNota::Repetido => {}
            ResultadoNota::Cambio => return Err(ErrorAcceso::NotaCambio),
            ResultadoNota::NoExiste => return Err(ErrorAcceso::NoEncontrada),
        }
        let nota = self.repositorio.nota(m, cliente).await?;
        nota.ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn anonimizar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        clave: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        match self.repositorio.anonimizar(&m, cliente, clave).await? {
            Borrado::Hecho | Borrado::Repetido => Ok(()),
            Borrado::ConCitas => Err(ErrorAcceso::ClienteConCitas),
            Borrado::NoExiste => Err(ErrorAcceso::NoEncontrada),
        }
    }
}
```

En `application/src/lib.rs`: `mod clientes;`, `mod puertos_clientes;`, `pub use clientes::{Clientes, PaginaClientes};` y `pub use puertos_clientes::{Borrado, CitaCliente, CitaConFicha, ClienteFila, FichaCliente, Nota, OrdenNota, RepositorioClientes, ResultadoNota};`.

En `ErrorAcceso`:

```rust
    #[error("la nota cambió mientras escribías")]
    NotaCambio,
    #[error("ese cliente tiene citas por venir")]
    ClienteConCitas,
```

En `api/src/errores.rs`, junto a `CitaCambio`:

```rust
            NotaCambio => (StatusCode::CONFLICT, "nota_cambio"),
            ClienteConCitas => (StatusCode::CONFLICT, "cliente_con_citas"),
```

- [ ] **Step 4:** Run: `cargo test -p domain && cargo clippy --workspace --all-targets -- -D warnings` → sin errores. La autorización del caso de uso se prueba de punta a punta en la Task 4.

- [ ] **Step 5: Commit** `feat(clientes): reglas y casos de uso`

---

### Task 3: Repositorio en PostgreSQL

**Files:**
- Create: `backend/crates/infrastructure/src/postgres/clientes.rs`
- Modify: `backend/crates/infrastructure/src/postgres.rs` (`mod clientes;`), `backend/crates/infrastructure/src/postgres/enlace.rs` (la consulta de la cita)

**Interfaces:**
- Consumes: Task 1 y 2; `catalogo::{abrir, cerrar}`.
- Produces: `impl RepositorioClientes for RepositorioPostgres`.

- [ ] **Step 1: El enlace de una cita anonimizada no abre.** En `infrastructure/src/postgres/enlace.rs`, en la consulta que lee la cita, cambiar `WHERE c.barberia_id = $1 AND c.id = $2` por `WHERE c.barberia_id = $1 AND c.id = $2 AND c.anonimizada_en IS NULL`. Lo prueba la Task 4.

- [ ] **Step 2: Escribir el repositorio**

```rust
use application::{
    Borrado, CitaCliente, CitaConFicha, ClienteFila, ErrorRepositorio, Miembro, Nota, OrdenNota,
    RepositorioClientes, ResultadoNota,
};
use async_trait::async_trait;
use domain::{EstadoCita, Fecha};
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

    async fn cliente(&self, m: &Miembro, id: Uuid) -> Result<Option<ClienteFila>, ErrorRepositorio> {
        Ok(fichas(self, m, Some(id), "", 0, 1).await?.pop())
    }

    async fn citas(&self, m: &Miembro, id: Uuid) -> Result<Vec<CitaCliente>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT c.id, c.barbero_id,
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      (extract(hour FROM lower(c.periodo) AT TIME ZONE n.zona_horaria) * 60
                       + extract(minute FROM lower(c.periodo) AT TIME ZONE n.zona_horaria))::int
                        AS "minuto!",
                      s.nombre AS servicio, b.nombre AS barbero, c.precio, c.estado,
                      (c.estado IN ('reservada', 'confirmada') AND lower(c.periodo) > now())
                        AS "por_venir!"
               FROM cita c
               JOIN barberia n ON n.id = c.barberia_id
               JOIN servicio s ON s.id = c.servicio_id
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
```

- [ ] **Step 3:** Run: `cargo clippy --workspace --all-targets -- -D warnings` → sin errores (las consultas se verifican contra la base local). El comportamiento se prueba en la Task 4.

- [ ] **Step 4: Commit** `feat(clientes): repositorio de fichas; el enlace anonimizado no abre`

---

### Task 4: API y contrato

**Files:**
- Create: `backend/crates/api/src/clientes.rs`, `backend/crates/api/tests/clientes.rs`
- Modify: `backend/crates/api/src/lib.rs`, `backend/crates/api/src/openapi.rs`, `backend/crates/api/src/main.rs`, `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/api/tipos.ts`

**Interfaces:**
- Produces: `api::clientes(Arc<Clientes>) -> Router`; tipos web `ListaClientes`, `ClienteFila`, `FichaCliente`, `NotaCliente`, `CitaCliente`.

- [ ] **Step 1: Prueba de punta a punta que falla, `api/tests/clientes.rs`**

```rust
//! Clientes de punta a punta. PostgreSQL real.

use std::sync::Arc;

use application::{Clientes, IdentidadExterna, Identidades, TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::postgres::RepositorioPostgres;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const SANTI: &str = "santi@b.co";
const LUIS: &str = "luis@b.co";

/// El token de prueba es el correo.
struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: token.into(),
            nombre: String::new(),
            correo_verificado: true,
        })
    }
}

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

struct Prueba {
    app: Router,
    dueno: PgPool,
    mia: String,
    ajena: String,
    camila: Uuid,
    /// De Santiago, ya atendida.
    cita: Uuid,
    /// De Mateo, de otra persona.
    de_mateo: Uuid,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut barberias = Vec::new();
    for (slug, correo) in [("la-mia", ANA), ("la-ajena", LUIS)] {
        let barberia = id(&dueno, format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date + 7) RETURNING id"
        )).await;
        id(&dueno, format!(
            "INSERT INTO membresia (barberia_id, correo, rol)
             VALUES ('{barberia}', '{correo}', 'dueno') RETURNING id"
        )).await;
        barberias.push(barberia);
    }
    let mia = barberias[0];
    let sede = id(&dueno, format!(
        "INSERT INTO sede (barberia_id, nombre) VALUES ('{mia}', 'P') RETURNING id"
    )).await;
    let servicio = id(&dueno, format!(
        "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
         VALUES ('{mia}', 'Corte', 30, 20000) RETURNING id"
    )).await;
    let cuenta = id(&dueno, format!(
        "INSERT INTO membresia (barberia_id, correo, rol)
         VALUES ('{mia}', '{SANTI}', 'barbero') RETURNING id"
    )).await;
    let mut citas = Vec::new();
    let mut fichas = Vec::new();
    for (i, (barbero, membresia, nombre)) in [
        ("Santiago", format!("'{cuenta}'"), "Camila"),
        ("Mateo", "NULL".to_owned(), "Julián"),
    ]
    .into_iter()
    .enumerate()
    {
        let ficha = id(&dueno, format!(
            "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
             VALUES ('{mia}', '{sede}', {membresia}, '{barbero}', {i}) RETURNING id"
        )).await;
        let cliente = id(&dueno, format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{mia}', '{nombre}', 'Pérez', '+57300000000{i}') RETURNING id"
        )).await;
        citas.push(id(&dueno, format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{mia}', '{ficha}', '{servicio}', '{cliente}',
                 tstzrange('2020-01-06 1{i}:00-05', '2020-01-06 1{i}:30-05'), 'completada',
                 20000, 30, '{nombre}', 'Pérez', 'Sin máquina', gen_random_uuid(), 'v')
             RETURNING id"
        )).await);
        fichas.push(cliente);
    }
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let clientes = Clientes::new(identidades, Arc::new(RepositorioPostgres::new(api)));
    Prueba {
        app: api::clientes(Arc::new(clientes)),
        mia: format!("/v1/barberias/{mia}"),
        ajena: format!("/v1/barberias/{}", barberias[1]),
        dueno,
        camila: fichas[0],
        cita: citas[0],
        de_mateo: citas[1],
    }
}

impl Prueba {
    async fn pedir(&self, metodo: Method, quien: &str, ruta: &str, cuerpo: Value) -> (StatusCode, Value) {
        let peticion = Request::builder()
            .method(metodo)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {quien}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header("idempotency-key", Uuid::new_v4().to_string())
            .body(Body::from(cuerpo.to_string()))
            .unwrap();
        let respuesta = self.app.clone().oneshot(peticion).await.unwrap();
        let estado = respuesta.status();
        let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
        (estado, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    async fn ver(&self, quien: &str, ruta: &str) -> (StatusCode, Value) {
        self.pedir(Method::GET, quien, ruta, Value::Null).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_busca_y_abre_la_ficha(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;

    for buscar in ["camila", "PEREZ", "0000000000"] {
        let (estado, lista) = p.ver(ANA, &format!("{}/clientes?buscar={buscar}", p.mia)).await;
        assert_eq!(estado, StatusCode::OK);
        assert!(!lista["clientes"].as_array().unwrap().is_empty(), "{buscar}");
    }
    let (_, ficha) = p.ver(ANA, &format!("{}/clientes/{}", p.mia, p.camila)).await;
    assert_eq!(ficha["resumen"]["barbero"], "Santiago");
    assert_eq!(ficha["resumen"]["ultima_visita"], "2020-01-06");
    assert_eq!(ficha["citas"][0]["precio"], 20000);
    assert_eq!(ficha["citas"][0]["por_venir"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_anota_en_sus_citas(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);

    for (metodo, ruta) in [
        (Method::GET, format!("{}/clientes", p.mia)),
        (Method::GET, ficha.clone()),
        (Method::DELETE, ficha),
    ] {
        let (estado, _) = p.pedir(metodo, SANTI, &ruta, Value::Null).await;
        assert_eq!(estado, StatusCode::FORBIDDEN, "{ruta}");
    }
    let ajena = format!("{}/citas/{}/nota", p.mia, p.de_mateo);
    assert_eq!(p.ver(SANTI, &ajena).await.0, StatusCode::NOT_FOUND);

    let mia = format!("{}/citas/{}/nota", p.mia, p.cita);
    let (estado, nota) = p
        .pedir(Method::PUT, SANTI, &mia, json!({"vista": "", "nota": " Tijera arriba "}))
        .await;
    assert_eq!((estado, &nota["texto"]), (StatusCode::OK, &json!("Tijera arriba")));
    assert_eq!(nota["autor"], "Santiago");

    // Ana escribía sobre la nota vacía.
    let (estado, error) = p
        .pedir(Method::PUT, ANA, &mia, json!({"vista": "", "nota": "Otra"}))
        .await;
    assert_eq!((estado, &error["codigo"]), (StatusCode::CONFLICT, &json!("nota_cambio")));
    assert_eq!(p.ver(ANA, &mia).await.1["texto"], "Tijera arriba");

    let (estado, _) = p
        .pedir(Method::PUT, ANA, &mia, json!({"vista": "Tijera arriba", "nota": "a".repeat(301)}))
        .await;
    assert_eq!(estado, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn anonimizar_no_deja_datos(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);

    // Desde la otra barbería no existe.
    let cruzada = format!("{}/clientes/{}", p.ajena, p.camila);
    assert_eq!(p.ver(LUIS, &cruzada).await.0, StatusCode::NOT_FOUND);
    let (estado, _) = p.pedir(Method::DELETE, LUIS, &cruzada, Value::Null).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);

    let (estado, _) = p.pedir(Method::DELETE, ANA, &ficha, Value::Null).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(p.ver(ANA, &ficha).await.0, StatusCode::NOT_FOUND);
    let restos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM (
             SELECT nombre || apellido || nota AS t FROM cita WHERE id = $1
             UNION ALL SELECT detalle::text FROM auditoria) x
         WHERE t ~ 'Camila|Sin máquina|3000000000'",
    )
    .bind(p.cita)
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(restos, 0);
    let nota = format!("{}/citas/{}/nota", p.mia, p.cita);
    assert_eq!(p.ver(ANA, &nota).await.1["con_ficha"], false);
}
```

- [ ] **Step 2:** Run: `cargo test -p api --test clientes` → FAIL, `cannot find function clientes in crate api`.

- [ ] **Step 3: Escribir `api/src/clientes.rs`**

```rust
//! Fichas de clientes (spec 08a).

use std::sync::Arc;

use application::{Clientes, ClienteFila, FichaCliente, Nota, OrdenNota};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::{Clave, Cuerpo};
use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Deserialize)]
pub struct Busqueda {
    #[serde(default)]
    buscar: String,
    #[serde(default)]
    pagina: u32,
}

#[derive(Serialize, ToSchema)]
pub struct ClienteFilaRespuesta {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
    ultima_visita: Option<String>,
}

impl From<ClienteFila> for ClienteFilaRespuesta {
    fn from(c: ClienteFila) -> Self {
        Self {
            id: c.id,
            nombre: c.nombre,
            apellido: c.apellido,
            celular: c.celular,
            ultima_visita: c.ultima_visita.map(|f| f.to_string()),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ListaClientesRespuesta {
    clientes: Vec<ClienteFilaRespuesta>,
    hay_mas: bool,
}

#[derive(Serialize, ToSchema)]
pub struct NotaRespuesta {
    /// Una cita sin celular no tiene ficha ni nota.
    con_ficha: bool,
    texto: String,
    /// El barbero que la cambió; sin él, fue el dueño.
    autor: Option<String>,
    cambiada: Option<String>,
}

impl From<Option<Nota>> for NotaRespuesta {
    fn from(nota: Option<Nota>) -> Self {
        let con_ficha = nota.is_some();
        let nota = nota.unwrap_or_default();
        Self {
            con_ficha,
            texto: nota.texto,
            autor: nota.autor,
            cambiada: nota.cambiada.map(|f| f.to_string()),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ResumenClienteRespuesta {
    barbero: Option<String>,
    servicio: Option<String>,
    ultima_visita: Option<String>,
    inasistencias: u32,
}

#[derive(Serialize, ToSchema)]
pub struct CitaClienteRespuesta {
    id: Uuid,
    barbero_id: Uuid,
    fecha: String,
    hora: String,
    servicio: String,
    barbero: String,
    precio: i64,
    estado: crate::agenda::EstadoCitaCodigo,
    por_venir: bool,
}

#[derive(Serialize, ToSchema)]
pub struct FichaRespuesta {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
    nota: NotaRespuesta,
    resumen: ResumenClienteRespuesta,
    citas: Vec<CitaClienteRespuesta>,
}

impl From<FichaCliente> for FichaRespuesta {
    fn from(f: FichaCliente) -> Self {
        Self {
            id: f.cliente.id,
            nombre: f.cliente.nombre,
            apellido: f.cliente.apellido,
            celular: f.cliente.celular,
            nota: Some(f.nota).into(),
            resumen: ResumenClienteRespuesta {
                barbero: f.resumen.barbero,
                servicio: f.resumen.servicio,
                ultima_visita: f.resumen.ultima_visita.map(|d| d.to_string()),
                inasistencias: f.resumen.inasistencias,
            },
            citas: f
                .citas
                .into_iter()
                .map(|c| CitaClienteRespuesta {
                    id: c.id,
                    barbero_id: c.barbero_id,
                    fecha: c.fecha.to_string(),
                    hora: format!("{:02}:{:02}", c.minuto / 60, c.minuto % 60),
                    servicio: c.servicio,
                    barbero: c.barbero,
                    precio: c.precio,
                    estado: c.estado.into(),
                    por_venir: c.por_venir,
                })
                .collect(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct NotaPeticion {
    /// La que se estaba viendo.
    vista: String,
    nota: String,
}

#[derive(Serialize, ToSchema)]
pub struct AnonimizadoRespuesta {
    anonimizado: bool,
}

fn orden(clave: Clave, p: NotaPeticion) -> OrdenNota {
    OrdenNota {
        clave: clave.0,
        vista: p.vista,
        nueva: p.nota,
    }
}

#[utoipa::path(get, path = "/v1/barberias/{id}/clientes",
    params(("id" = Uuid, Path), ("buscar" = Option<String>, Query), ("pagina" = Option<u32>, Query)),
    responses((status = 200, body = ListaClientesRespuesta)))]
pub async fn lista(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(q): Query<Busqueda>,
) -> Result<Json<ListaClientesRespuesta>, ErrorApi> {
    let pagina = casos.lista(&token, id, &q.buscar, q.pagina).await?;
    Ok(Json(ListaClientesRespuesta {
        clientes: pagina.clientes.into_iter().map(Into::into).collect(),
        hay_mas: pagina.hay_mas,
    }))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/clientes/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = FichaRespuesta)))]
pub async fn ficha(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<FichaRespuesta>, ErrorApi> {
    Ok(Json(casos.ficha(&token, id, cliente).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/clientes/{cliente}/nota",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    request_body = NotaPeticion, responses((status = 200, body = NotaRespuesta)))]
pub async fn guardar_nota(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<NotaPeticion>,
) -> Result<Json<NotaRespuesta>, ErrorApi> {
    let nota = casos.guardar_nota(&token, id, cliente, orden(clave, p)).await?;
    Ok(Json(Some(nota).into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/nota",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = NotaRespuesta)))]
pub async fn nota_de_cita(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<NotaRespuesta>, ErrorApi> {
    Ok(Json(casos.nota_de_cita(&token, id, cita).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/citas/{cita}/nota",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    request_body = NotaPeticion, responses((status = 200, body = NotaRespuesta)))]
pub async fn guardar_nota_de_cita(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cita)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<NotaPeticion>,
) -> Result<Json<NotaRespuesta>, ErrorApi> {
    let nota = casos
        .guardar_nota_de_cita(&token, id, cita, orden(clave, p))
        .await?;
    Ok(Json(Some(nota).into()))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/clientes/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = AnonimizadoRespuesta)))]
pub async fn anonimizar(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<AnonimizadoRespuesta>, ErrorApi> {
    casos.anonimizar(&token, id, cliente, clave.0).await?;
    Ok(Json(AnonimizadoRespuesta { anonimizado: true }))
}

/// Se une a la aplicación aparte, como las rutas públicas.
pub fn clientes(casos: Arc<Clientes>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/clientes", get(lista))
        .route(
            "/v1/barberias/{id}/clientes/{cliente}",
            get(ficha).delete(anonimizar),
        )
        .route(
            "/v1/barberias/{id}/clientes/{cliente}/nota",
            axum::routing::put(guardar_nota),
        )
        .route(
            "/v1/barberias/{id}/citas/{cita}/nota",
            get(nota_de_cita).put(guardar_nota_de_cita),
        )
        .with_state(casos)
}
```

`EstadoCitaCodigo` se declara en `api/src/agenda.rs`.

En `api/src/lib.rs`: `mod clientes;` y `pub use clientes::clientes;`. En `openapi.rs`: agregar `clientes` al `use crate::{...}` y a `paths(...)`: `clientes::lista, clientes::ficha, clientes::guardar_nota, clientes::nota_de_cita, clientes::guardar_nota_de_cita, clientes::anonimizar,`. En `main.rs`, junto a `.merge(api::publico(...))`: `.merge(api::clientes(Arc::new(clientes)))`, con `let clientes = Clientes::new(identidades.clone(), Arc::new(RepositorioPostgres::new(base.clone())));` creado antes del último uso de `base` y de `identidades`.

- [ ] **Step 4:** Run: `cargo test -p api --test clientes` → 3 pasan.
Run: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`, luego en `web/`: `npm run api:tipos`.
En `web/src/api/tipos.ts` agregar:

```ts
export type ListaClientes = Esquemas['ListaClientesRespuesta'];
export type ClienteFila = Esquemas['ClienteFilaRespuesta'];
export type FichaCliente = Esquemas['FichaRespuesta'];
export type CitaCliente = Esquemas['CitaClienteRespuesta'];
export type NotaCliente = Esquemas['NotaRespuesta'];
```

Run: `cargo test --workspace` → todo pasa.

- [ ] **Step 5: Commit** `feat(clientes): rutas de fichas, nota y anonimización`

---

### Task 5: El celular se muestra bien

**Files:**
- Modify: `web/src/features/agenda/textos.ts` (`celularLegible`), `web/src/features/agenda/mensajes.ts`
- Test: `web/src/features/agenda/textos.test.ts`

La API entrega `+573001234567` y `celularLegible` espera `573001234567`: hoy la hoja de la cita muestra `++57…`.

- [ ] **Step 1: Prueba que falla** (en `textos.test.ts`)

```ts
import { celularLegible } from './textos';

test('el celular se lee igual llegue con o sin el signo', () => {
  expect(celularLegible('+573001234567')).toBe('300 123 4567');
  expect(celularLegible('573001234567')).toBe('300 123 4567');
  expect(celularLegible('+14155552671')).toBe('+14155552671');
});
```

- [ ] **Step 2:** Run: `npx vitest run src/features/agenda/textos.test.ts` → FAIL, recibe `++573001234567`.

- [ ] **Step 3:**

```ts
/** El celular llega como «+573001234567»; se lee mejor sin el indicativo. */
export const celularLegible = (celular: string) => {
  const numero = celular.replace(/\D/g, '');
  return numero.length === 12 && numero.startsWith('57')
    ? `${numero.slice(2, 5)} ${numero.slice(5, 8)} ${numero.slice(8)}`
    : `+${numero}`;
};
```

En `mensajes.ts`, donde se arma el enlace con `cita.celular`, pasarle `cita.celular.replace(/\D/g, '')` a `enlaceE164` o `enlaceWhatsapp`, y agregar en `mensajes.test.ts`:

```ts
test('el enlace no lleva el signo del indicativo', () => {
  expect(mensaje(cita('reservada', '+573001234567'), 'El Corte')?.enlace).toContain(
    'wa.me/573001234567?',
  );
});
```

- [ ] **Step 4:** Run: `npx vitest run src/features/agenda` → pasa.
- [ ] **Step 5: Commit** `fix(agenda): el celular no sale con dos signos`

---

### Task 6: Lista de clientes

**Files:**
- Create: `web/src/features/clientes/Clientes.tsx`, `web/src/features/clientes/textos.ts`, `web/src/features/clientes/Clientes.test.tsx`
- Modify: `web/src/App.tsx`, `web/src/features/panel/Panel.tsx`

**Interfaces:**
- Produces: `<Clientes/>` en `/b/:slug/clientes`; `diaLargo(fecha: string): string` («12 de diciembre», con el año si no es el actual).

- [ ] **Step 1: Prueba que falla**

```tsx
import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const CAMILA = {
  id: 'k1',
  nombre: 'Camila',
  apellido: 'Rojas',
  celular: '+573001234567',
  ultima_visita: '2026-12-12',
};
const LAURA = { ...CAMILA, id: 'k2', nombre: 'Laura', apellido: 'Díaz', ultima_visita: null };

function api(lista: unknown, extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/clientes?buscar=&pagina=1': [200, lista],
    ...extra,
  });
}

test('lista los clientes con su última visita', async () => {
  api({ clientes: [CAMILA, LAURA], hay_mas: false });
  montar('/b/el-corte/clientes', authFalsa(ANA));

  await screen.findByText('Camila Rojas');
  expect(screen.getByText('300 123 4567 · vino el 12 de diciembre')).toBeTruthy();
  expect(screen.getByText('300 123 4567 · todavía sin visitas')).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Ver más clientes' })).toBeNull();
});

test('sin clientes explica cómo se crean', async () => {
  api({ clientes: [], hay_mas: false });
  montar('/b/el-corte/clientes', authFalsa(ANA));

  await screen.findByText('Todavía no hay clientes.');
});

test('buscar sin resultados lo dice', async () => {
  api(
    { clientes: [CAMILA], hay_mas: false },
    { '/v1/barberias/1/clientes?buscar=Ramiro&pagina=1': [200, { clientes: [], hay_mas: false }] },
  );
  montar('/b/el-corte/clientes', authFalsa(ANA));

  fireEvent.change(await screen.findByLabelText('Buscar por nombre o celular'), {
    target: { value: 'Ramiro' },
  });

  await screen.findByText('Ningún cliente coincide con «Ramiro». Prueba con el celular.');
});
```

- [ ] **Step 2:** Run: `npx vitest run src/features/clientes` → FAIL, no existe la ruta.

- [ ] **Step 3:** `textos.ts`:

```ts
const MESES = [
  'enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio',
  'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre',
];

/** «2026-12-12» se lee «12 de diciembre»; de otro año, lo dice. */
export function diaLargo(fecha: string) {
  const [ano, mes, dia] = fecha.split('-').map(Number);
  const texto = `${dia} de ${MESES[mes - 1]}`;
  return ano === new Date().getFullYear() ? texto : `${texto} de ${ano}`;
}
```

`Clientes.tsx` (la prueba de «12 de diciembre» vale para 2026; fijar el año con `vi.setSystemTime(new Date('2026-12-26'))` y `vi.useFakeTimers({ toFake: ['Date'] })` al inicio del archivo de prueba):

```tsx
import { useState } from 'react';
import type { ClienteFila, ListaClientes, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Volver } from '../../componentes/Volver';
import { celularLegible } from '../agenda/textos';
import { ConBarberia } from '../panel/ConBarberia';
import { diaLargo } from './textos';

export function Clientes() {
  return <ConBarberia>{(barberia) => <Lista barberia={barberia} />}</ConBarberia>;
}

function Lista({ barberia }: { barberia: PanelBarberia }) {
  const [buscar, setBuscar] = useState('');
  // Cada página es su propio pedido; «Ver más» agrega una.
  const [paginas, setPaginas] = useState(1);
  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-2xl">Clientes</h1>
      <label className="block space-y-1 font-bold">
        Buscar por nombre o celular
        <input
          type="search"
          className="campo w-full font-normal"
          maxLength={80}
          value={buscar}
          onChange={(e) => {
            setBuscar(e.target.value);
            setPaginas(1);
          }}
        />
      </label>
      {Array.from({ length: paginas }, (_, i) => (
        <Pagina
          key={`${buscar}:${i}`}
          barberia={barberia}
          buscar={buscar.trim()}
          pagina={i + 1}
          mas={i === paginas - 1 ? () => setPaginas(i + 2) : undefined}
        />
      ))}
    </section>
  );
}

interface PropsPagina {
  barberia: PanelBarberia;
  buscar: string;
  pagina: number;
  /** Solo la última ofrece traer otra. */
  mas?: () => void;
}

function Pagina({ barberia, buscar, pagina, mas }: PropsPagina) {
  const [lista, reintentar] = useRecurso<ListaClientes>(
    `/barberias/${barberia.id}/clientes?buscar=${encodeURIComponent(buscar)}&pagina=${pagina}`,
  );
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  if (lista.estado === 'cargando') return <Cargando />;
  const { clientes, hay_mas } = lista.datos;
  if (clientes.length === 0 && pagina === 1) {
    return buscar ? (
      <p className="text-suave">Ningún cliente coincide con «{buscar}». Prueba con el celular.</p>
    ) : (
      <div className="space-y-1 rounded-2xl border-2 border-borde bg-superficie p-4">
        <p className="font-bold">Todavía no hay clientes.</p>
        <p className="text-suave">
          La ficha se crea sola cuando alguien reserva o cuando agendas con su celular.
        </p>
      </div>
    );
  }
  return (
    <>
      <ul className="border-t-2 border-borde">
        {clientes.map((c: ClienteFila) => (
          <Renglon key={c.id} a={`/b/${barberia.slug}/clientes/${c.id}`}>
            <Titulo>
              {c.nombre} {c.apellido}
            </Titulo>
            <span className="text-sm text-suave">
              {celularLegible(c.celular)} ·{' '}
              {c.ultima_visita ? `vino el ${diaLargo(c.ultima_visita)}` : 'todavía sin visitas'}
            </span>
          </Renglon>
        ))}
      </ul>
      {hay_mas && mas && (
        <button type="button" className="boton w-full" onClick={mas}>
          Ver más clientes
        </button>
      )}
    </>
  );
}
```

El texto del renglón debe quedar en un solo nodo para la prueba: armar la cadena en una constante y pintarla (`{detalle}`). 

En `App.tsx`, con las demás rutas del panel:

```tsx
          <Route
            path="/b/:slug/clientes"
            element={
              <Protegida>
                <Clientes />
              </Protegida>
            }
          />
```

En `Panel.tsx`, dentro de `DelDueno`, como primer renglón de la lista donde está `filaPermisos` (importar `Users` si no está):

```tsx
<Renglon a={`/b/${slug}/clientes`} inicio={<Users aria-hidden className={ICONO} />}>
  <Titulo>Clientes</Titulo>
  <span className="text-sm text-suave">Fichas, gustos e historial</span>
</Renglon>
```

Si el icono `Users` ya lo usa «Barberos», usar `Contact`.

- [ ] **Step 4:** Run: `npx vitest run src/features/clientes src/features/panel` → pasa. `npm run lint && npm run build` → sin errores.
- [ ] **Step 5: Commit** `feat(clientes): lista y buscador`

---

### Task 7: Ficha, nota y anonimizar

**Files:**
- Create: `web/src/features/clientes/Ficha.tsx`, `web/src/features/clientes/NotaGustos.tsx`, `web/src/features/clientes/Ficha.test.tsx`
- Modify: `web/src/App.tsx`, `web/src/componentes/Mensaje.tsx`, `web/src/features/agenda/Agenda.tsx`

**Interfaces:**
- Consumes: `diaLargo`, `celularLegible`, `enlaceE164`, `InsigniaCita`, `Hoja`, `Tostada`.
- Produces: `<NotaGustos ruta nota nombre pedirNota guardada enHoja />`, con `ruta: string` (PUT), `nota: NotaCliente`, `pedirNota: () => Promise<NotaCliente>`, `guardada: (n: NotaCliente) => void`, `enHoja?: boolean` (el editor abre en su propia hoja); `<Ficha/>` en `/b/:slug/clientes/:clid`.

- [ ] **Step 1: Prueba que falla**

```tsx
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const NOTA = { con_ficha: true, texto: 'Tijera arriba.', autor: 'Santiago', cambiada: '2026-12-12' };
const CITA = {
  id: 'c1',
  barbero_id: 'b1',
  fecha: '2026-12-12',
  hora: '15:00',
  servicio: 'Corte',
  barbero: 'Santiago',
  precio: 20000,
  estado: 'completada',
  por_venir: false,
};
const FICHA = {
  id: 'k1',
  nombre: 'Camila',
  apellido: 'Rojas',
  celular: '+573001234567',
  nota: NOTA,
  resumen: {
    barbero: 'Santiago',
    servicio: 'Corte',
    ultima_visita: '2026-12-12',
    inasistencias: 1,
  },
  citas: [CITA],
};
const RUTA = '/v1/barberias/1/clientes/k1';

function api(ficha: unknown, extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    [RUTA]: [200, ficha],
    ...extra,
  });
}
const abrir = () => montar('/b/el-corte/clientes/k1', authFalsa(ANA));

test('muestra la nota, el resumen y el historial', async () => {
  api(FICHA);
  abrir();

  await screen.findByRole('heading', { name: 'Camila Rojas' });
  expect(screen.getByText('Tijera arriba.')).toBeTruthy();
  expect(screen.getByText('La cambió Santiago el 12 de diciembre')).toBeTruthy();
  expect(screen.getByText('1 vez')).toBeTruthy();
  expect(screen.getByText('Atendida')).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Escribir por WhatsApp' }).getAttribute('href')).toContain(
    'wa.me/573001234567',
  );
});

test('si la nota cambió, muestra la nueva y no la pisa', async () => {
  api(FICHA, { [`PUT ${RUTA}/nota`]: [409, { codigo: 'nota_cambio' }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar nota' }));
  const hoja = within(screen.getByRole('dialog'));
  fireEvent.change(hoja.getByLabelText('Nota'), { target: { value: 'Otra cosa' } });
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar nota' }));

  await hoja.findByText(/Alguien cambió la nota mientras escribías/);
  expect((hoja.getByLabelText('Nota') as HTMLTextAreaElement).value).toBe('Tijera arriba.');
});

test('con una cita por venir no deja anonimizar', async () => {
  const fetchFalso = api({ ...FICHA, citas: [{ ...CITA, estado: 'confirmada', por_venir: true }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Anonimizar cliente' }));

  expect(screen.getByRole('heading', { name: 'Primero resuelve sus citas' })).toBeTruthy();
  expect(fetchFalso.mock.calls.every(([, o]) => o?.method !== 'DELETE')).toBe(true);
});

test('anonimizar pide confirmación y lo dice al terminar', async () => {
  api(FICHA, { [`DELETE ${RUTA}`]: [200, { anonimizado: true }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Anonimizar cliente' }));
  fireEvent.click(screen.getByRole('button', { name: 'Sí, anonimizar' }));

  await screen.findByRole('heading', { name: 'Cliente anonimizado' });
});
```

Fijar la fecha como en la Task 6. `HTMLDialogElement.showModal` en jsdom ya lo resuelve la configuración de pruebas existente (las hojas de la agenda se prueban así).

- [ ] **Step 2:** Run: `npx vitest run src/features/clientes/Ficha` → FAIL.

- [ ] **Step 3:** En `Mensaje.tsx`, en `CODIGOS`:

```ts
  nota_cambio: 'Alguien cambió la nota mientras escribías. Esta es la nueva; vuelve a hacer tu cambio.',
  cliente_con_citas: 'Tiene citas por venir. Cancélalas o espera a que pasen.',
```

`NotaGustos.tsx`:

```tsx
import { useRef, useState } from 'react';
import { claveNueva } from '../../api/clave';
import type { NotaCliente } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { diaLargo } from './textos';

interface Props {
  ruta: string;
  nota: NotaCliente;
  nombre: string;
  pedirNota: () => Promise<NotaCliente>;
  guardada: (nota: NotaCliente) => void;
  /** En la ficha el editor sube en su hoja; dentro de la hoja de una cita va ahí mismo. */
  enHoja?: boolean;
}

export function NotaGustos({ ruta, nota, nombre, pedirNota, guardada, enHoja }: Props) {
  const [vista, setVista] = useState(nota);
  const [texto, setTexto] = useState<string | null>(null);
  const { enviar, enviando, error, olvidar } = useEnvio();
  const clave = useRef('');

  const cerrar = () => {
    olvidar();
    setTexto(null);
  };

  async function guardar() {
    clave.current ||= claveNueva();
    const quedo = await enviar<NotaCliente>(
      ruta,
      {
        metodo: 'PUT',
        cuerpo: { vista: vista.texto, nota: texto },
        cabeceras: { 'Idempotency-Key': clave.current },
      },
      (fallo) => {
        if (fallo.codigo === 'sin_conexion') return;
        clave.current = '';
        if (fallo.codigo !== 'nota_cambio') return;
        void pedirNota().then((nueva) => {
          setVista(nueva);
          setTexto(nueva.texto);
        });
      },
    );
    if (!quedo) return;
    clave.current = '';
    setVista(quedo);
    setTexto(null);
    guardada(quedo);
  }

  const editor = texto !== null && (
    <div className="space-y-3">
      <Mensaje error={error} />
      <label className="block space-y-1 font-bold">
        Nota
        <textarea
          className="campo w-full font-normal"
          rows={4}
          maxLength={300}
          value={texto}
          onChange={(e) => {
            clave.current = '';
            setTexto(e.target.value);
          }}
        />
      </label>
      <p className="text-sm text-suave">
        Solo gustos del corte. No anotes datos de salud ni opiniones sobre la persona.
      </p>
      <button
        type="button"
        className="boton-principal w-full"
        disabled={enviando}
        onClick={() => void guardar()}
      >
        Guardar nota
      </button>
      <button type="button" className="boton w-full" onClick={cerrar}>
        Cerrar
      </button>
    </div>
  );

  return (
    <section className="space-y-3 border-t-2 border-borde pt-4">
      <h2 className="text-xl">Gustos</h2>
      {!enHoja && editor ? (
        editor
      ) : (
        <>
          {vista.texto ? (
            <>
              <p className="rounded-2xl rounded-bl-sm border-2 border-borde bg-superficie p-3 break-words whitespace-pre-wrap">
                {vista.texto}
              </p>
              {vista.cambiada && (
                <p className="text-sm text-suave">
                  La cambió {vista.autor ?? 'el dueño'} el {diaLargo(vista.cambiada)}
                </p>
              )}
            </>
          ) : (
            <p className="text-suave">Nada anotado todavía.</p>
          )}
          <button type="button" className="boton w-full" onClick={() => setTexto(vista.texto)}>
            {vista.texto ? 'Editar nota' : 'Anotar gustos'}
          </button>
        </>
      )}
      {enHoja && editor && (
        <Hoja titulo={`Gustos de ${nombre}`} cerrar={cerrar}>
          <h2 className="text-xl">Gustos de {nombre}</h2>
          {editor}
        </Hoja>
      )}
    </section>
  );
}
```

El párrafo «La cambió…» debe ser un solo texto para la prueba: armarlo en una plantilla.

`Ficha.tsx`:

```tsx
import { useRef, useState } from 'react';
import { useParams } from 'react-router';
import { claveNueva } from '../../api/clave';
import { pedir } from '../../api/cliente';
import type { CitaCliente, FichaCliente, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Volver } from '../../componentes/Volver';
import { useSesion } from '../../sesion/contexto';
import { InsigniaCita } from '../agenda/InsigniaCita';
import { celularLegible } from '../agenda/textos';
import { hora12 } from '../horario/horas';
import { ConBarberia } from '../panel/ConBarberia';
import { pesos } from '../reserva/textos';
import { NotaGustos } from './NotaGustos';
import { diaLargo } from './textos';

export function Ficha() {
  return <ConBarberia>{(barberia) => <DeCliente barberia={barberia} />}</ConBarberia>;
}

function Citas({ barberia, citas }: { barberia: PanelBarberia; citas: CitaCliente[] }) {
  return (
    <ul className="border-t-2 border-borde">
      {citas.map((c) => (
        <Renglon
          key={c.id}
          a={`/b/${barberia.slug}/panel?fecha=${c.fecha}`}
          state={{ cita: c.id, barbero: c.barbero_id }}
        >
          <Titulo>
            {diaLargo(c.fecha)}
            {c.por_venir && `, ${hora12(c.hora)}`}
          </Titulo>
          <span className="block text-sm text-suave">
            {c.servicio} · {c.barbero} · {pesos(c.precio, barberia.moneda)}
          </span>
          <InsigniaCita estado={c.estado} />
        </Renglon>
      ))}
    </ul>
  );
}

function DeCliente({ barberia }: { barberia: PanelBarberia }) {
  const { clid } = useParams();
  const { auth } = useSesion();
  const ruta = `/barberias/${barberia.id}/clientes/${clid}`;
  const [ficha, reintentar, recargar] = useRecurso<FichaCliente>(ruta);
  const [pidiendo, setPidiendo] = useState(false);
  const [hecho, setHecho] = useState(false);
  const { enviar, enviando, error, olvidar } = useEnvio();
  const clave = useRef('');
  const volver = <Volver a={`/b/${barberia.slug}/clientes`}>Clientes</Volver>;

  if (hecho) {
    return (
      <section className="space-y-4">
        {volver}
        <h1 className="text-2xl">Cliente anonimizado</h1>
        <p className="text-suave">
          Sus citas quedaron sin nombre. Los respaldos cifrados conservan sus datos hasta 12 meses.
        </p>
      </section>
    );
  }
  if (ficha.estado === 'error') {
    return <AvisoError codigo={ficha.codigo} reintentar={reintentar} />;
  }
  if (ficha.estado === 'cargando') return <Cargando />;

  const c = ficha.datos;
  const porVenir = c.citas.filter((x) => x.por_venir).reverse();
  const historial = c.citas.filter((x) => !x.por_venir);
  const nombre = `${c.nombre} ${c.apellido}`.trim();
  const { resumen } = c;
  const datos: [string, string][] = [
    ...(resumen.barbero ? ([['Suele ir con', resumen.barbero]] as [string, string][]) : []),
    ...(resumen.servicio ? ([['Suele pedir', resumen.servicio]] as [string, string][]) : []),
    ...(resumen.ultima_visita
      ? ([['Última visita', diaLargo(resumen.ultima_visita)]] as [string, string][])
      : []),
    ...(resumen.inasistencias
      ? ([
          ['No asistió', `${resumen.inasistencias} ${resumen.inasistencias === 1 ? 'vez' : 'veces'}`],
        ] as [string, string][])
      : []),
  ];
  const cerrar = () => {
    olvidar();
    setPidiendo(false);
    clave.current = '';
  };

  async function anonimizar() {
    clave.current ||= claveNueva();
    const quedo = await enviar(
      ruta,
      { metodo: 'DELETE', cabeceras: { 'Idempotency-Key': clave.current } },
      (fallo) => fallo.codigo === 'cliente_con_citas' && recargar(),
    );
    if (quedo) setHecho(true);
  }

  return (
    <section className="space-y-4">
      {volver}
      <div>
        <h1 className="text-2xl break-words">{nombre}</h1>
        <p className="text-suave">{celularLegible(c.celular)}</p>
      </div>
      <a
        className="boton w-full"
        href={enlaceE164(c.celular.replace(/\D/g, ''), `Hola, ${c.nombre}.`)}
        target="_blank"
        rel="noopener noreferrer"
      >
        Escribir por WhatsApp
      </a>
      <NotaGustos
        key={c.id}
        enHoja
        ruta={`${ruta}/nota`}
        nota={c.nota}
        nombre={c.nombre}
        pedirNota={async () => (await pedir<FichaCliente>(ruta, await auth.token())).nota}
        guardada={recargar}
      />
      <section className="space-y-2 border-t-2 border-borde pt-4">
        <h2 className="text-xl">Resumen</h2>
        {!resumen.ultima_visita && <p className="text-suave">Todavía no hay visitas.</p>}
        <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1.5">
          {datos.map(([titulo, valor]) => (
            <div key={titulo} className="col-span-2 grid grid-cols-subgrid">
              <dt className="text-suave">{titulo}</dt>
              <dd className="text-right font-bold break-words">{valor}</dd>
            </div>
          ))}
        </dl>
      </section>
      {porVenir.length > 0 && (
        <section className="space-y-2 pt-2">
          <h2 className="text-xl">Citas por venir</h2>
          <Citas barberia={barberia} citas={porVenir} />
        </section>
      )}
      {historial.length > 0 && (
        <section className="space-y-2 pt-2">
          <h2 className="text-xl">Historial</h2>
          <Citas barberia={barberia} citas={historial} />
        </section>
      )}
      <section className="space-y-3 border-t-2 border-borde pt-4">
        <h2 className="text-xl">Datos del cliente</h2>
        <p className="text-suave">Si pide que borres sus datos, anonimízalo.</p>
        <button type="button" className="boton boton-peligro w-full" onClick={() => setPidiendo(true)}>
          Anonimizar cliente
        </button>
      </section>
      {pidiendo && porVenir.length > 0 && (
        <Hoja titulo="Primero resuelve sus citas" cerrar={cerrar}>
          <h2 className="text-xl">Primero resuelve sus citas</h2>
          <p>
            {c.nombre} tiene {porVenir.length === 1 ? 'una cita' : `${porVenir.length} citas`} por
            venir. Cancélalas o espera a que pasen.
          </p>
          <Citas barberia={barberia} citas={porVenir} />
          <button type="button" className="boton w-full" onClick={cerrar}>
            Entendido
          </button>
        </Hoja>
      )}
      {pidiendo && porVenir.length === 0 && (
        <Hoja titulo={`¿Anonimizar a ${nombre}?`} cerrar={cerrar}>
          <h2 className="text-xl">¿Anonimizar a {nombre}?</h2>
          <p>
            Se borran su nombre, su celular, su nota y los comentarios de sus citas. Las citas quedan
            sin nombre, con fecha, servicio y valor.
          </p>
          <p className="font-bold">No se puede deshacer.</p>
          <Mensaje error={error} />
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => void anonimizar()}
          >
            Sí, anonimizar
          </button>
          <button type="button" data-foco className="boton w-full" onClick={cerrar}>
            No, conservarlo
          </button>
        </Hoja>
      )}
    </section>
  );
}
```

`Renglon` necesita reenviar `state`: en `componentes/Renglon.tsx` agregar la prop opcional `state?: unknown` y pasarla a `<Link to={a} state={state}>`.

En `App.tsx`, la ruta `/b/:slug/clientes/:clid` con `<Ficha />`, igual que la de la lista.

En `Agenda.tsx`, agregar `cita?: string;` a la interfaz `Llegada` y abrir esa cita al llegar:

```tsx
const [abierta, setAbierta] = useState<{ id: string; cancelando: boolean } | null>(
  llegada?.cita ? { id: llegada.cita, cancelando: false } : null,
);
```

(Ajustar la declaración existente de `abierta`; `llegada` debe declararse antes.)

- [ ] **Step 4:** Run: `npx vitest run` → todo pasa. `npm run lint && npm run build`.
- [ ] **Step 5: Commit** `feat(clientes): ficha, nota de gustos y anonimizar`

---

### Task 8: La nota en la cita

**Files:**
- Create: `web/src/features/clientes/NotaDeCita.tsx`
- Modify: `web/src/features/agenda/HojaCita.tsx`, `web/src/features/agenda/Agenda.tsx`
- Test: `web/src/features/agenda/Agenda.test.tsx`

**Interfaces:**
- Consumes: `NotaGustos`; `GET/PUT /barberias/{id}/citas/{cita}/nota`.
- Produces: `<NotaDeCita barberia={id} cita={id} nombre />`; `HojaCita` gana la prop `gustos?: ReactNode`.

- [ ] **Step 1: Prueba que falla.** En `Agenda.test.tsx`, reutilizando su función que monta la agenda con una cita y su `apiFalsa`, agregar a las respuestas `'/v1/barberias/1/citas/c1/nota': [200, { con_ficha: true, texto: 'Máquina 2 a los lados.', autor: null, cambiada: '2026-12-12' }]` (con el `id` de la cita que use ese archivo), abrir la hoja como lo hacen sus demás pruebas y comprobar:

```tsx
const hoja = within(screen.getByRole('dialog'));
await hoja.findByText('Máquina 2 a los lados.');
expect(hoja.getByRole('button', { name: 'Editar nota' })).toBeTruthy();
```

- [ ] **Step 2:** Run: `npx vitest run src/features/agenda/Agenda` → FAIL.

- [ ] **Step 3:** `NotaDeCita.tsx`:

```tsx
import { pedir } from '../../api/cliente';
import type { NotaCliente } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { useSesion } from '../../sesion/contexto';
import { NotaGustos } from './NotaGustos';

/** Los gustos del cliente, en la hoja de su cita. Sin ficha no se muestra nada. */
export function NotaDeCita({
  barberia,
  cita,
  nombre,
}: {
  barberia: string;
  cita: string;
  nombre: string;
}) {
  const { auth } = useSesion();
  const ruta = `/barberias/${barberia}/citas/${cita}/nota`;
  const [nota] = useRecurso<NotaCliente>(ruta);
  if (nota.estado !== 'listo' || !nota.datos.con_ficha) return null;
  return (
    <NotaGustos
      ruta={ruta}
      nota={nota.datos}
      nombre={nombre}
      pedirNota={async () => pedir<NotaCliente>(ruta, await auth.token())}
      guardada={() => {}}
    />
  );
}
```

En `HojaCita.tsx`: prop `gustos?: ReactNode;` (importar `type ReactNode`), y pintar `{props.gustos}` justo después del `</dl>`.
En `Agenda.tsx`, al pintar `<HojaCita>`: `gustos={<NotaDeCita key={cita.id} barberia={barberia.id} cita={cita.id} nombre={cita.nombre} />}`.

- [ ] **Step 4:** Run: `npx vitest run` → todo pasa. `npm run lint && npm run build`.
- [ ] **Step 5: Commit** `feat(agenda): los gustos del cliente en su cita`

---

### Task 9: Pantallas, revisión y cierre

**Files:**
- Modify: `web/e2e/datos.ts`, `web/e2e/pantallas.spec.ts`, `docs/superpowers/specs/2026-12-25-plan-maestro-design.md`

- [ ] **Step 1:** En `e2e/datos.ts`, en las respuestas, agregar `'/v1/barberias/1/clientes?buscar=&pagina=1'` (tres clientes, uno de nombre largo y `hay_mas: true`), `'/v1/barberias/1/clientes/k1'` (la ficha de la prueba de la Task 7, con una cita por venir) y la nota de la cita que abre `abrirCita`. En `pantallas.spec.ts`, junto a `${B}/mas`:

```ts
  { ruta: `${B}/clientes` },
  { ruta: `${B}/clientes/k1` },
  {
    ruta: `${B}/clientes/k1`,
    antes: (page: Page) => page.getByRole('button', { name: 'Anonimizar cliente' }).click(),
  },
  {
    ruta: `${B}/clientes/k1`,
    antes: (page: Page) => page.getByRole('button', { name: 'Editar nota' }).click(),
  },
```

- [ ] **Step 2:** Run: `npx playwright test pantallas` → todo pasa. Tomar capturas a 320 px de la lista, la ficha y la hoja de la cita en claro y oscuro, compararlas con el prototipo y corregir las diferencias (skills `impeccable` y `frontend-design`).

- [ ] **Step 3:** Marcar la historia en el plan maestro: cambiar `(en revisión)` de la fila 08a por nada.

- [ ] **Step 4: Verificación completa**

```bash
cd backend && cargo fmt --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked && cargo deny check
cd ../web && npm run lint && npm test && npm run build && npm audit && npx playwright test pantallas
```

Expected: todo en verde.

- [ ] **Step 5: Commit** `docs: historia 7 implementada`, subir la rama (`git push -u origin feature/spec-clientes`) y entregar título y descripción del pull request hacia `develop`; el pull request lo hace el usuario. Avisar que debe reiniciar la API (rutas y migración nuevas).

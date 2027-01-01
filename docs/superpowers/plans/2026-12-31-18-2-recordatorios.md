# Recordatorios para volver, tanda 2: «Por invitar» (spec 18)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El dueño ve a quién invitar, le escribe por WhatsApp, quita recordatorios, enciende o apaga los de su barbería y ve el resultado del mes.

**Architecture:** La base entrega las fichas autorizadas con su historial; `domain` decide quién está en la lista y por qué se bloquea el botón; un caso de uso `Invitar` (solo dueño) sobre el rol `parce_app`. La pantalla es `/b/:slug/invitar`.

**Tech Stack:** Rust (axum, sqlx, utoipa), PostgreSQL 18 (puerto 5433), React + TypeScript + Vitest.

## Global Constraints

- Lista, interruptor y medición: solo el dueño.
- Push y WhatsApp solo de lunes a viernes de 7:00 a 19:00 y sábados de 8:00 a 15:00; nunca domingos ni festivos.
- Un solo canal cada 7 días. Por WhatsApp, una vez por cada aviso (1 o 2) del ciclo, y ese aviso ya no sale por push.
- Salen de la lista 7 días después de cumplir el doble de su intervalo.
- Texto de WhatsApp, literal: `Hola, {nombre}. Te saludamos de {barbería}. Ya casi es momento de tu próximo corte y nos gustaría atenderte. Elige la hora que mejor te quede: {enlace de la barbería}` + línea en blanco + `Si prefieres no recibir estos mensajes, puedes desactivarlos aquí: {enlace de la última cita}`.
- Sin emojis: iconos SVG (lucide) o badges. Textos con tildes.
- Commits locales en `feature/version-2`, sin push ni PR. No incluir `.gitignore` ni `backend/.sqlx/`.
- `cargo` se ejecuta desde `backend/` con `CARGO_BUILD_JOBS=2`.

## Archivos

| Archivo | Responsabilidad |
|---|---|
| `backend/crates/domain/src/volver.rs` | `invitacion` y `bloqueo` |
| `backend/migrations/0030_por_invitar.sql` | Funciones del panel y borrado al anonimizar |
| `backend/crates/application/src/invitar.rs` (nuevo) | Puerto `RepositorioInvitar` y caso `Invitar` |
| `backend/crates/infrastructure/src/postgres/invitar.rs` (nuevo) | Adaptador |
| `backend/crates/api/src/invitar.rs` (nuevo) | Rutas `/v1/barberias/{id}/volver` |
| `web/src/features/invitar/PorInvitar.tsx` (nuevo) | Pantalla |

---

### Task 1: Quién está en la lista y cuándo se bloquea

**Files:** Modify `backend/crates/domain/src/volver.rs`, `backend/crates/domain/src/lib.rs`.

**Produces:** `invitacion(&Historial, Fecha) -> Option<Invitacion { ultima, intervalo, numero }>`; `bloqueo(ahora: i64, ultimo_envio: Option<i64>, whatsapp: &[u8], numero: u8) -> Option<Bloqueo>`.

- [ ] **Step 1: Pruebas** (dentro de `mod pruebas`)

```rust
    #[test]
    fn entra_la_vispera_y_sale_una_semana_despues_del_doble() {
        let h = historial(&CADA_14);
        // Última 9 de febrero, cada 14: entra el 22, sale después del 16 de marzo.
        assert_eq!(invitacion(&h, f("2027-02-21")), None);
        let i = invitacion(&h, f("2027-02-22")).unwrap();
        assert_eq!((i.ultima, i.intervalo, i.numero), (f("2027-02-09"), 14, 1));
        assert_eq!(invitacion(&h, f("2027-03-09")).unwrap().numero, 2);
        assert!(invitacion(&h, f("2027-03-16")).is_some());
        assert_eq!(invitacion(&h, f("2027-03-17")), None);
    }

    #[test]
    fn con_cita_futura_no_se_invita() {
        let mut h = historial(&CADA_14);
        h.proxima_fin = Some(en("2027-02-25", 11));
        assert_eq!(invitacion(&h, f("2027-02-23")), None);
    }

    #[test]
    fn el_boton_se_bloquea_por_enviado_reciente_u_horario() {
        let lunes = en("2027-02-22", 10);
        assert_eq!(bloqueo(lunes, None, &[], 1), None);
        assert_eq!(bloqueo(lunes, Some(lunes - 7 * DIA), &[], 1), None);
        assert_eq!(
            bloqueo(lunes, Some(lunes - DIA), &[], 1),
            Some(Bloqueo::Reciente)
        );
        assert_eq!(
            bloqueo(lunes, Some(lunes - DIA), &[1], 1),
            Some(Bloqueo::Enviado)
        );
        assert_eq!(bloqueo(lunes, Some(lunes - 30 * DIA), &[1], 2), None);
        assert_eq!(
            bloqueo(en("2027-02-21", 10), None, &[], 1),
            Some(Bloqueo::Horario)
        );
    }
```

- [ ] **Step 2:** `cargo test -q -p domain volver` → falla: `cannot find function invitacion`.

- [ ] **Step 3: Implementación** (antes de `mod pruebas`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invitacion {
    pub ultima: Fecha,
    /// Días.
    pub intervalo: i32,
    /// El aviso del ciclo que toca: 1 o 2.
    pub numero: u8,
}

/// Si el dueño puede invitarlo hoy (spec 18, §6).
pub fn invitacion(h: &Historial, hoy: Fecha) -> Option<Invitacion> {
    if h.proxima_fin.is_some() {
        return None;
    }
    let intervalo = intervalo_de_volver(&h.visitas, h.semanas)?;
    let ultima = *h.visitas.iter().max()?;
    let pasados = hoy.dias() - ultima.dias();
    if pasados < intervalo - 1 || pasados > intervalo * 2 + 7 {
        return None;
    }
    let numero = if pasados >= intervalo * 2 - 1 { 2 } else { 1 };
    Some(Invitacion {
        ultima,
        intervalo,
        numero,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bloqueo {
    /// Fuera del horario de la Ley 2300.
    Horario,
    /// Hubo un aviso hace menos de 7 días.
    Reciente,
    /// Este aviso del ciclo ya se escribió por WhatsApp.
    Enviado,
}

pub fn bloqueo(
    ahora: i64,
    ultimo_envio: Option<i64>,
    whatsapp: &[u8],
    numero: u8,
) -> Option<Bloqueo> {
    if whatsapp.contains(&numero) {
        Some(Bloqueo::Enviado)
    } else if ultimo_envio.is_some_and(|u| ahora < u + 7 * DIA) {
        Some(Bloqueo::Reciente)
    } else if siguiente_hora_de_contacto(ahora) != ahora {
        Some(Bloqueo::Horario)
    } else {
        None
    }
}
```

En `lib.rs`, añadir `Bloqueo, Invitacion, bloqueo, invitacion` al `pub use volver::…`.

- [ ] **Step 4:** `cargo test -q -p domain volver` → 13 pasan.
- [ ] **Step 5:** commit `feat: reglas de la lista Por invitar`.

---

### Task 2: La base y el adaptador

**Files:**
- Create: `backend/migrations/0030_por_invitar.sql`, `backend/crates/application/src/invitar.rs`, `backend/crates/infrastructure/src/postgres/invitar.rs`
- Modify: `application/src/lib.rs`, `infrastructure/src/postgres.rs` (`mod invitar;`)
- Test: `backend/crates/infrastructure/tests/volver.rs`

**Produces:** el trait `RepositorioInvitar` y sus tipos.

- [ ] **Step 1: Migración**

```sql
-- «Por invitar» (spec 18, tanda 2). Todo lo del panel es solo del dueño.
GRANT UPDATE (volver_activo) ON barberia TO parce_app;

CREATE FUNCTION por_invitar()
RETURNS TABLE (cliente_id uuid, nombre text, celular text, paga_hasta text, suspendida boolean,
               en_prueba boolean, semanas smallint, visitas int[], proxima_fin bigint,
               ultimo_envio bigint, whatsapp int[], cita_id uuid)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cl.id, cl.nombre, cl.celular, v.paga_hasta, v.suspendida, v.en_prueba, v.semanas,
    v.visitas, v.proxima_fin, v.ultimo_envio,
    ARRAY(SELECT e.numero::int FROM envio_volver e
          WHERE e.cliente_id = cl.id AND e.canal = 'whatsapp'
            AND e.ultima = date '1970-01-01' + v.visitas[cardinality(v.visitas)]),
    (SELECT c.id FROM cita c
     WHERE c.cliente_id = cl.id AND c.barberia_id = cl.barberia_id
     ORDER BY lower(c.periodo) DESC LIMIT 1)
  FROM cliente cl CROSS JOIN LATERAL volver_de_ficha(cl.id) v
  WHERE cl.barberia_id = ctx_barberia() AND ctx_dueno() AND v.activo
  ORDER BY cl.nombre, cl.id;
$$;

CREATE FUNCTION anotar_whatsapp_volver(p_cliente uuid, p_ultima int, p_numero smallint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  INSERT INTO envio_volver (barberia_id, cliente_id, canal, ultima, numero)
  SELECT barberia_id, id, 'whatsapp', date '1970-01-01' + p_ultima, p_numero FROM cliente
  WHERE id = p_cliente AND barberia_id = ctx_barberia() AND ctx_dueno()
  ON CONFLICT DO NOTHING;
$$;

CREATE FUNCTION apagar_volver(p_cliente uuid) RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  WITH hecho AS (
    UPDATE cliente SET volver = false, volver_por = ctx_usuario(), volver_en = now()
    WHERE id = p_cliente AND barberia_id = ctx_barberia() AND ctx_dueno()
    RETURNING 1)
  SELECT EXISTS (SELECT 1 FROM hecho);
$$;

-- Avisos del mes y cuántos reservaron en los 3 días siguientes.
CREATE FUNCTION volver_del_mes() RETURNS TABLE (avisos bigint, reservaron bigint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*), count(*) FILTER (WHERE EXISTS (
    SELECT 1 FROM cita c
    WHERE c.cliente_id = e.cliente_id AND c.barberia_id = e.barberia_id
      AND c.creada_en > e.enviado_en AND c.creada_en <= e.enviado_en + interval '3 days'))
  FROM envio_volver e JOIN barberia n ON n.id = e.barberia_id
  WHERE e.barberia_id = ctx_barberia() AND ctx_dueno()
    AND date_trunc('month', e.enviado_en AT TIME ZONE n.zona_horaria)
      = date_trunc('month', now() AT TIME ZONE n.zona_horaria);
$$;

REVOKE ALL ON FUNCTION por_invitar(), anotar_whatsapp_volver(uuid, int, smallint),
  apagar_volver(uuid), volver_del_mes() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION por_invitar(), anotar_whatsapp_volver(uuid, int, smallint),
  apagar_volver(uuid), volver_del_mes() TO parce_app;

-- Anonimizar también borra los dispositivos de sus citas.
CREATE FUNCTION cita_anonima_sin_avisos() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM suscripcion_aviso WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_anonima_olvida_avisos AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION cita_anonima_sin_avisos();
```

Aplicar: `sqlx migrate run` (las consultas `query!` se comprueban contra la base local).

- [ ] **Step 2: Puerto** en `application/src/invitar.rs` y `mod invitar; pub use invitar::*;` en `lib.rs`

```rust
//! «Por invitar» (spec 18, §6): solo el dueño.

use async_trait::async_trait;
use domain::{Fecha, Historial};
use uuid::Uuid;

use crate::{ErrorRepositorio, Miembro};

#[derive(Debug, Clone)]
pub struct Invitable {
    pub cliente: Uuid,
    pub nombre: String,
    pub celular: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub historial: Historial,
    /// Los avisos ya escritos por WhatsApp en este ciclo.
    pub whatsapp: Vec<u8>,
    /// La cita más reciente: de ahí sale el enlace para darse de baja.
    pub cita: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct DatosDeInvitar {
    pub activo: bool,
    pub avisos_mes: i64,
    pub reservaron_mes: i64,
    pub clientes: Vec<Invitable>,
}

#[async_trait]
pub trait RepositorioInvitar: Send + Sync {
    async fn datos(&self, m: &Miembro) -> Result<DatosDeInvitar, ErrorRepositorio>;
    async fn encender(&self, m: &Miembro, si: bool) -> Result<(), ErrorRepositorio>;
    async fn anotar_whatsapp(
        &self,
        m: &Miembro,
        cliente: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio>;
    /// `false`: no existe.
    async fn apagar(&self, m: &Miembro, cliente: Uuid) -> Result<bool, ErrorRepositorio>;
}
```

- [ ] **Step 3: Prueba del adaptador** (añadir a `infrastructure/tests/volver.rs`; `preparar` ya deja tres visitas)

```rust
fn miembro(c: &Caso) -> Miembro {
    Miembro {
        usuario_id: Uuid::nil(),
        barberia_id: c.barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2027-01-04").unwrap(),
        minuto: 600,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_ve_escribe_y_apaga(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let c = preparar(opciones.clone()).await;
    let app = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let panel = RepositorioPostgres::new(app);
    let m = miembro(&c);
    c.repo
        .guardar_permiso(c.barberia, c.cita, true, None)
        .await
        .unwrap();
    let usuario = id(
        &c.dueno,
        "INSERT INTO usuario (firebase_uid, correo) VALUES ('u', 'a@b.co') RETURNING id".into(),
    )
    .await;
    let m = Miembro { usuario_id: usuario, ..m };

    let d = panel.datos(&m).await.unwrap();
    assert!(d.activo);
    assert_eq!(d.clientes.len(), 1);
    assert_eq!(d.clientes[0].celular, "+573000000001");
    assert_eq!(d.clientes[0].cita, Some(c.cita));
    let ultima = *d.clientes[0].historial.visitas.iter().max().unwrap();

    panel.anotar_whatsapp(&m, c.cliente, ultima, 1).await.unwrap();
    let d = panel.datos(&m).await.unwrap();
    assert_eq!(d.clientes[0].whatsapp, vec![1]);
    assert_eq!((d.avisos_mes, d.reservaron_mes), (1, 0));

    // El barbero no ve nada.
    let barbero = Miembro { rol: Rol::Barbero, ..m.clone() };
    assert!(panel.datos(&barbero).await.unwrap().clientes.is_empty());

    panel.encender(&m, false).await.unwrap();
    let d = panel.datos(&m).await.unwrap();
    assert!(!d.activo && d.clientes.is_empty());
    panel.encender(&m, true).await.unwrap();

    assert!(panel.apagar(&m, c.cliente).await.unwrap());
    assert!(panel.datos(&m).await.unwrap().clientes.is_empty());
}
```

Importar arriba `Miembro, RepositorioInvitar, Rol`, `domain::Fecha` y `RepositorioPostgres`. Si el usuario, las columnas de `usuario` o la clave local de `parce_app` difieren, copiar los de `api/tests/clientes.rs`. En `los_envios_y_los_dispositivos`, quitar del borrado final nada: el nuevo disparador deja las suscripciones en 0 igual.

- [ ] **Step 4:** `cargo test -q -p infrastructure --test volver` → falla al compilar (falta la implementación).

- [ ] **Step 5: Adaptador** `infrastructure/src/postgres/invitar.rs`

```rust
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
```

- [ ] **Step 6:** `cargo test -q -p infrastructure --test volver` → 4 pasan.
- [ ] **Step 7:** commit `feat: la base entrega la lista Por invitar`.

---

### Task 3: Caso de uso y API

**Files:**
- Modify: `application/src/invitar.rs`, `api/src/lib.rs`, `api/src/main.rs`, `api/src/openapi.rs`, `backend/openapi.json`
- Create: `api/src/invitar.rs`
- Test: `api/tests/volver.rs` (nuevo)

**Consumes:** `invitacion`, `bloqueo`, `RepositorioInvitar`, `Volver::planear(barberia, cliente)`, `FirmaDeEnlaces::codigo`.

**Produces** (las cuatro responden `200 InvitarRespuesta`):

| Ruta | Hace |
|---|---|
| `GET /v1/barberias/{id}/volver` | La lista |
| `PUT /v1/barberias/{id}/volver` `{activo}` | Enciende o apaga |
| `POST /v1/barberias/{id}/volver/{cliente}` | Anota el WhatsApp |
| `DELETE /v1/barberias/{id}/volver/{cliente}` | Quita los recordatorios |

- [ ] **Step 1: Prueba de API** `api/tests/volver.rs`. Copiar de `api/tests/clientes.rs` el `Verificador`, `id` y el envío de peticiones con token; la app se arma con `api::invitar(Arc::new(caso))`. Sembrar una barbería con dueño (`ana@b.co`) y barbero (`santi@b.co`), un cliente con `volver = true` y tres citas completadas hace 42, 28 y 14 días. Casos:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_dueno(_g: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, _) = p.pedir(Method::GET, SANTI, "", None).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn lista_apaga_y_quita(_g: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, r) = p.pedir(Method::GET, ANA, "", None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(r["clientes"][0]["nombre"], "Mateo");
    assert_eq!(r["clientes"][0]["cada_dias"], 14);
    assert!(r["clientes"][0]["codigo"].is_string());

    let (_, r) = p.pedir(Method::PUT, ANA, "", Some(json!({"activo": false}))).await;
    assert_eq!(r["activo"], false);
    assert_eq!(r["clientes"], json!([]));
    p.pedir(Method::PUT, ANA, "", Some(json!({"activo": true}))).await;

    let (_, r) = p.pedir(Method::DELETE, ANA, &format!("/{}", p.cliente), None).await;
    assert_eq!(r["clientes"], json!([]));
    let (estado, _) = p.pedir(Method::DELETE, ANA, &format!("/{}", Uuid::new_v4()), None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}
```

`p.pedir(metodo, token, cola, cuerpo)` arma `/v1/barberias/{p.barberia}/volver{cola}`. El WhatsApp depende de la hora real: su regla queda probada en `domain` (Task 1) y en el adaptador (Task 2).

- [ ] **Step 2:** `cargo test -q -p api --test volver` → falla al compilar.

- [ ] **Step 3: Caso de uso** (añadir a `application/src/invitar.rs`)

```rust
pub struct PorInvitar {
    pub cliente: Uuid,
    pub nombre: String,
    pub celular: String,
    pub ultima_visita: Fecha,
    pub cada_dias: i32,
    pub bloqueo: Option<Bloqueo>,
    /// El del enlace de su última cita.
    pub codigo: Option<String>,
}

pub struct Lista {
    pub activo: bool,
    pub avisos_mes: i64,
    pub reservaron_mes: i64,
    pub clientes: Vec<PorInvitar>,
}

pub struct Invitar {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioInvitar>,
    volver: Arc<Volver>,
    firma: Arc<dyn FirmaDeEnlaces>,
    reloj: Arc<dyn Reloj>,
}

impl Invitar {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioInvitar>,
        volver: Arc<Volver>,
        firma: Arc<dyn FirmaDeEnlaces>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            volver,
            firma,
            reloj,
        }
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    /// La lista con lo que cada uno necesita para anotarse un WhatsApp.
    async fn armar(&self, m: &Miembro) -> Result<(Lista, Vec<(Uuid, Invitacion)>), ErrorAcceso> {
        let d = self.repositorio.datos(m).await?;
        let ahora = self.reloj.segundos();
        let mut clientes = Vec::new();
        let mut toca = Vec::new();
        for c in d.clientes {
            // Si no recibe reservas, no se invita a una página que no las toma.
            if !EstadoBarberia::calcular(m.hoy, c.paga_hasta, c.suspendida, c.en_prueba)
                .recibe_reservas()
            {
                continue;
            }
            let Some(i) = invitacion(&c.historial, m.hoy) else {
                continue;
            };
            toca.push((c.cliente, i));
            clientes.push(PorInvitar {
                cliente: c.cliente,
                nombre: c.nombre,
                celular: c.celular,
                ultima_visita: i.ultima,
                cada_dias: i.intervalo,
                bloqueo: bloqueo(ahora, c.historial.ultimo_envio, &c.whatsapp, i.numero),
                codigo: c.cita.map(|cita| self.firma.codigo(m.barberia_id, cita)),
            });
        }
        let lista = Lista {
            activo: d.activo,
            avisos_mes: d.avisos_mes,
            reservaron_mes: d.reservaron_mes,
            clientes,
        };
        Ok((lista, toca))
    }

    pub async fn lista(&self, token: &str, barberia: Uuid) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.armar(&m).await?.0)
    }

    pub async fn encender(
        &self,
        token: &str,
        barberia: Uuid,
        si: bool,
    ) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        self.repositorio.encender(&m, si).await?;
        if si {
            // Mientras estuvo apagado, las tareas vencieron sin reprogramarse.
            for c in self.repositorio.datos(&m).await?.clientes {
                if let Err(e) = self.volver.planear(barberia, c.cliente).await {
                    eprintln!("No se pudo programar el recordatorio para volver: {e}");
                }
            }
        }
        Ok(self.armar(&m).await?.0)
    }

    pub async fn escribir(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let (lista, toca) = self.armar(&m).await?;
        let (Some(c), Some((_, i))) = (
            lista.clientes.iter().find(|c| c.cliente == cliente),
            toca.iter().find(|(id, _)| *id == cliente),
        ) else {
            return Err(ErrorAcceso::NoEncontrada);
        };
        if c.bloqueo.is_some() {
            return Err(ErrorAcceso::DatoNoValido("envio"));
        }
        self.repositorio
            .anotar_whatsapp(&m, cliente, i.ultima, i.numero)
            .await?;
        Ok(self.armar(&m).await?.0)
    }

    pub async fn quitar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        if !self.repositorio.apagar(&m, cliente).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(self.armar(&m).await?.0)
    }
}
```

Imports: `std::sync::Arc`, `domain::{Bloqueo, EstadoBarberia, Invitacion, bloqueo, invitacion}`, `crate::{ErrorAcceso, FirmaDeEnlaces, Identidades, Reloj, Rol, Volver}`.

- [ ] **Step 4: Rutas** `api/src/invitar.rs`

```rust
//! «Por invitar» (spec 18).

use std::sync::Arc;

use application::{Invitar, Lista};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use domain::Bloqueo;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Serialize, ToSchema)]
pub struct PorInvitarDato {
    id: Uuid,
    nombre: String,
    celular: String,
    ultima_visita: String,
    cada_dias: i32,
    /// `horario`, `reciente` o `enviado`.
    bloqueo: Option<&'static str>,
    codigo: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct InvitarRespuesta {
    activo: bool,
    avisos_mes: i64,
    reservaron_mes: i64,
    clientes: Vec<PorInvitarDato>,
}

#[derive(Deserialize, ToSchema)]
pub struct InvitarPeticion {
    activo: bool,
}

impl From<Lista> for InvitarRespuesta {
    fn from(l: Lista) -> Self {
        Self {
            activo: l.activo,
            avisos_mes: l.avisos_mes,
            reservaron_mes: l.reservaron_mes,
            clientes: l
                .clientes
                .into_iter()
                .map(|c| PorInvitarDato {
                    id: c.cliente,
                    nombre: c.nombre,
                    celular: c.celular,
                    ultima_visita: c.ultima_visita.to_string(),
                    cada_dias: c.cada_dias,
                    bloqueo: c.bloqueo.map(|b| match b {
                        Bloqueo::Horario => "horario",
                        Bloqueo::Reciente => "reciente",
                        Bloqueo::Enviado => "enviado",
                    }),
                    codigo: c.codigo,
                })
                .collect(),
        }
    }
}

type Casos = State<Arc<Invitar>>;

#[utoipa::path(get, path = "/v1/barberias/{id}/volver", params(("id" = Uuid, Path)),
    responses((status = 200, body = InvitarRespuesta)))]
pub async fn lista(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.lista(&token, id).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/volver", params(("id" = Uuid, Path)),
    request_body = InvitarPeticion, responses((status = 200, body = InvitarRespuesta)))]
pub async fn encender(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<InvitarPeticion>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.encender(&token, id, p.activo).await?.into()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/volver/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = InvitarRespuesta)))]
pub async fn escribir(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.escribir(&token, id, cliente).await?.into()))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/volver/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = InvitarRespuesta)))]
pub async fn quitar(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.quitar(&token, id, cliente).await?.into()))
}

pub fn invitar(casos: Arc<Invitar>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/volver", get(lista).put(encender))
        .route(
            "/v1/barberias/{id}/volver/{cliente}",
            post(escribir).delete(quitar),
        )
        .with_state(casos)
}
```

En `lib.rs`: `mod invitar;` y `pub use invitar::invitar;`. En `openapi.rs`, añadir `invitar::lista, invitar::encender, invitar::escribir, invitar::quitar`.

- [ ] **Step 5: `main.rs`.** El `Arc<Volver>` se clona para `con_volver` y para esto:

```rust
    let invitar = Invitar::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        volver.clone(),
        firma.clone(),
        Arc::new(RelojSistema),
    );
```

Va antes de que `volver` y `firma` se muevan, y se añade `.merge(api::invitar(Arc::new(invitar)))`.

- [ ] **Step 6:** `cargo test -q -p api --test volver` pasa; `cargo test -q -p api --test contrato` indica cómo regenerar `openapi.json`; luego `cargo test -q --no-fail-fast`, `cargo clippy -q --all-targets -- -D warnings`, `cargo fmt --check`.
- [ ] **Step 7:** commit `feat: API de la lista Por invitar`.

---

### Task 4: Pantalla

**Files:**
- Create: `web/src/features/invitar/PorInvitar.tsx`, `PorInvitar.test.tsx`
- Modify: `web/src/App.tsx`, `web/src/features/panel/Panel.tsx`, `web/src/api/tipos.ts`, `web/src/api/esquema.d.ts` (`npm run api:tipos`), `docs/superpowers/pendientes.md`

- [ ] **Step 1:** `npm run api:tipos` y en `tipos.ts`, igual que los demás tipos del archivo: `export type Invitar = components['schemas']['InvitarRespuesta'];`

- [ ] **Step 2: Pruebas** `PorInvitar.test.tsx`

```tsx
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const MATEO = {
  id: 'c1',
  nombre: 'Mateo',
  celular: '+573000000001',
  ultima_visita: '2026-12-15',
  cada_dias: 14,
  bloqueo: null,
  codigo: 'abc',
};
const LISTA = { activo: true, avisos_mes: 4, reservaron_mes: 1, clientes: [MATEO] };
const RUTA = '/v1/barberias/1/volver';

const api = (extra: Parameters<typeof apiFalsa>[0] = {}) =>
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    [RUTA]: [200, LISTA],
    ...extra,
  });

const abrir = () => montar('/b/el-corte/invitar', authFalsa(ANA));

test('muestra a quién invitar y el resultado del mes', async () => {
  api();
  abrir();
  await screen.findByText('Mateo');
  screen.getByText('4 avisos este mes; 1 reservó en los 3 días siguientes.');
  screen.getByText(/Cada 14 días/);
});

test('Escribir abre WhatsApp con el texto y anota el envío', async () => {
  const falsa = api({
    [`POST ${RUTA}/c1`]: [200, { ...LISTA, clientes: [{ ...MATEO, bloqueo: 'enviado' }] }],
  });
  abrir();
  const enlace = await screen.findByRole('link', { name: 'Escribir' });
  const url = new URL(enlace.getAttribute('href')!);
  expect(url.pathname).toBe('/573000000001');
  expect(url.searchParams.get('text')).toBe(
    'Hola, Mateo. Te saludamos de El Corte. Ya casi es momento de tu próximo corte y nos ' +
      `gustaría atenderte. Elige la hora que mejor te quede: ${window.location.origin}/b/el-corte` +
      '\n\nSi prefieres no recibir estos mensajes, puedes desactivarlos aquí: ' +
      `${window.location.origin}/c#abc`,
  );
  fireEvent.click(enlace);
  await screen.findByText('Ya le escribiste.');
  expect(screen.queryByRole('link', { name: 'Escribir' })).toBeNull();
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(true);
});

test('fuera del horario el botón se bloquea y lo explica', async () => {
  api({ [RUTA]: [200, { ...LISTA, clientes: [{ ...MATEO, bloqueo: 'horario' }] }] });
  abrir();
  const boton = await screen.findByRole('button', { name: 'Escribir' });
  expect(boton.hasAttribute('disabled')).toBe(true);
  screen.getByText(/Solo se puede escribir de lunes a viernes/);
});

test('quitar recordatorios pide confirmación', async () => {
  const falsa = api({ [`DELETE ${RUTA}/c1`]: [200, { ...LISTA, clientes: [] }] });
  abrir();
  fireEvent.click(await screen.findByRole('button', { name: 'Quitar recordatorios' }));
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(false);
  fireEvent.click(screen.getByRole('button', { name: 'Sí, quitar' }));
  await screen.findByText('Nadie por invitar por ahora.');
});

test('el interruptor apaga los de la barbería', async () => {
  const falsa = api({ [`PUT ${RUTA}`]: [200, { ...LISTA, activo: false, clientes: [] }] });
  abrir();
  fireEvent.click(await screen.findByRole('switch', { name: /Recordatorios para volver/ }));
  await screen.findByText('Están apagados: no sale ningún aviso.');
  await waitFor(() => {
    const envio = falsa.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({ activo: false });
  });
});
```

- [ ] **Step 3:** `npx vitest run src/features/invitar` → falla (no existe la pantalla).

- [ ] **Step 4: Pantalla** `PorInvitar.tsx`

```tsx
import { MessageCircle } from 'lucide-react';
import { useState } from 'react';
import { Navigate } from 'react-router';
import { enlaceCita } from '../../api/enlace';
import type { Invitar, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { Interruptor } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { diaLargo } from '../clientes/textos';

type Cliente = Invitar['clientes'][number];

const MOTIVO: Record<string, string> = {
  horario:
    'Solo se puede escribir de lunes a viernes de 7:00 a. m. a 7:00 p. m. y sábados de 8:00 a. m. a 3:00 p. m., sin festivos.',
  reciente: 'Ya recibió un aviso en los últimos 7 días.',
  enviado: 'Ya le escribiste.',
};

const resumen = ({ avisos_mes: a, reservaron_mes: r }: Invitar) =>
  `${a} ${a === 1 ? 'aviso' : 'avisos'} este mes; ${r} ${r === 1 ? 'reservó' : 'reservaron'} en los 3 días siguientes.`;

const mensaje = (barberia: PanelBarberia, c: Cliente) =>
  `Hola, ${c.nombre}. Te saludamos de ${barberia.nombre}. Ya casi es momento de tu próximo corte y nos gustaría atenderte. Elige la hora que mejor te quede: ${window.location.origin}/b/${barberia.slug}` +
  (c.codigo
    ? `\n\nSi prefieres no recibir estos mensajes, puedes desactivarlos aquí: ${enlaceCita(c.codigo)}`
    : '');

export function PorInvitar() {
  return (
    <ConBarberia>
      {(barberia) =>
        barberia.rol === 'dueno' ? (
          <Traer barberia={barberia} />
        ) : (
          <Navigate to={`/b/${barberia.slug}/panel`} replace />
        )
      }
    </ConBarberia>
  );
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const [lista, reintentar] = useRecurso<Invitar>(`/barberias/${barberia.id}/volver`);
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  if (lista.estado === 'cargando') return <Cargando />;
  return <Pantalla barberia={barberia} inicial={lista.datos} />;
}

function Pantalla({ barberia, inicial }: { barberia: PanelBarberia; inicial: Invitar }) {
  const { enviar, enviando, error } = useEnvio();
  const [datos, setDatos] = useState(inicial);
  const [quitando, setQuitando] = useState<Cliente | null>(null);
  const ruta = `/barberias/${barberia.id}/volver`;

  async function mandar(cola: string, metodo: 'PUT' | 'POST' | 'DELETE', cuerpo?: unknown) {
    const nuevo = await enviar<Invitar>(ruta + cola, { metodo, cuerpo });
    if (nuevo) setDatos(nuevo);
    setQuitando(null);
  }

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">Por invitar</h1>
      <Interruptor
        titulo="Recordatorios para volver"
        ayuda="Avisa a quienes lo autorizaron cuando les toca volver."
        activo={datos.activo}
        cambiar={(activo) => void mandar('', 'PUT', { activo })}
      />
      <Mensaje error={error} />
      {datos.avisos_mes > 0 && <p className="text-suave">{resumen(datos)}</p>}
      {!datos.activo ? (
        <p>Están apagados: no sale ningún aviso.</p>
      ) : datos.clientes.length === 0 ? (
        <p>Nadie por invitar por ahora.</p>
      ) : (
        <ul className="space-y-3">
          {datos.clientes.map((c) => (
            <li key={c.id} className="tarjeta space-y-2">
              <p className="font-bold">{c.nombre}</p>
              <p className="text-sm text-suave">
                Última visita: {diaLargo(c.ultima_visita)}. Cada {c.cada_dias} días.
              </p>
              {c.bloqueo ? (
                <>
                  <button type="button" className="boton w-full" disabled>
                    <MessageCircle aria-hidden size={18} />
                    Escribir
                  </button>
                  <p className="text-sm text-suave">{MOTIVO[c.bloqueo]}</p>
                </>
              ) : (
                <a
                  className="boton boton-principal w-full"
                  href={enlaceE164(c.celular, mensaje(barberia, c))}
                  target="_blank"
                  rel="noopener noreferrer"
                  onClick={() => void mandar(`/${c.id}`, 'POST')}
                >
                  <MessageCircle aria-hidden size={18} />
                  Escribir
                </a>
              )}
              <button
                type="button"
                className="min-h-11 text-sm text-suave underline"
                onClick={() => setQuitando(c)}
              >
                Quitar recordatorios
              </button>
            </li>
          ))}
        </ul>
      )}
      {quitando && (
        <Hoja titulo={`¿Quitar los recordatorios de ${quitando.nombre}?`} cerrar={() => setQuitando(null)}>
          <h2 className="text-xl">¿Quitar los recordatorios de {quitando.nombre}?</h2>
          <p>Hazlo si te lo pidió. Solo esa persona puede volver a activarlos.</p>
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => void mandar(`/${quitando.id}`, 'DELETE')}
          >
            Sí, quitar
          </button>
          <button type="button" data-foco className="boton w-full" onClick={() => setQuitando(null)}>
            No, dejarlos
          </button>
        </Hoja>
      )}
    </section>
  );
}
```

Si `tarjeta` no es una clase del proyecto, usar la de las tarjetas de `features/mi/Barberias.tsx`.

- [ ] **Step 5:** en `App.tsx`, ruta `/b/:slug/invitar` protegida, como la de `fidelidad`. En `Panel.tsx`, junto a la baldosa de Fidelidad:

```tsx
        <Baldosa a={`/b/${slug}/invitar`} Icono={Send} titulo="Por invitar" detalle="Quién debe volver" />
```

(`Send` de `lucide-react`.)

- [ ] **Step 6:** `npm test && npm run typecheck && npm run lint` en verde.
- [ ] **Step 7: Chrome** (API en 8081 desde `backend/` con `CARGO_TARGET_DIR=target/otra`, web en 5173): entrar como dueño de «El Corte», ver la lista, la baldosa y el interruptor. Para tener a alguien en la lista, sembrar un cliente de prueba con tres citas pasadas en la base local. No pulsar «Escribir» con un número real.
- [ ] **Step 8:** en `pendientes.md`, cambiar la fila «Recordatorios para volver» a: `Spec 18 programado (tandas 1 y 2). Falta a mano: push en Android y en iPhone instalado, y el mensaje de WhatsApp desde el celular`. Commit `feat: el dueño ve Por invitar y escribe por WhatsApp`.

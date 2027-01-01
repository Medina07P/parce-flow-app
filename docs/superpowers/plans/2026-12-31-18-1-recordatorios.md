# Recordatorios para volver (spec 18, tanda 1): plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El cliente autoriza que la barbería le recuerde volver, puede fijar cada cuánto, y recibe un push cuando le toca.

**Architecture:** El cálculo (intervalo, fecha, horario y cuál aviso toca) es una función pura en `domain`. La base entrega el historial de la ficha con funciones `SECURITY DEFINER` para el rol público. Un caso de uso `Volver` mantiene **una sola tarea viva por ficha**: guarda su hora en `cliente.volver_programado` y descarta la tarea que no coincida.

**Tech Stack:** Rust (axum, sqlx, utoipa), PostgreSQL, Cloud Tasks, React, TypeScript, Vitest, Tailwind, lucide-react.

**Spec:** `docs/superpowers/specs/2026-12-31-18-recordatorios-design.md`, entrega 1 (§3, §4, §5, §7, §8, §9, §10).

## Global Constraints

- El permiso lo enciende solo el cliente; la casilla va sin marcar: «Avísame cuando me toque volver», con la ayuda «La barbería puede escribirte por notificación o WhatsApp».
- Una reserva con la casilla sin marcar no apaga un permiso anterior.
- Frecuencia elegida: de 1 a 8 semanas. En automático: mediana (hacia abajo) de los últimos 6 intervalos, con al menos 3 visitas.
- Visita: cita pasada, no cancelada ni «No asistió». Menos de 7 días entre dos cuenta como una.
- Primer aviso un día antes de la fecha; segundo al doble del intervalo; después, silencio. Pasados 7 días del segundo momento no sale nada.
- A las 10:00 de Colombia; domingo o festivo pasa al siguiente día permitido a las 10:00.
- Horario (Ley 2300): lunes a viernes 7:00 a 19:00, sábados 8:00 a 15:00. Un solo envío cada 7 días.
- Texto del push: título `{barbería}`, cuerpo «¿Agendamos tu próximo corte?». Sin datos personales.
- Una barbería sin acceso (vencida o suspendida) o con el interruptor apagado no envía nada.
- Un aviso que falla nunca impide reservar, agendar ni guardar el permiso.
- `/privacidad` y `AUTORIZACION_VERSION` pasan a `2026-12-31.5`; `/terminos` a `2026-12-31.3`.
- Fuera de esta tanda: «Por invitar», WhatsApp, el interruptor de la barbería en el panel y la medición.
- En la interfaz, iconos SVG y badges; sin emojis.
- Commits locales, sin push. Terminan con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- No incluir `.gitignore` ni `backend/.sqlx/`.
- Base local en el puerto 5433. Compilar con `CARGO_BUILD_JOBS=2`. Al agregar una migración, `touch crates/*/tests/*.rs`.

## Review cadence

Un commit por tarea. Al final, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm test`, `npm run typecheck` y `npm run lint`.

---

### Task 1: Cuándo le toca (dominio)

**Files:**
- Create: `backend/crates/domain/src/volver.rs`
- Modify: `backend/crates/domain/src/lib.rs`

**Interfaces:**
- Consumes: `domain::siguiente_hora_de_contacto(i64) -> i64`, `domain::Fecha`.
- Produces:
  - `domain::Historial { visitas: Vec<Fecha>, semanas: Option<u8>, proxima_fin: Option<i64>, enviados: Vec<u8>, ultimo_envio: Option<i64> }`
  - `domain::Paso::{Revisar(i64), Enviar { numero: u8, cuando: i64 }}` y `Paso::cuando(self) -> i64`
  - `domain::siguiente_paso(&Historial, ahora: i64) -> Option<Paso>`
  - `domain::intervalo_de_volver(visitas: &[Fecha], semanas: Option<u8>) -> Option<i32>`
  - `domain::semanas_validas(u8) -> bool`

- [ ] **Step 1: Escribir `volver.rs` solo con las pruebas y declararlo en `lib.rs`** (`mod volver;` en orden alfabético)

```rust
//! Cuándo le toca volver a un cliente (spec 18, §4 y §5).

use crate::{Fecha, siguiente_hora_de_contacto};

#[cfg(test)]
mod pruebas {
    use super::*;

    fn f(texto: &str) -> Fecha {
        Fecha::desde_iso(texto).unwrap()
    }

    /// Segundos UTC de una hora de Colombia.
    fn en(fecha: &str, hora: i64) -> i64 {
        i64::from(f(fecha).dias()) * 86_400 + (hora + 5) * 3600
    }

    fn historial(visitas: &[&str]) -> Historial {
        Historial {
            visitas: visitas.iter().map(|v| f(v)).collect(),
            ..Historial::default()
        }
    }

    const CADA_14: [&str; 3] = ["2027-01-12", "2027-01-26", "2027-02-09"];

    #[test]
    fn la_mediana_casi_no_la_mueve_un_viaje() {
        let v = ["2027-01-04", "2027-01-18", "2027-02-03", "2027-02-18", "2027-03-30"];
        assert_eq!(intervalo_de_volver(&historial(&v).visitas, None), Some(15));
    }

    #[test]
    fn hacen_falta_tres_visitas_o_una_frecuencia() {
        let dos = historial(&CADA_14[..2]).visitas;
        assert_eq!(intervalo_de_volver(&dos, None), None);
        assert_eq!(intervalo_de_volver(&dos, Some(3)), Some(21));
        assert_eq!(intervalo_de_volver(&[], Some(3)), None);
    }

    #[test]
    fn un_retoque_no_cuenta_como_visita() {
        let v = historial(&["2027-01-04", "2027-01-07", "2027-01-18"]).visitas;
        assert_eq!(intervalo_de_volver(&v, None), None);
        let v = historial(&["2027-01-04", "2027-01-07", "2027-01-18", "2027-02-01"]).visitas;
        assert_eq!(intervalo_de_volver(&v, None), Some(14));
    }

    #[test]
    fn el_primero_sale_la_vispera_a_las_diez() {
        assert_eq!(
            siguiente_paso(&historial(&CADA_14), en("2027-02-10", 12)),
            Some(Paso::Enviar { numero: 1, cuando: en("2027-02-22", 10) })
        );
    }

    #[test]
    fn un_domingo_pasa_al_lunes() {
        let h = historial(&["2027-01-04", "2027-01-18", "2027-02-01"]);
        assert_eq!(
            siguiente_paso(&h, en("2027-02-02", 12)),
            Some(Paso::Enviar { numero: 1, cuando: en("2027-02-15", 10) })
        );
    }

    #[test]
    fn despues_del_primero_va_el_segundo_y_luego_nada() {
        let mut h = historial(&CADA_14);
        h.enviados = vec![1];
        assert_eq!(
            siguiente_paso(&h, en("2027-02-23", 12)),
            Some(Paso::Enviar { numero: 2, cuando: en("2027-03-09", 10) })
        );
        h.enviados = vec![1, 2];
        assert_eq!(siguiente_paso(&h, en("2027-03-10", 12)), None);
    }

    #[test]
    fn activado_tarde_sale_ya_y_pasada_la_semana_no_sale() {
        let h = historial(&CADA_14);
        let ahora = en("2027-03-10", 11);
        assert_eq!(
            siguiente_paso(&h, ahora),
            Some(Paso::Enviar { numero: 2, cuando: ahora })
        );
        assert_eq!(siguiente_paso(&h, en("2027-03-17", 11)), None);
    }

    #[test]
    fn de_noche_espera_la_franja() {
        let h = historial(&CADA_14);
        assert_eq!(
            siguiente_paso(&h, en("2027-02-23", 22)),
            Some(Paso::Enviar { numero: 1, cuando: en("2027-02-24", 7) })
        );
    }

    #[test]
    fn con_cita_futura_solo_se_revisa_al_terminar() {
        let mut h = historial(&CADA_14);
        h.proxima_fin = Some(en("2027-02-20", 11));
        assert_eq!(
            siguiente_paso(&h, en("2027-02-10", 12)),
            Some(Paso::Revisar(en("2027-02-20", 12)))
        );
        // Aun sin visitas todavía: es la primera cita.
        let mut primera = historial(&[]);
        primera.proxima_fin = h.proxima_fin;
        assert!(matches!(siguiente_paso(&primera, en("2027-02-10", 12)), Some(Paso::Revisar(_))));
    }

    #[test]
    fn un_solo_envio_cada_siete_dias() {
        let mut h = historial(&CADA_14);
        h.ultimo_envio = Some(en("2027-02-19", 10));
        assert_eq!(
            siguiente_paso(&h, en("2027-02-20", 10)),
            Some(Paso::Enviar { numero: 1, cuando: en("2027-02-26", 10) })
        );
    }
}
```

- [ ] **Step 2: Ver que falla**

Run: `cargo test -p domain volver` — Expected: no compila (`Historial` no existe).

- [ ] **Step 3: Escribir el código encima de las pruebas**

```rust
const DIA: i64 = 86_400;
/// Dos visitas más cercanas que esto son la misma (un retoque).
const SEPARACION: i32 = 7;

#[derive(Debug, Clone, Default)]
pub struct Historial {
    /// Días de las citas pasadas que cuentan, en cualquier orden.
    pub visitas: Vec<Fecha>,
    /// La frecuencia que eligió el cliente.
    pub semanas: Option<u8>,
    /// Segundos UTC en que termina la próxima cita en pie.
    pub proxima_fin: Option<i64>,
    /// Los avisos ya enviados desde la última visita (1 y 2).
    pub enviados: Vec<u8>,
    /// Segundos UTC del último envío, de cualquier canal.
    pub ultimo_envio: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    /// Volver a mirar: hay una cita por venir.
    Revisar(i64),
    Enviar { numero: u8, cuando: i64 },
}

impl Paso {
    pub fn cuando(self) -> i64 {
        match self {
            Self::Revisar(cuando) | Self::Enviar { cuando, .. } => cuando,
        }
    }
}

pub fn semanas_validas(semanas: u8) -> bool {
    (1..=8).contains(&semanas)
}

/// Días entre visitas; `None` si todavía no se puede saber.
pub fn intervalo_de_volver(visitas: &[Fecha], semanas: Option<u8>) -> Option<i32> {
    let mut orden = visitas.to_vec();
    orden.sort();
    let mut distintas: Vec<Fecha> = Vec::with_capacity(orden.len());
    for v in orden {
        if distintas.last().is_none_or(|u| v.dias() - u.dias() >= SEPARACION) {
            distintas.push(v);
        }
    }
    if let Some(s) = semanas {
        return (!distintas.is_empty()).then(|| i32::from(s) * 7);
    }
    if distintas.len() < 3 {
        return None;
    }
    let mut pasos: Vec<i32> = distintas
        .windows(2)
        .map(|p| p[1].dias() - p[0].dias())
        .collect();
    let desde = pasos.len().saturating_sub(6);
    let mut ultimos = pasos.split_off(desde);
    ultimos.sort_unstable();
    let n = ultimos.len();
    Some((ultimos[(n - 1) / 2] + ultimos[n / 2]) / 2)
}

/// Las 10:00 de Colombia de `fecha`, o del siguiente día en que se puede escribir.
fn a_las_diez(fecha: Fecha) -> i64 {
    let mut dia = fecha;
    loop {
        let diez = i64::from(dia.dias()) * DIA + 15 * 3600;
        if siguiente_hora_de_contacto(diez) == diez {
            return diez;
        }
        dia = dia.mas_dias(1);
    }
}

pub fn siguiente_paso(h: &Historial, ahora: i64) -> Option<Paso> {
    if let Some(fin) = h.proxima_fin {
        return Some(Paso::Revisar(fin.max(ahora) + 3600));
    }
    let intervalo = intervalo_de_volver(&h.visitas, h.semanas)?;
    let ultima = *h.visitas.iter().max()?;
    let primero = a_las_diez(ultima.mas_dias(intervalo - 1));
    let segundo = a_las_diez(ultima.mas_dias(intervalo * 2));
    if h.enviados.contains(&2) || ahora > segundo + 7 * DIA {
        return None;
    }
    let desde = siguiente_hora_de_contacto(ahora);
    let libre = h
        .ultimo_envio
        .map_or(0, |u| siguiente_hora_de_contacto(u + 7 * DIA));
    let en = |momento: i64| momento.max(desde).max(libre);
    let (numero, cuando) = if !h.enviados.contains(&1) && en(primero) < segundo {
        (1, en(primero))
    } else {
        (2, en(segundo))
    };
    Some(Paso::Enviar { numero, cuando })
}
```

En `lib.rs`: `pub use volver::{Historial, Paso, intervalo_de_volver, semanas_validas, siguiente_paso};` (ojo: `admin::Paso` ya se exporta; exporta este como `pub use volver::Paso as PasoDeVolver` y usa ese nombre en las tareas siguientes).

- [ ] **Step 4: Ver que pasa** — `cargo test -p domain volver` → 10 pruebas en verde.

- [ ] **Step 5: Commit** — `feat: reglas de cuándo le toca volver`

---

### Task 2: La base

**Files:**
- Create: `backend/migrations/0029_volver.sql`
- Create: `backend/crates/application/src/puertos_volver.rs`
- Create: `backend/crates/infrastructure/src/postgres/volver.rs`
- Modify: `backend/crates/application/src/lib.rs`, `backend/crates/infrastructure/src/postgres.rs` (`mod volver;`)
- Test: `backend/crates/infrastructure/tests/volver.rs`

**Interfaces:**
- Produces:

```rust
pub struct EstadoVolver {
    /// El cliente aceptó y la barbería lo tiene encendido.
    pub activo: bool,
    pub barberia: String,
    pub slug: String,
    pub zona_horaria: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub historial: Historial,
    /// La hora de la única tarea viva.
    pub programado: Option<i64>,
}
pub struct DestinoDeVolver { pub token: String, pub cita: Uuid, pub barbero: String, pub servicios: Vec<Uuid> }
pub struct Preferencia { pub ofrece: bool, pub activo: bool, pub semanas: Option<u8> }

#[async_trait]
pub trait RepositorioVolver: Send + Sync {
    async fn ofrece(&self, barberia: Uuid) -> Result<bool, ErrorRepositorio>;
    async fn ficha(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Uuid>, ErrorRepositorio>;
    async fn preferencia(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Preferencia>, ErrorRepositorio>;
    async fn guardar(&self, barberia: Uuid, cita: Uuid, si: bool, semanas: Option<u8>) -> Result<(), ErrorRepositorio>;
    /// Sobre una suscripción que ya existe.
    async fn marcar(&self, barberia: Uuid, cita: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn estado(&self, barberia: Uuid, cliente: Uuid) -> Result<Option<EstadoVolver>, ErrorRepositorio>;
    async fn programado(&self, barberia: Uuid, cliente: Uuid, cuando: Option<i64>) -> Result<(), ErrorRepositorio>;
    async fn destinos(&self, barberia: Uuid, cliente: Uuid) -> Result<Vec<DestinoDeVolver>, ErrorRepositorio>;
    async fn enviado(&self, barberia: Uuid, cliente: Uuid, ultima: Fecha, numero: u8) -> Result<(), ErrorRepositorio>;
}

#[async_trait]
pub trait ProgramadorDeVolver: Send + Sync {
    async fn programar_volver(&self, barberia: Uuid, cliente: Uuid, cuando: i64) -> Result<(), ErrorAviso>;
}
```

- [ ] **Step 1: La migración**

```sql
-- Recordatorios para volver (spec 18, tanda 1).
ALTER TABLE barberia ADD COLUMN volver_activo boolean NOT NULL DEFAULT true;

ALTER TABLE cliente
  ADD COLUMN volver boolean NOT NULL DEFAULT false,
  ADD COLUMN volver_semanas smallint CHECK (volver_semanas BETWEEN 1 AND 8),
  -- Vacío, lo cambió el propio cliente.
  ADD COLUMN volver_por uuid REFERENCES usuario (id),
  ADD COLUMN volver_en timestamptz,
  ADD COLUMN volver_programado bigint;

ALTER TABLE suscripcion_aviso ADD COLUMN volver boolean NOT NULL DEFAULT false;
GRANT INSERT (volver), UPDATE (volver) ON suscripcion_aviso TO parce_publico;

CREATE TABLE envio_volver (
  barberia_id uuid NOT NULL,
  cliente_id  uuid NOT NULL,
  canal       text NOT NULL CHECK (canal IN ('push', 'whatsapp')),
  -- La última visita del ciclo.
  ultima      date NOT NULL,
  numero      smallint NOT NULL CHECK (numero IN (1, 2)),
  enviado_en  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cliente_id, canal, ultima, numero),
  FOREIGN KEY (cliente_id, barberia_id) REFERENCES cliente (id, barberia_id) ON DELETE CASCADE
);
-- Sin permisos para nadie: solo las funciones de abajo.
ALTER TABLE envio_volver ENABLE ROW LEVEL SECURITY;

CREATE OR REPLACE FUNCTION limpiar_avisos_pasados() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso s USING cita c
  WHERE c.id = s.cita_id AND s.barberia_id = ctx_barberia()
    AND upper(c.periodo) < now() - CASE WHEN s.premios OR s.volver THEN interval '1 year'
                                        ELSE interval '0' END;
$$;

CREATE FUNCTION ficha_de_cita(p_cita uuid) RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cliente_id FROM cita
  WHERE id = p_cita AND barberia_id = ctx_barberia() AND anonimizada_en IS NULL;
$$;

CREATE FUNCTION volver_ofrecido() RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT coalesce((SELECT volver_activo FROM barberia WHERE id = ctx_barberia()), false);
$$;

CREATE FUNCTION volver_de_cita(p_cita uuid)
RETURNS TABLE (ofrece boolean, activo boolean, semanas smallint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT volver_ofrecido(), cl.volver, cl.volver_semanas
  FROM cliente cl
  WHERE cl.id = ficha_de_cita(p_cita) AND cl.barberia_id = ctx_barberia();
$$;

CREATE FUNCTION guardar_volver(p_cita uuid, p_si boolean, p_semanas smallint) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente SET volver = p_si, volver_semanas = p_semanas, volver_por = NULL,
    volver_en = now()
  WHERE id = ficha_de_cita(p_cita) AND barberia_id = ctx_barberia();
$$;

-- La casilla al reservar: solo enciende.
CREATE FUNCTION anotar_volver(p_cita uuid) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente SET volver = true, volver_por = NULL, volver_en = now()
  WHERE id = ficha_de_cita(p_cita) AND barberia_id = ctx_barberia() AND NOT volver;
$$;

CREATE FUNCTION volver_de_ficha(p_cliente uuid)
RETURNS TABLE (activo boolean, barberia text, slug text, zona text, paga_hasta text,
               suspendida boolean, en_prueba boolean, semanas smallint, visitas int[],
               proxima_fin bigint, programado bigint, enviados int[], ultimo_envio bigint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  WITH v AS (
    SELECT (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date AS dia
    FROM cita c JOIN barberia n ON n.id = c.barberia_id
    WHERE c.cliente_id = p_cliente AND c.barberia_id = ctx_barberia()
      AND c.estado NOT IN ('cancelada', 'no_asistio') AND upper(c.periodo) <= now()
      AND c.anonimizada_en IS NULL
  )
  SELECT cl.volver AND n.volver_activo, n.nombre, n.slug, n.zona_horaria,
    to_char(n.paga_hasta, 'YYYY-MM-DD'), n.suspendida_en IS NOT NULL, n.en_prueba,
    cl.volver_semanas,
    ARRAY(SELECT dia - date '1970-01-01' FROM v ORDER BY dia),
    (SELECT extract(epoch FROM upper(c.periodo))::bigint FROM cita c
     WHERE c.cliente_id = cl.id AND c.barberia_id = cl.barberia_id
       AND c.estado IN ('reservada', 'confirmada') AND upper(c.periodo) > now()
     ORDER BY lower(c.periodo) LIMIT 1),
    cl.volver_programado,
    ARRAY(SELECT e.numero::int FROM envio_volver e
          WHERE e.cliente_id = cl.id AND e.ultima = (SELECT max(dia) FROM v)),
    (SELECT extract(epoch FROM max(e.enviado_en))::bigint FROM envio_volver e
     WHERE e.cliente_id = cl.id)
  FROM cliente cl JOIN barberia n ON n.id = cl.barberia_id
  WHERE cl.id = p_cliente AND cl.barberia_id = ctx_barberia();
$$;

CREATE FUNCTION programar_volver(p_cliente uuid, p_cuando bigint) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente SET volver_programado = p_cuando
  WHERE id = p_cliente AND barberia_id = ctx_barberia();
$$;

-- Un dispositivo una vez, con su cita más reciente.
CREATE FUNCTION destinos_de_volver(p_cliente uuid)
RETURNS TABLE (token text, cita_id uuid, barbero text, servicios uuid[])
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT DISTINCT ON (a.token) a.token, c.id, b.identificador,
    ARRAY(SELECT s.servicio_id FROM cita_servicio s WHERE s.cita_id = c.id ORDER BY s.orden)
  FROM cita c
  JOIN barbero b ON b.id = c.barbero_id
  JOIN suscripcion_aviso a ON a.cita_id = c.id AND a.volver
  WHERE c.cliente_id = p_cliente AND c.barberia_id = ctx_barberia()
    AND c.anonimizada_en IS NULL
  ORDER BY a.token, lower(c.periodo) DESC;
$$;

CREATE FUNCTION anotar_envio_volver(p_cliente uuid, p_ultima int, p_numero smallint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  INSERT INTO envio_volver (barberia_id, cliente_id, canal, ultima, numero)
  SELECT barberia_id, id, 'push', date '1970-01-01' + p_ultima, p_numero FROM cliente
  WHERE id = p_cliente AND barberia_id = ctx_barberia()
  ON CONFLICT DO NOTHING;
$$;

REVOKE ALL ON FUNCTION ficha_de_cita(uuid), volver_ofrecido(), volver_de_cita(uuid),
  guardar_volver(uuid, boolean, smallint), anotar_volver(uuid), volver_de_ficha(uuid),
  programar_volver(uuid, bigint), destinos_de_volver(uuid),
  anotar_envio_volver(uuid, int, smallint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION ficha_de_cita(uuid), volver_ofrecido(), volver_de_cita(uuid),
  guardar_volver(uuid, boolean, smallint), anotar_volver(uuid), volver_de_ficha(uuid),
  programar_volver(uuid, bigint), destinos_de_volver(uuid),
  anotar_envio_volver(uuid, int, smallint) TO parce_publico;
```

- [ ] **Step 2: El puerto** — `puertos_volver.rs` con el bloque de Interfaces de arriba, más `use async_trait::async_trait; use domain::{Fecha, Historial}; use uuid::Uuid; use crate::{ErrorAviso, ErrorRepositorio};` y `#[derive(Debug, Clone)]` en las tres estructuras. Exportar en `lib.rs`.

- [ ] **Step 3: La prueba que falla** — `infrastructure/tests/volver.rs`, con el armazón (`#[sqlx::test]`, siembra y conexiones por rol) de `infrastructure/tests/fidelidad.rs`. Casos:
  1. Con tres citas pasadas cada 14 días, una cancelada y una «no_asistio» intercaladas: `estado().historial.visitas` trae solo las tres.
  2. `guardar(si, Some(3))` y luego `preferencia()` devuelve `activo: true, semanas: Some(3)`; con `barberia.volver_activo = false`, `ofrece` es `false` y `estado().activo` es `false`.
  3. `destinos` solo trae suscripciones marcadas con `marcar`.
  4. `enviado` dos veces deja una fila; `estado().historial.enviados == vec![1]`.
  5. Con el contexto de otra barbería, `estado` devuelve `None`.
  6. `anonimizar_cliente` deja cero filas en `envio_volver` y en `suscripcion_aviso`.

Run: `cargo test -p infrastructure --test volver` — Expected: no compila (falta el adaptador).

- [ ] **Step 4: El adaptador** — `postgres/volver.rs`, `impl RepositorioVolver for RepositorioPublico`, con el patrón de `postgres/premios.rs`: `self.abrir(barberia)`, una consulta `sqlx::query!` por método a la función de su nombre y `commit` en las que escriben. Conversiones: `paga_hasta` con `fecha()` de `super::publico`; `visitas` con `Fecha::desde_dias`; `semanas` y `enviados` con `u8::try_from`; `marcar` fija `app.cita` y hace `UPDATE suscripcion_aviso SET volver = true WHERE cita_id = $1 AND token = $2`. `guardar` y `preferencia` no fijan `app.cita`: la cita va como argumento.

- [ ] **Step 5:** `touch crates/*/tests/*.rs && cargo test -p infrastructure --test volver` → verde.

- [ ] **Step 6: Commit** — `feat: la base lleva el permiso y los envíos para volver`

---

### Task 3: El caso de uso

**Files:**
- Create: `backend/crates/application/src/volver.rs`
- Modify: `application/src/{lib.rs, puertos_avisos.rs, avisos.rs, reservas.rs, puertos_reservas.rs, agendar.rs}`, `infrastructure/src/postgres/publico.rs`
- Test: `backend/crates/application/tests/volver.rs`, y los dobles de `tests/reservas.rs`

**Interfaces:**
- Consumes: tareas 1 y 2.
- Produces:
  - `Volver::new(repositorio, enviador, programador, reloj)`
  - `Volver::planear(&self, barberia, cliente) -> Result<(), ErrorAviso>`
  - `Volver::ejecutar(&self, barberia, cliente, cuando) -> Result<(), ErrorAviso>`
  - `Avisos::con_volver(Arc<dyn RepositorioVolver>, Arc<Volver>)`, `Avisos::preferencia_volver(codigo) -> Result<Preferencia, ErrorAcceso>`, `Avisos::guardar_volver(codigo, si, semanas: Option<u8>, token: Option<&str>) -> Result<(), ErrorAcceso>`, `Avisos::avisar_volver(barberia, cliente, cuando)`
  - `AvisosDeCambios::volver(barberia, cita)` (por defecto no hace nada)
  - `SolicitudCita.volver: bool`, `NuevaCita.volver: bool`, `Portada.volver: bool`, `Reservas::con_volver(Arc<dyn RepositorioVolver>)`

- [ ] **Step 1: Pruebas** (`tests/volver.rs`) con dobles en memoria de `RepositorioVolver`, `EnviadorDeAvisos`, `ProgramadorDeVolver` y `Reloj` (como en `tests/avisos.rs`):
  1. `planear` programa la víspera y guarda la hora; repetirlo no programa otra.
  2. `planear` sin permiso, o con la barbería suspendida, no programa nada.
  3. A más de 29 días programa en `ahora + 29 días`.
  4. `ejecutar` con una hora distinta de la guardada no envía.
  5. `ejecutar` a la hora envía con título = barbería, cuerpo `¿Agendamos tu próximo corte?` y ruta `/b/el-corte?barbero=santi&servicios=<ids con coma>`, anota el envío 1 y programa el 2.
  6. Con el envío caído devuelve error y no anota.
  7. Un token desaparecido se quita.
  8. Sin dispositivos no anota ni vuelve a programar.

- [ ] **Step 2:** `cargo test -p application --test volver` → no compila.

- [ ] **Step 3: `volver.rs`**

```rust
//! Los recordatorios para volver (spec 18): una sola tarea viva por ficha.

use std::sync::Arc;

use domain::{EstadoBarberia, PasoDeVolver, siguiente_paso};
use uuid::Uuid;

use crate::{
    Aviso, Entrega, EnviadorDeAvisos, ErrorAviso, ErrorRepositorio, EstadoVolver,
    ProgramadorDeVolver, Reloj, RepositorioAvisos, RepositorioVolver,
};

/// Cloud Tasks no programa a más de 30 días.
const MAXIMO: i64 = 29 * 86_400;

pub struct Volver {
    repositorio: Arc<dyn RepositorioVolver>,
    suscripciones: Arc<dyn RepositorioAvisos>,
    enviador: Arc<dyn EnviadorDeAvisos>,
    programador: Arc<dyn ProgramadorDeVolver>,
    reloj: Arc<dyn Reloj>,
}

fn del_repositorio(error: ErrorRepositorio) -> ErrorAviso {
    ErrorAviso(error.to_string())
}

impl Volver {
    pub fn new(
        repositorio: Arc<dyn RepositorioVolver>,
        suscripciones: Arc<dyn RepositorioAvisos>,
        enviador: Arc<dyn EnviadorDeAvisos>,
        programador: Arc<dyn ProgramadorDeVolver>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { repositorio, suscripciones, enviador, programador, reloj }
    }

    async fn estado(&self, barberia: Uuid, cliente: Uuid) -> Result<Option<EstadoVolver>, ErrorAviso> {
        let estado = self.repositorio.estado(barberia, cliente).await.map_err(del_repositorio)?;
        Ok(estado)
    }

    fn paso(&self, e: &EstadoVolver) -> Option<PasoDeVolver> {
        let hoy = self.reloj.hoy(&e.zona_horaria);
        let recibe = EstadoBarberia::calcular(hoy, e.paga_hasta, e.suspendida, e.en_prueba)
            .recibe_reservas();
        if !e.activo || !recibe {
            return None;
        }
        siguiente_paso(&e.historial, self.reloj.segundos())
    }

    pub async fn planear(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorAviso> {
        let Some(estado) = self.estado(barberia, cliente).await? else {
            return Ok(());
        };
        let limite = self.reloj.segundos() + MAXIMO;
        let cuando = self.paso(&estado).map(|p| p.cuando().min(limite));
        if cuando == estado.programado {
            return Ok(());
        }
        // Primero la tarea: si falla, no queda anotada una que no existe.
        if let Some(cuando) = cuando {
            self.programador.programar_volver(barberia, cliente, cuando).await?;
        }
        self.repositorio
            .programado(barberia, cliente, cuando)
            .await
            .map_err(del_repositorio)
    }

    pub async fn ejecutar(&self, barberia: Uuid, cliente: Uuid, cuando: i64) -> Result<(), ErrorAviso> {
        let Some(estado) = self.estado(barberia, cliente).await? else {
            return Ok(());
        };
        // Otra tarea la reemplazó.
        if estado.programado != Some(cuando) {
            return Ok(());
        }
        let toca = match self.paso(&estado) {
            Some(PasoDeVolver::Enviar { numero, cuando }) if cuando <= self.reloj.segundos() => {
                Some(numero)
            }
            _ => None,
        };
        let mut sin_dispositivos = false;
        if let Some(numero) = toca {
            sin_dispositivos = !self.enviar(barberia, cliente, numero, &estado).await?;
        }
        self.repositorio
            .programado(barberia, cliente, None)
            .await
            .map_err(del_repositorio)?;
        if sin_dispositivos {
            return Ok(());
        }
        self.planear(barberia, cliente).await
    }

    /// `false`: no hay a quién.
    async fn enviar(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        numero: u8,
        estado: &EstadoVolver,
    ) -> Result<bool, ErrorAviso> {
        let destinos = self
            .repositorio
            .destinos(barberia, cliente)
            .await
            .map_err(del_repositorio)?;
        let Some(ultima) = estado.historial.visitas.iter().max().copied() else {
            return Ok(false);
        };
        let mut entregados = false;
        let mut fallo = Ok(());
        for d in destinos {
            let servicios: Vec<String> = d.servicios.iter().map(Uuid::to_string).collect();
            let aviso = Aviso {
                titulo: estado.barberia.clone(),
                cuerpo: "¿Agendamos tu próximo corte?".into(),
                cita: d.cita,
                ruta: Some(format!(
                    "/b/{}?barbero={}&servicios={}",
                    estado.slug,
                    d.barbero,
                    servicios.join(",")
                )),
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => entregados = true,
                Ok(Entrega::Desaparecida) => self
                    .suscripciones
                    .quitar(barberia, d.cita, &d.token)
                    .await
                    .map_err(del_repositorio)?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo?;
        if entregados {
            self.repositorio
                .enviado(barberia, cliente, ultima, numero)
                .await
                .map_err(del_repositorio)?;
        }
        Ok(entregados)
    }
}
```

(`new` recibe también `suscripciones`, para quitar los tokens desaparecidos.)

- [ ] **Step 4: Enganches en `avisos.rs`**

Campo `volver: Option<(Arc<dyn RepositorioVolver>, Arc<Volver>)>` (en `None` en `new`) y:

```rust
    pub fn con_volver(mut self, repositorio: Arc<dyn RepositorioVolver>, volver: Arc<Volver>) -> Self {
        self.volver = Some((repositorio, volver));
        self
    }

    pub async fn preferencia_volver(&self, codigo: &str) -> Result<Preferencia, ErrorAcceso> {
        let (barberia, cita) = self.leer(codigo)?;
        let Some((repositorio, _)) = &self.volver else {
            return Err(ErrorAcceso::CitaNoEncontrada);
        };
        repositorio
            .preferencia(barberia, cita)
            .await?
            .ok_or(ErrorAcceso::CitaNoEncontrada)
    }

    pub async fn guardar_volver(
        &self,
        codigo: &str,
        si: bool,
        semanas: Option<u8>,
        token: Option<&str>,
    ) -> Result<(), ErrorAcceso> {
        if semanas.is_some_and(|s| !semanas_validas(s)) {
            return Err(ErrorAcceso::DatoNoValido("semanas"));
        }
        if token.is_some_and(|t| !token_valido(t)) {
            return Err(ErrorAcceso::DatoNoValido("token"));
        }
        let actual = self.preferencia_volver(codigo).await?;
        // Apagado en la barbería no se enciende; apagar siempre se puede.
        if si && !actual.ofrece {
            return Err(ErrorAcceso::CitaCambio);
        }
        let (barberia, cita) = self.leer(codigo)?;
        let Some((repositorio, _)) = &self.volver else {
            return Ok(());
        };
        repositorio.guardar(barberia, cita, si, semanas).await?;
        if let (true, Some(token)) = (si, token) {
            self.repositorio.guardar(barberia, cita, token).await?;
            repositorio.marcar(barberia, cita, token).await?;
        }
        // El permiso queda guardado aunque no se pueda programar.
        AvisosDeCambios::volver(self, barberia, cita).await;
        Ok(())
    }

    pub async fn avisar_volver(&self, barberia: Uuid, cliente: Uuid, cuando: i64) -> Result<(), ErrorAviso> {
        match &self.volver {
            Some((_, volver)) => volver.ejecutar(barberia, cliente, cuando).await,
            None => Ok(()),
        }
    }

    async fn planear_volver(&self, barberia: Uuid, cita: Uuid) -> Result<(), ErrorAviso> {
        let Some((repositorio, volver)) = &self.volver else {
            return Ok(());
        };
        match repositorio.ficha(barberia, cita).await.map_err(del_repositorio)? {
            Some(cliente) => volver.planear(barberia, cliente).await,
            None => Ok(()),
        }
    }
```

Y en `impl AvisosDeCambios for Avisos`:

```rust
    async fn volver(&self, barberia: Uuid, cita: Uuid) {
        if let Err(e) = self.planear_volver(barberia, cita).await {
            eprintln!("No se pudo programar el recordatorio para volver: {e}");
        }
    }
```

En el trait (`puertos_avisos.rs`): `/// La ficha de esa cita cambió: replanear su recordatorio.` `async fn volver(&self, _barberia: Uuid, _cita: Uuid) {}`

- [ ] **Step 5: Reserva y agenda**
  - `reservas.rs`: `SolicitudCita.volver`, `NuevaCita.volver: s.volver`, campo `volver: Option<Arc<dyn RepositorioVolver>>` con `con_volver`, `Portada.volver` (= `recibe_reservas && repositorio.ofrece(local.id)`), y tras `NovedadDeEquipo::Reservada`: `self.avisos.volver(cita.barberia_id, cita.id).await;`
  - `agendar.rs`, tras `.equipo(...)` en `crear`: `self.avisos.volver(m.barberia_id, id).await;`
  - `publico.rs`, junto a `anotar_cumple`: `if n.volver { sqlx::query!(r#"SELECT anotar_volver($1)::text AS "hecho""#, cita.id)... }`
  - En `tests/reservas.rs` y `tests/agendar*.rs`, añadir `volver: false` a los constructores y una prueba: reservar con `volver: true` llama a `AvisosDeCambios::volver` una vez.

- [ ] **Step 6:** `cargo test -p application` → verde.

- [ ] **Step 7: Commit** — `feat: recordatorio para volver, con una sola tarea por cliente`

---

### Task 4: API

**Files:**
- Modify: `backend/crates/api/src/{avisos.rs, publico.rs, cuentas.rs, openapi.rs, main.rs}`, `application/src/cuentas.rs`, `infrastructure/src/tareas.rs`, `backend/openapi.json`
- Test: `backend/crates/api/tests/avisos.rs`

**Interfaces:**
- Produces:
  - `GET /v1/publico/cita/volver` → `{ofrece, activo, semanas|null}` (cabecera `X-Codigo-Cita`)
  - `PUT /v1/publico/cita/volver {activo, semanas?, token?}` → `{cita}`
  - `POST /v1/interno/recordatorios {barberia, volver, cuando}` → 204
  - `volver: bool` en la portada y en la petición de reserva (`#[serde(default)]`)
  - `codigo: string` en cada barbería de `GET /v1/mi/barberias` (el de su cita guardada más reciente)

- [ ] **Step 1: Pruebas de punta a punta** en `api/tests/avisos.rs`: el doble `Falso` implementa `ProgramadorDeVolver`, guardando `(barberia, cliente, cuando)`. Casos: reservar con `volver: true` programa una revisión y `GET` responde `activo: true`; `PUT {activo:true, semanas:3, token}` marca la suscripción; `semanas: 9` → 422; código malo → 404; la tarea con `cuando` viejo responde 204 sin enviar; sin `Bearer` → 403; 11 peticiones seguidas → 429.

- [ ] **Step 2:** `cargo test -p api --test avisos` → fallan.

- [ ] **Step 3: Rutas** en `api/src/avisos.rs`:

```rust
        .route("/v1/publico/cita/volver", get(ver_volver).put(cambiar_volver))
```

```rust
#[derive(Serialize, ToSchema)]
pub struct VolverRespuesta {
    /// La barbería tiene los recordatorios encendidos.
    ofrece: bool,
    activo: bool,
    /// Sin valor, en automático.
    semanas: Option<u8>,
}

#[derive(Deserialize, ToSchema)]
pub struct VolverPeticion {
    activo: bool,
    #[serde(default)]
    semanas: Option<u8>,
    #[serde(default)]
    token: Option<String>,
}

#[utoipa::path(get, path = "/v1/publico/cita/volver",
    params(("X-Codigo-Cita" = String, Header)), responses((status = 200, body = VolverRespuesta)))]
pub async fn ver_volver(
    State(r): Estado,
    cabeceras: HeaderMap,
) -> Result<Json<VolverRespuesta>, ErrorApi> {
    let p = r.casos.preferencia_volver(codigo(&cabeceras)?).await?;
    Ok(Json(VolverRespuesta { ofrece: p.ofrece, activo: p.activo, semanas: p.semanas }))
}

#[utoipa::path(put, path = "/v1/publico/cita/volver",
    params(("X-Codigo-Cita" = String, Header)), request_body = VolverPeticion,
    responses((status = 204)))]
pub async fn cambiar_volver(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<VolverPeticion>,
) -> Result<Json<AvisosRespuesta>, ErrorApi> {
    r.contar(&cabeceras, &extensiones)?;
    let codigo = codigo(&cabeceras)?;
    r.casos.guardar_volver(codigo, c.activo, c.semanas, c.token.as_deref()).await?;
    // Para que el celular guarde qué enlace abrir, como en los otros avisos.
    Ok(Json(AvisosRespuesta { cita: r.casos.cita_de(codigo)? }))
}
```

(Responde `200 {cita}`; ajusta el `responses` a `body = AvisosRespuesta` y añade en `Avisos` `pub fn cita_de(&self, codigo) -> Result<Uuid, ErrorAcceso> { Ok(self.leer(codigo)?.1) }`.)

En `TareaPeticion`, al final:

```rust
    Volver { barberia: Uuid, volver: Uuid, cuando: i64 },
```
y en el `match`: `TareaPeticion::Volver { barberia, volver, cuando } => r.casos.avisar_volver(barberia, volver, cuando).await,`

- [ ] **Step 4: Programador y montaje**
  - `tareas.rs`: `impl ProgramadorDeVolver for CloudTasks` con `json!({ "barberia": barberia, "volver": cliente, "cuando": cuando })`.
  - `main.rs`: `SinAvisosConfigurados` lo implementa devolviendo error; `AdaptadoresDeAvisos` gana `Arc<dyn ProgramadorDeVolver>`; montar `let volver = Arc::new(Volver::new(publico.clone(), publico.clone(), enviador.clone(), programador_volver, Arc::new(RelojSistema)));`, `.con_volver(publico.clone(), volver)` en `Avisos` y `.con_volver(publico.clone())` en `Reservas`.
  - `publico.rs`: `volver` en `PortadaRespuesta` y `CitaPeticion`.
  - `cuentas.rs` (application y api): `MiBarberia.codigo = self.enlaces.codigo(barberia, cita)` con la cita de fecha más alta de `vistas`.
  - `openapi.rs`: registrar `avisos::ver_volver` y `avisos::cambiar_volver`.

- [ ] **Step 5:** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`, luego `cargo test` → verde. `cargo clippy --all-targets -- -D warnings` → sin avisos.

- [ ] **Step 6: Commit** — `feat: API de los recordatorios para volver`

---

### Task 5: Web

**Files:**
- Create: `web/src/features/cita/RecordarVolver.tsx`, `RecordarVolver.test.tsx`
- Modify: `web/src/api/avisos.ts`, `features/reserva/{Datos.tsx, Reservar.tsx, Tiquete.tsx, Privacidad.tsx}`, `features/cita/Cita.tsx`, `features/mi/Barberias.tsx`, `features/legal/{Terminos.tsx, Terminos.test.tsx}`, `api/esquema.d.ts` (`npm run api:tipos`), `backend/crates/application/src/reservas.rs` (`AUTORIZACION_VERSION`)

**Interfaces:**
- Consumes: las rutas de la tarea 4.
- Produces: `<RecordarVolver codigo />`, que no pinta nada si `ofrece` es `false`.

- [ ] **Step 1: Pruebas** (`RecordarVolver.test.tsx`, simulando `../../api/avisos` como en `AvisarCita.test.tsx`):
  1. Con `ofrece: false` no pinta nada.
  2. Apagado: casilla «Avísame cuando me toque volver» sin marcar y sin selector; al marcarla llama `guardarVolver('abc', true, null)`.
  3. Encendido: el selector «Cada cuánto» ofrece «Automático» y «Cada 1 semana» … «Cada 8 semanas»; elegir 3 llama `guardarVolver('abc', true, 3)`.
  4. Encendido y sin notificación en este celular (`soporte() === 'si'`): botón «Recibirlo como notificación».
  5. Un fallo muestra «No se pudo guardar. Intenta de nuevo.».

- [ ] **Step 2:** `npm test -- RecordarVolver` → falla.

- [ ] **Step 3: `api/avisos.ts`**

```ts
const VOLVER = '/publico/cita/volver';
const marcaVolver = (codigo: string) => `volver:${codigo}`;

export type Volver = { ofrece: boolean; activo: boolean; semanas: number | null };

export const verVolver = (codigo: string) =>
  pedir<Volver>(VOLVER, null, { cabeceras: { 'X-Codigo-Cita': codigo } });

export const volverEnEsteCelular = (codigo: string) =>
  localStorage.getItem(marcaVolver(codigo)) !== null;

/** Con `conNotificacion` pide el permiso del celular; sin él solo guarda la autorización. */
export async function guardarVolver(
  codigo: string,
  activo: boolean,
  semanas: number | null,
  conNotificacion = false,
): Promise<void> {
  // El permiso va primero tras el toque.
  const token = conNotificacion ? await obtenerToken() : null;
  const { cita } = await pedir<{ cita: string }>(VOLVER, null, {
    metodo: 'PUT',
    cabeceras: { 'X-Codigo-Cita': codigo },
    cuerpo: { activo, semanas, token },
  });
  if (token) {
    const cache = await caches.open('avisos');
    await cache.put(`/aviso/${cita}`, new Response(`/c#${codigo}`));
    localStorage.setItem(marcaVolver(codigo), token);
  }
  if (!activo) localStorage.removeItem(marcaVolver(codigo));
}
```

Y en `quitarAvisos`, tras borrar la marca: `localStorage.removeItem(marcaVolver(codigo));` (el servidor borra la suscripción entera, así que se vuelve a ofrecer la notificación).

Al marcar la casilla se llama `guardarVolver(codigo, true, semanas, soporte() === 'si')`; las pruebas del paso 1 esperan ese cuarto argumento.

- [ ] **Step 4: El componente**

```tsx
import { BellRing } from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  guardarVolver,
  soporte,
  verVolver,
  volverEnEsteCelular,
  type Volver,
} from '../../api/avisos';

/** La autorización para que la barbería le recuerde volver (spec 18, §3). */
export function RecordarVolver({ codigo }: { codigo: string }) {
  const [estado, setEstado] = useState<Volver | null>(null);
  const [puede] = useState(soporte);
  const [aqui, setAqui] = useState(() => volverEnEsteCelular(codigo));
  const [enviando, setEnviando] = useState(false);
  const [fallo, setFallo] = useState('');

  useEffect(() => {
    let vivo = true;
    // Sin respuesta no se ofrece: la cita se sigue viendo igual.
    verVolver(codigo).then((v) => vivo && setEstado(v), () => {});
    return () => {
      vivo = false;
    };
  }, [codigo]);

  if (!estado?.ofrece) return null;

  async function guardar(activo: boolean, semanas: number | null, notificar: boolean) {
    setEnviando(true);
    setFallo('');
    try {
      await guardarVolver(codigo, activo, semanas, notificar);
      setEstado({ ofrece: true, activo, semanas });
      setAqui(volverEnEsteCelular(codigo));
    } catch {
      setFallo('No se pudo guardar. Intenta de nuevo.');
    } finally {
      setEnviando(false);
    }
  }

  const { activo, semanas } = estado;
  return (
    <div className="flex flex-col gap-2">
      <label className="flex min-h-11 cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          className="mt-0.5 size-6 shrink-0 accent-acento"
          checked={activo}
          disabled={enviando}
          onChange={(e) => void guardar(e.target.checked, semanas, e.target.checked && puede === 'si')}
        />
        <span>
          Avísame cuando me toque volver
          <span className="block text-sm text-suave">
            La barbería puede escribirte por notificación o WhatsApp.
          </span>
        </span>
      </label>
      {activo && (
        <label className="block font-bold">
          Cada cuánto
          <select
            className="campo mt-1"
            value={semanas ?? ''}
            disabled={enviando}
            onChange={(e) => void guardar(true, e.target.value ? Number(e.target.value) : null, false)}
          >
            <option value="">Automático</option>
            {[1, 2, 3, 4, 5, 6, 7, 8].map((n) => (
              <option key={n} value={n}>
                Cada {n} {n === 1 ? 'semana' : 'semanas'}
              </option>
            ))}
          </select>
        </label>
      )}
      {activo && !aqui && puede === 'si' && (
        <button
          type="button"
          className="boton w-full"
          disabled={enviando}
          onClick={() => void guardar(true, semanas, true)}
        >
          <BellRing aria-hidden size={18} />
          Recibirlo como notificación
        </button>
      )}
      {activo && puede === 'instalar' && (
        <p className="text-sm text-suave">
          Para recibirlo en iPhone, agrega parce-flow a la pantalla de inicio.
        </p>
      )}
      <p role="alert" className="text-center font-bold text-alerta empty:hidden">
        {fallo}
      </p>
    </div>
  );
}
```

- [ ] **Step 5: Colocarlo y la casilla de la reserva**
  - `Tiquete.tsx`: `<RecordarVolver codigo={cita.codigo} />` tras `AvisarCita`.
  - `Cita.tsx`: `<RecordarVolver codigo={codigo} />` fuera de la condición de «en pie», para que una cita pasada también permita apagarlo.
  - `Barberias.tsx`: `<RecordarVolver codigo={b.codigo} />` antes de «Reservar de nuevo».
  - `Datos.tsx`: `volver: boolean` en `DatosCliente` (`false` en `SIN_DATOS`), prop `ofreceVolver?: boolean`, y antes de la autorización:

```tsx
        {ofreceVolver && (
          <label className="flex min-h-11 cursor-pointer items-start gap-3">
            <input
              type="checkbox"
              className="mt-0.5 size-6 shrink-0 accent-acento"
              checked={datos.volver}
              onChange={(e) => cambiar({ volver: e.target.checked })}
            />
            <span>
              Avísame cuando me toque volver
              <span className="block text-sm text-suave">
                La barbería puede escribirte por notificación o WhatsApp.
              </span>
            </span>
          </label>
        )}
```
  - `Reservar.tsx`: pasar `ofreceVolver={portada.volver}` y enviar `volver: datos.volver`.
  - Prueba en `Reservar.test.tsx`: la casilla solo sale con `volver: true` en la portada, y el cuerpo de la reserva la incluye.

- [ ] **Step 6: Textos legales**
  - `Privacidad.tsx`: `VERSION = '2026-12-31.5'`, y en la lista de finalidades: «Si aceptas que te recuerden volver, calcular cada cuánto vas a partir de tus citas en esa barbería y avisarte por notificación o WhatsApp. Puedes apagarlo cuando quieras en el enlace de tu cita.»; en el párrafo de avisos: el celular se conserva hasta un año también para este recordatorio.
  - `Terminos.tsx`: versión `2026-12-31.3` y una frase: «La barbería solo puede enviarte recordatorios para volver si tú los autorizas.» Actualizar `Terminos.test.tsx`.
  - `reservas.rs`: `AUTORIZACION_VERSION = "2026-12-31.5"`.

- [ ] **Step 7:** `npm test && npm run typecheck && npm run lint` → verde.

- [ ] **Step 8: Probar en Chrome** (API en 8081 con la migración 0029, web en 5173): reservar marcando la casilla; en la cita, cambiar la frecuencia y apagarlo; `/mi` muestra el interruptor; revisar en la base `cliente.volver` y `volver_programado`. El push real queda para la prueba en celular.

- [ ] **Step 9: Pendientes y commit** — en `docs/superpowers/pendientes.md`: «Spec 18 tanda 1: probar el push en Android y en iPhone instalado; activar en pruebas y producción no pide nada nuevo (usa la misma cola)». Commit `feat: el cliente autoriza los recordatorios para volver`.

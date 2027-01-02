# Plan del spec 31: lista de espera

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Sin subagentes (pedido del usuario). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Quien encuentra un día lleno deja su nombre y celular, y el equipo le escribe por WhatsApp si se libera un cupo.

**Architecture:** Una tabla `espera` que la API pública solo alcanza a través de una función de PostgreSQL. La inscripción vive en el caso de uso `Reservas` (reutiliza el cálculo de cupos); ver y quitar, en `Agenda` (reutiliza los permisos del barbero). La agenda pide la lista aparte de la del día.

**Tech Stack:** Rust (Axum, sqlx), PostgreSQL 18, React, vitest, Playwright.

Spec: [2027-01-01-31-lista-espera-design.md](../specs/2027-01-01-31-lista-espera-design.md).

## Global Constraints

- Sin aviso automático al cliente ni reserva automática. La lista no aparta horas.
- Solo se anota en un día que se atiende y no tiene cupo; lo comprueba el servidor.
- Un celular se anota una vez por día, en hasta 3 días por barbería.
- La entrada se borra al pasar el día y al anonimizar al cliente.
- La ruta pública lleva la misma protección que la reserva: límite por IP (el mismo cupo de 10 cada 10 minutos) y Turnstile.
- El dueño ve todos; el barbero, los que lo pidieron a él o a «cualquiera», y el celular y «WhatsApp» solo con permiso de ver celulares.
- La migración solo agrega: la API anterior sigue funcionando. La web nueva con la API anterior no muestra el botón (`espera` llega ausente).
- Interfaz en español, de tú; controles de al menos 44 px; iconos SVG, sin emojis; 360 px primero.
- Rama `feature/mejoras-antes-de-publicar`, **sin subirla** hasta terminar el spec 32.

## Decisiones que el spec no fija

| Duda | Decisión |
|---|---|
| El mismo celular se anota otra vez el mismo día | Responde «anotado» y no cambia nada: un anónimo no puede pisar lo de otro |
| Aviso de cancelación | Añade «Hay 2 en espera.» solo cuando cancela el cliente; cuenta los de ese día que pidieron a ese barbero o a «cualquiera» |
| Cuándo se borran las pasadas | Al anotarse alguien o al abrir una agenda, en cualquier barbería (no hay tarea diaria). Las pasadas nunca se muestran |
| Quién puede «Quitar» | Quien ve la entrada |

## Review Focus

- Que no se anote nadie en un día con cupo o sin atención, aunque la web lo pida.
- Que un barbero no vea ni quite lo de otro, y nada cruce entre barberías.
- Que el celular no salga para un barbero sin permiso.
- Que anonimizar (también al repetir borrados sobre una copia) se lleve la entrada.

---

### Task 1: Anotarse (base y API pública)

**Files:**
- Create: `backend/migrations/0036_lista_espera.sql`, `backend/crates/application/src/reservas/espera.rs`
- Modify: `backend/crates/domain/src/reserva.rs`, `lib.rs`
- Modify: `backend/crates/application/src/reservas.rs`, `puertos_reservas.rs`, `identidad.rs`, `lib.rs`
- Modify: `backend/crates/infrastructure/src/postgres/publico.rs`
- Modify: `backend/crates/api/src/publico.rs`, `errores.rs`, `openapi.rs`
- Test: `backend/crates/api/tests/publico.rs`; `backend/crates/application/tests/reservas.rs` (método nuevo en el doble)
- Generated: `backend/openapi.json`, `web/src/api/esquema.d.ts`

**Interfaces:**
- Produces: `POST /v1/publico/barberias/{slug}/espera` con `{servicios, barbero, fecha, nombre, celular, autoriza, turnstile}`. 201 `{"anotado": true}`; 409 `hay_cupo` o `fuera_de_horario`; 429 `limite_de_espera`; 422 `dato_no_valido` con `campo`. `GET …/disponibilidad` gana `espera: bool`.

- [ ] **Step 1: Pruebas que fallan**, al final de `api/tests/publico.rs`:

```rust
async fn anotarse(app: &Router, cuerpo: &Value) -> (StatusCode, Value) {
    let peticion = Request::post("/v1/publico/barberias/el-corte/espera")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    enviar(app, peticion).await
}

fn espera(servicio: Uuid, fecha: &str, celular: &str) -> Value {
    json!({"servicios": [servicio], "barbero": null, "fecha": fecha, "nombre": " Camila ",
           "celular": celular, "autoriza": true, "turnstile": "ok"})
}

/// Un permiso de todo el día llena el día sin tener que sembrar citas: no sirve, porque
/// entonces no se atiende. Por eso se llena con citas de 9 a 6.
async fn llenar(p: &Prueba, fecha: &str) {
    sqlx::query(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, periodo, estado, precio,
             duracion_min, nombre, apellido, nota, clave, autorizacion_version)
         SELECT s.barberia_id, b.id, s.id,
             tstzrange(($2::text::date + time '09:00') AT TIME ZONE 'America/Bogota',
                       ($2::text::date + time '18:00') AT TIME ZONE 'America/Bogota'),
             'confirmada', 0, 480, 'Lleno', 'Lleno', '', gen_random_uuid(), 'v'
         FROM servicio s JOIN barbero b ON b.barberia_id = s.barberia_id WHERE s.id = $1",
    )
    .bind(p.servicio)
    .bind(fecha)
    .execute(&p.dueno)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_se_anota_en_un_dia_lleno(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let fecha = fecha_futura(&p.app).await;
    let horas = format!("el-corte/disponibilidad?servicio={}&fecha={fecha}", p.servicio);
    assert_eq!(ver(&p.app, &horas).await.1["espera"], false);
    let pedido = espera(p.servicio, &fecha, "300 000 0000");
    let (estado, cuerpo) = anotarse(&p.app, &pedido).await;
    assert_eq!((estado, &cuerpo["codigo"]), (StatusCode::CONFLICT, &json!("hay_cupo")));

    llenar(&p, &fecha).await;
    let (_, llenas) = ver(&p.app, &horas).await;
    assert_eq!((&llenas["horas"], &llenas["espera"]), (&json!([]), &json!(true)));
    for _ in 0..2 {
        let (estado, cuerpo) = anotarse(&p.app, &pedido).await;
        assert_eq!(estado, StatusCode::CREATED, "{cuerpo}");
    }
    let filas: Vec<(String, String)> = sqlx::query_as("SELECT nombre, celular FROM espera")
        .fetch_all(&p.dueno)
        .await
        .unwrap();
    assert_eq!(filas, [("Camila".to_owned(), "+573000000000".to_owned())]);

    // Un día sin atención: nadie tiene jornada.
    sqlx::query("DELETE FROM jornada").execute(&p.dueno).await.unwrap();
    assert_eq!(ver(&p.app, &horas).await.1["espera"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_espera_tiene_tope_y_borra_los_dias_pasados(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let fecha = fecha_futura(&p.app).await;
    sqlx::query(
        "INSERT INTO espera (barberia_id, fecha, nombre, celular, servicios,
             autorizacion_version)
         SELECT barberia_id, current_date + d, 'Camila', '+573000000000', ARRAY[id], 'v'
         FROM servicio, unnest(ARRAY[-2, 20, 21, 22]) d WHERE id = $1",
    )
    .bind(p.servicio)
    .execute(&p.dueno)
    .await
    .unwrap();
    llenar(&p, &fecha).await;

    let pedido = espera(p.servicio, &fecha, "3000000000");
    let (estado, cuerpo) = anotarse(&p.app, &pedido).await;
    assert_eq!(estado, StatusCode::TOO_MANY_REQUESTS, "{cuerpo}");
    assert_eq!(cuerpo["codigo"], "limite_de_espera");
    let quedan: i64 = sqlx::query_scalar("SELECT count(*) FROM espera WHERE fecha < current_date")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(quedan, 0, "la limpieza se queda aunque se llegue al tope");
}
```

- [ ] **Step 2:** En `backend/`: `cargo test -p api --test publico espera`. Esperado: FAIL, no existe la tabla `espera`.

- [ ] **Step 3: Migración** `0036_lista_espera.sql`:

```sql
-- Lista de espera (spec 31).
CREATE TABLE espera (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  fecha       date NOT NULL,
  nombre      text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  celular     text NOT NULL CHECK (char_length(celular) <= 20),
  -- Vacío es «cualquiera».
  barbero_id  uuid,
  servicios   uuid[] NOT NULL CHECK (cardinality(servicios) BETWEEN 1 AND 4),
  autorizacion_version text NOT NULL,
  creada_en   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, celular, fecha),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id)
);
CREATE INDEX espera_dia ON espera (barberia_id, fecha, creada_en);
ALTER TABLE espera ENABLE ROW LEVEL SECURITY;
GRANT SELECT, DELETE ON espera TO parce_app;
-- El barbero: lo que lo pide a él o a «cualquiera».
CREATE POLICY equipo ON espera TO parce_app
  USING (barberia_id = ctx_barberia() AND (barbero_id IS NULL OR ctx_atiende(barbero_id)));

-- De todas las barberías: no hay tarea diaria, así que la limpia quien pase.
CREATE FUNCTION borrar_espera_pasada() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM espera e USING barberia n
  WHERE n.id = e.barberia_id AND e.fecha < (now() AT TIME ZONE n.zona_horaria)::date;
$$;

CREATE FUNCTION anotar_espera(
  p_fecha date, p_nombre text, p_celular text, p_barbero uuid, p_servicios uuid[],
  p_version text, p_maximo int)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  -- El mismo candado por celular de la reserva.
  PERFORM pg_advisory_xact_lock(hashtextextended(ctx_barberia()::text || ':' || p_celular, 0));
  PERFORM borrar_espera_pasada();
  IF EXISTS (SELECT 1 FROM espera WHERE barberia_id = ctx_barberia()
             AND celular = p_celular AND fecha = p_fecha) THEN
    RETURN 'hecho';
  END IF;
  IF (SELECT count(*) FROM espera
      WHERE barberia_id = ctx_barberia() AND celular = p_celular) >= p_maximo THEN
    RETURN 'limite';
  END IF;
  INSERT INTO espera (barberia_id, fecha, nombre, celular, barbero_id, servicios,
                      autorizacion_version)
  VALUES (ctx_barberia(), p_fecha, p_nombre, p_celular, p_barbero, p_servicios, p_version);
  RETURN 'hecho';
END $$;

-- Cubre anonimizar y repetir los borrados sobre una copia restaurada.
CREATE FUNCTION espera_olvida_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM espera WHERE barberia_id = OLD.barberia_id AND celular = OLD.celular;
  RETURN OLD;
END $$;
CREATE TRIGGER cliente_sale_de_espera AFTER DELETE ON cliente
  FOR EACH ROW EXECUTE FUNCTION espera_olvida_cliente();

-- Cuántos esperan el cupo de la cita presentada.
CREATE FUNCTION espera_de_cita() RETURNS bigint
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*) FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  JOIN espera e ON e.barberia_id = c.barberia_id
    AND e.fecha = (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
    AND (e.barbero_id IS NULL OR e.barbero_id = c.barbero_id)
  WHERE c.barberia_id = ctx_barberia() AND c.id::text = current_setting('app.cita', true)
    AND lower(c.periodo) > now();
$$;
REVOKE ALL ON FUNCTION espera_de_cita() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION espera_de_cita() TO parce_publico;

REVOKE ALL ON FUNCTION borrar_espera_pasada(),
  anotar_espera(date, text, text, uuid, uuid[], text, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION borrar_espera_pasada() TO parce_app;
GRANT EXECUTE ON FUNCTION anotar_espera(date, text, text, uuid, uuid[], text, int)
  TO parce_publico;
```

Aplicar: `sqlx migrate run`.

- [ ] **Step 4: Dominio y aplicación.** En `domain/src/reserva.rs`, junto a `MAX_CITAS_FUTURAS` (y en el `pub use` de `lib.rs`):

```rust
/// Días en los que un celular puede estar en espera en una barbería.
pub const MAX_DIAS_EN_ESPERA: i32 = 3;
```

En `puertos_reservas.rs`:

```rust
#[derive(Debug, Clone)]
pub struct NuevaEspera {
    pub fecha: Fecha,
    pub nombre: String,
    pub celular: String,
    /// `None` es «Cualquiera».
    pub barbero: Option<Uuid>,
    pub servicios: Vec<Uuid>,
    pub autorizacion: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltaDeEspera {
    /// También si ese celular ya estaba ese día.
    Anotada,
    /// El celular ya espera en el máximo de días.
    Limite,
}
```

y en `RepositorioReservas`:

```rust
    async fn anotar_espera(
        &self,
        local: Uuid,
        nueva: &NuevaEspera,
    ) -> Result<AltaDeEspera, ErrorRepositorio>;
```

En `identidad.rs`, en `ErrorAcceso`:

```rust
    #[error("ese día todavía tiene horas libres")]
    HayCupo,
    #[error("ya estás en espera en varios días")]
    LimiteDeEspera,
```

Crear `reservas/espera.rs`, y en `reservas.rs` declarar `mod espera; pub use espera::{Disponibles, SolicitudEspera};` (exportarlos con los tipos nuevos en `lib.rs`):

```rust
//! Lista de espera (spec 31): solo para un día que se atiende y no tiene cupo.

use domain::{fecha_reservable, leer_celular, nombre_valido, union_de_horas};
use uuid::Uuid;

use super::{AUTORIZACION_VERSION, Pedido, Reservas, leer_fecha};
use crate::{AltaDeEspera, ErrorAcceso, Local, NuevaEspera, Ocupacion};

pub struct Disponibles {
    pub horas: Vec<u16>,
    /// Sin horas pero con atención: se puede pedir que avisen.
    pub espera: bool,
}

pub struct SolicitudEspera {
    pub servicios: Vec<Uuid>,
    pub barbero: Option<Uuid>,
    pub fecha: String,
    pub nombre: String,
    pub celular: String,
    pub autoriza: bool,
    pub comprobante: String,
}

impl Reservas {
    pub async fn disponibles(
        &self,
        slug: &str,
        servicios: &[Uuid],
        barbero: Option<Uuid>,
        fecha: &str,
    ) -> Result<Disponibles, ErrorAcceso> {
        let local = self.local(slug).await?;
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        let fecha = leer_fecha(fecha)?;
        let pedido = self.pedido(&local, servicios, barbero).await?;
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Ok(Disponibles {
                horas: Vec::new(),
                espera: false,
            });
        }
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, None).await?;
        let horas = union_de_horas(&self.libres(&local, &pedido, fecha, &ocupaciones));
        let espera = horas.is_empty() && self.atiende(&local, &pedido, fecha, ocupaciones);
        Ok(Disponibles { horas, espera })
    }

    /// ¿Habría alguna hora si no hubiera citas?
    fn atiende(
        &self,
        local: &Local,
        pedido: &Pedido,
        fecha: domain::Fecha,
        mut ocupaciones: Vec<Ocupacion>,
    ) -> bool {
        for ocupacion in &mut ocupaciones {
            ocupacion.ocupados.clear();
        }
        !union_de_horas(&self.libres(local, pedido, fecha, &ocupaciones)).is_empty()
    }

    pub async fn anotar_en_espera(
        &self,
        slug: &str,
        ip: &str,
        s: SolicitudEspera,
    ) -> Result<(), ErrorAcceso> {
        let local = self.local(slug).await?;
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        if !s.autoriza {
            return Err(ErrorAcceso::DatoNoValido("autorizacion"));
        }
        let nombre = nombre_valido(&s.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let celular = leer_celular(&s.celular).ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        let fecha = leer_fecha(&s.fecha)?;
        let pedido = self.pedido(&local, &s.servicios, s.barbero).await?;
        if !self.humano.verificar(&s.comprobante, ip).await {
            return Err(ErrorAcceso::VerificacionFallida);
        }
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Err(ErrorAcceso::FueraDeHorario);
        }
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, None).await?;
        if !union_de_horas(&self.libres(&local, &pedido, fecha, &ocupaciones)).is_empty() {
            return Err(ErrorAcceso::HayCupo);
        }
        if !self.atiende(&local, &pedido, fecha, ocupaciones) {
            return Err(ErrorAcceso::FueraDeHorario);
        }
        let nueva = NuevaEspera {
            fecha,
            nombre: nombre.to_owned(),
            celular,
            barbero: s.barbero,
            servicios: s.servicios,
            autorizacion: AUTORIZACION_VERSION,
        };
        match self.repositorio.anotar_espera(local.id, &nueva).await? {
            AltaDeEspera::Anotada => {
                self.senal.avisar(local.senal).await;
                Ok(())
            }
            AltaDeEspera::Limite => Err(ErrorAcceso::LimiteDeEspera),
        }
    }
}
```

En `reservas.rs`, `horas` queda como `Ok(self.disponibles(slug, servicios, barbero, fecha).await?.horas)`, para no tocar sus pruebas. En el doble de `application/tests/reservas.rs`, agregar `anotar_espera` que devuelva `Ok(AltaDeEspera::Anotada)`.

- [ ] **Step 5: Infraestructura**, en `impl RepositorioReservas for RepositorioPublico`:

```rust
    async fn anotar_espera(
        &self,
        local: Uuid,
        n: &NuevaEspera,
    ) -> Result<AltaDeEspera, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        let fila = sqlx::query!(
            r#"SELECT anotar_espera($1::text::date, $2, $3, $4, $5, $6, $7) AS "resultado!""#,
            n.fecha.to_string(),
            n.nombre,
            n.celular,
            n.barbero,
            &n.servicios,
            n.autorizacion,
            MAX_DIAS_EN_ESPERA
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        // También con el tope: la limpieza de los días pasados se queda.
        tx.commit().await.map_err(fallo)?;
        Ok(if fila.resultado == "limite" {
            AltaDeEspera::Limite
        } else {
            AltaDeEspera::Anotada
        })
    }
```

- [ ] **Step 6: Ruta.** En `api/src/publico.rs`: agregar `.route("/v1/publico/barberias/{slug}/espera", post(anotar))`; en `HorasRespuesta`, `/// Día lleno: se puede pedir que avisen.` `espera: bool,`; `disponibilidad` llama a `disponibles` y devuelve `espera: d.espera`; `horas_de_cita` manda `espera: false`. Nuevo:

```rust
#[derive(Deserialize, ToSchema)]
pub struct EsperaPeticion {
    /// De 1 a 4.
    servicios: Vec<Uuid>,
    /// Sin él, «Cualquiera».
    barbero: Option<Uuid>,
    fecha: String,
    nombre: String,
    celular: String,
    autoriza: bool,
    /// Comprobante de Turnstile.
    turnstile: String,
}

#[derive(Serialize, ToSchema)]
pub struct AnotadoRespuesta {
    anotado: bool,
}

#[utoipa::path(post, path = "/v1/publico/barberias/{slug}/espera",
    params(("slug" = String, Path)), request_body = EsperaPeticion,
    responses((status = 201, body = AnotadoRespuesta)))]
pub async fn anotar(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
    Cuerpo(e): Cuerpo<EsperaPeticion>,
) -> Result<(StatusCode, Json<AnotadoRespuesta>), ErrorApi> {
    let ip = p.ip(&cabeceras, &extensiones);
    Publico::contar(&p.reservas, &ip)?;
    let solicitud = SolicitudEspera {
        servicios: e.servicios,
        barbero: e.barbero,
        fecha: e.fecha,
        nombre: e.nombre,
        celular: e.celular,
        autoriza: e.autoriza,
        comprobante: e.turnstile,
    };
    p.casos.anotar_en_espera(&slug, &ip, solicitud).await?;
    Ok((StatusCode::CREATED, Json(AnotadoRespuesta { anotado: true })))
}
```

En `errores.rs`: `HayCupo => (StatusCode::CONFLICT, "hay_cupo"),` y `LimiteDeEspera => (StatusCode::TOO_MANY_REQUESTS, "limite_de_espera"),`. En `openapi.rs`: `publico::anotar,`.

- [ ] **Step 7:** `$env:ACTUALIZAR_CONTRATO=1; cargo test -p api --test contrato; Remove-Item Env:ACTUALIZAR_CONTRATO`; en `web/`: `npm run api:tipos`. Luego `cargo fmt --all`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`. Esperado: PASS.

- [ ] **Step 8: Commit** `feat: anotarse en la lista de espera`.

---

### Task 2: Ver, quitar y avisar (API del equipo)

**Files:**
- Create: `backend/crates/application/src/espera.rs`, `backend/crates/infrastructure/src/postgres/espera.rs`, `backend/crates/api/src/espera.rs`
- Modify: `application/src/puertos_agenda.rs`, `agenda.rs` (`repositorio` e `identidades` ya son `pub(crate)`), `puertos_avisos.rs`, `avisos.rs`, `lib.rs`
- Modify: `infrastructure/src/postgres/agenda.rs`, `avisos.rs`, `postgres.rs`; `api/src/lib.rs`, `openapi.rs`
- Test: `api/tests/agenda.rs`, `application/tests/avisos.rs`, `premios.rs`, `volver.rs`, `agenda.rs` (dobles)
- Generated: `openapi.json`, `esquema.d.ts`

**Interfaces:**
- Consumes: tabla `espera` y `borrar_espera_pasada()` (Task 1).
- Produces: `GET /v1/barberias/{id}/espera?fecha=AAAA-MM-DD` → `[{id, nombre, celular|null, servicio, barbero|null}]` en orden de llegada; `DELETE /v1/barberias/{id}/espera/{entrada}` → `{"quitada": true}`, 404 si no la ve.

- [ ] **Step 1: Pruebas que fallan.** En `api/tests/agenda.rs`:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn cada_quien_ve_la_espera_que_le_toca(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let p = preparar(opciones).await;
    let (santiago, fecha) = con_reserva(&p.app, &p.mia).await;
    let otro = json!({"nombre": "Otro", "color": 1, "servicios": [], "activo": true,
                      "soy_yo": false});
    let otro = crear(&p.app, &format!("{}/barberos", p.mia), otro).await;
    for (nombre, celular, barbero) in [
        ("Primera", "+573000000001", Some(santiago.as_str())),
        ("Segundo", "+573000000002", otro["id"].as_str()),
        ("Tercera", "+573000000003", None),
    ] {
        sqlx::query(
            "INSERT INTO espera (barberia_id, fecha, nombre, celular, barbero_id, servicios,
                 autorizacion_version)
             SELECT barberia_id, $1::text::date, $2, $3, $4::text::uuid, ARRAY[id], 'v'
             FROM servicio",
        )
        .bind(&fecha)
        .bind(nombre)
        .bind(celular)
        .bind(barbero)
        .execute(&dueno)
        .await
        .unwrap();
    }
    let ruta = format!("{}/espera?fecha={fecha}", p.mia);
    let nombres = |lista: &Value| -> Vec<String> {
        lista
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["nombre"].as_str().unwrap().to_owned())
            .collect()
    };

    let (_, todos) = ver(&p.app, &ruta, ANA).await;
    assert_eq!(nombres(&todos), ["Primera", "Segundo", "Tercera"]);
    assert_eq!(todos[0]["servicio"], "Corte");
    assert_eq!(todos[0]["barbero"], "Santiago");
    assert_eq!(todos[2]["barbero"], Value::Null);
    let (_, suyos) = ver(&p.app, &ruta, SANTI).await;
    assert_eq!(nombres(&suyos), ["Primera", "Tercera"]);

    let permisos = format!("{}/barberos/{santiago}/permisos", p.mia);
    let sin_celular = json!({"confirmar": true, "ver_celular": false, "agendar": false});
    pedir(&p.app, Method::PUT, &permisos, ANA, sin_celular).await;
    let (_, suyos) = ver(&p.app, &ruta, SANTI).await;
    assert_eq!(suyos[0]["celular"], Value::Null);

    // Ni la de otro barbero ni desde otra barbería.
    let segundo = todos[1]["id"].as_str().unwrap();
    for (quien, barberia) in [(SANTI, &p.mia), (LUIS, &p.ajena)] {
        let quitar = format!("{barberia}/espera/{segundo}");
        let (estado, _) = pedir(&p.app, Method::DELETE, &quitar, quien, Value::Null).await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "{quien}");
    }
    let quitar = format!("{}/espera/{segundo}", p.mia);
    let (estado, _) = pedir(&p.app, Method::DELETE, &quitar, ANA, Value::Null).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(nombres(&ver(&p.app, &ruta, ANA).await.1), ["Primera", "Tercera"]);

    // Anonimizar se lleva la entrada.
    let cliente: Uuid = sqlx::query_scalar(
        "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
         SELECT barberia_id, 'Tercera', '', '+573000000003' FROM espera LIMIT 1 RETURNING id",
    )
    .fetch_one(&dueno)
    .await
    .unwrap();
    sqlx::query("DELETE FROM cliente WHERE id = $1")
        .bind(cliente)
        .execute(&dueno)
        .await
        .unwrap();
    assert_eq!(nombres(&ver(&p.app, &ruta, ANA).await.1), ["Primera"]);
}
```

(`preparar` no monta las rutas de clientes, así que se borra la ficha en la base: es lo que hace `anonimizar_cliente`.)

En `application/tests/avisos.rs`, agregar `en_espera: Mutex<u32>` a `Mundo`, el método al doble (`Ok(*self.0.en_espera.lock().unwrap())`) y:

```rust
#[tokio::test]
async fn si_cancela_el_cliente_se_dice_cuantos_esperan() {
    let (avisos, m) = mundo();
    m.equipo.lock().unwrap().push(del_equipo(TOKEN));
    *m.en_espera.lock().unwrap() = 2;
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Cancelada, None)
        .await;
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Cancelada, Some(CITA))
        .await;
    let cuerpos: Vec<String> = m
        .enviados
        .lock()
        .unwrap()
        .iter()
        .map(|(_, a)| a.cuerpo.clone())
        .collect();
    assert!(cuerpos[0].ends_with(" Hay 2 en espera."), "{}", cuerpos[0]);
    assert!(!cuerpos[1].contains("en espera"), "{}", cuerpos[1]);
}
```

- [ ] **Step 2:** `cargo test -p api --test agenda espera` y `cargo test -p application --test avisos`. Esperado: FAIL (404 y `en_espera` no es del trait).

- [ ] **Step 3: Puertos y casos de uso.** En `puertos_agenda.rs` (exportar `EnEspera` en `lib.rs`):

```rust
#[derive(Debug, Clone)]
pub struct EnEspera {
    pub id: Uuid,
    pub nombre: String,
    /// `None` para quien no ve celulares.
    pub celular: Option<String>,
    /// Los nombres, unidos con « + ».
    pub servicio: String,
    /// `None` es «Cualquiera».
    pub barbero: Option<String>,
}
```

y en `RepositorioAgenda`:

```rust
    /// De ese día, en orden de llegada; solo lo que ese miembro alcanza.
    async fn espera(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<EnEspera>, ErrorRepositorio>;

    /// `false` si no la alcanza o no existe.
    async fn quitar_espera(&self, m: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio>;
```

`application/src/espera.rs` (con `mod espera;` en `lib.rs`):

```rust
//! La lista de espera que ve el equipo (spec 31).

use domain::Fecha;
use uuid::Uuid;

use crate::{Agenda, EnEspera, ErrorAcceso};

impl Agenda {
    pub async fn espera(
        &self,
        token: &str,
        barberia: Uuid,
        fecha: &str,
    ) -> Result<Vec<EnEspera>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.actor(&m).await?;
        let fecha = Fecha::desde_iso(fecha).ok_or(ErrorAcceso::DatoNoValido("fecha"))?;
        let mut lista = self.repositorio.espera(&m, fecha).await?;
        if !actor.permisos.ver_celular {
            lista.iter_mut().for_each(|e| e.celular = None);
        }
        Ok(lista)
    }

    pub async fn quitar_espera(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        if !self.repositorio.quitar_espera(&m, id).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(())
    }
}
```

- [ ] **Step 4: Infraestructura.** `postgres/espera.rs` (con `mod espera;` en `postgres.rs`):

```rust
//! La lista de espera del equipo: las políticas deciden qué alcanza cada quien.

use application::{EnEspera, ErrorRepositorio, Miembro};
use domain::Fecha;
use uuid::Uuid;

use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

pub(super) async fn lista(
    repositorio: &RepositorioPostgres,
    m: &Miembro,
    fecha: Fecha,
) -> Result<Vec<EnEspera>, ErrorRepositorio> {
    let mut tx = abrir(repositorio, m).await?;
    sqlx::query!("SELECT borrar_espera_pasada()::text AS _hecho")
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
    let filas = sqlx::query!(
        r#"SELECT e.id, e.nombre, e.celular, b.nombre AS "barbero?",
               coalesce((SELECT string_agg(s.nombre, ' + ' ORDER BY p.orden)
                         FROM unnest(e.servicios) WITH ORDINALITY p (id, orden)
                         JOIN servicio s ON s.id = p.id), '') AS "servicio!"
           FROM espera e LEFT JOIN barbero b ON b.id = e.barbero_id
           WHERE e.barberia_id = $1 AND e.fecha = $2::text::date
           ORDER BY e.creada_en, e.id"#,
        m.barberia_id,
        fecha.to_string()
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(fallo)?;
    tx.commit().await.map_err(fallo)?;
    Ok(filas
        .into_iter()
        .map(|f| EnEspera {
            id: f.id,
            nombre: f.nombre,
            celular: Some(f.celular),
            servicio: f.servicio,
            barbero: f.barbero,
        })
        .collect())
}

pub(super) async fn quitar(
    repositorio: &RepositorioPostgres,
    m: &Miembro,
    id: Uuid,
) -> Result<bool, ErrorRepositorio> {
    let mut tx = abrir(repositorio, m).await?;
    let quitada = sqlx::query!(
        "DELETE FROM espera WHERE barberia_id = $1 AND id = $2",
        m.barberia_id,
        id
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    if quitada.rows_affected() == 0 {
        return Ok(false);
    }
    cerrar(tx, m, "espera_quitada", id).await?;
    Ok(true)
}
```

En `postgres/agenda.rs`, los dos métodos del trait delegan: `super::espera::lista(self, m, fecha).await` y `super::espera::quitar(self, m, id).await`. El doble de `application/tests/agenda.rs` devuelve `Ok(Vec::new())` y `Ok(false)`.

- [ ] **Step 5: Aviso.** La función `espera_de_cita()` ya viene en la migración. En `RepositorioAvisos`: `async fn en_espera(&self, barberia: Uuid, cita: Uuid) -> Result<u32, ErrorRepositorio>;`, y en su implementación:

```rust
    async fn en_espera(&self, barberia: Uuid, cita: Uuid) -> Result<u32, ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        let fila = sqlx::query!(r#"SELECT espera_de_cita() AS "total!""#)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(u32::try_from(fila.total).unwrap_or(u32::MAX))
    }
```

En `contar_al_equipo`, antes del `for`:

```rust
        // Solo cuando cancela el cliente (`autor` vacío): ahí se libera un cupo sin que el
        // equipo lo sepa.
        let esperan = match (que, autor) {
            (NovedadDeEquipo::Cancelada, None) => self
                .repositorio
                .en_espera(barberia, cita)
                .await
                .map_err(del_repositorio)?,
            _ => 0,
        };
```

y el brazo de `Cancelada`:

```rust
                NovedadDeEquipo::Cancelada => (
                    "Cita cancelada".to_owned(),
                    if esperan == 0 {
                        breve
                    } else {
                        format!("{breve}{} Hay {esperan} en espera.", punto(&breve))
                    },
                ),
```

Los dobles de `premios.rs` y `volver.rs` devuelven `Ok(0)`.

- [ ] **Step 6: Rutas.** `api/src/espera.rs` (con `mod espera;` en `lib.rs`):

```rust
//! La lista de espera del equipo.

use std::sync::Arc;

use application::Agenda;
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaDeEspera {
    fecha: String,
}

#[derive(Serialize, ToSchema)]
pub struct EnEsperaRespuesta {
    id: Uuid,
    nombre: String,
    celular: Option<String>,
    servicio: String,
    /// Vacío es «cualquiera».
    barbero: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct QuitadaRespuesta {
    quitada: bool,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/espera",
    params(("id" = Uuid, Path), DiaDeEspera),
    responses((status = 200, body = [EnEsperaRespuesta])))]
pub async fn lista(
    State(casos): State<Arc<Agenda>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(dia): Query<DiaDeEspera>,
) -> Result<Json<Vec<EnEsperaRespuesta>>, ErrorApi> {
    let lista = casos.espera(&token, id, &dia.fecha).await?;
    Ok(Json(
        lista
            .into_iter()
            .map(|e| EnEsperaRespuesta {
                id: e.id,
                nombre: e.nombre,
                celular: e.celular,
                servicio: e.servicio,
                barbero: e.barbero,
            })
            .collect(),
    ))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/espera/{entrada}",
    params(("id" = Uuid, Path), ("entrada" = Uuid, Path)),
    responses((status = 200, body = QuitadaRespuesta)))]
pub async fn quitar(
    State(casos): State<Arc<Agenda>>,
    Token(token): Token,
    Path((id, entrada)): Path<(Uuid, Uuid)>,
) -> Result<Json<QuitadaRespuesta>, ErrorApi> {
    casos.quitar_espera(&token, id, entrada).await?;
    Ok(Json(QuitadaRespuesta { quitada: true }))
}
```

En el `Router` de la agenda: `.route("/v1/barberias/{id}/espera", get(espera::lista))` y `.route("/v1/barberias/{id}/espera/{entrada}", delete(espera::quitar))`. En `openapi.rs`: `espera::lista, espera::quitar,`.

- [ ] **Step 7:** Contrato, tipos, `fmt`, `clippy`, `cargo test --locked` como en la Task 1. Esperado: PASS.

- [ ] **Step 8: Commit** `feat: la lista de espera del equipo y su aviso`.

---

### Task 3: «Avísenme si se libera» en la reserva

**Files:**
- Create: `web/src/features/reserva/Espera.tsx`
- Modify: `web/src/features/reserva/Cuando.tsx`, `Reservar.tsx`, `Privacidad.tsx`, `web/src/componentes/Mensaje.tsx`
- Test: `web/src/features/reserva/Reservar.test.tsx`, `Privacidad.test.tsx`

**Interfaces:**
- Consumes: `espera` en `HorasLibres` y el `POST` de la Task 1.
- Produces: `<Espera ruta barberia pedido inicial hayCupo />`; `PasoCuando` gana `espera?: ReactNode`.

- [ ] **Step 1: Pruebas que fallan**, en `Reservar.test.tsx`:

```tsx
async function diaLleno(extra: Parameters<typeof apiFalsa>[0] = {}) {
  const fetchFalso = api({ [HORAS]: [200, { horas: [], espera: true }], ...extra });
  montar('/b/el-corte', authFalsa(null));
  fireEvent.click(await screen.findByRole('checkbox', { name: /^Corte/ }));
  tocar(/Santiago/);
  tocar(/martes 29/i);
  fireEvent.click(await screen.findByRole('button', { name: 'Avísenme si se libera' }));
  return fetchFalso;
}

test('un día lleno deja anotarse en espera', async () => {
  const fetchFalso = await diaLleno({ [`POST ${BASE}/espera`]: [201, { anotado: true }] });
  escribir(/Nombre/, 'Camila');
  escribir(/Celular/, '3001234567');
  marcar(/Autorizo/);
  fireEvent.click(screen.getByRole('button', { name: 'Anotarme' }));

  await screen.findByText(/El Corte te escribirá si se libera/);
  const [, envio] = fetchFalso.mock.calls.find(([, o]) => o?.method === 'POST')!;
  expect(JSON.parse(envio!.body as string)).toEqual({
    servicios: ['s1'],
    barbero: 'b1',
    fecha: '2026-12-29',
    nombre: 'Camila',
    celular: '3001234567',
    autoriza: true,
    turnstile: 'ok',
  });
});

test('sin autorizar no se envía', async () => {
  const fetchFalso = await diaLleno();
  fireEvent.click(screen.getByRole('button', { name: 'Anotarme' }));
  await screen.findByRole('alert');
  expect(fetchFalso.mock.calls.every(([, o]) => o?.method !== 'POST')).toBe(true);
});
```

Ajustar los selectores del barbero y del día a los que ya usa `elegirHora` en ese archivo. En `Privacidad.test.tsx`:

```tsx
test('dice qué se guarda en la lista de espera y por cuánto', () => {
  montar('/privacidad', authFalsa(null));
  expect(screen.getByText(/lista de espera/i)).toBeTruthy();
});
```

- [ ] **Step 2:** `npm test -- Reservar Privacidad`. Esperado: FAIL, no existe el botón.

- [ ] **Step 3: `Espera.tsx`:**

```tsx
import { useCallback, useState, type ChangeEvent, type KeyboardEvent } from 'react';
import { Link } from 'react-router';
import { ErrorApi, pedir } from '../../api/cliente';
import { Mensaje } from '../../componentes/Mensaje';
import { Turnstile } from './Turnstile';

interface Props {
  ruta: string;
  barberia: string;
  pedido: { servicios: string[]; barbero: string | null; fecha: string };
  inicial: { nombre: string; celular: string };
  /** Se liberó mientras escribía. */
  hayCupo: () => void;
}

/** Va dentro del formulario de reserva: por eso no es otro `<form>`. */
export function Espera({ ruta, barberia, pedido, inicial, hayCupo }: Props) {
  const [abierta, setAbierta] = useState(false);
  const [datos, setDatos] = useState(inicial);
  const [autoriza, setAutoriza] = useState(false);
  const [comprobante, setComprobante] = useState('');
  const [intento, setIntento] = useState(0);
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);
  const [anotado, setAnotado] = useState(false);
  const alTener = useCallback((nuevo: string) => setComprobante(nuevo), []);

  async function anotarme() {
    if (enviando) return;
    if (!autoriza) return setError(new ErrorApi('dato_no_valido', 'autorizacion'));
    if (!comprobante) return setError(new ErrorApi('sin_verificar'));
    setError(null);
    setEnviando(true);
    try {
      await pedir(`${ruta}/espera`, null, {
        metodo: 'POST',
        cuerpo: { ...pedido, ...datos, autoriza, turnstile: comprobante },
      });
      setAnotado(true);
    } catch (fallo) {
      const problema = fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion');
      setComprobante('');
      setIntento((n) => n + 1);
      if (problema.codigo === 'hay_cupo') hayCupo();
      else setError(problema);
    } finally {
      setEnviando(false);
    }
  }

  if (anotado) {
    return (
      <p role="status" className="mt-3 rounded-2xl border-2 border-borde bg-superficie p-3">
        Listo. {barberia} te escribirá si se libera un cupo. No es una reserva ni está garantizado.
      </p>
    );
  }
  if (!abierta) {
    return (
      <button type="button" className="boton mt-3 w-full" onClick={() => setAbierta(true)}>
        Avísenme si se libera
      </button>
    );
  }
  const campo = (nombre: 'nombre' | 'celular') => ({
    className: 'campo mt-1 block',
    value: datos[nombre],
    // Enter no debe enviar la reserva de afuera.
    onKeyDown: (e: KeyboardEvent) => {
      if (e.key !== 'Enter') return;
      e.preventDefault();
      void anotarme();
    },
    onChange: (e: ChangeEvent<HTMLInputElement>) => {
      setDatos({ ...datos, [nombre]: e.target.value });
      setError(null);
    },
  });
  return (
    <div className="mt-3 space-y-3">
      <p className="text-sm text-suave">
        {barberia} te escribirá si se libera un cupo, sin garantía.
      </p>
      <label className="block font-bold">
        Nombre
        <input {...campo('nombre')} autoComplete="name" maxLength={80} />
      </label>
      <label className="block font-bold">
        Celular
        <input {...campo('celular')} type="tel" inputMode="tel" autoComplete="tel" />
      </label>
      <label className="flex min-h-11 cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          className="mt-0.5 size-6 shrink-0 accent-acento"
          checked={autoriza}
          onChange={(e) => {
            setAutoriza(e.target.checked);
            setError(null);
          }}
        />
        <span>
          Autorizo a {barberia} a tratar mi nombre y celular para avisarme de un cupo, según la{' '}
          <Link to="/privacidad" target="_blank" className="font-bold text-acento underline">
            política de tratamiento
          </Link>
          .
        </span>
      </label>
      <Turnstile key={intento} alTener={alTener} />
      <Mensaje error={error} />
      <button
        type="button"
        className="boton-principal w-full"
        disabled={enviando}
        onClick={() => void anotarme()}
      >
        Anotarme
      </button>
    </div>
  );
}
```

- [ ] **Step 4: Conectar.** En `Cuando.tsx`, prop `espera?: ReactNode` y el caso sin horas:

```tsx
      ) : horas.datos.horas.length === 0 ? (
        <>
          <p>No quedan horas ese día. Elige otro.</p>
          {horas.datos.espera && espera}
        </>
      ) : (
```

En `Reservar.tsx`, en `<PasoCuando …>`:

```tsx
          espera={
            dia && (
              <Espera
                key={consulta?.toString()}
                ruta={ruta}
                barberia={portada.nombre}
                pedido={{
                  servicios: eleccion.servicios,
                  barbero: barbero === CUALQUIERA ? null : barbero,
                  fecha: dia,
                }}
                inicial={{
                  nombre: `${datos.nombre} ${datos.apellido}`.trim(),
                  celular: datos.celular,
                }}
                hayCupo={recargarHoras}
              />
            )
          }
```

En `Mensaje.tsx`, agregar a `CODIGOS`: `hay_cupo: 'Se liberó una hora. Elígela arriba.'` y `limite_de_espera: 'Ya estás en espera en 3 días. Escríbele a la barbería.'`. En `Privacidad.tsx`, después del punto «De quien reserva»:

```tsx
          <li>
            <b>Si te anotas en la lista de espera:</b> nombre, celular, el servicio, el barbero y el
            día, para que la barbería te escriba si se libera un cupo. Se borra al pasar ese día.
          </li>
```

- [ ] **Step 5:** `npm test -- Reservar Privacidad`, `npm run lint`. Esperado: PASS.

- [ ] **Step 6: Commit** `feat: pedir aviso cuando el día está lleno`.

---

### Task 4: «En espera» en la agenda

**Files:**
- Create: `web/src/features/agenda/EnEspera.tsx`
- Modify: `web/src/features/agenda/Agenda.tsx`, `mensajes.ts`, `web/src/api/tipos.ts`
- Modify: `web/e2e/datos.ts`, `pantallas.spec.ts`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/agenda/Agenda.test.tsx`

**Interfaces:**
- Consumes: el `GET` y el `DELETE` de la Task 2.
- Produces: `type EnEsperaFila`; `mensajeEspera(e, barberia, fecha, slug): string | null`; `<EnEspera barberia fecha aviso />`, donde `barberia` es `PanelBarberia`.

- [ ] **Step 1: Pruebas que fallan**, en `Agenda.test.tsx`:

```tsx
const ESPERA = [
  { id: 'e1', nombre: 'Laura', celular: '+573000000009', servicio: 'Corte', barbero: null },
  { id: 'e2', nombre: 'Pedro', celular: null, servicio: 'Barba', barbero: 'Santiago' },
];

test('muestra quién espera ese día, con WhatsApp solo si hay celular', async () => {
  api('dueno', { '/v1/barberias/1/espera?fecha=2026-12-26': [200, ESPERA] });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'En espera (2)' });
  const enlaces = screen.getAllByRole('link', { name: 'WhatsApp' });
  expect(enlaces).toHaveLength(1);
  expect(enlaces[0].getAttribute('href')).toContain('https://wa.me/573000000009?text=');
});

test('quitar saca a la persona de la lista', async () => {
  const fetchFalso = api('dueno', {
    '/v1/barberias/1/espera?fecha=2026-12-26': [200, ESPERA],
    'DELETE /v1/barberias/1/espera/e1': [200, { quitada: true }],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Quitar a Laura de la espera' }));
  await screen.findByText('Quitado de la lista');
  expect(fetchFalso.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(true);
});
```

Ajustar la fecha de la ruta y el identificador a los del `api` de ese archivo.

- [ ] **Step 2:** `npm test -- Agenda`. Esperado: FAIL, no existe «En espera (2)».

- [ ] **Step 3:** En `tipos.ts`: `export type EnEsperaFila = Esquemas['EnEsperaRespuesta'];`. En `mensajes.ts`:

```ts
/** El cupo que se liberó (spec 31). Sin celular no hay mensaje. */
export function mensajeEspera(e: EnEsperaFila, barberia: string, fecha: string, slug: string) {
  if (!e.celular) return null;
  const dia = fechaLarga(fecha).toLowerCase();
  const enlace = `${window.location.origin}/b/${slug}`;
  return enlaceE164(
    e.celular,
    `Hola ${e.nombre}, te escribe ${barberia}. Se liberó un cupo el ${dia}. Resérvalo aquí: ${enlace}`,
  );
}
```

- [ ] **Step 4: `EnEspera.tsx`:**

```tsx
import { useEffect, useRef } from 'react';
import type { EnEsperaFila, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Mensaje } from '../../componentes/Mensaje';
import { mensajeEspera } from './mensajes';

interface Props {
  barberia: PanelBarberia;
  fecha: string;
  /** Cambia cuando la agenda se pone al día: la lista también. */
  version: unknown;
  avisar: (aviso: string) => void;
}

export function EnEspera({ barberia, fecha, version, avisar }: Props) {
  const [lista, , recargar] = useRecurso<EnEsperaFila[]>(
    `/barberias/${barberia.id}/espera?fecha=${fecha}`,
  );
  const { enviar, enviando, error } = useEnvio();
  const vista = useRef(version);
  useEffect(() => {
    if (vista.current === version) return;
    vista.current = version;
    recargar();
  }, [version, recargar]);

  // Es un añadido: si no llega, la agenda sigue igual.
  if (lista.estado !== 'listo' || lista.datos.length === 0) return null;

  async function quitar(id: string) {
    const hecho = await enviar(`/barberias/${barberia.id}/espera/${id}`, { metodo: 'DELETE' });
    if (!hecho) return;
    avisar('Quitado de la lista');
    recargar();
  }

  return (
    <section className="max-w-md space-y-2">
      <h2 className="text-xl">En espera ({lista.datos.length})</h2>
      <Mensaje error={error} />
      <ul className="space-y-2">
        {lista.datos.map((e) => {
          const whatsapp = mensajeEspera(e, barberia.nombre, fecha, barberia.slug);
          return (
            <li key={e.id} className="rounded-2xl border-2 border-borde bg-superficie p-3">
              <p className="font-bold break-words">{e.nombre}</p>
              <p className="text-sm break-words text-suave">
                {e.servicio} · {e.barbero ?? 'Cualquiera'}
              </p>
              <div className="mt-2 flex gap-2">
                {whatsapp && (
                  <a
                    className="boton-principal flex-1"
                    href={whatsapp}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    WhatsApp
                  </a>
                )}
                <button
                  type="button"
                  className="boton flex-1"
                  aria-label={`Quitar a ${e.nombre} de la espera`}
                  disabled={enviando}
                  onClick={() => void quitar(e.id)}
                >
                  Quitar
                </button>
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
```

- [ ] **Step 5:** En `Agenda.tsx`, antes del bloque `{cita && (`:

```tsx
      {!llegando && (
        <EnEspera barberia={barberia} fecha={datos.fecha} version={dia.datos} avisar={setAviso} />
      )}
```

`dia.datos` cambia de objeto en cada `recargar` (también al llegar la señal de una inscripción), así que la lista se actualiza sola.

- [ ] **Step 6: Playwright.** En `e2e/datos.ts`: agregar `'/v1/barberias/1/espera'` con dos entradas de nombre y servicio largos (una sin celular), y un caso `'dia-lleno'` en `Caso` que cambie la disponibilidad a `{ horas: [], espera: true }`. En `pantallas.spec.ts`, junto a `reservaCompleta`, una función `diaLleno` que elija servicio, barbero y día igual que ella y pulse «Avísenme si se libera», y la entrada `{ ruta: B, sinSesion: true, caso: 'dia-lleno', antes: diaLleno }`. La agenda con lista ya queda cubierta por `${B}/panel`.

- [ ] **Step 7:** En `pendientes.md`, en «Siguiente»:

```markdown
| Probar en celular la lista de espera | Spec 31: anotarse en un día lleno, verlo en la agenda y escribirle |
```

- [ ] **Step 8:** En `web/`: `npm run lint`, `npm test`, `npm run build`, `npx playwright test e2e/pantallas.spec.ts`. Esperado: PASS.

- [ ] **Step 9: Commit** `feat: ver y avisar la lista de espera en la agenda`.

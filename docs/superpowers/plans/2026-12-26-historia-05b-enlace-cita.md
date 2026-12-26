# Plan: reserva en línea, tanda 2 (enlace de la cita)

> **Para quien ejecute:** usar `superpowers:executing-plans`, tarea por tarea, con TDD y un commit por tarea. Las casillas (`- [ ]`) marcan el avance.

**Objetivo:** cada cita tiene un enlace privado (`/c#codigo`) desde el que el cliente la consulta, confirma que asiste o la cancela; el equipo lo ve en la agenda y lo envía por WhatsApp.

**Arquitectura:** la regla de qué se puede hacer vive en `domain`; `application` tiene un caso de uso nuevo (`Enlaces`) con dos puertos (`RepositorioEnlace`, `FirmaDeEnlaces`); el adaptador de PostgreSQL usa el rol `parce_publico` con permisos mínimos; el código lleva barbería, cita y HMAC, y no se guarda.

**Tecnologías:** Rust (axum, sqlx, aws-lc-rs, base64), PostgreSQL con RLS, React, Vite, Tailwind, Vitest, Playwright.

**Fuentes:** [spec 07f](../specs/2026-12-26-07f-perfil-barbero-enlace-cita-design.md) §3, §4 y §6, y el prototipo aprobado `docs/prototipos/07c/enlace.html`, que manda en textos y aspecto.

**Rama:** `feature/enlace-cita` (ya existe, con el prototipo).

## Restricciones globales

- El código viaja en la cabecera `X-Codigo-Cita`, nunca en la ruta ni en la consulta, y no se escribe en registros ni en mensajes de error.
- El enlace muestra barbería, servicio, barbero, día, hora, estado, valor y primer nombre. Nunca apellido, celular ni nota.
- Abrir el enlace no cambia nada. Repetir una acción no es un error.
- Código inválido, alterado o inexistente: la misma respuesta, `cita_no_encontrada` (404). Fuera de plazo: `plazo_vencido` (409).
- El enlace funciona aunque la barbería esté suspendida o vencida.
- Sin desplazamiento horizontal desde 320 px, controles de 44 px como mínimo, sin emojis: solo iconos `lucide-react` y badges.
- En las pantallas, usar las skills `impeccable` y `frontend-design`.
- Antes de cada commit, en `backend/`: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; en `web/`: `npm run lint`, `npm test`, `npm run build`. Prettier solo en los archivos tocados: `npx prettier --write --single-quote --print-width 100 <archivos>`.
- Si la API local está corriendo, compilar con `CARGO_TARGET_DIR=target/agendar`. PostgreSQL local está en el puerto 5433.
- No agregar `backend/.sqlx/` a ningún commit.
- Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

**Para una tanda posterior (no hacer aquí):** cuando exista la anonimización de clientes (spec 08), debe invalidar el enlace.

## Mapa de archivos

| Archivo | Responsabilidad |
|---|---|
| `domain/src/enlace.rs` (nuevo) | Qué acción vale según estado y hora |
| `domain/src/cita.rs` | `QuienCancela` |
| `application/src/enlace.rs` (nuevo) | Puertos y casos de uso del enlace |
| `infrastructure/src/enlace.rs` (nuevo) | Firma HMAC del código |
| `infrastructure/src/postgres/enlace.rs` (nuevo) | Lectura y acciones con `parce_publico` |
| `migrations/0008_enlace.sql` (nuevo) | Columnas, disparador, permisos y políticas |
| `api/src/enlace.rs` (nuevo) | Las tres rutas públicas |
| `web/src/api/enlace.ts` (nuevo) | La URL del enlace |
| `web/src/features/reserva/{Boleto,Encabezado}.tsx` (nuevos) | Tiquete y encabezado, compartidos |
| `web/src/features/cita/Cita.tsx` (nuevo) | La página `/c` |

---

## Tarea 1: las reglas del enlace

**Archivos:** crear `backend/crates/domain/src/enlace.rs`; modificar `domain/src/cita.rs` y `domain/src/lib.rs`.

**Produce:**

```rust
pub enum QuienCancela { Dueno, Barbero, Cliente }   // codigo() / desde_codigo()
pub enum Respuesta { Aplicar, Repetida, PlazoVencido, NoValida }
pub fn confirmar_asistencia(estado: EstadoCita, asiste: bool, pasada: bool) -> Respuesta;
pub fn cancelar_desde_enlace(estado: EstadoCita, pasada: bool, en_plazo: bool) -> Respuesta;
pub fn antes_de(fecha: Fecha, minuto: u16, minutos: u32) -> (Fecha, u16);
```

- [ ] **Paso 1: escribir las pruebas** en `domain/src/enlace.rs`:

```rust
//! Lo que se puede hacer desde el enlace de una cita (spec 07f, §3).

use crate::{EstadoCita, Fecha};

#[cfg(test)]
mod tests {
    use super::*;
    use EstadoCita::*;
    use Respuesta::*;

    #[test]
    fn se_confirma_una_cita_en_pie_que_no_ha_pasado() {
        for estado in [Reservada, Confirmada] {
            assert_eq!(confirmar_asistencia(estado, false, false), Aplicar);
            assert_eq!(confirmar_asistencia(estado, false, true), NoValida);
            assert_eq!(confirmar_asistencia(estado, true, true), Repetida);
        }
        for estado in [Cancelada, Completada, NoAsistio] {
            assert_eq!(confirmar_asistencia(estado, false, false), NoValida);
        }
    }

    #[test]
    fn se_cancela_dentro_del_plazo_y_repetir_no_falla() {
        for estado in [Reservada, Confirmada] {
            assert_eq!(cancelar_desde_enlace(estado, false, true), Aplicar);
            assert_eq!(cancelar_desde_enlace(estado, false, false), PlazoVencido);
            assert_eq!(cancelar_desde_enlace(estado, true, false), NoValida);
        }
        assert_eq!(cancelar_desde_enlace(Cancelada, true, false), Repetida);
        for estado in [Completada, NoAsistio] {
            assert_eq!(cancelar_desde_enlace(estado, false, true), NoValida);
        }
    }

    #[test]
    fn el_plazo_puede_caer_el_dia_anterior() {
        let dia = |f| Fecha::desde_iso(f).unwrap();
        assert_eq!(antes_de(dia("2026-12-29"), 900, 120), (dia("2026-12-29"), 780));
        assert_eq!(antes_de(dia("2026-12-29"), 60, 120), (dia("2026-12-28"), 1380));
        assert_eq!(antes_de(dia("2027-01-01"), 540, 2880), (dia("2026-12-30"), 540));
        assert_eq!(antes_de(dia("2026-12-29"), 540, 0), (dia("2026-12-29"), 540));
    }
}
```

Y en el módulo de pruebas de `domain/src/cita.rs`:

```rust
    #[test]
    fn quien_cancela_va_y_vuelve() {
        for quien in [QuienCancela::Dueno, QuienCancela::Barbero, QuienCancela::Cliente] {
            assert_eq!(QuienCancela::desde_codigo(quien.codigo()), Some(quien));
        }
        assert_eq!(QuienCancela::desde_codigo("otro"), None);
    }
```

- [ ] **Paso 2:** agregar `mod enlace;` y `pub use enlace::*;` en `domain/src/lib.rs` (siguiendo la forma que ya usa ese archivo) y correr `cargo test -p domain`. Esperado: no compila, faltan las funciones.

- [ ] **Paso 3: implementar.** En `enlace.rs`, encima de las pruebas:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Respuesta {
    Aplicar,
    /// Ya estaba hecho: se responde bien sin tocar nada.
    Repetida,
    PlazoVencido,
    NoValida,
}

fn en_pie(estado: EstadoCita) -> bool {
    matches!(estado, EstadoCita::Reservada | EstadoCita::Confirmada)
}

pub fn confirmar_asistencia(estado: EstadoCita, asiste: bool, pasada: bool) -> Respuesta {
    if en_pie(estado) && asiste {
        Respuesta::Repetida
    } else if en_pie(estado) && !pasada {
        Respuesta::Aplicar
    } else {
        Respuesta::NoValida
    }
}

pub fn cancelar_desde_enlace(estado: EstadoCita, pasada: bool, en_plazo: bool) -> Respuesta {
    if estado == EstadoCita::Cancelada {
        Respuesta::Repetida
    } else if !en_pie(estado) || pasada {
        Respuesta::NoValida
    } else if en_plazo {
        Respuesta::Aplicar
    } else {
        Respuesta::PlazoVencido
    }
}

/// El momento que queda `minutos` antes de ese. Sirve para decirlo, no para decidir.
pub fn antes_de(fecha: Fecha, minuto: u16, minutos: u32) -> (Fecha, u16) {
    let total = i64::from(fecha.dias()) * 1440 + i64::from(minuto) - i64::from(minutos);
    (
        Fecha::desde_dias(total.div_euclid(1440) as i32),
        total.rem_euclid(1440) as u16,
    )
}
```

En `cita.rs`, después de `PermisosBarbero`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuienCancela {
    Dueno,
    Barbero,
    /// Desde el enlace de la cita.
    Cliente,
}

impl QuienCancela {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Dueno => "dueno",
            Self::Barbero => "barbero",
            Self::Cliente => "cliente",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [Self::Dueno, Self::Barbero, Self::Cliente]
            .into_iter()
            .find(|q| q.codigo() == codigo)
    }
}
```

- [ ] **Paso 4:** `cargo test -p domain` (pasa) y `cargo llvm-cov -p domain --fail-under-lines 90`.
- [ ] **Paso 5:** commit `feat: reglas del enlace de la cita`.

## Tarea 2: los casos de uso del enlace

**Archivos:** crear `backend/crates/application/src/enlace.rs` y `application/tests/enlace.rs`; modificar `application/src/{lib.rs,identidad.rs}` y `api/src/errores.rs`.

**Consume:** todo lo de la tarea 1.

**Produce:**

```rust
pub trait FirmaDeEnlaces: Send + Sync {
    fn codigo(&self, barberia: Uuid, cita: Uuid) -> String;
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)>;
}
pub struct CitaEnlace { /* abajo */ }
pub enum AccionEnlace { Asistir, Cancelar }
pub trait RepositorioEnlace { cita(..); aplicar(..); }
pub struct VistaEnlace { pub cita: CitaEnlace, pub hoy: Fecha, pub pasada: bool, pub en_plazo: bool, pub cancelar_hasta: (Fecha, u16) }
impl Enlaces {
    pub fn new(repositorio, firma, reloj) -> Self;
    pub fn con_senal(self, senal) -> Self;
    pub fn codigo(&self, barberia: Uuid, cita: Uuid) -> String;
    pub async fn ver(&self, codigo: &str) -> Result<VistaEnlace, ErrorAcceso>;
    pub async fn confirmar(&self, codigo: &str, visto: &str) -> Result<VistaEnlace, ErrorAcceso>;
    pub async fn cancelar(&self, codigo: &str, visto: &str) -> Result<VistaEnlace, ErrorAcceso>;
}
```

`visto` es el `inicio_utc` que mostraba la página: si el equipo movió la cita entre tanto, la acción no se aplica a una hora que el cliente no vio.

- [ ] **Paso 1: escribir las pruebas** en `application/tests/enlace.rs`:

```rust
//! El enlace de la cita, con un repositorio falso.

use std::sync::{Arc, Mutex};

use application::{
    AccionEnlace, CitaEnlace, Enlaces, ErrorAcceso, ErrorRepositorio, FirmaDeEnlaces, Reloj,
    RepositorioEnlace,
};
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, QuienCancela};
use uuid::Uuid;

const BARBERIA: Uuid = Uuid::from_u128(1);
const CITA: Uuid = Uuid::from_u128(2);
const INICIO: &str = "2026-12-29T20:00:00Z";

fn dia(fecha: &str) -> Fecha {
    Fecha::desde_iso(fecha).unwrap()
}

/// Hoy es el 29; `ahora` es el minuto del día.
struct RelojFijo {
    ahora: u16,
}

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        dia("2026-12-29")
    }
    fn ahora(&self, _: &str, adelanto_min: i32) -> (Fecha, u16) {
        let total = i32::from(self.ahora) + adelanto_min;
        (
            dia("2026-12-29").mas_dias(total / 1440),
            (total % 1440) as u16,
        )
    }
}

struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, _: Uuid, _: Uuid) -> String {
        "bueno".into()
    }
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        (codigo == "bueno").then_some((BARBERIA, CITA))
    }
}

/// La cita es hoy a las 15:00 y el plazo, de dos horas.
fn cita() -> CitaEnlace {
    CitaEnlace {
        slug: "el-corte".into(),
        barberia: "El Corte".into(),
        whatsapp: None,
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        plazo_h: 2,
        senal: Uuid::from_u128(3),
        nombre: "Camila".into(),
        servicio: "Corte".into(),
        barbero: "Santiago".into(),
        precio: 20_000,
        duracion_min: 30,
        fecha: dia("2026-12-29"),
        inicio: 900,
        inicio_utc: INICIO.into(),
        estado: EstadoCita::Confirmada,
        cancelada_por: None,
        asiste: false,
        movida: false,
    }
}

struct Repo(Mutex<CitaEnlace>, Mutex<u32>);

#[async_trait]
impl RepositorioEnlace for Repo {
    async fn cita(&self, _: Uuid, id: Uuid) -> Result<Option<CitaEnlace>, ErrorRepositorio> {
        Ok((id == CITA).then(|| self.0.lock().unwrap().clone()))
    }
    async fn aplicar(
        &self,
        _: Uuid,
        _: Uuid,
        accion: AccionEnlace,
        _: &str,
    ) -> Result<bool, ErrorRepositorio> {
        *self.1.lock().unwrap() += 1;
        let mut cita = self.0.lock().unwrap();
        match accion {
            AccionEnlace::Asistir => cita.asiste = true,
            AccionEnlace::Cancelar => {
                cita.estado = EstadoCita::Cancelada;
                cita.cancelada_por = Some(QuienCancela::Cliente);
            }
        }
        Ok(true)
    }
}

fn casos(ahora: u16, cita: CitaEnlace) -> (Enlaces, Arc<Repo>) {
    let repo = Arc::new(Repo(Mutex::new(cita), Mutex::new(0)));
    let enlaces = Enlaces::new(repo.clone(), Arc::new(Firma), Arc::new(RelojFijo { ahora }));
    (enlaces, repo)
}

#[tokio::test]
async fn un_codigo_ajeno_no_abre_nada() {
    let (enlaces, _) = casos(600, cita());
    assert!(matches!(
        enlaces.ver("otro").await,
        Err(ErrorAcceso::CitaNoEncontrada)
    ));
}

#[tokio::test]
async fn antes_del_plazo_se_confirma_y_se_cancela_una_sola_vez() {
    let (enlaces, repo) = casos(600, cita());
    let vista = enlaces.ver("bueno").await.unwrap();
    assert!(vista.en_plazo && !vista.pasada);
    assert_eq!(vista.cancelar_hasta, (dia("2026-12-29"), 780));
    assert!(enlaces.confirmar("bueno", INICIO).await.unwrap().cita.asiste);
    enlaces.confirmar("bueno", INICIO).await.unwrap();
    let cancelada = enlaces.cancelar("bueno", INICIO).await.unwrap();
    assert_eq!(cancelada.cita.estado, EstadoCita::Cancelada);
    enlaces.cancelar("bueno", INICIO).await.unwrap();
    assert_eq!(*repo.1.lock().unwrap(), 2);
}

#[tokio::test]
async fn el_plazo_se_cumple_al_minuto() {
    let (enlaces, _) = casos(780, cita());
    assert!(enlaces.ver("bueno").await.unwrap().en_plazo);
    let (enlaces, repo) = casos(781, cita());
    assert!(matches!(
        enlaces.cancelar("bueno", INICIO).await,
        Err(ErrorAcceso::PlazoVencido)
    ));
    assert_eq!(*repo.1.lock().unwrap(), 0);
    assert!(enlaces.confirmar("bueno", INICIO).await.unwrap().cita.asiste);
}

#[tokio::test]
async fn una_cita_pasada_solo_se_consulta() {
    let (enlaces, _) = casos(900, cita());
    assert!(enlaces.ver("bueno").await.unwrap().pasada);
    for resultado in [
        enlaces.confirmar("bueno", INICIO).await,
        enlaces.cancelar("bueno", INICIO).await,
    ] {
        assert!(matches!(resultado, Err(ErrorAcceso::CitaCambio)));
    }
}

#[tokio::test]
async fn no_se_actua_sobre_una_hora_que_no_se_vio() {
    let (enlaces, repo) = casos(600, cita());
    let vieja = "2026-12-28T20:00:00Z";
    for resultado in [
        enlaces.confirmar("bueno", vieja).await,
        enlaces.cancelar("bueno", vieja).await,
    ] {
        assert!(matches!(resultado, Err(ErrorAcceso::CitaCambio)));
    }
    assert_eq!(*repo.1.lock().unwrap(), 0);
}
```

- [ ] **Paso 2:** `cargo test -p application --test enlace`. Esperado: no compila.

- [ ] **Paso 3: implementar** `application/src/enlace.rs`:

```rust
//! El enlace privado de una cita (spec 07f, §3). Sin sesión: el código es la llave.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    EstadoCita, Fecha, QuienCancela, Respuesta, antes_de, cancelar_desde_enlace,
    confirmar_asistencia,
};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Reloj, SenalDeCambios, SinSenal};

pub trait FirmaDeEnlaces: Send + Sync {
    fn codigo(&self, barberia: Uuid, cita: Uuid) -> String;
    /// `None` si no lo firmó este servidor.
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)>;
}

/// Lo que se puede mostrar a quien tiene el enlace: ni apellido, ni celular, ni nota.
#[derive(Debug, Clone)]
pub struct CitaEnlace {
    /// Para reservar otra.
    pub slug: String,
    pub barberia: String,
    pub whatsapp: Option<String>,
    pub zona_horaria: String,
    pub moneda: String,
    pub plazo_h: i32,
    pub senal: Uuid,
    pub nombre: String,
    pub servicio: String,
    pub barbero: String,
    pub precio: i64,
    pub duracion_min: i32,
    pub fecha: Fecha,
    pub inicio: u16,
    /// `AAAA-MM-DDTHH:MM:SSZ`.
    pub inicio_utc: String,
    pub estado: EstadoCita,
    pub cancelada_por: Option<QuienCancela>,
    pub asiste: bool,
    /// El equipo le cambió la hora alguna vez.
    pub movida: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionEnlace {
    Asistir,
    Cancelar,
}

#[async_trait]
pub trait RepositorioEnlace: Send + Sync {
    async fn cita(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<CitaEnlace>, ErrorRepositorio>;

    /// Aplica y audita solo si sigue en pie y empieza en `inicio_utc`; `false` si ya cambió.
    async fn aplicar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        accion: AccionEnlace,
        inicio_utc: &str,
    ) -> Result<bool, ErrorRepositorio>;
}

pub struct VistaEnlace {
    pub cita: CitaEnlace,
    pub hoy: Fecha,
    pub pasada: bool,
    /// Todavía se puede cancelar.
    pub en_plazo: bool,
    pub cancelar_hasta: (Fecha, u16),
}

pub struct Enlaces {
    repositorio: Arc<dyn RepositorioEnlace>,
    firma: Arc<dyn FirmaDeEnlaces>,
    reloj: Arc<dyn Reloj>,
    senal: Arc<dyn SenalDeCambios>,
}

impl Enlaces {
    pub fn new(
        repositorio: Arc<dyn RepositorioEnlace>,
        firma: Arc<dyn FirmaDeEnlaces>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            repositorio,
            firma,
            reloj,
            senal: Arc::new(SinSenal),
        }
    }

    pub fn con_senal(mut self, senal: Arc<dyn SenalDeCambios>) -> Self {
        self.senal = senal;
        self
    }

    pub fn codigo(&self, barberia: Uuid, cita: Uuid) -> String {
        self.firma.codigo(barberia, cita)
    }

    pub async fn ver(&self, codigo: &str) -> Result<VistaEnlace, ErrorAcceso> {
        let (barberia, id) = self.leer(codigo)?;
        self.vista(barberia, id).await
    }

    pub async fn confirmar(&self, codigo: &str, visto: &str) -> Result<VistaEnlace, ErrorAcceso> {
        self.actuar(codigo, visto, AccionEnlace::Asistir).await
    }

    pub async fn cancelar(&self, codigo: &str, visto: &str) -> Result<VistaEnlace, ErrorAcceso> {
        self.actuar(codigo, visto, AccionEnlace::Cancelar).await
    }

    fn leer(&self, codigo: &str) -> Result<(Uuid, Uuid), ErrorAcceso> {
        self.firma.leer(codigo).ok_or(ErrorAcceso::CitaNoEncontrada)
    }

    async fn vista(&self, barberia: Uuid, id: Uuid) -> Result<VistaEnlace, ErrorAcceso> {
        let cita = self
            .repositorio
            .cita(barberia, id)
            .await?
            .ok_or(ErrorAcceso::CitaNoEncontrada)?;
        let empieza = (cita.fecha, cita.inicio);
        let zona = &cita.zona_horaria;
        // Validado al guardarse: de 0 a 48 horas.
        let plazo_min = cita.plazo_h * 60;
        Ok(VistaEnlace {
            hoy: self.reloj.hoy(zona),
            pasada: self.reloj.ahora(zona, 0) >= empieza,
            en_plazo: self.reloj.ahora(zona, plazo_min) <= empieza,
            cancelar_hasta: antes_de(
                cita.fecha,
                cita.inicio,
                u32::try_from(plazo_min).unwrap_or(0),
            ),
            cita,
        })
    }

    async fn actuar(
        &self,
        codigo: &str,
        visto: &str,
        accion: AccionEnlace,
    ) -> Result<VistaEnlace, ErrorAcceso> {
        let (barberia, id) = self.leer(codigo)?;
        let vista = self.vista(barberia, id).await?;
        match decidir(&vista, accion) {
            Respuesta::Repetida => return Ok(vista),
            Respuesta::PlazoVencido => return Err(ErrorAcceso::PlazoVencido),
            Respuesta::NoValida => return Err(ErrorAcceso::CitaCambio),
            Respuesta::Aplicar => {}
        }
        if vista.cita.inicio_utc != visto {
            return Err(ErrorAcceso::CitaCambio);
        }
        if !self
            .repositorio
            .aplicar(barberia, id, accion, visto)
            .await?
        {
            // Dos toques a la vez: el segundo encuentra que ya está.
            let ahora = self.vista(barberia, id).await?;
            return match decidir(&ahora, accion) {
                Respuesta::Repetida => Ok(ahora),
                _ => Err(ErrorAcceso::CitaCambio),
            };
        }
        self.senal.avisar(vista.cita.senal).await;
        self.vista(barberia, id).await
    }
}

fn decidir(v: &VistaEnlace, accion: AccionEnlace) -> Respuesta {
    match accion {
        AccionEnlace::Asistir => confirmar_asistencia(v.cita.estado, v.cita.asiste, v.pasada),
        AccionEnlace::Cancelar => cancelar_desde_enlace(v.cita.estado, v.pasada, v.en_plazo),
    }
}
```

En `lib.rs`: `mod enlace;` y

```rust
pub use enlace::{
    AccionEnlace, CitaEnlace, Enlaces, FirmaDeEnlaces, RepositorioEnlace, VistaEnlace,
};
```

En `identidad.rs`, dentro de `ErrorAcceso`, antes de `DatoNoValido`:

```rust
    #[error("no encontramos esa cita")]
    CitaNoEncontrada,
    #[error("ya pasó el plazo para cancelar")]
    PlazoVencido,
```

En `api/src/errores.rs`, en el `match`:

```rust
            CitaNoEncontrada => (StatusCode::NOT_FOUND, "cita_no_encontrada"),
            PlazoVencido => (StatusCode::CONFLICT, "plazo_vencido"),
```

- [ ] **Paso 4:** `cargo test -p application`. Esperado: pasa.
- [ ] **Paso 5:** commit `feat: casos de uso del enlace de la cita`.

## Tarea 3: la firma del código

**Archivos:** crear `backend/crates/infrastructure/src/enlace.rs` y `infrastructure/tests/enlace.rs`; modificar `infrastructure/{Cargo.toml,src/lib.rs}` y `backend/Cargo.lock`.

**Consume:** `application::FirmaDeEnlaces`.

**Produce:** `infrastructure::enlace::FirmaHmac::new(secreto: &str) -> Result<FirmaHmac, String>`. El código mide 86 caracteres.

- [ ] **Paso 1: prueba** en `infrastructure/tests/enlace.rs`:

```rust
use application::FirmaDeEnlaces;
use infrastructure::enlace::FirmaHmac;
use uuid::Uuid;

const SECRETO: &str = "secreto-de-prueba-de-32-caracteres!!";

#[test]
fn solo_abre_lo_que_firmo_con_su_clave() {
    let firma = FirmaHmac::new(SECRETO).unwrap();
    let (barberia, cita) = (Uuid::new_v4(), Uuid::new_v4());
    let codigo = firma.codigo(barberia, cita);
    assert_eq!(codigo.len(), 86);
    assert_eq!(firma.leer(&codigo), Some((barberia, cita)));

    for posicion in [0, 30, 60, 85] {
        let mut alterado = codigo.clone().into_bytes();
        alterado[posicion] = if alterado[posicion] == b'A' { b'B' } else { b'A' };
        assert_eq!(firma.leer(&String::from_utf8(alterado).unwrap()), None);
    }
    for malo in ["", "corto", &"ñ".repeat(43), &"=".repeat(86)] {
        assert_eq!(firma.leer(malo), None);
    }
    let otra = FirmaHmac::new("otro-secreto-de-prueba-de-32-letras!").unwrap();
    assert_eq!(otra.leer(&codigo), None);
}

#[test]
fn una_clave_corta_no_sirve() {
    assert!(FirmaHmac::new("corta").is_err());
}
```

- [ ] **Paso 2:** `cargo test -p infrastructure --test enlace`. Esperado: no compila.

- [ ] **Paso 3:** en `infrastructure/Cargo.toml`, pasar `aws-lc-rs = "1"` y `base64 = "0.22"` de `[dev-dependencies]` a `[dependencies]` (siguen disponibles para las pruebas). En `lib.rs`: `pub mod enlace;`. Crear `src/enlace.rs`:

```rust
//! El código del enlace de una cita: barbería, cita y su HMAC-SHA-256. No se guarda.

use application::FirmaDeEnlaces;
use aws_lc_rs::hmac;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use uuid::Uuid;

/// 64 bytes en base64 sin relleno.
const LARGO: usize = 86;

pub struct FirmaHmac(hmac::Key);

impl FirmaHmac {
    pub fn new(secreto: &str) -> Result<Self, String> {
        if secreto.len() < 32 {
            return Err("ENLACE_SECRETO necesita al menos 32 caracteres".into());
        }
        Ok(Self(hmac::Key::new(hmac::HMAC_SHA256, secreto.as_bytes())))
    }
}

impl FirmaDeEnlaces for FirmaHmac {
    fn codigo(&self, barberia: Uuid, cita: Uuid) -> String {
        let mut bytes = [barberia.as_bytes().as_slice(), cita.as_bytes()].concat();
        let marca = hmac::sign(&self.0, &bytes);
        bytes.extend_from_slice(marca.as_ref());
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        if codigo.len() != LARGO {
            return None;
        }
        let bytes = URL_SAFE_NO_PAD.decode(codigo).ok()?;
        let (datos, marca) = bytes.split_at_checked(32)?;
        hmac::verify(&self.0, datos, marca).ok()?;
        Some((
            Uuid::from_slice(&datos[..16]).ok()?,
            Uuid::from_slice(&datos[16..]).ok()?,
        ))
    }
}
```

- [ ] **Paso 4:** `cargo test -p infrastructure --test enlace`. Esperado: 2 pasan.
- [ ] **Paso 5:** commit (con `Cargo.lock`) `feat: firmar el código del enlace`.

## Tarea 4: la migración

**Archivos:** crear `backend/migrations/0008_enlace.sql`; modificar `infrastructure/tests/esquema_reservas.rs`.

**Produce:** columnas `cita.asistencia_en timestamptz` y `cita.movida boolean`; `cancelada_por` admite `cliente`; `parce_publico` cambia solo la cita puesta en `app.cita`.

- [ ] **Paso 1: pruebas.** En `el_publico_no_lee_datos_privados_ni_modifica`: quitar de `prohibidas` la línea `"UPDATE cita SET estado = 'cancelada'"`, quitar `"SELECT nombre FROM cita"` si estuviera, y agregar `"UPDATE cita SET periodo = periodo"` y `"UPDATE cita SET precio = 0"`. Agregar al final del archivo:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_solo_cambia_la_cita_de_su_enlace(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let otra = id(
        &dueno,
        format!("{} RETURNING id", cita(&a, "11:00", "11:30", "confirmada")),
    )
    .await;
    let mut c = publico(&opciones).await;
    let sin_cita = [("app.barberia_id", a.barberia.to_string())];
    let con_cita = [
        ("app.barberia_id", a.barberia.to_string()),
        ("app.cita", otra.to_string()),
    ];
    let cancelar = "UPDATE cita SET estado = 'cancelada', cancelada_por = 'cliente'";
    assert_eq!(como(&mut c, &sin_cita, cancelar).await.unwrap(), 0);
    assert_eq!(como(&mut c, &con_cita, cancelar).await.unwrap(), 1);
    let asistir = "UPDATE cita SET asistencia_en = now()";
    assert_eq!(como(&mut c, &con_cita, asistir).await.unwrap(), 1);
    for prohibida in [
        "UPDATE cita SET estado = 'completada'",
        "UPDATE cita SET estado = 'cancelada', cancelada_por = 'dueno'",
    ] {
        assert!(como(&mut c, &con_cita, prohibida).await.is_err(), "{prohibida}");
    }
    let auditar = format!(
        "INSERT INTO auditoria (barberia_id, accion) VALUES ('{}', 'cita_cancelada')",
        a.barberia
    );
    assert_eq!(como(&mut c, &con_cita, &auditar).await.unwrap(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn mover_o_cancelar_borra_la_asistencia(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    sembrar(&dueno, "a").await;
    let poner = "UPDATE cita SET asistencia_en = now()";
    let leer = |que: &str| format!("SELECT {que} FROM cita");
    let asiste = leer("asistencia_en IS NOT NULL");
    for (cambio, movida) in [
        ("UPDATE cita SET periodo = tstzrange('2026-12-28 14:00Z', '2026-12-28 14:30Z')", true),
        ("UPDATE cita SET estado = 'cancelada'", false),
    ] {
        sqlx::query("UPDATE cita SET movida = false, estado = 'confirmada'")
            .execute(&dueno)
            .await
            .unwrap();
        sqlx::query(poner).execute(&dueno).await.unwrap();
        sqlx::query(cambio).execute(&dueno).await.unwrap();
        let quedo: bool = sqlx::query_scalar(AssertSqlSafe(asiste.clone()))
            .fetch_one(&dueno)
            .await
            .unwrap();
        assert!(!quedo, "{cambio}");
        let cambio_de_hora: bool = sqlx::query_scalar(AssertSqlSafe(leer("movida")))
            .fetch_one(&dueno)
            .await
            .unwrap();
        assert_eq!(cambio_de_hora, movida, "{cambio}");
    }
}
```

- [ ] **Paso 2:** `cargo test -p infrastructure --test esquema_reservas`. Esperado: fallan las dos nuevas (no existe `asistencia_en`).

- [ ] **Paso 3: crear** `migrations/0008_enlace.sql`:

```sql
-- El enlace de la cita (spec 07f): el cliente confirma que asiste o cancela sin cuenta.
ALTER TABLE cita
  ADD COLUMN asistencia_en timestamptz,
  ADD COLUMN movida boolean NOT NULL DEFAULT false;

ALTER TABLE cita DROP CONSTRAINT cita_cancelada_por_check,
  ADD CONSTRAINT cita_cancelada_por_check
    CHECK (cancelada_por IN ('dueno', 'barbero', 'cliente'));

-- Si cambia la hora o se cancela, lo que el cliente confirmó ya no vale.
CREATE FUNCTION cita_olvida_asistencia() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF lower(NEW.periodo) <> lower(OLD.periodo) THEN
    NEW.movida := true;
    NEW.asistencia_en := NULL;
  END IF;
  IF NEW.estado = 'cancelada' THEN
    NEW.asistencia_en := NULL;
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_asistencia BEFORE UPDATE OF periodo, estado ON cita
  FOR EACH ROW EXECUTE FUNCTION cita_olvida_asistencia();

GRANT SELECT (nombre, cancelada_por, asistencia_en, movida),
      UPDATE (estado, cancelada_por, asistencia_en) ON cita TO parce_publico;
GRANT SELECT (plazo_cancelacion_h) ON barberia TO parce_publico;

-- Solo la cita cuyo código se presentó, aunque la API se equivoque.
CREATE POLICY publico_cambiar ON cita FOR UPDATE TO parce_publico
  USING (barberia_id = ctx_barberia() AND id::text = current_setting('app.cita', true)
    AND estado IN ('reservada', 'confirmada'))
  WITH CHECK (barberia_id = ctx_barberia() AND id::text = current_setting('app.cita', true)
    AND (estado IN ('reservada', 'confirmada')
      OR (estado = 'cancelada' AND cancelada_por = 'cliente')));

CREATE POLICY publico_auditar_enlace ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL
    AND accion IN ('cita_cancelada', 'asistencia_confirmada'));
```

- [ ] **Paso 4:** `cargo test -p infrastructure`. Esperado: pasa. Si `cita_cancelada_por_check` no es el nombre de la restricción, la migración falla y dice cuál: corregirlo.
- [ ] **Paso 5:** aplicar la migración a la base local (la necesitan las consultas de las tareas siguientes al compilar): en `backend/`, `sqlx migrate run` con el `DATABASE_URL` de `backend/.env`.
- [ ] **Paso 6:** commit `feat: guardar la asistencia y dejar cancelar al cliente`.

## Tarea 5: la agenda entiende al cliente

**Archivos:** `application/src/{puertos_agenda.rs,agenda.rs,agendar.rs}`, `application/tests/agenda.rs`, `infrastructure/src/postgres/agenda.rs`, `infrastructure/tests/agenda.rs`, `api/src/{agenda.rs,main.rs}`, `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/features/agenda/Columna.tsx` (solo el texto de quién canceló).

**Produce:** `CitaAgenda.cancelada_por: Option<QuienCancela>`, `CitaAgenda.asiste: bool`, `CitaAgenda.codigo: Option<String>` (solo si la persona ve el celular y la cita tiene celular), `Agenda::con_enlaces(Arc<dyn FirmaDeEnlaces>) -> Agenda`. En la API, `asiste: boolean`, `codigo?: string` y `cancelada_por?: "dueno" | "barbero" | "cliente"`.

- [ ] **Paso 1: pruebas.** En `application/tests/agenda.rs`: agregar `asiste: false, codigo: None,` a la función `cita`, una firma falsa y la prueba:

```rust
struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, _: Uuid, cita: Uuid) -> String {
        format!("codigo-{cita}")
    }
    fn leer(&self, _: &str) -> Option<(Uuid, Uuid)> {
        None
    }
}

#[tokio::test]
async fn el_codigo_del_enlace_va_solo_con_el_celular() {
    let (agenda, _) = casos(Rol::Dueno, Repo::default());
    let agenda = agenda.con_enlaces(Arc::new(Firma));
    let dia = agenda.dia(TOKEN, BARBERIA, None).await.unwrap();
    assert_eq!(dia.citas[0].codigo, Some(format!("codigo-{MIA}")));

    let (agenda, _) = casos(Rol::Barbero, con(PermisosBarbero::default()));
    let agenda = agenda.con_enlaces(Arc::new(Firma));
    let dia = agenda.dia(TOKEN, BARBERIA, None).await.unwrap();
    assert!(dia.citas.iter().all(|c| c.codigo.is_none() && c.celular.is_none()));
}
```

Usar los nombres que ese archivo ya tenga para el token y la barbería (si no hay constantes `TOKEN` y `BARBERIA`, escribir los mismos valores que usan las demás pruebas).

En `infrastructure/tests/agenda.rs`, cambiar `Some(Rol::Barbero)` por `Some(QuienCancela::Barbero)`.

En `api/tests/agenda.rs`:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn la_agenda_lee_lo_que_hizo_el_cliente(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones.clone()).await;
    let (_, fecha) = con_reserva(&p.app, &p.mia).await;
    let ruta = format!("{}/agenda?fecha={fecha}", p.mia);
    let dueno = PgPool::connect_with(opciones).await.unwrap();

    sqlx::query("UPDATE cita SET asistencia_en = now()")
        .execute(&dueno)
        .await
        .unwrap();
    let (_, dia) = pedir(&p.app, Method::GET, &ruta, ANA, Value::Null).await;
    assert_eq!(dia["citas"][0]["asiste"], true, "{dia}");
    assert_eq!(dia["citas"][0]["codigo"].as_str().unwrap().len(), 86);
    let (_, suyo) = pedir(&p.app, Method::GET, &ruta, SANTI, Value::Null).await;
    assert!(suyo["citas"][0].get("codigo").is_none(), "{suyo}");

    sqlx::query("UPDATE cita SET estado = 'cancelada', cancelada_por = 'cliente'")
        .execute(&dueno)
        .await
        .unwrap();
    let (_, dia) = pedir(&p.app, Method::GET, &ruta, ANA, Value::Null).await;
    assert_eq!(dia["citas"][0]["cancelada_por"], "cliente");
    assert_eq!(dia["citas"][0]["asiste"], false);
}
```

En `preparar` de ese archivo:

```rust
    let firma = Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap());
    let agenda = Agenda::new(identidades.clone(), Arc::new(RepositorioPostgres::new(api)))
        .con_enlaces(firma);
```

con `use infrastructure::enlace::FirmaHmac;`. Usar el nombre real del token de barbero del archivo (`SANTI` es el correo con que se da acceso; si el token es otro, usar ese).

- [ ] **Paso 2:** `cargo test`. Esperado: no compila.

- [ ] **Paso 3: implementar.**

`puertos_agenda.rs`: importar `QuienCancela` en vez de `Rol` si `Rol` queda sin uso, y en `CitaAgenda`:

```rust
    pub cancelada_por: Option<QuienCancela>,
    /// Sigue en pie dentro de un permiso aprobado. Lo calcula el caso de uso.
    pub en_permiso: bool,
    /// El cliente dijo desde su enlace que asiste.
    pub asiste: bool,
    /// Del enlace de la cita, para escribirle. Lo pone el caso de uso.
    pub codigo: Option<String>,
```

`agenda.rs`: en `Actor::mostrar`, dentro del `if`, agregar `cita.codigo = None;`. En `Agenda`:

```rust
    enlaces: Option<Arc<dyn FirmaDeEnlaces>>,
```

(`enlaces: None` en `new`) y:

```rust
    pub fn con_enlaces(mut self, enlaces: Arc<dyn FirmaDeEnlaces>) -> Self {
        self.enlaces = Some(enlaces);
        self
    }

    /// La cita como la puede ver quien pide. El código va solo con el celular: sirve para escribirle.
    pub(crate) fn mostrar(&self, m: &Miembro, actor: &Actor, cita: CitaAgenda) -> CitaAgenda {
        let mut cita = actor.mostrar(cita);
        if let Some(firma) = &self.enlaces
            && cita.celular.is_some()
        {
            cita.codigo = Some(firma.codigo(m.barberia_id, cita.id));
        }
        cita
    }
```

Reemplazar cada `actor.mostrar(x)` de `agenda.rs` (`dia`, `solicitudes`, `cambiar`) y de `agendar.rs` (`crear`, dos veces; `mover`) por `self.mostrar(&m, &actor, x)`. En `dia` y `solicitudes`: `.map(|c| self.mostrar(&m, &actor, c))`. En `afectadas` (solo dueño):

```rust
        let actor = self.actor(&m).await?;
        // ...
            .map(|c| {
                self.mostrar(&m, &actor, CitaAgenda {
                    en_permiso: true,
                    ..c
                })
            })
```

`postgres/agenda.rs`: en la consulta de `leer_citas`, agregar `, (c.asistencia_en IS NOT NULL) AS "asiste!"` después de `cl.celular AS "celular?"`; en el mapeo:

```rust
                cancelada_por: f
                    .cancelada_por
                    .as_deref()
                    .map(|q| QuienCancela::desde_codigo(q).ok_or_else(|| ilegible("cancelada_por")))
                    .transpose()?,
                en_permiso: false,
                asiste: f.asiste,
                codigo: None,
```

Quitar `leer_rol` del `use` si queda sin uso.

`api/src/agenda.rs`:

```rust
#[derive(Serialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum QuienCancelaCodigo {
    Dueno,
    Barbero,
    Cliente,
}

impl From<QuienCancela> for QuienCancelaCodigo {
    fn from(q: QuienCancela) -> Self {
        match q {
            QuienCancela::Dueno => Self::Dueno,
            QuienCancela::Barbero => Self::Barbero,
            QuienCancela::Cliente => Self::Cliente,
        }
    }
}
```

En `CitaAgendaRespuesta`, reemplazar el campo `cancelada_por` y agregar dos:

```rust
    #[serde(skip_serializing_if = "Option::is_none")]
    cancelada_por: Option<QuienCancelaCodigo>,
    en_permiso: bool,
    /// El cliente dijo desde su enlace que asiste.
    asiste: bool,
    /// Del enlace de la cita; va solo con el celular.
    #[serde(skip_serializing_if = "Option::is_none")]
    codigo: Option<String>,
```

y en el `From`: `cancelada_por: c.cancelada_por.map(Into::into), asiste: c.asiste, codigo: c.codigo,`. Quitar los `use` que queden sin uso.

`main.rs`:

```rust
    let firma: Arc<dyn FirmaDeEnlaces> =
        Arc::new(FirmaHmac::new(&variable("ENLACE_SECRETO")?)?);
```

antes de `agenda`, y `.con_enlaces(firma.clone())` en su construcción.

`backend/.env.example`:

```
# Clave con la que se firman los enlaces de las citas (32 caracteres o más). Cambiarla invalida
# los enlaces ya enviados. En producción, una al azar y secreta.
ENLACE_SECRETO=solo-para-desarrollo-cambiar-en-produccion
```

Agregar la misma línea a `backend/.env` (local, fuera de git) si no está, y `ENLACE_SECRETO: solo-para-desarrollo-cambiar-en-produccion` al bloque `env` del trabajo de extremo a extremo en `.github/workflows/ci.yml`, junto a `TURNSTILE_SECRET`.

`Columna.tsx`: reemplazar el texto de quién canceló por:

```tsx
            Canceló {QUIEN[cita.cancelada_por]}
```

con `const QUIEN = { dueno: 'el dueño', barbero: 'el barbero', cliente: 'el cliente' };` arriba de `Renglon`.

- [ ] **Paso 4:** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; en `web/`, `npm run api:tipos`; correr todas las comprobaciones. Esperado: pasan.
- [ ] **Paso 5:** commit `feat: la agenda lee la asistencia y la cancelación del cliente`.

## Tarea 6: las rutas públicas del enlace

**Archivos:** crear `infrastructure/src/postgres/enlace.rs` y `api/src/enlace.rs`; modificar `infrastructure/src/{postgres.rs,postgres/publico.rs}`, `application/src/puertos_reservas.rs`, `application/tests/reservas.rs`, `api/src/{publico.rs,lib.rs,openapi.rs,main.rs}`, `api/tests/{publico.rs,agenda.rs}`, contrato y tipos.

**Produce:** `GET /v1/publico/cita`, `POST /v1/publico/cita/asistencia`, `POST /v1/publico/cita/cancelacion` (cuerpo `{"visto": inicio_utc}`), las tres con `X-Codigo-Cita` y respuesta `EnlaceRespuesta`; `codigo` en `CitaRespuesta`; `api::publico(reservas, enlaces, cabecera_ip)`; `Cita.id` y `Cita.barberia_id`.

- [ ] **Paso 1: pruebas** en `api/tests/publico.rs`. En `preparar`, construir los enlaces y pasarlos a las dos apps:

```rust
    let repositorio = Arc::new(RepositorioPublico::new(publico));
    let casos = Arc::new(Reservas::new(
        repositorio.clone(),
        Arc::new(Humano),
        Arc::new(RelojSistema),
    ));
    let enlaces = Arc::new(Enlaces::new(
        repositorio,
        Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap()),
        Arc::new(RelojSistema),
    ));
    Prueba {
        app: api::publico(casos.clone(), enlaces.clone(), None),
        tras_proxy: api::publico(casos, enlaces, Some("x-real-ip".into())),
        dueno,
        servicio,
        ajeno,
    }
```

con `use application::Enlaces;` y `use infrastructure::enlace::FirmaHmac;`. Agregar:

```rust
async fn enlace(app: &Router, que: &str, codigo: &str, visto: Option<&Value>) -> (StatusCode, Value) {
    let metodo = if visto.is_some() { Method::POST } else { Method::GET };
    let peticion = Request::builder()
        .method(metodo)
        .uri(format!("/v1/publico/cita{que}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-codigo-cita", codigo);
    let cuerpo = visto.map(Value::to_string).unwrap_or_default();
    enviar(app, peticion.body(Body::from(cuerpo)).unwrap()).await
}

/// Reserva a las 09:00 dentro de una semana y devuelve (código, fecha).
async fn con_enlace(p: &Prueba) -> (String, String) {
    let fecha = fecha_futura(&p.app).await;
    let pedido = solicitud(p.servicio, &fecha);
    let (estado, cita) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &pedido, None).await;
    assert_eq!(estado, StatusCode::CREATED, "{cita}");
    (cita["codigo"].as_str().unwrap().to_owned(), fecha)
}

#[sqlx::test(migrations = "../../migrations")]
async fn desde_el_enlace_se_confirma_y_se_cancela(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (codigo, fecha) = con_enlace(&p).await;

    let (estado, vista) = enlace(&p.app, "", &codigo, None).await;
    assert_eq!(estado, StatusCode::OK, "{vista}");
    assert_eq!(vista["nombre"], "Camila");
    assert_eq!(vista["barbero"], "Santi");
    assert_eq!(vista["hora"], "09:00");
    assert_eq!(vista["estado"], "confirmada");
    assert_eq!(vista["asiste"], false);
    assert_eq!(vista["en_plazo"], true);
    for dato in ["Rojas", "3000000000", "puerta"] {
        assert!(!vista.to_string().contains(dato), "{dato}");
    }

    let visto = json!({"visto": vista["inicio_utc"]});
    for _ in 0..2 {
        let (estado, vista) = enlace(&p.app, "/asistencia", &codigo, Some(&visto)).await;
        assert_eq!((estado, &vista["asiste"]), (StatusCode::OK, &json!(true)));
    }
    let vieja = json!({"visto": "2000-01-01T00:00:00Z"});
    let (estado, error) = enlace(&p.app, "/cancelacion", &codigo, Some(&vieja)).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["codigo"], "cita_cambio");
    for _ in 0..2 {
        let (estado, vista) = enlace(&p.app, "/cancelacion", &codigo, Some(&visto)).await;
        assert_eq!(estado, StatusCode::OK, "{vista}");
        assert_eq!(vista["estado"], "cancelada");
        assert_eq!(vista["cancelada_por"], "cliente");
    }
    let horas = format!("el-corte/disponibilidad?servicio={}&fecha={fecha}", p.servicio);
    let (_, libres) = ver(&p.app, &horas).await;
    assert_eq!(libres["horas"][0], "09:00", "{libres}");
    let auditadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria
         WHERE accion IN ('cita_cancelada', 'asistencia_confirmada') AND usuario_id IS NULL",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(auditadas, 2);

    let alterado = format!("{}{}", &codigo[..85], if codigo.ends_with('A') { "Q" } else { "A" });
    for malo in [alterado.as_str(), "", "cualquiera"] {
        let (estado, error) = enlace(&p.app, "", malo, None).await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "{malo}");
        assert_eq!(error["codigo"], "cita_no_encontrada");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn fuera_de_plazo_no_se_cancela_y_suspendida_sigue_abriendo(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (codigo, _) = con_enlace(&p).await;
    sqlx::raw_sql(
        "UPDATE cita SET periodo = tstzrange(now() + interval '1 hour',
                                             now() + interval '90 minutes');
         UPDATE barberia SET suspendida_en = now();",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let (estado, vista) = enlace(&p.app, "", &codigo, None).await;
    assert_eq!(estado, StatusCode::OK, "{vista}");
    assert_eq!(vista["en_plazo"], false);
    assert_eq!(vista["movida"], true);
    let visto = json!({"visto": vista["inicio_utc"]});
    let (estado, error) = enlace(&p.app, "/cancelacion", &codigo, Some(&visto)).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["codigo"], "plazo_vencido");
    let (estado, vista) = enlace(&p.app, "/asistencia", &codigo, Some(&visto)).await;
    assert_eq!((estado, &vista["asiste"]), (StatusCode::OK, &json!(true)));
}
```

En `api/tests/agenda.rs`, crear los `Enlaces` igual (con `RepositorioPublico` compartido con `Reservas` y la misma `firma` de la agenda) y llamar `api::publico(Arc::new(reservas), enlaces, None)`.

En `application/tests/reservas.rs`, agregar `id: Uuid::from_u128(90), barberia_id: Uuid::from_u128(91),` a los dos `Cita { .. }`.

- [ ] **Paso 2:** `cargo test -p api --test publico`. Esperado: no compila.

- [ ] **Paso 3: implementar.**

`puertos_reservas.rs`, en `Cita`:

```rust
    pub id: Uuid,
    pub barberia_id: Uuid,
```

`postgres/publico.rs`: en `leer_cita`, agregar `c.id, c.barberia_id,` al `SELECT` y `id: f.id, barberia_id: f.barberia_id,` al `Cita`. Hacer `pub(super)` las funciones `abrir` y `fecha` y el tipo `Tx`.

`postgres.rs`: `mod enlace;`. Crear `postgres/enlace.rs`:

```rust
//! El enlace de la cita: rol `parce_publico`, con la barbería y la cita que dice el código.

use application::{AccionEnlace, CitaEnlace, ErrorRepositorio, RepositorioEnlace};
use async_trait::async_trait;
use domain::{EstadoCita, QuienCancela, leer_hora};
use uuid::Uuid;

use super::publico::{RepositorioPublico, fecha};
use super::{fallo, fijar};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

#[async_trait]
impl RepositorioEnlace for RepositorioPublico {
    async fn cita(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<CitaEnlace>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let fila = sqlx::query!(
            r#"SELECT n.slug, n.nombre AS barberia, n.whatsapp, n.zona_horaria, n.moneda,
                      n.plazo_cancelacion_h, n.senal, c.nombre, s.nombre AS servicio,
                      b.nombre AS barbero, c.precio, c.duracion_min,
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI') AS "hora!",
                      to_char(lower(c.periodo) AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                        AS "inicio_utc!",
                      c.estado, c.cancelada_por, (c.asistencia_en IS NOT NULL) AS "asiste!",
                      c.movida
               FROM cita c
               JOIN barbero b ON b.id = c.barbero_id
               JOIN servicio s ON s.id = c.servicio_id
               JOIN barberia n ON n.id = c.barberia_id
               WHERE c.barberia_id = $1 AND c.id = $2"#,
            barberia,
            cita
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(CitaEnlace {
                slug: f.slug,
                barberia: f.barberia,
                whatsapp: f.whatsapp,
                zona_horaria: f.zona_horaria,
                moneda: f.moneda,
                plazo_h: f.plazo_cancelacion_h.into(),
                senal: f.senal,
                nombre: f.nombre,
                servicio: f.servicio,
                barbero: f.barbero,
                precio: f.precio,
                duracion_min: f.duracion_min.into(),
                fecha: fecha(&f.fecha)?,
                inicio: leer_hora(&f.hora).ok_or_else(|| ilegible("hora"))?,
                inicio_utc: f.inicio_utc,
                estado: EstadoCita::desde_codigo(&f.estado).ok_or_else(|| ilegible("estado"))?,
                cancelada_por: f
                    .cancelada_por
                    .as_deref()
                    .map(|q| QuienCancela::desde_codigo(q).ok_or_else(|| ilegible("cancelada_por")))
                    .transpose()?,
                asiste: f.asiste,
                movida: f.movida,
            })
        })
        .transpose()
    }

    async fn aplicar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        accion: AccionEnlace,
        inicio_utc: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        let (cambio, auditoria) = match accion {
            AccionEnlace::Asistir => (
                sqlx::query!(
                    r#"UPDATE cita SET asistencia_en = now()
                       WHERE barberia_id = $1 AND id = $2 AND asistencia_en IS NULL
                         AND estado IN ('reservada', 'confirmada')
                         AND to_char(lower(periodo) AT TIME ZONE 'UTC',
                                     'YYYY-MM-DD"T"HH24:MI:SS"Z"') = $3"#,
                    barberia,
                    cita,
                    inicio_utc
                )
                .execute(&mut *tx)
                .await,
                "asistencia_confirmada",
            ),
            AccionEnlace::Cancelar => (
                sqlx::query!(
                    r#"UPDATE cita SET estado = 'cancelada', cancelada_por = 'cliente'
                       WHERE barberia_id = $1 AND id = $2
                         AND estado IN ('reservada', 'confirmada')
                         AND to_char(lower(periodo) AT TIME ZONE 'UTC',
                                     'YYYY-MM-DD"T"HH24:MI:SS"Z"') = $3"#,
                    barberia,
                    cita,
                    inicio_utc
                )
                .execute(&mut *tx)
                .await,
                "cita_cancelada",
            ),
        };
        if cambio.map_err(fallo)?.rows_affected() == 0 {
            return Ok(false);
        }
        let detalle = format!(r#"{{"id":"{cita}"}}"#);
        sqlx::query!(
            "INSERT INTO auditoria (barberia_id, accion, detalle)
             VALUES ($1, $2, $3::text::jsonb)",
            barberia,
            auditoria,
            detalle
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }
}
```

`api/src/enlace.rs`:

```rust
//! Rutas del enlace de la cita, sin sesión. El código llega en una cabecera: no se registra.

use application::{ErrorAcceso, VistaEnlace};
use axum::{
    Json,
    extract::State,
    http::{Extensions, HeaderMap},
};
use domain::texto_hora;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::admin::Cuerpo;
use crate::agenda::{EstadoCitaCodigo, QuienCancelaCodigo};
use crate::errores::ErrorApi;
use crate::publico::Publico;

type Estado = State<std::sync::Arc<Publico>>;

const CABECERA: &str = "x-codigo-cita";

fn codigo(cabeceras: &HeaderMap) -> Result<&str, ErrorApi> {
    cabeceras
        .get(CABECERA)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ErrorAcceso::CitaNoEncontrada.into())
}

#[derive(Serialize, ToSchema)]
pub struct EnlaceRespuesta {
    slug: String,
    barberia: String,
    whatsapp: Option<String>,
    moneda: String,
    /// Solo el primer nombre.
    nombre: String,
    servicio: String,
    barbero: String,
    precio: i64,
    duracion_min: i32,
    fecha: String,
    hora: String,
    inicio_utc: String,
    /// Hoy en la zona de la barbería.
    hoy: String,
    estado: EstadoCitaCodigo,
    cancelada_por: Option<QuienCancelaCodigo>,
    asiste: bool,
    movida: bool,
    pasada: bool,
    en_plazo: bool,
    cancelar_hasta_fecha: String,
    cancelar_hasta_hora: String,
}

impl From<VistaEnlace> for EnlaceRespuesta {
    fn from(v: VistaEnlace) -> Self {
        let c = v.cita;
        Self {
            slug: c.slug,
            barberia: c.barberia,
            whatsapp: c.whatsapp,
            moneda: c.moneda,
            nombre: c.nombre,
            servicio: c.servicio,
            barbero: c.barbero,
            precio: c.precio,
            duracion_min: c.duracion_min,
            fecha: c.fecha.to_string(),
            hora: texto_hora(c.inicio),
            inicio_utc: c.inicio_utc,
            hoy: v.hoy.to_string(),
            estado: c.estado.into(),
            cancelada_por: c.cancelada_por.map(Into::into),
            asiste: c.asiste,
            movida: c.movida,
            pasada: v.pasada,
            en_plazo: v.en_plazo,
            cancelar_hasta_fecha: v.cancelar_hasta.0.to_string(),
            cancelar_hasta_hora: texto_hora(v.cancelar_hasta.1),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct AccionPeticion {
    /// El `inicio_utc` que mostraba la página.
    visto: String,
}

#[utoipa::path(get, path = "/v1/publico/cita", params(("X-Codigo-Cita" = String, Header)),
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn ver(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_consulta(&cabeceras, &extensiones)?;
    Ok(Json(p.enlaces.ver(codigo(&cabeceras)?).await?.into()))
}

#[utoipa::path(post, path = "/v1/publico/cita/asistencia",
    params(("X-Codigo-Cita" = String, Header)), request_body = AccionPeticion,
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn asistencia(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<AccionPeticion>,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_accion(&cabeceras, &extensiones)?;
    let vista = p.enlaces.confirmar(codigo(&cabeceras)?, &c.visto).await?;
    Ok(Json(vista.into()))
}

#[utoipa::path(post, path = "/v1/publico/cita/cancelacion",
    params(("X-Codigo-Cita" = String, Header)), request_body = AccionPeticion,
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn cancelacion(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<AccionPeticion>,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_accion(&cabeceras, &extensiones)?;
    let vista = p.enlaces.cancelar(codigo(&cabeceras)?, &c.visto).await?;
    Ok(Json(vista.into()))
}
```

`api/src/publico.rs`: `pub struct Publico` gana `pub(crate) enlaces: Arc<Enlaces>,` y `acciones: Limitador,`; agregar:

```rust
    pub(crate) fn contar_consulta(
        &self,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<(), ErrorApi> {
        Self::contar(&self.consultas, &self.ip(cabeceras, extensiones))
    }

    pub(crate) fn contar_accion(
        &self,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<(), ErrorApi> {
        Self::contar(&self.acciones, &self.ip(cabeceras, extensiones))
    }
```

`publico()` recibe `enlaces: Arc<Enlaces>` entre `casos` y `cabecera_ip`, inicia `acciones: Limitador::new(10, 10 * MINUTO)` y agrega:

```rust
        .route("/v1/publico/cita", get(enlace::ver))
        .route("/v1/publico/cita/asistencia", post(enlace::asistencia))
        .route("/v1/publico/cita/cancelacion", post(enlace::cancelacion))
```

(`use crate::enlace;`). En `CitaRespuesta`, agregar `/// Del enlace de la cita.` `codigo: String,`; reemplazar `impl From<Cita>` por:

```rust
impl CitaRespuesta {
    fn nueva(c: Cita, codigo: String) -> Self {
        Self {
            codigo,
            barbero: c.barbero,
            servicio: c.servicio,
            fecha: c.fecha.to_string(),
            hora: texto_hora(c.inicio),
            inicio_utc: c.inicio_utc,
            duracion_min: c.duracion_min,
            precio: c.precio,
            confirmada: c.confirmada,
        }
    }
}
```

y al final de `crear_cita`:

```rust
    let cita = p.casos.reservar(&slug, &ip, solicitud).await?;
    let codigo = p.enlaces.codigo(cita.barberia_id, cita.id);
    Ok((StatusCode::CREATED, Json(CitaRespuesta::nueva(cita, codigo))))
```

`lib.rs`: `mod enlace;`. `openapi.rs`: importar `enlace` y agregar `enlace::ver, enlace::asistencia, enlace::cancelacion`.

`main.rs`:

```rust
    let publico = Arc::new(RepositorioPublico::new(conectar(&variable(
        "PUBLICO_DATABASE_URL",
    )?)?));
    let reservas = Reservas::new(
        publico.clone(),
        Arc::new(Turnstile::new(variable("TURNSTILE_SECRET")?)),
        Arc::new(RelojSistema),
    )
    .con_senal(senal.clone());
    let enlaces = Enlaces::new(publico, firma, Arc::new(RelojSistema)).con_senal(senal);
```

y `.merge(api::publico(Arc::new(reservas), Arc::new(enlaces), variable("CABECERA_IP").ok()))`.

- [ ] **Paso 4:** actualizar contrato y tipos; correr todo. Esperado: pasa. Si `api/tests/rutas.rs` enumera las rutas, agregar las tres como públicas.
- [ ] **Paso 5:** commit `feat: consultar, confirmar y cancelar desde el enlace`.

## Tarea 7: el enlace al terminar de reservar

**Archivos:** crear `web/src/api/enlace.ts`, `web/src/features/reserva/Boleto.tsx`; modificar `features/reserva/{Tiquete.tsx,textos.ts,textos.test.ts,Reservar.test.tsx}`.

**Consume:** `CitaCreada.codigo`.

**Produce:** `enlaceCita(codigo: string): string`; `calendario(cita, barberia, enlace)`; `<Boleto fecha hora filas tachado? />`; `<BotonCalendario cita barberia enlace principal? />`.

- [ ] **Paso 1: pruebas.** En `textos.test.ts`, en la prueba del calendario, pasar `'https://parceflow.com/c#abc'` como tercer argumento y agregar:

```ts
expect(evento).toContain('DESCRIPTION:Con Santiago\\nConfirma o cancela: https://parceflow.com/c#abc');
```

(usando los nombres de variable y de barbero que ya tenga la prueba). En `Reservar.test.tsx`, agregar `codigo: 'abc'` a `CITA` y:

```tsx
test('al terminar se ofrece el enlace de la cita', async () => {
  api();
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  confirmar();
  const ver = await screen.findByRole('link', { name: 'Ver mi cita' });
  expect(ver.getAttribute('href')).toBe('/c#abc');
  screen.getByRole('button', { name: 'Copiar enlace' });
});
```

- [ ] **Paso 2:** `npm test`. Esperado: fallan las dos.

- [ ] **Paso 3: implementar.**

`api/enlace.ts`:

```ts
/** Lo que va después de `#` no llega a los registros del servidor. */
export const enlaceCita = (codigo: string) => `${window.location.origin}/c#${codigo}`;
```

En `textos.ts`, `calendario`:

```ts
/** Un evento `.ics` para el calendario del celular. */
export function calendario(
  cita: Pick<CitaCreada, 'inicio_utc' | 'duracion_min' | 'servicio' | 'barbero'>,
  barberia: string,
  enlace: string,
) {
```

y la descripción: `` `DESCRIPTION:${escapar(`Con ${cita.barbero}\nConfirma o cancela: ${enlace}`)}`, ``.

`Boleto.tsx`:

```tsx
import { CalendarPlus } from 'lucide-react';
import { hora12 } from '../horario/horas';
import { calendario, fechaLarga } from './textos';

// El borde del corte: dos muescas y una línea punteada, como en un tiquete.
const MUESCA =
  'before:absolute before:-top-3 before:-left-3.5 before:size-5.5 before:rounded-full before:border-2 before:border-texto before:bg-fondo after:absolute after:-top-3 after:-right-3.5 after:size-5.5 after:rounded-full after:border-2 after:border-texto after:bg-fondo';

export function Boleto({
  fecha,
  hora,
  filas,
  tachado = false,
}: {
  fecha: string;
  hora: string;
  filas: string[][];
  /** La cita ya no está en pie. */
  tachado?: boolean;
}) {
  return (
    <div className="overflow-hidden rounded-3xl border-2 border-texto bg-superficie">
      <div className={`p-4 text-center ${tachado ? 'text-suave line-through' : ''}`}>
        <p className="font-bold">{fechaLarga(fecha)}</p>
        <p className="font-titulo text-4xl font-extrabold tabular-nums">{hora12(hora)}</p>
      </div>
      <div className={`relative border-t-2 border-dashed border-texto ${MUESCA}`} />
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 p-4">
        {filas.map(([nombre, valor]) => (
          <div key={nombre} className="contents">
            <dt className="text-suave">{nombre}</dt>
            <dd className="text-right font-bold break-words">{valor}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}

export function BotonCalendario({
  principal = false,
  ...props
}: {
  cita: Parameters<typeof calendario>[0];
  barberia: string;
  enlace: string;
  principal?: boolean;
}) {
  function agregar() {
    const archivo = new Blob([calendario(props.cita, props.barberia, props.enlace)], {
      type: 'text/calendar',
    });
    const enlace = document.createElement('a');
    enlace.href = URL.createObjectURL(archivo);
    enlace.download = 'cita.ics';
    enlace.click();
    URL.revokeObjectURL(enlace.href);
  }

  return (
    <button
      type="button"
      className={`${principal ? 'boton-principal' : 'boton'} w-full`}
      onClick={agregar}
    >
      <CalendarPlus aria-hidden size={18} />
      Agregar al calendario
    </button>
  );
}
```

`Tiquete.tsx`: quitar `agregar`, `muesca`, el bloque de la tarjeta y los `import` que sobren; en su lugar:

```tsx
      <Boleto fecha={cita.fecha} hora={cita.hora} filas={filas} />
      <div className="space-y-3 rounded-2xl border-2 border-borde bg-superficie p-4">
        <p>
          <b>Guarda el enlace de tu cita.</b> Desde ahí confirmas que asistes o la cancelas.
        </p>
        <CopiarEnlace texto="Copiar enlace" principal ruta={`/c#${cita.codigo}`} />
        <Link className="flex min-h-11 items-center font-bold text-acento" to={`/c#${cita.codigo}`}>
          Ver mi cita
        </Link>
      </div>
      <BotonCalendario cita={cita} barberia={barberia} enlace={enlaceCita(cita.codigo)} />
      <p className="text-center text-sm text-suave">El evento del calendario también lleva el enlace.</p>
```

y quitar el párrafo «Toma una captura para tener los datos a mano.» (`Link` de `react-router`, `CopiarEnlace` de `../../componentes/CopiarEnlace`).

- [ ] **Paso 4:** `npm run lint && npm test && npm run build`. Esperado: pasan.
- [ ] **Paso 5:** commit `feat: entregar el enlace al terminar la reserva`.

## Tarea 8: la página del enlace

**Archivos:** crear `web/src/features/cita/{Cita.tsx,Cita.test.tsx}`, `web/src/features/reserva/Encabezado.tsx`; modificar `features/reserva/{Reservar.tsx,usePublico.ts}`, `App.tsx`, `api/tipos.ts`, `web/e2e/{datos.ts,pantallas.spec.ts,reservar.spec.ts}`.

**Consume:** `Boleto`, `BotonCalendario`, `enlaceCita`, las tres rutas.

**Produce:** ruta `/c` (el código en el `#`); `usePublico(ruta, codigo?)`; tipo `EnlaceDeCita = Esquemas['EnlaceRespuesta']`.

- [ ] **Paso 1: pruebas** en `features/cita/Cita.test.tsx`:

```tsx
import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const RUTA = '/v1/publico/cita';
const CITA = {
  slug: 'el-corte',
  barberia: 'El Corte',
  whatsapp: '3000000000',
  moneda: 'COP',
  nombre: 'Camila',
  servicio: 'Corte',
  barbero: 'Santiago',
  precio: 20000,
  duracion_min: 30,
  fecha: '2026-12-29',
  hora: '15:00',
  inicio_utc: '2026-12-29T20:00:00Z',
  hoy: '2026-12-29',
  estado: 'confirmada',
  cancelada_por: null,
  asiste: false,
  movida: false,
  pasada: false,
  en_plazo: true,
  cancelar_hasta_fecha: '2026-12-29',
  cancelar_hasta_hora: '13:00',
};

const abrir = (cambio: object = {}, extra: Parameters<typeof apiFalsa>[0] = {}) => {
  const falsa = apiFalsa({ [RUTA]: [200, { ...CITA, ...cambio }], ...extra });
  montar('/c#abc', authFalsa(null));
  return falsa;
};

const boton = (name: string) => screen.queryByRole('button', { name });

test('el código viaja en la cabecera y abrir no cambia nada', async () => {
  const falsa = abrir();
  await screen.findByRole('heading', { name: 'Tu cita' });
  expect(falsa.mock.calls).toHaveLength(1);
  const [url, opciones] = falsa.mock.calls[0];
  expect(url).toBe(RUTA);
  expect(opciones?.headers).toMatchObject({ 'X-Codigo-Cita': 'abc' });
  screen.getByText('Puedes cancelar hasta hoy a la 1:00 p. m.');
});

test('confirma la asistencia', async () => {
  const falsa = abrir({}, { [`POST ${RUTA}/asistencia`]: [200, { ...CITA, asiste: true }] });
  fireEvent.click(await screen.findByRole('button', { name: 'Confirmar que asisto' }));
  await screen.findByText('Confirmaste que asistes');
  expect(boton('Confirmar que asisto')).toBeNull();
  expect(JSON.parse(String(falsa.mock.calls[1][1]?.body))).toEqual({ visto: CITA.inicio_utc });
});

test('cancelar pide confirmación', async () => {
  const cancelada = { ...CITA, estado: 'cancelada', cancelada_por: 'cliente' };
  const falsa = abrir({}, { [`POST ${RUTA}/cancelacion`]: [200, cancelada] });
  fireEvent.click(await screen.findByRole('button', { name: 'Cancelar mi cita' }));
  expect(falsa.mock.calls).toHaveLength(1);
  fireEvent.click(screen.getByRole('button', { name: 'Sí, cancelar mi cita' }));
  await screen.findByRole('heading', { name: 'Cancelaste tu cita' });
  const otra = screen.getByRole('link', { name: 'Reservar otra cita' });
  expect(otra.getAttribute('href')).toBe('/b/el-corte');
});

test('pasado el plazo se cancela por WhatsApp', async () => {
  abrir({ en_plazo: false });
  await screen.findByRole('link', { name: 'Escribir por WhatsApp' });
  expect(boton('Cancelar mi cita')).toBeNull();
  expect(boton('Confirmar que asisto')).not.toBeNull();
});

test('una cita pasada solo se consulta', async () => {
  abrir({ pasada: true });
  await screen.findByRole('heading', { name: 'Tu cita ya pasó' });
  expect(boton('Confirmar que asisto')).toBeNull();
  expect(boton('Cancelar mi cita')).toBeNull();
});

test('dice quién canceló', async () => {
  abrir({ estado: 'cancelada', cancelada_por: 'dueno' });
  await screen.findByRole('heading', { name: 'La barbería canceló tu cita' });
});

test('avisa que la barbería la movió', async () => {
  abrir({ movida: true });
  await screen.findByText('La barbería la movió. Esta es la hora nueva.');
});

test('si la cita cambió, vuelve a leerla y lo dice', async () => {
  const falsa = abrir({}, { [`POST ${RUTA}/asistencia`]: [409, { codigo: 'cita_cambio' }] });
  fireEvent.click(await screen.findByRole('button', { name: 'Confirmar que asisto' }));
  await screen.findByText('La cita cambió. Revisa los datos y vuelve a intentarlo.');
  await screen.findByRole('heading', { name: 'Tu cita' });
  expect(falsa.mock.calls).toHaveLength(3);
});

test('un código malo o ausente no abre nada', async () => {
  apiFalsa({ [RUTA]: [404, { codigo: 'cita_no_encontrada' }] });
  montar('/c#malo', authFalsa(null));
  await screen.findByRole('heading', { name: 'No encontramos esa cita' });
});
```

- [ ] **Paso 2:** `npm test`. Esperado: fallan (no existe la ruta).

- [ ] **Paso 3: implementar** (usar `impeccable` y `frontend-design`; el prototipo manda).

`usePublico.ts`: la firma pasa a `usePublico<T>(ruta: string | null, codigo?: string)`; `const pedido = `${intento} ${ruta} ${codigo}`;`; la petición:

```ts
    pedir<T>(ruta, null, codigo ? { cabeceras: { 'X-Codigo-Cita': codigo } } : {}).then(
```

y `[ruta, codigo, pedido]` en las dependencias.

`Encabezado.tsx`: mover el `<header>` de `Reservar.tsx` tal cual a `export function Encabezado({ nombre }: { nombre: string })` (con `ControlTema`) y usarlo en `Reservar`.

`api/tipos.ts`: `export type EnlaceDeCita = Esquemas['EnlaceRespuesta'];`.

`App.tsx`: junto a `/b/:slug`, `<Route path="/c" element={<Cita />} />`.

`features/cita/Cita.tsx`:

```tsx
import { Check, CircleX, Clock, SearchX } from 'lucide-react';
import { useState } from 'react';
import { Link, useLocation } from 'react-router';
import { ErrorApi, pedir } from '../../api/cliente';
import { enlaceCita } from '../../api/enlace';
import type { EnlaceDeCita } from '../../api/tipos';
import { enlaceWhatsapp } from '../../api/whatsapp';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { hora12 } from '../horario/horas';
import { Bloqueo } from '../reserva/Bloqueo';
import { Boleto, BotonCalendario } from '../reserva/Boleto';
import { Encabezado } from '../reserva/Encabezado';
import { fechaLarga, pesos } from '../reserva/textos';
import { usePublico } from '../reserva/usePublico';

const AVISOS: Record<string, string> = {
  cita_cambio: 'La cita cambió. Revisa los datos y vuelve a intentarlo.',
  plazo_vencido: 'Ya pasó el plazo para cancelar por aquí.',
};
const NO_SE_PUDO = 'No se pudo guardar. Intenta de nuevo en un momento.';

/** `/c#codigo`: la cita de quien tiene el enlace. Abrirla no cambia nada. */
export function Cita() {
  const codigo = useLocation().hash.slice(1);
  const [vista, recargar] = usePublico<EnlaceDeCita>(codigo ? '/publico/cita' : null, codigo);
  const [aviso, setAviso] = useState('');
  const perdida = !codigo || (vista.estado === 'error' && vista.codigo === 'cita_no_encontrada');

  return (
    <>
      <Encabezado nombre={vista.estado === 'listo' ? vista.datos.barberia : ''} />
      <main className="mx-auto max-w-md px-4">
        {perdida ? (
          <Bloqueo
            Icono={SearchX}
            titulo="No encontramos esa cita"
            texto="Revisa que el enlace esté completo o escríbele a la barbería."
          />
        ) : vista.estado === 'cargando' ? (
          <Cargando />
        ) : vista.estado === 'error' ? (
          <AvisoError codigo={vista.codigo} reintentar={recargar} />
        ) : (
          <Vista
            codigo={codigo}
            inicial={vista.datos}
            aviso={aviso}
            avisar={setAviso}
            recargar={recargar}
          />
        )}
      </main>
      <footer className="p-5 text-center text-sm text-suave">Reservas con parce-flow</footer>
    </>
  );
}

/** «a la 1:00 p. m.», «a las 3:00 p. m.». `hora12` ya termina en punto. */
const aLas = (hora: string) => `${/^(01|13):/.test(hora) ? 'a la' : 'a las'} ${hora12(hora)}`;

function estadoDe(c: EnlaceDeCita) {
  if (c.estado === 'cancelada')
    return {
      titulo: c.cancelada_por === 'cliente' ? 'Cancelaste tu cita' : 'La barbería canceló tu cita',
      texto: 'Cancelada',
      Icono: CircleX,
      color: 'text-suave',
    };
  if (c.pasada || c.estado === 'completada' || c.estado === 'no_asistio')
    return { titulo: 'Tu cita ya pasó', texto: 'Ya pasó', Icono: Clock, color: 'text-suave' };
  if (c.estado === 'reservada')
    return { titulo: 'Tu cita', texto: 'Pendiente', Icono: Clock, color: 'text-alerta' };
  return { titulo: 'Tu cita', texto: 'Confirmada', Icono: Check, color: 'text-bien' };
}

function Marca({ texto, Icono, color }: { texto: string; Icono: typeof Check; color: string }) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-3 py-0.5 text-sm font-bold ${color}`}
    >
      <Icono aria-hidden size={14} />
      {texto}
    </span>
  );
}

function Vista({
  codigo,
  inicial,
  aviso,
  avisar,
  recargar,
}: {
  codigo: string;
  inicial: EnlaceDeCita;
  aviso: string;
  avisar: (texto: string) => void;
  recargar: () => void;
}) {
  const [cita, setCita] = useState(inicial);
  const [enviando, setEnviando] = useState(false);
  const [preguntando, setPreguntando] = useState(false);
  const { titulo, texto, Icono, color } = estadoDe(cita);
  const abierta = !cita.pasada && (cita.estado === 'reservada' || cita.estado === 'confirmada');
  const dia = fechaLarga(cita.fecha).toLowerCase();
  const hasta =
    cita.cancelar_hasta_fecha === cita.hoy
      ? 'hoy'
      : `el ${fechaLarga(cita.cancelar_hasta_fecha).toLowerCase()}`;
  const whatsapp =
    cita.whatsapp &&
    enlaceWhatsapp(
      cita.whatsapp,
      `Hola, te escribo por mi cita de ${cita.servicio} del ${dia} ${aLas(cita.hora)} Soy ${cita.nombre}.`,
    );

  async function mandar(accion: 'asistencia' | 'cancelacion') {
    setPreguntando(false);
    setEnviando(true);
    avisar('');
    try {
      setCita(
        await pedir<EnlaceDeCita>(`/publico/cita/${accion}`, null, {
          metodo: 'POST',
          cabeceras: { 'X-Codigo-Cita': codigo },
          cuerpo: { visto: cita.inicio_utc },
        }),
      );
    } catch (fallo) {
      const causa = fallo instanceof ErrorApi ? fallo.codigo : '';
      avisar(AVISOS[causa] ?? NO_SE_PUDO);
      if (causa in AVISOS) recargar();
    } finally {
      setEnviando(false);
    }
  }

  return (
    <div className="space-y-4">
      <div className="space-y-2 text-center">
        <h1 className="text-3xl">{titulo}</h1>
        <p className="flex flex-wrap justify-center gap-2">
          <Marca texto={texto} Icono={Icono} color={color} />
          {abierta && cita.asiste && (
            <Marca texto="Confirmaste que asistes" Icono={Check} color="text-bien" />
          )}
        </p>
        {abierta && cita.estado === 'reservada' && (
          <p className="text-suave">La barbería todavía la revisa. La hora ya está apartada.</p>
        )}
        {abierta && cita.movida && !cita.asiste && (
          <p className="text-suave">La barbería la movió. Esta es la hora nueva.</p>
        )}
      </div>
      <p role="alert" className="text-center font-bold text-alerta empty:hidden">
        {aviso}
      </p>
      <Boleto
        fecha={cita.fecha}
        hora={cita.hora}
        tachado={cita.estado === 'cancelada'}
        filas={[
          ['Servicio', `${cita.servicio}, ${cita.duracion_min} min`],
          ['Barbero', cita.barbero],
          ['Valor', pesos(cita.precio, cita.moneda)],
          ['A nombre de', cita.nombre],
        ]}
      />
      {abierta ? (
        <>
          {!cita.asiste && (
            <button
              type="button"
              className="boton-principal w-full"
              disabled={enviando}
              onClick={() => void mandar('asistencia')}
            >
              <Check aria-hidden size={18} />
              Confirmar que asisto
            </button>
          )}
          {cita.en_plazo && (
            <button
              type="button"
              className="boton boton-peligro w-full"
              disabled={enviando}
              onClick={() => setPreguntando(true)}
            >
              Cancelar mi cita
            </button>
          )}
          <p className="text-center text-sm text-suave">
            {cita.en_plazo
              ? `Puedes cancelar hasta ${hasta} ${aLas(cita.cancelar_hasta_hora)}`
              : 'Ya pasó el plazo para cancelar por aquí. Si no puedes ir, avísale a la barbería.'}
          </p>
          {whatsapp && !cita.en_plazo && (
            <a className="boton w-full" href={whatsapp}>
              Escribir por WhatsApp
            </a>
          )}
          <BotonCalendario cita={cita} barberia={cita.barberia} enlace={enlaceCita(codigo)} />
          {whatsapp && cita.en_plazo && (
            <a className="boton w-full" href={whatsapp}>
              Escribir a la barbería
            </a>
          )}
        </>
      ) : (
        <Link className="boton-principal w-full" to={`/b/${cita.slug}`}>
          Reservar otra cita
        </Link>
      )}
      {preguntando && (
        <Hoja titulo="¿Cancelar tu cita?" cerrar={() => setPreguntando(false)}>
          <h2 className="text-xl">¿Cancelar tu cita?</h2>
          <p>Tu hora, {hora12(cita.hora)}, queda libre para otra persona.</p>
          <button
            type="button"
            className="boton boton-peligro w-full"
            onClick={() => void mandar('cancelacion')}
          >
            Sí, cancelar mi cita
          </button>
          <button
            type="button"
            data-foco
            className="boton w-full"
            onClick={() => setPreguntando(false)}
          >
            No, dejarla
          </button>
        </Hoja>
      )}
    </div>
  );
}
```

- [ ] **Paso 4:** `npm run lint && npm test && npm run build`. Esperado: pasan.

- [ ] **Paso 5: pantallas.** En `e2e/datos.ts`, dentro de `respuestas`:

```ts
    '/v1/publico/cita': {
      slug: 'compadres',
      barberia: NOMBRE,
      whatsapp: '3000000000',
      moneda: 'COP',
      nombre: PERSONA,
      servicio: SERVICIO.nombre,
      barbero: PERSONA,
      precio: SERVICIO.precio,
      duracion_min: 30,
      fecha: '2026-12-29',
      hora: '15:00',
      inicio_utc: '2026-12-29T20:00:00Z',
      hoy: '2026-12-26',
      estado: 'reservada',
      cancelada_por: null,
      asiste: false,
      movida: true,
      pasada: false,
      en_plazo: true,
      cancelar_hasta_fecha: '2026-12-29',
      cancelar_hasta_hora: '13:00',
    },
```

En `pantallas.spec.ts`:

```ts
const pedirCancelarCita = (page: Page) =>
  page.getByRole('button', { name: 'Cancelar mi cita' }).click();
```

y en `PANTALLAS`, antes de `/privacidad`:

```ts
  { ruta: '/c#abc', sinSesion: true },
  { ruta: '/c#abc', sinSesion: true, antes: pedirCancelarCita },
  { ruta: '/c', sinSesion: true },
```

En `reservar.spec.ts`, al final de la prueba:

```ts
  await page.getByRole('link', { name: 'Ver mi cita' }).click();
  await page.getByRole('button', { name: 'Confirmar que asisto' }).click();
  await expect(page.getByText('Confirmaste que asistes')).toBeVisible();
  await page.getByRole('button', { name: 'Cancelar mi cita' }).click();
  await page.getByRole('button', { name: 'Sí, cancelar mi cita' }).click();
  await expect(page.getByRole('heading', { name: 'Cancelaste tu cita' })).toBeVisible();
```

Correr `npx playwright test pantallas`. Esperado: pasa. Revisar capturas a 320 px de la página y de la hoja contra el prototipo.

- [ ] **Paso 6:** commit `feat: página del enlace de la cita`.

## Tarea 9: el equipo ve la asistencia y envía el enlace

**Archivos:** `web/src/features/agenda/{InsigniaCita.tsx,Columna.tsx,Columna.test.tsx,HojaCita.tsx,mensajes.ts,mensajes.test.ts,AvisarCambio.tsx}`, `web/e2e/datos.ts`.

**Consume:** `CitaAgenda.asiste`, `CitaAgenda.codigo`, `enlaceCita`.

- [ ] **Paso 1: pruebas.** En `mensajes.test.ts`:

```ts
test('confirmar, recordar y avisar un cambio llevan el enlace; cancelar, no', () => {
  const con = (estado: EstadoCita) => ({ ...cita(estado), codigo: 'abc' });
  const leer = (estado: EstadoCita) =>
    decodeURIComponent(mensaje(con(estado), 'El Corte')!.enlace.split('text=')[1]);
  const linea = `\n\nConfirma o cancela aquí: ${window.location.origin}/c#abc`;
  expect(leer('reservada')).toContain(linea);
  expect(leer('confirmada')).toContain(linea);
  expect(leer('cancelada')).not.toContain('/c#');
  expect(mensajeCambio(con('confirmada'), 'El Corte', '2026-12-26')!.texto).toContain(linea);
});
```

En `Columna.test.tsx`, junto a la prueba de «En permiso» y con sus mismos ayudantes: una cita confirmada con `asiste: true` muestra «Confirmó que asiste»; una completada con `asiste: true` no; una cancelada con `cancelada_por: 'cliente'` muestra «Canceló el cliente».

- [ ] **Paso 2:** `npm test`. Esperado: fallan.

- [ ] **Paso 3: implementar.** En `InsigniaCita.tsx` (importar `UserCheck`):

```tsx
/** El cliente lo dijo desde su enlace. Solo cuenta mientras la cita sigue en pie. */
export function InsigniaAsiste({ cita }: { cita: { asiste: boolean; estado: EstadoCita } }) {
  if (!cita.asiste || (cita.estado !== 'reservada' && cita.estado !== 'confirmada')) return null;
  return <Marca texto="Confirmó que asiste" Icono={UserCheck} color="text-bien" />;
}
```

Ponerla después de `<InsigniaCita />` en `Columna.tsx` y en `HojaCita.tsx` (`<InsigniaAsiste cita={cita} />`).

En `mensajes.ts`:

```ts
/** Sin código (no ve el celular) el mensaje va sin enlace. */
const conEnlace = (texto: string, codigo: string | null | undefined) =>
  codigo ? `${texto}\n\nConfirma o cancela aquí: ${enlaceCita(codigo)}` : texto;
```

En `mensaje`:

```ts
  const texto = `Hola ${nombre}, ${frase} ${barberia}`;
  return {
    etiqueta: `${accion} por WhatsApp`,
    enlace: enlaceE164(
      cita.celular,
      cita.estado === 'cancelada' ? texto : conEnlace(texto, cita.codigo),
    ),
  };
```

En `mensajeCambio`, envolver `texto` con `conEnlace(..., cita.codigo)`. En `AvisarCambio.tsx`, agregar `whitespace-pre-line` al párrafo del globo.

En `e2e/datos.ts`, en la función `cita`: `asiste: id === 'c2',` y `codigo: 'a'.repeat(86),`.

- [ ] **Paso 4:** `npm run lint && npm test && npm run build && npx playwright test pantallas`. Esperado: pasan.
- [ ] **Paso 5:** commit `feat: mostrar la asistencia y enviar el enlace por WhatsApp`.

## Cierre

- [ ] Todas las comprobaciones: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo llvm-cov -p domain --fail-under-lines 90`, `npm run lint`, `npm test`, `npm run build`, `npx playwright test pantallas`.
- [ ] Recorrido de punta a punta con la API real: reservar, abrir el enlace, confirmar, cancelar (`web/e2e/reservar.spec.ts`), sin tocar los datos de la base de desarrollo del usuario (usar una base temporal y borrarla al terminar).
- [ ] Marcar las casillas de este plan y hacer commit.
- [ ] `git push -u origin feature/enlace-cita`. El pull request lo hace el usuario: entregarle título y descripción listos para copiar, con el enlace.
- [ ] Avisar al usuario que debe tener `ENLACE_SECRETO` en `backend/.env`, reiniciar la API y, en producción, poner una clave al azar.

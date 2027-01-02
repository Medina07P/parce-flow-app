# Plan del spec 30: reportes de ingresos

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Sin subagentes (pedido del usuario). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** En «Más → Reportes» se ve cuánto se cobró en la semana o el mes, comparado con el anterior.

**Architecture:** `domain` decide qué días se comparan y el porcentaje. Una consulta suma las citas atendidas de los dos rangos por barbero; RLS ya limita al barbero a las suyas. La web solo pinta y navega con las fechas que devuelve el servidor.

**Tech Stack:** Rust (Axum, sqlx), React, vitest, Playwright. Sin librerías nuevas y sin migración.

Spec: [2027-01-01-30-reportes-ingresos-design.md](../specs/2027-01-01-30-reportes-ingresos-design.md).

## Global Constraints

- El dueño ve el total y cada barbero; el barbero solo lo suyo (lo que produjo, no su comisión).
- No depende de la caja: cuentan las citas en estado `completada`, por `cita.precio`, que ya trae restado el premio o el cumpleaños.
- Semana de lunes a domingo, en la zona horaria de la barbería.
- El periodo en curso se compara hasta el mismo día del anterior (si es más corto, hasta su último día). Los cerrados, completos.
- Sin ingresos antes, no hay porcentaje.
- Interfaz en español, de tú; 360 px y controles de al menos 44 px.
- Rama `feature/mejoras-antes-de-publicar`, sin subirla. Pruebas solo contra la base local.

## Decisiones que el spec no fija

- Textos: en el periodo en curso, «12 % más que la semana pasada» («el mes pasado»); en los cerrados, «… que la semana anterior» («el mes anterior»). Si redondea a cero, «Igual que …».
- El dueño ve los barberos con alguna cita atendida en alguno de los dos rangos, por nombre. Los demás no salen.
- El periodo y la fecha van en la dirección (`?periodo=mes&fecha=2026-12-01`), como en la caja. Cambiar de pestaña vuelve al periodo actual.
- Una fecha futura muestra el periodo actual.

## Review Focus

- Que un barbero no reciba el total ni cifras de otro, ni llamando a la API.
- Una cita a las 11:30 p. m. del domingo cae en esa semana, no en la siguiente.
- El 31 de marzo se compara contra todo febrero.
- Al cambiar de periodo no se ven las cifras del anterior bajo el título nuevo.

---

### Task 1: Qué días se comparan

**Files:**
- Create: `backend/crates/domain/src/reportes.rs`
- Modify: `backend/crates/domain/src/fecha.rs`, `backend/crates/domain/src/lib.rs`

**Interfaces:**
- Produces: `Fecha::primero_del_mes()`; `TipoPeriodo::{Semana, Mes}`; `Rango { desde, hasta }`; `comparacion(tipo, fecha, hoy) -> Comparacion { periodo, actual, anterior, en_curso }`; `variacion(actual: i64, anterior: i64) -> Option<i64>`.

- [ ] **Step 1: Pruebas que fallan**, al final de `reportes.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn f(texto: &str) -> Fecha {
        Fecha::desde_iso(texto).unwrap()
    }

    fn r(desde: &str, hasta: &str) -> Rango {
        Rango {
            desde: f(desde),
            hasta: f(hasta),
        }
    }

    #[test]
    fn la_semana_en_curso_se_compara_hasta_el_mismo_dia() {
        // 2026-12-30 es miércoles.
        let c = comparacion(TipoPeriodo::Semana, f("2026-12-30"), f("2026-12-30"));
        assert_eq!(c.periodo, r("2026-12-28", "2027-01-03"));
        assert_eq!(c.actual, r("2026-12-28", "2026-12-30"));
        assert_eq!(c.anterior, r("2026-12-21", "2026-12-23"));
        assert!(c.en_curso);
    }

    #[test]
    fn los_periodos_cerrados_se_comparan_completos() {
        let c = comparacion(TipoPeriodo::Semana, f("2026-12-23"), f("2026-12-30"));
        assert_eq!(c.actual, r("2026-12-21", "2026-12-27"));
        assert_eq!(c.anterior, r("2026-12-14", "2026-12-20"));
        assert!(!c.en_curso);
        let c = comparacion(TipoPeriodo::Mes, f("2027-02-10"), f("2027-04-02"));
        assert_eq!(c.actual, r("2027-02-01", "2027-02-28"));
        assert_eq!(c.anterior, r("2027-01-01", "2027-01-31"));
    }

    #[test]
    fn un_mes_anterior_mas_corto_llega_hasta_su_ultimo_dia() {
        let c = comparacion(TipoPeriodo::Mes, f("2027-03-31"), f("2027-03-31"));
        assert_eq!(c.anterior, r("2027-02-01", "2027-02-28"));
        let c = comparacion(TipoPeriodo::Mes, f("2027-01-05"), f("2027-01-05"));
        assert_eq!(c.anterior, r("2026-12-01", "2026-12-05"));
    }

    #[test]
    fn una_fecha_futura_es_el_periodo_actual() {
        let hoy = f("2026-12-30");
        assert_eq!(
            comparacion(TipoPeriodo::Mes, f("2027-05-01"), hoy).periodo,
            r("2026-12-01", "2026-12-31")
        );
    }

    #[test]
    fn el_porcentaje_se_redondea_y_sin_ingresos_antes_no_hay() {
        assert_eq!(variacion(112_000, 100_000), Some(12));
        assert_eq!(variacion(9, 8), Some(13));
        assert_eq!(variacion(7, 8), Some(-13));
        assert_eq!(variacion(0, 50_000), Some(-100));
        assert_eq!(variacion(50_000, 0), None);
    }
}
```

- [ ] **Step 2:** `cargo test -p domain reportes` → no compila: faltan los tipos.

- [ ] **Step 3: Implementar.** En `fecha.rs`, dentro de `impl Fecha`:

```rust
    pub fn primero_del_mes(self) -> Self {
        let (anio, mes, _) = civil_de_dias(self.0);
        Self(dias_de_civil(anio, mes, 1))
    }
```

En `reportes.rs`:

```rust
//! Reportes de ingresos (spec 30): qué días se comparan.

use crate::Fecha;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoPeriodo {
    Semana,
    Mes,
}

/// De `desde` a `hasta`, los dos incluidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rango {
    pub desde: Fecha,
    pub hasta: Fecha,
}

#[derive(Debug, Clone, Copy)]
pub struct Comparacion {
    /// La semana o el mes entero.
    pub periodo: Rango,
    /// Lo que se suma: en el periodo en curso, hasta hoy.
    pub actual: Rango,
    pub anterior: Rango,
    pub en_curso: bool,
}

fn entero(tipo: TipoPeriodo, fecha: Fecha) -> Rango {
    match tipo {
        TipoPeriodo::Semana => {
            let desde = fecha.mas_dias(-i32::from(fecha.dia_semana()));
            Rango {
                desde,
                hasta: desde.mas_dias(6),
            }
        }
        TipoPeriodo::Mes => {
            let desde = fecha.primero_del_mes();
            Rango {
                desde,
                hasta: desde.mas_un_mes().mas_dias(-1),
            }
        }
    }
}

/// El periodo de `fecha` y contra qué se compara.
pub fn comparacion(tipo: TipoPeriodo, fecha: Fecha, hoy: Fecha) -> Comparacion {
    let periodo = entero(tipo, fecha.min(hoy));
    let mut anterior = entero(tipo, periodo.desde.mas_dias(-1));
    let en_curso = hoy <= periodo.hasta;
    if en_curso {
        let transcurridos = hoy.dias() - periodo.desde.dias();
        anterior.hasta = anterior.hasta.min(anterior.desde.mas_dias(transcurridos));
    }
    Comparacion {
        periodo,
        actual: Rango {
            desde: periodo.desde,
            hasta: periodo.hasta.min(hoy),
        },
        anterior,
        en_curso,
    }
}

/// Porcentaje de más o de menos, redondeado; sin ingresos antes no dice nada.
pub fn variacion(actual: i64, anterior: i64) -> Option<i64> {
    if anterior == 0 {
        return None;
    }
    let cambio = (i128::from(actual) - i128::from(anterior)) * 100;
    let base = i128::from(anterior);
    Some(((2 * cambio + cambio.signum() * base) / (2 * base)) as i64)
}
```

En `lib.rs`: `mod reportes;` y `pub use reportes::{Comparacion, Rango, TipoPeriodo, comparacion, variacion};`.

- [ ] **Step 4:** `cargo test -p domain` → pasa. **Commit** `feat: comparar semanas y meses para los reportes`.

---

### Task 2: La ruta

**Files:**
- Create: `backend/crates/application/src/reportes.rs`, `backend/crates/infrastructure/src/postgres/reportes.rs`, `backend/crates/api/src/reportes.rs`
- Modify: `application/src/lib.rs`, `infrastructure/src/postgres.rs` (`mod reportes;`), `api/src/{lib,openapi,main}.rs`, `api/contrato` (generado), `web/src/api/esquema.d.ts` (generado)
- Test: `backend/crates/api/tests/reportes.rs`

**Interfaces:**
- Consumes: Task 1.
- Produces: `GET /v1/barberias/{id}/reportes?periodo=semana|mes&fecha=AAAA-MM-DD` → `{ desde, hasta, en_curso, total: { total, citas, variacion? }, barberos: [{ id, nombre, cifras: { total, citas, variacion? } }] }`. `hasta` es el fin del periodo entero. Para el barbero, `barberos` viene vacía y `total` es lo suyo.

- [ ] **Step 1: Prueba que falla**, `api/tests/reportes.rs`. Copia de `api/tests/clientes.rs` el encabezado (`Verificador`, `id`, `pedir`/`ver`) y de `preparar` la barbería propia y la ajena, sus dueños, la sede, el servicio, y las fichas «Santiago» (con cuenta `SANTI`) y «Mateo»; la aplicación es `api::reportes(Arc::new(Reportes::new(identidades, Arc::new(RepositorioPostgres::new(api)))))`. En vez de sus citas, se insertan con:

```rust
    // (ficha, inicio en Bogotá, estado, precio)
    for (i, (ficha, inicio, estado, precio)) in [
        (santiago, "2020-01-08 10:00", "completada", 30_000),
        // Domingo casi a medianoche: en UTC ya es lunes.
        (santiago, "2020-01-12 23:30", "completada", 10_000),
        (santiago, "2020-01-01 10:00", "completada", 20_000),
        (santiago, "2020-01-09 10:00", "cancelada", 99_000),
        (santiago, "2020-01-09 11:00", "no_asistio", 99_000),
        (mateo, "2020-01-07 10:00", "completada", 50_000),
        // Semana anterior a la de todas: no debe sumar.
        (mateo, "2019-12-29 10:00", "completada", 77_000),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{mia}', '{ficha}', '{servicio}', '{cliente}',
                 tstzrange('{inicio}-05', '{inicio}-05'::timestamptz + interval '20 min'),
                 '{estado}', {precio}, 20, 'C{i}', 'P', '', gen_random_uuid(), 'v')"
        )))
        .execute(&dueno)
        .await
        .unwrap();
    }
```

(`cliente` es una sola ficha de cliente.) Pruebas:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_ve_el_total_y_cada_barbero(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, r) = p
        .ver(ANA, &format!("{}/reportes?periodo=semana&fecha=2020-01-08", p.mia))
        .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!((&r["desde"], &r["hasta"]), (&json!("2020-01-06"), &json!("2020-01-12")));
    assert_eq!(r["en_curso"], false);
    // 30 + 10 + 50 contra los 20 del 1 de enero.
    assert_eq!(r["total"], json!({ "total": 90_000, "citas": 3, "variacion": 350 }));
    assert_eq!(r["barberos"][0]["nombre"], "Mateo");
    assert_eq!(r["barberos"][0]["cifras"], json!({ "total": 50_000, "citas": 1 }));
    assert_eq!(r["barberos"][1]["cifras"], json!({ "total": 40_000, "citas": 2, "variacion": 100 }));
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_ve_lo_suyo(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ruta = format!("{}/reportes?periodo=semana&fecha=2020-01-08", p.mia);
    let (estado, r) = p.ver(SANTI, &ruta).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(r["total"], json!({ "total": 40_000, "citas": 2, "variacion": 100 }));
    assert_eq!(r["barberos"], json!([]));

    let ajena = format!("{}/reportes", p.ajena);
    assert_eq!(p.ver(SANTI, &ajena).await.0, StatusCode::NOT_FOUND);
    for mala in ["periodo=anio", "fecha=ayer"] {
        let ruta = format!("{}/reportes?{mala}", p.mia);
        assert_eq!(p.ver(ANA, &ruta).await.0, StatusCode::BAD_REQUEST, "{mala}");
    }
}
```

Si el código de «barbería ajena» o de «dato no válido» que devuelve la app es otro, se ajusta al que ya usan las demás rutas (`errores.rs`), no al revés.

- [ ] **Step 2:** `cargo test -p api --test reportes` → no compila.

- [ ] **Step 3: Caso de uso**, `application/src/reportes.rs` (`mod reportes;` y `pub use reportes::{Cifras, IngresoBarbero, Reporte, Reportes, RepositorioReportes};` en `lib.rs`):

```rust
//! Reportes de ingresos (spec 30).

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Comparacion, Fecha, Rango, Rol, TipoPeriodo, comparacion, variacion};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

/// Lo atendido a un barbero en los dos rangos.
pub struct IngresoBarbero {
    pub id: Uuid,
    pub nombre: String,
    pub total: i64,
    pub citas: i64,
    pub anterior: i64,
}

pub struct Cifras {
    pub total: i64,
    pub citas: i64,
    pub variacion: Option<i64>,
}

impl Cifras {
    fn de(total: i64, citas: i64, anterior: i64) -> Self {
        Self {
            total,
            citas,
            variacion: variacion(total, anterior),
        }
    }
}

pub struct Reporte {
    pub comparacion: Comparacion,
    pub total: Cifras,
    /// Solo para el dueño.
    pub barberos: Vec<(Uuid, String, Cifras)>,
}

#[async_trait]
pub trait RepositorioReportes: Send + Sync {
    /// Por nombre; el barbero solo recibe lo suyo.
    async fn ingresos(
        &self,
        m: &Miembro,
        actual: Rango,
        anterior: Rango,
    ) -> Result<Vec<IngresoBarbero>, ErrorRepositorio>;
}

pub struct Reportes {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioReportes>,
}

impl Reportes {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioReportes>) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    /// Sin `fecha`, el periodo actual.
    pub async fn ingresos(
        &self,
        token: &str,
        barberia: Uuid,
        tipo: TipoPeriodo,
        fecha: Option<Fecha>,
    ) -> Result<Reporte, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let comparacion = comparacion(tipo, fecha.unwrap_or(m.hoy), m.hoy);
        let filas = self
            .repositorio
            .ingresos(&m, comparacion.actual, comparacion.anterior)
            .await?;
        let total = Cifras::de(
            filas.iter().map(|f| f.total).sum(),
            filas.iter().map(|f| f.citas).sum(),
            filas.iter().map(|f| f.anterior).sum(),
        );
        let barberos = match m.rol {
            Rol::Dueno => filas
                .into_iter()
                .map(|f| (f.id, f.nombre, Cifras::de(f.total, f.citas, f.anterior)))
                .collect(),
            Rol::Barbero => Vec::new(),
        };
        Ok(Reporte {
            comparacion,
            total,
            barberos,
        })
    }
}
```

- [ ] **Step 4: Consulta**, `infrastructure/src/postgres/reportes.rs`. El rango anterior siempre termina antes de que empiece el actual, así que basta con comparar contra un borde:

```rust
use application::{ErrorRepositorio, IngresoBarbero, Miembro, RepositorioReportes};
use async_trait::async_trait;
use domain::Rango;

use super::catalogo::abrir;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioReportes for RepositorioPostgres {
    async fn ingresos(
        &self,
        m: &Miembro,
        actual: Rango,
        anterior: Rango,
    ) -> Result<Vec<IngresoBarbero>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT b.id, b.nombre,
                      coalesce(sum(c.precio) FILTER (WHERE d.dia >= $2::text::date), 0)::int8
                        AS "total!",
                      count(*) FILTER (WHERE d.dia >= $2::text::date) AS "citas!",
                      coalesce(sum(c.precio) FILTER (WHERE d.dia < $2::text::date), 0)::int8
                        AS "anterior!"
               FROM cita c
               JOIN barberia n ON n.id = c.barberia_id
               JOIN barbero b ON b.id = c.barbero_id
               CROSS JOIN LATERAL
                 (SELECT (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date AS dia) d
               WHERE c.barberia_id = $1 AND c.estado = 'completada'
                 AND (d.dia BETWEEN $2::text::date AND $3::text::date
                      OR d.dia BETWEEN $4::text::date AND $5::text::date)
               GROUP BY b.id, b.nombre
               ORDER BY lower(b.nombre), b.id"#,
            m.barberia_id,
            actual.desde.to_string(),
            actual.hasta.to_string(),
            anterior.desde.to_string(),
            anterior.hasta.to_string()
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| IngresoBarbero {
                id: f.id,
                nombre: f.nombre,
                total: f.total,
                citas: f.citas,
                anterior: f.anterior,
            })
            .collect())
    }
}
```

- [ ] **Step 5: Ruta**, `api/src/reportes.rs`:

```rust
//! Reportes de ingresos (spec 30).

use std::sync::Arc;

use application::{Cifras, ErrorAcceso, Reporte, Reportes};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use domain::{Fecha, TipoPeriodo};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReportePedido {
    /// `semana` (valor inicial) o `mes`.
    periodo: Option<String>,
    /// Cualquier día del periodo; sin ella, el actual.
    fecha: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct CifrasDato {
    total: i64,
    citas: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    variacion: Option<i64>,
}

impl From<Cifras> for CifrasDato {
    fn from(c: Cifras) -> Self {
        Self {
            total: c.total,
            citas: c.citas,
            variacion: c.variacion,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct BarberoReporteDato {
    id: Uuid,
    nombre: String,
    cifras: CifrasDato,
}

#[derive(Serialize, ToSchema)]
pub struct ReporteRespuesta {
    desde: String,
    /// Último día del periodo entero, aunque no haya llegado.
    hasta: String,
    en_curso: bool,
    total: CifrasDato,
    barberos: Vec<BarberoReporteDato>,
}

impl From<Reporte> for ReporteRespuesta {
    fn from(r: Reporte) -> Self {
        Self {
            desde: r.comparacion.periodo.desde.to_string(),
            hasta: r.comparacion.periodo.hasta.to_string(),
            en_curso: r.comparacion.en_curso,
            total: r.total.into(),
            barberos: r
                .barberos
                .into_iter()
                .map(|(id, nombre, cifras)| BarberoReporteDato {
                    id,
                    nombre,
                    cifras: cifras.into(),
                })
                .collect(),
        }
    }
}

#[utoipa::path(get, path = "/v1/barberias/{id}/reportes",
    params(("id" = Uuid, Path), ReportePedido),
    responses((status = 200, body = ReporteRespuesta)))]
pub async fn reporte(
    State(casos): State<Arc<Reportes>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(pedido): Query<ReportePedido>,
) -> Result<Json<ReporteRespuesta>, ErrorApi> {
    let tipo = match pedido.periodo.as_deref() {
        None | Some("semana") => TipoPeriodo::Semana,
        Some("mes") => TipoPeriodo::Mes,
        Some(_) => return Err(ErrorAcceso::DatoNoValido("periodo").into()),
    };
    let fecha = pedido
        .fecha
        .map(|f| Fecha::desde_iso(&f).ok_or(ErrorAcceso::DatoNoValido("fecha")))
        .transpose()?;
    Ok(Json(casos.ingresos(&token, id, tipo, fecha).await?.into()))
}

/// Se une a la aplicación aparte, como la de la caja.
pub fn reportes(casos: Arc<Reportes>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/reportes", get(reporte))
        .with_state(casos)
}
```

En `lib.rs`: `mod reportes;` y `pub use reportes::reportes;`. En `openapi.rs`: `reportes` en el `use` y `reportes::reporte,` en `paths`. En `main.rs`, junto a la caja:

```rust
    let reportes = Reportes::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    );
```

y `.merge(api::reportes(Arc::new(reportes)))`.

- [ ] **Step 6:** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`, `npm run api:tipos`, `cargo fmt --all`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`. **Commit** `feat: ingresos por semana y mes en la API`.

---

### Task 3: La pantalla

**Files:**
- Create: `web/src/features/reportes/Reportes.tsx`, `web/src/features/reportes/textos.ts`
- Modify: `web/src/App.tsx` (ruta `/b/:slug/reportes` con `<Protegida>`), `web/src/api/tipos.ts` (`export type Reporte = Esquemas['ReporteRespuesta'];`), `web/src/features/agenda/textos.ts` (exportar `diaMes`), `web/src/features/panel/Panel.tsx`, `web/e2e/{datos,pantallas.spec}.ts`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/reportes/Reportes.test.tsx`

**Interfaces:**
- Consumes: la ruta de la Task 2, `otroDia`, `pesos`.

- [ ] **Step 1: Pruebas que fallan:**

```tsx
import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const SEMANA = {
  desde: '2026-12-28',
  hasta: '2027-01-03',
  en_curso: true,
  total: { total: 112000, citas: 5, variacion: 12 },
  barberos: [{ id: 'b1', nombre: 'Julián', cifras: { total: 112000, citas: 5 } }],
};
const ANTES = {
  desde: '2026-12-21',
  hasta: '2026-12-27',
  en_curso: false,
  total: { total: 100000, citas: 1, variacion: -8 },
  barberos: [],
};
const base = {
  '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
  '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
  '/v1/barberias/1/reportes?periodo=semana': [200, SEMANA],
  '/v1/barberias/1/reportes?periodo=semana&fecha=2026-12-27': [200, ANTES],
} as Record<string, [number, unknown]>;

test('muestra la semana, cada barbero y retrocede a la anterior', async () => {
  apiFalsa(base);
  montar('/b/el-corte/reportes', authFalsa(ANA));

  expect(await screen.findByText('12 % más que la semana pasada')).toBeDefined();
  expect(screen.getByRole('heading', { name: '28 dic – 3 ene' })).toBeDefined();
  expect(screen.getByText('Julián')).toBeDefined();
  expect(screen.getByRole('button', { name: 'Siguiente' })).toHaveProperty('disabled', true);

  await userEvent.click(screen.getByRole('button', { name: 'Anterior' }));
  expect(await screen.findByText('8 % menos que la semana anterior')).toBeDefined();
  expect(screen.getByText('1 cita atendida')).toBeDefined();
});

test('la pestaña «Mes» pide el mes actual; sin ingresos antes no hay porcentaje', async () => {
  apiFalsa({
    ...base,
    '/v1/barberias/1/reportes?periodo=mes': [
      200,
      { ...SEMANA, desde: '2026-12-01', hasta: '2026-12-31', total: { total: 0, citas: 0 }, barberos: [] },
    ],
  });
  montar('/b/el-corte/reportes', authFalsa(ANA));
  await userEvent.click(await screen.findByRole('button', { name: 'Mes' }));

  expect(await screen.findByRole('heading', { name: 'dic 2026' })).toBeDefined();
  expect(screen.getByText('0 citas atendidas')).toBeDefined();
  expect(screen.queryByText(/que el mes/)).toBeNull();
});
```

Si el proyecto no usa `user-event`, se usa `fireEvent.click`, como en las demás pruebas.

- [ ] **Step 2:** `npm test -- Reportes` → falla: la ruta muestra «No encontramos esta página».

- [ ] **Step 3: Textos**, `features/reportes/textos.ts`. En `agenda/textos.ts` se agrega:

```ts
/** «3 ene». */
export const diaMes = (fecha: string) => {
  const d = leer(fecha);
  return `${d.getUTCDate()} ${MESES[d.getUTCMonth()]}`;
};
```

y en `reportes/textos.ts`:

```ts
import { diaMes } from '../agenda/textos';

export type Periodo = 'semana' | 'mes';

export function tituloPeriodo(periodo: Periodo, desde: string, hasta: string) {
  if (periodo === 'semana') return `${diaMes(desde)} – ${diaMes(hasta)}`;
  return `${diaMes(desde).split(' ')[1]} ${desde.slice(0, 4)}`;
}

/** «12 % más que la semana pasada»; sin ingresos antes, nada. */
export function comparado(variacion: number | null | undefined, periodo: Periodo, enCurso: boolean) {
  if (variacion === null || variacion === undefined) return '';
  const antes = `${periodo === 'semana' ? 'la semana' : 'el mes'} ${
    !enCurso ? 'anterior' : periodo === 'semana' ? 'pasada' : 'pasado'
  }`;
  if (variacion === 0) return `Igual que ${antes}`;
  return `${Math.abs(variacion)} % ${variacion > 0 ? 'más' : 'menos'} que ${antes}`;
}
```

- [ ] **Step 4: Pantalla**, `features/reportes/Reportes.tsx`. La respuesta se guarda junto con la ruta que la pidió (`key`), para que al cambiar de periodo no queden las cifras viejas:

```tsx
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { useSearchParams } from 'react-router';
import type { PanelBarberia, Reporte } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Volver } from '../../componentes/Volver';
import { otroDia } from '../agenda/textos';
import { ConBarberia } from '../panel/ConBarberia';
import { pesos } from '../reserva/textos';
import { comparado, type Periodo, tituloPeriodo } from './textos';

export function Reportes() {
  return <ConBarberia>{(barberia) => <Periodos barberia={barberia} />}</ConBarberia>;
}

function Periodos({ barberia }: { barberia: PanelBarberia }) {
  const [busqueda, setBusqueda] = useSearchParams();
  const periodo: Periodo = busqueda.get('periodo') === 'mes' ? 'mes' : 'semana';
  const fecha = busqueda.get('fecha');
  const ruta = `/barberias/${barberia.id}/reportes?periodo=${periodo}${fecha ? `&fecha=${fecha}` : ''}`;
  const ir = (nuevo: Periodo, dia?: string) =>
    setBusqueda({ periodo: nuevo, ...(dia && { fecha: dia }) }, { replace: true });

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">{barberia.rol === 'dueno' ? 'Reportes' : 'Mis ingresos'}</h1>
      <div className="grid grid-cols-2 gap-2">
        {(['semana', 'mes'] as const).map((p) => (
          <button
            key={p}
            type="button"
            aria-pressed={p === periodo}
            className="boton aria-pressed:border-texto aria-pressed:bg-texto aria-pressed:text-fondo"
            onClick={() => ir(p)}
          >
            {p === 'semana' ? 'Semana' : 'Mes'}
          </button>
        ))}
      </div>
      <Cifras key={ruta} ruta={ruta} periodo={periodo} barberia={barberia} ir={(dia) => ir(periodo, dia)} />
    </section>
  );
}

function Cifras({
  ruta,
  periodo,
  barberia: { moneda },
  ir,
}: {
  ruta: string;
  periodo: Periodo;
  barberia: PanelBarberia;
  ir: (dia: string) => void;
}) {
  const [reporte, reintentar] = useRecurso<Reporte>(ruta);
  if (reporte.estado === 'error') {
    return <AvisoError codigo={reporte.codigo} reintentar={reintentar} />;
  }
  if (reporte.estado === 'cargando') return <Cargando />;
  const { desde, hasta, en_curso, total, barberos } = reporte.datos;

  const detalle = (c: Reporte['total']) => (
    <>
      <p className="text-sm text-suave">
        {`${c.citas} ${c.citas === 1 ? 'cita atendida' : 'citas atendidas'}`}
      </p>
      {c.variacion != null && (
        <p className="text-sm font-bold">{comparado(c.variacion, periodo, en_curso)}</p>
      )}
    </>
  );

  return (
    <>
      <div className="flex items-center gap-2">
        <button
          type="button"
          aria-label="Anterior"
          className="boton w-12 shrink-0 rounded-full px-0"
          onClick={() => ir(otroDia(desde, -1))}
        >
          <ChevronLeft aria-hidden />
        </button>
        <h2 className="min-w-0 flex-1 text-center text-xl">{tituloPeriodo(periodo, desde, hasta)}</h2>
        <button
          type="button"
          aria-label="Siguiente"
          className="boton w-12 shrink-0 rounded-full px-0"
          disabled={en_curso}
          onClick={() => ir(otroDia(hasta, 1))}
        >
          <ChevronRight aria-hidden />
        </button>
      </div>
      <div className="tarjeta space-y-1 p-4">
        <p className="text-sm text-suave">Cobrado</p>
        <p className="font-titulo text-3xl font-extrabold tabular-nums">{pesos(total.total, moneda)}</p>
        {detalle(total)}
        {en_curso && total.variacion != null && (
          <p className="text-sm text-suave">Comparado hasta el mismo día.</p>
        )}
      </div>
      {barberos.length > 0 && (
        <ul className="space-y-2">
          {barberos.map((b) => (
            <li key={b.id} className="tarjeta space-y-1 p-4">
              <p className="flex justify-between gap-3">
                <b className="min-w-0 break-words">{b.nombre}</b>
                <b className="tabular-nums">{pesos(b.cifras.total, moneda)}</b>
              </p>
              {detalle(b.cifras)}
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
```

Registrar en `App.tsx`:

```tsx
      <Route
        path="/b/:slug/reportes"
        element={
          <Protegida>
            <Reportes />
          </Protegida>
        }
      />
```

En `Panel.tsx`, con el icono `ChartColumn` de `lucide-react`: en `DelDueno`, después de «Caja», `<Baldosa a={`/b/${slug}/reportes`} Icono={ChartColumn} titulo="Reportes" detalle="Semana y mes" />`; en `DelBarbero`, después de «Mi caja», la misma con `titulo="Mis ingresos"`.

- [ ] **Step 5:** `npm test -- Reportes` → pasa.

- [ ] **Step 6: Pantallas y pendientes.** En `e2e/datos.ts`, la respuesta `/v1/barberias/1/reportes` con un total de ocho cifras y dos barberos con nombre largo (el barbero recibe `barberos: []`). En `pantallas.spec.ts`: `${B}/reportes` como dueño, otra como `barbero`, y `${B}/reportes?periodo=mes`. En `pendientes.md`: «Reportes por servicio, horas pico, huecos, gráficas y descarga | Spec 30: sirven con meses de historia».

- [ ] **Step 7:** `npm run lint`, `npm test`, `npm run build` y `npx playwright test e2e/pantallas.spec.ts`. **Commit** `feat: reportes de ingresos en «Más»`.

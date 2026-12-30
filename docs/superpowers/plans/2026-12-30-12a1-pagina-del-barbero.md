# Plan: spec 12a, tanda 1 (página del barbero)

> **Para quien ejecute:** usar `superpowers:executing-plans`, tarea por tarea, con TDD y un commit por tarea. Las casillas (`- [ ]`) marcan el avance.

**Objetivo:** cada barbero tiene una página pública `/b/{slug}/con/{identificador}` con especialidades y redes, desde la que se reserva con él; el enlace muestra vista previa al compartirlo.

**Arquitectura:** las reglas de especialidades y redes viven en `domain`; el identificador lo pone la base con un disparador; la página pública reutiliza la portada de reservas (`GET /publico/barberias/{slug}`), que ya trae los barberos activos y tiene límite de frecuencia; el Worker añade las etiquetas Open Graph solo a los robots que arman vistas previas, para no sumar espera a las personas.

**Tecnologías:** Rust (axum, sqlx), PostgreSQL con RLS, React, Vite, Tailwind, Vitest, Cloudflare Workers.

**Fuentes:** [spec 12a](../specs/2026-12-30-12a-perfil-portafolio-design.md) y el prototipo aprobado `docs/prototipos/12a/perfil.html`, que manda en textos y aspecto.

**Rama:** `feature/pagina-barbero`, desde `develop`.

**Queda para la tanda 2:** el portafolio, `GET /publico/barberias/{slug}/barberos/{identificador}`, la confirmación de permiso de imagen y cambiar «Ver perfil» por «Ver trabajos».

## Restricciones globales

- Especialidades: máximo 6, de 1 a 24 caracteres, sin repetidas (sin distinguir mayúsculas).
- Redes: Instagram, TikTok, Facebook y YouTube, opcionales, solo `https` del dominio de cada una, hasta 200 caracteres.
- El identificador es único por barbería, no cambia al editar el nombre y, si se repite, lleva número (`juan-2`).
- Barbero inactivo, inexistente o barbería que no recibe reservas: la misma pantalla, «Esta página no está disponible».
- El dueño edita cualquier perfil; el barbero, solo el suyo. Se comprueba en el servidor.
- La CSP no cambia.
- Sin desplazamiento horizontal desde 320 px, controles de 44 px como mínimo, sin emojis: iconos `lucide-react` o SVG propios, y badges.
- En las pantallas, usar las skills `impeccable` y `frontend-design`.
- Antes de cada commit, en `backend/`: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; en `web/`: `npm run lint`, `npm test`, `npm run build`. Prettier solo en los archivos tocados: `npx prettier --write --single-quote --print-width 100 <archivos>`.
- PostgreSQL local está en el puerto 5433. No agregar `backend/.sqlx/` a ningún commit.
- Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

## Mapa de archivos

| Archivo | Responsabilidad |
|---|---|
| `backend/crates/domain/src/perfil.rs` (nuevo) | Reglas de especialidades y enlaces de redes |
| `backend/migrations/0010_perfil_publico.sql` (nuevo) | Columnas, identificador y permisos |
| `application/src/{puertos_catalogo,puertos_reservas,catalogo}.rs` | Datos y caso de uso del perfil |
| `infrastructure/src/postgres/{catalogo,publico}.rs` | Consultas |
| `api/src/{catalogo,publico}.rs` | Peticiones y respuestas |
| `web/src/features/equipo/{Especialidades.tsx (nuevo),Perfil.tsx}` | Editar el perfil |
| `web/src/features/barbero/{PaginaBarbero,IconoRed}.tsx` (nuevos) | La página pública |
| `web/src/features/reserva/{Reservar,Opciones}.tsx` | «Reservar con» y «Ver perfil» |
| `web/worker/{index.ts,vistaPrevia.ts (nuevo)}` | Open Graph |

---

## Tarea 1: las reglas del perfil

**Archivos:** crear `backend/crates/domain/src/perfil.rs`; modificar `domain/src/lib.rs`.

**Produce:**

```rust
pub enum Red { Instagram, TikTok, YouTube, Facebook }
pub fn leer_especialidades(lista: &[String]) -> Option<Vec<String>>;
/// `None`: no vale. `Some(None)`: vacío.
pub fn leer_enlace_de_red(red: Red, texto: &str) -> Option<Option<String>>;
```

- [ ] **Paso 1: escribir las pruebas** en `perfil.rs`:

```rust
//! Especialidades y redes del perfil del barbero (spec 12a, §2).

#[cfg(test)]
mod tests {
    use super::*;

    fn lista(textos: &[&str]) -> Vec<String> {
        textos.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn las_especialidades_se_limpian_y_no_se_repiten() {
        assert_eq!(
            leer_especialidades(&lista(&["  Corte   clásico ", "Barba", "barba"])),
            Some(lista(&["Corte clásico", "Barba"]))
        );
        assert_eq!(leer_especialidades(&[]), Some(vec![]));
    }

    #[test]
    fn hay_tope_de_cantidad_y_de_largo() {
        let seis = lista(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(leer_especialidades(&seis), Some(seis.clone()));
        assert_eq!(leer_especialidades(&lista(&["a", "b", "c", "d", "e", "f", "g"])), None);
        assert!(leer_especialidades(&["ñ".repeat(24)]).is_some());
        assert_eq!(leer_especialidades(&["a".repeat(25)]), None);
        assert_eq!(leer_especialidades(&lista(&["  "])), None);
        assert_eq!(leer_especialidades(&lista(&["a\u{7}"])), None);
    }

    #[test]
    fn solo_https_del_dominio_de_cada_red() {
        for (red, url) in [
            (Red::Instagram, "https://instagram.com/juan"),
            (Red::Instagram, "https://www.instagram.com/juan/"),
            (Red::TikTok, "https://www.tiktok.com/@juan"),
            (Red::YouTube, "https://youtube.com/@juan?sub=1"),
            (Red::Facebook, "https://m.facebook.com/juan"),
        ] {
            assert_eq!(leer_enlace_de_red(red, url), Some(Some(url.into())), "{url}");
        }
        assert_eq!(leer_enlace_de_red(Red::Instagram, "  "), Some(None));
        for url in [
            "http://instagram.com/juan",
            "https://instagram.com.malo.co/juan",
            "https://malo.co/instagram.com",
            "https://instagram.com@malo.co/",
            "https://instagram.com:8080/juan",
            "https://tiktok.com/@juan",
            "https://instagram.com/a b",
            "https://instagram.com/\"><script>",
            "javascript:alert(1)",
        ] {
            assert_eq!(leer_enlace_de_red(Red::Instagram, url), None, "{url}");
        }
        let largo = format!("https://instagram.com/{}", "a".repeat(200));
        assert_eq!(leer_enlace_de_red(Red::Instagram, &largo), None);
    }
}
```

- [ ] **Paso 2:** en `lib.rs` agregar `mod perfil;` y `pub use perfil::{MAX_ESPECIALIDAD, MAX_ESPECIALIDADES, Red, leer_enlace_de_red, leer_especialidades};`. `cargo test -p domain`. Esperado: no compila.

- [ ] **Paso 3: implementar**, encima de las pruebas:

```rust
pub const MAX_ESPECIALIDADES: usize = 6;
pub const MAX_ESPECIALIDAD: usize = 24;
const MAX_ENLACE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Red {
    Instagram,
    TikTok,
    YouTube,
    Facebook,
}

impl Red {
    fn dominios(self) -> &'static [&'static str] {
        match self {
            Self::Instagram => &["instagram.com", "www.instagram.com"],
            Self::TikTok => &["tiktok.com", "www.tiktok.com"],
            Self::YouTube => &["youtube.com", "www.youtube.com"],
            Self::Facebook => &["facebook.com", "www.facebook.com", "m.facebook.com"],
        }
    }
}

pub fn leer_especialidades(lista: &[String]) -> Option<Vec<String>> {
    let mut salida: Vec<String> = Vec::new();
    for texto in lista {
        let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
        if limpio.is_empty()
            || limpio.chars().count() > MAX_ESPECIALIDAD
            || limpio.chars().any(char::is_control)
        {
            return None;
        }
        let repetida = salida
            .iter()
            .any(|e| e.to_lowercase() == limpio.to_lowercase());
        if !repetida {
            salida.push(limpio);
        }
    }
    (salida.len() <= MAX_ESPECIALIDADES).then_some(salida)
}

pub fn leer_enlace_de_red(red: Red, texto: &str) -> Option<Option<String>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(None);
    }
    let raro = |c: char| c.is_whitespace() || c.is_control() || "\"'<>\\".contains(c);
    if texto.len() > MAX_ENLACE || texto.chars().any(raro) {
        return None;
    }
    let dominio = texto
        .strip_prefix("https://")?
        .split(['/', '?', '#'])
        .next()?
        .to_ascii_lowercase();
    red.dominios()
        .contains(&dominio.as_str())
        .then(|| Some(texto.to_owned()))
}
```

- [ ] **Paso 4:** `cargo test -p domain` (pasa) y `cargo llvm-cov -p domain --fail-under-lines 90`.
- [ ] **Paso 5:** commit `feat: reglas de especialidades y redes del barbero`.

## Tarea 2: la base

**Archivos:** crear `backend/migrations/0010_perfil_publico.sql` y `backend/crates/infrastructure/tests/esquema_perfil.rs`.

**Produce:** columnas de `barbero`: `identificador text NOT NULL`, `especialidades text[] NOT NULL`, `instagram`, `tiktok`, `youtube`, `facebook` (`text` nulos).

- [ ] **Paso 1: escribir la prueba** `tests/esquema_perfil.rs`:

```rust
//! El identificador público del barbero y lo que ve el rol público.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

async fn valor<T>(pool: &PgPool, sentencia: String) -> T
where
    T: Send + Unpin + for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn barberia(pool: &PgPool, slug: &str) -> (Uuid, Uuid) {
    let barberia: Uuid = valor(
        pool,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date) RETURNING id"
        ),
    )
    .await;
    let sede = valor(
        pool,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    (barberia, sede)
}

async fn barbero(pool: &PgPool, (barberia, sede): (Uuid, Uuid), nombre: &str) -> String {
    valor(
        pool,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', '{nombre}', 0) RETURNING identificador"
        ),
    )
    .await
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_identificador_sale_del_nombre(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let a = barberia(&dueno, "a").await;
    let b = barberia(&dueno, "b").await;
    assert_eq!(barbero(&dueno, a, "Ángel Peña").await, "angel-pena");
    assert_eq!(barbero(&dueno, a, "Juan").await, "juan");
    assert_eq!(barbero(&dueno, a, "Juan").await, "juan-2");
    assert_eq!(barbero(&dueno, a, "JUAN!").await, "juan-3");
    assert_eq!(barbero(&dueno, b, "Juan").await, "juan");
    assert_eq!(barbero(&dueno, a, "***").await, "barbero");

    sqlx::query("UPDATE barbero SET nombre = 'Pedro' WHERE identificador = 'angel-pena'")
        .execute(&dueno)
        .await
        .unwrap();
    let queda: String = valor(
        &dueno,
        "SELECT identificador FROM barbero WHERE nombre = 'Pedro'".into(),
    )
    .await;
    assert_eq!(queda, "angel-pena");
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_lee_el_perfil(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let mut publico = PgConnection::connect_with(
        &opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    let mut tx = publico.begin().await.unwrap();
    sqlx::query(
        "SELECT identificador, especialidades, instagram, tiktok, youtube, facebook FROM barbero",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();
}
```

- [ ] **Paso 2:** `cargo test -p infrastructure --test esquema_perfil`. Esperado: falla, `column "identificador" does not exist`.

- [ ] **Paso 3: escribir la migración:**

```sql
-- Perfil público del barbero (spec 12a).
ALTER TABLE barbero
  ADD COLUMN identificador text,
  ADD COLUMN especialidades text[] NOT NULL DEFAULT '{}'
    CHECK (cardinality(especialidades) <= 6),
  ADD COLUMN instagram text CHECK (char_length(instagram) <= 200),
  ADD COLUMN tiktok text CHECK (char_length(tiktok) <= 200),
  ADD COLUMN youtube text CHECK (char_length(youtube) <= 200),
  ADD COLUMN facebook text CHECK (char_length(facebook) <= 200);

-- Lo que va en la dirección: minúsculas sin tildes y guiones.
CREATE FUNCTION identificador_de(nombre text) RETURNS text LANGUAGE sql IMMUTABLE
  RETURN coalesce(nullif(trim(both '-' from left(trim(both '-' from regexp_replace(
    translate(lower(nombre), 'áàäâãéèëêíìïîóòöôõúùüûñç', 'aaaaaeeeeiiiiooooouuuunc'),
    '[^a-z0-9]+', '-', 'g')), 40)), ''), 'barbero');

CREATE FUNCTION identificador_libre(barberia uuid, nombre text) RETURNS text
LANGUAGE plpgsql AS $$
DECLARE
  base text := identificador_de(nombre);
  candidato text := base;
  n int := 1;
BEGIN
  -- Dos altas a la vez del mismo nombre esperan turno.
  PERFORM pg_advisory_xact_lock(hashtextextended(barberia::text, 12));
  WHILE EXISTS (SELECT 1 FROM barbero b
                WHERE b.barberia_id = barberia AND b.identificador = candidato) LOOP
    n := n + 1;
    candidato := base || '-' || n;
  END LOOP;
  RETURN candidato;
END $$;

DO $$
DECLARE f record;
BEGIN
  FOR f IN SELECT id, barberia_id, nombre FROM barbero ORDER BY creado_en, id LOOP
    UPDATE barbero SET identificador = identificador_libre(f.barberia_id, f.nombre)
    WHERE id = f.id;
  END LOOP;
END $$;

ALTER TABLE barbero
  ALTER COLUMN identificador SET NOT NULL,
  ADD UNIQUE (barberia_id, identificador);

CREATE FUNCTION poner_identificador() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  NEW.identificador := identificador_libre(NEW.barberia_id, NEW.nombre);
  RETURN NEW;
END $$;

CREATE TRIGGER barbero_identificador BEFORE INSERT ON barbero
  FOR EACH ROW EXECUTE FUNCTION poner_identificador();

GRANT SELECT (identificador, especialidades, instagram, tiktok, youtube, facebook)
  ON barbero TO parce_publico;
```

- [ ] **Paso 4:** `sqlx migrate run`, `cargo test -p infrastructure --test esquema_perfil` (pasa) y `cargo test`.
- [ ] **Paso 5:** commit `feat: identificador, especialidades y redes del barbero en la base`.

## Tarea 3: el perfil en la API

**Archivos:** modificar `application/src/{puertos_catalogo.rs,puertos_reservas.rs,catalogo.rs,lib.rs}`, `infrastructure/src/postgres/{catalogo.rs,publico.rs}`, `api/src/{catalogo.rs,publico.rs}`, `backend/openapi.json`, `web/src/api/esquema.d.ts`; pruebas en `application/tests/{catalogo,reservas}.rs`, `infrastructure/tests/catalogo.rs` y `api/tests/{catalogo,publico}.rs`.

**Consume:** tareas 1 y 2.

**Produce:**

```rust
// puertos_catalogo.rs
#[derive(Debug, Clone, Default)]
pub struct Redes {
    pub instagram: Option<String>,
    pub tiktok: Option<String>,
    pub youtube: Option<String>,
    pub facebook: Option<String>,
}
#[derive(Debug, Clone)]
pub struct DatosPerfil {
    pub descripcion: String,
    pub especialidades: Vec<String>,
    pub redes: Redes,
}
// `Barbero` y `BarberoPublico` suman:
//   pub identificador: String, pub especialidades: Vec<String>, pub redes: Redes
// `RepositorioCatalogo::cambiar_descripcion` se reemplaza por:
async fn cambiar_perfil(&self, m: &Miembro, id: Uuid, datos: &DatosPerfil)
    -> Result<bool, ErrorRepositorio>;
```

JSON de `BarberoRespuesta` y `BarberoOfrecido`: `identificador`, `especialidades`, `instagram`, `tiktok`, `youtube`, `facebook` (los cuatro últimos, `string | null`).

- [ ] **Paso 1: escribir las pruebas.** En `application/tests/catalogo.rs`, el falso reemplaza `cambiar_descripcion` por:

```rust
    async fn cambiar_perfil(
        &self,
        _: &Miembro,
        _: Uuid,
        d: &DatosPerfil,
    ) -> Result<bool, ErrorRepositorio> {
        self.anotar(format!(
            "perfil {} {:?} {:?}",
            d.descripcion, d.especialidades, d.redes.instagram
        ));
        Ok(true)
    }
```

El constructor `barbero()` de ese archivo y el de `tests/reservas.rs` suman `identificador: "santiago".into(), especialidades: vec![], redes: Redes::default(),`. Cada llamada a `cambiar_perfil(.., "texto")` de las pruebas pasa a `cambiar_perfil(.., perfil("texto"))`, con:

```rust
fn perfil(descripcion: &str) -> DatosPerfil {
    DatosPerfil {
        descripcion: descripcion.into(),
        especialidades: vec![],
        redes: Redes::default(),
    }
}
```

y se agrega, con los mismos ayudantes que usan las pruebas del perfil de ese archivo:

```rust
    let mut malo = perfil("x");
    malo.especialidades = vec!["a".repeat(25)];
    // Err(ErrorAcceso::DatoNoValido("especialidades"))
    let mut malo = perfil("x");
    malo.redes.tiktok = Some("https://malo.co".into());
    // Err(ErrorAcceso::DatoNoValido("tiktok"))
```

En `infrastructure/tests/catalogo.rs`, las tres llamadas a `cambiar_descripcion(&x, id, "t")` pasan a `cambiar_perfil(&x, id, &perfil("t"))`, y la prueba del barbero que edita lo suyo comprueba que vuelven `especialidades` y `redes`. En `api/tests/catalogo.rs`, el `PATCH` del perfil envía y comprueba `especialidades` e `instagram`; en `api/tests/publico.rs`, la portada trae `identificador`.

- [ ] **Paso 2:** `cargo test`. Esperado: no compila.

- [ ] **Paso 3: implementar.** En `catalogo.rs` (aplicación), reemplazar `cambiar_perfil`:

```rust
    pub async fn cambiar_perfil(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        d: DatosPerfil,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.del_perfil(token, barberia, id).await?;
        let datos = DatosPerfil {
            descripcion: descripcion_valida(&d.descripcion)
                .ok_or(ErrorAcceso::DatoNoValido("descripcion"))?
                .to_owned(),
            especialidades: leer_especialidades(&d.especialidades)
                .ok_or(ErrorAcceso::DatoNoValido("especialidades"))?,
            redes: Redes {
                instagram: enlace(Red::Instagram, d.redes.instagram, "instagram")?,
                tiktok: enlace(Red::TikTok, d.redes.tiktok, "tiktok")?,
                youtube: enlace(Red::YouTube, d.redes.youtube, "youtube")?,
                facebook: enlace(Red::Facebook, d.redes.facebook, "facebook")?,
            },
        };
        if !self.repositorio.cambiar_perfil(&m, id, &datos).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        self.barbero(&m, id).await
    }
```

y, junto a `exigir`:

```rust
fn enlace(
    red: Red,
    valor: Option<String>,
    campo: &'static str,
) -> Result<Option<String>, ErrorAcceso> {
    leer_enlace_de_red(red, valor.as_deref().unwrap_or_default())
        .ok_or(ErrorAcceso::DatoNoValido(campo))
}
```

Exportar `DatosPerfil` y `Redes` en `application/src/lib.rs`.

En `postgres/catalogo.rs`, la consulta de `barberos` suma `b.identificador, b.especialidades, b.instagram, b.tiktok, b.youtube, b.facebook` y el mapeo:

```rust
                identificador: f.identificador,
                especialidades: f.especialidades,
                redes: Redes {
                    instagram: f.instagram,
                    tiktok: f.tiktok,
                    youtube: f.youtube,
                    facebook: f.facebook,
                },
```

y `cambiar_descripcion` pasa a:

```rust
    async fn cambiar_perfil(
        &self,
        m: &Miembro,
        id: Uuid,
        d: &DatosPerfil,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambiadas = sqlx::query!(
            "UPDATE barbero SET descripcion = $3, especialidades = $4, instagram = $5,
                    tiktok = $6, youtube = $7, facebook = $8
             WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id,
            d.descripcion,
            &d.especialidades,
            d.redes.instagram.as_deref(),
            d.redes.tiktok.as_deref(),
            d.redes.youtube.as_deref(),
            d.redes.facebook.as_deref()
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?
        .rows_affected();
        if cambiadas == 0 {
            return Ok(false);
        }
        cerrar(tx, m, "perfil_cambiado", id).await?;
        Ok(true)
    }
```

En `postgres/publico.rs`, la consulta de barberos de `oferta` pasa a `SELECT id, nombre, color, descripcion, foto, identificador, especialidades, instagram, tiktok, youtube, facebook FROM barbero …` y el `BarberoPublico` se llena igual que arriba, con `b.`.

En `api/src/catalogo.rs`:

```rust
#[derive(Deserialize, ToSchema)]
pub struct PerfilPeticion {
    descripcion: String,
    especialidades: Vec<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
}

impl From<PerfilPeticion> for DatosPerfil {
    fn from(p: PerfilPeticion) -> Self {
        Self {
            descripcion: p.descripcion,
            especialidades: p.especialidades,
            redes: Redes {
                instagram: p.instagram,
                tiktok: p.tiktok,
                youtube: p.youtube,
                facebook: p.facebook,
            },
        }
    }
}
```

El manejador llama `casos.cambiar_perfil(&token, id, bid, p.into())`. `BarberoRespuesta` (y `BarberoOfrecido` en `publico.rs`) suman `identificador: String`, `especialidades: Vec<String>`, `instagram`, `tiktok`, `youtube`, `facebook: Option<String>`, llenados desde `b.redes`.

- [ ] **Paso 4:** regenerar el contrato y los tipos:

```bash
cd backend && ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato && cargo test
cd ../web && npm run api:tipos
```

- [ ] **Paso 5:** commit `feat: especialidades y redes del barbero en la API`.

## Tarea 4: editar el perfil

**Archivos:** crear `web/src/features/equipo/Especialidades.tsx` y `web/src/features/equipo/Perfil.test.tsx`; modificar `Perfil.tsx`, `componentes/Mensaje.tsx` y los datos de `Equipo.test.tsx`.

**Produce:** `<Especialidades valor={string[]} cambiar={(v: string[]) => void} />`.

- [ ] **Paso 1: escribir la prueba** `Perfil.test.tsx`:

```tsx
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'barbero' };
const BARBEROS = '/v1/barberias/1/barberos';
const MIO = {
  id: 'b1',
  nombre: 'Juan',
  identificador: 'juan',
  color: 0,
  descripcion: '',
  especialidades: ['Barba'],
  instagram: null,
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null,
  activo: true,
  servicios: [],
  acceso: null,
  es_mio: true,
  horario: [],
};

test('guarda especialidades y redes, y muestra la dirección de la página', async () => {
  const falsa = apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, estado: 'al_dia', moneda: 'COP' }],
    [BARBEROS]: [200, [MIO]],
    [`PATCH ${BARBEROS}/b1/perfil`]: [200, MIO],
  });
  montar('/b/el-corte/perfil', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi perfil' });
  expect(screen.getByText(/\/b\/el-corte\/con\/juan$/)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Degradado' }));
  fireEvent.change(screen.getByLabelText('Otra'), { target: { value: 'barba' } });
  fireEvent.click(screen.getByRole('button', { name: 'Agregar' }));
  fireEvent.change(screen.getByLabelText('Instagram'), {
    target: { value: 'https://instagram.com/juan' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Guardar perfil' }));

  await waitFor(() => expect(screen.getByText('Perfil guardado.')).toBeTruthy());
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PATCH')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({
    descripcion: '',
    especialidades: ['Barba', 'Degradado'],
    instagram: 'https://instagram.com/juan',
    tiktok: null,
    youtube: null,
    facebook: null,
  });
});
```

- [ ] **Paso 2:** `npm test -- Perfil`. Esperado: falla, no existe el botón «Degradado».

- [ ] **Paso 3: implementar** `Especialidades.tsx`:

```tsx
import { Plus, X } from 'lucide-react';
import { useState } from 'react';

const SUGERIDAS = ['Degradado', 'Barba', 'Diseños', 'Corte clásico', 'Niños', 'Color', 'Cejas'];
const TOPE = 6;
const CHIP = 'inline-flex min-h-11 items-center gap-1.5 rounded-2xl border-2 px-3.5';

export function Especialidades({
  valor,
  cambiar,
}: {
  valor: string[];
  cambiar: (valor: string[]) => void;
}) {
  const [otra, setOtra] = useState('');
  const lleno = valor.length >= TOPE;
  const esta = (texto: string) => valor.some((v) => v.toLowerCase() === texto.toLowerCase());

  function poner(texto: string) {
    const limpio = texto.trim().replace(/\s+/g, ' ');
    if (!limpio || lleno || esta(limpio)) return;
    cambiar([...valor, limpio]);
  }

  return (
    <fieldset>
      <legend className="font-bold">
        Especialidades <span className="text-suave tabular-nums">{valor.length} de {TOPE}</span>
      </legend>
      <div className="mt-1 flex flex-wrap gap-2">
        {valor.map((v) => (
          <button
            key={v}
            type="button"
            className={`${CHIP} border-texto bg-texto font-bold text-fondo`}
            aria-label={`Quitar ${v}`}
            onClick={() => cambiar(valor.filter((x) => x !== v))}
          >
            {v}
            <X aria-hidden size={14} />
          </button>
        ))}
        {!lleno &&
          SUGERIDAS.filter((s) => !esta(s)).map((s) => (
            <button
              key={s}
              type="button"
              className={`${CHIP} border-dashed border-borde`}
              onClick={() => poner(s)}
            >
              <Plus aria-hidden size={14} />
              {s}
            </button>
          ))}
      </div>
      {lleno ? (
        <p className="mt-1 text-sm text-suave">Quita una para agregar otra.</p>
      ) : (
        <div className="mt-2 flex items-end gap-2">
          <label className="min-w-0 flex-1 font-bold">
            Otra
            <input
              className="campo mt-1"
              maxLength={24}
              value={otra}
              onChange={(e) => setOtra(e.target.value)}
              onKeyDown={(e) => {
                if (e.key !== 'Enter') return;
                e.preventDefault();
                poner(otra);
                setOtra('');
              }}
            />
          </label>
          <button
            type="button"
            className="boton"
            onClick={() => {
              poner(otra);
              setOtra('');
            }}
          >
            Agregar
          </button>
        </div>
      )}
    </fieldset>
  );
}
```

En `Perfil.tsx`:

```tsx
// fuera del componente
const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

// en `Editar`, junto a `descripcion`
const [especialidades, setEspecialidades] = useState(inicial.especialidades);
const [redes, setRedes] = useState({
  instagram: inicial.instagram ?? '',
  tiktok: inicial.tiktok ?? '',
  youtube: inicial.youtube ?? '',
  facebook: inicial.facebook ?? '',
});
const pagina = `/b/${barberia.slug}/con/${barbero.identificador}`;

function guardar(evento: FormEvent) {
  evento.preventDefault();
  void mandar('perfil', 'PATCH', 'Perfil guardado.', {
    descripcion,
    especialidades,
    instagram: redes.instagram.trim() || null,
    tiktok: redes.tiktok.trim() || null,
    youtube: redes.youtube.trim() || null,
    facebook: redes.facebook.trim() || null,
  });
}
```

Antes del formulario, la dirección de la página:

```tsx
<section>
  <p className="text-sm text-suave">{delDueno ? 'Su' : 'Tu'} página</p>
  <p className="rounded-2xl border-2 border-borde bg-superficie px-3 py-2.5 break-all">
    {window.location.host}
    {pagina}
  </p>
  <div className="mt-2 space-y-2">
    <CopiarEnlace texto="Copiar enlace" ruta={pagina} />
    <a className="boton w-full" href={pagina} target="_blank" rel="noopener">
      Ver página
    </a>
  </div>
</section>
```

Dentro del formulario, después de la descripción:

```tsx
<Especialidades valor={especialidades} cambiar={setEspecialidades} />
<fieldset className="space-y-3">
  <legend className="font-bold">Redes (opcionales)</legend>
  {REDES.map(([clave, nombre]) => (
    <label key={clave} className="block font-bold">
      {nombre}
      <input
        className="campo mt-1 font-normal"
        type="url"
        inputMode="url"
        placeholder="https://"
        maxLength={200}
        value={redes[clave]}
        onChange={(e) => setRedes((r) => ({ ...r, [clave]: e.target.value }))}
      />
    </label>
  ))}
</fieldset>
```

El título del dueño pasa a `Perfil de ${barbero.nombre}` y el texto de ayuda a «Lo que pongas aquí lo ven tus clientes.» En `Ficha.tsx` (equipo) y `Panel.tsx`, «Foto y descripción» pasa a «Perfil» y «Foto, especialidades y redes». En `Mensaje.tsx`, `CAMPOS` suma:

```ts
  especialidades: 'Hasta 6 especialidades, de máximo 24 caracteres.',
  instagram: 'Pega la dirección completa de Instagram, empezando por https://',
  tiktok: 'Pega la dirección completa de TikTok, empezando por https://',
  youtube: 'Pega la dirección completa de YouTube, empezando por https://',
  facebook: 'Pega la dirección completa de Facebook, empezando por https://',
```

`SANTI` en `Equipo.test.tsx` suma los seis campos nuevos, y las pruebas que buscan «Foto y descripción» usan los textos nuevos.

- [ ] **Paso 4:** `npm test`, `npm run lint`, `npm run build`.
- [ ] **Paso 5:** commit `feat: editar especialidades y redes en el perfil`.

## Tarea 5: la página pública y «Reservar con»

**Archivos:** crear `web/src/features/barbero/{PaginaBarbero.tsx,IconoRed.tsx,PaginaBarbero.test.tsx}`; modificar `App.tsx`, `features/reserva/{Reservar.tsx,Opciones.tsx}` y `Reservar.test.tsx`.

**Consume:** `PortadaPublica` con los campos de la tarea 3; `Retrato`, `Encabezado`, `Bloqueo`, `usePublico`.

- [ ] **Paso 1: escribir las pruebas.** `PaginaBarbero.test.tsx`:

```tsx
import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BASE = '/v1/publico/barberias/el-corte';
const JUAN = {
  id: 'b1',
  nombre: 'Juan',
  identificador: 'juan',
  color: 0,
  descripcion: 'Degradados.',
  especialidades: ['Barba'],
  instagram: 'https://instagram.com/juan',
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null,
  servicios: ['s1'],
};
const PORTADA = {
  nombre: 'El Corte',
  whatsapp: null,
  moneda: 'COP',
  hoy: '2026-12-30',
  recibe_reservas: true,
  servicios: [{ id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000 }],
  barberos: [JUAN],
};

test('muestra el perfil y lleva a reservar con él', async () => {
  apiFalsa({ [BASE]: [200, PORTADA] });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Juan' });
  expect(screen.getByText('Barba')).toBeTruthy();
  const instagram = screen.getByRole('link', { name: 'Instagram' });
  expect(instagram.getAttribute('href')).toBe('https://instagram.com/juan');
  expect(instagram.getAttribute('rel')).toContain('noopener');
  expect(screen.queryByRole('link', { name: 'TikTok' })).toBeNull();
  const reservar = screen.getByRole('link', { name: 'Reservar con Juan' });
  expect(reservar.getAttribute('href')).toBe('/b/el-corte?barbero=juan');
});

test.each([
  ['un barbero que no está', '/b/el-corte/con/nadie', PORTADA],
  ['una barbería que no recibe', '/b/el-corte/con/juan', { ...PORTADA, recibe_reservas: false }],
])('no muestra nada de %s', async (_, ruta, portada) => {
  apiFalsa({ [BASE]: [200, portada] });
  montar(ruta, authFalsa(null));

  await screen.findByRole('heading', { name: 'Esta página no está disponible' });
  expect(screen.queryByText('Degradados.')).toBeNull();
});
```

En `Reservar.test.tsx`, los barberos de `PORTADA` suman `identificador` (`santiago`, `mateo`) y se agrega:

```tsx
test('con «Reservar con» el barbero llega elegido y solo salen sus servicios', async () => {
  api();
  montar('/b/el-corte?barbero=santiago', authFalsa(null));

  await screen.findByText(/Reservas con/);
  expect(screen.queryByRole('radio', { name: /^Barba/ })).toBeNull();
  expect(screen.queryByRole('heading', { name: 'Día y hora' })).toBeNull();
  tocar(/^Corte/);
  expect(screen.getByRole('radio', { name: /Santiago/ })).toHaveProperty('checked', true);
  expect(screen.getByRole('heading', { name: 'Día y hora' })).toBeTruthy();
});
```

- [ ] **Paso 2:** `npm test`. Esperado: fallan las dos nuevas.

- [ ] **Paso 3: implementar.** `IconoRed.tsx` (`lucide-react` no trae marcas):

```tsx
const TRAZOS = {
  instagram: 'M8 3h8a5 5 0 0 1 5 5v8a5 5 0 0 1-5 5H8a5 5 0 0 1-5-5V8a5 5 0 0 1 5-5ZM12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8ZM17 7h.01',
  tiktok: 'M9 12a4 4 0 1 0 4 4V3c.5 2.8 2.4 4.7 5 5',
  youtube: 'M6 5h12a4 4 0 0 1 4 4v6a4 4 0 0 1-4 4H6a4 4 0 0 1-4-4V9a4 4 0 0 1 4-4ZM10 9l5 3-5 3Z',
  facebook: 'M18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3Z',
};

export type NombreRed = keyof typeof TRAZOS;

export function IconoRed({ red }: { red: NombreRed }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      width={22}
      height={22}
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={TRAZOS[red]} />
    </svg>
  );
}
```

`PaginaBarbero.tsx`:

```tsx
import { ChevronLeft, CirclePause } from 'lucide-react';
import { Link, useParams } from 'react-router';
import type { BarberoOfrecido, PortadaPublica } from '../../api/tipos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { COLORES } from '../equipo/colores';
import { Bloqueo } from '../reserva/Bloqueo';
import { Encabezado } from '../reserva/Encabezado';
import { usePublico } from '../reserva/usePublico';
import { IconoRed } from './IconoRed';

const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

/** La página pública `/b/{slug}/con/{barbero}`. */
export function PaginaBarbero() {
  const { slug = '', barbero = '' } = useParams();
  const [portada, recargar] = usePublico<PortadaPublica>(
    `/publico/barberias/${encodeURIComponent(slug)}`,
  );
  const datos = portada.estado === 'listo' ? portada.datos : null;
  const elegido = datos?.recibe_reservas
    ? datos.barberos.find((b) => b.identificador === barbero)
    : undefined;

  return (
    <>
      <Encabezado nombre={datos?.nombre ?? ''} />
      <main className="mx-auto max-w-md px-4">
        {portada.estado === 'cargando' ? (
          <Cargando />
        ) : portada.estado === 'error' && portada.codigo !== 'no_encontrada' ? (
          <AvisoError codigo={portada.codigo} reintentar={recargar} />
        ) : datos && elegido ? (
          <Perfil slug={slug} barberia={datos.nombre} barbero={elegido} />
        ) : (
          <>
            <Bloqueo
              Icono={CirclePause}
              titulo="Esta página no está disponible"
              texto="Puedes reservar con la barbería desde su página."
            />
            <Link className="boton-principal mt-4 w-full" to={`/b/${slug}`}>
              Ir a reservar
            </Link>
          </>
        )}
      </main>
      <footer className="p-5 text-center text-sm text-suave">Reservas con parce-flow</footer>
    </>
  );
}

function Perfil({
  slug,
  barberia,
  barbero,
}: {
  slug: string;
  barberia: string;
  barbero: BarberoOfrecido;
}) {
  const redes = REDES.filter(([clave]) => barbero[clave]);
  return (
    <div className="space-y-4">
      <Link to={`/b/${slug}`} className="inline-flex min-h-11 items-center font-bold text-acento">
        <ChevronLeft aria-hidden size={18} />
        {barberia}
      </Link>
      <section className="grid justify-items-center gap-2.5 rounded-3xl border-2 border-texto bg-superficie px-4 py-5 text-center">
        {barbero.foto ? (
          <img
            src={`/v1/fotos/${barbero.foto}`}
            alt={`Foto de ${barbero.nombre}`}
            className="size-32 rounded-3xl object-cover"
          />
        ) : (
          <span
            aria-hidden="true"
            className="grid size-32 place-items-center rounded-3xl font-titulo text-4xl font-extrabold text-[#16213a]"
            style={{ background: COLORES[barbero.color]?.[1] }}
          >
            {barbero.nombre.slice(0, 2).toUpperCase()}
          </span>
        )}
        <h1 className="text-4xl break-words">{barbero.nombre}</h1>
        {barbero.descripcion && <p>{barbero.descripcion}</p>}
        {barbero.especialidades.length > 0 && (
          <ul aria-label="Especialidades" className="flex flex-wrap justify-center gap-1.5">
            {barbero.especialidades.map((e) => (
              <li key={e} className="rounded-full bg-texto px-3 py-1 text-sm font-bold text-fondo">
                {e}
              </li>
            ))}
          </ul>
        )}
      </section>
      {redes.length > 0 && (
        <nav aria-label={`Redes de ${barbero.nombre}`} className="grid grid-cols-4 gap-2">
          {redes.map(([clave, nombre]) => (
            <a
              key={clave}
              className="boton min-h-16 flex-col gap-1 px-0.5 text-xs"
              href={barbero[clave]!}
              target="_blank"
              rel="noopener noreferrer"
            >
              <IconoRed red={clave} />
              {nombre}
            </a>
          ))}
        </nav>
      )}
      <div className="sticky bottom-0 -mx-4 border-t-2 border-texto bg-superficie px-4 py-3">
        <Link className="boton-principal w-full" to={`/b/${slug}?barbero=${barbero.identificador}`}>
          Reservar con {barbero.nombre}
        </Link>
      </div>
    </div>
  );
}
```

En `App.tsx`, junto a las rutas públicas:

```tsx
<Route path="/b/:slug/con/:barbero" element={<PaginaBarbero />} />
```

En `Reservar.tsx`:

```tsx
// imports: `useSearchParams` de react-router

// al empezar `Recorrido`
const [parametros, setParametros] = useSearchParams();
const fijo = portada.barberos.find((b) => b.identificador === parametros.get('barbero'));
const [eleccion, setEleccion] = useState(() => ({ ...SIN_ELEGIR, barbero: fijo?.id ?? null }));
const servicios = fijo
  ? portada.servicios.filter((s) => fijo.servicios.includes(s.id))
  : portada.servicios;
```

`PasoServicio` recibe `servicios={servicios}`; la condición del tercer paso pasa a `{servicio && barbero && (`; `otra` del tiquete usa `elegir({ ...SIN_ELEGIR, barbero: fijo?.id ?? null })`; y antes de `PasoServicio`:

```tsx
{fijo && (
  <p className="flex min-h-14 items-center gap-3 rounded-2xl border-2 border-texto bg-superficie px-3.5 py-2">
    <Retrato barbero={fijo} />
    <span className="min-w-0 flex-1">
      Reservas con <b>{fijo.nombre}</b>
    </span>
    <button
      type="button"
      className="min-h-11 font-bold text-acento"
      onClick={() => {
        setParametros({}, { replace: true });
        elegir({ barbero: null, hora: null });
      }}
    >
      Cambiar
    </button>
  </p>
)}
```

En `Opciones.tsx`, `PasoBarbero` recibe `slug: string` (lo pasa `Reservar` desde `useParams`) y cada tarjeta de barbero va en un `div` con:

```tsx
<a
  className="inline-flex min-h-11 items-center gap-1 text-sm font-bold text-acento"
  href={`/b/${slug}/con/${b.identificador}`}
  target="_blank"
  rel="noopener"
>
  Ver perfil de {b.nombre}
  <ChevronRight aria-hidden size={16} />
</a>
```

Se abre en otra pestaña para no perder lo que ya se eligió. `tocar(/Santiago/)` de las pruebas sigue apuntando al `radio`.

- [ ] **Paso 4:** `npm test`, `npm run lint`, `npm run build`. Revisar las tres pantallas a 320 y 1100 px, en claro y oscuro, contra el prototipo.
- [ ] **Paso 5:** commit `feat: página pública del barbero y reservar con él`.

## Tarea 6: la vista previa al compartir

**Archivos:** crear `web/worker/vistaPrevia.ts` y `web/worker/vistaPrevia.test.ts`; modificar `web/worker/index.ts`.

**Produce:** `vistaPrevia(peticion: Request, respuesta: Response, env): Promise<Response>`.

- [ ] **Paso 1: escribir la prueba:**

```ts
// @vitest-environment node
import { afterEach, describe, expect, test, vi } from 'vitest';
import worker from './index';

const env = {
  API_URL: 'https://api.ejemplo.run.app',
  PROXY_SECRETO: 'secreto',
  FIREBASE_AUTH_DOMAIN: 'proyecto.firebaseapp.com',
  ASSETS: {
    fetch: async () =>
      new Response('<html><head><title>parce-flow</title></head></html>', {
        headers: { 'content-type': 'text/html; charset=utf-8', etag: '"1"' },
      }),
  },
};

const PORTADA = {
  nombre: 'El "Corte" <b>',
  recibe_reservas: true,
  barberos: [{ nombre: 'Juan', identificador: 'juan', foto: 'abc.jpg' }],
};

afterEach(() => vi.unstubAllGlobals());

function api(cuerpo: unknown = PORTADA, status = 200) {
  const llamada = vi.fn<typeof fetch>(async () => new Response(JSON.stringify(cuerpo), { status }));
  vi.stubGlobal('fetch', llamada);
  return llamada;
}

const pedir = (ruta: string, agente = 'WhatsApp/2.23') =>
  worker.fetch(
    new Request(`https://parceflow.com${ruta}`, { headers: { 'user-agent': agente } }),
    env,
  );

describe('vista previa', () => {
  test('la del barbero lleva su nombre y su foto, escapados', async () => {
    api();
    const html = await (await pedir('/b/el-corte/con/juan')).text();
    expect(html).toContain('property="og:title" content="Juan · El &quot;Corte&quot; &lt;b&gt;"');
    expect(html).toContain('content="https://parceflow.com/v1/fotos/abc.jpg"');
    expect(html).not.toContain('<b>');
  });

  test('la de reservas lleva el nombre de la barbería', async () => {
    api();
    const html = await (await pedir('/b/el-corte')).text();
    expect(html).toContain('content="Reserva tu cita en línea."');
  });

  test('a una persona no se le hace esperar', async () => {
    const llamada = api();
    await pedir('/b/el-corte', 'Mozilla/5.0 (Linux; Android 14) Chrome/140');
    expect(llamada).not.toHaveBeenCalled();
  });

  test.each(['/b/el-corte/panel', '/entrar', '/'])('no toca %s', async (ruta) => {
    const llamada = api();
    await pedir(ruta);
    expect(llamada).not.toHaveBeenCalled();
  });

  test('si la API falla o el barbero no está, la página va sin ella', async () => {
    api({}, 500);
    expect(await (await pedir('/b/el-corte')).text()).not.toContain('og:');
    api();
    expect(await (await pedir('/b/el-corte/con/nadie')).text()).not.toContain('og:');
  });
});
```

- [ ] **Paso 2:** `npm test -- vistaPrevia`. Esperado: fallan las dos primeras.

- [ ] **Paso 3: implementar** `vistaPrevia.ts`:

```ts
/** Las etiquetas que leen WhatsApp y compañía al pegar un enlace (spec 12a, §2). */
interface Env {
  API_URL: string;
  PROXY_SECRETO: string;
}

interface Portada {
  nombre: string;
  recibe_reservas: boolean;
  barberos: { nombre: string; identificador: string; foto: string | null }[];
}

const ROBOTS = /WhatsApp|facebookexternalhit|Twitterbot|TelegramBot|Slackbot|Discordbot|LinkedInBot/i;
const RUTA = /^\/b\/([a-z0-9-]+)(?:\/con\/([a-z0-9-]+))?\/?$/;

const escapar = (texto: string) =>
  texto.replace(/[&<>"']/g, (c) =>
    ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!,
  );

export async function vistaPrevia(peticion: Request, respuesta: Response, env: Env) {
  const url = new URL(peticion.url);
  const [, slug, identificador] = RUTA.exec(url.pathname) ?? [];
  const esPagina = respuesta.ok && respuesta.headers.get('content-type')?.includes('text/html');
  if (!slug || !esPagina || !ROBOTS.test(peticion.headers.get('user-agent') ?? '')) {
    return respuesta;
  }
  const portada = await leer(slug, peticion, env);
  if (!portada?.recibe_reservas) return respuesta;
  const barbero = portada.barberos.find((b) => b.identificador === identificador);
  if (identificador && !barbero) return respuesta;

  const etiquetas: [string, string][] = [
    ['og:title', barbero ? `${barbero.nombre} · ${portada.nombre}` : portada.nombre],
    ['og:description', barbero ? 'Mira su perfil y reserva.' : 'Reserva tu cita en línea.'],
    ['og:url', `${url.origin}${url.pathname}`],
    ['og:type', 'website'],
  ];
  if (barbero?.foto) etiquetas.push(['og:image', `${url.origin}/v1/fotos/${barbero.foto}`]);
  const meta = etiquetas
    .map(([p, v]) => `<meta property="${p}" content="${escapar(v)}">`)
    .join('');

  const cabeceras = new Headers(respuesta.headers);
  cabeceras.delete('etag');
  cabeceras.delete('content-length');
  const html = (await respuesta.text()).replace('</head>', () => `${meta}</head>`);
  return new Response(html, { status: respuesta.status, headers: cabeceras });
}

async function leer(slug: string, peticion: Request, env: Env): Promise<Portada | null> {
  try {
    const r = await fetch(new URL(`/v1/publico/barberias/${slug}`, env.API_URL), {
      headers: {
        'x-proxy-secreto': env.PROXY_SECRETO,
        'x-cliente-ip': peticion.headers.get('cf-connecting-ip') ?? '',
      },
      // Alcanza para que Cloud Run despierte; el robot puede esperar.
      signal: AbortSignal.timeout(5000),
    });
    return r.ok ? ((await r.json()) as Portada) : null;
  } catch {
    return null;
  }
}
```

En `index.ts`:

```ts
import { vistaPrevia } from './vistaPrevia';

// en `fetch`
const respuesta = url.pathname.startsWith('/v1/')
  ? await reenviar(peticion, url, env)
  : await vistaPrevia(peticion, await env.ASSETS.fetch(peticion), env);
```

- [ ] **Paso 4:** `npm test`, `npm run lint`, `npm run build` y `npx wrangler@4 deploy --dry-run --env produccion`.
- [ ] **Paso 5:** commit `feat: vista previa al compartir la página de reservas y la del barbero`.

## Tarea 7: extremo a extremo y cierre

**Archivos:** modificar `web/e2e/reservar.spec.ts`, `docs/superpowers/pendientes.md`.

- [ ] **Paso 1:** agregar a `reservar.spec.ts` (los barberos de `sembrar.sql` quedan como `santiago` y `mateo` por el disparador):

```ts
test('desde la página de un barbero se reserva con él', async ({ page }) => {
  await page.goto('/b/e2e/con/santiago');
  await expect(page.getByRole('heading', { name: 'Santiago' })).toBeVisible();
  await page.getByRole('link', { name: 'Reservar con Santiago' }).click();
  await expect(page.getByText(/Reservas con/)).toBeVisible();
  await page.locator('label:has(input[name=servicio])').first().click();
  await expect(page.getByRole('radio', { name: /Santiago/ })).toBeChecked();
  await expect(page.getByRole('heading', { name: 'Día y hora' })).toBeVisible();
});
```

- [ ] **Paso 2:** con la API local arriba, `npm run e2e`. Esperado: pasa.
- [ ] **Paso 3:** en `pendientes.md`, la fila del 12a queda «Portafolio (tanda 2 del spec 12a)».
- [ ] **Paso 4:** commit `test: reservar desde la página del barbero`, subir la rama y entregar título y descripción del pull request hacia `develop`.

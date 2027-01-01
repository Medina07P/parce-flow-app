# Foto de perfil y «Mi corte»: Plan de implementación

> **Para quien ejecute:** sub-skill requerida: superpowers:executing-plans (en la sesión) o
> superpowers:subagent-driven-development. Los pasos usan casillas `- [ ]`.

**Objetivo:** el cliente sube su foto y «Mi corte», y el barbero de su cita y el dueño lo ven en
el detalle de la cita.

**Arquitectura:** tabla `cuenta_foto` con RLS por uid; los archivos en un almacén privado
(prefijo `privadas/`, fuera del alcance de `/v1/fotos`); la barbería lee solo por funciones
`SECURITY DEFINER` que comprueban cita, permiso, interruptor, estado y día. La web pide cada
imagen con la sesión y la muestra desde un `blob:`.

**Tecnologías:** Rust (axum, sqlx, utoipa), PostgreSQL con RLS, R2, React, Vitest, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-31-19-foto-y-mi-corte-design.md`.

## Reglas para todas las tareas

- Hasta 3 fotos de «Mi corte» y una nota de máximo 200 caracteres. Junto a la nota:
  «No escribas datos de salud».
- «Mostrar a mi barbería» encendido por defecto. Solo el cliente pone fotos.
- La barbería ve desde que se reserva hasta que termina el día de la cita; cancelada, nada.
- Sin señal no se muestra y no se guarda en la copia del aparato.
- Interfaz en español, de tú; iconos SVG (`lucide-react`), sin emojis; controles de 44 px.
- Usar las skills `frontend-design` e `impeccable` en las tareas 6 y 7.
- Commits locales; **sin push ni PR**. Cada commit termina con
  `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- No incluir `.gitignore` ni `backend/.sqlx/`. Sin Prettier.
- Compilar Rust con `CARGO_TARGET_DIR=target/otra`. Base local en el puerto 5433.

---

### Task 1: Tablas y lo que la barbería puede leer

**Files:**
- Create: `backend/migrations/0019_corte.sql`
- Test: `backend/crates/infrastructure/tests/esquema_cuentas.rs`

**Produces:** columnas `cuenta_cliente.corte_nota` y `mostrar`; tabla `cuenta_foto`; para
`parce_app`, `corte_de_cita(uuid)` → `(nota text)` y `fotos_de_cita(uuid)` →
`(id uuid, tipo text, archivo text)`.

- [ ] **Step 1: prueba que falla.** Sumar `"cuenta_foto"` a la lista de
  `la_barberia_no_ve_las_cuentas` y agregar:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn las_fotos_son_de_cada_cuenta(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, cita) = atencion(&admin, &a, "confirmada", 1).await;
    let cuenta = sembrar(&admin, "u1", a.barberia, cita).await;
    let mut publico = como(&opciones, "parce_publico").await;
    let poner = "INSERT INTO cuenta_foto (cuenta_id, tipo, archivo) VALUES ($1, 'perfil', 'a.jpg')";

    let mut tx = con(&mut publico, &uid("u2")).await;
    let ajena = sqlx::query(poner).bind(cuenta).execute(&mut *tx).await;
    assert!(ajena.is_err(), "con la cuenta de otra");
    drop(tx);

    let mut tx = con(&mut publico, &uid("u1")).await;
    sqlx::query(poner).bind(cuenta).execute(&mut *tx).await.unwrap();
    let doble = sqlx::query(poner).bind(cuenta).execute(&mut *tx).await;
    assert!(doble.is_err(), "una sola foto de perfil");
    drop(tx);

    let mut tx = con(&mut publico, &uid("u2")).await;
    assert_eq!(cuantas(&mut tx, "cuenta_foto").await, 0);
}
```

- [ ] **Step 2:** `touch crates/infrastructure/tests/esquema_cuentas.rs` y
  `cargo test -p infrastructure --test esquema_cuentas`. Esperado: falla, no existe la relación
  «cuenta_foto».
- [ ] **Step 3: migración.**

```sql
-- Foto de perfil y «Mi corte» (spec 19).
ALTER TABLE cuenta_cliente
  ADD COLUMN corte_nota text NOT NULL DEFAULT '' CHECK (char_length(corte_nota) <= 200),
  ADD COLUMN mostrar boolean NOT NULL DEFAULT true;
GRANT UPDATE (corte_nota, mostrar) ON cuenta_cliente TO parce_publico;

CREATE TABLE cuenta_foto (
  id        uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  cuenta_id uuid NOT NULL REFERENCES cuenta_cliente (id) ON DELETE CASCADE,
  tipo      text NOT NULL CHECK (tipo IN ('perfil', 'corte')),
  archivo   text NOT NULL,
  creada_en timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX cuenta_foto_cuenta ON cuenta_foto (cuenta_id);
CREATE UNIQUE INDEX cuenta_foto_perfil ON cuenta_foto (cuenta_id) WHERE tipo = 'perfil';
ALTER TABLE cuenta_foto ENABLE ROW LEVEL SECURITY;
GRANT SELECT, DELETE, INSERT (cuenta_id, tipo, archivo) ON cuenta_foto TO parce_publico;
CREATE POLICY propia ON cuenta_foto TO parce_publico
  USING (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()))
  WITH CHECK (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()));

-- La barbería no tiene permisos sobre las tablas de cuentas: lee solo por estas funciones.
CREATE FUNCTION cuenta_de_cita(p_cita uuid) RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cc.cuenta_id FROM cuenta_cita cc
  JOIN cuenta_cliente cu ON cu.id = cc.cuenta_id AND cu.mostrar
  JOIN cita c ON c.id = cc.cita_id
  JOIN barberia n ON n.id = c.barberia_id
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() AND ctx_atiende(c.barbero_id)
    AND c.estado <> 'cancelada'
    AND (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
      >= (now() AT TIME ZONE n.zona_horaria)::date
$$;

CREATE FUNCTION corte_de_cita(p_cita uuid) RETURNS TABLE (nota text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT corte_nota FROM cuenta_cliente WHERE id = cuenta_de_cita(p_cita)
$$;

CREATE FUNCTION fotos_de_cita(p_cita uuid) RETURNS TABLE (id uuid, tipo text, archivo text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT f.id, f.tipo, f.archivo FROM cuenta_foto f
  WHERE f.cuenta_id = cuenta_de_cita(p_cita) ORDER BY f.creada_en, f.id
$$;

REVOKE ALL ON FUNCTION cuenta_de_cita(uuid), corte_de_cita(uuid), fotos_de_cita(uuid)
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION corte_de_cita(uuid), fotos_de_cita(uuid) TO parce_app;
```

- [ ] **Step 4:** `touch` la prueba, correrla (esperado: 5 pasan), `sqlx migrate run`.
- [ ] **Step 5:** commit `feat: tablas de la foto y «Mi corte»`.

---

### Task 2: Almacén privado

**Files:**
- Modify: `backend/crates/infrastructure/src/disco.rs`, `r2.rs`, `backend/crates/api/src/main.rs`
- Test: `backend/crates/infrastructure/tests/` (agregar `privadas.rs`)

**Produces:** `AlmacenEnDisco::privado(carpeta: PathBuf)` y `R2::privado(self) -> R2`, ambos
`AlmacenDeImagenes`; los nombres que devuelven siguen siendo `uuid.ext`.

- [ ] **Step 1: prueba que falla**, `tests/privadas.rs`:

```rust
use application::AlmacenDeImagenes;
use domain::TipoImagen;
use infrastructure::AlmacenEnDisco;

#[tokio::test]
async fn lo_privado_no_lo_lee_el_almacen_publico() {
    let carpeta = std::env::temp_dir().join(format!("parce-privadas-{}", std::process::id()));
    let publico = AlmacenEnDisco::new(carpeta.clone());
    let privado = AlmacenEnDisco::privado(carpeta);
    let nombre = privado
        .guardar(TipoImagen::Jpeg, &[0xFF, 0xD8, 0xFF])
        .await
        .unwrap();
    assert!(privado.leer(&nombre).await.unwrap().is_some());
    assert!(publico.leer(&nombre).await.unwrap().is_none());
    let con_ruta = format!("privadas/{nombre}");
    assert!(publico.leer(&con_ruta).await.unwrap().is_none());
    privado.borrar(&nombre).await.unwrap();
    assert!(privado.leer(&nombre).await.unwrap().is_none());
}
```

  Ajustar la ruta del `use` a donde `infrastructure` exporte `AlmacenEnDisco` (ver `lib.rs`).

- [ ] **Step 2:** `cargo test -p infrastructure --test privadas`. Esperado: no existe `privado`.
- [ ] **Step 3:** en `disco.rs`:

```rust
    /// Las fotos de los clientes: en una subcarpeta que el almacén público no alcanza.
    pub fn privado(carpeta: PathBuf) -> Self {
        Self(carpeta.join("privadas"))
    }
```

En `r2.rs`, campo `prefijo: &'static str` (vacío en `en`), y:

```rust
    /// El mismo bucket, bajo `privadas/`: la ruta pública solo conoce nombres sin carpeta.
    pub fn privado(mut self) -> Self {
        self.prefijo = "privadas/";
        self
    }
```

En las tres operaciones de `AlmacenDeImagenes` de `R2`, la clave pasa a ser
`format!("{}{nombre}", self.prefijo)` (la comprobación `tipo_de(nombre)` sigue sobre el nombre
sin prefijo). `poner` y `RegistroDeBorrados` no cambian.

En `main.rs`, el bloque que arma `fotos` devuelve además `privadas`:
`Arc::new(R2::new(...)?.privado())` con las mismas variables, o
`Arc::new(AlmacenEnDisco::privado(carpeta.into()))`.

- [ ] **Step 4:** prueba en verde, commit `feat: almacén privado para las fotos de clientes`.

---

### Task 3: Casos de uso del cliente

**Files:**
- Create: `backend/crates/domain/src/corte.rs`
- Modify: `domain/src/lib.rs`, `application/src/cuentas.rs`, `application/src/lib.rs`,
  `application/src/identidad.rs` (error `FotosLlenas`), `api/src/errores.rs`,
  `infrastructure/src/postgres/cuentas.rs`
- Test: `application/tests/cuentas.rs`, `infrastructure/tests/cuentas.rs`

**Consumes:** `AlmacenDeImagenes` privado (Task 2).
**Produces:**
- `domain::{MAX_FOTOS_CORTE, leer_nota_corte}`
- `TipoFoto { Perfil, Corte }`, `FotoCliente { id: Uuid, tipo: TipoFoto, archivo: String }`,
  `Corte { nota: String, mostrar: bool, fotos: Vec<FotoCliente> }`
- `Cuentas::new(verificador, repositorio, enlaces, fotos: Arc<dyn AlmacenDeImagenes>)`
- `Cuentas::{corte(token), cambiar_corte(token, nota, mostrar), subir_foto(token, tipo, bytes),
  quitar_foto(token, id), foto(token, id) -> (TipoImagen, Vec<u8>)}`; los tres primeros
  devuelven `Corte`.

- [ ] **Step 1: regla de dominio con su prueba**, `domain/src/corte.rs`:

```rust
//! «Mi corte» (spec 19).

pub const MAX_FOTOS_CORTE: usize = 3;
const MAX_NOTA_CORTE: usize = 200;

/// Recortada; admite saltos de línea y nada más de control.
pub fn leer_nota_corte(texto: &str) -> Option<String> {
    let limpio = texto.trim().replace("\r\n", "\n");
    let sirve = limpio.chars().count() <= MAX_NOTA_CORTE
        && !limpio.chars().any(|c| c.is_control() && c != '\n');
    sirve.then_some(limpio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_nota_se_recorta_y_tiene_tope() {
        assert_eq!(leer_nota_corte("  Bajo\r\na los lados "), Some("Bajo\na los lados".into()));
        assert!(leer_nota_corte(&"ñ".repeat(200)).is_some());
        assert_eq!(leer_nota_corte(&"a".repeat(201)), None);
        assert_eq!(leer_nota_corte("a\u{7}"), None);
    }
}
```

- [ ] **Step 2: pruebas de casos que fallan.** En `application/tests/cuentas.rs`, un
  `Almacen` en memoria y los campos nuevos del repositorio falso:

```rust
#[derive(Default)]
struct Almacen(Mutex<BTreeMap<String, Vec<u8>>>);

#[async_trait]
impl AlmacenDeImagenes for Almacen {
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio> {
        let nombre = format!("{}.{}", Uuid::new_v4(), tipo.extension());
        self.0.lock().unwrap().insert(nombre.clone(), bytes.to_vec());
        Ok(nombre)
    }
    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        Ok(self.0.lock().unwrap().get(nombre).map(|b| (TipoImagen::Jpeg, b.clone())))
    }
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        self.0.lock().unwrap().remove(nombre);
        Ok(())
    }
}
```

En `RepoCuentas`: `corte: Mutex<BTreeMap<String, (String, bool)>>` y
`fotos: Mutex<Vec<(String, FotoCliente)>>` (`FotoCliente: Clone`), con:

```rust
    async fn corte(&self, uid: &str) -> Result<Corte, ErrorRepositorio> {
        let (nota, mostrar) = self
            .corte
            .lock()
            .unwrap()
            .get(uid)
            .cloned()
            .unwrap_or((String::new(), true));
        let fotos = self
            .fotos
            .lock()
            .unwrap()
            .iter()
            .filter(|(de, _)| de == uid)
            .map(|(_, foto)| foto.clone())
            .collect();
        Ok(Corte { nota, mostrar, fotos })
    }
    async fn cambiar_corte(&self, uid: &str, nota: &str, mostrar: bool) -> Result<(), ErrorRepositorio> {
        self.corte.lock().unwrap().insert(uid.into(), (nota.into(), mostrar));
        Ok(())
    }
    async fn agregar_foto(
        &self,
        uid: &str,
        _: Uuid,
        tipo: TipoFoto,
        archivo: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut fotos = self.fotos.lock().unwrap();
        let de_corte = fotos.iter().filter(|(de, f)| de == uid && f.tipo == TipoFoto::Corte).count();
        if tipo == TipoFoto::Corte && de_corte >= 3 {
            return Ok(false);
        }
        fotos.push((uid.into(), FotoCliente { id: Uuid::new_v4(), tipo, archivo: archivo.into() }));
        Ok(true)
    }
    async fn quitar_foto(&self, uid: &str, id: Uuid) -> Result<(), ErrorRepositorio> {
        self.fotos.lock().unwrap().retain(|(de, f)| de != uid || f.id != id);
        Ok(())
    }
```

`borrar` quita además las fotos del uid. `casos()` devuelve también el `Arc<Almacen>` (ajustar
las desestructuraciones existentes a `(casos, repo, citas, _)`). Pruebas:

```rust
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0];

#[tokio::test]
async fn hasta_tres_fotos_de_corte_y_una_de_perfil() {
    let (casos, _, _, almacen) = casos();
    con_cuenta(&casos, "u1").await;
    for _ in 0..3 {
        casos.subir_foto("u1", TipoFoto::Corte, JPEG).await.unwrap();
    }
    assert!(matches!(
        casos.subir_foto("u1", TipoFoto::Corte, JPEG).await,
        Err(ErrorAcceso::FotosLlenas)
    ));
    casos.subir_foto("u1", TipoFoto::Perfil, JPEG).await.unwrap();
    let corte = casos.subir_foto("u1", TipoFoto::Perfil, JPEG).await.unwrap();
    assert_eq!(corte.fotos.len(), 4);
    assert_eq!(almacen.0.lock().unwrap().len(), 4, "no quedan archivos sueltos");
    assert!(matches!(
        casos.subir_foto("u1", TipoFoto::Corte, b"<svg/>").await,
        Err(ErrorAcceso::ImagenNoValida)
    ));
}

#[tokio::test]
async fn cada_quien_ve_lo_suyo_y_al_eliminar_se_borran_los_archivos() {
    let (casos, _, _, almacen) = casos();
    con_cuenta(&casos, "u1").await;
    con_cuenta(&casos, "u2").await;
    let corte = casos.subir_foto("u1", TipoFoto::Corte, JPEG).await.unwrap();
    let id = corte.fotos[0].id;
    assert!(casos.foto("u1", id).await.is_ok());
    assert!(matches!(casos.foto("u2", id).await, Err(ErrorAcceso::NoEncontrada)));
    casos.eliminar("u1").await.unwrap();
    assert!(almacen.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn la_nota_y_el_interruptor() {
    let (casos, _, _, _) = casos();
    con_cuenta(&casos, "u1").await;
    assert!(casos.corte("u1").await.unwrap().mostrar);
    let corte = casos.cambiar_corte("u1", " Bajo ", false).await.unwrap();
    assert_eq!((corte.nota.as_str(), corte.mostrar), ("Bajo", false));
    assert!(matches!(
        casos.cambiar_corte("u1", &"a".repeat(201), true).await,
        Err(ErrorAcceso::DatoNoValido("nota"))
    ));
}
```

- [ ] **Step 3:** `cargo test -p application --test cuentas`. Esperado: no compila.
- [ ] **Step 4: implementar** en `application/src/cuentas.rs`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoFoto {
    Perfil,
    Corte,
}

#[derive(Debug, Clone)]
pub struct FotoCliente {
    pub id: Uuid,
    pub tipo: TipoFoto,
    pub archivo: String,
}

#[derive(Debug, Clone)]
pub struct Corte {
    pub nota: String,
    pub mostrar: bool,
    pub fotos: Vec<FotoCliente>,
}
```

En `RepositorioCuentas`:

```rust
    async fn corte(&self, uid: &str) -> Result<Corte, ErrorRepositorio>;
    async fn cambiar_corte(&self, uid: &str, nota: &str, mostrar: bool)
    -> Result<(), ErrorRepositorio>;
    /// `false`: ya hay tres de corte.
    async fn agregar_foto(
        &self,
        uid: &str,
        cuenta: Uuid,
        tipo: TipoFoto,
        archivo: &str,
    ) -> Result<bool, ErrorRepositorio>;
    async fn quitar_foto(&self, uid: &str, id: Uuid) -> Result<(), ErrorRepositorio>;
```

En `Cuentas` (campo `fotos: Arc<dyn AlmacenDeImagenes>`, cuarto argumento de `new`):

```rust
    pub async fn corte(&self, token: &str) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        Ok(self.repositorio.corte(&uid).await?)
    }

    pub async fn cambiar_corte(
        &self,
        token: &str,
        nota: &str,
        mostrar: bool,
    ) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let nota = leer_nota_corte(nota).ok_or(ErrorAcceso::DatoNoValido("nota"))?;
        self.repositorio.cambiar_corte(&uid, &nota, mostrar).await?;
        Ok(self.repositorio.corte(&uid).await?)
    }

    pub async fn subir_foto(
        &self,
        token: &str,
        tipo: TipoFoto,
        bytes: &[u8],
    ) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        let cuenta = self.propia(&uid).await?;
        let formato = TipoImagen::detectar(bytes)
            .filter(|_| bytes.len() <= MAX_FOTO)
            .ok_or(ErrorAcceso::ImagenNoValida)?;
        let antes = self.repositorio.corte(&uid).await?;
        let propias = |t: TipoFoto| antes.fotos.iter().filter(move |f| f.tipo == t);
        if tipo == TipoFoto::Corte && propias(tipo).count() >= MAX_FOTOS_CORTE {
            return Err(ErrorAcceso::FotosLlenas);
        }
        // La de perfil se reemplaza: primero se va la anterior, archivo incluido.
        if tipo == TipoFoto::Perfil {
            for foto in propias(tipo) {
                self.fotos.borrar(&foto.archivo).await?;
                self.repositorio.quitar_foto(&uid, foto.id).await?;
            }
        }
        let archivo = self.fotos.guardar(formato, bytes).await?;
        match self
            .repositorio
            .agregar_foto(&uid, cuenta.id, tipo, &archivo)
            .await
        {
            Ok(true) => Ok(self.repositorio.corte(&uid).await?),
            otro => {
                // Si tampoco se puede borrar, queda un archivo que nadie puede pedir.
                let _ = self.fotos.borrar(&archivo).await;
                otro?;
                Err(ErrorAcceso::FotosLlenas)
            }
        }
    }

    pub async fn quitar_foto(&self, token: &str, id: Uuid) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        let archivo = self.archivo(&uid, id).await?;
        self.fotos.borrar(&archivo).await?;
        self.repositorio.quitar_foto(&uid, id).await?;
        Ok(self.repositorio.corte(&uid).await?)
    }

    pub async fn foto(&self, token: &str, id: Uuid) -> Result<(TipoImagen, Vec<u8>), ErrorAcceso> {
        let uid = self.uid(token).await?;
        let archivo = self.archivo(&uid, id).await?;
        self.fotos.leer(&archivo).await?.ok_or(ErrorAcceso::NoEncontrada)
    }

    async fn archivo(&self, uid: &str, id: Uuid) -> Result<String, ErrorAcceso> {
        let corte = self.repositorio.corte(uid).await?;
        let foto = corte.fotos.into_iter().find(|f| f.id == id);
        foto.map(|f| f.archivo).ok_or(ErrorAcceso::NoEncontrada)
    }
```

`eliminar` borra antes los archivos; si uno falla, la cuenta queda y se puede reintentar:

```rust
    pub async fn eliminar(&self, token: &str) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        for foto in self.repositorio.corte(&uid).await?.fotos {
            self.fotos.borrar(&foto.archivo).await?;
        }
        Ok(self.repositorio.borrar(&uid).await?)
    }
```

Error: `FotosLlenas` en `ErrorAcceso` y en `errores.rs`
`FotosLlenas => (StatusCode::CONFLICT, "fotos_llenas")`.

- [ ] **Step 5:** pruebas de `application` en verde (esperado: 13).
- [ ] **Step 6: repositorio.** Prueba en `infrastructure/tests/cuentas.rs`:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn el_corte_se_guarda_con_tope_de_tres(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let repo = publico(&opciones).await;
    let cuenta = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    assert!(repo.corte("u1").await.unwrap().mostrar);
    repo.cambiar_corte("u1", "Bajo", false).await.unwrap();
    for n in 0..4 {
        let puesta = repo
            .agregar_foto("u1", cuenta.id, TipoFoto::Corte, &format!("{n}.jpg"))
            .await
            .unwrap();
        assert_eq!(puesta, n < 3);
    }
    let corte = repo.corte("u1").await.unwrap();
    assert_eq!((corte.nota.as_str(), corte.mostrar, corte.fotos.len()), ("Bajo", false, 3));
    repo.quitar_foto("u2", corte.fotos[0].id).await.unwrap();
    assert_eq!(repo.corte("u1").await.unwrap().fotos.len(), 3);
    repo.quitar_foto("u1", corte.fotos[0].id).await.unwrap();
    assert_eq!(repo.corte("u1").await.unwrap().fotos.len(), 2);
}
```

Implementación en `postgres/cuentas.rs`:

```rust
    async fn corte(&self, uid: &str) -> Result<Corte, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let cuenta = sqlx::query!("SELECT corte_nota, mostrar FROM cuenta_cliente")
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?;
        let fotos = sqlx::query!("SELECT id, tipo, archivo FROM cuenta_foto ORDER BY creada_en, id")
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

    async fn cambiar_corte(&self, uid: &str, nota: &str, mostrar: bool) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!("UPDATE cuenta_cliente SET corte_nota = $1, mostrar = $2", nota, mostrar)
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
        sqlx::query!("SELECT id FROM cuenta_cliente WHERE id = $1 FOR UPDATE", cuenta)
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
```

y fuera del `impl`:

```rust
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
```

- [ ] **Step 7:** `cargo test -p domain -p application -p infrastructure`, `cargo fmt`, commit
  `feat: foto de perfil y «Mi corte» en la cuenta`. (`api` se arregla en la tarea 5: hasta
  entonces no compila por el cuarto argumento, así que pasarle ya el almacén privado en
  `main.rs` y en `api/tests/cuentas.rs`.)

---

### Task 4: Lo que ve la barbería

**Files:**
- Create: `backend/crates/application/src/corte.rs`,
  `backend/crates/infrastructure/src/postgres/corte.rs`
- Modify: `application/src/lib.rs`, `infrastructure/src/postgres.rs`
- Test: `backend/crates/infrastructure/tests/corte.rs`

**Consumes:** `Corte`, `FotoCliente`, `tipo_foto` (Task 3); funciones SQL (Task 1).
**Produces:** `RepositorioCorte::corte_de_cita(&Miembro, cita) -> Option<Corte>` en
`RepositorioPostgres`; `CorteDeCita::new(identidades, repositorio, fotos)` con
`ver(token, barberia, cita) -> Corte` y `foto(token, barberia, cita, foto)`.

- [ ] **Step 1: prueba que falla**, `tests/corte.rs`. Copiar de `tests/cuentas.rs` los
  ayudantes `valor`, `Local`, `local`, `atencion` y `publico`, y:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn la_ve_quien_atiende_mientras_toca(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, cita) = atencion(&admin, &a, "confirmada", 1).await;
    let cliente = publico(&opciones).await;
    let cuenta = cliente.guardar("u1", "Leo", None, "1").await.unwrap();
    cliente.vincular("u1", cuenta.id, a.barberia, cita).await.unwrap();
    cliente.cambiar_corte("u1", "Bajo", true).await.unwrap();
    cliente
        .agregar_foto("u1", cuenta.id, TipoFoto::Perfil, "x.jpg")
        .await
        .unwrap();
    let cuando = |intervalo: &str| {
        format!(
            "UPDATE cita SET periodo = tstzrange(now() + interval '{intervalo}',
                 now() + interval '{intervalo}' + interval '30 min') WHERE id = '{cita}'"
        )
    };
    let poner = |sql: String| {
        let admin = admin.clone();
        async move {
            sqlx::query(AssertSqlSafe(sql)).execute(&admin).await.unwrap();
        }
    };
    poner(cuando("1 day")).await;

    let api = RepositorioPostgres::new(
        PgPool::connect_with(opciones.clone().username("parce_app").password("parce_app_local"))
            .await
            .unwrap(),
    );
    let dueno = Miembro {
        usuario_id: a.usuario,
        barberia_id: a.barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2026-12-31").unwrap(),
        minuto: 0,
    };
    let barbero = Miembro { rol: Rol::Barbero, ..dueno };
    let otro_barbero = Miembro { usuario_id: b.usuario, ..barbero };
    let otra_barberia = Miembro {
        barberia_id: b.barberia,
        usuario_id: b.usuario,
        ..dueno
    };
    for m in [&dueno, &barbero] {
        let corte = api.corte_de_cita(m, cita).await.unwrap().unwrap();
        assert_eq!((corte.nota.as_str(), corte.fotos.len()), ("Bajo", 1));
    }
    for m in [&otro_barbero, &otra_barberia] {
        assert!(api.corte_de_cita(m, cita).await.unwrap().is_none());
    }

    cliente.cambiar_corte("u1", "Bajo", false).await.unwrap();
    assert!(api.corte_de_cita(&dueno, cita).await.unwrap().is_none(), "apagado");
    cliente.cambiar_corte("u1", "Bajo", true).await.unwrap();

    poner(format!("UPDATE cita SET estado = 'cancelada' WHERE id = '{cita}'")).await;
    assert!(api.corte_de_cita(&dueno, cita).await.unwrap().is_none(), "cancelada");
    poner(format!("UPDATE cita SET estado = 'completada' WHERE id = '{cita}'")).await;
    poner(cuando("-2 days")).await;
    assert!(api.corte_de_cita(&dueno, cita).await.unwrap().is_none(), "ya pasó el día");
}
```

  Si una restricción de `cita` exige más columnas al cancelar, completarlas en esa sentencia.

- [ ] **Step 2:** `cargo test -p infrastructure --test corte`. Esperado: no compila.
- [ ] **Step 3:** `application/src/corte.rs`:

```rust
//! Lo que la barbería ve del cliente de una cita (spec 19). Quién y cuándo lo decide la base.

use std::sync::Arc;

use async_trait::async_trait;
use domain::TipoImagen;
use uuid::Uuid;

use crate::{AlmacenDeImagenes, Corte, ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

#[async_trait]
pub trait RepositorioCorte: Send + Sync {
    /// `None`: no hay nada que este miembro pueda ver.
    async fn corte_de_cita(&self, m: &Miembro, cita: Uuid)
    -> Result<Option<Corte>, ErrorRepositorio>;
}

pub struct CorteDeCita {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioCorte>,
    fotos: Arc<dyn AlmacenDeImagenes>,
}

impl CorteDeCita {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioCorte>,
        fotos: Arc<dyn AlmacenDeImagenes>,
    ) -> Self {
        Self { identidades, repositorio, fotos }
    }

    pub async fn ver(&self, token: &str, barberia: Uuid, cita: Uuid) -> Result<Corte, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let corte = self.repositorio.corte_de_cita(&m, cita).await?;
        corte.ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn foto(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        foto: Uuid,
    ) -> Result<(TipoImagen, Vec<u8>), ErrorAcceso> {
        let corte = self.ver(token, barberia, cita).await?;
        let archivo = corte.fotos.into_iter().find(|f| f.id == foto);
        let archivo = archivo.ok_or(ErrorAcceso::NoEncontrada)?.archivo;
        self.fotos.leer(&archivo).await?.ok_or(ErrorAcceso::NoEncontrada)
    }
}
```

`postgres/corte.rs`:

```rust
use application::{Corte, ErrorRepositorio, FotoCliente, Miembro, RepositorioCorte};
use async_trait::async_trait;
use uuid::Uuid;

use super::catalogo::abrir;
use super::cuentas::tipo_foto;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioCorte for RepositorioPostgres {
    async fn corte_de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<Corte>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let Some(fila) = sqlx::query!(r#"SELECT nota AS "nota!" FROM corte_de_cita($1)"#, cita)
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?
        else {
            return Ok(None);
        };
        let fotos = sqlx::query!(
            r#"SELECT id AS "id!", tipo AS "tipo!", archivo AS "archivo!" FROM fotos_de_cita($1)"#,
            cita
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(Some(Corte {
            nota: fila.nota,
            mostrar: true,
            fotos: fotos
                .into_iter()
                .map(|f| FotoCliente {
                    id: f.id,
                    tipo: tipo_foto(&f.tipo),
                    archivo: f.archivo,
                })
                .collect(),
        }))
    }
}
```

- [ ] **Step 4:** prueba en verde, `cargo fmt`, commit `feat: la barbería lee «Mi corte» de sus citas`.

---

### Task 5: Rutas

**Files:**
- Create: `backend/crates/api/src/corte.rs`
- Modify: `api/src/cuentas.rs`, `api/src/lib.rs`, `api/src/main.rs`, `api/src/openapi.rs`,
  `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/api/tipos.ts`
- Test: `backend/crates/api/tests/cuentas.rs`

**Produces:**

| Ruta | Respuesta |
|---|---|
| `GET`, `PUT /v1/mi/corte` (`{nota, mostrar}`) | `CorteRespuesta` |
| `POST /v1/mi/fotos/{tipo}` (`perfil` o `corte`, cuerpo = imagen) | 201 `CorteRespuesta` |
| `GET /v1/mi/fotos/{id}` | la imagen |
| `DELETE /v1/mi/fotos/{id}` | `CorteRespuesta` |
| `GET /v1/barberias/{id}/citas/{cita}/corte` | `CorteRespuesta` o 404 |
| `GET /v1/barberias/{id}/citas/{cita}/corte/fotos/{foto}` | la imagen |

`CorteRespuesta = {nota, mostrar, perfil: uuid | null, fotos: uuid[]}`. Tipo web `Corte`.

- [ ] **Step 1: pruebas que fallan.** En `preparar`, crear el almacén privado
  (`AlmacenEnDisco::privado(std::env::temp_dir().join("parce-cuentas"))`), pasarlo a `Cuentas`
  y a `CorteDeCita`, y hacer `.merge(api::corte(corte))`. Agregar a `sin_sesion_no_hay_cuenta`
  `(Method::GET, "/mi/corte", None)`. Ayudante y prueba:

```rust
async fn subir(p: &Prueba, token: &str, tipo: &str, bytes: &'static [u8]) -> (StatusCode, Value) {
    let peticion = Request::post(format!("/v1/mi/fotos/{tipo}"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "image/jpeg")
        .body(Body::from(bytes))
        .unwrap();
    enviar(&p.app, peticion).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_fotos_del_cliente_no_son_publicas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    crear_cuenta(&p, "u2").await;
    let (estado, corte) = subir(&p, "u1", "corte", &[0xFF, 0xD8, 0xFF, 0xE0]).await;
    assert_eq!(estado, StatusCode::CREATED, "{corte}");
    let ruta = format!("/mi/fotos/{}", corte["fotos"][0].as_str().unwrap());
    for (token, esperado) in [
        (Some("u1"), StatusCode::OK),
        (Some("u2"), StatusCode::NOT_FOUND),
        (None, StatusCode::UNAUTHORIZED),
    ] {
        let (estado, _) = pedir(&p, Method::GET, &ruta, token, None, None).await;
        assert_eq!(estado, esperado);
    }
    let (estado, cuerpo) = subir(&p, "u1", "corte", b"<svg/>").await;
    assert_eq!(estado, StatusCode::BAD_REQUEST, "{cuerpo}");
    assert_eq!(cuerpo["codigo"], "imagen_no_valida");
    let (estado, _) = subir(&p, "u1", "otra", &[0xFF, 0xD8, 0xFF]).await;
    assert_eq!(estado, StatusCode::BAD_REQUEST);
}
```

  Si `errores.rs` da otro código de estado a `ImagenNoValida`, usar ese en la prueba.

- [ ] **Step 2:** `cargo test -p api --test cuentas`. Esperado: no compila (`api::corte`).
- [ ] **Step 3: implementar.** En `api/src/corte.rs`:

```rust
//! «Mi corte» visto desde la barbería, y la forma común de responderlo.

use std::sync::Arc;

use application::{Corte, CorteDeCita, TipoFoto};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::header,
    response::IntoResponse,
    routing::get,
};
use domain::TipoImagen;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Serialize, ToSchema)]
pub struct CorteRespuesta {
    nota: String,
    mostrar: bool,
    perfil: Option<Uuid>,
    fotos: Vec<Uuid>,
}

impl From<Corte> for CorteRespuesta {
    fn from(c: Corte) -> Self {
        let de = |tipo: TipoFoto| c.fotos.iter().filter(move |f| f.tipo == tipo).map(|f| f.id);
        Self {
            perfil: de(TipoFoto::Perfil).next(),
            fotos: de(TipoFoto::Corte).collect(),
            nota: c.nota,
            mostrar: c.mostrar,
        }
    }
}

/// Solo con sesión y sin copias: ni el navegador ni un intermediario la guardan.
pub(crate) fn privada((tipo, bytes): (TipoImagen, Vec<u8>)) -> impl IntoResponse {
    let cabeceras = [
        (header::CONTENT_TYPE, tipo.mime()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "private, no-store"),
    ];
    (cabeceras, bytes)
}

type Casos = State<Arc<CorteDeCita>>;

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/corte",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = CorteRespuesta)))]
pub async fn ver(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    Ok(Json(casos.ver(&token, id, cita).await?.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/corte/fotos/{foto}",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path), ("foto" = Uuid, Path)),
    responses((status = 200, description = "La imagen")))]
pub async fn foto(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita, foto)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<impl IntoResponse, ErrorApi> {
    Ok(privada(casos.foto(&token, id, cita, foto).await?))
}

pub fn corte(casos: Arc<CorteDeCita>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/citas/{cita}/corte", get(ver))
        .route("/v1/barberias/{id}/citas/{cita}/corte/fotos/{foto}", get(foto))
        .with_state(casos)
}
```

En `api/src/cuentas.rs`: dos limitadores nuevos en `Rutas`,
`subidas: Limitador::new(20, 10 * MINUTO)` e `imagenes: Limitador::new(120, MINUTO)`; rutas:

```rust
        .route("/v1/mi/corte", get(corte).put(cambiar_corte))
        .route(
            "/v1/mi/fotos/{ref}",
            get(foto)
                .post(subir_foto)
                .delete(quitar_foto)
                .layer(DefaultBodyLimit::max(crate::MAX_CUERPO_FOTO)),
        )
```

(En axum, `{tipo}` e `{id}` chocan en la misma posición; por eso un solo parámetro.)

```rust
#[derive(Deserialize, ToSchema)]
pub struct CortePeticion {
    nota: String,
    mostrar: bool,
}

#[utoipa::path(get, path = "/v1/mi/corte", responses((status = 200, body = CorteRespuesta)))]
pub async fn corte(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    Ok(Json(r.casos.corte(&token).await?.into()))
}

#[utoipa::path(put, path = "/v1/mi/corte", request_body = CortePeticion,
    responses((status = 200, body = CorteRespuesta)))]
pub async fn cambiar_corte(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Cuerpo(c): Cuerpo<CortePeticion>,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    r.contar(&r.subidas, &cabeceras, &extensiones)?;
    Ok(Json(r.casos.cambiar_corte(&token, &c.nota, c.mostrar).await?.into()))
}

fn id_de(texto: &str) -> Result<Uuid, ErrorApi> {
    texto.parse().map_err(|_| ErrorAcceso::NoEncontrada.into())
}

#[utoipa::path(post, path = "/v1/mi/fotos/{ref}",
    params(("ref" = String, Path, description = "`perfil` o `corte`")),
    responses((status = 201, body = CorteRespuesta)))]
pub async fn subir_foto(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(tipo): Path<String>,
    archivo: Result<Bytes, BytesRejection>,
) -> Result<(StatusCode, Json<CorteRespuesta>), ErrorApi> {
    r.contar(&r.subidas, &cabeceras, &extensiones)?;
    let tipo = match tipo.as_str() {
        "perfil" => TipoFoto::Perfil,
        "corte" => TipoFoto::Corte,
        _ => return Err(ErrorAcceso::DatoNoValido("tipo").into()),
    };
    // Pasada del límite llega vacía y se rechaza como las demás.
    let corte = r.casos.subir_foto(&token, tipo, &archivo.unwrap_or_default()).await?;
    Ok((StatusCode::CREATED, Json(corte.into())))
}

#[utoipa::path(get, path = "/v1/mi/fotos/{ref}", params(("ref" = String, Path)),
    responses((status = 200, description = "La imagen")))]
pub async fn foto(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ErrorApi> {
    r.contar(&r.imagenes, &cabeceras, &extensiones)?;
    Ok(privada(r.casos.foto(&token, id_de(&id)?).await?))
}

#[utoipa::path(delete, path = "/v1/mi/fotos/{ref}", params(("ref" = String, Path)),
    responses((status = 200, body = CorteRespuesta)))]
pub async fn quitar_foto(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<String>,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    r.contar(&r.subidas, &cabeceras, &extensiones)?;
    Ok(Json(r.casos.quitar_foto(&token, id_de(&id)?).await?.into()))
}
```

Imports: `axum::{body::Bytes, extract::{DefaultBodyLimit, rejection::BytesRejection},
response::IntoResponse}`, `application::TipoFoto`, `crate::corte::{CorteRespuesta, privada}`.
En `lib.rs`: `mod corte; pub use corte::corte;`. En `main.rs`:
`.merge(api::corte(Arc::new(CorteDeCita::new(identidades.clone(), Arc::new(RepositorioPostgres::new(base.clone())), privadas.clone()))))`.
En `openapi.rs`: `cuentas::{corte, cambiar_corte, subir_foto, foto, quitar_foto}` y
`corte::{ver, foto}`.

- [ ] **Step 4:** prueba en verde; `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`;
  en `web/`, `npm run api:tipos`; en `tipos.ts`, `export type Corte = Esquemas['CorteRespuesta'];`.
- [ ] **Step 5:** `cargo test`, `cargo clippy --all-targets -- -D warnings`, commit
  `feat: rutas de «Mi corte»`.

---

### Task 6: «Mi corte» en `/mi`

**Files:**
- Create: `web/src/componentes/FotoPrivada.tsx`, `web/src/features/mi/MiCorte.tsx`,
  `web/src/features/mi/MiCorte.test.tsx`
- Modify: `web/src/api/cliente.ts`, `web/src/features/mi/MiPerfil.tsx`, `web/src/sesion/auth.ts`,
  `web/src/sesion/firebase.ts`, `web/src/pruebas/montar.tsx`, `web/e2e/vitrina.tsx`,
  `web/worker/index.ts`

**Produces:** `pedirImagen(ruta, token): Promise<Blob>`, `<FotoPrivada ruta alt className />`,
`<MiCorte />`, `Auth.fotoDeGoogle(): string | null`.

- [ ] **Step 1: pruebas que fallan**, `MiCorte.test.tsx`:

```tsx
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const LEO = { correo: 'leo@b.co', verificado: false };
const corte = (cambios: Record<string, unknown> = {}) => ({
  nota: '',
  mostrar: true,
  perfil: null,
  fotos: [],
  ...cambios,
});

function rutas(dato: unknown): Record<string, [number, unknown]> {
  return {
    'GET /v1/mi/cuenta': [200, { nombre: 'Leo', celular: null }],
    'GET /v1/mi/citas?pagina=0': [200, { proximas: [], historial: [], hay_mas: false }],
    'GET /v1/mi/barberias': [200, []],
    'GET /v1/mi/corte': [200, dato],
    'PUT /v1/mi/corte': [200, dato],
  };
}

describe('mi corte', () => {
  it('guarda la nota y el interruptor', async () => {
    const fetch = apiFalsa(rutas(corte()));
    montar('/mi', authFalsa(LEO));
    fireEvent.change(await screen.findByLabelText('Cómo te gusta'), {
      target: { value: 'Bajo a los lados' },
    });
    expect(screen.getByText('No escribas datos de salud.')).toBeTruthy();
    fireEvent.click(screen.getByRole('checkbox', { name: /Mostrar a mi barbería/ }));
    fireEvent.click(screen.getByRole('button', { name: 'Guardar mi corte' }));
    await waitFor(() => expect(screen.getByText('Guardado.')).toBeTruthy());
    const envio = fetch.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({
      nota: 'Bajo a los lados',
      mostrar: false,
    });
  });

  it('con tres fotos no ofrece otra y deja quitar', async () => {
    URL.createObjectURL = vi.fn(() => 'blob:x');
    URL.revokeObjectURL = vi.fn();
    const respuestas = rutas(corte({ fotos: ['a', 'b', 'c'] }));
    respuestas['DELETE /v1/mi/fotos/a'] = [200, corte({ fotos: ['b', 'c'] })];
    apiFalsa(respuestas);
    montar('/mi', authFalsa(LEO));
    expect(await screen.findByText(/quita una para poner otra/i)).toBeTruthy();
    expect(screen.queryByText('Agregar foto')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Quitar foto 1' }));
    await waitFor(() => expect(screen.getByText('Agregar foto')).toBeTruthy());
  });

  it('ofrece la foto de Google sin ponerla sola', async () => {
    const fetch = apiFalsa(rutas(corte()));
    const auth = authFalsa(LEO);
    auth.fotoDeGoogle = vi.fn(() => 'https://lh3.googleusercontent.com/a/x');
    montar('/mi', auth);
    expect(await screen.findByRole('button', { name: 'Usar mi foto de Google' })).toBeTruthy();
    expect(fetch.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(false);
  });
});
```

- [ ] **Step 2:** `npx vitest run MiCorte`. Esperado: fallan.
- [ ] **Step 3:** en `cliente.ts`:

```ts
/** Una imagen que solo se entrega con sesión. */
export async function pedirImagen(ruta: string, token: string): Promise<Blob> {
  const respuesta = await fetch(`/v1${ruta}`, { headers: { Authorization: `Bearer ${token}` } });
  if (!respuesta.ok) throw new ErrorApi('no_encontrada');
  return respuesta.blob();
}
```

`FotoPrivada.tsx`:

```tsx
import { useEffect, useState } from 'react';
import { pedirImagen } from '../api/cliente';
import { useSesion } from '../sesion/contexto';

/** Si no carga (sin señal o sin permiso), no se muestra nada. */
export function FotoPrivada({
  ruta,
  alt,
  className,
}: {
  ruta: string;
  alt: string;
  className?: string;
}) {
  const { auth } = useSesion();
  const [url, setUrl] = useState<string>();
  useEffect(() => {
    let vigente = true;
    let creada: string | undefined;
    auth
      .token()
      .then((token) => pedirImagen(ruta, token))
      .then((imagen) => {
        if (!vigente) return;
        creada = URL.createObjectURL(imagen);
        setUrl(creada);
      })
      .catch(() => {});
    return () => {
      vigente = false;
      if (creada) URL.revokeObjectURL(creada);
    };
  }, [auth, ruta]);
  return url ? <img src={url} alt={alt} className={className} /> : null;
}
```

`Auth`: agregar `/** La foto de la cuenta de Google, si entró con ella. */ fotoDeGoogle(): string | null;`.
En `firebase.ts`:

```ts
    fotoDeGoogle: () =>
      auth.currentUser?.providerData.find((p) => p.providerId === 'google.com')?.photoURL ?? null,
```

En `montar.tsx` y `vitrina.tsx`: `fotoDeGoogle: vi.fn(() => null),` (en la vitrina,
`() => null`). En `worker/index.ts`, agregar `https://lh3.googleusercontent.com` a
`connect-src`.

`MiCorte.tsx`:

```tsx
import { Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { pedir } from '../../api/cliente';
import type { Corte } from '../../api/tipos';
import { FotoPrivada } from '../../componentes/FotoPrivada';
import { useSesion } from '../../sesion/contexto';
import { ElegirImagen } from '../portafolio/ElegirImagen';
import { reducir } from '../portafolio/reducir';
import { NO_SE_PUDO } from './CrearPerfil';
import { codigoDe, useMio } from './useMio';

const NO_ES_IMAGEN = 'No se pudo usar esa foto. Elige una JPG, PNG o WebP; el límite es 500 KB.';

export function MiCorte() {
  const [corte, recargar] = useMio<Corte>('/mi/corte');
  if (corte.estado === 'cargando') return null;
  if (corte.estado === 'error') {
    return (
      <button type="button" className="boton w-full" onClick={recargar}>
        Reintentar «Mi corte»
      </button>
    );
  }
  return <Formulario inicial={corte.datos} />;
}

function Formulario({ inicial }: { inicial: Corte }) {
  const { auth } = useSesion();
  const [corte, setCorte] = useState(inicial);
  const [nota, setNota] = useState(inicial.nota);
  const [mostrar, setMostrar] = useState(inicial.mostrar);
  const [mensaje, setMensaje] = useState('');
  /** La que no se pudo subir: se conserva para reintentar. */
  const [pendiente, setPendiente] = useState<{ tipo: string; foto: Blob } | null>(null);
  const google = auth.fotoDeGoogle();

  async function hacer(accion: (token: string) => Promise<Corte>, hecho = '') {
    setMensaje('');
    try {
      setCorte(await accion(await auth.token()));
      setMensaje(hecho);
      return true;
    } catch (error) {
      setMensaje(
        codigoDe(error) === 'fotos_llenas'
          ? 'Ya tienes 3 fotos: quita una para poner otra.'
          : codigoDe(error) === 'imagen_no_valida'
            ? NO_ES_IMAGEN
            : NO_SE_PUDO,
      );
      return false;
    }
  }

  async function subir(tipo: string, foto: Blob) {
    const bien = await hacer((token) =>
      pedir<Corte>(`/mi/fotos/${tipo}`, token, { metodo: 'POST', cuerpo: foto }),
    );
    setPendiente(bien ? null : { tipo, foto });
  }

  async function elegida(tipo: string, imagen: ImageBitmap) {
    try {
      // Redibujarla quita la ubicación, la fecha y el equipo del archivo original.
      await subir(tipo, await reducir(imagen));
    } catch {
      setMensaje(NO_ES_IMAGEN);
    }
  }

  async function usarGoogle(url: string) {
    try {
      const respuesta = await fetch(url);
      await elegida('perfil', await createImageBitmap(await respuesta.blob()));
    } catch {
      setMensaje('No se pudo traer tu foto de Google.');
    }
  }

  const quitar = (id: string) =>
    void hacer((token) => pedir<Corte>(`/mi/fotos/${id}`, token, { metodo: 'DELETE' }));

  function guardar(evento: FormEvent) {
    evento.preventDefault();
    void hacer(
      (token) =>
        pedir<Corte>('/mi/corte', token, { metodo: 'PUT', cuerpo: { nota, mostrar } }),
      'Guardado.',
    );
  }

  const sinSubir = () => setMensaje(NO_ES_IMAGEN);

  return (
    <section className="space-y-3" aria-labelledby="mi-corte">
      <h2 id="mi-corte" className="text-2xl">
        Mi corte
      </h2>

      <div className="flex flex-wrap items-center gap-3">
        {corte.perfil && (
          <FotoPrivada
            key={corte.perfil}
            ruta={`/mi/fotos/${corte.perfil}`}
            alt="Tu foto de perfil"
            className="size-20 rounded-full object-cover"
          />
        )}
        <ElegirImagen
          texto={corte.perfil ? 'Cambiar mi foto' : 'Poner mi foto'}
          elegida={(imagen) => void elegida('perfil', imagen)}
          ilegible={sinSubir}
        />
        {corte.perfil ? (
          <button
            type="button"
            className="min-h-11 cursor-pointer text-suave underline"
            onClick={() => quitar(corte.perfil!)}
          >
            Quitar mi foto
          </button>
        ) : (
          google && (
            <button type="button" className="boton" onClick={() => void usarGoogle(google)}>
              Usar mi foto de Google
            </button>
          )
        )}
      </div>

      <p className="text-suave">Hasta 3 fotos del corte que te gusta: tuyas o de referencia.</p>
      <ul className="grid grid-cols-3 gap-2 empty:hidden">
        {corte.fotos.map((id, i) => (
          <li key={id} className="space-y-1">
            <FotoPrivada
              ruta={`/mi/fotos/${id}`}
              alt={`Foto ${i + 1} de tu corte`}
              className="aspect-square w-full rounded-2xl object-cover"
            />
            <button
              type="button"
              aria-label={`Quitar foto ${i + 1}`}
              className="grid min-h-11 w-full cursor-pointer place-items-center text-suave"
              onClick={() => quitar(id)}
            >
              <Trash2 aria-hidden size={18} />
            </button>
          </li>
        ))}
      </ul>
      {corte.fotos.length < 3 ? (
        <ElegirImagen
          texto="Agregar foto"
          elegida={(imagen) => void elegida('corte', imagen)}
          ilegible={sinSubir}
        />
      ) : (
        <p className="text-sm text-suave">Ya tienes 3: quita una para poner otra.</p>
      )}
      {pendiente && (
        <button
          type="button"
          className="boton w-full"
          onClick={() => void subir(pendiente.tipo, pendiente.foto)}
        >
          Reintentar la subida de tu foto
        </button>
      )}

      <form className="space-y-3" onSubmit={guardar}>
        <label className="block space-y-1 font-bold">
          <span>Cómo te gusta</span>
          <textarea
            className="campo"
            rows={3}
            maxLength={200}
            value={nota}
            onChange={(e) => setNota(e.target.value)}
          />
        </label>
        <p className="text-sm text-suave">No escribas datos de salud.</p>
        <label className="flex min-h-11 items-start gap-3">
          <input
            type="checkbox"
            className="mt-1 size-5"
            checked={mostrar}
            onChange={(e) => setMostrar(e.target.checked)}
          />
          <span>
            <b>Mostrar a mi barbería.</b> Tu foto y tu corte los ven el barbero de tu cita y el
            dueño, desde que reservas hasta que termina ese día.
          </span>
        </label>
        <button type="submit" className="boton w-full">
          Guardar mi corte
        </button>
      </form>
      <p role="status" className="empty:hidden">
        {mensaje}
      </p>
    </section>
  );
}
```

En `MiPerfil.tsx`, `<MiCorte />` entre `<Citas />` y `<MiCuenta />`. En las pruebas de
`MiPerfil.test.tsx` no hace falta simular `/mi/corte` (responde 404 y sale «Reintentar»); si
alguna busca un único botón «Reintentar», agregar `'GET /v1/mi/corte': [200, …]` a esa prueba.

- [ ] **Step 4:** pruebas en verde; `npm test`, `npm run lint`, `npm run build`, commit
  `feat: foto de perfil y «Mi corte» en el perfil`.

---

### Task 7: En el detalle de la cita

**Files:**
- Create: `web/src/features/agenda/CorteDeCliente.tsx`, `CorteDeCliente.test.tsx`
- Modify: `web/src/features/agenda/Agenda.tsx`, `HojaCita.tsx`

**Consumes:** `Corte`, `FotoPrivada`.

- [ ] **Step 1: prueba que falla.**

```tsx
import { screen, waitFor } from '@testing-library/react';
import { render } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { CorteDeCliente } from './CorteDeCliente';

const montarlo = () =>
  render(
    <ProveedorSesion auth={authFalsa({ correo: 'a@b.co', verificado: true })}>
      <CorteDeCliente barberia="1" cita="c1" />
    </ProveedorSesion>,
  );

describe('lo del cliente en la cita', () => {
  it('muestra la nota', async () => {
    apiFalsa({
      '/v1/barberias/1/citas/c1/corte': [
        200,
        { nota: 'Bajo', mostrar: true, perfil: null, fotos: [] },
      ],
    });
    montarlo();
    expect(await screen.findByText('Bajo')).toBeTruthy();
  });

  it('sin nada que mostrar no ocupa sitio', async () => {
    const fetch = apiFalsa({});
    const { container } = montarlo();
    await waitFor(() => expect(fetch).toHaveBeenCalled());
    expect(container.textContent).toBe('');
    vi.restoreAllMocks();
  });
});
```

- [ ] **Step 2:** `npx vitest run CorteDeCliente`. Esperado: no existe el componente.
- [ ] **Step 3:**

```tsx
import type { Corte } from '../../api/tipos';
import { FotoPrivada } from '../../componentes/FotoPrivada';
import { useMio } from '../mi/useMio';

/** Se pide al abrir la cita y no entra en la copia del aparato. */
export function CorteDeCliente({ barberia, cita }: { barberia: string; cita: string }) {
  const ruta = `/barberias/${barberia}/citas/${cita}/corte`;
  const [corte] = useMio<Corte>(ruta);
  if (corte.estado !== 'listo') return null;
  const { nota, perfil, fotos } = corte.datos;
  if (!nota && !perfil && fotos.length === 0) return null;
  return (
    <section className="space-y-2" aria-label="Cómo le gusta el corte">
      <div className="flex items-center gap-3">
        {perfil && (
          <FotoPrivada
            ruta={`${ruta}/fotos/${perfil}`}
            alt="Foto del cliente"
            className="size-14 shrink-0 rounded-full object-cover"
          />
        )}
        <p className="min-w-0 break-words whitespace-pre-line">{nota}</p>
      </div>
      {fotos.length > 0 && (
        <ul className="grid grid-cols-3 gap-2">
          {fotos.map((id, i) => (
            <li key={id}>
              <FotoPrivada
                ruta={`${ruta}/fotos/${id}`}
                alt={`Foto ${i + 1} del corte`}
                className="aspect-square w-full rounded-2xl object-cover"
              />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
```

En `HojaCita.tsx`, prop `corte?: ReactNode` y `{props.corte}` justo encima de `<dl>` (bajo el
nombre). En `Agenda.tsx`, junto a `gustos`:

```tsx
          corte={
            esLocal(cita.id) ? undefined : (
              <CorteDeCliente key={cita.id} barberia={barberia.id} cita={cita.id} />
            )
          }
```

  Las pruebas de `Agenda.test.tsx` siguen igual: sin simular la ruta, responde 404 y no se
  muestra nada.

- [ ] **Step 4:** `npm test`, `npm run lint`, `npm run build`, commit
  `feat: «Mi corte» en el detalle de la cita`.

---

### Task 8: Textos legales, tamaños y revisión

**Files:**
- Modify: `backend/crates/application/src/reservas.rs` (`AUTORIZACION_VERSION`),
  `web/src/features/reserva/Privacidad.tsx`, `web/src/features/legal/Terminos.tsx`,
  `web/e2e/datos.ts`, `web/e2e/pantallas.spec.ts`, `docs/superpowers/pendientes.md`

- [ ] **Step 1:** versión nueva con la fecha del día en que se ejecute (ejemplo `2027-01-01`)
  en `AUTORIZACION_VERSION`, `VERSION` de `Privacidad.tsx`, su «Rige desde el …», la línea de
  versión de `Terminos.tsx` y las pruebas que nombren `2026-12-31`
  (`grep -rn "2026-12-31" backend/crates web/src` y cambiar solo las de la versión).
- [ ] **Step 2:** en `Privacidad.tsx`, en el punto «De tu cuenta de cliente», agregar al final:

```
Si quieres, tu foto, hasta 3 fotos de cómo te gusta el corte y una nota. Si «Mostrar a mi
barbería» está encendido, las ven el barbero de tu cita y el dueño desde que reservas hasta que
termina ese día. Puedes borrarlas cuando quieras y se borran al eliminar tu cuenta.
```

  En `Terminos.tsx`, en la sección de lo que hace el cliente:

```
Las fotos que subas son tu responsabilidad. Si pones como referencia la foto de otra persona,
asegúrate de poder usarla. No subas fotos ofensivas ni de menores de edad que no estén a tu
cargo.
```

- [ ] **Step 3:** en `e2e/datos.ts`, dentro del bloque de `/v1/mi/…`:
  `'/v1/mi/corte': { nota: 'Degradado bajo, sin marcar la línea', mostrar: true, perfil: 'p', fotos: ['a', 'b', 'c'] },`
  y la misma forma para `'/v1/barberias/1/citas/<id de una cita de la agenda de ejemplo>/corte'`.
  En `fingirApi`, responder el SVG también cuando la ruta contenga `/fotos/`
  (`url.includes('/fotos/')`). En `pantallas.spec.ts`, una pantalla `{ ruta: `${B}/panel`,
  antes: <abrir esa cita, como abrirAtendida> }`.
- [ ] **Step 4:** `MSYS_NO_PATHCONV=1 npx playwright test pantallas`. Esperado: todas pasan.
  Capturas a 360 px de `/mi` y del detalle de la cita, en claro y oscuro, y revisarlas.
- [ ] **Step 5:** en `pendientes.md`:
  - «Probar a mano «Mi corte» con sesión real en celular: subir desde la cámara, la foto de
    Google y que el barbero la vea» (Spec 19).
  - «Comprobar que el bucket de R2 no tiene acceso público (ahí van `privadas/`)» (Spec 19).
  - «Al restaurar una copia de seguridad, las cuentas eliminadas vuelven: falta anotarlas como
    los borrados de clientes» (Spec 16).
- [ ] **Step 6:** `cargo test`, `npm test`, `npm run lint`, `npm run build`; commit
  `feat: textos legales y tamaños de «Mi corte»`.

---

## Decisiones de este plan que el spec no fija

1. La foto de perfil no cuenta entre las 3 de «Mi corte».
2. La versión nueva de la política no vuelve a pedir aceptación a las cuentas ya creadas; se
   publica y queda guardada en las siguientes.
3. Se usa el mismo bucket de R2 con la carpeta `privadas/`, sin crear otro.

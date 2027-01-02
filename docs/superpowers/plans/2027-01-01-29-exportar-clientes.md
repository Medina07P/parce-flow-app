# Plan del spec 29: exportar clientes

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Sin subagentes (pedido del usuario). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El dueño descarga desde «Clientes» un CSV con todos sus clientes.

**Architecture:** El servidor arma el archivo en una ruta solo para el dueño y deja constancia en la auditoría. La web lo pide con la sesión y lo guarda.

**Tech Stack:** Rust (Axum, sqlx), React, vitest, Playwright. Sin librerías nuevas y sin migración.

Spec: [2027-01-01-29-exportar-clientes-design.md](../specs/2027-01-01-29-exportar-clientes-design.md).

## Global Constraints

- Solo el dueño, y solo los clientes de su barbería. Salen todos, no solo los de la búsqueda; los anonimizados ya no tienen ficha.
- Columnas: Nombre, Apellido, Celular, Última visita, Visitas. Una visita es una cita atendida; sin visitas, fecha vacía y 0.
- UTF-8 con BOM, separado por `;` y con fin de línea `\r\n`; todos los campos entre comillas.
- Un celular de Colombia sale como `300 123 4567`, para que se vea como texto.
- Un campo que empiece por `=`, `+`, `-`, `@`, tabulación o retorno lleva un apóstrofo delante.
- La auditoría (`clientes_exportados`) no guarda datos de clientes.
- Aviso antes de descargar: «El archivo tiene datos personales de tus clientes. Guárdalo bien y úsalo solo para atenderlos».
- Rama `feature/mejoras-antes-de-publicar`, sin subirla.

## Review Focus

- Que un nombre escrito al reservar no se ejecute como fórmula.
- Que no salga ningún cliente de otra barbería ni lo descargue un barbero.
- Que las tildes y el celular se vean bien en Excel.

---

### Task 1: La ruta

**Files:**
- Create: `backend/crates/domain/src/exportar.rs`
- Modify: `domain/src/lib.rs`, `application/src/{clientes,puertos_clientes,lib}.rs`, `infrastructure/src/postgres/clientes.rs`, `api/src/{clientes,openapi}.rs`
- Test: `exportar.rs` (unitarias), `backend/crates/api/tests/clientes.rs`

**Interfaces:**
- Produces: `GET /v1/barberias/{id}/clientes/exportar` → 200 `text/csv; charset=utf-8`; `domain::lista_csv(filas: &[FilaExportada]) -> String` con `FilaExportada { nombre, apellido, celular: String, ultima_visita: Option<String>, visitas: i64 }`.

- [ ] **Step 1: Prueba que falla**, en `domain/src/exportar.rs`:

```rust
#[test]
fn arma_el_archivo_y_desarma_las_formulas() {
    let fila = |nombre: &str, celular: &str, ultima: Option<&str>, visitas| FilaExportada {
        nombre: nombre.into(),
        apellido: "Peña; \"La\"".into(),
        celular: celular.into(),
        ultima_visita: ultima.map(Into::into),
        visitas,
    };
    let archivo = lista_csv(&[
        fila("=1+1", "+573001234567", Some("2026-12-12"), 3),
        fila("@Andrés", "+34600111222", None, 0),
    ]);
    assert_eq!(
        archivo,
        "\u{feff}\"Nombre\";\"Apellido\";\"Celular\";\"Última visita\";\"Visitas\"\r\n\
         \"'=1+1\";\"Peña; \"\"La\"\"\";\"300 123 4567\";\"2026-12-12\";\"3\"\r\n\
         \"'@Andrés\";\"Peña; \"\"La\"\"\";\"'+34600111222\";\"\";\"0\"\r\n"
    );
}
```

- [ ] **Step 2: Implementar:**

```rust
//! La lista de clientes como archivo de hoja de cálculo (spec 29).

pub struct FilaExportada {
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    /// `AAAA-MM-DD`.
    pub ultima_visita: Option<String>,
    pub visitas: i64,
}

/// Entre comillas; lo que la hoja tomaría como fórmula se guarda como texto.
fn campo(texto: &str) -> String {
    let texto_plano = if texto.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        "'"
    } else {
        ""
    };
    format!("\"{texto_plano}{}\"", texto.replace('"', "\"\""))
}

/// Con espacios, la hoja no lo toma como número.
fn celular(e164: &str) -> String {
    match e164.strip_prefix("+57") {
        Some(n) if n.len() == 10 && n.is_ascii() => {
            format!("{} {} {}", &n[..3], &n[3..6], &n[6..])
        }
        _ => e164.to_owned(),
    }
}

/// Con la marca de UTF-8 para las tildes y `;`, el separador de Excel en Colombia.
pub fn lista_csv(filas: &[FilaExportada]) -> String {
    let linea = |campos: [&str; 5]| campos.map(campo).join(";") + "\r\n";
    let mut archivo = String::from('\u{feff}');
    archivo += &linea(["Nombre", "Apellido", "Celular", "Última visita", "Visitas"]);
    for f in filas {
        archivo += &linea([
            &f.nombre,
            &f.apellido,
            &celular(&f.celular),
            f.ultima_visita.as_deref().unwrap_or_default(),
            &f.visitas.to_string(),
        ]);
    }
    archivo
}
```

- [ ] **Step 3: Pruebas de la API que fallan** (`api/tests/clientes.rs`): `el_dueno_descarga_su_lista` comprueba el tipo de contenido, que estén Camila y Julián con 1 visita del `2020-01-06`, y que la auditoría tenga `clientes_exportados` sin nombres; `solo_el_dueno_descarga` comprueba que el barbero recibe 403 y que el archivo de la otra barbería solo trae el encabezado.

- [ ] **Step 4: Implementar las capas.** `RepositorioClientes::exportar(m) -> Vec<FilaExportada>`, que en una sola transacción consulta y audita:

```sql
SELECT cl.nombre, cl.apellido, cl.celular,
       to_char(max(lower(c.periodo)) FILTER (WHERE c.estado = 'completada')
               AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS ultima,
       count(c.id) FILTER (WHERE c.estado = 'completada') AS "visitas!"
FROM cliente cl
JOIN barberia n ON n.id = cl.barberia_id
LEFT JOIN cita c ON c.cliente_id = cl.id
WHERE cl.barberia_id = $1
GROUP BY cl.id, n.zona_horaria
ORDER BY lower(cl.nombre), lower(cl.apellido), cl.id
```

`Clientes::exportar(token, barberia) -> String` exige `del_dueno` y devuelve `lista_csv`. La ruta va como `/v1/barberias/{id}/clientes/exportar`.

- [ ] **Step 5:** Contrato, `npm run api:tipos`, `cargo fmt`, `clippy` y `cargo test --locked`. **Commit** `feat: exportar la lista de clientes en la API`.

---

### Task 2: El botón

**Files:**
- Create: `web/src/features/clientes/DescargarLista.tsx`
- Modify: `web/src/api/cliente.ts`, `web/src/features/clientes/Clientes.tsx`, `web/e2e/pantallas.spec.ts`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/clientes/Clientes.test.tsx`

**Interfaces:**
- Produces: `pedirArchivo(ruta: string, token: string): Promise<Blob>`, que lanza `ErrorApi` con el código de la respuesta; `<DescargarLista barberia={barberia} />`.

- [ ] **Step 1: Pruebas que fallan:** «Descargar lista» muestra el aviso y no pide nada todavía; «Descargar» pide `/clientes/exportar` y guarda `clientes-el-corte.csv`; si falla, lo dice y deja la hoja abierta.

- [ ] **Step 2: Componente:** un botón «Descargar lista» bajo la lista de cumpleaños, que abre una `Hoja` con el aviso, «Descargar» y «Cancelar» (con `data-foco`). Al descargar: `pedirArchivo`, enlace con `download`, `click()` y `URL.revokeObjectURL`, como en `Boleto.tsx`; cierra la hoja. Mientras descarga, el botón queda deshabilitado.

- [ ] **Step 3:** En `pantallas.spec.ts`, `clientes` con la hoja abierta. En `pendientes.md`: «Probar la descarga de clientes en un iPhone con la app instalada, y abrir el archivo en Excel | Spec 29: tildes, columnas y celular».

- [ ] **Step 4:** `npm run lint`, `npm test`, `npm run build` y `npx playwright test e2e/pantallas.spec.ts`. **Commit** `feat: descargar la lista de clientes desde «Clientes»`.

# Plan del spec 27: editar clientes

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Sin subagentes (pedido del usuario). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El dueño corrige nombre, apellido y celular de un cliente desde su ficha.

**Architecture:** Una función nueva en PostgreSQL hace todo en una transacción (ficha, citas y calificaciones). La API la expone en `PUT /v1/barberias/{id}/clientes/{cliente}` y la web la usa desde una hoja en la ficha.

**Tech Stack:** Rust (Axum, sqlx), PostgreSQL 18, React, vitest, Playwright.

Spec: [2027-01-01-27-editar-clientes-design.md](../specs/2027-01-01-27-editar-clientes-design.md).

## Global Constraints

- Solo el dueño. El barbero recibe `sin_permiso`.
- Nombre obligatorio (hasta 80), apellido opcional (hasta 80). Celular obligatorio, validado con `leer_celular`, como al agendar.
- Celular de otra ficha: `celular_repetido` (409) y la web dice «Ese celular ya es de Juan Pérez». No se unen fichas.
- Nombre y apellido pasan a las citas de la ficha que tenían los anteriores (sin distinguir mayúsculas) y a sus calificaciones (primer nombre). Las demás citas no cambian.
- La auditoría (`cliente_editado`) guarda solo el identificador.
- La migración solo agrega la función: la API anterior sigue funcionando.
- Interfaz en español, de tú; controles de al menos 44 px; iconos SVG, sin emojis.
- Rama `feature/mejoras-antes-de-publicar`, **sin subirla** hasta terminar los specs 27 a 32 (un solo PR).

## Review Focus

- Que quien reservó con otro nombre desde ese celular conserve el suyo.
- Que un celular repetido no cambie nada, ni siquiera el nombre.
- Que no se edite una ficha de otra barbería.

---

### Task 1: API y base

**Files:**
- Create: `backend/migrations/0034_editar_cliente.sql` (la 0033 es la del cumpleaños)
- Modify: `backend/crates/application/src/puertos_clientes.rs`, `clientes.rs`, `identidad.rs`, `lib.rs`
- Modify: `backend/crates/infrastructure/src/postgres/clientes.rs`
- Modify: `backend/crates/api/src/clientes.rs`, `errores.rs`, `openapi.rs`
- Test: `backend/crates/api/tests/clientes.rs`
- Generated: `backend/openapi.json`, `web/src/api/esquema.d.ts`

**Interfaces:**
- Produces: `PUT /v1/barberias/{id}/clientes/{cliente}` con `{nombre, apellido, celular}` e `Idempotency-Key`. 200 `{"editado": true}`; 409 `{"codigo": "celular_repetido", "de": "Nombre Apellido"}`; 422 `dato_no_valido` con `campo`; 404 `no_encontrada`.

- [ ] **Step 1: Pruebas que fallan**, al final de `backend/crates/api/tests/clientes.rs`:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn editar_corrige_la_ficha_sus_citas_y_calificaciones(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);
    // El papá que reservó para el hijo desde el mismo celular.
    sqlx::query(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
             precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
         SELECT barberia_id, barbero_id, servicio_id, cliente_id,
             tstzrange('2020-01-07 10:00-05', '2020-01-07 10:30-05'), estado, precio,
             duracion_min, 'Tomás', apellido, '', gen_random_uuid(), 'v'
         FROM cita WHERE id = $1",
    )
    .bind(p.cita)
    .execute(&p.dueno)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre)
         SELECT id, barberia_id, barbero_id, 5, 'Camila' FROM cita WHERE id = $1",
    )
    .bind(p.cita)
    .execute(&p.dueno)
    .await
    .unwrap();

    let (estado, cuerpo) = p
        .pedir(
            Method::PUT,
            ANA,
            &ficha,
            json!({"nombre": " María José ", "apellido": "", "celular": "310 999 8877"}),
        )
        .await;
    assert_eq!((estado, &cuerpo["editado"]), (StatusCode::OK, &json!(true)));

    let (_, nueva) = p.ver(ANA, &ficha).await;
    assert_eq!(nueva["nombre"], "María José");
    assert_eq!(nueva["apellido"], "");
    assert_eq!(nueva["celular"], "+573109998877");
    let citas: Vec<(String, String)> = sqlx::query_as(
        "SELECT nombre, apellido FROM cita WHERE cliente_id = $1 ORDER BY lower(periodo)",
    )
    .bind(p.camila)
    .fetch_all(&p.dueno)
    .await
    .unwrap();
    assert_eq!(
        citas,
        [
            ("María José".to_owned(), String::new()),
            ("Tomás".to_owned(), "Pérez".to_owned())
        ]
    );
    let calificada: String = sqlx::query_scalar("SELECT nombre FROM calificacion")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(calificada, "María");
    let anotado: String = sqlx::query_scalar(
        "SELECT detalle::text FROM auditoria WHERE accion = 'cliente_editado'",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert!(!anotado.contains("María") && !anotado.contains("3109998877"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_celular_de_otra_ficha_no_cambia_nada(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);

    let (estado, error) = p
        .pedir(
            Method::PUT,
            ANA,
            &ficha,
            json!({"nombre": "Otra", "apellido": "", "celular": "+573000000001"}),
        )
        .await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["codigo"], "celular_repetido");
    assert_eq!(error["de"], "Julián Pérez");
    let (_, igual) = p.ver(ANA, &ficha).await;
    assert_eq!(igual["nombre"], "Camila");
    assert_eq!(igual["celular"], "+573000000000");
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_edita_el_dueno_de_esa_barberia(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);
    let cruzada = format!("{}/clientes/{}", p.ajena, p.camila);
    let bueno = json!({"nombre": "Otra", "apellido": "", "celular": "3109998877"});

    for (quien, ruta, esperado) in [
        (SANTI, &ficha, StatusCode::FORBIDDEN),
        (LUIS, &cruzada, StatusCode::NOT_FOUND),
    ] {
        let (estado, _) = p.pedir(Method::PUT, quien, ruta, bueno.clone()).await;
        assert_eq!(estado, esperado, "{quien}");
    }
    for (campo, cuerpo) in [
        ("nombre", json!({"nombre": " ", "apellido": "", "celular": "3109998877"})),
        ("apellido", json!({"nombre": "A", "apellido": "a".repeat(81), "celular": "3109998877"})),
        ("celular", json!({"nombre": "A", "apellido": "", "celular": ""})),
    ] {
        let (estado, error) = p.pedir(Method::PUT, ANA, &ficha, cuerpo).await;
        assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error["campo"], campo);
    }
    assert_eq!(p.ver(ANA, &ficha).await.1["nombre"], "Camila");
}
```

- [ ] **Step 2:** En `backend/`: `cargo test -p api --test clientes`. Esperado: FAIL, el `PUT` responde 405.

- [ ] **Step 3: Migración** `backend/migrations/0034_editar_cliente.sql`:

```sql
-- Corregir una ficha (spec 27). La API no puede cambiar nombres: solo esto, y solo el dueño.
CREATE FUNCTION editar_cliente(
  p_cliente uuid, p_nombre text, p_apellido text, p_celular text,
  OUT resultado text, OUT otro text)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE antes cliente%ROWTYPE;
BEGIN
  resultado := 'no_existe';
  IF NOT coalesce(ctx_dueno(), false) THEN RETURN; END IF;
  SELECT * INTO antes FROM cliente WHERE id = p_cliente AND barberia_id = ctx_barberia();
  IF NOT FOUND THEN RETURN; END IF;
  -- El candado por celular de la reserva, el viejo y el nuevo, siempre en el mismo orden.
  PERFORM pg_advisory_xact_lock(
    hashtextextended(ctx_barberia()::text || ':' || least(antes.celular, p_celular), 0));
  PERFORM pg_advisory_xact_lock(
    hashtextextended(ctx_barberia()::text || ':' || greatest(antes.celular, p_celular), 0));
  SELECT * INTO antes FROM cliente WHERE id = p_cliente FOR UPDATE;
  IF NOT FOUND THEN RETURN; END IF;

  SELECT btrim(nombre || ' ' || apellido) INTO otro FROM cliente
  WHERE barberia_id = ctx_barberia() AND celular = p_celular AND id <> p_cliente;
  IF FOUND THEN
    resultado := 'celular_repetido';
    RETURN;
  END IF;

  UPDATE cliente SET nombre = p_nombre, apellido = p_apellido, celular = p_celular
  WHERE id = p_cliente;
  -- Solo las citas que llevaban el nombre anterior: las reservadas para otra persona se quedan.
  WITH corregidas AS (
    UPDATE cita SET nombre = p_nombre, apellido = p_apellido
    WHERE barberia_id = ctx_barberia() AND cliente_id = p_cliente
      AND lower(nombre) = lower(antes.nombre) AND lower(apellido) = lower(antes.apellido)
    RETURNING id)
  UPDATE calificacion SET nombre = left(split_part(p_nombre, ' ', 1), 60)
  WHERE cita_id IN (SELECT id FROM corregidas) AND nombre <> '';
  resultado := 'hecho';
END $$;
REVOKE ALL ON FUNCTION editar_cliente(uuid, text, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION editar_cliente(uuid, text, text, text) TO parce_app;
```

Aplicar: `sqlx migrate run`.

- [ ] **Step 4: Aplicación.** En `puertos_clientes.rs`, después de `OrdenNota`:

```rust
pub struct OrdenCliente {
    pub clave: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoEdicion {
    Hecho,
    Repetido,
    /// El celular ya es de la ficha de esta persona.
    CelularDe(String),
    NoExiste,
}
```

y en el trait `RepositorioClientes`:

```rust
    async fn editar(
        &self,
        m: &Miembro,
        id: Uuid,
        orden: &OrdenCliente,
    ) -> Result<ResultadoEdicion, ErrorRepositorio>;
```

En `lib.rs`, agregar `OrdenCliente` y `ResultadoEdicion` al `pub use puertos_clientes::{…}`.

En `identidad.rs`, después de `ClienteConCitas`:

```rust
    /// Lleva el nombre de quien ya tiene ese celular.
    #[error("ese celular ya es de otro cliente")]
    CelularRepetido(String),
```

En `clientes.rs`, agregar `leer_celular` y `nombre_valido` al `use domain`, `OrdenCliente` y `ResultadoEdicion` al `use crate`, y el caso de uso:

```rust
    pub async fn editar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        mut orden: OrdenCliente,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        orden.nombre = nombre_valido(&orden.nombre)
            .ok_or(ErrorAcceso::DatoNoValido("nombre"))?
            .to_owned();
        orden.apellido = match orden.apellido.trim() {
            "" => String::new(),
            escrito => nombre_valido(escrito)
                .ok_or(ErrorAcceso::DatoNoValido("apellido"))?
                .to_owned(),
        };
        orden.celular = leer_celular(orden.celular.trim())
            .ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        match self.repositorio.editar(&m, cliente, &orden).await? {
            ResultadoEdicion::Hecho | ResultadoEdicion::Repetido => Ok(()),
            ResultadoEdicion::CelularDe(otro) => Err(ErrorAcceso::CelularRepetido(otro)),
            ResultadoEdicion::NoExiste => Err(ErrorAcceso::NoEncontrada),
        }
    }
```

- [ ] **Step 5: Infraestructura**, en `impl RepositorioClientes` (y los dos tipos en el `use application`):

```rust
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
```

- [ ] **Step 6: Rutas.** En `api/src/clientes.rs` (y `OrdenCliente` en el `use application`):

```rust
#[derive(Deserialize, ToSchema)]
pub struct ClientePeticion {
    nombre: String,
    apellido: String,
    celular: String,
}

#[derive(Serialize, ToSchema)]
pub struct EditadoRespuesta {
    editado: bool,
}

#[utoipa::path(put, path = "/v1/barberias/{id}/clientes/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    request_body = ClientePeticion, responses((status = 200, body = EditadoRespuesta)))]
pub async fn editar(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<ClientePeticion>,
) -> Result<Json<EditadoRespuesta>, ErrorApi> {
    let orden = OrdenCliente {
        clave: clave.0,
        nombre: p.nombre,
        apellido: p.apellido,
        celular: p.celular,
    };
    casos.editar(&token, id, cliente, orden).await?;
    Ok(Json(EditadoRespuesta { editado: true }))
}
```

La ruta queda `get(ficha).put(editar).delete(anonimizar)`. En `openapi.rs`, agregar `clientes::editar,` antes de `clientes::anonimizar`.

En `errores.rs`: a `Problema` se le agrega

```rust
    /// De quién es el celular, en `celular_repetido`.
    #[serde(skip_serializing_if = "Option::is_none")]
    de: Option<String>,
```

al `match` de códigos, `CelularRepetido(_) => (StatusCode::CONFLICT, "celular_repetido"),`; y al construir `Problema`:

```rust
            de: match &self.0 {
                CelularRepetido(otro) => Some(otro.clone()),
                _ => None,
            },
```

- [ ] **Step 7: Contrato y pruebas.** En `backend/`: `$env:ACTUALIZAR_CONTRATO=1; cargo test -p api --test contrato; Remove-Item Env:ACTUALIZAR_CONTRATO`; en `web/`: `npm run api:tipos`. Luego `cargo fmt --all`, `cargo clippy --all-targets --locked -- -D warnings` y `cargo test --locked`. Esperado: PASS.

- [ ] **Step 8: Commit** `feat: corregir nombre, apellido y celular de un cliente en la API`.

---

### Task 2: Pantalla

**Files:**
- Create: `web/src/features/clientes/EditarCliente.tsx`
- Modify: `web/src/features/clientes/Ficha.tsx`, `web/src/api/cliente.ts`, `web/src/componentes/Mensaje.tsx`
- Modify: `web/e2e/pantallas.spec.ts`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/clientes/Ficha.test.tsx`

**Interfaces:**
- Consumes: el `PUT` de la Task 1.
- Produces: `<EditarCliente ruta cliente cerrar guardado />`; `ErrorApi.de?: string`.

- [ ] **Step 1: Pruebas que fallan**, al final de `Ficha.test.tsx`:

```tsx
test('editar manda los datos corregidos y lo avisa', async () => {
  const fetchFalso = api(FICHA, { [`PUT ${RUTA}`]: [200, { editado: true }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar' }));
  const hoja = within(screen.getByRole('dialog'));
  expect((hoja.getByLabelText('Celular') as HTMLInputElement).value).toBe('3001234567');
  fireEvent.change(hoja.getByLabelText('Nombre'), { target: { value: 'Kamila' } });
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar' }));

  await screen.findByText('Datos guardados');
  expect(screen.queryByRole('dialog')).toBeNull();
  const envio = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT');
  expect(JSON.parse(envio![1]!.body as string)).toEqual({
    nombre: 'Kamila',
    apellido: 'Rojas',
    celular: '3001234567',
  });
});

test('un celular de otra ficha dice de quién es', async () => {
  api(FICHA, { [`PUT ${RUTA}`]: [409, { codigo: 'celular_repetido', de: 'Juan Pérez' }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar' }));
  const hoja = within(screen.getByRole('dialog'));
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar' }));

  await hoja.findByText('Ese celular ya es de Juan Pérez.');
});
```

- [ ] **Step 2:** En `web/`: `npm test -- Ficha`. Esperado: FAIL, no existe el botón «Editar».

- [ ] **Step 3: El error lleva de quién es.** En `api/cliente.ts`:

```ts
  /** De quién es el celular, cuando `codigo` es `celular_repetido`. */
  readonly de?: string;

  constructor(codigo: string, campo?: string, de?: string) {
    super(codigo);
    this.codigo = codigo;
    this.campo = campo;
    this.de = de;
  }
```

y en `pedir`, agregar `de?: string;` al tipo del problema y lanzar `new ErrorApi(problema.codigo ?? 'no_disponible', problema.campo, problema.de)`.

En `Mensaje.tsx`, el texto queda:

```tsx
  const texto =
    error.codigo === 'celular_repetido'
      ? `Ese celular ya es de ${error.de}.`
      : ((error.campo && CAMPOS[error.campo]) ??
        CODIGOS[error.codigo] ??
        'No se pudo guardar. Intenta de nuevo en un momento.');
```

- [ ] **Step 4: La hoja**, `EditarCliente.tsx`:

```tsx
import { useRef, useState, type FormEvent } from 'react';
import { claveNueva } from '../../api/clave';
import type { FichaCliente } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';

interface Props {
  ruta: string;
  cliente: FichaCliente;
  cerrar: () => void;
  guardado: () => void;
}

export function EditarCliente({ ruta, cliente, cerrar, guardado }: Props) {
  const [datos, setDatos] = useState({
    nombre: cliente.nombre,
    apellido: cliente.apellido,
    // Un celular de Colombia se edita como se dicta, sin el +57.
    celular: cliente.celular.replace(/^\+57(?=3\d{9}$)/, ''),
  });
  const { enviar, enviando, error } = useEnvio();
  const clave = useRef('');

  const cambiar = (dato: Partial<typeof datos>) => {
    clave.current = '';
    setDatos({ ...datos, ...dato });
  };

  async function guardar(e: FormEvent) {
    e.preventDefault();
    clave.current ||= claveNueva();
    const quedo = await enviar(
      ruta,
      { metodo: 'PUT', cuerpo: datos, cabeceras: { 'Idempotency-Key': clave.current } },
      // Sin conexión no se sabe si llegó: el reintento lleva la misma clave.
      (fallo) => fallo.codigo !== 'sin_conexion' && (clave.current = ''),
    );
    if (quedo) guardado();
  }

  return (
    <Hoja titulo="Editar cliente" cerrar={cerrar}>
      <h2 className="text-xl">Editar cliente</h2>
      <form className="space-y-3" onSubmit={(e) => void guardar(e)}>
        <Mensaje error={error} />
        <label className="block font-bold">
          Nombre
          <input
            className="campo mt-1 block"
            required
            maxLength={80}
            autoComplete="off"
            value={datos.nombre}
            onChange={(e) => cambiar({ nombre: e.target.value })}
          />
        </label>
        <label className="block font-bold">
          Apellido
          <input
            className="campo mt-1 block"
            maxLength={80}
            autoComplete="off"
            value={datos.apellido}
            onChange={(e) => cambiar({ apellido: e.target.value })}
          />
        </label>
        <label className="block font-bold">
          Celular
          <input
            className="campo mt-1 block"
            type="tel"
            inputMode="tel"
            required
            maxLength={20}
            autoComplete="off"
            value={datos.celular}
            onChange={(e) => cambiar({ celular: e.target.value })}
          />
        </label>
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar
        </button>
        <button type="button" className="boton w-full" onClick={cerrar}>
          Cancelar
        </button>
      </form>
    </Hoja>
  );
}
```

- [ ] **Step 5: En `Ficha.tsx`:** importar `EditarCliente`, agregar `const [editando, setEditando] = useState(false);`, cambiar el encabezado por:

```tsx
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <h1 className="text-2xl break-words">{nombre}</h1>
          <p className="text-suave">{celularLegible(c.celular)}</p>
        </div>
        <button type="button" className="boton shrink-0" onClick={() => setEditando(true)}>
          Editar
        </button>
      </div>
```

y antes de `<Tostada …>`:

```tsx
      {editando && (
        <EditarCliente
          ruta={ruta}
          cliente={c}
          cerrar={() => setEditando(false)}
          guardado={() => {
            setEditando(false);
            setAviso('Datos guardados');
            recargar();
          }}
        />
      )}
```

- [ ] **Step 6:** En `pantallas.spec.ts`, después de la entrada `antes: editarNota` de `clientes/k1`:

```ts
  {
    ruta: `${B}/clientes/k1`,
    antes: (page: Page) => page.getByRole('button', { name: 'Editar', exact: true }).click(),
  },
```

- [ ] **Step 7:** En `pendientes.md`, en «Siguiente», agregar:

```markdown
| Unir fichas repetidas del mismo cliente | Spec 27: hoy un celular de otra ficha se rechaza |
| Probar en celular «Editar» en la ficha del cliente | Spec 27: corregir nombre y celular, y un celular repetido |
```

- [ ] **Step 8:** En `web/`: `npm run lint`, `npm test`, `npm run build` y `npx playwright test e2e/pantallas.spec.ts`. Esperado: PASS.

- [ ] **Step 9: Commit** `feat: editar los datos de un cliente desde su ficha`.

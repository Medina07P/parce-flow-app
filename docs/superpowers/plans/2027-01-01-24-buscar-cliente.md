# Buscar un cliente al agendar: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** que al anotar una cita se sugieran los clientes ya registrados y un toque llene sus datos.

**Architecture:** un caso de uso en `Agenda` decide quién puede buscar; la consulta corre con la seguridad por filas, que ya limita al barbero a sus clientes. La pantalla pide con espera de 300 ms.

**Tech Stack:** Rust (Axum, sqlx, PostgreSQL), React, Vitest, Playwright.

Spec: `docs/superpowers/specs/2027-01-01-24-buscar-cliente-design.md`.

## Global Constraints

- Sin migración. Ruta nueva `POST`, con lo escrito en el cuerpo.
- Dueño: todos los clientes. Barbero con `agendar` y `ver_celular`: solo los suyos. Los demás: `SinPermiso`.
- Desde 3 letras o 3 números; máximo 5 resultados; filas de al menos 44 px.
- Con 5.000 clientes, menos de 300 ms como dueño y como barbero. Si no cumple, **parar** y revisar el diseño.
- Pruebas solo contra la base local (`localhost:5433`) y la temporal del CI. Nunca contra la nube.
- Interfaz en español, de tú; sin emojis. No formatear `web/` con Prettier.
- Commits locales en `feature/buscar-cliente`, sin push ni PR. Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

---

### Task 1: La consulta y su velocidad

**Files:**
- Modify: `backend/crates/application/src/puertos_agenda.rs`
- Modify: `backend/crates/infrastructure/src/postgres/agenda.rs`
- Modify: `backend/crates/application/tests/agenda.rs` (el mock)
- Create: `backend/crates/infrastructure/tests/buscar_clientes.rs`

**Interfaces:**
- Produces: `pub struct ClienteSugerido { id: Uuid, nombre: String, apellido: String, celular: String }` y `RepositorioAgenda::buscar_clientes(&self, m: &Miembro, texto: &str, digitos: &str) -> Result<Vec<ClienteSugerido>, ErrorRepositorio>`. Uno de los dos textos llega vacío.

- [ ] **Step 1: prueba que falla**, en `buscar_clientes.rs`:

```rust
//! Buscar un cliente al agendar (spec 24), con el rol de la API. Solo base local o del CI.

use std::time::{Duration, Instant};

use application::*;
use domain::{Fecha, Rol};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

const CLIENTES: i32 = 5_000;

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    ana: Miembro,
    santi: Miembro,
    servicio: Uuid,
    suya: Uuid,
    ajena: Uuid,
}

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

async fn ejecutar(base: &PgPool, sentencia: String) {
    sqlx::raw_sql(AssertSqlSafe(sentencia))
        .execute(base)
        .await
        .unwrap();
}

impl Base {
    /// Santiago tiene cuenta; Mateo no.
    async fn nueva(opciones: PgConnectOptions) -> Self {
        let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
        let barberia = id(
            &dueno,
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
                .into(),
        )
        .await;
        let sede = id(
            &dueno,
            format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
        )
        .await;
        let servicio = id(
            &dueno,
            format!(
                "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
                 VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
            ),
        )
        .await;
        let usuario = id(
            &dueno,
            "INSERT INTO usuario (correo) VALUES ('santi@b.co') RETURNING id".into(),
        )
        .await;
        let cuenta = id(
            &dueno,
            format!(
                "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
                 VALUES ('{barberia}', 'santi@b.co', '{usuario}', 'barbero') RETURNING id"
            ),
        )
        .await;
        let mut fichas = Vec::new();
        for (i, (nombre, cuenta)) in [("Santiago", format!("'{cuenta}'")), ("Mateo", "NULL".into())]
            .into_iter()
            .enumerate()
        {
            fichas.push(
                id(
                    &dueno,
                    format!(
                        "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
                         VALUES ('{barberia}', '{sede}', {cuenta}, '{nombre}', {i}) RETURNING id"
                    ),
                )
                .await,
            );
        }
        let ana = Miembro {
            usuario_id: Uuid::new_v4(),
            barberia_id: barberia,
            rol: Rol::Dueno,
            hoy: Fecha::desde_iso("2026-12-28").unwrap(),
            minuto: 0,
        };
        let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
        Self {
            dueno,
            repo: RepositorioPostgres::new(api),
            santi: Miembro {
                usuario_id: usuario,
                rol: Rol::Barbero,
                ..ana
            },
            ana,
            servicio,
            suya: fichas[0],
            ajena: fichas[1],
        }
    }

    /// Un cliente con una cita atendida el día `dia` de enero de 2020.
    async fn cliente(&self, nombre: &str, apellido: &str, celular: &str, barbero: Uuid, dia: u8) {
        let barberia = self.ana.barberia_id;
        let cliente = id(
            &self.dueno,
            format!(
                "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
                 VALUES ('{barberia}', '{nombre}', '{apellido}', '{celular}') RETURNING id"
            ),
        )
        .await;
        ejecutar(
            &self.dueno,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo,
                     estado, precio, duracion_min, nombre, apellido, nota, clave,
                     autorizacion_version)
                 VALUES ('{barberia}', '{barbero}', '{0}', '{cliente}',
                     tstzrange('2020-01-{dia:02} 10:00-05', '2020-01-{dia:02} 10:30-05'),
                     'completada', 20000, 30, '{nombre}', '{apellido}', '', gen_random_uuid(), 'v')",
                self.servicio
            ),
        )
        .await;
    }

    async fn nombres(&self, m: &Miembro, texto: &str, digitos: &str) -> Vec<String> {
        self.repo
            .buscar_clientes(m, texto, digitos)
            .await
            .unwrap()
            .into_iter()
            .map(|c| format!("{} {}", c.nombre, c.apellido))
            .collect()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn encuentra_sin_tildes_ordena_y_cada_quien_ve_lo_suyo(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    base.cliente("Andrés", "Peña", "+573001110001", base.suya, 2).await;
    base.cliente("Leandro", "Ruiz", "+573001110002", base.suya, 9).await;
    base.cliente("Andrea", "Gil", "+573002220003", base.ajena, 5).await;

    // Primero las palabras que empiezan así, la visita más reciente antes; después el resto.
    assert_eq!(
        base.nombres(&base.ana, "AND", "").await,
        ["Andrea Gil", "Andrés Peña", "Leandro Ruiz"]
    );
    assert_eq!(base.nombres(&base.ana, "andres pen", "").await, ["Andrés Peña"]);
    assert_eq!(base.nombres(&base.ana, "", "222").await, ["Andrea Gil"]);
    assert_eq!(
        base.nombres(&base.santi, "and", "").await,
        ["Andrés Peña", "Leandro Ruiz"]
    );
    assert!(base.nombres(&base.santi, "", "222").await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn con_miles_de_clientes_responde_rapido(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let barberia = base.ana.barberia_id;
    // Una cita por cliente, sin cruces, repartidas entre los dos barberos.
    ejecutar(
        &base.dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             SELECT '{barberia}', 'Cliente', 'Número ' || i, '+5730' || lpad(i::text, 8, '0')
             FROM generate_series(1, {CLIENTES}) i;
             INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             SELECT '{barberia}',
                 CASE WHEN n % 2 = 0 THEN '{0}'::uuid ELSE '{1}'::uuid END, '{2}', id,
                 tstzrange(timestamptz '2020-01-01' + n * interval '30 min',
                           timestamptz '2020-01-01' + (n + 1) * interval '30 min'),
                 'completada', 20000, 30, nombre, apellido, '', gen_random_uuid(), 'v'
             FROM (SELECT id, nombre, apellido, row_number() OVER ()::int AS n FROM cliente) x;
             ANALYZE;",
            base.suya, base.ajena, base.servicio
        ),
    )
    .await;

    // El peor caso: todos coinciden y hay que ordenarlos.
    for (quien, miembro) in [("dueño", &base.ana), ("barbero", &base.santi)] {
        base.nombres(miembro, "cli", "").await;
        let inicio = Instant::now();
        let hallados = base.nombres(miembro, "cli", "").await;
        let tardo = inicio.elapsed();
        println!("{quien}: {tardo:?}");
        assert_eq!(hallados.len(), 5);
        assert!(tardo < Duration::from_millis(300), "{quien}: {tardo:?}");
    }
}
```

- [ ] **Step 2:** `cargo test -p infrastructure --test buscar_clientes`. Esperado: no compila, `buscar_clientes` no existe.

- [ ] **Step 3: implementación.** En `puertos_agenda.rs`, antes de `OrdenCambio`:

```rust
/// Un cliente que se ofrece al anotar una cita.
#[derive(Debug, Clone)]
pub struct ClienteSugerido {
    pub id: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
}
```

y en el trait `RepositorioAgenda`:

```rust
    /// Hasta 5. Uno de los dos textos llega vacío. El barbero solo alcanza los suyos.
    async fn buscar_clientes(
        &self,
        m: &Miembro,
        texto: &str,
        digitos: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorRepositorio>;
```

En `postgres/agenda.rs`, junto a `faltas_de_celular`:

```rust
    async fn buscar_clientes(
        &self,
        m: &Miembro,
        texto: &str,
        digitos: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            "SELECT cl.id, cl.nombre, cl.apellido, cl.celular
             FROM cliente cl
             CROSS JOIN LATERAL (SELECT
                 translate(lower(cl.nombre || ' ' || cl.apellido), 'áéíóúüñ', 'aeiouun') AS completo,
                 translate(lower($2::text), 'áéíóúüñ', 'aeiouun') AS buscado) t
             WHERE cl.barberia_id = $1
               AND (($2 <> '' AND strpos(t.completo, t.buscado) > 0)
                    OR ($3::text <> '' AND strpos(cl.celular, $3) > 0))
             ORDER BY strpos(' ' || t.completo, ' ' || t.buscado) = 0,
               (SELECT max(lower(c.periodo)) FROM cita c
                WHERE c.cliente_id = cl.id AND c.estado = 'completada') DESC NULLS LAST,
               cl.creado_en DESC, cl.id
             LIMIT 5",
            m.barberia_id,
            texto,
            digitos
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| ClienteSugerido {
                id: f.id,
                nombre: f.nombre,
                apellido: f.apellido,
                celular: f.celular,
            })
            .collect())
    }
```

Importar `ClienteSugerido` donde haga falta (`application/src/lib.rs` si reexporta por nombre). En el mock de `application/tests/agenda.rs`, agregar el campo `buscados: Mutex<Vec<(String, String)>>` (con `Mutex::default()`) y:

```rust
    async fn buscar_clientes(
        &self,
        _: &Miembro,
        texto: &str,
        digitos: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorRepositorio> {
        self.buscados
            .lock()
            .unwrap()
            .push((texto.to_owned(), digitos.to_owned()));
        Ok(vec![ClienteSugerido {
            id: Uuid::from_u128(400),
            nombre: "Camila".into(),
            apellido: "Rojas".into(),
            celular: "+573000000000".into(),
        }])
    }
```

- [ ] **Step 4:** `cargo test -p infrastructure --test buscar_clientes -- --nocapture`. Esperado: pasan y se ven los dos tiempos. Si alguno pasa de 300 ms, parar.
- [ ] **Step 5:** commit `feat: consulta para buscar un cliente al agendar`.

---

### Task 2: Quién puede buscar y la ruta

**Files:**
- Modify: `backend/crates/application/src/agendar.rs`
- Modify: `backend/crates/api/src/agenda.rs`, `lib.rs`, `openapi.rs`
- Test: `backend/crates/application/tests/agenda.rs`

**Interfaces:**
- Consumes: `RepositorioAgenda::buscar_clientes` (Task 1).
- Produces: `Agenda::buscar_clientes(token, barberia, escrito) -> Result<Vec<ClienteSugerido>, ErrorAcceso>`; `POST /v1/barberias/{id}/clientes/buscar` con `{ "texto": string }` que responde `[{id, nombre, apellido, celular}]` (`ClienteSugeridoRespuesta`).

- [ ] **Step 1: prueba que falla:**

```rust
#[tokio::test]
async fn buscar_clientes_pide_agendar_y_ver_celulares() {
    let barbero = |agendar, ver_celular| {
        con(PermisosBarbero {
            confirmar: false,
            ver_celular,
            agendar,
        })
    };
    for (rol, repo, puede) in [
        (Rol::Dueno, Repo::default(), true),
        (Rol::Barbero, barbero(true, true), true),
        (Rol::Barbero, barbero(true, false), false),
        (Rol::Barbero, barbero(false, true), false),
    ] {
        let (agenda, _) = casos(rol, repo);
        let respuesta = agenda.buscar_clientes("t", B, "cam").await;
        assert_eq!(respuesta.is_ok(), puede, "{rol:?}");
    }
}

#[tokio::test]
async fn se_busca_desde_tres_letras_o_numeros() {
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    for corto in ["", "  ", "ca", "30", "+5 "] {
        assert!(agenda.buscar_clientes("t", B, corto).await.unwrap().is_empty());
    }
    agenda.buscar_clientes("t", B, " Cam ").await.unwrap();
    agenda.buscar_clientes("t", B, "300 111").await.unwrap();
    assert_eq!(
        *repo.buscados.lock().unwrap(),
        [("Cam".into(), String::new()), (String::new(), "300111".into())]
    );
    assert!(agenda.buscar_clientes("t", B, &"a".repeat(81)).await.is_err());
}
```

- [ ] **Step 2:** `cargo test -p application --test agenda buscar`. Esperado: no compila.
- [ ] **Step 3: implementación.** En `agendar.rs`, después de `faltas`:

```rust
    /// Desde 3 letras o 3 números. El barbero necesita además ver celulares.
    pub async fn buscar_clientes(
        &self,
        token: &str,
        barberia: Uuid,
        escrito: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        if !self.quien_agenda(&m).await?.permisos.ver_celular {
            return Err(ErrorAcceso::SinPermiso);
        }
        let escrito = escrito.trim();
        if escrito.chars().count() > 80 {
            return Err(ErrorAcceso::DatoNoValido("buscar"));
        }
        // Con letras se busca un nombre; si no, un pedazo de celular.
        let (texto, digitos) = if escrito.chars().any(char::is_alphabetic) {
            (escrito, String::new())
        } else {
            ("", escrito.chars().filter(char::is_ascii_digit).collect())
        };
        if texto.chars().count().max(digitos.len()) < 3 {
            return Ok(Vec::new());
        }
        Ok(self.repositorio.buscar_clientes(&m, texto, &digitos).await?)
    }
```

En `api/src/agenda.rs`, junto a `faltas`:

```rust
#[derive(Deserialize, ToSchema)]
pub struct BuscarClientePeticion {
    texto: String,
}

#[derive(Serialize, ToSchema)]
pub struct ClienteSugeridoRespuesta {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
}

/// Es `POST` para que lo escrito no quede en los registros de acceso.
#[utoipa::path(post, path = "/v1/barberias/{id}/clientes/buscar",
    params(("id" = Uuid, Path)),
    request_body = BuscarClientePeticion,
    responses((status = 200, body = Vec<ClienteSugeridoRespuesta>)))]
pub async fn buscar_clientes(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<BuscarClientePeticion>,
) -> Result<Json<Vec<ClienteSugeridoRespuesta>>, ErrorApi> {
    let lista = casos.buscar_clientes(&token, id, &p.texto).await?;
    Ok(Json(
        lista
            .into_iter()
            .map(|c| ClienteSugeridoRespuesta {
                id: c.id,
                nombre: c.nombre,
                apellido: c.apellido,
                celular: c.celular,
            })
            .collect(),
    ))
}
```

En `lib.rs`, junto a la ruta de inasistencias:

```rust
        .route(
            "/v1/barberias/{id}/clientes/buscar",
            post(agenda::buscar_clientes),
        )
```

En `openapi.rs`, agregar `agenda::buscar_clientes,` junto a `agenda::faltas,`.

- [ ] **Step 4:** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`, `npm run api:tipos` en `web/`, y en `backend/`: `cargo fmt --all`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`.
- [ ] **Step 5:** commit `feat: ruta para buscar clientes al agendar`.

---

### Task 3: Las sugerencias en el formulario

**Files:**
- Create: `web/src/features/agenda/useSugeridos.ts`, `Sugeridos.tsx`
- Modify: `web/src/api/tipos.ts`, `web/src/features/agenda/FormCita.tsx`
- Test: `web/src/features/agenda/FormCita.test.tsx`

**Interfaces:**
- Consumes: la ruta de la Task 2.
- Produces: `useSugeridos(barberia: string, texto: string): ClienteSugerido[]` (con texto vacío no pide) y `<Sugeridos lista elegir />`.

- [ ] **Step 1: pruebas que fallan.** En `FormCita.test.tsx`, cambiar el filtro de `enviados` a `!url.endsWith('/inasistencias') && !url.endsWith('/buscar')` y agregar:

```tsx
const CAMILA = { id: 'x1', nombre: 'Camila', apellido: 'Rojas', celular: '+573001112233' };
const BUSCAR = 'POST /v1/barberias/1/clientes/buscar';

test('al tocar un cliente sugerido se llenan sus datos', async () => {
  const falsa = api('dueno', {
    [BUSCAR]: [200, [CAMILA]],
    'POST /v1/barberias/1/citas': [200, {}],
  });
  abrir();
  await llenar();
  escribir('Nombre', 'cami');
  fireEvent.click(await screen.findByRole('button', { name: /Camila Rojas.*300 111 2233/ }));
  expect(screen.queryByRole('button', { name: /Camila Rojas.*300/ })).toBeNull();
  guardar();

  await screen.findByText('Cita agendada');
  expect(enviados(falsa)[0].cuerpo).toMatchObject({
    nombre: 'Camila',
    apellido: 'Rojas',
    celular: '3001112233',
    autoriza: true,
  });
});

test('cambiar el celular del cliente elegido pide autorizar de nuevo', async () => {
  api('dueno', { [BUSCAR]: [200, [CAMILA]] });
  abrir();
  await llenar();
  escribir(/^Celular/, '300');
  fireEvent.click(await screen.findByRole('button', { name: /Camila Rojas/ }));
  const autoriza = screen.getByLabelText<HTMLInputElement>('El cliente autoriza guardar sus datos');
  expect(autoriza.checked).toBe(true);
  escribir(/^Celular/, '3001112234');
  expect(autoriza.checked).toBe(false);
});

test('quien no ve celulares no busca', async () => {
  const falsa = api('barbero', { [BUSCAR]: [200, [CAMILA]] });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });
  escribir('Nombre', 'cami');
  await new Promise((listo) => setTimeout(listo, 450));
  expect(falsa.mock.calls.filter(([url]) => url.endsWith('/buscar'))).toEqual([]);
});
```

- [ ] **Step 2:** `npx vitest run src/features/agenda/FormCita.test.tsx`. Esperado: fallan las dos primeras.
- [ ] **Step 3: implementación.**

`api/tipos.ts`: `export type ClienteSugerido = Esquemas['ClienteSugeridoRespuesta'];`

`useSugeridos.ts`:

```ts
import { useEffect, useState } from 'react';
import { pedir } from '../../api/cliente';
import type { ClienteSugerido } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';

const ESPERA = 300;

/** Los clientes que coinciden con lo escrito. Sin texto, sin señal o si falla, ninguno. */
export function useSugeridos(barberia: string, escrito: string): ClienteSugerido[] {
  const { auth } = useSesion();
  const texto = escrito.trim();
  const [visto, setVisto] = useState<{ texto: string; lista: ClienteSugerido[] }>({
    texto: '',
    lista: [],
  });

  useEffect(() => {
    if (texto.length < 3 || !navigator.onLine) return;
    let vigente = true;
    const reloj = setTimeout(() => {
      auth
        .token()
        .then((token) =>
          pedir<ClienteSugerido[]>(`/barberias/${barberia}/clientes/buscar`, token, {
            metodo: 'POST',
            cuerpo: { texto },
            espera: 8000,
          }),
        )
        .then(
          (lista) => {
            if (vigente) setVisto({ texto, lista });
          },
          () => {},
        );
    }, ESPERA);
    return () => {
      vigente = false;
      clearTimeout(reloj);
    };
  }, [auth, barberia, texto]);

  return visto.texto === texto ? visto.lista : [];
}
```

`Sugeridos.tsx`:

```tsx
import type { ClienteSugerido } from '../../api/tipos';
import { celularLegible } from './textos';

export function Sugeridos({
  lista,
  elegir,
}: {
  lista: ClienteSugerido[];
  elegir: (c: ClienteSugerido) => void;
}) {
  if (!lista.length) return null;
  return (
    <ul aria-label="Clientes registrados" className="tarjeta -mt-3 divide-y divide-superficie-2">
      {lista.map((c) => (
        <li key={c.id}>
          <button
            type="button"
            onClick={() => elegir(c)}
            className="flex min-h-11 w-full cursor-pointer flex-wrap items-center justify-between gap-x-3 px-4 py-2 text-left"
          >
            <b className="break-words">
              {c.nombre} {c.apellido}
            </b>
            <span className="text-sm whitespace-nowrap text-suave tabular-nums">
              {celularLegible(c.celular)}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
```

En `FormCita.tsx`, junto a `useFaltas`:

```tsx
  // En qué campo se está escribiendo para buscar, y si los datos vienen de un cliente elegido.
  const [buscando, setBuscando] = useState<'nombre' | 'celular' | null>(null);
  const [elegido, setElegido] = useState(false);
  const puedeBuscar = !original && dia.permisos.ver_celular;
  const sugeridos = useSugeridos(
    barberia.id,
    puedeBuscar && buscando ? f[buscando] : '',
  );

  function elegirCliente(c: ClienteSugerido) {
    cambiar({
      nombre: c.nombre,
      apellido: c.apellido,
      celular: c.celular.replace(/^\+57(?=\d{10}$)/, ''),
      autoriza: true,
    });
    setBuscando(null);
    setElegido(true);
  }
```

En el formulario, el campo «Nombre» usa:

```tsx
                cambiar={(nombre) => {
                  setBuscando('nombre');
                  cambiar({ nombre });
                }}
```

justo después de la cuadrícula de nombre y apellido:

```tsx
            {buscando === 'nombre' && <Sugeridos lista={sugeridos} elegir={elegirCliente} />}
```

el campo «Celular»:

```tsx
              cambiar={(celular) => {
                setBuscando('celular');
                // Otro número no trae la autorización del cliente elegido.
                cambiar({ celular, ...(elegido && { autoriza: false }) });
                setElegido(false);
              }}
```

y justo después de él:

```tsx
            {buscando === 'celular' && <Sugeridos lista={sugeridos} elegir={elegirCliente} />}
```

- [ ] **Step 4:** `npm run lint`, `npm test`, `npm run build` en `web/`.
- [ ] **Step 5:** commit `feat: sugerir los clientes registrados al agendar`.

---

### Task 4: Comprobación y pendientes

- [ ] **Step 1:** `npx playwright test e2e/pantallas.spec.ts` en `web/`.
- [ ] **Step 2:** prueba en Chrome local: buscar por nombre sin tildes y por celular, tocar una sugerencia y guardar; ver la lista a 360 px.
- [ ] **Step 3:** en `docs/superpowers/pendientes.md`, anotar con origen «spec 24»: sugerir el servicio que suele pedir; buscar sin conexión; probar en celular.
- [ ] **Step 4:** commit `docs: pendientes del spec 24`.

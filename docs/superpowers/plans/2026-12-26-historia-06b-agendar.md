# Plan: agenda del equipo, tanda 2, entrega 1 (crear y reprogramar)

> **Para quien ejecute:** usar `superpowers:executing-plans`, tarea por tarea, con TDD y un commit por tarea. Las casillas (`- [ ]`) marcan el avance.

**Objetivo:** el dueño, y el barbero con permiso, crean y reprograman citas desde el panel.

**Arquitectura:** igual que la tanda 1: reglas en `domain`, casos de uso en `application`, PostgreSQL con RLS en `infrastructure`, rutas en `api`, pantallas en `web/src/features/agenda`.

**Fuentes:** [spec 07d, tanda 2](../specs/2026-12-26-07d-agendar-mover-design.md) y prototipo aprobado `docs/prototipos/07d/agendar.html`, que manda en textos y aspecto.

**No entra (entrega 2, con su plan):** citas afectadas por un permiso, el botón «Pasar a otro barbero», la badge «En permiso» y `GET .../permisos/{permiso}/citas`. El dueño sí puede cambiar de barbero desde «Reprogramar».

**Rama:** `feature/agendar`, creada desde `feature/spec-agendar` (ya tiene `develop` y este plan).

## Restricciones globales

- Sin desplazamiento horizontal de 320 px en adelante, también en horizontal y con letra grande; controles de 44 px como mínimo. **Cada pantalla nueva se agrega a `web/e2e/pantallas.spec.ts` en la misma tarea que la crea.**
- Sin emojis: solo iconos `lucide-react` y badges.
- El servidor comprueba cada permiso, el horario y los cruces. Precio y duración salen del catálogo, nunca del navegador.
- Sin permiso de celular, el número no sale del servidor.
- Ni la auditoría, ni los registros, ni la señal llevan datos personales.
- Crear y reprogramar llevan `Idempotency-Key`.
- Antes de cada commit, en `backend/`: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; en `web/`: `npm run lint`, `npm test`, `npm run build`. Prettier solo en los archivos tocados: `--single-quote --print-width 100`.
- La base local escucha en el puerto 5433. Después de agregar una migración: `sqlx migrate run` y `touch` a las pruebas (las migraciones se incrustan al compilar).

---

## Tarea 1: el permiso «Agendar y mover sus citas», de punta a punta

**Archivos:** crear `backend/migrations/0007_agendar.sql`; modificar `domain/src/cita.rs`, `application/src/agenda.rs`, `infrastructure/src/postgres/agenda.rs`, `api/src/agenda.rs`, sus pruebas, `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/features/equipo/PermisosBarbero.tsx` y su prueba, `web/e2e/datos.ts`.

```sql
ALTER TABLE membresia ADD COLUMN puede_agendar boolean NOT NULL DEFAULT false;
GRANT UPDATE (puede_agendar) ON membresia TO parce_app;
```

**Produce:** `PermisosBarbero { confirmar: bool, ver_celular: bool, agendar: bool }` (los tres `false` por defecto); `PermisosDato` con `agendar`; para el dueño, `agendar: true`.

- [x] Pruebas primero: en `application/tests/agenda.rs`, el dueño recibe `agendar: true` en `dia` y el barbero lo que tenga guardado; en `api/tests/agenda.rs`, `PUT .../permisos` con `agendar: true` se lee de vuelta; en `PermisosBarbero.test.tsx`, el tercer interruptor envía `{confirmar, ver_celular, agendar}`. Verlas fallar.
- [x] Implementar. En el adaptador, `yo`, `permisos_de` y `guardar_permisos` leen y escriben `puede_agendar`. En las pruebas de `domain/src/cita.rs`, `SIN` y `CON` ganan `agendar: false`. En la web, agregar a `OPCIONES`: `['agendar', 'Agendar y mover sus citas', 'Solo en su propia agenda.']`.
- [x] `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; `npm run api:tipos`; ver pasar.
- [x] Commit `feat: agregar el permiso de agendar del barbero`.

## Tarea 2: reglas de fecha y hora, y esquema

**Archivos:** crear `domain/src/agendar.rs` y `infrastructure/tests/esquema_agendar.rs`; modificar `domain/src/lib.rs`, `migrations/0007_agendar.sql`.

**Produce (`domain`):**

```rust
pub const DIAS_AGENDA: i32 = 365;
/// De hoy a 365 días.
pub fn fecha_agendable(hoy: Fecha, fecha: Fecha) -> bool;
/// Múltiplo de 5 y la cita termina el mismo día (inicio + duración <= 1440).
pub fn hora_agendable(inicio: u16, duracion: u16) -> bool;
/// La cita cabe entera en uno de los turnos (sin descanso ni permisos aprobados).
pub fn en_horario(turnos: &[(u16, u16)], inicio: u16, duracion: u16) -> bool;
```

- [x] Pruebas de los límites (ayer, hoy, +365, +366; 9:03; 23:40 + 30; justo al final de un turno; atravesando el descanso). Verlas fallar, implementar, ver pasar.

Agregar a la migración:

```sql
ALTER TABLE cliente DROP CONSTRAINT cliente_apellido_check,
  ADD CONSTRAINT cliente_apellido_check CHECK (char_length(apellido) <= 80);
ALTER TABLE cita DROP CONSTRAINT cita_apellido_check,
  ADD CONSTRAINT cita_apellido_check CHECK (char_length(apellido) <= 80);
ALTER TABLE cita
  ALTER COLUMN cliente_id DROP NOT NULL,
  ALTER COLUMN autorizada_en DROP NOT NULL,
  ALTER COLUMN autorizacion_version DROP NOT NULL,
  ADD COLUMN autorizada_por uuid REFERENCES usuario (id),
  ADD CONSTRAINT cita_cliente_autorizado CHECK (
    cliente_id IS NULL OR (autorizada_en IS NOT NULL AND autorizacion_version IS NOT NULL));

GRANT INSERT ON cita TO parce_app;
GRANT UPDATE (barbero_id, servicio_id, periodo, precio, duracion_min) ON cita TO parce_app;
CREATE POLICY equipo_crear ON cita FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id) AND estado = 'confirmada');

-- El barbero no ve la ficha de un cliente hasta que exista su cita, así que no puede
-- buscarla por celular. Esto la busca o la crea en la barbería de la sesión, sin tocarla.
CREATE FUNCTION ficha_de_celular(p_nombre text, p_apellido text, p_celular text)
RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE ficha uuid;
BEGIN
  INSERT INTO cliente (barberia_id, nombre, apellido, celular)
  VALUES (ctx_barberia(), p_nombre, p_apellido, p_celular)
  ON CONFLICT (barberia_id, celular) DO NOTHING;
  SELECT id INTO ficha FROM cliente
  WHERE barberia_id = ctx_barberia() AND celular = p_celular;
  RETURN ficha;
END $$;
REVOKE ALL ON FUNCTION ficha_de_celular(text, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION ficha_de_celular(text, text, text) TO parce_app;
```

- [x] Pruebas con `parce_app` (patrón de `esquema_agenda.rs`), verlas fallar: el barbero inserta en su agenda y no en la ajena; nadie inserta en otra barbería ni con estado distinto de `confirmada`; una cita cruzada falla con `23P01`; se admite cita sin cliente y con apellido vacío; no se admite cliente sin autorización; `ficha_de_celular` no modifica una ficha existente; `parce_publico` no puede ejecutarla.
- [x] `sqlx migrate run`, `touch`, ver pasar. Commit `feat: agregar el esquema para agendar`.

## Tarea 3: casos de uso y adaptador

**Archivos:** crear `application/src/agendar.rs` (otro `impl Agenda`; `Actor`, `actor`, `suya` y los campos de `Agenda` pasan a `pub(crate)`); modificar `puertos_agenda.rs`, `lib.rs`, `tests/agenda.rs`, `infrastructure/src/postgres/agenda.rs`, `tests/agenda.rs`.

**Produce:**

```rust
/// Lo que se escoge en el formulario.
pub struct Turno {
    pub barbero: Uuid, pub servicio: Uuid, pub fecha: Fecha, pub minuto: u16,
    /// La persona vio la advertencia de horario y siguió.
    pub fuera_de_horario: bool,
}
pub struct PedidoCita {
    pub clave: Uuid, pub turno: Turno,
    pub nombre: String, pub apellido: String, pub celular: String,
    pub autoriza: bool, pub nota: String,
}
/// Lo que la pantalla mostraba de la cita.
pub struct Visto { pub estado: EstadoCita, pub barbero: Uuid, pub fecha: Fecha, pub minuto: u16 }
pub struct PedidoMover { pub clave: Uuid, pub cita: Uuid, pub turno: Turno, pub visto: Visto }

/// Lo que se guarda, ya validado.
pub struct NuevaCitaPanel {
    pub clave: Uuid, pub barbero: Uuid, pub servicio: Uuid, pub fecha: Fecha, pub minuto: u16,
    pub duracion_min: u16, pub precio: i64,
    pub nombre: String, pub apellido: String, pub celular: Option<String>, pub nota: String,
}
pub struct Movida {
    pub clave: Uuid, pub cita: Uuid, pub barbero: Uuid, pub servicio: Uuid,
    pub fecha: Fecha, pub minuto: u16, pub duracion_min: u16, pub precio: i64, pub visto: Visto,
}
pub enum Alta { Creada(Uuid), FranjaOcupada }

// RepositorioAgenda gana:
/// (duración, precio) si el barbero está activo y hace ese servicio activo.
async fn oferta(&self, m: &Miembro, barbero: Uuid, servicio: Uuid) -> Result<Option<(u16, i64)>, ErrorRepositorio>;
async fn por_clave(&self, m: &Miembro, clave: Uuid) -> Result<Option<CitaAgenda>, ErrorRepositorio>;
async fn crear(&self, m: &Miembro, nueva: &NuevaCitaPanel) -> Result<Alta, ErrorRepositorio>;
async fn mover(&self, m: &Miembro, movida: &Movida) -> Result<Resultado, ErrorRepositorio>;

impl Agenda {
    pub async fn crear(&self, token: &str, barberia: Uuid, p: PedidoCita) -> Result<CitaAgenda, ErrorAcceso>;
    pub async fn mover(&self, token: &str, barberia: Uuid, p: PedidoMover) -> Result<CitaAgenda, ErrorAcceso>;
}
```

`CitaAgenda` gana `servicio_id: Uuid`.

**`crear`, en este orden:**
1. `actor`; sin `agendar` → `SinPermiso`; barbero que no es el suyo → `SinPermiso`.
2. `por_clave`: si ya existe, devolverla (sin celular según permiso).
3. `fecha_agendable(m.hoy, fecha)` si no → `DatoNoValido("fecha")`.
4. `nombre_valido(nombre)` → `"nombre"`; apellido vacío tras recortar es válido, si no `nombre_valido` → `"apellido"`; `nota_valida` → `"nota"`; celular vacío → `None`, si no `leer_celular` → `"celular"`; con celular y sin `autoriza` → `"autorizacion"`.
5. `oferta` → si `None`, `DatoNoValido("servicio")`.
6. `hora_agendable` si no → `"hora"`.
7. Turnos del barbero ese día (`columnas`); si `!en_horario` y `!fuera_de_horario` → `FueraDeHorario`.
8. `repositorio.crear`; `FranjaOcupada` → error; avisar la señal; devolver la cita con `suya` + `mostrar`.

**`mover`:**
1. `actor`; sin `agendar` → `SinPermiso`. `suya(cita)` (ajena → `NoEncontrada`). Barbero de destino distinto del suyo → `SinPermiso`.
2. `visto.estado` distinto de `Reservada` o `Confirmada` → `CitaCambio`.
3. `fecha_agendable`.
4. Duración y precio: si el servicio no cambia, los de la cita; si cambia, los de `oferta`. Si cambia el servicio **o** el barbero, `oferta` tiene que existir (`"servicio"`).
5. `hora_agendable` y horario, como en `crear`.
6. `repositorio.mover`; `CambioAntes` → `CitaCambio`; `FranjaOcupada`; `Hecho` y `Repetido` avisan y devuelven la cita. La comparación con lo visto la hace solo el repositorio, para que un reintento no falle.

**Adaptador:**
- `crear`, en una transacción de `abrir`: con celular, `SELECT ficha_de_celular($1,$2,$3)`; `INSERT INTO cita (..., estado, clave, autorizada_en, autorizacion_version, autorizada_por) ... 'confirmada'`. Con celular: `now()`, `'panel-1'`, `m.usuario_id`; sin celular los tres van `NULL` (hay que pasarlos, porque `autorizada_en` tiene valor por defecto). `periodo` se arma como en `publico.rs`, con la zona leída de `barberia`. `23P01` o `40P01` → `FranjaOcupada`; `23505` (misma clave a la vez) → `Creada` con el id de `por_clave`. Cerrar con `cerrar(tx, m, "cita_creada", id)`.
- `mover`: `INSERT INTO operacion ... ON CONFLICT DO NOTHING` (sin fila → `Repetido`); `UPDATE cita SET barbero_id, servicio_id, periodo, precio, duracion_min WHERE barberia_id AND id AND estado = visto AND barbero_id = visto AND lower(periodo) = (visto.fecha + visto.minuto) AT TIME ZONE zona` (sin fila → `CambioAntes`, sin guardar la operación); `23P01` → `FranjaOcupada`; `cerrar(..., "cita_movida", ...)`.

- [x] Pruebas con repositorio en memoria, verlas fallar: cada paso de las dos listas, con su error; el celular no vuelve sin `ver_celular`; repetir `crear` no duplica.
- [x] Pruebas del adaptador, verlas fallar: dos altas simultáneas a la misma hora, entra una; la misma clave dos veces, una cita; sin celular no se crea cliente; mover con un `visto` viejo → `CambioAntes`; mover a una hora ocupada → `FranjaOcupada` y la clave queda libre; el barbero con permiso crea para un celular que ya es cliente de otro barbero.
- [x] Implementar, ver pasar, `cargo llvm-cov -p domain --fail-under-lines 90`. Commit `feat: agregar casos de uso para agendar y mover`.

## Tarea 4: rutas

**Archivos:** modificar `api/src/{agenda.rs,lib.rs,openapi.rs}`, `api/tests/{agenda.rs,rutas.rs}`, `application/src/puertos_agenda.rs`, `infrastructure/src/postgres/agenda.rs`, `backend/openapi.json`, `web/src/api/{esquema.d.ts,tipos.ts}`.

| Ruta | Cuerpo |
|---|---|
| `POST /v1/barberias/{id}/citas` | `{barbero_id, servicio_id, fecha, hora, fuera_de_horario, nombre, apellido, celular, autoriza, nota}` |
| `PUT /v1/barberias/{id}/citas/{cita}` | `{barbero_id, servicio_id, fecha, hora, fuera_de_horario, visto: {estado, barbero_id, fecha, hora}}` |

Las dos usan `Clave` y `Cuerpo` y responden `CitaAgendaRespuesta` (con `servicio_id`). `fecha` `AAAA-MM-DD` mal escrita → `dato_no_valido` `"fecha"`; `hora` con `leer_hora` → `"hora"`. `apellido`, `celular`, `nota`, `autoriza` y `fuera_de_horario` llevan `#[serde(default)]`.

`Columna` y `ColumnaRespuesta` ganan, para decir por qué una hora queda por fuera:
- `descanso: Option<TurnoDato>`, de la jornada de ese día;
- `permisos: Vec<TurnoDato>`, los aprobados de ese día (todo el día = `00:00` a `24:00`).

- [x] Pruebas de punta a punta (patrón de `api/tests/agenda.rs`), verlas fallar: crear y verla en la agenda; fuera del horario → 422 `fuera_de_horario` y con la marca → 200; cruzada → 409 `franja_ocupada`; sin `Idempotency-Key` → `dato_no_valido`; reprogramar; `visto` viejo → 409 `cita_cambio`; barbero sin permiso → 403; sin `ver_celular` la respuesta no trae el número. Agregar las dos rutas a `rutas.rs`.
- [x] Implementar; actualizar contrato y tipos; ver pasar. Commit `feat: exponer las rutas para agendar y mover`.

## Tarea 5: cálculos del formulario en la web

**Archivos:** crear `web/src/features/agenda/agendar.ts` y `agendar.test.ts`.

**Produce** (minutos desde la medianoche; `minutos` y `textoHora` ya están en `textos.ts`):

```ts
/** Inicios libres donde cabe el servicio, separados al menos 30 min. `sin` es la cita que se mueve. */
export function horasSugeridas(
  barbero: ColumnaAgenda, citas: CitaAgenda[], duracion: number, desde: number, sin?: string,
): number[];

export type Problema = { grave: string } | { aviso: string } | null;
export function problema(
  barbero: ColumnaAgenda, citas: CitaAgenda[], inicio: number, duracion: number, sin?: string,
): Problema;
```

Las citas canceladas no ocupan. `horasSugeridas` recorre de 5 en 5 desde `desde`. `problema`, en orden:
1. `inicio % 5` → grave «La hora va de 5 en 5 minutos.»
2. Cruce → grave «Se cruza con {nombre}, {desde} a {hasta}»
3. Permiso → aviso «{barbero} tiene permiso de {desde} a {hasta}.» (todo el día: «{barbero} tiene permiso ese día.»)
4. Descanso → aviso «Cae en el descanso de {barbero}, {desde} a {hasta}.»
5. Fuera de todo turno → aviso «Queda fuera del horario de {barbero}, {desde} a {hasta}.» (sin turnos: «{barbero} no trabaja este día.»)

Las horas se escriben con `hora12`, sin punto doble al final.

- [x] Una prueba por cada caso y por los bordes (cita que termina justo donde empieza otra; `sin` libera su propia hora). Verlas fallar, implementar, ver pasar. Commit `feat: calcular las horas libres al agendar`.

## Tarea 6: crear una cita desde la web

**Archivos:** crear `web/src/features/agenda/{FormCita,Boleta}.tsx` y `FormCita.test.tsx`; modificar `App.tsx`, `Agenda.tsx`, `Columna.tsx`, `componentes/Mensaje.tsx`, `e2e/{datos.ts,pantallas.spec.ts}`.

- Ruta `/b/:slug/citas/nueva?fecha=&barbero=&hora=`, protegida y dentro de `ConMarca`, sin menú inferior. Sin permiso `agendar`, vuelve al panel.
- Carga `GET /servicios`, `GET /barberos` (quién hace qué; el barbero solo recibe su ficha) y `GET /agenda?fecha=` del día elegido (turnos y citas). Solo ofrece servicios activos y barberos activos que hacen el servicio; al barbero no se le muestra el selector.
- Campos, textos, orden y validaciones del prototipo. Horas: «Ahora» (hoy, múltiplo de 5 anterior), las sugeridas (8 y «Ver N horas más») y «Otra hora» (`type="time" step="300"`).
- `Boleta`: pie fijo con la banca del color del barbero, el resumen, el problema y el botón «Agendar cita» o «Agendar de todas formas». Con altura menor de 500 px deja de ser fijo. Desde 900 px el formulario va en dos columnas.
- Envío con `useEnvio` y una clave por contenido: `Map<string, string>` con el `JSON.stringify` del cuerpo como llave, para que un reintento la repita y un cambio use otra.
- Al guardar: `navigate` a `/b/{slug}/panel?fecha=` con `state: { aviso: 'Cita agendada' }`; la agenda lo muestra en `Tostada`.
- `franja_ocupada` aquí dice «Alguien acaba de tomar esa hora. Elige otra.» y vuelve a pedir la agenda del día (el texto de `Mensaje` sobre reactivar no cambia). Agregar a `CAMPOS`: `hora: 'Revisa la hora: va de 5 en 5 minutos.'`.
- Entradas: botón «Nueva cita» fijo sobre el menú y huecos «Libre» como botones (solo con permiso, de hoy en adelante y si el hueco no ha terminado; hoy, desde la hora actual).

- [x] Pruebas (patrón `montar`/`apiFalsa`), verlas fallar: el barbero sin permiso no ve «Nueva cita» ni huecos tocables; desde un hueco llegan barbero y hora; el envío lleva cuerpo y clave; reintentar repite la clave y cambiar la hora no; celular sin autorización no envía; fuera de horario envía `fuera_de_horario: true` con el botón «Agendar de todas formas»; `franja_ocupada` muestra su texto.
- [x] Implementar. En `pantallas.spec.ts`: formulario vacío, desde un hueco y con error, como dueño y como barbero.
- [x] Capturas a 320 y 360 px, claro y oscuro, frente al prototipo. Commit `feat: agregar la pantalla de nueva cita`.

## Tarea 7: reprogramar desde la web

**Archivos:** modificar `FormCita.tsx`, `HojaCita.tsx`, `Agenda.tsx`, `mensajes.ts` y sus pruebas, `App.tsx`, `e2e/`.

- Ruta `/b/:slug/citas/:cid?fecha=`: toma la cita de la agenda de ese día. Si no está, «Esta cita ya cambió» y enlace a la agenda.
- Botón «Reprogramar» en la hoja de citas `reservada` o `confirmada`, con permiso `agendar`.
- El formulario llega lleno; los datos del cliente solo se leen. Se envía `visto` con los valores cargados. Botón «Guardar cambio» o «Mover de todas formas».
- `cita_cambio`: se dice «Esta cita cambió mientras la editabas. Así quedó; revisa y vuelve a guardar.» y se recarga con los datos nuevos.
- Al guardar: agenda del día nuevo con aviso «Cita reprogramada». Si la respuesta trae celular, hoja «Avísale a {nombre}» con el mensaje, «Avisar el cambio por WhatsApp» y «Ahora no».
- `mensajes.ts`: `mensajeCambio(cita, barberia, hoy)` devuelve el enlace con «Hola {nombre}, tu cita de {servicio} quedó para {hoy | mañana | el lunes 28 de diciembre} a las {hora}. {barbería}», sin punto doble.

- [x] Pruebas, verlas fallar: el botón según estado y permiso; el envío lleva `visto` y clave; `cita_cambio` recarga; sin celular no hay hoja de aviso; el texto de WhatsApp para hoy, mañana y otro día.
- [x] Implementar. En `pantallas.spec.ts`: formulario de reprogramar y hoja de aviso.
- [ ] Recorrido a mano con la API real en el puerto 8081: crear, cruzar, reprogramar como dueño y como barbero. (Pendiente: pide iniciar sesión con una cuenta real.) Commit `feat: agregar la reprogramación de citas`.

## Al terminar

- [x] Marcar este plan y actualizar el estado en `docs/superpowers/specs/2026-12-25-plan-maestro-design.md` si lleva avance.
- [x] Subir `feature/agendar` y dar el enlace para que el usuario abra el pull request hacia `develop`.

**Pendiente antes del piloto (no se programa):** un abogado debe confirmar que la casilla marcada por el equipo basta como prueba de autorización (Ley 1581).

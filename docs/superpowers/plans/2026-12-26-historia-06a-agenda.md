# Plan: agenda del equipo, tanda 1 (ver y atender)

> **Para quien ejecute:** usar `superpowers:executing-plans`, tarea por tarea, con TDD y un commit por tarea. Las casillas (`- [ ]`) marcan el avance.

**Objetivo:** el dueño y el barbero ven las citas del día, las atienden y las ven llegar solas.

**Arquitectura:** igual que el resto: reglas en `domain`, casos de uso en `application/agenda.rs`, PostgreSQL con RLS en `infrastructure`, rutas en `api`, pantallas en `web/src/features/agenda`. La actualización sola usa una señal en Firestore (ADR 009).

**Fuentes:** [spec 07d](../specs/2026-12-26-07d-agenda-design.md) y prototipo aprobado `docs/prototipos/07d/agenda.html`, que manda en textos y aspecto.

## Restricciones globales

- Sin desplazamiento horizontal de 320 px en adelante, también en horizontal y con letra grande; controles de 44 px como mínimo. **Cada pantalla nueva se agrega a `web/e2e/pantallas.spec.ts` en la misma tarea que la crea.**
- El menú inferior y las hojas respetan `env(safe-area-inset-bottom)`.
- Sin emojis: solo iconos `lucide-react` y badges.
- El servidor comprueba cada permiso. Sin permiso de celular, el número no sale del servidor.
- Ni la auditoría, ni los registros, ni la señal llevan datos personales.
- Cada cambio de estado lleva `Idempotency-Key`.
- Antes de cada commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; en `web/`: `npm run lint`, `npm test`, `npm run build`. Prettier: `--single-quote --print-width 100`.
- Columnas por barbero desde 900 px; antes, pestañas.

---

## Tarea 1: todas las pantallas actuales en cualquier tamaño

- [x] `web/e2e/vitrina.html` y `vitrina.tsx` (la app con sesión de mentira, solo en desarrollo), `e2e/datos.ts` (API de mentira con datos largos) y `e2e/pantallas.spec.ts` (6 tamaños, letra 16 y 20).
- [x] Corregido lo que encontró: nombre largo en los encabezados, selector de color a 320 px y detalle de administración.

## Tarea 2: reglas en el dominio

**Archivos:** crear `backend/crates/domain/src/cita.rs`; modificar `lib.rs`.

**Produce:**

```rust
pub enum EstadoCita { Reservada, Confirmada, Completada, NoAsistio, Cancelada }   // codigo() / desde_codigo()
pub struct PermisosBarbero { pub confirmar: bool, pub ver_celular: bool }          // Default: ambos false
pub enum Cambio { Permitido, SinPermiso, NoValido }

/// Fecha y minuto de la cita y de ahora, en la zona de la barbería.
pub struct Momento { pub cita: (Fecha, u16), pub ahora: (Fecha, u16) }

pub fn cambiar_cita(
    desde: EstadoCita, hacia: EstadoCita, momento: &Momento,
    rol: Rol, permisos: PermisosBarbero,
) -> Cambio
```

Reglas (spec §3 y §4); que la cita sea del barbero lo comprueba el caso de uso:

| desde → hacia | Válido si | Barbero necesita |
|---|---|---|
| Reservada → Confirmada | siempre | `confirmar` |
| Reservada o Confirmada → Cancelada | siempre | `confirmar` |
| Reservada o Confirmada → Completada o NoAsistio | `ahora >= cita` | nada |
| Cancelada → Confirmada | siempre (la base comprueba la hora libre) | `confirmar` |
| Completada o NoAsistio → Confirmada | `ahora.0 == cita.0` | nada |
| cualquier otra | `NoValido` | |

- [ ] Prueba que recorre los 25 pares de estados × {dueño, barbero sin permiso, barbero con `confirmar`} × {antes de la hora, después, día siguiente} contra la tabla. Verla fallar.
- [ ] Implementar y ver pasar. `cargo llvm-cov -p domain --fail-under-lines 90`.
- [ ] Commit `feat: agregar reglas de estados y permisos de la cita`.

## Tarea 3: base de datos

**Archivos:** crear `backend/migrations/0006_agenda.sql` y `crates/infrastructure/tests/esquema_agenda.rs`.

```sql
ALTER TABLE membresia
  ADD COLUMN puede_confirmar boolean NOT NULL DEFAULT false,
  ADD COLUMN puede_ver_celular boolean NOT NULL DEFAULT false;
GRANT UPDATE (puede_confirmar, puede_ver_celular) ON membresia TO parce_app;
CREATE POLICY membresia_dueno_permisos ON membresia FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero')
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero');

ALTER TABLE barberia ADD COLUMN senal uuid NOT NULL DEFAULT gen_random_uuid();
GRANT SELECT (senal) ON barberia TO parce_publico;

ALTER TABLE cita ADD COLUMN cancelada_por text CHECK (cancelada_por IN ('dueno', 'barbero'));

-- El barbero solo alcanza lo suyo, aunque la API se equivoque.
CREATE FUNCTION ctx_atiende(uuid) RETURNS boolean LANGUAGE sql STABLE RETURN
  ctx_dueno() OR EXISTS (
    SELECT 1 FROM barbero b JOIN membresia m ON m.id = b.membresia_id
    WHERE b.id = $1 AND m.usuario_id = ctx_usuario());

GRANT SELECT, UPDATE (estado, cancelada_por) ON cita TO parce_app;
GRANT SELECT ON cliente TO parce_app;
CREATE POLICY equipo_ver ON cita FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY equipo_cambiar ON cita FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id))
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY equipo_ver ON cliente FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia());

CREATE TABLE operacion (
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  clave       uuid NOT NULL,
  creada_en   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (barberia_id, clave)
);
ALTER TABLE operacion ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT ON operacion TO parce_app;
CREATE POLICY equipo ON operacion TO parce_app
  USING (barberia_id = ctx_barberia()) WITH CHECK (barberia_id = ctx_barberia());
```

- [ ] Pruebas con el rol `parce_app` (patrón de `esquema_reservas.rs`), verlas fallar: el dueño ve todas las citas de su barbería y ninguna ajena; el barbero solo las suyas y no puede cambiar otra; un barbero no puede cambiar sus propios permisos; `parce_publico` no puede cambiar citas.
- [ ] Migrar (`sqlx migrate run`), `touch` a las pruebas (las migraciones se incrustan al compilar) y ver pasar.
- [ ] Commit `feat: agregar el esquema de la agenda`.

## Tarea 4: casos de uso

**Archivos:** crear `application/src/agenda.rs`, `puertos_agenda.rs`, `tests/agenda.rs`; modificar `lib.rs`, `identidad.rs`.

`Miembro` gana `minuto: u16` (con `Reloj::ahora(zona, 0)`); actualizar quienes lo construyen.

**Produce:**

```rust
pub struct CitaAgenda {
    pub id: Uuid, pub barbero_id: Uuid, pub fecha: Fecha, pub minuto: u16, pub duracion_min: u16,
    pub nombre: String, pub apellido: String, pub servicio: String, pub precio: i64,
    pub nota: String, pub estado: EstadoCita,
    pub celular: Option<String>, pub cancelada_por: Option<Rol>,
}
pub struct Columna { pub id: Uuid, pub nombre: String, pub color: u8, pub turnos: Vec<(u16, u16)> }
pub struct Resumen { pub citas: u32, pub por_confirmar: u32, pub atendidas: u32, pub ingresos: Option<i64> }
pub struct DiaAgenda {
    pub fecha: Fecha, pub hoy: Fecha, pub minuto: u16, pub rol: Rol, pub permisos: PermisosBarbero,
    pub barberos: Vec<Columna>, pub citas: Vec<CitaAgenda>, pub resumen: Resumen,
}

#[async_trait]
pub trait RepositorioAgenda: Send + Sync {
    /// Ficha y permisos de quien pide, si es barbero.
    async fn yo(&self, m: &Miembro) -> Result<Option<(Uuid, PermisosBarbero)>, ErrorRepositorio>;
    async fn columnas(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<Columna>, ErrorRepositorio>;
    async fn citas(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<CitaAgenda>, ErrorRepositorio>;
    async fn solicitudes(&self, m: &Miembro) -> Result<Vec<CitaAgenda>, ErrorRepositorio>;
    async fn cita(&self, m: &Miembro, id: Uuid) -> Result<Option<CitaAgenda>, ErrorRepositorio>;
    async fn cambiar(&self, m: &Miembro, orden: &OrdenCambio) -> Result<Resultado, ErrorRepositorio>;
    async fn permisos_de(&self, m: &Miembro, barbero: Uuid) -> Result<Option<PermisosBarbero>, ErrorRepositorio>;
    async fn guardar_permisos(&self, m: &Miembro, barbero: Uuid, p: PermisosBarbero) -> Result<bool, ErrorRepositorio>;
    async fn senal(&self, m: &Miembro) -> Result<Uuid, ErrorRepositorio>;
}
pub struct OrdenCambio { pub cita: Uuid, pub visto: EstadoCita, pub hacia: EstadoCita, pub clave: Uuid }
pub enum Resultado { Hecho, Repetido, CambioAntes, FranjaOcupada }

impl Agenda {
    pub async fn dia(&self, token: &str, barberia: Uuid, fecha: Option<Fecha>) -> Result<DiaAgenda, ErrorAcceso>;
    pub async fn solicitudes(&self, token: &str, barberia: Uuid) -> Result<Vec<CitaAgenda>, ErrorAcceso>;
    pub async fn cambiar(&self, token: &str, barberia: Uuid, orden: OrdenCambio) -> Result<CitaAgenda, ErrorAcceso>;
    pub async fn permisos(&self, token: &str, barberia: Uuid, barbero: Uuid) -> Result<PermisosBarbero, ErrorAcceso>;
    pub async fn guardar_permisos(&self, token: &str, barberia: Uuid, barbero: Uuid, p: PermisosBarbero) -> Result<PermisosBarbero, ErrorAcceso>;
    pub async fn senal(&self, token: &str, barberia: Uuid) -> Result<Uuid, ErrorAcceso>;
}
```

`ErrorAcceso` gana `CitaCambio` (`cita_cambio`, 409). El caso de uso: filtra columnas y citas a la ficha del barbero; borra `celular` sin permiso; calcula el resumen (ingresos solo para el dueño, suma de `Completada`; citas no cuenta `Cancelada`); solicitudes = `Reservada` con `(fecha, minuto) > (hoy, minuto)`, solo dueño o `confirmar`; `cambiar` aplica `cambiar_cita` (`SinPermiso` → 403, `NoValido` → `CitaCambio`) y devuelve la cita como quedó; permisos solo el dueño.

- [ ] Pruebas con repositorio en memoria, verlas fallar: barbero no ve ni cambia citas ajenas (`NoEncontrada`); sin permiso no confirma; sin `ver_celular` el celular llega vacío en `dia`, `solicitudes` y `cambiar`; resumen; `Repetido` devuelve la cita sin error; `CambioAntes` → `CitaCambio`; `FranjaOcupada`; solo el dueño guarda permisos.
- [ ] Implementar y ver pasar. Commit `feat: agregar casos de uso de la agenda`.

## Tarea 5: adaptador y API

**Archivos:** crear `infrastructure/src/postgres/agenda.rs`, `tests/agenda.rs`, `api/src/agenda.rs`, `api/tests/agenda.rs`; modificar `postgres.rs`, `api/src/lib.rs`, `errores.rs`, `openapi.rs`, `main.rs`, `backend/openapi.json`, `web/src/api/{esquema.d.ts,tipos.ts}`.

- Adaptador con `abrir` y `cerrar` de `postgres/catalogo.rs`. `cambiar`, en una transacción: insertar en `operacion` (`ON CONFLICT DO NOTHING`; sin fila → `Repetido`); `UPDATE cita SET estado, cancelada_por WHERE id AND estado = visto` (sin fila → `CambioAntes`, sin guardar la operación); violación de exclusión → `FranjaOcupada`; auditar `cita_<estado>`.
- Las horas se convierten en SQL con `lower(periodo) AT TIME ZONE zona_horaria`.
- `turnos` = jornada del día menos descanso y permisos aprobados; función nueva `domain::turnos(jornadas, permisos, fecha)` junto a `franjas_libres`, con su prueba.
- Rutas: `GET /v1/barberias/{id}/agenda?fecha=`, `GET .../solicitudes`, `POST .../citas/{cita}/estado` con `{estado, estado_visto}` y `Idempotency-Key`, `GET|PUT .../barberos/{bid}/permisos` con `{confirmar, ver_celular}`, `GET .../senal` → `{senal}`. `app()` recibe también `Arc<Agenda>`.
- La respuesta de la agenda usa horas `HH:MM` y omite `celular` e `ingresos` cuando no corresponden.

- [ ] Pruebas del adaptador (incluye dos cambios simultáneos sobre la misma cita: uno gana) y de las rutas de punta a punta (patrón de `api/tests/permisos.rs`), verlas fallar.
- [ ] Implementar; `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; `npm run api:tipos`; ver pasar. Commit `feat: exponer las rutas de la agenda`.

## Tarea 6: agenda en la web

**Archivos:** crear `web/src/features/agenda/{Agenda,Resumen,Columna,HojaCita,textos}.tsx|ts`, `textos.test.ts`, `Agenda.test.tsx`, `web/src/componentes/{Hoja,MenuPanel}.tsx`; modificar `App.tsx`, `features/panel/Panel.tsx` y sus pruebas, `e2e/{datos.ts,pantallas.spec.ts}`.

- Rutas: `/b/:slug/panel` pasa a ser la agenda; `/b/:slug/mas` es el panel actual (sin «La agenda llega en una entrega posterior»). Al dueño con la configuración incompleta, `/panel` le sigue mostrando los pasos.
- `MenuPanel` (Agenda, Solicitudes con badge, Más) en las pantallas del panel; sin Solicitudes para el barbero sin `confirmar`. Sticky abajo, con área segura.
- `ConMarca` deja ensanchar la agenda (`max-w-6xl` desde 900 px).
- `Hoja`: `<dialog>` abajo, `max-height: 92dvh`, desplazamiento interno.
- `textos.ts`: `huecos(turnos, citas)` devuelve los tramos libres de 20 min o más (una cancelada no ocupa y queda en su hora); `acciones(cita, dia, permisos)` devuelve los botones de §3; `tituloDia`.
- `useRecurso` gana recargar sin volver a «cargando», para no parpadear al actualizar.
- Cambiar estado: `useEnvio` con `Idempotency-Key` de `claveNueva()` (moverla a `src/api/clave.ts`); `cita_cambio` avisa «Esta cita ya cambió» y recarga. Mensajes nuevos en `Mensaje.tsx`.

- [ ] Pruebas de `textos` y de la pantalla (patrón `montar`/`apiFalsa`): pinta día, resumen y huecos; barbero sin ingresos; la hoja muestra las acciones según estado y permiso; confirmar envía estado visto y clave; cancelar pide confirmación; verlas fallar.
- [ ] Implementar. Agregar a `pantallas.spec.ts`: agenda (dueño y barbero), la hoja abierta, el diálogo de cancelar y `/mas`.
- [ ] Capturas a 360 px claro y oscuro frente al prototipo. Commit `feat: agregar la agenda del día`.

## Tarea 7: solicitudes, WhatsApp y permisos

**Archivos:** crear `features/agenda/Solicitudes.tsx`, `mensajes.ts` con pruebas, `features/equipo/PermisosBarbero.tsx`; modificar `HojaCita.tsx`, `features/equipo/Acceso.tsx`, `App.tsx`, `e2e/`.

- `/b/:slug/solicitudes` como en el prototipo.
- `mensajes.ts`: los tres textos del spec §5 sobre `enlaceWhatsapp` (moverla de `reserva/textos.ts` a `src/api/whatsapp.ts`); el celular llega en E.164, sin el `+`.
- Cancelada: el dueño (o quien ve el celular) tiene «Avisar que se canceló».
- `PermisosBarbero`: dos interruptores bajo «Acceso», solo con acceso de barbero; guardan al tocar, con aviso «Permiso guardado».

- [ ] Pruebas primero; implementar; agregar ambas pantallas a `pantallas.spec.ts`. Commit `feat: agregar solicitudes, mensajes y permisos del barbero`.

## Tarea 8: reservas que aparecen solas

**Archivos:** crear `infrastructure/src/senal.rs` y `tests/senal.rs`, `web/src/features/agenda/useSenal.ts`, `firebase/firestore.rules`; modificar `application/src/{reservas.rs,agenda.rs,puertos.rs}`, `puertos_reservas.rs`, `postgres/publico.rs`, `api/src/main.rs`, `.env.example`, `README.md`.

- Puerto `SenalDeCambios { async fn avisar(&self, senal: Uuid); }`, sin error: se llama después de guardar una reserva o un cambio de estado. `SinSenal` cuando no hay credencial.
- `SenalFirestore::new(cuenta_json)`: firma un JWT RS256 con `jsonwebtoken` (alcance `https://www.googleapis.com/auth/datastore`), lo cambia por un token en `token_uri` y lo guarda hasta que venza; `documents:commit` sobre `senales/{uuid}` incrementando `version`. Plazo de 2 s; los fallos se registran sin datos y no afectan la reserva.
- Variable `FIREBASE_CUENTA_SERVICIO` (ruta del JSON; vacía = sin señal). El archivo nunca entra al repositorio: agregar `*cuenta-servicio*.json` al `.gitignore`.
- Reglas:

```
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    match /senales/{id} { allow get: if true; allow list, write: if false; }
  }
}
```

- `useSenal(barberia, recargar)`: pide `/senal`, escucha el documento con `onSnapshot` (importación diferida de `firebase/firestore`); además recarga al volver a primer plano. Si escuchar falla, muestra «No se está actualizando sola.» con «Actualizar».

- [ ] Pruebas: adaptador contra un servidor HTTP local (patrón de `tests/turnstile.rs`, con clave RSA generada en la prueba); el caso de uso avisa al reservar y al cambiar, y no avisa si no se guardó; la pantalla recarga cuando cambia la señal (módulo simulado).
- [ ] Implementar. Escribir en el README los pasos de Firebase del usuario: crear Firestore, publicar las reglas, generar la cuenta de servicio. Commit `feat: avisar al panel cuando cambian las citas`.

## Tarea 9: de extremo a extremo y CI

- [ ] `web/e2e/agenda.spec.ts`: un cliente reserva en `/b/e2e` contra la API real y la prueba comprueba, con la sesión de dueño, que la cita sale en la agenda. La identidad de Firebase no se puede fingir contra la API real, así que la cita se comprueba en `api/tests/agenda.rs`: reservar por la ruta pública y leerla por `GET .../agenda`. En el navegador, la agenda se prueba con la API de mentira de `pantallas`.
- [ ] El job `e2e` de CI ya corre `npm run e2e` (incluye `pantallas`); comprobar su duración y subir `workers` si pasa de 5 minutos.
- [ ] Commit `test: probar la agenda de extremo a extremo`.

## Cierre

- [ ] Verificación completa: `cargo fmt --check`, `clippy`, `cargo test`, cobertura de `domain`, `cargo deny check`, `npm run lint`, `npm test`, `npm run build`, `npm audit --audit-level=high`, `npm run e2e`.
- [ ] Recorrido real en local con tu cuenta (dueño y un barbero) a 360 px.
- [ ] Marcar el plan, subir `feature/agenda` y entregar el enlace del pull request. El usuario lo crea.

**Del usuario:** pasos de Firebase (tarea 8); probar en un celular real, ojalá también un iPhone.

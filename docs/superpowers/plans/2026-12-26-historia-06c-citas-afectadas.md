# Plan: agenda del equipo, tanda 2, entrega 2 (citas afectadas por un permiso)

> **Para quien ejecute:** usar `superpowers:executing-plans`, tarea por tarea, con TDD y un commit por tarea. Las casillas (`- [ ]`) marcan el avance.

**Objetivo:** al aprobar o registrar un permiso, el dueño ve las citas que quedan dentro y puede pasarlas a otro barbero, reprogramarlas o cancelarlas. Las que queden sin resolver se marcan «En permiso» en la agenda.

**Arquitectura:** la regla de «cita afectada» vive en `domain`; `application` la usa en la agenda del día y en una consulta nueva del dueño. Pasar, reprogramar y cancelar reutilizan las rutas que ya existen.

**Fuentes:** [spec 07d, tanda 2](../specs/2026-12-26-07d-agendar-mover-design.md) §2, §3 y §7, y prototipo aprobado `docs/prototipos/07d/agendar.html` (pantallas «Permisos» y «en-permiso»), que manda en textos y aspecto.

**Rama:** `feature/afectadas`, creada desde `feature/agendar` (o desde `develop` si ya se fusionó).

**Diferencia con el prototipo:** la lista de permisos no muestra «Resolver N citas» (pediría una consulta por permiso). El spec pide volver desde el detalle del permiso: ahí va el botón.

## Restricciones globales

- Sin desplazamiento horizontal de 320 px en adelante, también en horizontal y con letra grande; controles de 44 px como mínimo. Cada pantalla u hoja nueva se agrega a `web/e2e/pantallas.spec.ts` en la misma tarea.
- Sin emojis: solo iconos `lucide-react` y badges.
- Solo el dueño resuelve citas afectadas; el servidor lo comprueba.
- Aprobar un permiso no cancela nada.
- Antes de cada commit, en `backend/`: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; en `web/`: `npm run lint`, `npm test`, `npm run build`. Prettier solo en los archivos tocados: `--single-quote --print-width 100`.
- Si la API local está corriendo, compilar con `CARGO_TARGET_DIR=target/agendar`.
- No hay migración nueva.

---

## Tarea 1: la regla de «cita afectada»

**Archivos:** modificar `backend/crates/domain/src/agendar.rs` y `lib.rs`.

**Produce:**

```rust
/// Por confirmar o confirmada, que aún no empieza y se cruza con el permiso.
pub fn afectada(
    estado: EstadoCita,
    fecha: Fecha,
    inicio: u16,
    duracion: u16,
    ahora: (Fecha, u16),
    permiso: &Periodo,
) -> bool;
```

- [x] Pruebas: reservada y confirmada sí; completada, cancelada y no asistió no; la que empieza en este minuto no y la de un minuto después sí; fecha antes de `desde` y después de `hasta` no; permiso por horas: termina justo donde empieza el permiso, no; empieza justo donde termina, no; se pisa un minuto, sí. Verlas fallar.
- [x] Implementar, ver pasar, `cargo llvm-cov -p domain --fail-under-lines 90`. Commit `feat: decidir qué citas afecta un permiso`.

## Tarea 2: «En permiso» en la agenda

**Archivos:** `application/src/{puertos_agenda.rs,agenda.rs}`, `infrastructure/src/postgres/agenda.rs`, `api/src/agenda.rs`, sus pruebas, `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/features/agenda/Columna.tsx` y su prueba, `web/e2e/datos.ts`.

**Consume:** `domain::afectada`, `Columna.permisos: Vec<(u16, u16)>` (ya filtrados por barbero y día).

**Produce:** `CitaAgenda.en_permiso: bool` (el adaptador devuelve `false`; `Agenda::dia` lo calcula) y `en_permiso: boolean` en `CitaAgendaRespuesta`.

- [x] Pruebas, verlas fallar: en `application/tests/agenda.rs`, con permiso en la columna la cita futura llega `en_permiso` y la completada o ya empezada no; en `api/tests/agenda.rs`, registrar un permiso sobre una cita y leer la agenda; en `Columna.test.tsx`, la badge «En permiso» (icono `Clock`, tono alerta) junto a la de estado.
- [x] Implementar; `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; `npm run api:tipos`; ver pasar. Commit `feat: marcar en la agenda las citas que quedan en un permiso`.

## Tarea 3: la lista de citas afectadas

**Archivos:** `application/src/{puertos_agenda.rs,agenda.rs}`, `infrastructure/src/postgres/agenda.rs`, `infrastructure/tests/agenda.rs`, `api/src/{agenda.rs,lib.rs,openapi.rs}`, `api/tests/{agenda.rs,rutas.rs}`, contrato y tipos.

**Produce:**

```rust
// RepositorioAgenda
async fn permiso(&self, m: &Miembro, id: Uuid)
    -> Result<Option<(Option<Uuid>, Periodo, EstadoPermiso)>, ErrorRepositorio>;
/// Las de esos días, por hora.
async fn citas_entre(&self, m: &Miembro, desde: Fecha, hasta: Fecha)
    -> Result<Vec<CitaAgenda>, ErrorRepositorio>;
// Agenda
pub async fn afectadas(&self, token: &str, barberia: Uuid, permiso: Uuid)
    -> Result<Vec<CitaAgenda>, ErrorAcceso>;
```

`GET /v1/barberias/{id}/permisos/{pid}/citas` → `Vec<CitaAgendaRespuesta>`.

Orden en el caso de uso: miembro; si no es dueño, `SinPermiso`; permiso que no existe, `NoEncontrada`; no aprobado, lista vacía; `citas_entre`, filtrar por barbero (`None` es toda la barbería) y por `afectada`, con `en_permiso = true`. En el adaptador, `Filtro` gana `entre: Option<(Fecha, Fecha)>`.

- [x] Pruebas, verlas fallar: el barbero recibe 403 aunque el permiso sea suyo; permiso de otra barbería, 404; pendiente, vacío; de un barbero no trae citas de otro; de toda la barbería sí; varios días trae las de todos.
- [x] Implementar; contrato y tipos; ver pasar. Commit `feat: listar las citas que afecta un permiso`.

## Tarea 4: la pantalla «Citas en el permiso»

**Archivos:** crear `web/src/features/permisos/CitasPermiso.tsx` y `CitasPermiso.test.tsx`; modificar `App.tsx`, `permisos/Permiso.tsx`, `permisos/FormPermiso.tsx`, `permisos/Permisos.test.tsx`, `e2e/{datos.ts,pantallas.spec.ts}`.

Invocar `frontend-design` e `impeccable`. Ruta `/b/:slug/permisos/:pid/citas`, protegida y solo para el dueño (al barbero, a la agenda).

- Encabezado: volver «Permisos», `h1` «Citas en el permiso», «{barbero | Toda la barbería} · {cuándo}».
- Sin citas: «Este permiso no toca ninguna cita.» Con citas: badge «{n} sin resolver» y «Aprobar no cancela nada. Lo que dejes sin resolver sigue en la agenda, marcado «En permiso».»
- Cada cita: banca con el color de su barbero, nombre, «{servicio}, {dur} min» y, si el permiso abarca varios días, su fecha.
- Aprobar (`Permiso.tsx`) y registrar como dueño (`FormPermiso.tsx`) llevan aquí con su aviso actual. El detalle de un permiso aprobado gana «Ver citas afectadas».

- [x] Pruebas, verlas fallar: aprobar y registrar llevan a la lista; vacía, con citas y con el contador; el botón del detalle solo en aprobados y solo al dueño.
- [x] Implementar. `pantallas.spec.ts`: lista con citas y vacía.
- [x] Capturas a 320 y 360 px, claro y oscuro. Commit `feat: mostrar las citas que quedan dentro de un permiso`.

## Tarea 5: resolver cada cita

**Archivos:** crear `permisos/libres.ts`, `libres.test.ts` y `PasarCita.tsx`; modificar `CitasPermiso.tsx` y su prueba, `agenda/FormCita.tsx` y su prueba, e2e.

**Consume:** `problema()` de `agenda/agendar.ts`, `ConfirmarCancelar`, `useCambiarCita`, `AvisarCambio`, `mensajeCambio`, `mensaje`, `PUT .../citas/{cita}` con `visto`.

**Produce:**

```ts
/** Quienes hacen el servicio y están libres y en horario a esa hora. */
export function libres(cita: CitaAgenda, barberos: Barbero[], dia: DiaAgenda): Barbero[];
export interface Resuelta { cita: CitaAgenda; que: string }
```

- **Pasar a otro barbero:** hoja con «{nombre} · {día}, {hora}» y un botón por barbero libre, con «Libre a esa hora. Mismo precio y duración.» Sin nadie: «Nadie que haga {servicio} está libre a esa hora.» y «Reprogramar». Si el servicio ya no está activo, nadie puede recibirla (el servidor lo exige al cambiar de barbero). Envía el mismo día y hora, `fuera_de_horario: false`, `visto` y clave.
- **Reprogramar:** abre `/b/:slug/citas/:cid?fecha=&permiso=:pid` y al guardar vuelve a la lista (no a la agenda).
- **Cancelar:** la confirmación de la agenda.
- Lo resuelto queda a la vista con su badge («Pasó a {barbero}», «Pasó a {día}, {hora}», «Cancelada») y «Avisar por WhatsApp» si llega con celular. Las resueltas viajan en el `state` de la navegación para no perderse al ir a reprogramar. Todas resueltas: «Todas quedaron resueltas.»
- `cita_cambio` o `franja_ocupada`: decirlo y volver a pedir la lista y el día.

- [x] Pruebas de `libres` (no hace el servicio, ocupado, fuera de horario, en permiso, inactivo, el mismo barbero), verlas fallar, implementar.
- [x] Pruebas de la pantalla, verlas fallar: pasar envía cuerpo y clave; sin nadie libre ofrece reprogramar; reprogramar vuelve con la badge; cancelar pide confirmación; `cita_cambio` recarga.
- [x] Implementar. `pantallas.spec.ts`: hoja con barberos, hoja sin nadie y lista resuelta.
- [x] Recorrido a mano con la API real: registrar un permiso sobre tres citas y resolver una de cada forma. Commit `feat: resolver las citas afectadas por un permiso`.

## Al terminar

- [x] Marcar este plan.
- [x] Subir `feature/afectadas` y dar el enlace para que el usuario abra el pull request hacia `develop`.

# Historia 3: alta de barberías, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans. Los pasos usan casillas (`- [ ]`).

**Goal:** que el superadministrador cree barberías, registre pagos, suspenda, reactive y administre dueños desde `/admin`.

**Architecture:** se extiende el monolito hexagonal: reglas en `domain`, casos de uso y puerto `RepositorioAdmin` en `application`, PostgreSQL con RLS en `infrastructure`, rutas `/v1/admin` en `api` y pantallas en `web/src/features/admin`.

**Tech Stack:** Rust, Axum, SQLx, PostgreSQL 18, utoipa, React, Vite, Tailwind, Vitest.

**Spec:** [07a](../specs/2026-12-25-07a-identidad-barberias-design.md). **Pantallas aprobadas:** `docs/prototipos/07a/admin.html`.

## Global Constraints

- TDD en dominio y casos de uso: primero la prueba que falla.
- `domain` sin dependencias; las capas apuntan hacia adentro.
- Cada caso de uso comprueba el permiso y niega por defecto.
- Cada cambio queda en `auditoria` dentro de la misma transacción.
- Los registros no llevan datos personales (RS-03).
- Interfaz a 360 px, temas claro y oscuro, iconos SVG o badges, sin emojis.
- Antes de cada commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` y `cargo test`; en web, `npm run lint`, `npm test` y `npm run build`.

## Decisiones de este plan

1. Registrar un pago exige la cabecera `Idempotency-Key` (UUID). Repetirla no crea otro pago ni mueve la fecha.
2. Cada escritura responde el detalle completo de la barbería, así la web no vuelve a pedirlo.
3. El servidor calcula `siguiente_paga_hasta`; la web solo la propone y deja editarla.
4. Un pago no quita la suspensión.
5. Orden de la lista: vencidas, en gracia, al día, suspendidas; dentro de cada grupo, por `paga_hasta`.
6. Error nuevo `dato_no_valido` (422), con el campo en `title`. Se agrega al spec 07a.

---

### Task 1: Esquema `0002`

**Files:** Create `backend/migrations/0002_administracion.sql`; Test `backend/crates/infrastructure/tests/esquema_admin.rs`.

**Produces:** tablas `sede(id, barberia_id, nombre)` y `pago(id, barberia_id, clave, fecha, valor, moneda, medio, paga_hasta, registrado_por, creado_en)` con `UNIQUE (barberia_id, clave)`.

- [ ] Prueba: con el rol `parce_app` y sin `app.superadmin`, fallan `INSERT` en `barberia`, `sede`, `pago` y `membresia`, y `DELETE` en `membresia` no borra nada. Con `app.superadmin = si`, funcionan. `UPDATE` y `DELETE` en `pago` fallan siempre.
- [ ] `cargo test -p infrastructure --test esquema_admin` falla porque no existen las tablas.
- [ ] Migración: tablas, una sede para cada barbería existente, RLS y permisos mínimos (`barberia`: `INSERT`, `UPDATE (paga_hasta, suspendida_en)`; `pago`: `SELECT`, `INSERT`).
- [ ] La prueba pasa; `sqlx migrate run` en la base local.
- [ ] Commit `feat: agregar esquema de administracion`.

### Task 2: Dominio

**Files:** Modify `backend/crates/domain/src/{fecha,lib}.rs`; Create `backend/crates/domain/src/admin.rs`.

**Produces:**
- `Fecha::desde_iso(&str) -> Option<Fecha>`, `impl Display` (`AAAA-MM-DD`), `Fecha::mas_dias(i32)`, `Fecha::mas_un_mes()`.
- `siguiente_paga_hasta(paga_hasta: Fecha, hoy: Fecha) -> Fecha`
- `MedioPago { Nequi, Transferencia, Efectivo, Otro }` con `codigo()` y `desde_codigo()`.
- `DIAS_DE_PRUEBA: i32 = 7`

- [ ] Pruebas: ida y vuelta ISO; fechas imposibles (`2027-02-29`) dan `None`; 31 de enero + un mes = 28 de febrero; 31 de enero de 2028 = 29 de febrero; diciembre pasa de año; `siguiente_paga_hasta` cuenta desde la mayor de las dos.
- [ ] Fallan, se implementa, pasan. Cobertura de `domain` de 90 % o más.
- [ ] Commit `feat: agregar calendario y medios de pago al dominio`.

### Task 3: Casos de uso

**Files:** Create `backend/crates/application/src/admin.rs`, `backend/crates/application/tests/admin.rs`; Modify `application/src/{identidad,puertos,lib}.rs`.

**Consumes:** Task 2.

**Produces:**
- `Identidades::superadmin(token) -> Result<Usuario, ErrorAcceso>` (`SinPermiso` si no lo es).
- `ErrorAcceso::{SinPermiso, EnlaceOcupado, UltimoDueno, DatoNoValido(&'static str)}`
- `Reloj::zona_valida(&self, &str) -> bool`
- `Administracion::new(Arc<Identidades>, Arc<dyn RepositorioAdmin>, Arc<dyn Reloj>)` con `listar`, `ver`, `crear`, `cambiar`, `agregar_dueno`, `quitar_dueno`, `registrar_pago`.

- [ ] Pruebas con puertos simulados: quien no es superadministrador recibe `SinPermiso` en los siete casos; enlace no válido u ocupado; nombre, correo, zona, moneda y valor no válidos; sin `paga_hasta` se usa hoy + 7; último dueño; barbería inexistente da `NoEncontrada`; orden de la lista.
- [ ] Fallan, se implementa, pasan.
- [ ] Commit `feat: agregar casos de uso de administracion`.

### Task 4: PostgreSQL

**Files:** Create `backend/crates/infrastructure/src/postgres/admin.rs`, `backend/crates/infrastructure/tests/admin.rs`; Modify `infrastructure/src/{postgres.rs,reloj.rs}`.

**Consumes:** `RepositorioAdmin` (Task 3), tablas (Task 1).

- [ ] Pruebas: crear deja barbería, sede, dueño y auditoría; enlace repetido da `EnlaceOcupado` sin dejar restos; el pago y `paga_hasta` se guardan juntos; la misma clave no duplica; no se quita el último dueño, tampoco con dos peticiones a la vez.
- [ ] Fallan, se implementa (bloqueo `FOR UPDATE` de la barbería al quitar dueños y al pagar), pasan.
- [ ] Commit `feat: agregar repositorio de administracion`.

### Task 5: API, OpenAPI y tipos

**Files:** Create `backend/crates/api/src/{admin,openapi}.rs`, `backend/crates/api/tests/{admin,contrato}.rs`, `backend/openapi.json`, `web/src/api/esquema.d.ts`; Modify `api/src/{lib,main,errores,identidad}.rs`, `api/Cargo.toml`, `api/tests/{aislamiento,rutas}.rs`, `web/package.json`, spec 07a.

**Produces:** las rutas `/v1/admin` del spec 07a, sección 5, y `npm run api:tipos`.

- [ ] Pruebas: un dueño recibe 403 en cada ruta de administración; sin token, 401; flujo completo crear, pagar, suspender, reactivar; una barbería suspendida no deja entrar a su equipo; `openapi.json` coincide con el generado.
- [ ] Fallan, se implementa, pasan.
- [ ] Commit `feat: agregar rutas de administracion y contrato OpenAPI`.

### Task 6: Pantallas

**Files:** Create `web/src/features/admin/{Lista,Nueva,Detalle,Pago,Duenos,Confirmar}.tsx`, `web/src/features/admin/Admin.test.tsx`, `web/src/componentes/Insignia.tsx`; Modify `web/src/{App.tsx,api/cliente.ts,api/tipos.ts,componentes/Estados.tsx,features/panel/Panel.tsx,pruebas/preparar.ts}`, `README.md`.

**Consumes:** rutas y tipos de la Task 5.

- [ ] Pruebas: lista y estado vacío; el enlace se propone desde el nombre y muestra `enlace_ocupado` sin perder lo escrito; el pago envía `Idempotency-Key` y la conserva al reintentar; suspender y quitar piden confirmación; el último dueño no se puede quitar; sin permiso.
- [ ] Fallan, se implementa como el prototipo, pasan. Revisión en el navegador a 360 px en claro y oscuro.
- [ ] Commit `feat: agregar pantallas de administracion`.

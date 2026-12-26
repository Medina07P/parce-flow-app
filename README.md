# parce-flow-app

Plataforma SaaS de reservas y gestión para barberías ([parceflow.com](https://parceflow.com)). Varias barberías independientes comparten el mismo sistema, cada una con sus datos aislados. Funciona en la web; después llegará como aplicación a Google Play y App Store.

> **Estado:** en construcción. Ver el [plan maestro](docs/superpowers/specs/2026-12-25-plan-maestro-design.md).

## Origen

Es la evolución de una primera aplicación de reservas construida para una barbería. De ella se toman las **funcionalidades y reglas de negocio**, no el código: este repositorio parte de cero, con una arquitectura pensada para crecer y mantenerse.

## Alcance funcional de partida

| Área | Funcionalidades |
|---|---|
| Reservas en línea | Sin cuenta, por enlace o QR; elección de servicio, barbero (o cualquiera disponible), día y hora; confirmación automática o manual; recordatorio en el calendario del cliente |
| Agenda | Vista por día y por barbero; crear, reprogramar, cancelar y marcar atendida o inasistencia; detección de cruces |
| Clientes | Ficha, historial, preferencias, bono prepagado y cortesía por fidelidad |
| Barbería | Servicios (duración y precio), barberos, horarios y descansos, intervalo de agenda |
| Equipo | Accesos por rol, permanentes o temporales; pedidos de cambio del barbero al dueño |
| Comunicación | Mensajes de WhatsApp preparados; avisos de reservas nuevas y turnos próximos |
| Plataforma | Alta, suspensión y reactivación de barberías; asignación de dueños |

### Roles

- **Superadministrador:** crea y suspende barberías y nombra a sus dueños.
- **Dueño:** administra todo lo de su barbería.
- **Barbero:** ve su horario y sus turnos; pide cambios al dueño.
- **Cliente:** reserva sin crear cuenta y nunca ve datos de otras personas.

Este alcance es el inventario heredado. El documento de requisitos decidirá qué se conserva, qué cambia y qué se agrega.

## Objetivos de ingeniería

- **Calidad del producto:** atributos medibles según el modelo ISO/IEC 25010.
- **Ciclo de vida:** perfil de ISO/IEC 29110 para equipos muy pequeños.
- **Seguridad:** gestión de riesgos con NIST CSF 2.0 y desarrollo seguro con NIST SSDF (SP 800-218).
- **Datos personales:** nombres y teléfonos tratados conforme a la Ley 1581 de 2012 (Colombia).
- **Diseño:** Clean Code, principios SOLID, patrones de diseño donde resuelvan un problema real, casos de uso y diagramas UML / C4.
- **Proceso:** trabajo iterativo con metodologías ágiles y decisiones de arquitectura registradas (ADR).

Las normas son una guía de trabajo. El proyecto no cuenta con ninguna certificación.

## Ciclo de vida

| Fase | Entregable | Estado |
|---|---|---|
| 1. Requisitos | Visión, requisitos funcionales y de calidad, casos de uso, backlog | Completada |
| 2. Arquitectura | Vistas C4, ADR, modelo de amenazas, elección de tecnologías | Completada |
| 3. Diseño | Modelo de dominio, diagramas UML, contratos de API, experiencia de usuario | Completada |
| 4. Construcción | Incrementos con pruebas automatizadas e integración continua | En curso |
| 5. Verificación | Plan de pruebas y evidencia de los atributos de calidad | Pendiente |
| 6. Despliegue y operación | Entrega continua, observabilidad, respaldos | Pendiente |

## Ramas

| Rama | Uso |
|---|---|
| `main` | Versiones estables |
| `develop` | Integración del trabajo en curso |
| `feature/*` | Una rama por historia o tarea; se integra en `develop` mediante pull request |

## Cómo ejecutar

Requisitos: Rust (rustup), Node 24, PostgreSQL 18, `sqlx-cli` y un proyecto de Firebase de desarrollo (con Google y correo/contraseña activados).

1. Copiar `backend/.env.example` a `backend/.env` y `web/.env.example` a `web/.env.local`, y completar los datos de Firebase.
2. En `backend/`: `psql -U postgres -f scripts/crear_base.sql` y `sqlx migrate run`.
   Si la base se creó antes de las reservas, falta un rol: `psql -U postgres -c "CREATE ROLE parce_publico LOGIN PASSWORD 'parce_publico_local'"`.
3. En `backend/`: `cargo run -p api --bin parce -- admin agregar tu@correo.com`
4. `cargo run -p api --bin api` en `backend/` y `npm ci && npm run dev` en `web/`: la web queda en http://localhost:5173.

Prueba de extremo a extremo (reservar en un celular): con la API arriba, cargar `web/e2e/sembrar.sql` en la base (`psql "$DATABASE_URL" -f ../web/e2e/sembrar.sql` desde `backend/`) y correr `npm run e2e` en `web/`. Si la API no usa el puerto 8080, `web/.env.local` ya lo indica con `API_URL`.

`e2e/pantallas.spec.ts` revisa que cada pantalla quepa de 320 a 1280 px y con letra grande; usa datos de mentira (`e2e/vitrina.html`), así que no necesita API. Toda pantalla nueva se agrega a su lista.

Si cambian las rutas de la API: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` en `backend/` y `npm run api:tipos` en `web/`.

Las fotos de los barberos quedan en `backend/datos/fotos` (se cambia con `CARPETA_FOTOS`). Esa carpeta no está en git: hay que respaldarla junto con la base.

La API usa el puerto 8080. Si está ocupado, cambiar `PORT` en `backend/.env` y `API_URL` en `web/.env.local`.

### Que las reservas aparezcan solas

El panel escucha un documento de Firestore que la API sube en uno cada vez que cambia una cita ([ADR 009](docs/adr/009-senal-de-cambios.md)). Sin estos pasos todo funciona igual, pero la agenda solo se actualiza al volver a la app. En el mismo proyecto de Firebase de `web/.env.local`:

1. En la consola de Firebase, crear la base de Firestore en modo de producción.
2. En la pestaña «Reglas», pegar el contenido de [`firebase/firestore.rules`](firebase/firestore.rules) y publicar.
3. En «Configuración del proyecto», «Cuentas de servicio», generar una clave privada nueva. Guardar el JSON **fuera del repositorio**.
4. En `backend/.env`, poner en `FIREBASE_CUENTA_SERVICIO` la ruta de ese archivo y reiniciar la API.

La clave da acceso al proyecto: no se comparte ni se sube a git.

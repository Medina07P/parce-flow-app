# Spec 02: Arquitectura

**Fecha:** 2026-12-25 · **Estado:** aprobado el 2026-12-25.

## 1. Qué condiciona el diseño

| Prioridad | Atributo (ISO/IEC 25010) | Consecuencia |
|---|---|---|
| 1 | Seguridad | Ninguna barbería ve datos de otra |
| 2 | Corrección funcional | Nunca dos citas cruzadas |
| 3 | Mantenibilidad | Reglas de negocio separadas de frameworks y proveedores |
| 4 | Costo | Sin pago mensual al inicio |
| 5 | Portabilidad | La misma interfaz en web, Android e iOS |

## 2. Contexto (C4 nivel 1)

```mermaid
flowchart LR
  cliente([Cliente])
  equipo([Dueño y barbero])
  admin([Superadministrador])
  sistema[parce-flow]
  firebase[[Firebase: identidad y push]]
  whatsapp[[WhatsApp]]
  cliente -->|reserva por enlace o QR| sistema
  equipo -->|gestiona la agenda| sistema
  admin -->|administra barberías| sistema
  sistema -->|verifica sesión y envía avisos| firebase
  sistema -->|prepara enlaces de mensaje| whatsapp
```

## 3. Contenedores (C4 nivel 2)

```mermaid
flowchart TB
  web[Web React con Vite, sitio estático en Cloudflare]
  app[App Android e iOS con Capacitor]
  api[API REST en Rust con Axum, Cloud Run]
  db[(PostgreSQL en Neon)]
  auth[[Firebase Authentication]]
  fcm[[Firebase Cloud Messaging]]
  reloj[Tarea programada]
  web -->|HTTPS y JSON| api
  app -->|HTTPS y JSON| api
  web --> auth
  app --> auth
  api -->|valida el token| auth
  api --> db
  api --> fcm
  fcm --> app
  reloj -->|recordatorios| api
```

La app empaqueta el mismo código de la web. La API es un monolito modular: un solo despliegue con módulos separados. La app móvil, las notificaciones push y la tarea programada llegan después del MVP.

## 4. Capas (arquitectura hexagonal)

```mermaid
flowchart LR
  subgraph entrada[Adaptadores de entrada]
    http[HTTP Axum]
    job[Tareas programadas]
  end
  subgraph nucleo[Núcleo]
    app[Aplicación: casos de uso y puertos]
    dom[Dominio: entidades y reglas]
  end
  subgraph salida[Adaptadores de salida]
    pg[Repositorios PostgreSQL]
    fb[Firebase]
  end
  http --> app
  job --> app
  app --> dom
  pg -.implementa puertos.-> app
  fb -.implementa puertos.-> app
```

Las dependencias apuntan hacia adentro. El dominio no conoce Axum, SQL ni Firebase.

## 5. Módulos

| Módulo | Responsabilidad |
|---|---|
| identidad | Usuarios, roles y permisos por barbería |
| barberias | Barberías, sedes, alta y suspensión |
| catalogo | Servicios, barberos, horarios y descansos |
| agenda | Disponibilidad, reservas y estados de la cita |
| clientes | Ficha e historial |
| notificaciones | Avisos push y mensajes preparados |
| facturacion | Suscripciones y cobros (después del MVP) |
| reportes | Indicadores de solo lectura (después del MVP) |

## 6. Estructura del repositorio

```text
parce-flow-app/
├── backend/                 # workspace de Cargo
│   ├── crates/
│   │   ├── domain/          # entidades y reglas, sin dependencias externas
│   │   ├── application/     # casos de uso y puertos
│   │   ├── infrastructure/  # PostgreSQL y Firebase
│   │   └── api/             # rutas HTTP y arranque
│   └── migrations/
├── web/                     # React con Vite
│   ├── src/features/       # reservas, agenda, clientes, ajustes
│   └── android/             # proyecto de Capacitor
├── docs/
│   ├── adr/
│   └── superpowers/specs/
└── .github/workflows/
```

Cada crate se divide por módulo (`agenda/`, `catalogo/`, y así).

## 7. Casos de uso del MVP

```mermaid
flowchart LR
  c([Cliente])
  b([Barbero])
  d([Dueño])
  s([Superadministrador])
  c --> u1((Reservar cita))
  b --> u2((Ver su agenda))
  d --> u2
  d --> u3((Gestionar citas))
  d --> u4((Configurar servicios, barberos y horarios))
  d --> u5((Consultar clientes))
  d --> u6((Dar acceso a barberos))
  s --> u7((Crear o suspender barbería))
```

## 8. Modelo de datos inicial

```mermaid
erDiagram
  BARBERIA ||--o{ SEDE : tiene
  BARBERIA ||--o{ MEMBRESIA : autoriza
  USUARIO ||--o{ MEMBRESIA : posee
  BARBERIA ||--o{ SERVICIO : ofrece
  BARBERIA ||--o{ CLIENTE : registra
  SEDE ||--o{ BARBERO : emplea
  BARBERO ||--o{ HORARIO : cumple
  BARBERO }o--o{ SERVICIO : realiza
  BARBERO ||--o{ CITA : atiende
  CLIENTE ||--o{ CITA : reserva
  SERVICIO ||--o{ CITA : describe
```

## 9. Flujo de una reserva

```mermaid
sequenceDiagram
  actor C as Cliente
  participant W as Web
  participant A as API
  participant D as PostgreSQL
  C->>W: elige servicio, barbero y día
  W->>A: pide horas libres
  A->>D: consulta horario y citas
  A-->>W: horas disponibles
  C->>W: confirma con nombre y celular
  W->>A: crea la cita
  A->>A: valida horario y verificación antiabuso
  A->>D: inserta la cita
  alt la hora sigue libre
    D-->>A: guardada
    A-->>W: cita confirmada
  else se cruza con otra
    D-->>A: restricción violada
    A-->>W: hora ocupada, elige otra
  end
```

## 10. Estados de la cita

```mermaid
stateDiagram-v2
  [*] --> Reservada: revisión manual
  [*] --> Confirmada: confirmación automática
  Reservada --> Confirmada
  Reservada --> Cancelada
  Confirmada --> Completada
  Confirmada --> NoAsistio
  Confirmada --> Cancelada
  Cancelada --> Confirmada: si la hora sigue libre
  Completada --> [*]
  NoAsistio --> [*]
```

## 11. Decisiones técnicas clave

**Citas cruzadas.** La base de datos las rechaza:

```sql
CREATE EXTENSION IF NOT EXISTS btree_gist;

ALTER TABLE cita ADD CONSTRAINT cita_sin_cruce
  EXCLUDE USING gist (barbero_id WITH =, periodo WITH &&)
  WHERE (estado <> 'cancelada');
```

`periodo` es un `tstzrange` con inicio y fin de la cita.

**Aislamiento entre barberías.** Todas las tablas de negocio llevan `barberia_id`, con Row Level Security en PostgreSQL además del control en la API.

**Fechas.** Se guardan en UTC y cada barbería define su zona horaria y su moneda.

**Patrones, solo donde resuelven algo:**

| Patrón | Para qué |
|---|---|
| Repository | Cambiar o simular la persistencia en pruebas |
| Adapter | Aislar a Firebase detrás de un puerto |
| Strategy | Elegir barbero cuando el cliente pide "cualquiera" |
| State | Impedir transiciones inválidas de la cita |
| Outbox | No perder avisos si falla el envío |

## 12. Estado de las decisiones

| ADR | Decisión | Estado |
|---|---|---|
| 001 | PostgreSQL para los datos | Aceptada |
| 002 | Firebase para identidad y push | Aceptada |
| 003 | Capacitor para móvil | Aceptada |
| 004 | Backend en Rust con Axum | Aceptada |
| 005 | Web con React y Vite | Aceptada |
| 006 | Monolito modular hexagonal | Aceptada |
| 007 | PostgreSQL alojado en Neon | Aceptada |
| 008 | La imagen Docker del backend se construye en la nube (GitHub Actions) | Aceptada |
| 009 | [Señal de cambios en Firestore](../../adr/009-senal-de-cambios.md) | Aceptada |
| 010 | [Wompi para las suscripciones](../../adr/010-wompi.md) | Aceptada |
| 011 | [Respaldos en Cloudflare R2](../../adr/011-respaldos-r2.md) | Aceptada |
| 012 | [Resend para enviar correos](../../adr/012-resend.md) | Aceptada |

### Entornos

| Entorno | Base de datos | Docker |
|---|---|---|
| Desarrollo en el PC (Windows, sin WSL) | PostgreSQL nativo o una rama de desarrollo en Neon | No se usa |
| Pruebas automáticas (GitHub Actions) | PostgreSQL temporal | Lo pone GitHub |
| Producción | Neon | Cloud Run ejecuta la imagen construida en la nube |

## 13. Empaquetado móvil

1. La interfaz se compila como sitio estático; la lógica de servidor vive solo en la API.
2. Las funciones del celular (notificaciones, enlaces, inicio de sesión) se aíslan detrás de adaptadores. El inicio de sesión con Google necesita un plugin nativo.
3. Se prueba en un Android real desde el primer incremento, aunque se publique después.

La app es para el equipo de la barbería. Los clientes reservan en la web.

## 14. Acceso y protección

**Inicio de sesión.** Firebase Authentication con Google o correo y contraseña, exigiendo correo verificado. La API valida la firma, el emisor, la audiencia y el vencimiento del token. Los roles se guardan en PostgreSQL, no en el token.

**Invitación.** El dueño registra el correo del barbero y queda una membresía pendiente, que se activa en el primer ingreso con ese correo verificado.

**Aislamiento.** La API se conecta con un rol de base de datos sin privilegios de propietario y fija la barbería en cada transacción. Las claves foráneas incluyen `barberia_id` para impedir referencias entre barberías.

**Reservas anónimas.** Cloudflare Turnstile verificado en la API, límite de frecuencia por IP y un máximo de citas activas por celular. Como se reserva solo en la web, Turnstile no tiene que funcionar dentro de la app.

## 15. Datos, contrato y red

- **Acceso a datos:** SQLx, con consultas SQL verificadas al compilar y migraciones incluidas. Se prefiere a un ORM porque el diseño depende de funciones propias de PostgreSQL.
- **Contrato:** REST descrito con OpenAPI; el cliente TypeScript se genera a partir de él.
- **Direcciones:** `parceflow.com/b/{barberia}` para la web y `api.parceflow.com` para la API. Por confirmar cómo asignar el dominio a Cloud Run en la región elegida.
- **Región:** API y base de datos en la misma región, en principio el este de Estados Unidos. Depende de la revisión de transferencia de datos del spec 03.
- **Agenda al día:** se sustituye la consulta periódica por una señal de cambios en Firestore (ADR 009). Detalle en [costos y escalabilidad](../../costos-escalabilidad.md).

## 16. Por resolver en otros specs

- Modelo de amenazas, habeas data y términos (spec 03).
- Contratos detallados de la API y modelo de dominio (spec 04).
- Entornos, respaldos y observabilidad (spec 06).

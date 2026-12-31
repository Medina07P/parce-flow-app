# Plan maestro de parce-flow

**Fecha:** 2026-12-25 · **Estado:** planeación cerrada (specs 01 a 06 aprobados)

Este documento es el índice del proyecto: qué se va a especificar, en qué orden y qué está decidido. Cada spec se trabaja por separado.

## 1. Decisiones tomadas

| Tema | Decisión |
|---|---|
| Producto | SaaS comercial para barberías, construido por etapas |
| Dominio | `parceflow.com` |
| Plataformas | Web primero, luego Android (Play Store) y después iOS (App Store) |
| Origen | De la aplicación anterior se toman funcionalidades y reglas, no el código |
| Mercado inicial | Colombia, con moneda y zona horaria configurables por barbería |
| Sedes | El modelo de datos admite varias sedes por barbería; las pantallas muestran una al inicio |
| Datos | PostgreSQL en Neon |
| Tecnologías | Backend en Rust con Axum; web en React con Vite |
| Identidad y notificaciones | Firebase Authentication y Cloud Messaging |
| MVP | Reemplazar la aplicación anterior: reservas en línea, agenda, servicios, barberos y horarios, dueño y barbero, clientes básicos y alta manual de barberías. Bonos, fidelidad, pedidos, accesos temporales, móvil y cobros van después |
| Precio | 40.000 COP al mes por barbería; 7 días de prueba y 5 de gracia |
| Pasarela | Wompi |
| Titular | El fundador, como persona natural; revisión con un contador antes de cobrar |
| Equipo | El fundador y un socio desarrollador. Pendiente un acuerdo escrito (participación, derechos sobre el código, cuentas, ingresos y salida) antes de cobrar |
| Gasto | Sin pagar infraestructura mientras haya menos de 28 clientes |
| Móvil | Aplicación instalable que reutiliza la web (Capacitor) |
| Costo inicial | Sin pago mensual mientras no haya clientes que paguen |
| Proceso | Todos los specs y la arquitectura antes de programar |
| Normas | ISO/IEC 25010 (calidad), ISO/IEC 29110 (ciclo de vida), NIST CSF 2.0 y SSDF (seguridad) |

## 2. Specs

| Nº | Spec | Contenido | Depende de |
|---|---|---|---|
| 01 | [Visión y requisitos](2026-12-25-01-vision-requisitos-design.md) (aprobado) | Objetivos, actores, casos de uso, requisitos funcionales y de calidad medibles, alcance del MVP, backlog | — |
| 02 | [Arquitectura](2026-12-25-02-arquitectura-design.md) (aprobado) | Vistas C4, ADR, tecnologías, multi-tenancy, datos, infraestructura y costos | 01 |
| 03 | [Seguridad y cumplimiento](2026-12-25-03-seguridad-cumplimiento-design.md) (aprobado) | Modelo de amenazas, controles NIST, habeas data, términos, privacidad, requisitos de tiendas | 01, 02 |
| 04 | [Modelo de dominio y diseño](2026-12-25-04-dominio-diseno-design.md) (aprobado) | Diagramas UML, estados de la cita, patrones, contratos de API | 01, 02 |
| 05 | [Experiencia de usuario](2026-12-25-05-experiencia-usuario-design.md) (aprobado) | Flujos, pantallas, sistema de diseño, accesibilidad | 01 |
| 06 | [Calidad y entrega](2026-12-25-06-calidad-entrega-design.md) (aprobado) | Estrategia de pruebas, CI/CD, entornos, observabilidad, respaldos, perfil 29110 | 02 |
| 06a | [Despliegue](2026-12-26-06a-despliegue-design.md) (aprobado) | Pruebas y producción, publicación automática, respaldos y vigilancia (antes del piloto) | 02, 03, 06 |
| 07a | [Identidad y barberías](2026-12-25-07a-identidad-barberias-design.md) (aprobado) | Inicio de sesión, roles, aislamiento, alta de barberías y pagos manuales (historias 2 y 3) | 01–06 |
| 07b | [Catálogo, horarios y permisos](2026-12-26-07b-catalogo-horarios-design.md) (aprobado) | Servicios, barberos, horarios, permisos y ajustes (historia 4) | 07a |
| 07c | [Reservas](2026-12-26-07c-reservas-design.md) (aprobado) | Disponibilidad y reserva en línea (historia 5) | 07b |
| 07d | [Agenda](2026-12-26-07d-agenda-design.md) (aprobado) | Agenda del dueño y del barbero (historia 6) | 07c |
| 07e | [Sin conexión](2026-12-25-07e-sin-conexion-design.md) (aprobado) | El panel guarda y sincroniza cuando vuelve la conexión | 07d |
| 07f | [Perfil del barbero y enlace de la cita](2026-12-26-07f-perfil-barbero-enlace-cita-design.md) (en revisión) | Foto y descripción del barbero; confirmar o cancelar desde un enlace. Se construye dentro de 07b a 07d | 07a |
| 08a | [Clientes](2026-12-26-08a-clientes-design.md) | Ficha, nota de gustos, historial y anonimización (historia 7, MVP) | 07d |
| 08 | Clientes y equipo | Ficha, historial, bonos, fidelidad, accesos temporales, pedidos, avisos | 07 |
| 09 | Móvil | Aplicación Android, publicación, luego iOS | 07 |
| 10 | Comercialización ([cobros](2026-12-25-10-cobros-design.md), preliminar) | Registro autónomo, planes, cobros, facturación, soporte | 07, 03 |
| 11 | [Reportes](2026-12-25-11-reportes-design.md), preliminar | 07 |
| 12a | [Perfil público y portafolio](2026-12-30-12a-perfil-portafolio-design.md) (aprobado; antes de producción) | Página por barbero, especialidades, redes, fotos y videos por enlace | 07f |
| 12b | [Calificaciones](2026-12-30-12b-calificaciones-design.md) (aprobado; antes de producción) | Estrellas y comentario opcional después del corte | 12a |
| 12c | [Notificaciones push](2026-12-30-12c-notificaciones-design.md) (aprobado; antes de producción) | Recordatorio y cambios al cliente, reservas al equipo; web instalable | 07f |
| 13 | [Página de la barbería](2026-12-30-13-pagina-barberia-design.md) (antes de producción) | Logo, portada, descripción, dirección, redes y paleta de la barbería | 07c, 12a |
| 14 | [Rediseño del panel](2026-12-30-14-rediseno-panel-design.md) (diseño aprobado) | Identidad de parce-flow, «Más» y agenda nuevas | 07d, 13 |
| 15 | [Apariencia del cliente](2026-12-30-15-apariencia-cliente-design.md) (aprobado; antes de producción) | Marca de parce-flow, sin franja y color de fondo propio | 13, 14 |
| 16 | [Cuenta del cliente](2026-12-31-16-cuenta-cliente-design.md) (aprobado; versión 2.0) | 07f, 12b, 12c |
| 17 | [Fidelidad y cumpleaños](2026-12-31-17-fidelidad-design.md) (diseño aprobado; versión 2.0) | 08a, 12c, 16, 21 |
| 18 | [Recordatorios para volver](2026-12-31-18-recordatorios-notas.md), notas preliminares (versión 2.0, tras 16 cuenta del cliente y 17 fidelidad) | 16 |
| 19 | [Foto de perfil y «Mi corte»](2026-12-31-19-foto-y-mi-corte-design.md) (aprobado; versión 2.0, tras la tanda 2 del 16) | 16 |
| 20 | [Registro, prueba y premium](2026-12-31-20-registro-prueba-design.md) (aprobado; versión 2.0, antes del 17 y el 18) | El dueño se registra solo, prueba 7 días y pide el plan pago | 07a, 12c |
| S | Skill de arquitectura | Auditar un proyecto existente y definir uno nuevo | se alimenta de 01–06 |

Los specs 01 a 06 cierran la planeación. El 07 (Núcleo) se dividió en 07a a 07d; donde la tabla diga 07, se refiere a los cuatro, y 07f se reparte entre ellos. Del 07a al 11 cada uno tiene su propio ciclo: spec, plan, código y verificación.

Documento de apoyo: [costos, escalabilidad y margen](../../costos-escalabilidad.md). Lo aplazado se anota en [pendientes](../pendientes.md).

## 3. Cómo no perder el contexto

- Una sesión de trabajo trata un solo spec.
- Cada spec vive en `docs/superpowers/specs/` y enlaza a los que necesita.
- Cada decisión de arquitectura queda en `docs/adr/`.
- Este plan se actualiza cuando un spec cambia de estado.

## 4. Tecnologías: viabilidad de Rust

Se eligió la opción B, con React y Vite en la web. Análisis que la sustenta:

| Opción | Ventaja | Riesgo |
|---|---|---|
| A. Todo en Rust (Axum + Dioxus) | Un solo lenguaje | El soporte móvil de Dioxus aún se describe como beta en parte de las fuentes; ecosistema pequeño |
| **B. Backend en Rust (Axum, PostgreSQL) y frontend en TypeScript** (recomendada) | Rust donde aporta más: reglas, concurrencia y seguridad de memoria; web y móvil sobre ecosistemas maduros | Dos lenguajes; curva de aprendizaje de Rust |
| C. Todo en TypeScript | Arranque más rápido | No usa Rust |

Para móvil sobre la opción B:

| Alternativa | Tipo | Nota |
|---|---|---|
| Capacitor | Web empaquetada | Reutiliza la web; notificaciones push resueltas |
| Tauri 2 | Web empaquetada, núcleo en Rust | Sin plugin oficial de push; hay que usar uno comunitario |
| React Native (Expo) o Flutter | Interfaz nativa | Segundo código de interfaz |

Se elige Capacitor. Apple rechaza apps que son solo un sitio web empaquetado (guía 4.2), así que la app necesita funciones propias, como notificaciones.

Los clientes reservan desde la web sin instalar nada. La app móvil es sobre todo para dueños y barberos.

Estilo propuesto: monolito modular con arquitectura hexagonal. Se separa en servicios solo si una medición lo justifica.

### Base de datos y alojamiento sin costo (preliminar, para el spec 02)

| Pieza | Propuesta | Límite a vigilar |
|---|---|---|
| PostgreSQL en desarrollo | Instalación nativa en Windows (el equipo no puede usar Docker ni WSL) | Usar la misma versión mayor que la publicada |
| PostgreSQL publicado | Neon, plan gratuito | Almacenamiento (cerca de 1 GB, las fuentes varían), suspensión tras 5 minutos sin uso, historial de 6 horas |
| Backend en Rust | Google Cloud Run | Exige tarjeta; configurar alertas de gasto |
| Web | Cloudflare Pages | Por confirmar en el spec 02 |

Se descartó Firestore para los datos: PostgreSQL impide citas cruzadas con una restricción de la base de datos y facilita relaciones y reportes.

Con el plan gratuito hacen falta respaldos propios. Antes de cobrar a clientes se revisa el paso a planes pagos. Vercel Hobby no se usa porque está limitado a uso no comercial.

## 5. Requisitos heredados de la aplicación anterior

Fallas observadas al leer sus reglas de acceso (no probadas en producción), que el sistema nuevo debe impedir:

1. **Sin citas cruzadas.** La base de datos rechaza dos citas solapadas de un mismo barbero, aunque empiecen a horas distintas y se pidan a la vez.
2. **Horario validado en el servidor.** No se reserva fuera del horario ni en el descanso del barbero.
3. **Protección contra abuso.** Las reservas anónimas tienen límite de frecuencia y verificación; el número de celular por sí solo no basta.

La corrección en la aplicación anterior queda para después de la planeación.

## 6. Legal y tiendas (por verificar en el spec 03)

No es asesoría legal. Antes de cobrar, un abogado debe revisar los textos.

**Datos personales (Colombia)**
- Ley 1581 de 2012: autorización, política de tratamiento, derechos del titular y contrato de transmisión entre cada barbería (responsable) y parce-flow (encargado).
- Transferencia internacional (art. 26): confirmar el país del proveedor de nube frente a la lista de la SIC.
- Incidentes: reporte a la SIC dentro de 15 días hábiles.
- RNBD: obligatorio para sociedades con activos superiores a 100.000 UVT; confirmar si aplica.

**Comercial**
- Términos y condiciones, política de privacidad y política de cookies.
- Ley 1480 (consumidor, retracto) y Ley 2300 de 2023 (contacto comercial): confirmar si aplican.
- Facturación electrónica DIAN, forma jurídica y registro de la marca.

**Tiendas**
- Google Play: una cuenta personal nueva exige prueba cerrada con 12 personas durante 14 días; una cuenta de organización (con D-U-N-S) está exenta.
- Borrado de cuenta disponible y formulario de seguridad de datos.
- Apple: si se ofrece inicio con Google, también una alternativa equivalente como Sign in with Apple; compilar para iOS requiere macOS.
- Suscripciones: revisar las reglas de pago de cada tienda antes de vender dentro de la app.

## 7. Preguntas abiertas para el spec 01

- ¿Modelo de cobro: por barbería, por barbero o por funciones?
- ¿Presupuesto mensual de infraestructura cuando haya clientes que paguen?

## Fuentes consultadas

Casi todas son secundarias (blogs, guías y discusiones); confirmar en la fuente oficial.

- [Leptos vs Dioxus 2026](https://rustify.rs/articles/leptos-vs-dioxus-rust-frontend-2026)
- [Madurez de Dioxus y Tauri](https://decebaldobrica.com/blog/2026-08-26-rust-frontend-enterprise-maturity)
- [tauri-plugin-notifications](https://github.com/Choochmeque/tauri-plugin-notifications)
- [Guías de revisión de Apple](https://developer.apple.com/app-store/review/guidelines/)
- [Borrado de cuenta en apps de Apple](https://developer.apple.com/support/offering-account-deletion-in-your-app)
- [Prueba cerrada en Google Play](https://appinstitute.com/google-play-closed-testing-12-testers/)
- [Concepto SIC, 2026](https://enlegislacion.com/images/normatividad/04/sic_625951_26.pdf)
- [Guía de la Ley 1581](https://secureprivacy.ai/blog/colombia-data-protection-law)

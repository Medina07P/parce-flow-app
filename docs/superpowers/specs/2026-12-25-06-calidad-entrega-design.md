# Spec 06: Calidad y entrega

**Fecha:** 2026-12-25 · **Estado:** aprobado el 2026-12-25

## 1. Proceso (ISO/IEC 29110, perfil Básico)

| Actividad | Dónde queda la evidencia |
|---|---|
| Gestión del proyecto | Plan maestro y tablero del repositorio |
| Análisis de requisitos | Spec 01 e historias |
| Arquitectura y diseño | Specs 02 a 05 y ADR |
| Construcción | Ramas y pull requests |
| Integración y pruebas | Resultados de CI |
| Entrega | Etiquetas de versión y notas de cambios |

Se usa como guía; no hay certificación.

## 2. Trabajo entre dos

- Kanban con un máximo de una historia en curso por persona, en iteraciones de dos semanas.
- Cada iteración cierra con una demostración y una revisión de lo que mejorar.
- Ramas `feature/*` desde `develop`; el otro revisa el pull request. `main` recibe solo versiones.
- Commits con formato convencional (`feat:`, `fix:`, `docs:`).

**Lista para empezar:** la historia tiene criterios de aceptación y requisitos enlazados.

**Terminada:** pruebas en verde, revisada, documentación al día, sin secretos ni datos personales, y probada en un celular.

## 3. Skills en el desarrollo

| Momento | Skill |
|---|---|
| Planear una historia | `superpowers:writing-plans` |
| Programar | `superpowers:test-driven-development` |
| Diseñar e implementar interfaz | `frontend-design` e `impeccable` |
| Antes de integrar | `superpowers:verification-before-completion`, revisión de código y de seguridad |

## 4. Integración y entrega continuas

| Disparador | Pasos |
|---|---|
| Pull request | Formato, `clippy`, pruebas con PostgreSQL, lint y tipos de la web, auditoría de dependencias, búsqueda de secretos |
| Integrar en `develop` | Desplegar al entorno de pruebas y correr extremo a extremo |
| Etiqueta en `main` | Construir la imagen, migrar, desplegar a producción y verificar |

- Las migraciones son compatibles con la versión anterior: primero se agrega, después se retira.
- Para volver atrás se redespliega la revisión anterior en Cloud Run.
- El repositorio es privado: se vigilan los minutos gratuitos de GitHub Actions y se guarda en caché la compilación de Rust.

## 5. Entornos

| Entorno | Web | API | Base |
|---|---|---|---|
| Local | Vite | `cargo run` | Rama o proyecto de desarrollo en Neon |
| Pruebas | Dirección `workers.dev` | Servicio aparte en Cloud Run | Proyecto de pruebas en Neon |
| Producción | `parceflow.com` | `parceflow.com/v1` | Proyecto de producción en Neon |

Cada entorno publicado tiene sus propios secretos. Pruebas reutiliza el proyecto de Firebase de desarrollo; producción tiene el suyo ([spec 06a](2026-12-26-06a-despliegue-design.md)).

## 6. Verificación de la calidad (ISO/IEC 25010)

| Requisito | Cómo se comprueba | Cuándo |
|---|---|---|
| RNF-01 | Reservas simultáneas a la misma franja | Cada pull request |
| RNF-02 | Prueba de carga con k6 | Antes de cada versión |
| RNF-03 | Pruebas de aislamiento y RLS | Cada pull request |
| RNF-04 | Pruebas de límites | Cada pull request |
| RNF-05 | Prueba con usuarios y revisión automática de accesibilidad | Por pantalla |
| RNF-06 | Monitor externo de disponibilidad | Continuo |
| RNF-07 | Restaurar un respaldo | Cada mes |
| RNF-08 | Cobertura y dependencias entre crates | Cada pull request |
| RNF-09 | Extremo a extremo en varios navegadores | Antes de cada versión |
| RNF-10 | Pruebas con otra moneda y zona horaria | Cada pull request |

## 7. Operación

- Registros estructurados con un identificador por petición y sin datos personales.
- Alertas: errores del servidor, cuotas al 70 %, gasto y respaldo fallido.
- Un monitor que consulte la base a cada rato la mantendría despierta: vigila una ruta que no la toca.
- Cada incidente deja una nota breve: qué pasó, impacto, causa y corrección.

## 8. Versiones

Versionado semántico. El MVP sale como `1.0.0` cuando la barbería piloto completa cuatro semanas.

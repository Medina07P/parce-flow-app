# Skill `arquitectura-base`

**Fecha:** 2026-12-25 · **Estado:** construida y probada en los dos modos (`~/.claude/skills/arquitectura-base/`)

## Objetivo

Una skill para revisar la arquitectura de un proyecto existente o definir uno desde cero.

## Modos

| Modo | Cuándo | Qué entrega |
|---|---|---|
| Auditar | Ya hay código | Informe con hallazgos (evidencia con archivo y línea, severidad y característica de ISO/IEC 25010) y plan de mejora priorizado. No modifica el código |
| Definir | Proyecto desde cero | Preguntas de una en una, plan maestro, specs, ADR, diagramas y primer plan de implementación |

## Lecciones que debe incluir

- Preguntar primero por costo, equipo y restricciones del equipo de trabajo (por ejemplo, no poder usar Docker).
- Verificar precios, versiones y normas en la fuente y marcar lo no confirmado.
- Comprobar que los diagramas se dibujen.
- No programar antes de que el usuario apruebe los specs.

## Referencias de calidad

ISO/IEC 25010, ISO/IEC 29110, NIST CSF 2.0 y NIST SSDF. Clean Code, SOLID, patrones solo donde resuelvan algo, casos de uso y UML / C4.

## Ubicación

Carpeta personal de skills (`~/.claude/skills/arquitectura-base/`). Copia en un repositorio aparte solo si se va a compartir. No va dentro de parce-flow.

## Construcción y prueba

Con `superpowers:writing-skills`, incluidas las pruebas con subagentes (aprobadas por el usuario): una prueba corta por modo, comparando con y sin la skill. Para el modo Auditar se usa `barberia-reservas`, solo en lectura.

## Antecedentes

Se vieron, sin revisar su contenido, `sharaf/software-architecture-audit` y los auditores de `levnikolaevich/claude-code-skills`. El ejemplo de referencia del modo Definir son los documentos de planeación de parce-flow (rama `feature/plan-maestro`).

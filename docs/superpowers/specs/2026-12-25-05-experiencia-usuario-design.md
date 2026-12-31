# Spec 05: Experiencia de usuario

**Fecha:** 2026-12-25 · **Estado:** aprobado el 2026-12-25. Cubre el MVP.

## 1. Principios

1. **Primero el celular.** Todo se puede hacer con una mano en 360 px de ancho.
2. **Reservar sin fricción:** sin cuenta, en una sola página.
3. **La agenda se entiende de un vistazo.**
4. **Lenguaje cercano y claro,** en español y de tú.
5. **Lista para empaquetar:** áreas seguras, botones de al menos 44 px y nada que dependa del cursor.

## 2. Mapa del sitio

```mermaid
flowchart TB
  raiz[parceflow.com]
  raiz --> publica["/b/barberia: reservar"]
  raiz --> legal["/legal: privacidad y términos"]
  raiz --> entrar["/entrar"]
  entrar --> panel["/b/barberia/panel"]
  entrar --> admin["/admin"]
  panel --> agenda[Agenda]
  panel --> solicitudes[Solicitudes]
  panel --> clientes[Clientes]
  panel --> ajustes[Ajustes: servicios, barberos, accesos, QR]
  admin --> barberias[Barberías y pagos]
```

El barbero solo ve Agenda. En la raíz habrá una página sencilla de presentación.

## 3. Reservar (cliente)

```text
┌──────────────────────────┐
│ [FF]  Nombre barbería    │
├──────────────────────────┤
│ 1. Servicio              │
│ ( Corte      $20.000 )   │
│ ( Corte+barba $30.000 )  │
│ 2. Barbero               │
│ (Cualquiera) (Andrés)    │
│ 3. Día                   │
│ [Hoy][26][27][28] →      │
│ 4. Hora                  │
│ [9:00][9:30][ocupada]    │
│ 5. Tus datos             │
│ Nombre y apellido [____] │
│ Celular           [____] │
│ Nota (opcional)   [____] │
│ [ ] Autorizo mis datos   │
├──────────────────────────┤
│ Corte · mié 9:00 · 20 mil│
│ [   Confirmar reserva  ] │
└──────────────────────────┘
```

- Cada paso aparece al completar el anterior; el resumen queda fijo abajo.
- Las horas ocupadas se ven apagadas y con texto, no solo con color.
- Si la hora se ocupa al confirmar, se conservan los datos y se ofrecen las horas cercanas.
- Al terminar: resumen, botón de calendario y botón de WhatsApp.

## 4. Agenda (dueño y barbero)

```text
┌──────────────────────────┐
│ ‹  Hoy, 25 dic  ›   [+]  │
│ 8 citas · 2 por confirmar│
├──────────────────────────┤
│ (Todos) (Andrés) (Julián)│
│ 9:00  ▌Santiago · Corte  │
│ 9:30  ▌Libre             │
│ 10:00 ▌Felipe · Barba    │
│        ⏳ Por confirmar  │
├──────────────────────────┤
│ Agenda Solicitudes Más   │
└──────────────────────────┘
```

- En pantallas anchas se muestra una columna por barbero.
- Tocar un espacio libre abre una cita nueva con hora y barbero puestos.
- Tocar una cita abre una hoja con las acciones: confirmar, atender, reprogramar, cancelar y WhatsApp.
- Cancelar y eliminar piden confirmación en un diálogo que dice qué va a pasar.

## 5. Primer uso del dueño

Lista guiada: agregar servicios, agregar barberos con su horario, probar una reserva y descargar el QR. La agenda muestra lo que falta mientras no esté completa.

## 6. Superadministrador

Lista de barberías con estado, fecha hasta la que está paga y acciones: crear, registrar pago, suspender y reactivar. Las vencidas aparecen primero.

## 7. Estados que toda pantalla resuelve

| Estado | Qué se muestra |
|---|---|
| Cargando | Esqueleto del contenido |
| Vacío | Qué es esto y el siguiente paso |
| Error | Qué pasó y un botón para reintentar |
| Sin conexión | Aviso visible; no se pierde lo escrito. El panel además guarda y sincroniza ([07e](2026-12-25-07e-sin-conexion-design.md)) |
| Sin permiso | Explicación y cómo pedir acceso |

## 8. Sistema de diseño

- **Componentes:** Tailwind CSS con componentes accesibles de Radix (shadcn/ui).
- **Marca:** parce-flow es neutra para que cada barbería se sienta propia; se muestra su nombre y sus iniciales. Logo y colores por barbería quedan para después.
- **Color:** base neutra, un color de acento y colores de estado que siempre van con texto o icono.
- **Iconos:** iconos SVG o badges. No se usan emojis ni stickers.
- **Temas:** claro y oscuro, con variables de diseño. Hay un control para elegir entre claro, oscuro o el del sistema (por defecto), disponible en la reserva y en los paneles; la elección se recuerda en el dispositivo.
- **Accesibilidad:** WCAG 2.2 AA, navegación con teclado, foco visible y etiquetas en todos los campos.

El diseño y la implementación de la interfaz se hacen con las skills `frontend-design` e `impeccable`.

## 9. Cómo se valida

Antes de programar cada pantalla se hace un prototipo navegable. Lo prueban al menos un barbero y tres clientes: reservar en menos de 2 minutos sin ayuda (RNF-05).

## 10. Aspecto visual

Aprobado el 2026-12-25 sobre el [prototipo de 07a](../../prototipos/07a/index.html).

En el panel, el acceso y la administración lo reemplaza el [spec 14](2026-12-30-14-rediseno-panel-design.md) (2026-12-30).

- **Idea:** la chiva. Franja de cuatro colores con greca arriba, placa de la barbería con sus iniciales como tabla de destino y las horas de la agenda como bancas. Sin clichés de barbería; el color fuerte queda en la franja y la placa.
- **Tipografía:** Bricolage Grotesque en títulos y Figtree en el texto.
- **Logo:** provisional, `parce-flow` escrito con el guion en rojo.

| Token | Claro | Oscuro |
|---|---|---|
| `--fondo` | `#f5f7fc` | `#0f1426` |
| `--superficie` | `#ffffff` | `#19203a` |
| `--texto` | `#16213a` | `#eef1fb` |
| `--suave` | `#4d5875` | `#a9b3d1` |
| `--borde` | `#c9d1e4` | `#38436c` |
| `--acento` | `#1f3fb8` | `#ffc21a` |
| `--sobre-acento` | `#ffffff` | `#16213a` |
| `--bien` | `#146c43` | `#6fdca6` |
| `--alerta` | `#8a4b00` | `#ffc763` |
| `--peligro` | `#b3232f` | `#ff9a9f` |

Franja: amarillo `#ffc21a`, rojo `#e0393e`, verde `#168a5f` y azul `#1f3fb8` (`#6d8bff` en oscuro).

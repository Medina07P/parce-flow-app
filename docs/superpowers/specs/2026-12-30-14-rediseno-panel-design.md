# Spec 14: rediseño del panel

Fecha: 2026-12-30. Diseño aprobado por el usuario sobre la variante «B1 en negro» ([prototipo](../../prototipos/14/index.html)).

Reemplaza el aspecto «chiva» del spec 05 §10 en el panel, el acceso y la administración.

## 1. Alcance

| Superficie | Qué pasa |
|---|---|
| Panel, «Entrar» y administración | Diseño nuevo completo |
| Páginas del cliente (reserva, cita, página del barbero, privacidad) | Heredan los neutros, las formas y los botones. Conservan la franja y la paleta de su barbería (spec 13) |

La identidad de parce-flow y la de cada barbería quedan separadas: la paleta que elige una barbería nunca cambia el panel.

## 2. Colores

| Token | Oscuro | Claro | Uso |
|---|---|---|---|
| `--fondo` | `#0B0B0C` | `#F4F4F2` | Fondo |
| `--superficie` | `#18181A` | `#FFFFFF` | Tarjetas y barra inferior |
| `--superficie-2` (nuevo) | `#242427` | `#EBEBE8` | Cajas de icono, píldoras de hora |
| `--borde` | `#333337` | `#DADAD5` | Bordes y divisores |
| `--texto` | `#F6F6F4` | `#141414` | Texto |
| `--suave` | `#ADADB2` | `#55555A` | Texto secundario |
| `--acento` | `#FFC21A` | `#141414` | Cifras, texto destacado y foco |
| `--sobre-acento` | `#16130A` | `#FFFFFF` | Texto sobre `--acento` |
| `--relleno` (nuevo) | `#FFC21A` | `#FFC21A` | Rellenos: botón principal, día elegido, hora en curso, botón flotante, anillo |
| `--sobre-relleno` (nuevo) | `#16130A` | `#16130A` | Texto sobre el relleno |
| `--icono-fondo` (nuevo) | `#242427` | `#FFEFC2` | Caja de los iconos del menú |

`--bien` y `--peligro` no cambian. `--alerta` en claro pasa a `#141414`, y sus insignias van con fondo amarillo.

- El amarillo solo se usa como relleno o como detalle gráfico. En tema claro nunca es color de texto: oscurecido se ve café, y el usuario lo rechazó.
- Verde: estados positivos. Rojo: errores y acciones destructivas.
- El estado activo no depende solo del amarillo: lo acompañan el peso o el color del texto y `aria-current` o `aria-pressed`. El amarillo sobre blanco no alcanza 3:1.
- El cliente con la paleta `chiva` conserva su acento azul en tema claro.
- En las páginas del cliente, `--relleno` es el acento de la barbería.

## 3. Tipografía, forma y marca

- Tipografías sin cambio: Bricolage Grotesque en títulos y cifras, Figtree en el texto.
- Tarjetas sin borde, radio de 22 px; en tema claro, sombra suave.
- Días de la semana y píldoras de hora con radio completo.
- Controles de al menos 44 px.
- Logo: tres barras de largo decreciente (amarillo `#FFC21A`, azul `#6D8BFF`, rojo `#E0393E`) y «parce-flow» en Bricolage. Reemplaza el logo provisional con el guion en rojo.
- El logo y el control de tema van en el encabezado de todo el panel salvo la agenda, que deja el espacio a las citas.
- Iconos lineales SVG (lucide). Sin emojis.

## 4. Barra inferior

Las tres secciones de hoy (Agenda, Solicitudes, Más). La activa lleva una línea amarilla de 3 px arriba y el texto en `--texto`. Las solicitudes pendientes conservan su contador.

## 5. «Más»

De arriba a abajo, para el dueño:

1. Iniciales, nombre de la barbería y estado del día («Abierto · cierra 7:00 p. m.» o «Cerrado hoy»).
2. Aviso de suscripción, solo cuando no está al día.
3. Tarjeta de ingresos de hoy, con la próxima cita y un anillo de citas atendidas sobre el total.
4. Dos cifras: solicitudes pendientes y clientes registrados.
5. Mosaico de dos columnas: Barberos (disponibles hoy), Servicios (activos), Clientes, Permisos (próxima ausencia), Mi página, Ajustes.
6. Salir.

- Sin citas hoy, el anillo se ve vacío y la tarjeta dice «Sin citas hoy».
- Mientras falte configurar la barbería, los pasos 1 a 3 reemplazan los puntos 3 y 4, con el estilo nuevo.
- Para el barbero: la tarjeta muestra su turno de hoy y su próxima cita, sin ingresos; no hay cifras; el mosaico tiene Mi horario, Mis permisos, Mi perfil y Servicios.

## 6. Agenda

- Título con la fecha y flechas de día anterior y siguiente, como hoy.
- Cápsulas con los siete días de la semana de la fecha elegida; tocar una abre ese día. «Volver a hoy» se conserva.
- Selector de barbero y columnas en pantallas anchas, sin cambio de comportamiento.
- Cada cita: píldora con hora de inicio y fin, estado, nombre, servicio y precio. Si tiene celular, un botón de WhatsApp con el mismo mensaje que la hoja de la cita. Tocar la tarjeta abre la hoja.
- Los huecos libres se ven como renglón punteado con «Agendar».
- Botón flotante de nueva cita, solo con permiso de agendar.
- El bloque de cuatro cifras sale de la agenda. Queda una línea «9 citas · 2 por confirmar»; en un día distinto de hoy, el dueño ve además los ingresos de ese día.

## 7. Datos

| Dato | Origen |
|---|---|
| Citas, por confirmar, atendidas, ingresos | `resumen` de la agenda, ya existe |
| Próxima cita | Citas de la agenda de hoy |
| Estado del día y barberos disponibles | Horarios y permisos aprobados, ya existen |
| Próxima ausencia | Permisos, ya existe |
| Total de clientes | **Nuevo:** el backend debe entregarlo |

Los ingresos siguen llegando solo al dueño. Si un dato de «Más» no carga, su tarjeta muestra un guion y el resto de la pantalla funciona.

## 8. Fuera de alcance

- Vista previa de «Mi página» antes de guardar. Ya existe el enlace a la página publicada.
- Rediseño propio de las páginas del cliente.
- Gráficas de ingresos (spec 11).

## 9. Entrega por tandas

La tanda 1 fue su propio pull request. Las tandas 2 a 4 van juntas en uno solo (decidido el 2026-12-30). Cada una deja la aplicación usable.

1. Colores, logo, componentes base y barra inferior.
2. «Más» del dueño y del barbero, con el total de clientes.
3. Agenda.
4. Repaso del resto de pantallas.

## 10. Pruebas

- La prueba de contraste de paletas cubre también los tokens del panel en los dos temas.
- Las pruebas de «Más», agenda y menú se ajustan a la estructura nueva sin perder lo que comprueban.
- Revisión a 360 px, en los dos temas.

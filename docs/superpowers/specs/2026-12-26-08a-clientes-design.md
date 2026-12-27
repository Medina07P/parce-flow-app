# Spec 08a: Clientes

**Fecha:** 2026-12-26 · **Estado:** spec y prototipo aprobados el 2026-12-26; implementado el 2026-12-26. Entra en el MVP (historia 7).

Es la parte del spec 08 que entra en el MVP. Amplía los specs [01](2026-12-25-01-vision-requisitos-design.md), [03](2026-12-25-03-seguridad-cumplimiento-design.md) y [04](2026-12-25-04-dominio-diseno-design.md).

## 1. Requisitos

- **RF-22** La ficha se crea al reservar o agendar con celular, identificada por el celular dentro de cada barbería. Ya se cumple.
- **RF-23** El dueño busca clientes y ve sus datos, su nota e historial. «Preferencias» es una nota de gustos más un resumen calculado.
- **RF-24** El dueño anonimiza a un cliente que lo solicite.

## 2. Permisos

| Acción | Barbero | Dueño |
|---|---|---|
| Lista, búsqueda, ficha, resumen e historial | No | Sí |
| Ver y editar la nota | Solo desde una cita suya | De cualquiera |
| Anonimizar | No | Sí |

Cada caso de uso lo comprueba en el servidor y RLS lo respalda.

## 3. Pantallas

### Lista (Más → Clientes, solo el dueño)

Cada renglón muestra nombre, celular y última visita. Ordenada por la última visita; quien todavía no tiene, va al final, del más nuevo al más antiguo. Busca por nombre, apellido o celular, sin distinguir mayúsculas ni tildes. Llegan 50 y un botón trae más.

### Ficha

1. Nombre, celular y botón de WhatsApp.
2. Nota de gustos.
3. Resumen.
4. Citas por venir: reservadas o confirmadas cuya hora no ha pasado. Cada una abre su cita.
5. Historial: las demás, de la más reciente a la más antigua, con fecha, servicio, barbero, valor y estado.
6. Anonimizar.

### Resumen

Se calcula al abrir la ficha; no se guarda.

| Dato | Cómo sale |
|---|---|
| Barbero y servicio más frecuentes | De las citas atendidas; en empate, el más reciente |
| Última visita | La cita atendida más reciente |
| Inasistencias | Citas marcadas «No asistió» |

Sin citas atendidas se dice que todavía no hay visitas.

## 4. Nota de gustos

- Texto de hasta 300 caracteres. Vacía la quita.
- Bajo el campo: «Solo gustos del corte. No anotes datos de salud ni opiniones sobre la persona».
- Muestra quién la cambió por última vez y cuándo.
- El dueño la edita en la ficha. El barbero la ve y la edita en la hoja de una cita suya, también de una pasada.
- Quien guarda envía el texto que estaba viendo. Si ya cambió, no se sobrescribe: se muestra el nuevo.
- Una cita sin ficha no tiene nota.
- El cliente nunca la ve: ni al reservar ni en el enlace de la cita.

## 5. Anonimizar

1. Si hay citas por venir, se muestran y no se puede continuar hasta cancelarlas o que pasen. Las pasadas que nadie marcó no lo impiden.
2. Pide confirmación y avisa que no se puede deshacer.
3. En una sola transacción, con el mismo candado por celular que usa la reserva:
   - se elimina la ficha (nombre, celular y nota);
   - se borran nombre, apellido y comentarios de todas sus citas y se desligan de la ficha;
   - cada una queda marcada como anonimizada y conserva fecha, barbero, servicio, valor y estado.
4. En la agenda, esas citas dicen «Cliente eliminado».
5. Sus enlaces responden `cita_no_encontrada`, como manda el spec 07f.
6. La auditoría registra quién y cuándo, sin datos del cliente.
7. Si la persona vuelve a reservar, nace una ficha nueva, sin historial.

Las citas agendadas sin celular no están ligadas a ninguna ficha y este borrado no las alcanza. Se anonimizan con la tarea de retención, que queda para después.

Los respaldos cifrados la conservan hasta 12 meses (spec 03); la pantalla de confirmación no promete otra cosa.

## 6. Contrato de la API (`/v1/barberias/{id}`)

| Método y ruta | Acceso |
|---|---|
| `GET /clientes?buscar=&pagina=` | Dueño |
| `GET /clientes/{cliente}` | Dueño |
| `PUT /clientes/{cliente}/nota` | Dueño |
| `GET /citas/{cita}/nota` | Dueño; barbero solo sus citas |
| `PUT /citas/{cita}/nota` | Dueño; barbero solo sus citas |
| `DELETE /clientes/{cliente}` | Dueño |

Los cambios llevan `Idempotency-Key` (spec 07e). Errores nuevos: `nota_cambio` y `cliente_con_citas` (409). Un cliente ajeno o inexistente responde `no_encontrada`.

## 7. Pruebas

- Un barbero no lista clientes, no abre fichas y no lee ni cambia la nota de una cita ajena.
- Nada de una barbería se ve ni se cambia desde otra.
- Guardar sobre una nota que ya cambió no la pisa.
- Con una cita por venir no se anonimiza, aunque se llame a la API directamente.
- Después de anonimizar no queda el nombre, el celular ni los comentarios en ficha, citas ni auditoría; el enlace no abre; los ingresos no cambian.
- Reservar a la vez que se anonimiza no deja una cita a medias.

## 8. Fuera de este spec

Anotado en [pendientes](../pendientes.md): anonimización automática a los 24 meses, unir fichas repetidas, editar nombre o celular, crear clientes a mano y exportar. Bonos, fidelidad, accesos temporales y pedidos siguen en el spec 08.

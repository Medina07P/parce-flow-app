# Spec 27: editar clientes

Origen: un nombre o un celular mal anotado no se puede corregir, ni siquiera cuando el cliente
vuelve a reservar. Amplía el [spec 08a](2026-12-26-08a-clientes-design.md).

## 1. Decisiones

- El dueño corrige nombre, apellido y celular desde la ficha. El barbero no.
- Un celular que ya tiene otra ficha se rechaza: no se unen fichas.

## 2. Pantalla

En la ficha, «Editar» abre una hoja con nombre, apellido y celular, y «Guardar» y «Cancelar».

## 3. Reglas

- Nombre obligatorio (hasta 80), apellido opcional (hasta 80). El celular se valida igual que al
  agendar.
- Celular de otra ficha: no se guarda y dice de quién es, «Ese celular ya es de Juan Pérez».
- El nombre y el apellido corregidos pasan a las citas de la ficha que tenían los anteriores, y
  a sus calificaciones. Una cita reservada con otro nombre desde ese celular (el papá que reserva
  para el hijo) se queda como está.
- Cambiar el celular conserva historial, sellos, premios, cumpleaños y nota. Desde ahí, el
  WhatsApp va al número nuevo.
- Quien reserve después con el número viejo tendrá una ficha nueva.
- La auditoría registra quién y cuándo, sin datos del cliente.

## 4. Cómo se construye

- `PUT /v1/barberias/{id}/clientes/{cliente}`, solo dueño, con `Idempotency-Key`. Errores:
  `celular_repetido` (409) y `no_encontrada` para un cliente ajeno o inexistente.
- Una migración con una función en la base que hace todo en una transacción, con el candado por
  celular de la reserva (el viejo y el nuevo).
- La versión anterior de la API sigue funcionando: la migración solo agrega la función.
- Cambia el contrato de la API: actualizarlo y regenerar los tipos de `web/`.

## 5. Pruebas

- Un barbero no puede editar, y no se edita un cliente de otra barbería.
- Un celular repetido se rechaza y no cambia nada.
- La cita con otro nombre lo conserva; las demás quedan con el corregido.
- La hoja entra en `e2e/pantallas.spec.ts`.

## 6. Fuera de alcance

- Unir fichas repetidas.
- Crear clientes a mano.

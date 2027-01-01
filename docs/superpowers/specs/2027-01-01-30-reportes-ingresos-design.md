# Spec 30: reportes de ingresos

Origen: la caja dice cómo va el día, pero no cómo va la semana o el mes frente al anterior. Es la
primera parte del [spec 11](2026-12-25-11-reportes-design.md); el resto sigue en borrador.

## 1. Decisiones

- El dueño ve el total de la barbería y cada barbero.
- El barbero ve solo lo suyo: lo que produjo, no su comisión.
- No depende de la caja.

## 2. Pantalla

«Más → Reportes», con dos pestañas, «Semana» y «Mes». Abre en el periodo actual y tiene flechas
para ver los anteriores.

Muestra el total cobrado, el número de citas y la comparación («12 % más que la semana pasada»).
El dueño ve debajo cada barbero con esas mismas tres cosas.

## 3. Reglas

- Cuentan las citas atendidas, por lo cobrado: con el descuento de premio o cumpleaños ya
  restado.
- La semana va de lunes a domingo, en la zona horaria de la barbería.
- El periodo en curso se compara hasta el mismo día del anterior: un miércoles, de lunes a
  miércoles contra lunes a miércoles. Si el mes anterior es más corto, hasta su último día.
- Los periodos cerrados se comparan completos.
- Si antes no hubo ingresos, no se muestra porcentaje.

## 4. Cómo se construye

- Una ruta nueva que calcula al abrir. El servidor limita al barbero a sus citas.
- Sin migración. La comparación de periodos es una función pura en `domain`.
- Cambia el contrato de la API: actualizarlo y regenerar los tipos de `web/`.

## 5. Pruebas

- Un barbero no ve cifras de otro ni el total, aunque llame a la API.
- Una cita cancelada o sin asistencia no suma.
- Una cita cerca de la medianoche cae en su día.
- La comparación a mitad de periodo y entre meses de distinto largo.
- La pantalla entra en `e2e/pantallas.spec.ts`.

## 6. Fuera de alcance

- Por servicio, horas pico y huecos: sirven con meses de historia.
- Inasistencias y clientes que no vuelven: ya están en la ficha y en «Por invitar».
- Gráficas y descarga.

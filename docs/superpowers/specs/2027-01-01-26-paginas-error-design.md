# Spec 26: páginas de error y 404

Origen: hoy una dirección que no existe lleva al inicio sin avisar, y un fallo al pintar una
pantalla deja la página en blanco.

## 1. Decisiones

- Una dirección que no existe muestra su propia página; ya no redirige sola.
- Un fallo al pintar muestra una pantalla con salida, sin detalles técnicos.

## 2. Página no encontrada

- Texto: «No encontramos esta página», con el botón «Ir al inicio».
- Conserva la dirección escrita, para que la persona vea qué abrió.
- No se indexa en buscadores.
- Usa el encabezado con la marca de parce-flow.

## 3. Algo falló

- Título «Algo falló», con «Recargar» e «Ir al inicio».
- No muestra el mensaje del error ni la traza.
- Se limpia al cambiar de pantalla: «Ir al inicio» o el botón de atrás vuelven a una pantalla que
  funciona.
- Cubre cualquier pantalla de la aplicación, las del equipo y las del cliente.

## 4. Cómo se construye

- La ruta `*` de `web/src/App.tsx` deja de usar `Navigate` y pinta la página nueva.
- Un límite de errores de React envuelve las rutas, dentro del enrutador, y se reinicia cuando
  cambia la dirección. No depende del estado de la aplicación para pintarse.
- Sin cambios en la API, la base de datos ni el Worker.

## 5. Pruebas

- Dirección desconocida: muestra la página, no cambia la dirección y pide no indexarse.
- Un componente que falla muestra «Algo falló»; al navegar, la pantalla siguiente se ve normal.
- Las dos pantallas entran en `e2e/pantallas.spec.ts`: 360 px y controles de al menos 44 px.

## 6. Fuera de alcance

- Registrar el error (spec 28).
- Responder con estado HTTP 404: la web es de una sola página y el Worker sigue contestando 200.

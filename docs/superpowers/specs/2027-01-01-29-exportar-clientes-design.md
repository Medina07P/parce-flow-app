# Spec 29: exportar clientes

Origen: el dueño no tiene cómo llevarse su lista de clientes ni guardar una copia.

## 1. Decisiones

- Solo el dueño la descarga, desde «Clientes».
- Archivo CSV con nombre, apellido, celular, última visita y número de visitas.

## 2. Pantalla

«Descargar lista». Antes de descargar avisa: «El archivo tiene datos personales de tus clientes.
Guárdalo bien y úsalo solo para atenderlos».

## 3. Reglas

- Salen todos los clientes, no solo los de la búsqueda. Los anonimizados no salen.
- Una visita es una cita atendida. Sin visitas, la fecha queda vacía y el número en 0.
- Abre en Excel y en Hojas de cálculo de Google con las tildes correctas, y el celular se ve como
  texto.
- Los nombres los escribe cualquiera al reservar: un texto que la hoja de cálculo tomaría como
  fórmula se guarda como texto.
- La auditoría registra quién lo descargó y cuándo.

## 4. Cómo se construye

- Una ruta nueva, solo dueño, que arma el archivo en el servidor. Sin migración.
- Cambia el contrato de la API: actualizarlo y regenerar los tipos de `web/`.

## 5. Pruebas

- Un barbero no puede descargar y no salen clientes de otra barbería.
- Un nombre que empieza por `=`, `+`, `-` o `@` queda como texto.
- El botón entra en `e2e/pantallas.spec.ts`.
- A mano, en un iPhone con la aplicación instalada: que el archivo se descargue.

## 6. Fuera de alcance

- Importar clientes: exige tener la autorización de cada persona.
- Elegir columnas o filtrar: se hace en la hoja de cálculo.
- PDF.

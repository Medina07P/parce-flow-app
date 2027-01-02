# Cambios

Cada versión es una etiqueta en `main` que se publicó en [parceflow.com](https://parceflow.com).

## v2.4.0 · 2027-01-02

### Agregado

- Los trabajos del portafolio se ven y reproducen dentro de la página, pasando de uno a otro con
  flechas, teclado o deslizando.
- Se puede publicar desde Facebook, Drive y cualquier otro enlace `https`, incluidos archivos de
  video `.mp4` y `.webm`.

### Cambiado

- Política de privacidad 2027-01-02: al reproducir o abrir un enlace, ese sitio puede recibir datos
  del dispositivo.

### Corregido

- La agenda ya no ofrece confirmar ni recordar por WhatsApp una cita cuya hora ya llegó.
- Las direcciones que no existen responden con HTTP 404.
- Cloudflare ya no intenta inyectar su analítica, que la política de seguridad bloqueaba.
- La web tiene `robots.txt` y `sitemap.xml`.
- El correo y el teléfono de las páginas legales son más fáciles de tocar.

## v2.3.0 · 2027-01-01

### Agregado

- Manual de ayuda con buscador, distinto para el dueño, el barbero y el cliente.
- Lista de espera: el cliente pide aviso cuando el día está lleno y el equipo lo ve en la agenda.
- Reportes de ingresos por semana y mes, frente al período anterior.
- Editar nombre, apellido y celular de un cliente desde su ficha, y descargar la lista de clientes.
- Sugerencia de clientes registrados al agendar.
- Cumpleaños desde «Mi cuenta».
- Página propia para las direcciones que no existen y pantalla «Algo falló».
- Registro de errores del navegador, con aviso a la administración.

### Corregido

- Desde el registro de barbería se puede volver al perfil de cliente.

## v2.2.0 · 2027-01-01

### Agregado

- «Atendida» y «No asistió» dejan libre para el equipo el tiempo que sobró de la cita, sin mover las demás. La reserva en línea no cambia.

## v2.1.1 · 2027-01-01

### Corregido

- La instalación se ofrece en todas las pantallas y funciona en reservas y citas.
- El aviso de instalar vuelve a salir en cada entrada, y ya no tapa botones ni desborda pantallas angostas.

## v2.1.0 · 2027-01-01

### Agregado

- Botón propio para instalar la app en el perfil del cliente, la cita y «Más».

## v2.0.0 · 2026-12-31

### Agregado

- Cuenta del cliente, opcional: historial, mis barberías, favoritas, «Reservar de nuevo», foto de perfil y «Mi corte».
- Registro propio de la barbería con prueba de 7 días, «Pedir premium», servicios sugeridos y textos para compartir el enlace.
- Embudo, filtros y avisos para el superadministrador.
- Cambiar la hora desde el enlace de la cita, varios servicios en una cita e inasistencias visibles.
- Fidelidad con sellos y premio, y cortesía de cumpleaños.
- Recordatorios para volver y lista «Por invitar».
- Caja: medio de pago, comisiones, vales, gastos, pagos a barberos y «Mi caja».

### Corregido

- El respaldo verifica el certificado de la base.

## v0.1.0 · 2026-12-31

Primera versión publicada.

### Agregado

- Acceso con Google o correo, roles y datos aislados por barbería.
- Administración de barberías y pagos.
- Servicios, barberos, horarios, descansos y permisos.
- Reserva en línea sin cuenta, por enlace o QR, y enlace de la cita para confirmar o cancelar.
- Agenda por día y por barbero: agendar, mover, asistencia y citas afectadas por un permiso.
- Fichas de clientes con nota de gustos y anonimización.
- Página de cada barbero con portafolio, página de la barbería con colores, logo y portada, y calificaciones.
- Web instalable, notificaciones push al cliente y al equipo, y trabajo sin conexión.
- Tema claro y oscuro, política de datos, términos y página de inicio.

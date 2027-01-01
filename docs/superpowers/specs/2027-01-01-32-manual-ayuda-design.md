# Spec 32: manual de ayuda

Origen: con registro propio y 7 días de prueba, quien se traba y no tiene a quién preguntar no
vuelve. Se construye de último, sobre las pantallas ya terminadas.

## 1. Decisiones

- Una sección «Ayuda» dentro de la aplicación, no un documento ni videos.
- Soporte por WhatsApp al 301 451 8350 y, debajo, por correo a `soporte@parceflow.com`.

## 2. Pantalla

La página `/ayuda`, a la que se llega desde «Más» y desde el pie de la página de reservas.

Preguntas por tema («¿Cómo anoto una cita?») que se despliegan con pasos numerados, y un
buscador que no distingue tildes ni mayúsculas. Cada respuesta tiene su propia dirección, para
poder enviarla.

## 3. Quién ve qué

| Quién | Temas |
|---|---|
| Dueño | Primeros pasos, servicios y horarios, barberos y permisos, agenda, clientes, caja, fidelidad, mi página y enlace, reportes, lista de espera, avisos, sin conexión, instalar, prueba y plan |
| Barbero | Agenda, citas y clientes, horario, permisos, mi caja, perfil y portafolio, avisos, sin conexión, instalar |
| Cliente o visitante | Reservar, cambiar o cancelar, lista de espera, avisos, mi cuenta, premios, instalar y cómo registrar una barbería |

## 4. Contacto

Al final: «Escríbenos por WhatsApp» y el correo. Los ven el dueño, el barbero y quien lee cómo
registrar una barbería. Al cliente se le dice que las dudas de su cita son con la barbería.

## 5. Cómo se construye

- Los textos van dentro de `web/`, sin API ni base de datos.
- `CLAUDE.md` suma la regla: al cambiar una pantalla se revisa su ayuda.
- Antes de publicar, crear `soporte@parceflow.com` en Email Routing y probar que llega.

## 6. Pruebas

- Cada quien ve sus temas.
- El buscador encuentra sin tildes.
- La dirección de una respuesta la abre desplegada.
- La página entra en `e2e/pantallas.spec.ts`.

## 7. Fuera de alcance

- Capturas y videos: quedan viejos con cada cambio de pantalla.
- Editar los textos desde «Administración»: cuesta más y solo lo usaría el superadministrador.
- Chat o asistente con IA: cobra por mensaje.

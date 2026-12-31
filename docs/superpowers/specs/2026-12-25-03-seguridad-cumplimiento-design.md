# Spec 03: Seguridad y cumplimiento

**Fecha:** 2026-12-25 · **Estado:** aprobado el 2026-12-25. No es asesoría legal.

## 1. Datos que se tratan

| Dato | De quién | Para qué | Conservación propuesta |
|---|---|---|---|
| Nombre, celular, nota de la cita | Cliente | Gestionar la reserva | Anonimizar tras 24 meses sin citas |
| Historial y preferencias | Cliente | Atención en la barbería | Igual que el anterior |
| Correo y nombre | Dueño y barbero | Acceso | Mientras exista la cuenta |
| Foto y descripción, publicadas ([07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md)) | Barbero | Que el cliente lo elija | Hasta que se quiten o el barbero salga de la barbería |
| Pagos (referencias, estado, valor) | Dueño | Cobro y contabilidad | Lo que exija la norma tributaria |
| Registros técnicos e IP | Todos | Seguridad | 90 días |

No se piden documentos de identidad, datos de salud ni datos de tarjetas. La nota de la cita advierte que no se escriba información sensible.

## 2. Roles frente a la Ley 1581

| Datos | Responsable | Encargado |
|---|---|---|
| Clientes de una barbería | La barbería | parce-flow |
| Cuentas y cobros de la plataforma | parce-flow | Proveedores |

Proveedores que tratan datos: Neon, Google (Cloud Run y Firebase), Cloudflare, Resend, Wompi y GitHub (ejecuta la tarea de respaldo, que cifra la copia antes de subirla a R2).

**Transferencia internacional:** la Circular 005 de 2017 de la SIC incluyó a Estados Unidos entre los países con nivel adecuado. Confirmar que siga vigente y revisar dónde trata datos cada proveedor.

**Titular de parce-flow:** su fundador, como persona natural. Los textos legales llevarán su identificación y canal de contacto.

## 3. Documentos a publicar

| Documento | Cuándo |
|---|---|
| Política de tratamiento de datos y aviso de privacidad | Antes del piloto |
| Autorización en el formulario de reserva | Antes del piloto |
| Contrato de transmisión de datos con cada barbería | Antes del piloto |
| Términos y condiciones del servicio | Antes del piloto |
| Condiciones de suscripción, cancelación y reembolso | Antes de cobrar |
| Política de cookies | Si se agregan cookies no esenciales |
| Página pública para pedir el borrado de la cuenta | Antes de publicar la app |

Texto base de la autorización, por validar con un abogado:

> Autorizo a {barbería} a tratar mi nombre y celular para gestionar mi cita y contactarme sobre ella, según la [política de tratamiento]. Puedo conocer, actualizar o pedir que se borren mis datos.

La casilla no viene marcada. Se guardan la fecha y la versión de la política aceptada. La publicidad necesita una autorización aparte.

## 4. Otras normas por confirmar

- **Ley 2300 de 2023:** limita horarios y frecuencia del contacto comercial y de cobranza (lunes a viernes de 7 a. m. a 7 p. m., sábados de 8 a. m. a 3 p. m.). Confirmar una cita que el cliente pidió no sería publicidad; escribir a clientes que no volvieron (spec 11) y cobrar mora sí deben respetarla. El sistema no ofrece esos mensajes fuera de horario.
- **Ley 1480:** derecho de retracto y reversión del pago en la suscripción, según si la barbería se considera consumidor.
- **RNBD, facturación electrónica, IVA y registro de marca:** dependen de la forma jurídica.

## 5. Flujo de datos y fronteras de confianza

```mermaid
flowchart LR
  subgraph publico[Zona no confiable]
    c([Cliente anónimo])
    e([Equipo])
    x([Atacante])
  end
  subgraph borde[Cloudflare]
    web[Web y Turnstile]
  end
  subgraph app[Zona de confianza]
    api[API]
    db[(PostgreSQL)]
  end
  subgraph terceros[Terceros]
    fb[[Firebase]]
    wp[[Wompi]]
    r2[(Respaldos en R2)]
  end
  c --> web
  e --> web
  web --> api
  x -.-> api
  api --> db
  api --> fb
  wp -->|webhook firmado| api
  db -->|copia cifrada| r2
```

## 6. Modelo de amenazas (STRIDE)

| Amenaza | Ejemplo | Control |
|---|---|---|
| Suplantación | Usar un token falso o un correo ajeno | Validar el token completo y exigir correo verificado |
| Manipulación | Cambiar precio o duración al reservar | El servidor los toma del catálogo; nunca del cliente |
| Manipulación | Webhook falso de pago | Firma y consulta directa a Wompi |
| Repudio | "Yo no cancelé esa cita" | Registro de auditoría de cambios |
| Divulgación | Ver datos de otra barbería | Autorización en la API y Row Level Security, con pruebas |
| Divulgación | Adivinar clientes por su celular | La API pública solo devuelve horas libres y responde igual exista o no el cliente |
| Denegación | Llenar la agenda con reservas falsas | Turnstile, límites por IP y máximo de citas activas por celular |
| Denegación | Gastar la cuota gratuita a propósito | Límites de peticiones, máximo de instancias y alertas |
| Elevación | Un barbero actúa como dueño | Permisos comprobados en cada caso de uso, denegados por defecto |

## 7. NIST CSF 2.0

| Función | Qué se hace en parce-flow |
|---|---|
| Gobernar | Responsable de seguridad nombrado, este spec y revisión trimestral de riesgos y proveedores |
| Identificar | Inventario de datos, dependencias y accesos a cada proveedor |
| Proteger | Doble factor en todas las cuentas de proveedores, mínimo privilegio, TLS, secretos fuera del repositorio |
| Detectar | Registros sin datos personales, alertas de errores, de gasto y de accesos denegados |
| Responder | Plan de incidentes: contener, evaluar, avisar a las barberías y reportar a la SIC |
| Recuperar | Respaldos en R2 y restauración probada cada mes |

**Incidentes:** el reporte a la SIC es dentro de 15 días hábiles desde la detección.

## 8. Desarrollo seguro (NIST SSDF)

- Pull request para todo cambio y rama `main` protegida, si el plan de GitHub lo permite.
- En CI: pruebas, `cargo audit`, `cargo deny`, auditoría de dependencias web y búsqueda de secretos.
- Versiones fijadas con los archivos de bloqueo y actualizaciones revisadas.
- Secretos distintos en desarrollo y producción, con rotación ante cualquier sospecha.
- Los datos reales de clientes no se usan en desarrollo ni en pruebas.

## 9. Requisitos de seguridad verificables

| ID | Requisito | Verificación |
|---|---|---|
| RS-01 | Ningún usuario accede a otra barbería | Pruebas automáticas por cada ruta |
| RS-02 | Toda ruta exige permiso salvo las públicas declaradas | Prueba que recorre las rutas |
| RS-03 | Sin datos personales en registros | Revisión y prueba |
| RS-04 | Cabeceras de seguridad y política CSP estricta | Escaneo antes de publicar |
| RS-05 | Los borrados se vuelven a aplicar al restaurar un respaldo | Ensayo de restauración |
| RS-06 | Cambios sensibles quedan auditados | Prueba de accesos, citas y cobros |

Un cliente borrado puede seguir en respaldos cifrados hasta 12 meses; la política de datos lo informa.

## 10. Tiendas (antes de publicar la app)

- Borrado de cuenta dentro de la app y desde la web.
- Formulario de seguridad de datos en Google Play y etiquetas de privacidad en Apple.
- Sign in with Apple en iOS, al ofrecer Google.
- Suscripción vendida solo en la web, sujeta a las reglas vigentes de cada tienda.

## Fuentes

- [Circular 005 de 2017](https://jurinfo.jep.gov.co/normograma/compilacion/docs/circular_superindustria_0005_2017.htm)
- [Ley 2300 de 2023](https://assets.ctfassets.net/n1ptkpqt763u/4h0hXdwmtJbh3SzL0EG7F2/82d3127b524ee55ea7de62da7171b0f1/LEY_2300_DE_2023_Dejen_de_fregar.pdf)
- [Borrado de cuenta en Apple](https://developer.apple.com/support/offering-account-deletion-in-your-app)

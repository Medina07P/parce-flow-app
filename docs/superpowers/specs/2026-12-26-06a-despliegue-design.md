# 06a. Despliegue

**Fecha:** 2026-12-26 · **Estado:** diseño aprobado el 2026-12-26; spec en revisión.

Depende de [02](2026-12-25-02-arquitectura-design.md), [03](2026-12-25-03-seguridad-cumplimiento-design.md) y [06](2026-12-25-06-calidad-entrega-design.md).

## 1. Objetivo

Publicar parce-flow en un entorno de pruebas y en producción, sin pago mensual, para poder empezar el piloto (historia 8).

**Hecho cuando:** integrar en `develop` publica pruebas solo; una etiqueta en `main` publica producción; en `parceflow.com` se puede iniciar sesión, reservar desde un celular y ver la cita en la agenda; y se restauró un respaldo de ensayo.

## 2. Piezas

```text
Celular ──> parceflow.com (Worker de Cloudflare)
              ├── /      web estática
              └── /v1/*  ──> API en Cloud Run (us-east4)
                                 ├── PostgreSQL en Neon (us-east-1)
                                 ├── fotos en R2
                                 └── Firebase (identidad y señal de la agenda)
```

La web y la API comparten dirección ([ADR 013](../../adr/013-web-y-api-por-el-mismo-worker.md)). No hace falta CORS.

| Entorno | Se publica | Dirección | Base | Firebase |
|---|---|---|---|---|
| Pruebas | Al integrar en `develop` | `workers.dev` | Proyecto de Neon `parce-flow-pruebas` | El de desarrollo |
| Producción | Al etiquetar `v*` en `main` | `parceflow.com` | Proyecto de Neon `parce-flow` | Proyecto nuevo |

Cada entorno tiene su Worker, su servicio de Cloud Run, sus secretos, su widget de Turnstile y su bucket de fotos. El proyecto de Google Cloud de cada entorno es el de su Firebase.

**Cloud Run:** cero instancias sin uso y máximo 2. El límite de reservas se cuenta por instancia, así que puede llegar al doble.

**Neon:** PostgreSQL 18. Los roles `parce_owner`, `parce_app` y `parce_publico` se crean con SQL y contraseñas propias. Los roles creados desde la consola pueden saltarse el aislamiento entre barberías (RLS), por eso no se usan. Las conexiones van con TLS.

## 3. Cambios en el código

| Cambio | Detalle |
|---|---|
| Fotos en R2 | Segundo adaptador de `AlmacenDeImagenes`, elegido por configuración. Sin ella se usa el disco |
| Secreto del Worker | Con `PROXY_SECRETO` configurado, la API rechaza lo que no traiga ese valor en `X-Proxy-Secreto`. Sin él, como hoy |
| IP del cliente | El Worker la pone en `X-Cliente-IP`, reemplazando lo que llegue; la API usa `CABECERA_IP=X-Cliente-IP` |
| Worker | Sirve la web (las rutas desconocidas devuelven `index.html`), reenvía `/v1` y pone las cabeceras de seguridad y la CSP (RS-04) |
| Registros | Una línea JSON por petición: identificador, método, ruta sin datos, estado y duración. Sin nombres, celulares, códigos de enlace ni IP |
| Imagen de la API | `Dockerfile` que empaqueta el binario compilado en GitHub Actions contra una base temporal. No se usa Docker en el PC |
| Borrados | Al anonimizar un cliente, la API deja en R2 una marca con los identificadores, sin datos personales (RS-05) |

La CSP permite solo lo que usa la web (Firebase, inicio con Google y Turnstile) y se comprueba en pruebas con un inicio de sesión real.

## 4. Publicación

1. Corren las pruebas. Si fallan, no se publica.
2. Se aplican las migraciones a la base del entorno.
3. Se publican la API y el Worker.
4. Se comprueba que `/v1/salud` responda y que la dirección directa de Cloud Run rechace la petición.

- GitHub entra a Google Cloud con identidad federada, sin claves guardadas.
- Los secretos de la API están en Secret Manager; los de publicación, en GitHub.
- La cuenta de servicio de la señal se monta como archivo desde Secret Manager.
- Para volver atrás se activa la revisión anterior en Cloud Run. Cada migración funciona también con la versión anterior.
- Se borran las imágenes viejas para no pasar la cuota gratuita.
- El piloto sale como `0.x`; `1.0.0` queda para cuando complete cuatro semanas.
- El primer superadministrador se crea a mano desde el PC con `parce admin agregar`.

## 5. Respaldos

Sigue el [ADR 011](../../adr/011-respaldos-r2.md): tarea diaria en GitHub Actions, `pg_dump` cifrado, bucket privado de R2, 30 copias diarias y 12 mensuales. Solo producción.

- Se cifra con clave pública. La privada la guarda el fundador fuera de GitHub y de Cloudflare; sin ella los respaldos no sirven.
- El guion de restauración recupera la copia y vuelve a aplicar las marcas de borrado.
- Las fotos quedan en R2 y no se copian aparte.
- Se ensaya una restauración antes del piloto y luego una al mes, con la guía escrita.

## 6. Vigilancia

- Google Cloud Monitoring revisa `/v1/salud` y avisa por correo. La ruta no toca la base, así que no la despierta.
- Alertas de gasto y de errores del servidor.
- GitHub avisa si falla la publicación o el respaldo.
- El consumo de Neon se revisa a mano cada semana; al 70 % de la cuota se decide si pasar al plan de pago.

## 7. Cuentas y orden

Primero se programa lo que no necesita cuentas. Luego se crean, con guía paso a paso:

1. Firebase de producción (es también el proyecto de Google Cloud).
2. Google Cloud: facturación, alerta de gasto y permisos para publicar, en los dos proyectos.
3. Neon: el segundo proyecto y los roles en ambos.
4. Cloudflare: R2 (pide un medio de pago), Turnstile y el dominio.
5. GitHub: secretos de publicación.

## 8. Pruebas

- Automáticas: el adaptador de R2 contra un servidor de mentira; el rechazo sin secreto; la IP que se usa para limitar; las rutas y cabeceras del Worker; que los registros no lleven datos personales; la marca al anonimizar.
- En pruebas publicadas: inicio de sesión con Google y con correo, reserva desde un celular, señal de la agenda, foto de barbero que sigue tras reiniciar el servicio y aislamiento entre dos barberías.
- Restauración de un respaldo en una base vacía, con un cliente borrado que siga borrado.

## 9. Fuera de alcance

Textos legales, correos con Resend, prueba de carga (RNF-02), trabajo sin conexión, aplicación móvil y `api.parceflow.com`.

# Operación del entorno publicado

## Publicar

- Pruebas: integrar en `develop`.
- Producción: integrar en `main` y crear una etiqueta `v0.x.y`.

## Volver a la versión anterior

En Cloud Shell:

    gcloud run revisions list --service parce-api --region us-east4 --project PROYECTO
    gcloud run services update-traffic parce-api --region us-east4 --project PROYECTO --to-revisions REVISION=100

La siguiente publicación vuelve a mandar el tráfico a la última. Cada migración debe funcionar
también con la versión anterior.

## Superadministrador

Desde el PC, en `backend/`, con la dirección del rol dueño solo en esa consola:

    $env:DATABASE_URL = Read-Host "Dirección de parce_owner"
    cargo run -p api --bin parce -- admin agregar correo@ejemplo.com
    Remove-Item Env:DATABASE_URL

`cargo` revisa las consultas contra esa misma base, así que debe estar migrada.

## Cambiar un secreto

    gcloud secrets versions add parce-api-env --data-file=api.env --project PROYECTO
    gcloud secrets versions destroy VERSION_ANTERIOR --secret=parce-api-env --project PROYECTO

Destruir la anterior: las activas cuentan en la cuota gratuita. Después, volver a publicar.

## Restaurar un respaldo (ensayo mensual)

1. Crear una base vacía local:

       & D:\PostgreSQL\bin\psql.exe -p 5433 -U postgres -c "CREATE DATABASE parce_restauracion OWNER parce_owner"

2. Poner en `AWS_ACCESS_KEY_ID` y `AWS_SECRET_ACCESS_KEY` las claves de lectura de R2.
3. Ejecutar:

       .\backend\scripts\restaurar.ps1 -Nombre diarios/parce-AAAA-MM-DD.dump.age `
         -ClavePrivada RUTA\parce-respaldo.key -CuentaR2 ID_DE_CUENTA `
         -BaseDestino postgres://parce_owner:parce_owner_local@localhost:5433/parce_restauracion

4. Comprobar que están las barberías y que un cliente borrado sigue borrado.
5. Borrar la base `parce_restauracion`: tiene datos personales reales.

Si se pierde la clave privada, los respaldos no sirven.

## Vigilancia

- Google Cloud avisa por correo si `/v1/salud` no responde, si hay errores 5xx o si el gasto
  pasa de 1 USD.
- GitHub avisa si falla la publicación o el respaldo.
- Cada semana: consumo de Neon. Al 70 % de la cuota se decide si pasar al plan de pago.

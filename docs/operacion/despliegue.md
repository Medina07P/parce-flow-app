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

Una clave nueva se genera con `age-keygen -pq=false -o RUTA`: sin `-pq=false`, `age` 1.4 crea una
poscuántica que el `age` de Ubuntu 24.04 no entiende. La pública va en la variable
`RESPALDO_CLAVE_PUBLICA`.

## Avisos push (una vez por entorno)

En Cloud Shell, con `PROYECTO` puesto:

    gcloud services enable cloudtasks.googleapis.com fcm.googleapis.com \
      fcmregistrations.googleapis.com firebaseinstallations.googleapis.com --project $PROYECTO
    gcloud tasks queues create recordatorios --location us-east4 --project $PROYECTO --max-attempts 5

La cuenta de servicio es la del secreto `parce-firebase` (su `client_email`). Darle permiso para
crear tareas, para enviar avisos y para firmar las tareas como ella misma:

    CUENTA=$(gcloud secrets versions access latest --secret parce-firebase --project $PROYECTO \
      | python3 -c "import json,sys; print(json.load(sys.stdin)['client_email'])")
    gcloud projects add-iam-policy-binding $PROYECTO \
      --member serviceAccount:$CUENTA --role roles/cloudtasks.enqueuer
    gcloud projects add-iam-policy-binding $PROYECTO \
      --member serviceAccount:$CUENTA --role roles/firebasecloudmessaging.admin
    gcloud iam service-accounts add-iam-policy-binding $CUENTA --project $PROYECTO \
      --member serviceAccount:$CUENTA --role roles/iam.serviceAccountUser

En la consola de Firebase, en Configuración del proyecto y Cloud Messaging, generar la clave web.
Luego, en las variables de GitHub, `PRUEBAS_FIREBASE_SENDER_ID` (el número del proyecto) y
`PRUEBAS_FIREBASE_VAPID_KEY` (o las `PROD_`), y volver a publicar.

Si la clave de la API web de Firebase tiene restricción de API, permitir también Firebase
Installations y FCM Registration.

La misma cola lleva el aviso de fin de prueba (spec 20): se programa al crear la barbería, para las
10:00 de Colombia del penúltimo día, y llega a la misma dirección. No hay variables nuevas. El
superadministrador activa sus avisos de registros y solicitudes en «Administración», en cada
celular.

## Vigilancia

- Google Cloud avisa por correo si `/v1/salud` no responde, si hay errores 5xx o si el gasto
  pasa de 1 USD.
- GitHub avisa si falla la publicación o el respaldo.
- Cada semana: consumo de Neon. Al 70 % de la cuota se decide si pasar al plan de pago.

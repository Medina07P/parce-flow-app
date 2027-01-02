# parce-flow

SaaS de reservas y gestión para barberías, en producción en https://parceflow.com. Arquitectura y
cómo ejecutar: [README.md](README.md). Diseño visual y de producto: [PRODUCT.md](PRODUCT.md).

## Estructura

- `backend/crates/`: `domain` (reglas puras) ← `application` (casos de uso y puertos) ←
  `infrastructure` (PostgreSQL y servicios externos) y `api` (Axum). `api/tests/arquitectura.rs`
  vigila las dependencias.
- `backend/migrations/`: numeradas; una publicada no se edita, y cada una debe funcionar también
  con la versión anterior de la API.
- `web/src/features/`: una carpeta por función. `web/worker/`: Worker de Cloudflare.
- `docs/`: ADR, specs, planes, prototipos y operación.

## Comprobar antes de subir

En `backend/` (con la base local, porque `sqlx` revisa las consultas al compilar):

    cargo fmt --all -- --check
    cargo clippy --all-targets --locked -- -D warnings
    cargo test --locked

En `web/`:

    npm run lint
    npm test
    npm run build

- Si se toca la interfaz: `npx playwright test e2e/pantallas.spec.ts` en `web/`. Lint y vitest no
  detectan desbordes ni botones tapados. Toda pantalla nueva se agrega a su lista.
- Si cambian las rutas de la API: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` en
  `backend/` y `npm run api:tipos` en `web/`.
- Si `cargo` no puede reemplazar `api.exe` porque la API está corriendo, usar otra carpeta con
  `CARGO_TARGET_DIR`.
- `web/` no tiene configuración de Prettier: no formatear con él.

## Ramas y publicación

- Rama `feature/*`, `fix/*` o `docs/*` desde `develop`. El pull request lo abre la persona
  responsable: se sube la rama y se entrega el título y la descripción, sin línea de firma.
- `develop` publica en pruebas. Producción: PR a `main` y etiqueta `vX.Y.Z`, y se anota en
  [CHANGELOG.md](CHANGELOG.md).
- La cuota de GitHub Actions es limitada: juntar commits y subir una vez. Un cambio de solo
  documentación no corre las pruebas.

## Reglas del producto

- Interfaz en español, de tú. Iconos SVG o badges; nunca emojis.
- Primero el celular: 360 px y controles de al menos 44 px.
- Las contraseñas se pueden ver u ocultar, y se confirman al crearlas.
- Antes de programar algo nuevo: spec y plan en `docs/superpowers/`, aprobados.
- Al cambiar una pantalla se revisa su respuesta en `web/src/features/ayuda/temas.ts`.
- Lo que se aplace se anota en [pendientes](docs/superpowers/pendientes.md).

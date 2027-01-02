# Plan del spec 28: registrar los errores del navegador

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Sin subagentes (pedido del usuario). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El superadministrador ve en «Administración» los fallos inesperados de la aplicación y recibe un aviso cuando aparece uno nuevo.

**Architecture:** El navegador tacha y manda cada fallo a una ruta pública. Una función de PostgreSQL lo agrupa, aplica los topes y decide si toca avisar. El superadministrador lista y resuelve con dos rutas suyas.

**Tech Stack:** Rust (Axum, sqlx), PostgreSQL 18, React, react-router 8, vitest, Playwright.

Spec: [2027-01-01-28-errores-navegador-design.md](../specs/2027-01-01-28-errores-navegador-design.md).

## Global Constraints

- Se anota: lo que llega a «Algo falló», los errores no atrapados y las promesas rechazadas.
- No se anota: respuestas de la API (`ErrorApi`), cortes de internet, envíos cancelados, errores de extensiones ni el «Script error.» sin detalle.
- Se guarda: mensaje (300) y traza (2000), patrón de la ruta (100), versión (40) y equipo (40). Nunca usuario, barbería ni IP.
- Correos y números de 7 cifras o más se tachan en el navegador y de nuevo en el servidor. A las direcciones se les quita lo que va tras `?` o `#`, porque el enlace de una cita lleva su código.
- Cada navegador manda un mismo error una vez, y 10 como máximo hasta que se recargue. Sin reintentos.
- Por IP, 20 envíos cada 10 minutos. 200 errores distintos sin resolver; se borran a los 30 días sin repetirse.
- El aviso sale solo por un error que no estaba en la lista, y como máximo uno por hora.
- La migración solo agrega: la API anterior sigue funcionando.
- Interfaz en español, de tú; controles de al menos 44 px; iconos SVG, sin emojis.
- Rama `feature/mejoras-antes-de-publicar`, sin subirla.

## Review Focus

- Que no salga del navegador ningún correo, celular ni código de cita.
- Que anotar un error no pueda provocar otro (bucle) ni romper la pantalla.
- Que una ráfaga de envíos falsos no llene la base ni mande avisos sin parar.

---

### Task 1: Base, dominio y API

**Files:**
- Create: `backend/migrations/0035_errores_navegador.sql`, `backend/crates/domain/src/tachar.rs`, `backend/crates/application/src/errores_navegador.rs`, `backend/crates/infrastructure/src/postgres/errores_navegador.rs`, `backend/crates/api/src/errores_navegador.rs`
- Modify: `domain/src/lib.rs`, `application/src/lib.rs`, `application/src/negocio.rs`, `infrastructure/src/postgres.rs`, `infrastructure/src/postgres/negocio.rs`, `api/src/lib.rs`, `api/src/main.rs`, `api/src/openapi.rs`
- Test: `backend/crates/api/tests/errores_navegador.rs`, pruebas unitarias en `tachar.rs`

**Interfaces:**
- Produces:
  - `POST /v1/publico/errores` `{mensaje, traza, pantalla, version, equipo}` → 204; 422 si el mensaje va vacío; 429 sobre el tope. Cuerpo de hasta 8 KB.
  - `GET /v1/admin/errores` → `[{id, mensaje, traza, pantalla, version, equipo, veces, primera, ultima}]`, el más reciente primero, horas de Colombia `AAAA-MM-DD HH:MM`.
  - `DELETE /v1/admin/errores/{id}` → 204.
  - `domain::tachar(texto: &str) -> String`.
  - `trait AvisaErrores { async fn error_nuevo(&self, pantalla: &str); }`, que cumple `AvisosDeNegocio`.

- [ ] **Step 1: Migración** `0035_errores_navegador.sql`:

```sql
-- Fallos del navegador (spec 28). Sin usuario, barbería ni IP.
CREATE TABLE error_navegador (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  mensaje     text NOT NULL CHECK (char_length(mensaje) BETWEEN 1 AND 300),
  traza       text NOT NULL CHECK (char_length(traza) <= 2000),
  pantalla    text NOT NULL CHECK (char_length(pantalla) <= 100),
  version     text NOT NULL CHECK (char_length(version) <= 40),
  equipo      text NOT NULL CHECK (char_length(equipo) <= 40),
  veces       integer NOT NULL DEFAULT 1,
  primera     timestamptz NOT NULL DEFAULT now(),
  ultima      timestamptz NOT NULL DEFAULT now(),
  resuelto_en timestamptz,
  avisado_en  timestamptz,
  UNIQUE (mensaje, pantalla, version)
);
ALTER TABLE error_navegador ENABLE ROW LEVEL SECURITY;
CREATE POLICY superadmin ON error_navegador TO parce_app
  USING (ctx_superadmin()) WITH CHECK (ctx_superadmin());
GRANT SELECT, UPDATE (resuelto_en) ON error_navegador TO parce_app;

-- Agrupa, aplica los topes y dice si toca avisar.
CREATE FUNCTION anotar_error(
  p_mensaje text, p_traza text, p_pantalla text, p_version text, p_equipo text)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE fila error_navegador%ROWTYPE;
BEGIN
  -- De uno en uno: así los topes y el «uno por hora» no se cruzan.
  PERFORM pg_advisory_xact_lock(hashtextextended('error_navegador', 0));
  DELETE FROM error_navegador WHERE ultima < now() - interval '30 days';
  SELECT * INTO fila FROM error_navegador
  WHERE mensaje = p_mensaje AND pantalla = p_pantalla AND version = p_version;
  IF FOUND AND fila.resuelto_en IS NULL THEN
    UPDATE error_navegador SET veces = veces + 1, ultima = now(), equipo = p_equipo,
      traza = p_traza WHERE id = fila.id;
    RETURN false;
  END IF;
  IF (SELECT count(*) FROM error_navegador WHERE resuelto_en IS NULL) >= 200 THEN
    RETURN false;
  END IF;
  -- Uno resuelto que vuelve reaparece como nuevo.
  INSERT INTO error_navegador (mensaje, traza, pantalla, version, equipo)
  VALUES (p_mensaje, p_traza, p_pantalla, p_version, p_equipo)
  ON CONFLICT (mensaje, pantalla, version) DO UPDATE SET veces = 1, primera = now(),
    ultima = now(), resuelto_en = NULL, traza = excluded.traza, equipo = excluded.equipo
  RETURNING * INTO fila;
  IF EXISTS (SELECT 1 FROM error_navegador WHERE avisado_en > now() - interval '1 hour') THEN
    RETURN false;
  END IF;
  UPDATE error_navegador SET avisado_en = now() WHERE id = fila.id;
  RETURN true;
END $$;

CREATE FUNCTION dispositivos_de_admin() RETURNS TABLE (token text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT a.token FROM aviso_admin a
  JOIN usuario u ON u.id = a.usuario_id AND u.es_superadmin
  ORDER BY a.creada_en, a.token;
$$;

REVOKE ALL ON FUNCTION anotar_error(text, text, text, text, text), dispositivos_de_admin()
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION anotar_error(text, text, text, text, text) TO parce_publico;
GRANT EXECUTE ON FUNCTION dispositivos_de_admin() TO parce_app;
```

- [ ] **Step 2: Pruebas que fallan de `tachar`** en `domain/src/tachar.rs`:

```rust
#[cfg(test)]
mod pruebas {
    use super::tachar;

    #[test]
    fn tacha_correos_numeros_largos_y_codigos() {
        for (antes, despues) in [
            ("falló ana.p+x@correo.com.co hoy", "falló [correo] hoy"),
            ("cel +57 300 123 4567.", "cel [número]."),
            ("doc 1.065.123.456", "doc [número]"),
            ("en https://x.co/c#AbC123 al abrir", "en https://x.co/c al abrir"),
            ("GET /v1/x?celular=30 falló", "GET /v1/x falló"),
        ] {
            assert_eq!(tachar(antes), despues);
        }
    }

    #[test]
    fn deja_las_lineas_de_la_traza() {
        let traza = "at f (https://x.co/assets/index-Cby84FVb.js:12:34567)\n g@https://x.co/a.js:1:2";
        assert_eq!(tachar(traza), traza);
    }
}
```

Implementación, recorriendo el texto sin librerías nuevas, en este orden: (1) cortar desde `?` o `#` hasta el siguiente espacio, `)` o salto de línea en las palabras que tengan `/`; (2) correos: desde cada `@`, ampliar a la izquierda con `[A-Za-z0-9._%+-]` y a la derecha con `[A-Za-z0-9.-]`, y tachar si hay algo a la izquierda y un punto a la derecha; (3) números: grupos de cifras separadas por un solo espacio, punto o guion, con `+` opcional delante, que sumen 7 cifras o más. Los `:` separan, así que línea y columna se conservan.

- [ ] **Step 3: Pruebas de la API que fallan**, en `api/tests/errores_navegador.rs`, con el montaje de `tests/clientes.rs` (verificador cuyo token es el correo, un usuario superadministrador y un enviador que guarda lo que manda):
  - `el_mismo_error_queda_agrupado`: dos `POST` iguales dan una fila con `veces = 2`; uno con otra pantalla, otra fila.
  - `llega_tachado`: un mensaje con correo y celular se lista tachado.
  - `solo_el_superadmin_ve_y_resuelve`: otro usuario recibe 403 en `GET` y `DELETE`; tras resolver, la lista queda vacía y repetirlo lo hace reaparecer con `veces = 1`.
  - `pasado_el_tope_no_se_guardan_mas`: con 200 filas sembradas, uno nuevo no entra; el envío 21 desde la misma IP recibe 429.
  - `el_aviso_sale_con_uno_nuevo_y_no_con_repeticion`: el primero manda un aviso con `ruta = "/admin/errores"`; repetirlo o mandar otro distinto en la misma hora, no.

- [ ] **Step 4: Implementar** las capas:
  - `application/src/errores_navegador.rs`: `ErroresDelNavegador::{anotar, listar, resolver}`. `anotar` recorta, aplica `tachar` a mensaje, traza y pantalla, rechaza el mensaje vacío y, si el repositorio devuelve `true`, llama a `error_nuevo(pantalla)`. `listar` y `resolver` exigen `identidades.superadmin(token)`.
  - Puertos: `RepositorioDeAnotacion::anotar` (rol `parce_publico`) y `RepositorioDeErrores::{listar, resolver}` (rol `parce_app`, con `app.superadmin`).
  - `negocio.rs`: `RepositorioNegocio::dispositivos_de_admin()` y `AvisaErrores` para `AvisosDeNegocio`: título «Error nuevo en la aplicación», cuerpo la pantalla, `ruta: "/admin/errores"`. Un fallo al avisar solo se escribe en el registro.
  - `api/src/errores_navegador.rs`: `errores_navegador(casos, cabecera_ip) -> Router`, con `Limitador::new(20, 600 s)` sobre `ip_de` y `DefaultBodyLimit::max(8 * 1024)`. Montarlo en `main.rs` y sumar las tres rutas a `openapi.rs`.

- [ ] **Step 5:** `sqlx migrate run`, contrato (`ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`), `npm run api:tipos`, `cargo fmt`, `clippy` y `cargo test --locked`. Esperado: PASS.

- [ ] **Step 6: Commit** `feat: anotar los errores del navegador y avisar los nuevos`.

---

### Task 2: El navegador

**Files:**
- Create: `web/src/errores/registrar.ts`, `web/src/errores/registrar.test.ts`
- Modify: `web/src/App.tsx`, `web/src/main.tsx`, `web/src/componentes/LimiteDeErrores.tsx`, `.github/workflows/publicar.yml`

**Interfaces:**
- Produces: `anotarError(error: unknown): void`, `escucharErrores(patron: (ruta: string) => string): void`, `tachar(texto: string): string`; `patronDe(ruta: string): string` desde `App.tsx`.

- [ ] **Step 1: Pruebas que fallan** (`registrar.test.ts`): tacha lo mismo que el servidor; manda una sola vez el mismo error y como máximo 10; no manda `ErrorApi`, `TypeError('Failed to fetch')`, `AbortError`, «Script error.» ni trazas de `chrome-extension://`; manda el patrón y no la dirección; si `fetch` falla, no lanza nada; `patronDe('/b/el-corte/clientes/abc')` es `/b/:slug/clientes/:clid`.

- [ ] **Step 2: `registrar.ts`:**

```ts
import { ErrorApi } from '../api/cliente';

/** Los mismos topes y tachados que el servidor (spec 28). */
const MAXIMO = 10;
const SIN_RED = /failed to fetch|load failed|networkerror|network-request-failed/i;
const enviados = new Set<string>();
let patron: (ruta: string) => string = () => '*';

export function tachar(texto: string): string {
  return texto
    .replace(/(\/[^\s)?#]*)[?#][^\s)]*/g, '$1')
    .replace(/[\w.%+-]+@[\w-]+(\.[\w-]+)+/g, '[correo]')
    .replace(/\+?\d(?:[ .-]?\d){6,}/g, '[número]');
}

function equipo(agente = navigator.userAgent): string {
  const sistema =
    ['Android', 'iPhone', 'iPad', 'Windows', 'Mac', 'Linux'].find((s) => agente.includes(s)) ??
    'Otro';
  const navegador =
    (
      [
        [/Edg/, 'Edge'],
        [/SamsungBrowser/, 'Samsung'],
        [/Firefox|FxiOS/, 'Firefox'],
        [/Chrome|CriOS/, 'Chrome'],
        [/Safari/, 'Safari'],
      ] as const
    ).find(([marca]) => marca.test(agente))?.[1] ?? 'Otro';
  return `${sistema}, ${navegador}`;
}

export function anotarError(error: unknown): void {
  try {
    if (error instanceof ErrorApi || !navigator.onLine) return;
    const { name = '', message = '', stack = '' } = (error ?? {}) as Partial<Error>;
    const texto = message || String(error);
    if (name === 'AbortError' || name === 'TimeoutError' || SIN_RED.test(texto)) return;
    if (texto === 'Script error.' || stack.includes('extension://')) return;
    const mensaje = tachar(name ? `${name}: ${texto}` : texto).slice(0, 300);
    const pantalla = patron(window.location.pathname);
    const huella = `${pantalla} ${mensaje}`;
    if (enviados.has(huella) || enviados.size >= MAXIMO) return;
    enviados.add(huella);
    const version = String(import.meta.env.VITE_VERSION || 'local').slice(0, 12);
    // Si no llega, se descarta: ni se reintenta ni se encola.
    void fetch('/v1/publico/errores', {
      method: 'POST',
      keepalive: true,
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        mensaje,
        traza: tachar(stack).slice(0, 2000),
        pantalla,
        version,
        equipo: equipo(),
      }),
    }).catch(() => {});
  } catch {
    // Anotar un fallo nunca puede provocar otro.
  }
}

export function escucharErrores(de: (ruta: string) => string): void {
  patron = de;
  window.addEventListener('error', (e) => anotarError(e.error ?? new Error(e.message)));
  window.addEventListener('unhandledrejection', (e) => anotarError(e.reason));
}
```

(Para las pruebas, exportar también `reiniciar()`, que vacía `enviados`.)

- [ ] **Step 3: El patrón de la ruta.** En `App.tsx`, sacar el contenido de `<Routes>` a una constante `RUTAS` (un fragmento) y agregar:

```ts
/** El patrón de la ruta (`/b/:slug/panel`), nunca la dirección: puede llevar datos. */
export const patronDe = (ruta: string) =>
  matchRoutes(createRoutesFromChildren(RUTAS), ruta)?.at(-1)?.route.path ?? '*';
```

En `main.tsx`: `escucharErrores(patronDe);`. En `Limite`: `componentDidCatch(error: unknown) { anotarError(error); }`.

- [ ] **Step 4: La versión.** En `publicar.yml`, paso «Compilar la web», agregar al `env`:

```yaml
          # La etiqueta en producción; en pruebas, el commit.
          VITE_VERSION: ${{ github.ref_type == 'tag' && github.ref_name || github.sha }}
```

- [ ] **Step 5:** `npm run lint`, `npm test`, `npm run build`. Esperado: PASS.

- [ ] **Step 6: Commit** `feat: el navegador manda sus fallos, sin datos personales`.

---

### Task 3: La sección «Errores»

**Files:**
- Create: `web/src/features/admin/Errores.tsx`
- Modify: `web/src/features/admin/Lista.tsx`, `web/src/App.tsx`, `web/src/api/tipos.ts`, `web/e2e/datos.ts`, `web/e2e/pantallas.spec.ts`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/admin/Admin.test.tsx`

**Interfaces:**
- Consumes: `GET` y `DELETE` de la Task 1.
- Produces: la ruta `/admin/errores` y el tipo `ErrorNavegador`.

- [ ] **Step 1: Pruebas que fallan:** la lista muestra mensaje, pantalla, versión, equipo, «3 veces», primera y última; «Resuelto» manda el `DELETE` y lo quita; sin errores dice «No hay errores».

- [ ] **Step 2: Pantalla:** título «Errores», volver a «Barberías», una tarjeta por error con el mensaje en negrita (`break-words`), «pantalla · versión · equipo», cuántas veces y cuándo, la traza dentro de `<details>` («Ver traza», 44 px, con desplazamiento propio) y el botón «Resuelto». En `Lista.tsx`, un enlace «Errores» junto a «Nueva barbería».

- [ ] **Step 3:** Datos de ejemplo en `e2e/datos.ts` (con un mensaje y una traza largos) y `/admin/errores` en `pantallas.spec.ts`, también con la traza abierta.

- [ ] **Step 4:** En `pendientes.md`: «Probar en celular el aviso de error nuevo | Spec 28: que llegue y que al tocarlo abra «Errores»».

- [ ] **Step 5:** `npm run lint`, `npm test`, `npm run build` y `npx playwright test e2e/pantallas.spec.ts`. Esperado: PASS.

- [ ] **Step 6: Commit** `feat: sección «Errores» en Administración`.

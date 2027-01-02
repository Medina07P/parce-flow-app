/** Las direcciones de `src/App.tsx`. `index.test.ts` falla si allá aparece una que aquí falta. */
const PANEL = [
  'panel|solicitudes|mas|reportes|fidelidad|invitar|ajustes|mi-pagina|horario|calificaciones|mi-caja',
  'citas/[^/]+',
  'servicios(/[^/]+)?',
  'caja(/ajustes)?',
  'barberos(/[^/]+(/perfil(/portafolio)?|/horario(/[^/]+)?)?)?',
  'permisos(/[^/]+(/citas)?)?',
  'clientes(/[^/]+)?',
  'perfil(/portafolio)?',
].join('|');

const RUTAS = [
  '',
  '/(abrir|c|privacidad|terminos|entrar|crear)',
  '/ayuda(/[^/]+)?',
  '/mi(/guardar)?',
  `/b/[^/]+(/con/[^/]+|/(${PANEL}))?`,
  '/admin(/errores|/barberias/[^/]+)?',
].map((ruta) => new RegExp(`^${ruta}/?$`));

export const existe = (ruta: string) => RUTAS.some((r) => r.test(ruta === '/' ? '' : ruta));

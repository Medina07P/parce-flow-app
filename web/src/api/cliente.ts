export class ErrorApi extends Error {
  readonly codigo: string;
  /** Qué dato no sirvió, cuando `codigo` es `dato_no_valido`. */
  readonly campo?: string;

  constructor(codigo: string, campo?: string) {
    super(codigo);
    this.codigo = codigo;
    this.campo = campo;
  }
}

export interface Opciones {
  metodo?: 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  cuerpo?: unknown;
  cabeceras?: Record<string, string>;
}

/** Con `token` nulo, la petición va sin sesión (rutas públicas). */
export async function pedir<T>(
  ruta: string,
  token: string | null,
  opciones: Opciones = {},
): Promise<T> {
  const { metodo, cuerpo, cabeceras } = opciones;
  // Un archivo viaja tal cual; lo demás, como JSON.
  const archivo = cuerpo instanceof Blob;
  const respuesta = await fetch(`/v1${ruta}`, {
    method: metodo,
    body: cuerpo === undefined ? undefined : archivo ? cuerpo : JSON.stringify(cuerpo),
    headers: {
      ...(token === null ? {} : { Authorization: `Bearer ${token}` }),
      ...(cuerpo === undefined
        ? {}
        : { 'Content-Type': archivo ? cuerpo.type : 'application/json' }),
      ...cabeceras,
    },
  });
  if (!respuesta.ok) {
    const problema = (await respuesta.json().catch(() => ({}))) as {
      codigo?: string;
      campo?: string;
    };
    throw new ErrorApi(problema.codigo ?? 'no_disponible', problema.campo);
  }
  return (await respuesta.json()) as T;
}

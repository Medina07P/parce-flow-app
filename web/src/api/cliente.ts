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
  metodo?: 'POST' | 'PATCH' | 'DELETE';
  cuerpo?: unknown;
  cabeceras?: Record<string, string>;
}

export async function pedir<T>(ruta: string, token: string, opciones: Opciones = {}): Promise<T> {
  const { metodo, cuerpo, cabeceras } = opciones;
  const respuesta = await fetch(`/v1${ruta}`, {
    method: metodo,
    body: cuerpo === undefined ? undefined : JSON.stringify(cuerpo),
    headers: {
      Authorization: `Bearer ${token}`,
      ...(cuerpo === undefined ? {} : { 'Content-Type': 'application/json' }),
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

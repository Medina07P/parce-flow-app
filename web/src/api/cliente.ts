export class ErrorApi extends Error {
  readonly codigo: string;

  constructor(codigo: string) {
    super(codigo);
    this.codigo = codigo;
  }
}

export async function pedir<T>(ruta: string, token: string): Promise<T> {
  const respuesta = await fetch(`/v1${ruta}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!respuesta.ok) {
    const problema = (await respuesta.json().catch(() => ({}))) as { codigo?: string };
    throw new ErrorApi(problema.codigo ?? 'no_disponible');
  }
  return (await respuesta.json()) as T;
}

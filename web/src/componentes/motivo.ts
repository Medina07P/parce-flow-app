/** Lo que dijo el navegador o el servicio, para poder ayudar a quien le falló. */
export function motivo(error: unknown): string {
  const { code, name, message } = error as { code?: string; name?: string; message?: string };
  return (code ?? `${name}: ${message}`).slice(0, 160);
}

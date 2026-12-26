export type Tema = 'sistema' | 'claro' | 'oscuro';

const CLAVE = 'tema';

export function leerTema(): Tema {
  const guardado = localStorage.getItem(CLAVE);
  return guardado === 'claro' || guardado === 'oscuro' ? guardado : 'sistema';
}

export function guardarTema(tema: Tema): void {
  localStorage.setItem(CLAVE, tema);
  aplicarTema(tema);
}

export function aplicarTema(tema: Tema): void {
  const prefiereOscuro = window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
  const oscuro = tema === 'oscuro' || (tema === 'sistema' && prefiereOscuro);
  document.documentElement.dataset.tema = oscuro ? 'oscuro' : 'claro';
}

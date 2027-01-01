// @vitest-environment jsdom
import { render, renderHook, screen } from '@testing-library/react';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { escucharInstalacion, olvidarInstalacion } from './instalacion';
import { Abrir, useManifiestoDePagina } from './pagina';

const manifiesto = () => document.querySelector('link[rel="manifest"]')?.getAttribute('href');

function Donde() {
  const { pathname, hash } = useLocation();
  return <p>{`estoy en ${pathname}${hash}`}</p>;
}

function abrir() {
  render(
    <MemoryRouter initialEntries={['/abrir']}>
      <Routes>
        <Route path="/abrir" element={<Abrir />} />
        <Route path="*" element={<Donde />} />
      </Routes>
    </MemoryRouter>,
  );
}

function instalarEn(ruta: string) {
  window.history.pushState({}, '', ruta);
  window.dispatchEvent(new Event('appinstalled'));
}

beforeEach(() => {
  document.head.innerHTML = '<link rel="manifest" href="/manifest.webmanifest">';
  escucharInstalacion();
});
afterEach(() => {
  olvidarInstalacion();
  window.history.pushState({}, '', '/');
});

describe('instalar desde la página de una barbería o de una cita', () => {
  it('usa un manifiesto con inicio, que es el que Chrome deja instalar', () => {
    const { unmount } = renderHook(() => useManifiestoDePagina());
    expect(manifiesto()).toBe('/manifest-pagina.webmanifest');
    unmount();
    expect(manifiesto()).toBe('/manifest.webmanifest');
  });

  it('en iPhone usa el que no lo tiene, y abre la página donde se agregó', () => {
    vi.stubGlobal('navigator', { userAgent: 'Mozilla/5.0 (iPhone)', maxTouchPoints: 5 });
    renderHook(() => useManifiestoDePagina());
    expect(manifiesto()).toBe('/manifest-cita.webmanifest');
  });

  it.each(['/b/el-corte', '/c#abc123'])('el icono vuelve a %s', (ruta) => {
    instalarEn(ruta);
    abrir();
    expect(screen.getByText(`estoy en ${ruta}`)).toBeTruthy();
  });

  it.each(['/mi', '//otro.sitio/b/x'])('instalada en %s, abre en el inicio', (ruta) => {
    localStorage.setItem('instalar:inicio', ruta);
    abrir();
    expect(screen.getByText('estoy en /')).toBeTruthy();
  });
});

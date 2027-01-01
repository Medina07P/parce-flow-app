// @vitest-environment jsdom
import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { AvisoInstalar, IconoInstalar } from './BotonInstalar';
import { escucharInstalacion, olvidarInstalacion } from './instalacion';

const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Version/18.0 Safari/604.1';

const en = (userAgent: string) => vi.stubGlobal('navigator', { userAgent, maxTouchPoints: 0 });
const aviso = () => screen.queryByRole('region', { name: 'Instalar la app' });

beforeEach(() => escucharInstalacion());
afterEach(() => {
  olvidarInstalacion();
  sessionStorage.clear();
});

describe('el aviso al entrar', () => {
  it('aparece y lleva a los pasos', () => {
    en(IPHONE);
    render(<AvisoInstalar />);
    fireEvent.click(screen.getByRole('button', { name: 'Instalar' }));
    expect(screen.getByRole('dialog').textContent).toContain('Agregar a inicio');
  });

  it('al ocultarlo no vuelve en esa visita, y en la siguiente sí', () => {
    en(IPHONE);
    const primero = render(<AvisoInstalar />);
    fireEvent.click(screen.getByRole('button', { name: 'Ocultar' }));
    expect(aviso()).toBeNull();
    primero.unmount();

    const segundo = render(<AvisoInstalar />);
    expect(aviso()).toBeNull();
    segundo.unmount();

    // Cerrar la pestaña o la app termina la visita.
    sessionStorage.clear();
    render(<AvisoInstalar />);
    expect(aviso()).toBeTruthy();
  });

  it('el icono sigue aunque el aviso esté oculto', () => {
    en(IPHONE);
    render(
      <>
        <AvisoInstalar />
        <IconoInstalar />
      </>,
    );
    fireEvent.click(screen.getByRole('button', { name: 'Ocultar' }));
    fireEvent.click(screen.getByRole('button', { name: 'Instalar la app' }));
    expect(screen.getByRole('dialog')).toBeTruthy();
  });

  it('no sale donde no se puede instalar', () => {
    en('Mozilla/5.0 (Windows NT 10.0) Firefox/140.0');
    render(
      <>
        <AvisoInstalar />
        <IconoInstalar />
      </>,
    );
    expect(aviso()).toBeNull();
    expect(screen.queryByRole('button')).toBeNull();
  });
});

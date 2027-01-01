// @vitest-environment jsdom
import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { BotonInstalar } from './BotonInstalar';
import { escucharInstalacion, olvidarInstalacion } from './instalacion';

const ANDROID = 'Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 Chrome/140 Mobile Safari/537.36';
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Version/18.0 Safari/604.1';
const PC = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/140 Safari/537.36';
const EN_INSTAGRAM = `${IPHONE} Instagram 350.0`;

function en(userAgent: string, instalada = false) {
  vi.stubGlobal('navigator', { userAgent, maxTouchPoints: 0 });
  vi.stubGlobal('matchMedia', (q: string) => ({ matches: instalada && q.includes('standalone') }));
}

/** El aviso que manda Chrome cuando deja instalar. */
function ofrecer(prompt = vi.fn(async () => {})) {
  const evento = Object.assign(new Event('beforeinstallprompt', { cancelable: true }), { prompt });
  act(() => void window.dispatchEvent(evento));
  return { evento, prompt };
}

const boton = () => screen.queryByRole('button', { name: 'Instalar la app' });

beforeEach(() => escucharInstalacion());
afterEach(() => olvidarInstalacion());

describe('instalar la app', () => {
  it('si el navegador lo permite, abre su cuadro de instalación', async () => {
    en(ANDROID);
    render(<BotonInstalar />);
    const { evento, prompt } = ofrecer();
    expect(evento.defaultPrevented).toBe(true);
    await act(async () => void fireEvent.click(boton()!));
    expect(prompt).toHaveBeenCalledOnce();
  });

  it('recuerda el permiso que llegó antes de mostrar el botón', () => {
    en(PC);
    ofrecer();
    render(<BotonInstalar />);
    expect(boton()).toBeTruthy();
  });

  it('en iPhone explica cómo agregarla', () => {
    en(IPHONE);
    render(<BotonInstalar />);
    fireEvent.click(boton()!);
    expect(screen.getByRole('dialog').textContent).toContain('Agregar a inicio');
  });

  it('dentro de otra aplicación pide abrir en el navegador', () => {
    en(EN_INSTAGRAM);
    render(<BotonInstalar />);
    fireEvent.click(boton()!);
    expect(screen.getByRole('dialog').textContent).toContain('Abre esta página en Safari');
  });

  it('en Android sin permiso explica el menú del navegador', () => {
    en(ANDROID);
    render(<BotonInstalar />);
    fireEvent.click(boton()!);
    expect(screen.getByRole('dialog').textContent).toContain('menú del navegador');
    fireEvent.click(screen.getByRole('button', { name: 'Entendido' }));
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('si el cuadro ya no sirve, explica los pasos', async () => {
    en(ANDROID);
    render(<BotonInstalar />);
    ofrecer(vi.fn(async () => Promise.reject(new Error('usado'))));
    await act(async () => void fireEvent.click(boton()!));
    expect(screen.getByRole('dialog').textContent).toContain('menú del navegador');
  });

  it('no aparece si ya se abrió como aplicación', () => {
    en(ANDROID, true);
    render(<BotonInstalar />);
    expect(boton()).toBeNull();
  });

  it('se quita cuando la instalan', () => {
    en(ANDROID);
    render(<BotonInstalar />);
    act(() => void window.dispatchEvent(new Event('appinstalled')));
    expect(boton()).toBeNull();
  });

  it('en un computador que no deja instalar no aparece', () => {
    en(PC);
    render(<BotonInstalar />);
    expect(boton()).toBeNull();
  });
});

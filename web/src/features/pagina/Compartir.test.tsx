import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { Compartir } from './Compartir';

test('trae los textos con el enlace y los pasos de Google', () => {
  render(<Compartir nombre="El Corte" slug="el-corte" />);
  const whatsapp = screen.getByRole('link', { name: 'Enviar por WhatsApp' });
  expect(decodeURIComponent(whatsapp.getAttribute('href')!)).toContain('/b/el-corte');
  expect(screen.getByRole('button', { name: 'Copiar texto para Instagram' })).toBeTruthy();
  expect(screen.getByText(/Perfil de Empresa/)).toBeTruthy();
});

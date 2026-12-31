import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { Confirmar } from './Confirmar';

test('el foco queda en la opción que no borra nada', () => {
  render(
    <Confirmar titulo="¿Borrar?" detalle="Se pierde." si="Sí, borrar" confirmar={() => {}} volver={() => {}} />,
  );
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'No, volver' }));
});

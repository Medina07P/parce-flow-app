import { render } from '@testing-library/react';
import { expect, test } from 'vitest';
import { HoraPildora } from './HoraPildora';

test('dice la hora, o que todavía no hay', () => {
  expect(render(<HoraPildora hora="14:00" />).container.textContent).toBe('2:00 p. m.');
  expect(render(<HoraPildora hora={null} />).container.textContent).toBe('Sin hora');
});

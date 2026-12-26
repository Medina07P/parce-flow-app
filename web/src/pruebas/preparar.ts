import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// jsdom no implementa los diálogos modales.
HTMLDialogElement.prototype.showModal ??= function () {
  this.setAttribute('open', '');
};

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  delete document.documentElement.dataset.tema;
});

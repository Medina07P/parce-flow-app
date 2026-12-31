import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// Las pruebas del Worker corren sin navegador.
if (typeof window !== 'undefined') {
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
}

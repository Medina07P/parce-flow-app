import { expect, test, vi } from 'vitest';
import { crearAuthFirebase } from './firebase';

const initializeApp = vi.fn<(opciones: unknown) => object>(() => ({}));
vi.mock('firebase/app', () => ({ initializeApp: (opciones: unknown) => initializeApp(opciones) }));
vi.mock('firebase/auth', () => ({ getAuth: () => ({}), GoogleAuthProvider: class {} }));

test('la app de Firebase nace con el remitente, que los avisos reutilizan', () => {
  vi.stubEnv('VITE_FIREBASE_SENDER_ID', '123');
  crearAuthFirebase();
  expect(initializeApp).toHaveBeenCalledWith(expect.objectContaining({ messagingSenderId: '123' }));
  vi.unstubAllEnvs();
});

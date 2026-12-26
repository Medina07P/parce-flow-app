import { initializeApp } from 'firebase/app';
import {
  createUserWithEmailAndPassword,
  getAuth,
  GoogleAuthProvider,
  onAuthStateChanged,
  sendEmailVerification,
  sendPasswordResetEmail,
  signInWithEmailAndPassword,
  signInWithPopup,
  signOut,
} from 'firebase/auth';
import type { Auth, UsuarioSesion } from './auth';

export function crearAuthFirebase(): Auth {
  const auth = getAuth(
    initializeApp({
      apiKey: import.meta.env.VITE_FIREBASE_API_KEY,
      authDomain: import.meta.env.VITE_FIREBASE_AUTH_DOMAIN,
      projectId: import.meta.env.VITE_FIREBASE_PROJECT_ID,
      appId: import.meta.env.VITE_FIREBASE_APP_ID,
    }),
  );
  auth.languageCode = 'es';
  const oyentes = new Set<(usuario: UsuarioSesion | null) => void>();
  const actual = (): UsuarioSesion | null =>
    auth.currentUser && {
      correo: auth.currentUser.email ?? '',
      verificado: auth.currentUser.emailVerified,
    };
  const avisar = () => oyentes.forEach((oyente) => oyente(actual()));
  const conUsuario = () => {
    if (!auth.currentUser) throw new Error('sin sesión');
    return auth.currentUser;
  };

  return {
    observar(alCambiar) {
      oyentes.add(alCambiar);
      const dejar = onAuthStateChanged(auth, () => alCambiar(actual()));
      return () => {
        oyentes.delete(alCambiar);
        dejar();
      };
    },
    async entrarConGoogle() {
      await signInWithPopup(auth, new GoogleAuthProvider());
    },
    async entrarConCorreo(correo, clave) {
      await signInWithEmailAndPassword(auth, correo, clave);
    },
    async crearCuenta(correo, clave) {
      const { user } = await createUserWithEmailAndPassword(auth, correo, clave);
      await sendEmailVerification(user);
    },
    async recuperarClave(correo) {
      await sendPasswordResetEmail(auth, correo);
    },
    async reenviarVerificacion() {
      await sendEmailVerification(conUsuario());
    },
    async actualizar() {
      await conUsuario().reload();
      // El token anterior todavía dice que el correo no está verificado.
      await conUsuario().getIdToken(true);
      avisar();
    },
    token: () => conUsuario().getIdToken(),
    salir: () => signOut(auth),
  };
}

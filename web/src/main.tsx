import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App, patronDe } from './App';
import { escucharErrores } from './errores/registrar';
import './index.css';
import { escucharInstalacion } from './instalar/instalacion';
import { crearAuthFirebase } from './sesion/firebase';

escucharErrores(patronDe);
escucharInstalacion();

createRoot(document.getElementById('raiz')!).render(
  <StrictMode>
    <App auth={crearAuthFirebase()} />
  </StrictMode>,
);

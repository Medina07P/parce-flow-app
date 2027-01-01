import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import './index.css';
import { escucharInstalacion } from './instalar/instalacion';
import { crearAuthFirebase } from './sesion/firebase';

escucharInstalacion();

createRoot(document.getElementById('raiz')!).render(
  <StrictMode>
    <App auth={crearAuthFirebase()} />
  </StrictMode>,
);

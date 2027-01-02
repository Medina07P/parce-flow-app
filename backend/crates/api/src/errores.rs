use application::ErrorAcceso;
use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// `application/problem+json` (RFC 9457) con un código estable.
#[derive(Serialize)]
struct Problema {
    title: String,
    status: u16,
    codigo: &'static str,
    /// Qué dato no sirvió, en `dato_no_valido`.
    #[serde(skip_serializing_if = "Option::is_none")]
    campo: Option<&'static str>,
    /// De quién es el celular, en `celular_repetido`.
    #[serde(skip_serializing_if = "Option::is_none")]
    de: Option<String>,
}

pub struct ErrorApi(ErrorAcceso);

impl From<ErrorAcceso> for ErrorApi {
    fn from(error: ErrorAcceso) -> Self {
        Self(error)
    }
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        use ErrorAcceso::*;
        let (estado, codigo) = match &self.0 {
            SinSesion => (StatusCode::UNAUTHORIZED, "sin_sesion"),
            CorreoSinVerificar => (StatusCode::FORBIDDEN, "correo_sin_verificar"),
            NoEncontrada => (StatusCode::NOT_FOUND, "no_encontrada"),
            BarberiaSuspendida => (StatusCode::FORBIDDEN, "barberia_suspendida"),
            SinPermiso => (StatusCode::FORBIDDEN, "sin_permiso"),
            EnlaceOcupado => (StatusCode::CONFLICT, "enlace_ocupado"),
            PruebaUsada => (StatusCode::CONFLICT, "prueba_usada"),
            UltimoDueno => (StatusCode::CONFLICT, "ultimo_dueno"),
            PortafolioLleno => (StatusCode::CONFLICT, "portafolio_lleno"),
            EnlaceNoValido => (StatusCode::UNPROCESSABLE_ENTITY, "enlace_no_valido"),
            PermisoDeImagenRequerido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "permiso_de_imagen_requerido",
            ),
            PortadaRequerida => (StatusCode::UNPROCESSABLE_ENTITY, "portada_requerida"),
            PermisoYaRespondido => (StatusCode::CONFLICT, "permiso_ya_respondido"),
            ImagenNoValida => (StatusCode::UNPROCESSABLE_ENTITY, "imagen_no_valida"),
            CitaNoEncontrada => (StatusCode::NOT_FOUND, "cita_no_encontrada"),
            PlazoVencido => (StatusCode::CONFLICT, "plazo_vencido"),
            CitaCambio => (StatusCode::CONFLICT, "cita_cambio"),
            CitaPagada => (StatusCode::CONFLICT, "cita_pagada"),
            SaldoCambio => (StatusCode::CONFLICT, "saldo_cambio"),
            CitaDeOtraCuenta => (StatusCode::CONFLICT, "cita_de_otra_cuenta"),
            FotosLlenas => (StatusCode::CONFLICT, "fotos_llenas"),
            CitaNoCalificable => (StatusCode::CONFLICT, "cita_no_calificable"),
            NotaCambio => (StatusCode::CONFLICT, "nota_cambio"),
            ClienteConCitas => (StatusCode::CONFLICT, "cliente_con_citas"),
            CelularRepetido(_) => (StatusCode::CONFLICT, "celular_repetido"),
            FranjaOcupada => (StatusCode::CONFLICT, "franja_ocupada"),
            NoRecibeReservas => (StatusCode::CONFLICT, "no_recibe_reservas"),
            FueraDeHorario => (StatusCode::UNPROCESSABLE_ENTITY, "fuera_de_horario"),
            LimiteDeCitas => (StatusCode::TOO_MANY_REQUESTS, "limite_de_citas"),
            DemasiadasPeticiones => (StatusCode::TOO_MANY_REQUESTS, "demasiadas_peticiones"),
            HayCupo => (StatusCode::CONFLICT, "hay_cupo"),
            LimiteDeEspera => (StatusCode::TOO_MANY_REQUESTS, "limite_de_espera"),
            VerificacionFallida => (StatusCode::FORBIDDEN, "verificacion_fallida"),
            AvisoNoProgramado => (StatusCode::SERVICE_UNAVAILABLE, "aviso_no_programado"),
            DatoNoValido(_) => (StatusCode::UNPROCESSABLE_ENTITY, "dato_no_valido"),
            Repositorio(error) => {
                eprintln!("{error}");
                (StatusCode::SERVICE_UNAVAILABLE, "no_disponible")
            }
        };
        let title = match &self.0 {
            Repositorio(_) => "el servicio no está disponible".to_owned(),
            otro => otro.to_string(),
        };
        let cuerpo = Json(Problema {
            title,
            status: estado.as_u16(),
            codigo,
            campo: match &self.0 {
                DatoNoValido(campo) => Some(campo),
                _ => None,
            },
            de: match &self.0 {
                CelularRepetido(otro) => Some(otro.clone()),
                _ => None,
            },
        });
        (
            estado,
            [(header::CONTENT_TYPE, "application/problem+json")],
            cuerpo,
        )
            .into_response()
    }
}

//! El secreto del proxy y el registro por petición.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    routing::get,
};
use serde_json::Value;
use tower::ServiceExt;

fn montar(secreto: Option<&str>) -> (Router, Arc<Mutex<Vec<String>>>) {
    let lineas = Arc::new(Mutex::new(Vec::new()));
    let guardadas = lineas.clone();
    let app = Router::new().route("/v1/barberias/{id}/clientes", get(|| async { "ok" }));
    let app = api::borde_con(
        app,
        secreto.map(str::to_owned),
        Arc::new(move |linea| guardadas.lock().unwrap().push(linea)),
    );
    (app, lineas)
}

async fn estado(app: &Router, ruta: &str, cabeceras: &[(&str, &str)]) -> StatusCode {
    let mut peticion = Request::builder().uri(ruta);
    for (nombre, valor) in cabeceras {
        peticion = peticion.header(*nombre, *valor);
    }
    app.clone()
        .oneshot(peticion.body(Body::empty()).unwrap())
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn con_secreto_solo_entra_lo_que_lo_trae() {
    let (app, _) = montar(Some("abc123"));
    let ruta = "/v1/barberias/1/clientes";
    assert_eq!(estado(&app, ruta, &[]).await, StatusCode::FORBIDDEN);
    for otro in ["abc124", "abc", "abc1234"] {
        let cabeceras = [("x-proxy-secreto", otro)];
        assert_eq!(estado(&app, ruta, &cabeceras).await, StatusCode::FORBIDDEN);
    }
    let cabeceras = [("x-proxy-secreto", "abc123")];
    assert_eq!(estado(&app, ruta, &cabeceras).await, StatusCode::OK);
    // Lo que no existe tampoco se asoma sin el secreto.
    assert_eq!(estado(&app, "/nada", &[]).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn sin_secreto_todo_sigue_como_antes() {
    let (app, _) = montar(None);
    assert_eq!(
        estado(&app, "/v1/barberias/1/clientes", &[]).await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn el_registro_no_lleva_datos() {
    let (app, lineas) = montar(None);
    estado(
        &app,
        "/v1/barberias/b4rb3r14/clientes?buscar=Camila",
        &[("x-peticion-id", "8f1c-BOG"), ("x-cliente-ip", "181.1.2.3")],
    )
    .await;
    estado(
        &app,
        "/camila/3000000000",
        &[("x-peticion-id", "con espacio")],
    )
    .await;

    let lineas = lineas.lock().unwrap();
    let todo = lineas.join("\n");
    for dato in [
        "Camila",
        "camila",
        "b4rb3r14",
        "181.1.2.3",
        "3000000000",
        "con espacio",
    ] {
        assert!(!todo.contains(dato), "{dato}");
    }
    let primera: Value = serde_json::from_str(&lineas[0]).unwrap();
    assert_eq!(primera["id"], "8f1c-BOG");
    assert_eq!(primera["metodo"], "GET");
    assert_eq!(primera["ruta"], "/v1/barberias/{id}/clientes");
    assert_eq!(primera["estado"], 200);
    assert_eq!(primera["severity"], "INFO");
    assert!(primera["ms"].is_u64());
    let segunda: Value = serde_json::from_str(&lineas[1]).unwrap();
    assert_eq!(segunda["ruta"], "sin_ruta");
}

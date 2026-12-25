use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[tokio::test]
async fn salud_responde_ok() {
    let peticion = Request::get("/v1/salud").body(Body::empty()).unwrap();

    let respuesta = api::app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::OK);
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&cuerpo[..], br#"{"estado":"ok"}"#);
}

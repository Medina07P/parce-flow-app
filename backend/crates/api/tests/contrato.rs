//! `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` reescribe el archivo.

#[test]
fn el_contrato_publicado_es_el_de_las_rutas() {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../openapi.json");
    let actual = api::contrato();
    if std::env::var_os("ACTUALIZAR_CONTRATO").is_some() {
        std::fs::write(ruta, &actual).unwrap();
    }
    let publicado = std::fs::read_to_string(ruta).unwrap_or_default();
    assert!(
        publicado.replace("\r\n", "\n") == actual,
        "openapi.json está desactualizado"
    );
}

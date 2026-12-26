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

/// Dos esquemas con el mismo nombre se pisan sin avisar.
#[test]
fn agendar_desde_el_panel_tiene_su_propio_esquema() {
    let contrato: serde_json::Value =
        serde_json::from_str(include_str!("../../../openapi.json")).unwrap();
    let cuerpo = &contrato["paths"]["/v1/barberias/{id}/citas"]["post"]["requestBody"];
    assert_eq!(
        cuerpo["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/NuevaCitaPeticion"
    );
    let propiedades = &contrato["components"]["schemas"]["NuevaCitaPeticion"]["properties"];
    assert!(propiedades["barbero_id"].is_object());
}

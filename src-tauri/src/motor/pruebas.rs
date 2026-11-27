//! Prueba de punta a punta de las funciones avanzadas con un PDF real:
//! `TUNA_PDF=ruta cargo test --release avanzadas -- --nocapture`.

use super::*;
use crate::extras;

#[test]
fn avanzadas() {
    let Ok(ruta) = std::env::var("TUNA_PDF") else { return };
    iniciar(Path::new(".")).unwrap();
    let tmp = std::env::temp_dir().join("tuna-read-pruebas");
    let _ = std::fs::create_dir_all(&tmp);
    let m = Motor::default();
    let id = m.abrir(&ruta, None).unwrap().id;

    // Metadatos, marcadores y etiquetas (lopdf → PDFium).
    let mut campos = std::collections::BTreeMap::new();
    campos.insert("titulo".to_string(), "Título de prueba ñ".to_string());
    campos.insert("autor".to_string(), "AtunFrito".to_string());
    let a = m.poner_metadatos(id, campos).unwrap();
    assert_eq!(a.titulo.as_deref(), Some("Título de prueba ñ"));
    let a = m.poner_marcadores(id, vec![extras::Marcador { t: "Uno".into(), p: Some(0), h: vec![extras::Marcador { t: "Dos".into(), p: Some(1), h: vec![] }] }]).unwrap();
    assert_eq!(a.marcadores.len(), 1);
    assert_eq!(a.marcadores[0].h.len(), 1);
    let a = m.poner_etiquetas(id, 0, "r".into(), "".into(), 1).unwrap();
    println!("etiquetas: {:?}", a.paginas.iter().take(3).map(|p| p.label.clone()).collect::<Vec<_>>());
    assert_eq!(a.paginas[2].label, "iii");

    // Comentarios: crear, listar, mover, editar, borrar.
    m.anotar(id, 0, Anotacion::Nota { x: 40.0, y: 40.0, texto: "nota".into(), color: "#f5c518".into() }).unwrap();
    let c = m.comentarios(id, Some(0)).unwrap();
    let n = c.iter().find(|c| c.tipo == "nota").unwrap();
    m.mover_anotacion(id, 0, n.i, 30.0, 10.0).unwrap();
    let c2 = m.comentarios(id, Some(0)).unwrap();
    let n2 = c2.iter().find(|c| c.tipo == "nota").unwrap();
    assert!((n2.r[0] - n.r[0] - 30.0).abs() < 0.5, "{:?} {:?}", n.r, n2.r);
    m.editar_comentario(id, 0, n.i, "editada".into()).unwrap();
    assert_eq!(m.comentarios(id, Some(0)).unwrap().iter().find(|c| c.tipo == "nota").unwrap().texto, "editada");
    m.borrar_anotacion_i(id, 0, n.i).unwrap();

    // OCR y tachado seguro (si Windows tiene OCR de algún idioma).
    match m.ocr(id, vec![0], true) {
        Ok(k) => println!("ocr: {k} páginas; texto p1 ahora: {:?}", m.texto(id, 0).unwrap().0.chars().take(80).collect::<String>()),
        Err(e) => println!("ocr no disponible: {e}"),
    }
    let antes = m.texto(id, 1).unwrap().0;
    m.redactar(id, 1, vec![[0.0, 0.0, 400.0, 200.0]]).unwrap();
    let despues = m.texto(id, 1).unwrap().0;
    println!("tachado: {} → {} caracteres", antes.chars().count(), despues.chars().count());

    // Adjuntos, dividir, exportar.
    std::fs::write(tmp.join("adjunto.txt"), "hola").unwrap();
    m.anadir_adjunto(id, tmp.join("adjunto.txt").to_str().unwrap()).unwrap();
    let adj = m.adjuntos(id).unwrap();
    assert!(adj.iter().any(|a| a.0 == "adjunto.txt"));
    m.guardar_adjunto(id, 0, tmp.join("sacado.txt").to_str().unwrap()).unwrap();
    let partes = m.dividir(id, 10, vec![], tmp.to_str().unwrap(), "parte").unwrap();
    println!("dividir: {} partes", partes.len());
    m.exportar_imagenes(id, vec![0], 72.0, tmp.to_str().unwrap(), "pag", false).unwrap();
    m.exportar_texto(id, tmp.join("texto.txt").to_str().unwrap()).unwrap();
    println!("capas: {}", m.capas(id).unwrap().len());

    // Comprimir.
    let (a, b, _) = m.comprimir(id, 70, 1600).unwrap();
    println!("comprimir: {a} → {b} bytes");

    // Contraseña: guardar protegido y volver a abrir.
    m.proteger(id, Some(extras::Proteccion { abrir: "1234".into(), permisos: "".into(), imprimir: true, copiar: false, editar: false })).unwrap();
    let protegido = tmp.join("protegido.pdf");
    m.guardar(id, protegido.to_str().unwrap()).unwrap();
    assert!(matches!(m.abrir(protegido.to_str().unwrap(), None), Err(e) if e == "CLAVE"));
    let id2 = m.abrir(protegido.to_str().unwrap(), Some("1234".into())).unwrap().id;
    println!("protegido: se abre con la contraseña ({} páginas)", m.con(id2, |d| Ok(d.pdf.pages().len())).unwrap());

    // Firma digital con un firmante de mentira: la estructura del archivo.
    m.proteger(id, None).unwrap();
    let bytes = m.bytes_para_firmar(id).unwrap();
    let firmado = extras::firmar(bytes, "Prueba", "Motivo", |trozos| {
        assert_eq!(trozos.len(), 2);
        Ok(vec![0x30, 0x82, 0x01, 0x00])
    })
    .unwrap();
    std::fs::write(tmp.join("firmado.pdf"), &firmado).unwrap();
    let id3 = m.abrir(tmp.join("firmado.pdf").to_str().unwrap(), None).unwrap().id;
    println!("firmado: {} firmas vistas por PDFium", m.firmas(id3).unwrap().len());
    assert_eq!(m.firmas(id3).unwrap().len(), 1);
    println!("todo en {}", tmp.display());
}

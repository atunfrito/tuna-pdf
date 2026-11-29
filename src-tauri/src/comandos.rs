//! Comandos de las funciones avanzadas (formularios, comentarios, OCR, tachado,
//! dividir, exportar, adjuntos, capas, contraseñas, comprimir, firma digital).

use std::collections::BTreeMap;

use serde::Serialize;
use tauri::State;

use crate::extras::{Marcador, Proteccion};
use crate::motor::{Motor, Pagina};

type R<T> = Result<T, String>;

#[derive(Serialize)]
pub struct Cambio {
    paginas: Option<Vec<Pagina>>,
    sucio: bool,
    deshacer: bool,
    rehacer: bool,
}

fn cambio(m: &Motor, id: u32, paginas: Option<Vec<Pagina>>) -> Cambio {
    let (sucio, deshacer, rehacer) = m.estado(id);
    Cambio { paginas, sucio, deshacer, rehacer }
}

#[tauri::command]
pub async fn poner_metadatos(id: u32, campos: BTreeMap<String, String>, m: State<'_, Motor>) -> R<serde_json::Value> {
    let a = m.poner_metadatos(id, campos)?;
    Ok(serde_json::json!({ "doc": a, "estado": cambio(&m, id, None) }))
}

#[tauri::command]
pub async fn poner_marcadores(id: u32, lista: Vec<Marcador>, m: State<'_, Motor>) -> R<serde_json::Value> {
    let a = m.poner_marcadores(id, lista)?;
    Ok(serde_json::json!({ "doc": a, "estado": cambio(&m, id, None) }))
}

#[tauri::command]
pub async fn poner_etiquetas(id: u32, desde: i64, estilo: String, prefijo: String, inicio: i64, m: State<'_, Motor>) -> R<serde_json::Value> {
    let a = m.poner_etiquetas(id, desde, estilo, prefijo, inicio)?;
    Ok(serde_json::json!({ "doc": a, "estado": cambio(&m, id, None) }))
}

#[tauri::command]
pub async fn capas(id: u32, m: State<'_, Motor>) -> R<Vec<crate::extras::Capa>> {
    m.capas(id)
}

#[tauri::command]
pub async fn poner_capas(id: u32, ocultas: Vec<(u32, u16)>, m: State<'_, Motor>) -> R<serde_json::Value> {
    let a = m.poner_capas(id, ocultas)?;
    Ok(serde_json::json!({ "doc": a, "estado": cambio(&m, id, None) }))
}

#[tauri::command]
pub fn proteger(id: u32, p: Option<Proteccion>, m: State<'_, Motor>) -> R<Cambio> {
    m.proteger(id, p)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub fn protegido(id: u32, m: State<'_, Motor>) -> bool {
    m.protegido(id)
}

#[tauri::command]
pub async fn comprimir(id: u32, calidad: u8, lado: u32, m: State<'_, Motor>) -> R<serde_json::Value> {
    let (antes, despues, paginas) = m.comprimir(id, calidad, lado)?;
    Ok(serde_json::json!({ "antes": antes, "despues": despues, "estado": cambio(&m, id, Some(paginas)) }))
}

#[tauri::command]
pub async fn campos(id: u32, p: i32, m: State<'_, Motor>) -> R<Vec<crate::motor::mas::Campo>> {
    m.campos(id, p)
}

#[tauri::command]
pub async fn poner_campo(id: u32, p: i32, i: i32, valor: String, marcado: bool, m: State<'_, Motor>) -> R<Cambio> {
    m.poner_campo(id, p, i, valor, marcado)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn borrar_formulario(id: u32, m: State<'_, Motor>) -> R<Cambio> {
    m.borrar_formulario(id)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn comentarios(id: u32, p: Option<i32>, m: State<'_, Motor>) -> R<Vec<crate::motor::mas::Comentario>> {
    m.comentarios(id, p)
}

#[tauri::command]
pub async fn editar_comentario(id: u32, p: i32, i: i32, texto: String, m: State<'_, Motor>) -> R<Cambio> {
    m.editar_comentario(id, p, i, texto)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn borrar_anotacion_i(id: u32, p: i32, i: i32, m: State<'_, Motor>) -> R<Cambio> {
    m.borrar_anotacion_i(id, p, i)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn mover_anotacion(id: u32, p: i32, i: i32, dx: f32, dy: f32, m: State<'_, Motor>) -> R<Cambio> {
    m.mover_anotacion(id, p, i, dx, dy)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn ocr(id: u32, paginas: Vec<i32>, todas: bool, m: State<'_, Motor>) -> R<serde_json::Value> {
    let n = m.ocr(id, paginas, todas)?;
    Ok(serde_json::json!({ "hechas": n, "estado": cambio(&m, id, None) }))
}

#[tauri::command]
pub async fn redactar(id: u32, p: i32, rects: Vec<[f32; 4]>, m: State<'_, Motor>) -> R<Cambio> {
    let paginas = m.redactar(id, p, rects)?;
    Ok(cambio(&m, id, Some(paginas)))
}

#[tauri::command]
pub async fn dividir(id: u32, cada: usize, cortes: Vec<i32>, carpeta: String, base: String, m: State<'_, Motor>) -> R<Vec<String>> {
    m.dividir(id, cada, cortes, &carpeta, &base)
}

#[tauri::command]
pub async fn exportar_imagenes(id: u32, paginas: Vec<i32>, ppp: f32, carpeta: String, base: String, jpg: bool, m: State<'_, Motor>) -> R<usize> {
    m.exportar_imagenes(id, paginas, ppp, &carpeta, &base, jpg)
}

#[tauri::command]
pub async fn exportar_texto(id: u32, ruta: String, m: State<'_, Motor>) -> R<()> {
    m.exportar_texto(id, &ruta)
}

#[tauri::command]
pub async fn adjuntos(id: u32, m: State<'_, Motor>) -> R<Vec<(String, usize)>> {
    m.adjuntos(id)
}

#[tauri::command]
pub async fn guardar_adjunto(id: u32, i: i32, ruta: String, m: State<'_, Motor>) -> R<()> {
    m.guardar_adjunto(id, i, &ruta)
}

#[tauri::command]
pub async fn anadir_adjunto(id: u32, ruta: String, m: State<'_, Motor>) -> R<Cambio> {
    m.anadir_adjunto(id, &ruta)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn borrar_adjunto(id: u32, i: i32, m: State<'_, Motor>) -> R<Cambio> {
    m.borrar_adjunto(id, i)?;
    Ok(cambio(&m, id, None))
}

#[tauri::command]
pub async fn firmas(id: u32, m: State<'_, Motor>) -> R<Vec<(String, String)>> {
    m.firmas(id)
}

/// Firma con un certificado de Windows y guarda el resultado en `ruta`.
/// Devuelve el nombre del titular, o None si se cancela.
#[tauri::command]
pub async fn firmar_digital(id: u32, ruta: String, motivo: String, window: tauri::Window, m: State<'_, Motor>) -> R<Option<String>> {
    let bytes = m.bytes_para_firmar(id)?;
    let hwnd = window.hwnd().map(|h| h.0 as isize).unwrap_or(0);
    let Some(cert) = crate::win::Certificado::elegir(hwnd)? else { return Ok(None) };
    let firmado = crate::extras::firmar(bytes, &cert.nombre, &motivo, |t| cert.firmar(t))?;
    std::fs::write(&ruta, firmado).map_err(|e| e.to_string())?;
    Ok(Some(cert.nombre.clone()))
}

#[derive(Serialize)]
pub struct Impresoras {
    lista: Vec<String>,
    defecto: Option<String>,
}

#[tauri::command]
pub async fn impresoras() -> Impresoras {
    let (lista, defecto) = crate::imprimir::impresoras();
    Impresoras { lista, defecto }
}

/// Imprime las páginas elegidas. Va avisando con el evento «impresion» (hechas, total).
#[tauri::command]
pub async fn imprimir(id: u32, impresora: String, paginas: Vec<i32>, copias: u32, gris: bool, nombre: String, app: tauri::AppHandle, m: State<'_, Motor>) -> R<()> {
    use tauri::Emitter;
    let trabajo = crate::imprimir::Trabajo::empezar(&impresora, &nombre)?;
    let (aw, ah) = (trabajo.hoja.ancho, trabajo.hoja.alto);
    let total = paginas.len() as u32 * copias.max(1);
    let mut hechas = 0;
    for _ in 0..copias.max(1) {
        for &p in &paginas {
            let (px, w, h, dw, dh) = m.pintar_para_imprimir(id, p, aw, ah, gris)?;
            trabajo.pagina(&px, w, h, dw, dh)?;
            hechas += 1;
            let _ = app.emit("impresion", (hechas, total));
        }
    }
    trabajo.terminar()
}

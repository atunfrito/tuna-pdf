//! tuna-read: la interfaz es Svelte; leer y pintar los PDF lo hace el motor de
//! PdfCraft (pdfcraft-render), aquí en Rust.
//!
//! Las páginas llegan a la interfaz por el protocolo propio `pdf://`:
//! `pdf://localhost/{doc}/{página}/{escala×1000}` devuelve la página pintada
//! como BMP, que el navegador muestra en un <img> sin decodificar nada caro.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

use pdfcraft_render::{PageRenderer, RenderConfig, RenderRequest, RequestKind, effective_scale};
use serde::Serialize;
use tauri::{
    Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
    http::{Request, Response, StatusCode},
};

const FONDO_CLARO: (u8, u8, u8, u8) = (0xf7, 0xf6, 0xf3, 255);
const FONDO_OSCURO: (u8, u8, u8, u8) = (0x19, 0x18, 0x16, 255);

fn err(e: impl ToString) -> String {
    e.to_string()
}

struct Doc {
    bytes: Arc<Vec<u8>>,
    /// Pintores ya preparados (cada uno ha leído el documento una vez). Se
    /// coge uno libre por petición; si no hay, se crea otro.
    libres: Mutex<Vec<PageRenderer>>,
}

#[derive(Default)]
struct Estado {
    docs: Mutex<HashMap<u32, Arc<Doc>>>,
    siguiente: AtomicU32,
}

#[derive(Serialize)]
struct Pagina {
    w: f32,
    h: f32,
    label: String,
}

#[derive(Serialize)]
struct Abierto {
    id: u32,
    nombre: String,
    ruta: String,
    titulo: Option<String>,
    paginas: Vec<Pagina>,
}

#[tauri::command]
async fn abrir(ruta: String, estado: tauri::State<'_, Estado>) -> Result<Abierto, String> {
    let bytes = Arc::new(std::fs::read(&ruta).map_err(err)?);
    let info = pdfcraft_render::inspect(bytes.clone(), None).map_err(err)?;
    if info.pages.is_empty() {
        return Err("El PDF no tiene páginas que se puedan leer.".into());
    }
    let id = estado.siguiente.fetch_add(1, Ordering::Relaxed) + 1;
    let primero = PageRenderer::new(bytes.clone(), RenderConfig::default().on_screen());
    estado.docs.lock().unwrap().insert(id, Arc::new(Doc { bytes, libres: Mutex::new(vec![primero]) }));
    Ok(Abierto {
        id,
        nombre: Path::new(&ruta).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        ruta,
        titulo: info.title.filter(|t| !t.trim().is_empty()),
        paginas: info.pages.into_iter().map(|p| Pagina { w: p.width, h: p.height, label: p.label }).collect(),
    })
}

#[tauri::command]
fn cerrar(id: u32, estado: tauri::State<'_, Estado>) {
    estado.docs.lock().unwrap().remove(&id);
}

/// El PDF con el que se ha abierto la app (doble clic o «Abrir con»).
#[tauri::command]
fn archivo_inicial() -> Option<String> {
    pdf_en_args(std::env::args_os().skip(1).map(PathBuf::from))
}

fn pdf_en_args(args: impl Iterator<Item = PathBuf>) -> Option<String> {
    args.filter(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) && a.is_file())
        .map(|a| a.to_string_lossy().into_owned())
        .next()
}

/// Página pintada → BMP de 32 bits de arriba abajo (BGRA, sin relleno de filas).
fn bmp(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let datos = (w * h * 4) as usize;
    let mut out = Vec::with_capacity(54 + datos);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + datos) as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for p in rgba.chunks_exact(4) {
        out.extend_from_slice(&[p[2], p[1], p[0], 255]);
    }
    out
}

fn pintar(estado: &Estado, ruta: &str) -> Result<Vec<u8>, (StatusCode, String)> {
    let malo = |m: &str| (StatusCode::BAD_REQUEST, m.to_string());
    let mut partes = ruta.trim_matches('/').split('/');
    let mut num = || partes.next().and_then(|p| p.parse::<u32>().ok());
    let (Some(id), Some(pagina), Some(milis)) = (num(), num(), num()) else {
        return Err(malo("ruta"));
    };
    let doc = estado.docs.lock().unwrap().get(&id).cloned().ok_or((StatusCode::NOT_FOUND, "doc".into()))?;
    let mut pintor = doc
        .libres
        .lock()
        .unwrap()
        .pop()
        .unwrap_or_else(|| PageRenderer::new(doc.bytes.clone(), RenderConfig::default().on_screen()));
    let escala = (milis as f32 / 1000.0).clamp(0.05, 16.0);
    let hecho = pintor.render(RenderRequest {
        page: pagina as usize,
        kind: RequestKind::Pixels,
        scale: escala,
        preview: milis < 300,
        ..Default::default()
    });
    doc.libres.lock().unwrap().push(pintor);
    if let Some(e) = hecho.error {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, e));
    }
    Ok(bmp(hecho.width, hecho.height, &hecho.rgba))
}

/// Escala máxima que acepta el motor para una página (para no pedir de más).
#[tauri::command]
fn escala_maxima(w: f32, h: f32) -> f32 {
    effective_scale(w, h, 16.0)
}

fn tema_guardado(datos: &Path) -> Option<String> {
    let txt = std::fs::read_to_string(datos.join("ajustes.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
    v.get("ajustes")?.get("tema")?.as_str().map(str::to_owned)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            if let Some(ruta) = pdf_en_args(args.into_iter().skip(1).map(PathBuf::from)) {
                let _ = app.emit("abrir-archivo", ruta);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .manage(Estado::default())
        .register_asynchronous_uri_scheme_protocol("pdf", |ctx, req: Request<Vec<u8>>, responder| {
            let app = ctx.app_handle().clone();
            let ruta = req.uri().path().to_string();
            std::thread::spawn(move || {
                let res = match pintar(&app.state::<Estado>(), &ruta) {
                    Ok(img) => Response::builder()
                        .header("Content-Type", "image/bmp")
                        .header("Cache-Control", "max-age=31536000, immutable")
                        .header("Access-Control-Allow-Origin", "*")
                        .body(img),
                    Err((codigo, m)) => Response::builder().status(codigo).body(m.into_bytes()),
                };
                responder.respond(res.unwrap());
            });
        })
        .invoke_handler(tauri::generate_handler![abrir, cerrar, archivo_inicial, escala_maxima])
        .setup(|app| {
            let datos = app.path().app_data_dir().unwrap_or_default();
            let oscuro = match tema_guardado(&datos).as_deref() {
                Some("dark") => true,
                Some("light") => false,
                _ => matches!(dark_light_sistema(), Some(true)),
            };
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("tuna-read")
                .inner_size(1280.0, 860.0)
                .min_inner_size(720.0, 480.0)
                .center()
                .decorations(false)
                .shadow(true)
                .zoom_hotkeys_enabled(false)
                .background_color(if oscuro { FONDO_OSCURO } else { FONDO_CLARO }.into())
                .initialization_script(format!("window.__TEMA_INICIAL__ = {};", if oscuro { "\"dark\"" } else { "\"light\"" }))
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar tuna-read");
}

/// ¿Windows está en modo oscuro? (AppsUseLightTheme = 0).
fn dark_light_sistema() -> Option<bool> {
    let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .ok()?;
    k.get_value::<u32, _>("AppsUseLightTheme").ok().map(|v| v == 0)
}

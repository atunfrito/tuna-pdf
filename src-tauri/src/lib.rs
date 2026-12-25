//! tuna-pdf: interfaz Svelte; los PDF los lee, pinta y edita PDFium (motor.rs).
//!
//! Las páginas llegan por el protocolo `pdf://`:
//! `http://pdf.localhost/{doc}/{rev}/{página}/{escala×1000}[/{x}/{y}/{w}/{h}]`
//! devuelve un BMP (la página entera o un trozo, para zoom grande). `rev` solo
//! sirve para que el navegador no use una imagen vieja tras editar.

mod asociar;
mod comandos;
mod extras;
mod imprimir;
mod motor;
mod win;

use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use motor::{Abierto, Anotacion, Enlace, Motor, OpPaginas, Pagina};
use serde::Serialize;
use tauri::{
    Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    http::{Request, Response, StatusCode},
};

/// true mientras la ventana espera, sin verse, a que la interfaz esté pintada.
struct Tapada(AtomicBool);

const FONDO_CLARO: (u8, u8, u8, u8) = (0xf7, 0xf6, 0xf3, 255);
const FONDO_OSCURO: (u8, u8, u8, u8) = (0x19, 0x18, 0x16, 255);

type R<T> = Result<T, String>;

#[derive(Serialize)]
struct Archivo {
    nombre: String,
    ruta: String,
    #[serde(flatten)]
    abierto: Abierto,
}

#[tauri::command]
async fn abrir(ruta: String, clave: Option<String>, m: State<'_, Motor>) -> R<Archivo> {
    let abierto = m.abrir(&ruta, clave)?;
    Ok(Archivo { nombre: Path::new(&ruta).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), ruta, abierto })
}

#[tauri::command]
fn cerrar(id: u32, m: State<'_, Motor>) {
    m.cerrar(id)
}

#[derive(Serialize)]
struct Texto {
    t: String,
    r: Vec<f32>,
}

#[tauri::command]
async fn texto(id: u32, p: i32, m: State<'_, Motor>) -> R<Texto> {
    m.texto(id, p).map(|(t, r)| Texto { t, r })
}

#[tauri::command]
async fn buscar(id: u32, q: String, mayus: bool, entera: bool, m: State<'_, Motor>) -> R<Vec<(i32, Vec<[f32; 4]>)>> {
    m.buscar(id, &q, mayus, entera)
}

#[tauri::command]
async fn enlaces(id: u32, p: i32, m: State<'_, Motor>) -> R<Vec<Enlace>> {
    m.enlaces(id, p)
}

#[derive(Serialize)]
struct Estado {
    sucio: bool,
    deshacer: bool,
    rehacer: bool,
}

fn estado(m: &Motor, id: u32) -> Estado {
    let (sucio, deshacer, rehacer) = m.estado(id);
    Estado { sucio, deshacer, rehacer }
}

#[tauri::command]
async fn anotar(id: u32, p: i32, a: Anotacion, m: State<'_, Motor>) -> R<Estado> {
    m.anotar(id, p, a)?;
    Ok(estado(&m, id))
}

#[tauri::command]
async fn borrar_anotacion(id: u32, p: i32, x: f32, y: f32, m: State<'_, Motor>) -> R<bool> {
    m.borrar_anotacion(id, p, x, y)
}

#[derive(Serialize)]
struct Cambio {
    paginas: Option<Vec<Pagina>>,
    estado: Estado,
}

#[tauri::command]
async fn paginas_op(id: u32, op: OpPaginas, m: State<'_, Motor>) -> R<Cambio> {
    let paginas = Some(m.paginas_op(id, op)?);
    Ok(Cambio { paginas, estado: estado(&m, id) })
}

#[tauri::command]
async fn deshacer(id: u32, rehacer: bool, m: State<'_, Motor>) -> R<Cambio> {
    let paginas = m.deshacer(id, rehacer)?;
    Ok(Cambio { paginas, estado: estado(&m, id) })
}

#[tauri::command]
fn estado_doc(id: u32, m: State<'_, Motor>) -> Estado {
    estado(&m, id)
}

#[tauri::command]
async fn guardar(id: u32, ruta: String, m: State<'_, Motor>) -> R<Estado> {
    m.guardar(id, &ruta)?;
    Ok(estado(&m, id))
}

#[tauri::command]
async fn extraer(id: u32, paginas: Vec<i32>, ruta: String, m: State<'_, Motor>) -> R<()> {
    m.extraer(id, paginas, &ruta)
}

#[tauri::command]
async fn unir(rutas: Vec<String>, destino: String) -> R<()> {
    motor::unir(&rutas, &destino)
}

#[tauri::command]
fn propiedades(id: u32, m: State<'_, Motor>) -> R<Vec<(String, String)>> {
    m.propiedades(id)
}

/// Tamaño del archivo y carpeta, para la ficha de propiedades.
#[tauri::command]
fn info_archivo(ruta: String) -> Option<(u64, String)> {
    let meta = std::fs::metadata(&ruta).ok()?;
    Some((meta.len(), Path::new(&ruta).parent()?.to_string_lossy().into_owned()))
}

/// Enseña el archivo en el Explorador.
#[tauri::command]
fn mostrar_en_carpeta(ruta: String) {
    // Solo rutas que existen de verdad y sin comillas (explorer las trataría como argumentos).
    let r = Path::new(&ruta);
    if ruta.contains('"') || !r.is_absolute() || !r.exists() {
        return;
    }
    let arg = if r.is_dir() { ruta } else { format!("/select,{ruta}") };
    let _ = std::process::Command::new("explorer").arg(arg).spawn();
}

/// Abre un enlace web en el navegador (solo http, https y mailto).
#[tauri::command]
fn abrir_url(url: String) -> R<()> {
    let l = url.trim().to_lowercase();
    let valida = (l.starts_with("http://") || l.starts_with("https://") || l.starts_with("mailto:"))
        && url.len() <= 2048
        && !url.chars().any(|c| c.is_control() || c == '"' || c == ' ');
    if !valida {
        return Err("Enlace no permitido".into());
    }
    std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct Predeterminada {
    nuestra: bool,
    actual: String,
}

/// ¿tuna-pdf abre ya los PDF? Y si no, cuál.
#[tauri::command]
fn predeterminada() -> Predeterminada {
    let (nuestra, actual) = asociar::quien_abre();
    Predeterminada { nuestra, actual }
}

/// Lleva a Configuración, a la página de tuna-pdf en Aplicaciones predeterminadas.
#[tauri::command]
fn hacer_predeterminada() {
    asociar::registrar();
    asociar::abrir_configuracion();
}

/// La portable no se puede actualizar sola (el actualizador instalaría la app).
/// La instalada tiene su desinstalador al lado.
#[tauri::command]
fn es_portable() -> bool {
    std::env::current_exe().map_or(true, |e| !e.with_file_name("uninstall.exe").is_file())
}

/// Esconde la ventana sin ocultarla: el compositor no la enseña, pero la interfaz
/// se carga y se pinta como si se viera (oculta de verdad, WebView2 no pinta).
fn tapar(w: &WebviewWindow, si: bool) {
    use windows::{Win32::{Foundation::HWND, Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute}}, core::BOOL};
    if let Ok(h) = w.hwnd() {
        let v = BOOL::from(si);
        let _ = unsafe { DwmSetWindowAttribute(HWND(h.0 as _), DWMWA_CLOAK, &v as *const _ as _, size_of::<BOOL>() as u32) };
    }
}

/// La interfaz ya está pintada: se destapa la ventana (una sola vez).
#[tauri::command]
fn mostrar(w: WebviewWindow, tapada: State<'_, Tapada>) {
    if tapada.0.swap(false, Ordering::SeqCst) {
        tapar(&w, false);
        let _ = w.set_focus();
    }
}

/// Los PDF con los que se ha abierto la app (doble clic o «Abrir con»).
#[tauri::command]
fn archivos_iniciales() -> Vec<String> {
    pdfs(std::env::args_os().skip(1).map(PathBuf::from))
}

fn pdfs(args: impl Iterator<Item = PathBuf>) -> Vec<String> {
    args.filter(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) && a.is_file()).map(|a| a.to_string_lossy().into_owned()).collect()
}

fn pintar(m: &Motor, ruta: &str) -> Result<Vec<u8>, (StatusCode, String)> {
    let n: Vec<i64> = ruta.trim_matches('/').split('/').filter_map(|p| p.parse().ok()).collect();
    if n.len() != 4 && n.len() != 8 {
        return Err((StatusCode::BAD_REQUEST, "ruta".into()));
    }
    let escala = (n[3] as f32 / 1000.0).clamp(0.02, 40.0);
    let trozo = (n.len() == 8).then(|| [n[4] as i32, n[5] as i32, n[6] as i32, n[7] as i32]);
    m.pintar(n[0] as u32, n[2] as i32, escala, trozo).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
}

fn tema_guardado(datos: &Path) -> Option<String> {
    let txt = std::fs::read_to_string(datos.join("ajustes.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
    v.get("ajustes")?.get("tema")?.as_str().map(str::to_owned)
}

fn oscuro_sistema() -> Option<bool> {
    let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").ok()?;
    k.get_value::<u32, _>("AppsUseLightTheme").ok().map(|v| v == 0)
}

fn idioma_sistema() -> &'static str {
    let k = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Control Panel\International");
    let loc: String = k.and_then(|k| k.get_value("LocaleName")).unwrap_or_default();
    if loc.to_lowercase().starts_with("es") { "es" } else { "en" }
}

pub fn run() {
    let exe = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default();
    let fallo_motor = motor::iniciar(&exe).err();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            for ruta in pdfs(args.into_iter().skip(1).map(PathBuf::from)) {
                let _ = app.emit("abrir-archivo", ruta);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Motor::default())
        .manage(Tapada(AtomicBool::new(true)))
        .register_asynchronous_uri_scheme_protocol("pdf", |ctx, req: Request<Vec<u8>>, responder| {
            let app = ctx.app_handle().clone();
            let ruta = req.uri().path().to_string();
            std::thread::spawn(move || {
                let res = match pintar(&app.state::<Motor>(), &ruta) {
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
        .invoke_handler(tauri::generate_handler![
            abrir, cerrar, texto, buscar, enlaces, anotar, borrar_anotacion, paginas_op, deshacer, estado_doc, guardar, extraer, unir,
            propiedades, info_archivo, mostrar_en_carpeta, abrir_url, archivos_iniciales, mostrar, predeterminada, hacer_predeterminada, es_portable,
            comandos::poner_metadatos, comandos::poner_marcadores, comandos::poner_etiquetas, comandos::capas, comandos::poner_capas,
            comandos::proteger, comandos::protegido, comandos::comprimir, comandos::campos, comandos::poner_campo, comandos::borrar_formulario,
            comandos::comentarios, comandos::editar_comentario, comandos::borrar_anotacion_i, comandos::mover_anotacion, comandos::ocr,
            comandos::redactar, comandos::dividir, comandos::exportar_imagenes, comandos::exportar_texto, comandos::adjuntos,
            comandos::guardar_adjunto, comandos::anadir_adjunto, comandos::borrar_adjunto, comandos::firmas, comandos::firmar_digital, comandos::impresoras, comandos::imprimir
        ])
        .setup(move |app| {
            // Registrarse como app de PDF (HKCU, sin admin), en segundo plano.
            std::thread::spawn(asociar::registrar);
            let datos = app.path().app_data_dir().unwrap_or_default();
            // La app se llamaba tuna-read: sus ajustes (firma, recientes, tema…) pasan a la carpeta nueva.
            if !datos.join("ajustes.json").exists() {
                if let Some(vieja) = datos.parent().map(|d| d.join("es.atunfrito.tunaread").join("ajustes.json")).filter(|v| v.exists()) {
                    let _ = std::fs::create_dir_all(&datos);
                    let _ = std::fs::copy(vieja, datos.join("ajustes.json"));
                }
            }
            let oscuro = match tema_guardado(&datos).as_deref() {
                Some("dark") => true,
                Some("light") => false,
                _ => oscuro_sistema().unwrap_or(false),
            };
            let inicio = serde_json::json!({
                "tema": if oscuro { "dark" } else { "light" },
                "idioma": idioma_sistema(),
                "fallo": fallo_motor,
            });
            let w = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("tuna-pdf")
                .inner_size(1280.0, 860.0)
                .min_inner_size(720.0, 480.0)
                .center()
                .decorations(false)
                .shadow(true)
                .zoom_hotkeys_enabled(false)
                .background_color(if oscuro { FONDO_OSCURO } else { FONDO_CLARO }.into())
                .initialization_script(format!("window.__INICIO__ = {inicio};"))
                .visible(false)
                .build()?;
            // Sale ya pintada: hasta que la interfaz avise (`mostrar`) no se ve nada,
            // en vez de un rato de fondo liso. Si algo falla, se enseña igualmente.
            tapar(&w, true);
            w.show()?;
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(4));
                mostrar(w.clone(), w.state::<Tapada>());
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar tuna-pdf");
}

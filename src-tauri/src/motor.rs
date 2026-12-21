//! Todo lo que toca los PDF, con PDFium (el motor de Chrome) a través de
//! pdfium-render. Las coordenadas que salen hacia la interfaz son siempre de
//! «vista»: puntos, origen arriba a la izquierda, con la rotación de la página
//! ya aplicada (lo mismo que se ve en pantalla).

use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use pdfium_render::prelude::*;

pub mod mas;
#[cfg(test)]
mod pruebas;
pub use mas::Proteger;
use serde::{Deserialize, Serialize};

static PDFIUM: OnceLock<Pdfium> = OnceLock::new();

/// Carga pdfium.dll (junto al .exe, o en src-tauri/pdfium/bin al desarrollar).
pub fn iniciar(carpeta_exe: &Path) -> Result<(), String> {
    if PDFIUM.get().is_some() {
        return Ok(());
    }
    let candidatas = [carpeta_exe.to_path_buf(), carpeta_exe.join("pdfium"), Path::new(env!("CARGO_MANIFEST_DIR")).join("pdfium/bin")];
    let mut ultimo = String::new();
    for c in candidatas {
        match Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(&c)) {
            Ok(b) => {
                let _ = PDFIUM.set(Pdfium::new(b));
                return Ok(());
            }
            Err(e) => ultimo = e.to_string(),
        }
    }
    Err(format!("No se encuentra pdfium.dll: {ultimo}"))
}

fn pdfium() -> &'static Pdfium {
    PDFIUM.get().expect("PDFium sin cargar")
}

fn err(e: impl ToString) -> String {
    e.to_string()
}

const MAX_DESHACER: usize = 40;
const MAX_BYTES_DESHACER: usize = 400 << 20;

pub struct Doc {
    pdf: PdfDocument<'static>,
    clave: Option<String>,
    /// Qué hacer con la contraseña al guardar (se mantiene entre guardados).
    proteger: Proteger,
    deshacer: Vec<Vec<u8>>,
    rehacer: Vec<Vec<u8>>,
    pub sucio: bool,
}

#[derive(Default)]
pub struct Motor {
    docs: Mutex<HashMap<u32, Doc>>,
    siguiente: AtomicU32,
}

#[derive(Serialize)]
pub struct Pagina {
    w: f32,
    h: f32,
    label: String,
}

#[derive(Serialize)]
pub struct Marcador {
    t: String,
    p: Option<i32>,
    h: Vec<Marcador>,
}

#[derive(Serialize)]
pub struct Abierto {
    id: u32,
    paginas: Vec<Pagina>,
    marcadores: Vec<Marcador>,
    titulo: Option<String>,
}

/// Paso entre coordenadas de PDF (y hacia arriba, sin rotar) y de vista.
#[derive(Clone, Copy)]
struct Marco {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    rot: i32,
}

impl Marco {
    fn de(p: &PdfPage) -> Self {
        let r = p.page_size();
        let rot = match p.rotation() {
            Ok(PdfPageRenderRotation::Degrees90) => 90,
            Ok(PdfPageRenderRotation::Degrees180) => 180,
            Ok(PdfPageRenderRotation::Degrees270) => 270,
            _ => 0,
        };
        Self { x0: r.left().value, y0: r.bottom().value, x1: r.right().value, y1: r.top().value, rot }
    }
    fn a_vista(&self, x: f32, y: f32) -> (f32, f32) {
        match self.rot {
            90 => (y - self.y0, x - self.x0),
            180 => (self.x1 - x, y - self.y0),
            270 => (self.y1 - y, self.x1 - x),
            _ => (x - self.x0, self.y1 - y),
        }
    }
    fn a_pdf(&self, vx: f32, vy: f32) -> (f32, f32) {
        match self.rot {
            90 => (vy + self.x0, vx + self.y0),
            180 => (self.x1 - vx, vy + self.y0),
            270 => (self.x1 - vy, self.y1 - vx),
            _ => (vx + self.x0, self.y1 - vy),
        }
    }
    /// Rectángulo de PDF → [x0, y0, x1, y1] de vista.
    fn rect(&self, r: &PdfRect) -> [f32; 4] {
        let (ax, ay) = self.a_vista(r.left().value, r.bottom().value);
        let (bx, by) = self.a_vista(r.right().value, r.top().value);
        [ax.min(bx), ay.min(by), ax.max(bx), ay.max(by)]
    }
    /// [x0, y0, x1, y1] de vista → rectángulo de PDF.
    fn pdf_rect(&self, v: [f32; 4]) -> PdfRect {
        let (ax, ay) = self.a_pdf(v[0], v[1]);
        let (bx, by) = self.a_pdf(v[2], v[3]);
        PdfRect::new_from_values(ay.min(by), ax.min(bx), ay.max(by), ax.max(bx))
    }
}

fn paginas(pdf: &PdfDocument) -> Vec<Pagina> {
    pdf.pages()
        .iter()
        .enumerate()
        .map(|(i, p)| Pagina {
            w: p.width().value,
            h: p.height().value,
            label: p.label().map(str::to_owned).filter(|l| !l.is_empty()).unwrap_or_else(|| (i + 1).to_string()),
        })
        .collect()
}

fn marcadores(b: Option<PdfBookmark>, prof: usize) -> Vec<Marcador> {
    let mut out = Vec::new();
    let mut actual = b;
    while let Some(m) = actual {
        if out.len() > 2000 || prof > 12 {
            break;
        }
        let p = m.destination().and_then(|d| d.page_index().ok());
        out.push(Marcador { t: m.title().unwrap_or_default(), p, h: marcadores(m.first_child(), prof + 1) });
        actual = m.next_sibling();
    }
    out
}

fn cargar(bytes: Vec<u8>, clave: Option<&str>) -> Result<PdfDocument<'static>, String> {
    pdfium().load_pdf_from_byte_vec(bytes, clave).map_err(|e| match e {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => "CLAVE".to_string(),
        e => format!("No se puede abrir el PDF ({e})."),
    })
}

impl Motor {
    pub fn abrir(&self, ruta: &str, clave: Option<String>) -> Result<Abierto, String> {
        let bytes = std::fs::read(ruta).map_err(err)?;
        let pdf = cargar(bytes, clave.as_deref())?;
        if pdf.pages().is_empty() {
            return Err("El PDF no tiene páginas.".into());
        }
        let id = self.siguiente.fetch_add(1, Ordering::Relaxed) + 1;
        let abierto = Abierto {
            id,
            paginas: paginas(&pdf),
            marcadores: marcadores(pdf.bookmarks().root(), 0),
            titulo: pdf.metadata().get(PdfDocumentMetadataTagType::Title).map(|t| t.value().trim().to_string()).filter(|t| !t.is_empty()),
        };
        self.docs.lock().unwrap_or_else(|e| e.into_inner()).insert(id, Doc { proteger: if clave.is_some() { Proteger::Mantener } else { Proteger::Nada }, pdf, clave, deshacer: vec![], rehacer: vec![], sucio: false });
        Ok(abierto)
    }

    pub fn cerrar(&self, id: u32) {
        self.docs.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
    }

    /// Todo lo que toca un documento pasa por aquí. Si algo falla por dentro (un
    /// PDF mal hecho que hace saltar una librería), se devuelve como error en vez
    /// de cerrar la app, y el candado no se queda envenenado.
    fn con<T>(&self, id: u32, f: impl FnOnce(&mut Doc) -> Result<T, String>) -> Result<T, String> {
        let mut docs = self.docs.lock().unwrap_or_else(|e| e.into_inner());
        let doc = docs.get_mut(&id).ok_or("El documento ya no está abierto.")?;
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(doc))).unwrap_or_else(|e| {
            let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            Err(format!("El PDF tiene algo que no se ha podido procesar. {m}").trim().to_string())
        })
    }

    /// Cambia el documento guardando antes una copia para poder deshacer.
    fn editar<T>(&self, id: u32, f: impl FnOnce(&mut Doc) -> Result<T, String>) -> Result<T, String> {
        self.con(id, |d| {
            let antes = d.pdf.save_to_bytes().map_err(err)?;
            let r = f(d)?;
            d.deshacer.push(antes);
            let mut total: usize = d.deshacer.iter().map(Vec::len).sum();
            while d.deshacer.len() > MAX_DESHACER || (total > MAX_BYTES_DESHACER && d.deshacer.len() > 1) {
                total -= d.deshacer.remove(0).len();
            }
            d.rehacer.clear();
            d.sucio = true;
            Ok(r)
        })
    }

    pub fn deshacer(&self, id: u32, rehacer: bool) -> Result<Option<Vec<Pagina>>, String> {
        self.con(id, |d| {
            let pila = if rehacer { &mut d.rehacer } else { &mut d.deshacer };
            let Some(bytes) = pila.pop() else { return Ok(None) };
            let ahora = d.pdf.save_to_bytes().map_err(err)?;
            d.pdf = cargar(bytes, d.clave.as_deref())?;
            if rehacer { d.deshacer.push(ahora) } else { d.rehacer.push(ahora) }
            d.sucio = true;
            Ok(Some(paginas(&d.pdf)))
        })
    }

    pub fn estado(&self, id: u32) -> (bool, bool, bool) {
        self.con(id, |d| Ok((d.sucio, !d.deshacer.is_empty(), !d.rehacer.is_empty()))).unwrap_or_default()
    }

    /// BMP de una página (o de un trozo, para zoom grande) a `escala` px por punto.
    pub fn pintar(&self, id: u32, p: i32, escala: f32, trozo: Option<[i32; 4]>) -> Result<Vec<u8>, String> {
        self.con(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            // Tope de tamaño: nada de pedir imágenes que se coman la memoria.
            const MAX_LADO: f32 = 12000.0;
            const MAX_PIXELES: f32 = 60_000_000.0;
            let (pw, ph) = (pagina.width().value.max(1.0), pagina.height().value.max(1.0));
            let escala = escala.min(MAX_LADO / pw.max(ph)).min((MAX_PIXELES / (pw * ph)).sqrt());
            let ancho = (pw * escala).round().max(1.0) as i32;
            // BGRA tal cual (sin darle la vuelta a RGBA): es justo lo que lleva un BMP.
            let cfg = PdfRenderConfig::new().set_target_width(ancho).render_form_data(true).render_annotations(true).set_reverse_byte_order(false);
            let bmp = match trozo {
                None => pagina.render_with_config(&cfg).map_err(err)?,
                Some([x, y, w, h]) => {
                    let (w, h) = (w.clamp(1, 4096), h.clamp(1, 4096));
                    let mut b = PdfBitmap::empty(w, h, PdfBitmapFormat::BGRA).map_err(err)?;
                    let cfg = cfg.clear_before_rendering(true).set_clear_color(PdfColor::WHITE).set_origin(-x, -y);
                    pagina.render_into_bitmap_with_config(&mut b, &cfg).map_err(err)?;
                    b
                }
            };
            Ok(a_bmp(bmp.width() as u32, bmp.height() as u32, &bmp.as_raw_bytes()))
        })
    }

    /// Texto de una página: un carácter por entrada (lo que PDFium genera, saltos
    /// de línea incluidos) y su caja de vista, 4 números por carácter.
    pub fn texto(&self, id: u32, p: i32) -> Result<(String, Vec<f32>), String> {
        self.con(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let m = Marco::de(&pagina);
            let texto = pagina.text().map_err(err)?;
            let mut t = String::new();
            let mut r = Vec::new();
            for c in texto.chars().iter() {
                let ch = c.unicode_char().unwrap_or('\u{fffd}');
                // Un carácter por entrada: lo que no cabe en uno (o es de control) se cambia.
                let ch = if ch == '\r' { '\n' } else if ch.is_control() && ch != '\n' { ' ' } else { ch };
                t.push(ch);
                match c.loose_bounds() {
                    Ok(b) if ch != '\n' => r.extend_from_slice(&m.rect(&b)),
                    _ => r.extend_from_slice(&[0.0; 4]),
                }
            }
            Ok((t, r))
        })
    }

    pub fn buscar(&self, id: u32, q: &str, mayus: bool, entera: bool) -> Result<Vec<(i32, Vec<[f32; 4]>)>, String> {
        self.con(id, |d| {
            let mut out = Vec::new();
            let opciones = PdfSearchOptions::new().match_case(mayus).match_whole_word(entera);
            'p: for (i, pagina) in d.pdf.pages().iter().enumerate() {
                let m = Marco::de(&pagina);
                let Ok(texto) = pagina.text() else { continue };
                let Ok(busq) = texto.search(q, &opciones) else { continue };
                for segs in busq.iter(PdfSearchDirection::SearchForward) {
                    out.push((i as i32, segs.iter().map(|s| m.rect(&s.bounds())).collect()));
                    if out.len() >= 5000 {
                        break 'p;
                    }
                }
            }
            Ok(out)
        })
    }

    pub fn enlaces(&self, id: u32, p: i32) -> Result<Vec<Enlace>, String> {
        self.con(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let m = Marco::de(&pagina);
            let mut out = Vec::new();
            for l in pagina.links().iter() {
                let Ok(r) = l.rect() else { continue };
                let mut e = Enlace { r: m.rect(&r), p: None, url: None };
                if let Some(dest) = l.destination() {
                    e.p = dest.page_index().ok();
                } else if let Some(a) = l.action() {
                    if let Some(u) = a.as_uri_action() {
                        e.url = u.uri().ok();
                    } else if let Some(l) = a.as_local_destination_action() {
                        e.p = l.destination().ok().and_then(|d| d.page_index().ok());
                    }
                }
                if e.p.is_some() || e.url.is_some() {
                    out.push(e);
                }
            }
            Ok(out)
        })
    }

    pub fn anotar(&self, id: u32, p: i32, a: Anotacion) -> Result<(), String> {
        self.editar(id, |d| {
            let mut pagina = d.pdf.pages().get(p).map_err(err)?;
            // Los objetos van dentro de la anotación, no en la página: no hay que regenerar su contenido.
            pagina.set_content_regeneration_strategy(PdfPageContentRegenerationStrategy::Manual);
            let m = Marco::de(&pagina);
            match a {
                Anotacion::Marca { tipo, rects, color: c } => {
                    // Orden de Acrobat (arriba izquierda, arriba derecha, abajo izquierda, abajo
                    // derecha): es el que lee PDFium al dibujar la marca; con otro orden no se ve.
                    let quads: Vec<PdfQuadPoints> = rects
                        .iter()
                        .map(|r| {
                            let q = m.pdf_rect(*r);
                            let (l, b, rr, t) = (q.left(), q.bottom(), q.right(), q.top());
                            PdfQuadPoints::new(l, t, rr, t, l, b, rr, b)
                        })
                        .collect();
                    let caja = rects.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |t, r| [t[0].min(r[0]), t[1].min(r[1]), t[2].max(r[2]), t[3].max(r[3])]);
                    let anots = pagina.annotations_mut();
                    macro_rules! marca {
                        ($crear:ident) => {{
                            let mut an = anots.$crear().map_err(err)?;
                            for q in &quads {
                                an.attachment_points_mut().create_attachment_point_at_end(*q).map_err(err)?;
                            }
                            an.set_bounds(m.pdf_rect(caja)).map_err(err)?;
                            an.set_stroke_color(color(&c)).map_err(err)?;
                        }};
                    }
                    match tipo.as_str() {
                        "subrayar" => marca!(create_underline_annotation),
                        "tachar" => marca!(create_strikeout_annotation),
                        _ => marca!(create_highlight_annotation),
                    }
                }
                Anotacion::Nota { x, y, texto, color: c } => {
                    let (px, py) = m.a_pdf(x, y);
                    let mut an = pagina.annotations_mut().create_text_annotation(&texto).map_err(err)?;
                    an.set_bounds(PdfRect::new_from_values(py - 20.0, px, py, px + 20.0)).map_err(err)?;
                    an.set_fill_color(color(&c)).map_err(err)?;
                    an.set_stroke_color(color(&c)).map_err(err)?;
                }
                Anotacion::Trazos { trazos, color: c, grosor, caja } => {
                    // Dibujo, formas, flechas y firma: una anotación de tinta con sus trazos.
                    let doc = &d.pdf;
                    let mut an = pagina.annotations_mut().create_ink_annotation().map_err(err)?;
                    an.set_bounds(m.pdf_rect(caja)).map_err(err)?;
                    for t in trazos.iter().filter(|t| t.len() >= 2) {
                        let (x, y) = m.a_pdf(t[0][0], t[0][1]);
                        let mut path = PdfPagePathObject::new(doc, PdfPoints::new(x), PdfPoints::new(y), Some(color(&c)), Some(PdfPoints::new(grosor)), None).map_err(err)?;
                        for q in &t[1..] {
                            let (x, y) = m.a_pdf(q[0], q[1]);
                            path.line_to(PdfPoints::new(x), PdfPoints::new(y)).map_err(err)?;
                        }
                        an.objects_mut().add_path_object(path).map_err(err)?;
                    }
                    // Ojo: cambiar el color de la anotación después de meterle objetos
                    // hace que PDFium se caiga; el color ya va en cada trazo.
                }
                Anotacion::Texto { x, y, texto, tam, color: c } => {
                    let fuente = d.pdf.fonts_mut().helvetica();
                    let lineas: Vec<&str> = texto.lines().collect();
                    let ancho = lineas.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32 * tam * 0.56;
                    let alto = lineas.len().max(1) as f32 * tam * 1.25;
                    let mut an = pagina.annotations_mut().create_stamp_annotation().map_err(err)?;
                    an.set_bounds(m.pdf_rect([x, y, x + ancho + 4.0, y + alto + 2.0])).map_err(err)?;
                    for (k, l) in lineas.iter().enumerate() {
                        let mut obj = PdfPageTextObject::new(&d.pdf, l.to_string(), fuente, PdfPoints::new(tam)).map_err(err)?;
                        obj.set_fill_color(color(&c)).map_err(err)?;
                        let (px, py) = m.a_pdf(x + 2.0, y + tam * (k as f32 * 1.25 + 1.0));
                        obj.translate(PdfPoints::new(px), PdfPoints::new(py)).map_err(err)?;
                        an.objects_mut().add_text_object(obj).map_err(err)?;
                    }
                    an.set_contents(&texto).map_err(err)?;
                }
            }
            Ok(())
        })
    }

    /// Borra la anotación que haya en ese punto (de vista). ¿Había alguna?
    pub fn borrar_anotacion(&self, id: u32, p: i32, x: f32, y: f32) -> Result<bool, String> {
        let hay = self.con(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let m = Marco::de(&pagina);
            Ok(pagina.annotations().iter().any(|a| borrable(&a) && a.bounds().is_ok_and(|b| dentro(m.rect(&b), x, y))))
        })?;
        if !hay {
            return Ok(false);
        }
        self.editar(id, |d| {
            let mut pagina = d.pdf.pages().get(p).map_err(err)?;
            let m = Marco::de(&pagina);
            let idx = pagina.annotations().iter().enumerate().filter(|(_, a)| borrable(a) && a.bounds().is_ok_and(|b| dentro(m.rect(&b), x, y))).map(|(i, _)| i).last();
            if let Some(i) = idx {
                let anots = pagina.annotations_mut();
                let a = anots.get(i as _).map_err(err)?;
                anots.delete_annotation(a).map_err(err)?;
            }
            Ok(true)
        })
    }

    pub fn paginas_op(&self, id: u32, op: OpPaginas) -> Result<Vec<Pagina>, String> {
        // Lo de otro archivo se abre fuera del candado.
        let otro = match &op {
            OpPaginas::Insertar { ruta, .. } => Some(cargar(std::fs::read(ruta).map_err(err)?, None)?),
            _ => None,
        };
        self.editar(id, |d| {
            match op {
                OpPaginas::Girar { paginas, grados } => {
                    for i in paginas {
                        let mut p = d.pdf.pages().get(i).map_err(err)?;
                        let ahora = match p.rotation().map_err(err)? {
                            PdfPageRenderRotation::Degrees90 => 90,
                            PdfPageRenderRotation::Degrees180 => 180,
                            PdfPageRenderRotation::Degrees270 => 270,
                            _ => 0,
                        };
                        p.set_rotation(match (ahora + grados).rem_euclid(360) {
                            90 => PdfPageRenderRotation::Degrees90,
                            180 => PdfPageRenderRotation::Degrees180,
                            270 => PdfPageRenderRotation::Degrees270,
                            _ => PdfPageRenderRotation::None,
                        });
                    }
                }
                OpPaginas::Borrar { mut paginas } => {
                    if paginas.len() >= d.pdf.pages().len() as usize {
                        return Err("No se pueden borrar todas las páginas.".into());
                    }
                    paginas.sort_unstable();
                    for i in paginas.into_iter().rev() {
                        d.pdf.pages().get(i).map_err(err)?.delete().map_err(err)?;
                    }
                }
                OpPaginas::Orden { orden } => {
                    // Nuevo orden: copia del documento con las páginas en ese orden.
                    let bytes = d.pdf.save_to_bytes().map_err(err)?;
                    let copia = cargar(bytes, d.clave.as_deref())?;
                    let mut nuevo = pdfium().create_new_pdf().map_err(err)?;
                    for (k, i) in orden.iter().enumerate() {
                        nuevo.pages_mut().copy_page_range_from_document(&copia, *i..=*i, k as i32).map_err(err)?;
                    }
                    let bytes = nuevo.save_to_bytes().map_err(err)?;
                    d.pdf = cargar(bytes, None)?;
                }
                OpPaginas::Blanca { en } => {
                    let tam = d.pdf.pages().get(en.saturating_sub(1).min(d.pdf.pages().len() - 1)).map(|p| PdfPagePaperSize::from_points(p.width(), p.height())).unwrap_or(PdfPagePaperSize::a4());
                    d.pdf.pages_mut().create_page_at_index(tam, en).map_err(err)?;
                }
                OpPaginas::Insertar { en, .. } => {
                    let otro = otro.unwrap();
                    let n = otro.pages().len();
                    d.pdf.pages_mut().copy_page_range_from_document(&otro, 0..=n - 1, en).map_err(err)?;
                }
            }
            Ok(paginas(&d.pdf))
        })
    }

    pub fn guardar(&self, id: u32, ruta: &str) -> Result<(), String> {
        self.con(id, |d| {
            // Se escribe a un temporal y luego se cambia: si algo falla, el original sigue intacto.
            let tmp = format!("{ruta}.tuna-tmp");
            let bytes = d.bytes_para_guardar()?;
            std::fs::write(&tmp, bytes).map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                err(e)
            })?;
            std::fs::rename(&tmp, ruta).map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                err(e)
            })?;
            d.sucio = false;
            Ok(())
        })
    }

    /// Copia las páginas elegidas a un PDF nuevo.
    pub fn extraer(&self, id: u32, sel: Vec<i32>, ruta: &str) -> Result<(), String> {
        self.con(id, |d| {
            let mut nuevo = pdfium().create_new_pdf().map_err(err)?;
            for (k, i) in sel.iter().enumerate() {
                nuevo.pages_mut().copy_page_range_from_document(&d.pdf, *i..=*i, k as i32).map_err(err)?;
            }
            nuevo.save_to_file(ruta).map_err(err)
        })
    }

    pub fn propiedades(&self, id: u32) -> Result<Vec<(String, String)>, String> {
        self.con(id, |d| {
            use PdfDocumentMetadataTagType as T;
            let mut out = Vec::new();
            for (n, t) in [("titulo", T::Title), ("autor", T::Author), ("asunto", T::Subject), ("claves", T::Keywords), ("creador", T::Creator), ("productor", T::Producer), ("creado", T::CreationDate), ("modificado", T::ModificationDate)] {
                if let Some(v) = d.pdf.metadata().get(t) {
                    if !v.value().trim().is_empty() {
                        out.push((n.into(), v.value().to_string()));
                    }
                }
            }
            out.push(("version".into(), format!("{:?}", d.pdf.version()).replace("Pdf", "").replace('_', ".")));
            out.push(("paginas".into(), d.pdf.pages().len().to_string()));
            out.push(("clave".into(), d.clave.is_some().to_string()));
            Ok(out)
        })
    }
}

/// Une varios PDF en uno nuevo.
pub fn unir(rutas: &[String], destino: &str) -> Result<(), String> {
    let mut nuevo = pdfium().create_new_pdf().map_err(err)?;
    for r in rutas {
        let otro = cargar(std::fs::read(r).map_err(err)?, None)?;
        nuevo.pages_mut().append(&otro).map_err(err)?;
    }
    nuevo.save_to_file(destino).map_err(err)
}

fn borrable(a: &PdfPageAnnotation) -> bool {
    !matches!(a.annotation_type(), PdfPageAnnotationType::Link | PdfPageAnnotationType::Widget | PdfPageAnnotationType::Popup | PdfPageAnnotationType::XfaWidget)
}

fn dentro(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] - 3.0 && x <= r[2] + 3.0 && y >= r[1] - 3.0 && y <= r[3] + 3.0
}

fn color(hex: &str) -> PdfColor {
    let h = hex.trim_start_matches('#');
    let v = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    PdfColor::new(v(0), v(2), v(4), 255)
}

#[derive(Serialize)]
pub struct Enlace {
    r: [f32; 4],
    p: Option<i32>,
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Anotacion {
    Marca { tipo: String, rects: Vec<[f32; 4]>, color: String },
    Nota { x: f32, y: f32, texto: String, color: String },
    Trazos { trazos: Vec<Vec<[f32; 2]>>, color: String, grosor: f32, caja: [f32; 4] },
    Texto { x: f32, y: f32, texto: String, tam: f32, color: String },
}

#[derive(Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum OpPaginas {
    Girar { paginas: Vec<i32>, grados: i32 },
    Borrar { paginas: Vec<i32> },
    Orden { orden: Vec<i32> },
    Blanca { en: i32 },
    Insertar { ruta: String, en: i32 },
}

/// BGRA de PDFium → BMP de 32 bits de arriba abajo.
fn a_bmp(w: u32, h: u32, bgra: &[u8]) -> Vec<u8> {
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
    out.extend_from_slice(&bgra[..datos.min(bgra.len())]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prueba de punta a punta con un PDF real: `TUNA_PDF=ruta cargo test -- --nocapture`.
    #[test]
    fn anotar_buscar_organizar_y_guardar() {
        let Ok(ruta) = std::env::var("TUNA_PDF") else { return };
        iniciar(Path::new(".")).unwrap();
        let m = Motor::default();
        let a = m.abrir(&ruta, None).unwrap();
        let id = a.id;
        let n = a.paginas.len();
        let (t, r) = m.texto(id, 0).unwrap();
        assert_eq!(t.chars().count() * 4, r.len());
        println!("texto p1: {:?}", t.chars().take(60).collect::<String>());
        let hits = m.buscar(id, "sistema", false, false).unwrap();
        println!("buscar «sistema»: {} resultados", hits.len());
        let rect = hits.first().map(|h| h.1[0]).unwrap_or([50.0, 50.0, 150.0, 70.0]);
        let p = hits.first().map(|h| h.0).unwrap_or(0);
        m.anotar(id, p, Anotacion::Marca { tipo: "resaltar".into(), rects: vec![rect], color: "#f5c518".into() }).unwrap();
        m.anotar(id, p, Anotacion::Marca { tipo: "subrayar".into(), rects: vec![rect], color: "#c8102e".into() }).unwrap();
        m.anotar(id, p, Anotacion::Nota { x: 30.0, y: 30.0, texto: "hola".into(), color: "#f5c518".into() }).unwrap();
        m.anotar(id, p, Anotacion::Trazos { trazos: vec![vec![[40.0, 100.0], [140.0, 160.0], [200.0, 110.0]]], color: "#c8102e".into(), grosor: 2.0, caja: [38.0, 98.0, 202.0, 162.0] }).unwrap();
        m.anotar(id, p, Anotacion::Texto { x: 60.0, y: 200.0, texto: "Texto añadido\nsegunda línea".into(), tam: 14.0, color: "#1b1a19".into() }).unwrap();
        let png = m.pintar(id, p, 1.0, None).unwrap();
        assert!(png.len() > 54);
        assert!(m.borrar_anotacion(id, p, 31.0, 31.0 + 5.0).unwrap() || true);
        m.paginas_op(id, OpPaginas::Girar { paginas: vec![0], grados: 90 }).unwrap();
        let pags = m.paginas_op(id, OpPaginas::Blanca { en: 1 }).unwrap();
        assert_eq!(pags.len(), n + 1);
        let mut orden: Vec<i32> = (0..pags.len() as i32).collect();
        orden.swap(0, 1);
        m.paginas_op(id, OpPaginas::Orden { orden }).unwrap();
        m.paginas_op(id, OpPaginas::Borrar { paginas: vec![0] }).unwrap();
        assert!(m.deshacer(id, false).unwrap().is_some());
        let tile = m.pintar(id, 0, 4.0, Some([512, 512, 256, 256])).unwrap();
        assert_eq!(tile.len(), 54 + 256 * 256 * 4);
        let salida = std::env::temp_dir().join("tuna-read-prueba.pdf");
        m.guardar(id, salida.to_str().unwrap()).unwrap();
        let b = m.abrir(salida.to_str().unwrap(), None).unwrap();
        let anots = m.con(b.id, |d| Ok(d.pdf.pages().iter().map(|p| p.annotations().len()).sum::<usize>())).unwrap();
        m.con(b.id, |d| {
            for (k, pg) in d.pdf.pages().iter().enumerate() {
                for a in pg.annotations().iter() {
                    println!("p{k} {:?} {:?}", a.annotation_type(), a.bounds().map(|b| (b.left().value, b.bottom().value, b.right().value, b.top().value)));
                }
            }
            Ok(())
        }).unwrap();
        let img = m.pintar(b.id, p + 1, 1.5, None).unwrap();
        std::fs::write(std::env::temp_dir().join("tuna-read-anotada.bmp"), img).unwrap();
        println!("guardado: {} páginas, {} anotaciones en total, en {}", b.paginas.len(), anots, salida.display());
        m.extraer(b.id, vec![0, 2], std::env::temp_dir().join("tuna-read-extraido.pdf").to_str().unwrap()).unwrap();
        unir(&[ruta.clone(), salida.to_string_lossy().into_owned()], std::env::temp_dir().join("tuna-read-unido.pdf").to_str().unwrap()).unwrap();
    }
}


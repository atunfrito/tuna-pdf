//! Más cosas del motor: formularios, comentarios, OCR, tachado seguro, dividir,
//! exportar, adjuntos, contraseñas y lo que se hace con lopdf (extras.rs).

use super::*;
use crate::extras;

#[derive(Clone)]
pub enum Proteger {
    /// Sin contraseña.
    Nada,
    /// Se abrió con contraseña: se guarda con la misma.
    Mantener,
    Poner(extras::Proteccion),
    Quitar,
}

impl Doc {
    /// Bytes para escribir en disco, con la contraseña que toque.
    pub(super) fn bytes_para_guardar(&self) -> Result<Vec<u8>, String> {
        let bytes = self.pdf.save_to_bytes().map_err(err)?;
        match &self.proteger {
            Proteger::Nada | Proteger::Mantener => Ok(bytes),
            Proteger::Poner(p) => {
                let mut l = extras::cargar(&bytes, self.clave.as_deref())?;
                l.trailer.remove(b"Encrypt");
                extras::cifrar(&mut l, p)?;
                extras::a_bytes(&mut l)
            }
            Proteger::Quitar => {
                let mut l = extras::cargar(&bytes, self.clave.as_deref())?;
                l.trailer.remove(b"Encrypt");
                extras::a_bytes(&mut l)
            }
        }
    }

    /// Recarga el documento desde bytes sin cifrar (tras cambiarlo con lopdf).
    fn recargar(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        self.pdf = cargar(bytes, None)?;
        if matches!(self.proteger, Proteger::Mantener) {
            // Lo que era con contraseña sigue con ella al guardar.
            let c = self.clave.clone().unwrap_or_default();
            self.proteger = Proteger::Poner(extras::Proteccion { abrir: c, permisos: String::new(), imprimir: true, copiar: true, editar: true });
        }
        self.clave = None;
        Ok(())
    }
}

#[derive(Serialize)]
pub struct Campo {
    i: i32,
    tipo: &'static str,
    r: [f32; 4],
    nombre: String,
    valor: String,
    marcado: bool,
    opciones: Vec<String>,
    multilinea: bool,
    solo_lectura: bool,
}

#[derive(Serialize)]
pub struct Comentario {
    pub(crate) p: i32,
    pub(crate) i: i32,
    pub(crate) tipo: &'static str,
    pub(crate) texto: String,
    pub(crate) autor: String,
    pub(crate) fecha: String,
    pub(crate) r: [f32; 4],
    pub(crate) movible: bool,
}

fn tipo_anot(t: PdfPageAnnotationType) -> &'static str {
    use PdfPageAnnotationType as T;
    match t {
        T::Highlight => "resaltado",
        T::Underline => "subrayado",
        T::Strikeout => "tachado",
        T::Squiggly => "ondulado",
        T::Text => "nota",
        T::FreeText | T::Stamp => "texto",
        T::Ink => "dibujo",
        T::Square | T::Circle | T::Line | T::Polygon | T::Polyline => "forma",
        _ => "otro",
    }
}

fn abierto(id: u32, d: &Doc) -> Abierto {
    Abierto {
        id,
        paginas: paginas(&d.pdf),
        marcadores: marcadores(d.pdf.bookmarks().root(), 0),
        titulo: d.pdf.metadata().get(PdfDocumentMetadataTagType::Title).map(|t| t.value().trim().to_string()).filter(|t| !t.is_empty()),
    }
}

impl Motor {
    /// Cambia el documento con lopdf (lo que PDFium no sabe) y lo vuelve a cargar.
    fn transformar(&self, id: u32, f: impl FnOnce(&mut lopdf::Document) -> Result<(), String>) -> Result<Abierto, String> {
        self.editar(id, |d| {
            let bytes = d.pdf.save_to_bytes().map_err(err)?;
            let mut l = extras::cargar(&bytes, d.clave.as_deref())?;
            l.trailer.remove(b"Encrypt");
            f(&mut l)?;
            d.recargar(extras::a_bytes(&mut l)?)?;
            Ok(abierto(id, d))
        })
    }

    pub fn poner_metadatos(&self, id: u32, campos: std::collections::BTreeMap<String, String>) -> Result<Abierto, String> {
        self.transformar(id, |l| extras::metadatos(l, &campos))
    }

    pub fn poner_marcadores(&self, id: u32, lista: Vec<extras::Marcador>) -> Result<Abierto, String> {
        self.transformar(id, |l| extras::marcadores(l, &lista))
    }

    pub fn poner_etiquetas(&self, id: u32, desde: i64, estilo: String, prefijo: String, inicio: i64) -> Result<Abierto, String> {
        self.transformar(id, |l| extras::etiquetas(l, desde, &estilo, &prefijo, inicio))
    }

    pub fn capas(&self, id: u32) -> Result<Vec<extras::Capa>, String> {
        self.con(id, |d| {
            let bytes = d.pdf.save_to_bytes().map_err(err)?;
            Ok(extras::capas(&extras::cargar(&bytes, d.clave.as_deref())?))
        })
    }

    pub fn poner_capas(&self, id: u32, ocultas: Vec<(u32, u16)>) -> Result<Abierto, String> {
        self.transformar(id, |l| extras::poner_capas(l, &ocultas))
    }

    pub fn proteger(&self, id: u32, p: Option<extras::Proteccion>) -> Result<(), String> {
        self.con(id, |d| {
            d.proteger = match p {
                Some(p) if !p.abrir.is_empty() || !p.permisos.is_empty() => Proteger::Poner(p),
                _ if d.clave.is_some() || matches!(d.proteger, Proteger::Poner(_) | Proteger::Mantener) => Proteger::Quitar,
                _ => Proteger::Nada,
            };
            d.sucio = true;
            Ok(())
        })
    }

    pub fn protegido(&self, id: u32) -> bool {
        self.con(id, |d| Ok(matches!(d.proteger, Proteger::Poner(_) | Proteger::Mantener))).unwrap_or(false)
    }

    /// Comprime y devuelve (bytes antes, bytes después, páginas).
    pub fn comprimir(&self, id: u32, calidad: u8, lado: u32) -> Result<(usize, usize, Vec<Pagina>), String> {
        self.editar(id, |d| {
            let bytes = d.pdf.save_to_bytes().map_err(err)?;
            let mut l = extras::cargar(&bytes, d.clave.as_deref())?;
            l.trailer.remove(b"Encrypt");
            let limpio = extras::a_bytes(&mut l)?;
            let nuevo = extras::comprimir(&limpio, calidad, lado)?;
            let (a, b) = (bytes.len(), nuevo.len());
            d.recargar(nuevo)?;
            Ok((a, b, paginas(&d.pdf)))
        })
    }

    // ---- Formularios ----------------------------------------------------------

    pub fn campos(&self, id: u32, p: i32) -> Result<Vec<Campo>, String> {
        self.con(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let m = Marco::de(&pagina);
            let mut out = Vec::new();
            for (i, a) in pagina.annotations().iter().enumerate() {
                let Some(f) = a.as_form_field() else { continue };
                let Ok(b) = a.bounds() else { continue };
                let mut c = Campo {
                    i: i as i32,
                    tipo: "otro",
                    r: m.rect(&b),
                    nombre: f.name().unwrap_or_default(),
                    valor: String::new(),
                    marcado: false,
                    opciones: vec![],
                    multilinea: false,
                    solo_lectura: f.is_read_only(),
                };
                match f {
                    PdfFormField::Text(t) => {
                        c.tipo = "texto";
                        c.valor = t.value().unwrap_or_default();
                        c.multilinea = t.is_multiline();
                    }
                    PdfFormField::Checkbox(t) => {
                        c.tipo = "casilla";
                        c.marcado = t.is_checked().unwrap_or(false);
                    }
                    PdfFormField::RadioButton(t) => {
                        c.tipo = "radio";
                        c.marcado = t.is_checked().unwrap_or(false);
                    }
                    PdfFormField::ComboBox(t) => {
                        c.tipo = "lista";
                        c.valor = t.value().unwrap_or_default();
                        c.opciones = t.options().iter().filter_map(|o| o.label().cloned()).collect();
                    }
                    PdfFormField::ListBox(t) => {
                        c.tipo = "lista";
                        c.opciones = t.options().iter().filter_map(|o| o.label().cloned()).collect();
                        c.valor = t.options().iter().find(|o| o.is_set()).and_then(|o| o.label().cloned()).unwrap_or_default();
                    }
                    _ => continue,
                }
                out.push(c);
            }
            Ok(out)
        })
    }

    pub fn poner_campo(&self, id: u32, p: i32, i: i32, valor: String, marcado: bool) -> Result<(), String> {
        let mut lista = None;
        self.editar(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let mut a = pagina.annotations().get(i as _).map_err(err)?;
            let Some(f) = a.as_form_field_mut() else { return Err("No es un campo.".into()) };
            match f {
                PdfFormField::Text(t) => t.set_value(&valor).map_err(err)?,
                PdfFormField::Checkbox(t) => t.set_checked(marcado).map_err(err)?,
                PdfFormField::RadioButton(t) => t.set_checked().map_err(err)?,
                PdfFormField::ComboBox(t) => lista = t.name(),
                PdfFormField::ListBox(t) => lista = t.name(),
                _ => {}
            }
            Ok(())
        })?;
        // Las listas desplegables no las cambia PDFium: se hace con lopdf.
        if let Some(nombre) = lista {
            self.transformar(id, |l| {
                let ids: Vec<lopdf::ObjectId> = l.objects.keys().copied().collect();
                for oid in ids {
                    let Ok(dic) = l.get_dictionary_mut(oid) else { continue };
                    let es = matches!(dic.get(b"T"), Ok(lopdf::Object::String(b, _)) if String::from_utf8_lossy(b) == nombre);
                    if es {
                        dic.set("V", lopdf::Object::string_literal(valor.as_bytes().to_vec()));
                        dic.remove(b"AP");
                    }
                }
                let af = l.catalog().ok().and_then(|c| c.get(b"AcroForm").ok()).and_then(|o| o.as_reference().ok());
                if let Some(af) = af {
                    if let Ok(af) = l.get_dictionary_mut(af) {
                        af.set("NeedAppearances", true);
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Vacía los campos de texto y desmarca las casillas.
    pub fn borrar_formulario(&self, id: u32) -> Result<(), String> {
        self.editar(id, |d| {
            for pagina in d.pdf.pages().iter() {
                for mut a in pagina.annotations().iter() {
                    match a.as_form_field_mut() {
                        Some(PdfFormField::Text(t)) if !t.is_read_only() => t.set_value("").map_err(err)?,
                        Some(PdfFormField::Checkbox(t)) if !t.is_read_only() => t.set_checked(false).map_err(err)?,
                        _ => {}
                    }
                }
            }
            Ok(())
        })
    }

    // ---- Comentarios ------------------------------------------------------------

    pub fn comentarios(&self, id: u32, solo: Option<i32>) -> Result<Vec<Comentario>, String> {
        self.con(id, |d| {
            let mut out = Vec::new();
            for (k, pagina) in d.pdf.pages().iter().enumerate() {
                if solo.is_some_and(|s| s != k as i32) {
                    continue;
                }
                let m = Marco::de(&pagina);
                for (i, a) in pagina.annotations().iter().enumerate() {
                    let tipo = tipo_anot(a.annotation_type());
                    if tipo == "otro" {
                        continue;
                    }
                    let Ok(b) = a.bounds() else { continue };
                    out.push(Comentario {
                        p: k as i32,
                        i: i as i32,
                        tipo,
                        texto: a.contents().unwrap_or_default(),
                        autor: a.creator().unwrap_or_default(),
                        fecha: a.modification_date().or_else(|| a.creation_date()).unwrap_or_default(),
                        r: m.rect(&b),
                        movible: matches!(tipo, "nota" | "texto" | "dibujo" | "forma"),
                    });
                }
                if out.len() > 5000 {
                    break;
                }
            }
            Ok(out)
        })
    }

    pub fn editar_comentario(&self, id: u32, p: i32, i: i32, texto: String) -> Result<(), String> {
        self.editar(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            pagina.annotations().get(i as _).map_err(err)?.set_contents(&texto).map_err(err)
        })
    }

    pub fn borrar_anotacion_i(&self, id: u32, p: i32, i: i32) -> Result<(), String> {
        self.editar(id, |d| {
            let mut pagina = d.pdf.pages().get(p).map_err(err)?;
            let anots = pagina.annotations_mut();
            let a = anots.get(i as _).map_err(err)?;
            anots.delete_annotation(a).map_err(err)
        })
    }

    /// Mueve una anotación (en puntos de vista). Las marcas de texto no se mueven.
    pub fn mover_anotacion(&self, id: u32, p: i32, i: i32, dx: f32, dy: f32) -> Result<(), String> {
        self.editar(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let m = Marco::de(&pagina);
            let mut a = pagina.annotations().get(i as _).map_err(err)?;
            let r = m.rect(&a.bounds().map_err(err)?);
            a.set_bounds(m.pdf_rect([r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy])).map_err(err)
        })
    }

    // ---- OCR y tachado seguro ------------------------------------------------------

    /// Reconoce el texto (OCR de Windows) y lo deja como capa invisible: se puede
    /// buscar y copiar. Sin `todas`, se salta las páginas que ya tienen texto.
    pub fn ocr(&self, id: u32, sel: Vec<i32>, todas: bool) -> Result<usize, String> {
        self.editar(id, |d| {
            let mut hechas = 0;
            for p in sel {
                let pagina = d.pdf.pages().get(p).map_err(err)?;
                if !todas && pagina.text().map(|t| t.all().trim().chars().count() > 20).unwrap_or(false) {
                    continue;
                }
                drop(pagina);
                ocr_pagina(&mut d.pdf, p)?;
                hechas += 1;
            }
            Ok(hechas)
        })
    }

    /// Tacha de verdad: la página pasa a ser una imagen con las zonas en negro (el
    /// texto y lo que hubiera debajo desaparecen del archivo) y luego se le pasa el
    /// OCR para que el resto se siga pudiendo buscar.
    pub fn redactar(&self, id: u32, p: i32, rects: Vec<[f32; 4]>) -> Result<Vec<Pagina>, String> {
        self.editar(id, |d| {
            let escala = 200.0 / 72.0;
            let (vw, vh, w, h, bgra) = {
                let pagina = d.pdf.pages().get(p).map_err(err)?;
                let cfg = PdfRenderConfig::new()
                    .set_target_width((pagina.width().value * escala) as i32)
                    .render_form_data(true)
                    .render_annotations(true)
                    .set_reverse_byte_order(false);
                let b = pagina.render_with_config(&cfg).map_err(err)?;
                (pagina.width().value, pagina.height().value, b.width() as u32, b.height() as u32, b.as_raw_bytes())
            };
            let k = w as f32 / vw;
            let mut rgb = image::RgbImage::new(w, h);
            for (i, px) in bgra.chunks_exact(4).enumerate().take((w * h) as usize) {
                rgb.put_pixel(i as u32 % w, i as u32 / w, image::Rgb([px[2], px[1], px[0]]));
            }
            for r in &rects {
                let (x0, y0) = ((r[0] * k).floor().max(0.0) as u32, (r[1] * k).floor().max(0.0) as u32);
                let (x1, y1) = (((r[2] * k).ceil() as u32).min(w), ((r[3] * k).ceil() as u32).min(h));
                for y in y0..y1 {
                    for x in x0..x1 {
                        rgb.put_pixel(x, y, image::Rgb([0, 0, 0]));
                    }
                }
            }
            let mut jpg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 88).encode_image(&rgb).map_err(err)?;
            // Página nueva (sin rotación) con la imagen; la vieja se borra entera.
            let mut nueva = d.pdf.pages_mut().create_page_at_index(PdfPagePaperSize::Custom(PdfPoints::new(vw), PdfPoints::new(vh)), p).map_err(err)?;
            let mut img = PdfPageImageObject::new_from_jpeg_reader(&d.pdf, std::io::Cursor::new(jpg)).map_err(err)?;
            img.scale(vw, vh).map_err(err)?;
            nueva.objects_mut().add_image_object(img).map_err(err)?;
            drop(nueva);
            d.pdf.pages().get(p + 1).map_err(err)?.delete().map_err(err)?;
            let _ = ocr_pagina(&mut d.pdf, p);
            Ok(paginas(&d.pdf))
        })
    }

    // ---- Dividir, exportar, adjuntos, firmas ------------------------------------

    /// Parte el PDF: cada `cada` páginas, o antes de cada página de `cortes`.
    pub fn dividir(&self, id: u32, cada: usize, cortes: Vec<i32>, carpeta: &str, base: &str) -> Result<Vec<String>, String> {
        self.con(id, |d| {
            let n = d.pdf.pages().len();
            let mut inicios: Vec<i32> = if cada > 0 { (0..n).step_by(cada).collect() } else { std::iter::once(0).chain(cortes.into_iter().filter(|&c| c > 0 && c < n)).collect() };
            inicios.sort_unstable();
            inicios.dedup();
            let mut out = Vec::new();
            for (k, &a) in inicios.iter().enumerate() {
                let b = inicios.get(k + 1).copied().unwrap_or(n) - 1;
                let mut nuevo = pdfium().create_new_pdf().map_err(err)?;
                nuevo.pages_mut().copy_page_range_from_document(&d.pdf, a..=b, 0).map_err(err)?;
                let ruta = Path::new(carpeta).join(format!("{base} ({}-{}).pdf", a + 1, b + 1));
                nuevo.save_to_file(&ruta).map_err(err)?;
                out.push(ruta.to_string_lossy().into_owned());
            }
            Ok(out)
        })
    }

    pub fn exportar_imagenes(&self, id: u32, sel: Vec<i32>, ppp: f32, carpeta: &str, base: &str, jpg: bool) -> Result<usize, String> {
        self.con(id, |d| {
            for &p in &sel {
                let pagina = d.pdf.pages().get(p).map_err(err)?;
                let cfg = PdfRenderConfig::new().set_target_width((pagina.width().value * ppp / 72.0) as i32).render_form_data(true).render_annotations(true);
                let img = pagina.render_with_config(&cfg).map_err(err)?.as_image().map_err(err)?;
                let ruta = Path::new(carpeta).join(format!("{base} - {}.{}", p + 1, if jpg { "jpg" } else { "png" }));
                if jpg {
                    image::DynamicImage::ImageRgb8(img.to_rgb8()).save_with_format(&ruta, image::ImageFormat::Jpeg).map_err(err)?;
                } else {
                    img.save_with_format(&ruta, image::ImageFormat::Png).map_err(err)?;
                }
            }
            Ok(sel.len())
        })
    }

    pub fn exportar_texto(&self, id: u32, ruta: &str) -> Result<(), String> {
        self.con(id, |d| {
            let mut t = String::new();
            for (k, p) in d.pdf.pages().iter().enumerate() {
                if k > 0 {
                    t.push_str("\n\n\u{c}\n");
                }
                t.push_str(&p.text().map(|x| x.all()).unwrap_or_default());
            }
            std::fs::write(ruta, t.replace('\r', "")).map_err(err)
        })
    }

    pub fn adjuntos(&self, id: u32) -> Result<Vec<(String, usize)>, String> {
        self.con(id, |d| Ok(d.pdf.attachments().iter().map(|a| (a.name(), a.len())).collect()))
    }

    pub fn guardar_adjunto(&self, id: u32, i: i32, ruta: &str) -> Result<(), String> {
        self.con(id, |d| d.pdf.attachments().get(i as _).map_err(err)?.save_to_file(ruta).map_err(err))
    }

    pub fn anadir_adjunto(&self, id: u32, ruta: &str) -> Result<(), String> {
        let nombre = Path::new(ruta).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let bytes = std::fs::read(ruta).map_err(err)?;
        self.editar(id, |d| d.pdf.attachments_mut().create_attachment_from_bytes(&nombre, &bytes).map(|_| ()).map_err(err))
    }

    pub fn borrar_adjunto(&self, id: u32, i: i32) -> Result<(), String> {
        self.editar(id, |d| d.pdf.attachments_mut().delete_at_index(i as _).map_err(err))
    }

    pub fn firmas(&self, id: u32) -> Result<Vec<(String, String)>, String> {
        self.con(id, |d| Ok(d.pdf.signatures().iter().map(|s| (s.reason().unwrap_or_default(), s.signing_date().unwrap_or_default())).collect()))
    }

    /// Los bytes tal como están ahora (para firmar), si no llevan contraseña.
    pub fn bytes_para_firmar(&self, id: u32) -> Result<Vec<u8>, String> {
        self.con(id, |d| {
            if !matches!(d.proteger, Proteger::Nada | Proteger::Quitar) {
                return Err("Quita antes la contraseña para firmar.".into());
            }
            d.bytes_para_guardar()
        })
    }
}

/// OCR de una página: palabras invisibles encima de lo que se ve.
fn ocr_pagina(pdf: &mut PdfDocument<'static>, p: i32) -> Result<(), String> {
    let fuente = pdf.fonts_mut().helvetica();
    let pdf = &*pdf;
    let mut pagina = pdf.pages().get(p).map_err(err)?;
    let m = Marco::de(&pagina);
    let (vw, vh) = (pagina.width().value, pagina.height().value);
    let escala = (300.0 / 72.0f32).min(crate::win::ocr_max() as f32 / vw.max(vh));
    let cfg = PdfRenderConfig::new().set_target_width((vw * escala) as i32).set_reverse_byte_order(false).render_annotations(false);
    let bmp = pagina.render_with_config(&cfg).map_err(err)?;
    let (w, h) = (bmp.width() as u32, bmp.height() as u32);
    let palabras = crate::win::ocr(&bmp.as_raw_bytes(), w, h)?;
    drop(bmp);
    let k = vw / w as f32;
    pagina.set_content_regeneration_strategy(PdfPageContentRegenerationStrategy::Manual);
    for (t, r) in palabras {
        let (x0, y1) = (r[0] * k, r[3] * k);
        let (ancho_v, alto) = ((r[2] - r[0]) * k, ((r[3] - r[1]) * k).max(2.0));
        let Ok(mut obj) = PdfPageTextObject::new(pdf, &t, fuente, PdfPoints::new(alto * 0.9)) else { continue };
        let _ = obj.set_render_mode(PdfPageTextRenderMode::Invisible);
        let ancho = obj.bounds().map(|b| b.width().value).unwrap_or(0.0);
        if ancho > 0.0 {
            let _ = obj.scale(ancho_v / ancho, 1.0);
        }
        // Línea base: un poco por encima del borde de abajo de la palabra.
        let (px, py) = m.a_pdf(x0, y1 - alto * 0.18);
        let _ = obj.translate(PdfPoints::new(px), PdfPoints::new(py));
        let _ = pagina.objects_mut().add_text_object(obj);
    }
    pagina.regenerate_content().map_err(err)
}

impl Motor {
    /// Página lista para la impresora: BGRA (girada si hace falta para que quepa
    /// mejor) y el tamaño que ocupa en la hoja. Devuelve (bytes, w, h, dw, dh).
    pub fn pintar_para_imprimir(&self, id: u32, p: i32, ancho: i32, alto: i32, gris: bool) -> Result<(Vec<u8>, i32, i32, i32, i32), String> {
        self.con(id, |d| {
            let pagina = d.pdf.pages().get(p).map_err(err)?;
            let (vw, vh) = (pagina.width().value, pagina.height().value);
            let girar = (vw > vh) != (ancho > alto);
            let (pw, ph) = if girar { (vh, vw) } else { (vw, vh) };
            let s = (ancho as f32 / pw).min(alto as f32 / ph);
            let (dw, dh) = ((pw * s) as i32, (ph * s) as i32);
            let sr = s.min(300.0 / 72.0);
            let cfg = PdfRenderConfig::new()
                .set_target_width((vw * sr).round().max(1.0) as i32)
                .render_form_data(true)
                .render_annotations(true)
                .use_print_quality(true)
                .set_reverse_byte_order(false);
            let b = pagina.render_with_config(&cfg).map_err(err)?;
            let (w, h) = (b.width() as i32, b.height() as i32);
            let mut px = b.as_raw_bytes();
            px.truncate((w * h * 4) as usize);
            if gris {
                for c in px.chunks_exact_mut(4) {
                    let l = ((c[2] as u32 * 299 + c[1] as u32 * 587 + c[0] as u32 * 114) / 1000) as u8;
                    c[0] = l;
                    c[1] = l;
                    c[2] = l;
                }
            }
            if !girar {
                return Ok((px, w, h, dw, dh));
            }
            // Giro de 90° a la derecha.
            let mut out = vec![0u8; px.len()];
            for y in 0..h {
                for x in 0..w {
                    let (nx, ny) = (h - 1 - y, x);
                    let o = ((ny * h + nx) * 4) as usize;
                    let i = ((y * w + x) * 4) as usize;
                    out[o..o + 4].copy_from_slice(&px[i..i + 4]);
                }
            }
            Ok((out, h, w, dw, dh))
        })
    }
}

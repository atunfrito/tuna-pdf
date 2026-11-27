//! Lo que PDFium no sabe hacer, hecho con lopdf sobre los bytes del documento:
//! metadatos, marcadores, etiquetas de página, capas, contraseñas, comprimir y
//! firma digital (con los certificados de Windows).

use std::collections::BTreeMap;
use std::sync::Arc;

use lopdf::{Dictionary, Document, Object, ObjectId, StringFormat, dictionary};
use serde::{Deserialize, Serialize};

type R<T> = Result<T, String>;

fn err(e: impl ToString) -> String {
    e.to_string()
}

pub fn cargar(bytes: &[u8], clave: Option<&str>) -> R<Document> {
    match clave {
        Some(c) => Document::load_mem_with_options(bytes, lopdf::LoadOptions::with_password(c)),
        None => Document::load_mem(bytes),
    }
    .map_err(err)
}

pub fn a_bytes(doc: &mut Document) -> R<Vec<u8>> {
    let mut out = Vec::new();
    doc.save_to(&mut out).map_err(err)?;
    Ok(out)
}

fn texto(s: &str) -> Object {
    // Texto PDF: PDFDocEncoding si es ASCII; si no, UTF-16BE con BOM.
    if s.is_ascii() {
        Object::String(s.as_bytes().to_vec(), StringFormat::Literal)
    } else {
        let mut v = vec![0xfe, 0xff];
        for u in s.encode_utf16() {
            v.extend_from_slice(&u.to_be_bytes());
        }
        Object::String(v, StringFormat::Hexadecimal)
    }
}

fn leer_texto(o: &Object) -> Option<String> {
    let Object::String(b, _) = o else { return None };
    if b.starts_with(&[0xfe, 0xff]) {
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        Some(String::from_utf16_lossy(&u))
    } else {
        Some(b.iter().map(|&c| c as char).collect())
    }
}

fn info_mut(doc: &mut Document) -> R<&mut Dictionary> {
    let id = match doc.trailer.get(b"Info") {
        Ok(Object::Reference(id)) => *id,
        _ => {
            let id = doc.add_object(Dictionary::new());
            doc.trailer.set("Info", Object::Reference(id));
            id
        }
    };
    doc.get_dictionary_mut(id).map_err(err)
}

/// Título, autor, asunto y palabras clave. Vacío = se quita.
pub fn metadatos(doc: &mut Document, campos: &BTreeMap<String, String>) -> R<()> {
    let info = info_mut(doc)?;
    for (k, v) in campos {
        let clave = match k.as_str() {
            "titulo" => "Title",
            "autor" => "Author",
            "asunto" => "Subject",
            "claves" => "Keywords",
            _ => continue,
        };
        if v.trim().is_empty() {
            info.remove(clave.as_bytes());
        } else {
            info.set(clave, texto(v.trim()));
        }
    }
    // Si hay metadatos XMP, mandarían sobre /Info en otros lectores: se quitan.
    if let Ok(cat) = doc.catalog_mut() {
        cat.remove(b"Metadata");
    }
    Ok(())
}

// ---- Marcadores --------------------------------------------------------------

#[derive(Deserialize, Serialize, Clone)]
pub struct Marcador {
    pub t: String,
    pub p: Option<i32>,
    #[serde(default)]
    pub h: Vec<Marcador>,
}

/// Cambia todos los marcadores por estos.
pub fn marcadores(doc: &mut Document, lista: &[Marcador]) -> R<()> {
    let paginas: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    let raiz = doc.new_object_id();
    fn crear(doc: &mut Document, paginas: &[ObjectId], lista: &[Marcador], padre: ObjectId) -> (Option<ObjectId>, Option<ObjectId>, i64) {
        let ids: Vec<ObjectId> = lista.iter().map(|_| doc.new_object_id()).collect();
        let mut total = 0;
        for (k, m) in lista.iter().enumerate() {
            let mut d = dictionary! { "Title" => texto(&m.t), "Parent" => padre };
            if let Some(pg) = m.p.and_then(|p| paginas.get(p as usize)) {
                d.set("Dest", vec![Object::Reference(*pg), "XYZ".into(), Object::Null, Object::Null, Object::Null]);
            }
            if k > 0 {
                d.set("Prev", ids[k - 1]);
            }
            if k + 1 < ids.len() {
                d.set("Next", ids[k + 1]);
            }
            let (primero, ultimo, n) = crear(doc, paginas, &m.h, ids[k]);
            if let (Some(a), Some(b)) = (primero, ultimo) {
                d.set("First", a);
                d.set("Last", b);
                d.set("Count", -n);
            }
            doc.objects.insert(ids[k], Object::Dictionary(d));
            total += 1 + n;
        }
        (ids.first().copied(), ids.last().copied(), total)
    }
    let (primero, ultimo, n) = crear(doc, &paginas, lista, raiz);
    let mut d = dictionary! { "Type" => "Outlines", "Count" => n };
    if let (Some(a), Some(b)) = (primero, ultimo) {
        d.set("First", a);
        d.set("Last", b);
    }
    doc.objects.insert(raiz, Object::Dictionary(d));
    let cat = doc.catalog_mut().map_err(err)?;
    if lista.is_empty() {
        cat.remove(b"Outlines");
    } else {
        cat.set("Outlines", raiz);
    }
    Ok(())
}

// ---- Etiquetas de página ------------------------------------------------------

/// Desde la página `desde` (0…): estilo D (1, 2…), r (i, ii…), R, a, A o "" (solo
/// prefijo); `inicio` es el primer número. Se mezcla con lo que ya hubiera.
pub fn etiquetas(doc: &mut Document, desde: i64, estilo: &str, prefijo: &str, inicio: i64) -> R<()> {
    let mut rangos: BTreeMap<i64, Dictionary> = BTreeMap::new();
    if let Ok(Object::Dictionary(pl)) = doc.catalog().and_then(|c| c.get(b"PageLabels")).and_then(|o| resolver(doc, o)) {
        if let Ok(Object::Array(nums)) = pl.get(b"Nums") {
            for par in nums.chunks(2) {
                if let [Object::Integer(i), d] = par {
                    if let Ok(Object::Dictionary(d)) = resolver(doc, d) {
                        rangos.insert(*i, d.clone());
                    }
                }
            }
        }
    }
    if rangos.is_empty() && desde > 0 {
        rangos.insert(0, dictionary! { "S" => "D" });
    }
    let mut d = Dictionary::new();
    if !estilo.is_empty() {
        d.set("S", Object::Name(estilo.as_bytes().to_vec()));
    }
    if !prefijo.is_empty() {
        d.set("P", texto(prefijo));
    }
    if inicio > 1 {
        d.set("St", inicio);
    }
    rangos.insert(desde, d);
    let nums: Vec<Object> = rangos.into_iter().flat_map(|(i, d)| [Object::Integer(i), Object::Dictionary(d)]).collect();
    doc.catalog_mut().map_err(err)?.set("PageLabels", dictionary! { "Nums" => nums });
    Ok(())
}

fn resolver<'a>(doc: &'a Document, o: &'a Object) -> lopdf::Result<&'a Object> {
    match o {
        Object::Reference(id) => doc.get_object(*id),
        o => Ok(o),
    }
}

// ---- Capas (contenido opcional) -------------------------------------------------

#[derive(Serialize)]
pub struct Capa {
    id: (u32, u16),
    nombre: String,
    visible: bool,
}

pub fn capas(doc: &Document) -> Vec<Capa> {
    let Ok(Object::Dictionary(oc)) = doc.catalog().and_then(|c| c.get(b"OCProperties")).and_then(|o| resolver(doc, o)) else { return vec![] };
    let apagadas: Vec<ObjectId> = oc
        .get(b"D")
        .and_then(|d| resolver(doc, d))
        .and_then(|d| d.as_dict())
        .and_then(|d| d.get(b"OFF"))
        .and_then(|a| a.as_array())
        .map(|a| a.iter().filter_map(|o| o.as_reference().ok()).collect())
        .unwrap_or_default();
    let Ok(Object::Array(ocgs)) = oc.get(b"OCGs") else { return vec![] };
    ocgs.iter()
        .filter_map(|o| o.as_reference().ok())
        .map(|id| Capa {
            id: (id.0, id.1),
            nombre: doc.get_dictionary(id).ok().and_then(|d| d.get(b"Name").ok()).and_then(leer_texto).unwrap_or_default(),
            visible: !apagadas.contains(&id),
        })
        .collect()
}

/// Cambia qué capas se ven al abrir el documento (la configuración /D).
pub fn poner_capas(doc: &mut Document, ocultas: &[(u32, u16)]) -> R<()> {
    let oc_id = match doc.catalog().map_err(err)?.get(b"OCProperties") {
        Ok(Object::Reference(id)) => Some(*id),
        _ => None,
    };
    let off: Vec<Object> = ocultas.iter().map(|&(a, b)| Object::Reference((a, b))).collect();
    let oc = match oc_id {
        Some(id) => doc.get_dictionary_mut(id).map_err(err)?,
        None => doc.catalog_mut().map_err(err)?.get_mut(b"OCProperties").and_then(|o| o.as_dict_mut()).map_err(err)?,
    };
    let d_id = match oc.get(b"D") {
        Ok(Object::Reference(id)) => Some(*id),
        _ => None,
    };
    match d_id {
        Some(id) => {
            let d = doc.get_dictionary_mut(id).map_err(err)?;
            d.set("OFF", off);
            d.remove(b"ON");
        }
        None => {
            let d = oc.get_mut(b"D").and_then(|o| o.as_dict_mut()).map_err(err)?;
            d.set("OFF", off);
            d.remove(b"ON");
        }
    }
    Ok(())
}

// ---- Contraseñas -----------------------------------------------------------------

#[derive(Deserialize, Clone, Default)]
pub struct Proteccion {
    pub abrir: String,
    pub permisos: String,
    pub imprimir: bool,
    pub copiar: bool,
    pub editar: bool,
}

/// Cifra con AES-256. `p.permisos` vacía = la misma que la de abrir.
pub fn cifrar(doc: &mut Document, p: &Proteccion) -> R<()> {
    use lopdf::encryption::{EncryptionState, EncryptionVersion, Permissions, crypt_filters::Aes256CryptFilter};
    let mut permisos = Permissions::ANNOTABLE | Permissions::FILLABLE | Permissions::COPYABLE_FOR_ACCESSIBILITY;
    if p.imprimir {
        permisos |= Permissions::PRINTABLE | Permissions::PRINTABLE_IN_HIGH_QUALITY;
    }
    if p.copiar {
        permisos |= Permissions::COPYABLE;
    }
    if p.editar {
        permisos |= Permissions::MODIFIABLE | Permissions::ASSEMBLABLE;
    }
    let mut clave = [0u8; 32];
    getrandom::fill(&mut clave).map_err(err)?;
    let filtros = BTreeMap::from([(b"StdCF".to_vec(), Arc::new(Aes256CryptFilter) as Arc<dyn lopdf::encryption::crypt_filters::CryptFilter>)]);
    let duena = if p.permisos.is_empty() { &p.abrir } else { &p.permisos };
    let estado = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: filtros,
        file_encryption_key: &clave,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: duena,
        user_password: &p.abrir,
        permissions: permisos,
    })
    .map_err(err)?;
    if doc.trailer.get(b"ID").is_err() {
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).map_err(err)?;
        let s = Object::String(id.to_vec(), StringFormat::Hexadecimal);
        doc.trailer.set("ID", vec![s.clone(), s]);
    }
    doc.encrypt(&estado).map_err(err)
}

// ---- Comprimir -------------------------------------------------------------------

/// Vuelve a guardar las fotos grandes como JPEG más ligero, comprime el resto de
/// flujos y quita lo que no se usa. `calidad` 30–95; `lado` = lado máximo en px.
pub fn comprimir(bytes: &[u8], calidad: u8, lado: u32) -> R<Vec<u8>> {
    let mut doc = Document::load_mem(bytes).map_err(err)?;
    if doc.is_encrypted() {
        return Err("Quita antes la contraseña para comprimir.".into());
    }
    let ids: Vec<ObjectId> = doc.objects.keys().copied().collect();
    for id in ids {
        let Ok(Object::Stream(s)) = doc.get_object(id) else { continue };
        let d = &s.dict;
        let es_imagen = d.get(b"Subtype").and_then(|o| o.as_name()).is_ok_and(|n| n == b"Image");
        if !es_imagen || d.get(b"SMask").is_ok() || d.get(b"Mask").is_ok() || d.get(b"ImageMask").and_then(|o| o.as_bool()).unwrap_or(false) {
            continue;
        }
        if d.get(b"BitsPerComponent").and_then(|o| o.as_i64()).unwrap_or(8) != 8 {
            continue;
        }
        let espacio = d.get(b"ColorSpace").and_then(|o| o.as_name()).map(|n| n.to_vec()).unwrap_or_default();
        let canales = match espacio.as_slice() {
            b"DeviceRGB" => 3,
            b"DeviceGray" => 1,
            _ => continue,
        };
        let filtro = d.get(b"Filter").ok().and_then(|f| f.as_name().ok().map(|n| n.to_vec()).or_else(|| f.as_array().ok().and_then(|a| (a.len() == 1).then(|| a[0].as_name().ok().map(|n| n.to_vec())).flatten())));
        let w = d.get(b"Width").and_then(|o| o.as_i64()).unwrap_or(0) as u32;
        let h = d.get(b"Height").and_then(|o| o.as_i64()).unwrap_or(0) as u32;
        if w < 64 || h < 64 {
            continue;
        }
        let img = match filtro.as_deref() {
            Some(b"DCTDecode") => match image::load_from_memory_with_format(&s.content, image::ImageFormat::Jpeg) {
                Ok(i) => i,
                Err(_) => continue,
            },
            Some(b"FlateDecode") | None => {
                let Ok(raw) = s.decompressed_content() else { continue };
                if d.get(b"DecodeParms").is_ok() && filtro.is_some() {
                    continue; // con predictores: mejor no tocarlo
                }
                if raw.len() != (w * h * canales) as usize {
                    continue;
                }
                if canales == 3 {
                    match image::RgbImage::from_raw(w, h, raw) {
                        Some(i) => image::DynamicImage::ImageRgb8(i),
                        None => continue,
                    }
                } else {
                    match image::GrayImage::from_raw(w, h, raw) {
                        Some(i) => image::DynamicImage::ImageLuma8(i),
                        None => continue,
                    }
                }
            }
            _ => continue,
        };
        let img = if w.max(h) > lado { img.resize(lado, lado, image::imageops::FilterType::Lanczos3) } else { img };
        let img = if canales == 3 { image::DynamicImage::ImageRgb8(img.to_rgb8()) } else { image::DynamicImage::ImageLuma8(img.to_luma8()) };
        let mut jpg = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, calidad);
        if enc.encode_image(&img).is_err() {
            continue;
        }
        let original = s.content.len();
        if jpg.len() >= original {
            continue;
        }
        if let Ok(Object::Stream(s)) = doc.get_object_mut(id) {
            s.dict.set("Filter", "DCTDecode");
            s.dict.remove(b"DecodeParms");
            s.dict.set("Width", img.width() as i64);
            s.dict.set("Height", img.height() as i64);
            s.dict.set("Length", jpg.len() as i64);
            s.set_content(jpg);
            s.allows_compression = false;
        }
    }
    doc.compress();
    doc.delete_zero_length_streams();
    doc.prune_objects();
    let mut out = Vec::new();
    doc.save_with_options(&mut out, lopdf::SaveOptions::builder().use_object_streams(true).use_xref_streams(true).build()).map_err(err)?;
    Ok(out)
}

// ---- Firma digital ------------------------------------------------------------------

const HUECO_FIRMA: usize = 16384; // bytes reservados para la firma PKCS#7

/// Añade una firma digital (PKCS#7 separada, SHA-256) como actualización
/// incremental. `firmar` recibe los trozos firmados y devuelve la firma DER.
pub fn firmar(bytes: Vec<u8>, nombre: &str, motivo: &str, firmar: impl FnOnce(&[&[u8]]) -> R<Vec<u8>>) -> R<Vec<u8>> {
    let doc = Document::load_mem(&bytes).map_err(err)?;
    if doc.is_encrypted() {
        return Err("Quita antes la contraseña para firmar.".into());
    }
    let raiz = doc.trailer.get(b"Root").and_then(|o| o.as_reference()).map_err(err)?;
    let pagina = *doc.get_pages().values().next().ok_or("sin páginas")?;
    let prev = buscar_startxref(&bytes).ok_or("No se encuentra la tabla de referencias.")?;
    let n = doc.max_id + 1;
    let (campo, firma, formulario) = ((n, 0), (n + 1, 0), (n + 2, 0));

    let mut catalogo = doc.get_dictionary(raiz).map_err(err)?.clone();
    let mut form = match catalogo.get(b"AcroForm") {
        Ok(o) => resolver(&doc, o).ok().and_then(|o| o.as_dict().ok()).cloned().unwrap_or_default(),
        Err(_) => Dictionary::new(),
    };
    let mut campos = form.get(b"Fields").and_then(|o| resolver(&doc, o)).and_then(|o| o.as_array()).cloned().unwrap_or_default();
    campos.push(Object::Reference(campo));
    form.set("Fields", campos);
    form.set("SigFlags", 3);
    catalogo.set("AcroForm", Object::Reference(formulario));

    let mut pag = doc.get_dictionary(pagina).map_err(err)?.clone();
    let mut anots = pag.get(b"Annots").and_then(|o| resolver(&doc, o)).and_then(|o| o.as_array()).cloned().unwrap_or_default();
    anots.push(Object::Reference(campo));
    pag.set("Annots", anots);

    let ahora = fecha_pdf();
    let campo_d = dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Sig", "Rect" => vec![0.into(), 0.into(), 0.into(), 0.into()],
        "F" => 132, "T" => texto(&format!("Firma {}", ahora.get(2..16).unwrap_or(""))), "V" => Object::Reference(firma), "P" => Object::Reference(pagina),
    };
    let mut out = bytes;
    if !out.ends_with(b"\n") {
        out.push(b'\n');
    }
    let mut desplaz: Vec<(u32, usize)> = Vec::new();
    fn escribir(out: &mut Vec<u8>, desplaz: &mut Vec<(u32, usize)>, id: ObjectId, o: &Object) -> R<()> {
        desplaz.push((id.0, out.len()));
        out.extend_from_slice(format!("{} {} obj\n", id.0, id.1).as_bytes());
        lopdf::Writer::write_object(out, o).map_err(err)?;
        out.extend_from_slice(b"\nendobj\n");
        Ok(())
    }
    escribir(&mut out, &mut desplaz, campo, &Object::Dictionary(campo_d))?;
    // El diccionario de la firma se escribe a mano para conocer los huecos exactos.
    desplaz.push((firma.0, out.len()));
    out.extend_from_slice(format!("{} 0 obj\n<</Type/Sig/Filter/Adobe.PPKLite/SubFilter/adbe.pkcs7.detached", firma.0).as_bytes());
    let pos_rango = out.len() + "/ByteRange".len();
    out.extend_from_slice(b"/ByteRange[0 0000000000 0000000000 0000000000]");
    out.extend_from_slice(b"/Contents");
    let ini_contenido = out.len();
    out.push(b'<');
    out.extend(std::iter::repeat_n(b'0', HUECO_FIRMA * 2));
    out.push(b'>');
    let fin_contenido = out.len();
    let mut resto = Vec::new();
    lopdf::Writer::write_object(&mut resto, &texto(nombre)).map_err(err)?;
    out.extend_from_slice(b"/Name");
    out.extend_from_slice(&resto);
    if !motivo.is_empty() {
        let mut m = Vec::new();
        lopdf::Writer::write_object(&mut m, &texto(motivo)).map_err(err)?;
        out.extend_from_slice(b"/Reason");
        out.extend_from_slice(&m);
    }
    out.extend_from_slice(format!("/M({ahora})>>\nendobj\n").as_bytes());
    escribir(&mut out, &mut desplaz, formulario, &Object::Dictionary(form))?;
    escribir(&mut out, &mut desplaz, raiz, &Object::Dictionary(catalogo))?;
    escribir(&mut out, &mut desplaz, pagina, &Object::Dictionary(pag))?;

    let xref = out.len();
    desplaz.sort();
    let mut x = String::from("xref\n0 1\n0000000000 65535 f \n");
    for (id, off) in &desplaz {
        x.push_str(&format!("{id} 1\n{off:010} 00000 n \n"));
    }
    let mut tr = dictionary! { "Size" => (n + 3) as i64, "Root" => Object::Reference(raiz), "Prev" => prev as i64 };
    for k in [&b"Info"[..], b"ID"] {
        if let Ok(v) = doc.trailer.get(k) {
            tr.set(k.to_vec(), v.clone());
        }
    }
    out.extend_from_slice(x.as_bytes());
    out.extend_from_slice(b"trailer\n");
    lopdf::Writer::write_object(&mut out, &Object::Dictionary(tr)).map_err(err)?;
    out.extend_from_slice(format!("\nstartxref\n{xref}\n%%EOF\n").as_bytes());

    // ByteRange: todo menos el hueco de /Contents (incluidos sus < >).
    let rango = format!("[0 {:010} {:010} {:010}]", ini_contenido, fin_contenido, out.len() - fin_contenido);
    out[pos_rango..pos_rango + rango.len()].copy_from_slice(rango.as_bytes());
    let der = firmar(&[&out[..ini_contenido], &out[fin_contenido..]])?;
    if der.len() > HUECO_FIRMA {
        return Err("La firma no cabe en el hueco reservado.".into());
    }
    let hex: String = der.iter().map(|b| format!("{b:02X}")).collect();
    out[ini_contenido + 1..ini_contenido + 1 + hex.len()].copy_from_slice(hex.as_bytes());
    Ok(out)
}

fn buscar_startxref(b: &[u8]) -> Option<usize> {
    let cola = &b[b.len().saturating_sub(2048)..];
    let i = cola.windows(9).rposition(|w| w == b"startxref")?;
    std::str::from_utf8(&cola[i + 9..]).ok()?.split_whitespace().next()?.parse().ok()
}

fn fecha_pdf() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (d, r) = (s.div_euclid(86400), s.rem_euclid(86400));
    // Días → fecha civil (algoritmo de Howard Hinnant).
    let z = d + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let anio = yoe + era * 400 + i64::from(mes <= 2);
    format!("D:{anio:04}{mes:02}{dia:02}{:02}{:02}{:02}Z", r / 3600, r % 3600 / 60, r % 60)
}

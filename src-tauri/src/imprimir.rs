//! Imprimir sin el diálogo de Windows: la lista de impresoras y el trabajo de
//! impresión van por GDI. Cada página la pinta PDFium a la resolución de la
//! impresora (como mucho 300 ppp), girada si no cabe de pie, y centrada.

use windows::{
    Win32::{
        Graphics::{
            Gdi::{
                BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CreateDCW, DIB_RGB_COLORS, DeleteDC, GetDeviceCaps, HALFTONE, HORZRES, LOGPIXELSX, SRCCOPY,
                SetStretchBltMode, StretchDIBits, VERTRES,
            },
            Printing::{EnumPrintersW, GetDefaultPrinterW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_INFO_4W},
        },
        Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage},
    },
    core::{HSTRING, PCWSTR, PWSTR, w},
};

type R<T> = Result<T, String>;

/// Impresoras instaladas y cuál es la predeterminada.
pub fn impresoras() -> (Vec<String>, Option<String>) {
    let mut lista = Vec::new();
    unsafe {
        let (mut necesario, mut cuantas) = (0u32, 0u32);
        let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
        let _ = EnumPrintersW(flags, PCWSTR::null(), 4, None, &mut necesario, &mut cuantas);
        if necesario > 0 {
            let mut buf = vec![0u8; necesario as usize];
            if EnumPrintersW(flags, PCWSTR::null(), 4, Some(&mut buf), &mut necesario, &mut cuantas).is_ok() {
                let info = std::slice::from_raw_parts(buf.as_ptr() as *const PRINTER_INFO_4W, cuantas as usize);
                for i in info {
                    if let Ok(n) = i.pPrinterName.to_string() {
                        lista.push(n);
                    }
                }
            }
        }
        let mut n = 0u32;
        let _ = GetDefaultPrinterW(None, &mut n);
        let defecto = (n > 0)
            .then(|| {
                let mut b = vec![0u16; n as usize];
                GetDefaultPrinterW(Some(PWSTR(b.as_mut_ptr())), &mut n).as_bool().then(|| String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]))
            })
            .flatten();
        (lista, defecto)
    }
}

/// Lo que la impresora puede pintar: (ancho px, alto px, ppp).
pub struct Hoja {
    pub ancho: i32,
    pub alto: i32,
    pub ppp: i32,
}

/// Un trabajo de impresión abierto.
pub struct Trabajo {
    dc: windows::Win32::Graphics::Gdi::HDC,
    pub hoja: Hoja,
    abierto: bool,
}

impl Trabajo {
    pub fn empezar(impresora: &str, documento: &str) -> R<Self> {
        unsafe {
            let dc = CreateDCW(w!("WINSPOOL"), &HSTRING::from(impresora), PCWSTR::null(), None);
            if dc.is_invalid() {
                return Err(format!("No se puede usar la impresora «{impresora}»."));
            }
            let hoja = Hoja { ancho: GetDeviceCaps(Some(dc), HORZRES), alto: GetDeviceCaps(Some(dc), VERTRES), ppp: GetDeviceCaps(Some(dc), LOGPIXELSX).max(72) };
            let nombre = HSTRING::from(documento);
            let info = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(nombre.as_ptr()), ..Default::default() };
            if StartDocW(dc, &info) <= 0 {
                let _ = DeleteDC(dc);
                return Err("La impresora no ha aceptado el trabajo.".into());
            }
            SetStretchBltMode(dc, HALFTONE);
            Ok(Self { dc, hoja, abierto: true })
        }
    }

    /// Una página: imagen BGRA de `w`×`h` que ocupa `dw`×`dh` píxeles de la impresora, centrada.
    pub fn pagina(&self, bgra: &[u8], w: i32, h: i32, dw: i32, dh: i32) -> R<()> {
        unsafe {
            if StartPage(self.dc) <= 0 {
                return Err("No se ha podido empezar la página.".into());
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let (x, y) = ((self.hoja.ancho - dw) / 2, (self.hoja.alto - dh) / 2);
            StretchDIBits(self.dc, x, y, dw, dh, 0, 0, w, h, Some(bgra.as_ptr() as *const _), &bmi, DIB_RGB_COLORS, SRCCOPY);
            if EndPage(self.dc) <= 0 {
                return Err("La impresora ha fallado en una página.".into());
            }
            Ok(())
        }
    }

    pub fn terminar(mut self) -> R<()> {
        self.abierto = false;
        unsafe {
            let ok = EndDoc(self.dc) > 0;
            let _ = DeleteDC(self.dc);
            if ok { Ok(()) } else { Err("La impresora no ha terminado el trabajo.".into()) }
        }
    }
}

impl Drop for Trabajo {
    fn drop(&mut self) {
        if self.abierto {
            unsafe {
                let _ = AbortDoc(self.dc);
                let _ = DeleteDC(self.dc);
            }
        }
    }
}

//! Lo que se le pide a Windows: el OCR (Windows.Media.Ocr, que ya viene con el
//! sistema y usa los idiomas del usuario) y firmar con un certificado del
//! almacén personal (el de la FNMT, el DNIe…).

use windows::{
    Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Security::Cryptography::CryptographicBuffer,
    Win32::{
        Foundation::HWND,
        Security::Cryptography::{
            CERT_CONTEXT, CERT_NAME_SIMPLE_DISPLAY_TYPE, CRYPT_ALGORITHM_IDENTIFIER, CRYPT_SIGN_MESSAGE_PARA, CertCloseStore, CertFreeCertificateContext,
            CertGetNameStringW, CertOpenSystemStoreW, CryptSignMessage, PKCS_7_ASN_ENCODING, UI::CryptUIDlgSelectCertificateFromStore, X509_ASN_ENCODING,
        },
        System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize},
    },
    core::{PSTR, w},
};

type R<T> = Result<T, String>;

/// Palabras reconocidas en una imagen BGRA, con su caja en píxeles.
pub fn ocr(bgra: &[u8], ancho: u32, alto: u32) -> R<Vec<(String, [f32; 4])>> {
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let motor = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Windows no tiene el reconocimiento de texto (OCR) de tu idioma. Añádelo en Configuración › Hora e idioma › Idioma.".to_string())?;
    let buf = CryptographicBuffer::CreateFromByteArray(bgra).map_err(|e| e.to_string())?;
    let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&buf, BitmapPixelFormat::Bgra8, ancho as i32, alto as i32, BitmapAlphaMode::Premultiplied)
        .map_err(|e| e.to_string())?;
    let res = motor.RecognizeAsync(&bmp).and_then(|op| op.join()).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for linea in res.Lines().map_err(|e| e.to_string())? {
        for p in linea.Words().map_err(|e| e.to_string())? {
            let r = p.BoundingRect().map_err(|e| e.to_string())?;
            out.push((p.Text().map_err(|e| e.to_string())?.to_string(), [r.X, r.Y, r.X + r.Width, r.Y + r.Height]));
        }
    }
    Ok(out)
}

/// Lado máximo que acepta el OCR de Windows.
pub fn ocr_max() -> u32 {
    OcrEngine::MaxImageDimension().unwrap_or(10000)
}

/// Pide un certificado (el diálogo de Windows) y devuelve una función que firma
/// trozos de bytes (PKCS#7 separado, SHA-256) y el nombre del titular.
pub struct Certificado {
    almacen: windows::Win32::Security::Cryptography::HCERTSTORE,
    cert: *mut CERT_CONTEXT,
    pub nombre: String,
}

unsafe impl Send for Certificado {}

impl Certificado {
    pub fn elegir(ventana: isize) -> R<Option<Self>> {
        unsafe {
            let almacen = CertOpenSystemStoreW(None, w!("MY")).map_err(|e| e.to_string())?;
            let cert = CryptUIDlgSelectCertificateFromStore(
                almacen,
                Some(HWND(ventana as _)),
                w!("tuna-read"),
                w!("Elige el certificado con el que firmar"),
                0,
                0,
                std::ptr::null(),
            );
            if cert.is_null() {
                let _ = CertCloseStore(Some(almacen), 0);
                return Ok(None);
            }
            let mut nombre = vec![0u16; 256];
            let n = CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut nombre));
            let nombre = String::from_utf16_lossy(&nombre[..(n as usize).saturating_sub(1)]);
            Ok(Some(Self { almacen, cert, nombre }))
        }
    }

    pub fn firmar(&self, trozos: &[&[u8]]) -> R<Vec<u8>> {
        unsafe {
            let mut cert = self.cert;
            let para = CRYPT_SIGN_MESSAGE_PARA {
                cbSize: size_of::<CRYPT_SIGN_MESSAGE_PARA>() as u32,
                dwMsgEncodingType: (X509_ASN_ENCODING | PKCS_7_ASN_ENCODING).0,
                pSigningCert: self.cert,
                HashAlgorithm: CRYPT_ALGORITHM_IDENTIFIER { pszObjId: PSTR(c"2.16.840.1.101.3.4.2.1".as_ptr() as *mut u8), ..Default::default() },
                cMsgCert: 1,
                rgpMsgCert: &mut cert,
                ..Default::default()
            };
            let ptrs: Vec<*const u8> = trozos.iter().map(|t| t.as_ptr()).collect();
            let lens: Vec<u32> = trozos.iter().map(|t| t.len() as u32).collect();
            let mut n = 0u32;
            CryptSignMessage(&para, true, trozos.len() as u32, Some(ptrs.as_ptr()), lens.as_ptr(), None, &mut n).map_err(|e| e.to_string())?;
            let mut out = vec![0u8; n as usize];
            CryptSignMessage(&para, true, trozos.len() as u32, Some(ptrs.as_ptr()), lens.as_ptr(), Some(out.as_mut_ptr()), &mut n).map_err(|e| e.to_string())?;
            out.truncate(n as usize);
            Ok(out)
        }
    }
}

impl Drop for Certificado {
    fn drop(&mut self) {
        unsafe {
            let _ = CertFreeCertificateContext(Some(self.cert));
            let _ = CertCloseStore(Some(self.almacen), 0);
        }
    }
}

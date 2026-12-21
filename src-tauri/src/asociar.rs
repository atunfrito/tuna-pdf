//! tuna-pdf como app para abrir PDF.
//!
//! Windows no deja que una app se ponga sola como predeterminada (lo protege con
//! un hash en UserChoice): lo que sí se puede es registrarse bien para que salga
//! con su nombre e icono en «Abrir con» y en Configuración › Aplicaciones
//! predeterminadas, y llevar al usuario a esa página. Todo en HKCU, sin admin.

use winreg::{RegKey, enums::HKEY_CURRENT_USER};

pub const PROGID: &str = "tuna-pdf.Documento";
const APP: &str = "tuna-pdf";
const CAPACIDADES: &str = r"Software\tuna-pdf\Capabilities";

fn exe() -> Option<String> {
    std::env::current_exe().ok().map(|p| p.to_string_lossy().into_owned())
}

/// Se llama al arrancar: deja el registro como debe estar (por si se movió el .exe).
pub fn registrar() {
    let Some(exe) = exe() else { return };
    // Los .pdf llevan su propio icono (hoja con «PDF»), no el de la app; si falta, el del .exe.
    let ico = std::path::Path::new(&exe).with_file_name("documento.ico");
    let icono = if ico.is_file() { format!("\"{}\"", ico.display()) } else { format!("\"{exe}\",0") };
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let r = || -> std::io::Result<()> {
        // El tipo de archivo propio.
        let (clase, _) = hkcu.create_subkey(format!(r"Software\Classes\{PROGID}"))?;
        clase.set_value("", &"Documento PDF")?;
        clase.create_subkey("DefaultIcon")?.0.set_value("", &icono)?;
        clase.create_subkey(r"shell\open\command")?.0.set_value("", &format!("\"{exe}\" \"%1\""))?;
        let (app, _) = clase.create_subkey("Application")?;
        app.set_value("ApplicationName", &APP)?;
        app.set_value("ApplicationIcon", &format!("\"{exe}\",0"))?;
        // El registro clásico de «Abrir con»: la app por su .exe, con nombre y tipos que abre.
        let (apl, _) = hkcu.create_subkey(r"Software\Classes\Applications\tuna-pdf.exe")?;
        apl.set_value("FriendlyAppName", &APP)?;
        apl.create_subkey("SupportedTypes")?.0.set_value(".pdf", &"")?;
        apl.create_subkey("DefaultIcon")?.0.set_value("", &icono)?;
        apl.create_subkey(r"shell\open\command")?.0.set_value("", &format!("\"{exe}\" \"%1\""))?;
        hkcu.create_subkey(r"Software\Classes\.pdf\OpenWithList\tuna-pdf.exe")?;
        // Que salga en «Abrir con» de los .pdf.
        hkcu.create_subkey(r"Software\Classes\.pdf\OpenWithProgids")?.0.set_value(PROGID, &"")?;
        // Capacidades: así sale en Configuración › Aplicaciones predeterminadas.
        let (cap, _) = hkcu.create_subkey(CAPACIDADES)?;
        cap.set_value("ApplicationName", &APP)?;
        cap.set_value("ApplicationDescription", &"Lector y editor de PDF")?;
        cap.set_value("ApplicationIcon", &format!("\"{exe}\",0"))?;
        cap.create_subkey("FileAssociations")?.0.set_value(".pdf", &PROGID)?;
        hkcu.create_subkey(r"Software\RegisteredApplications")?.0.set_value(APP, &CAPACIDADES)?;
        // El instalador de versiones anteriores registró un tipo con el nombre
        // genérico «PDF»: se quita solo si es nuestro.
        if let Ok(vieja) = hkcu.open_subkey(r"Software\Classes\PDF\shell\open\command") {
            let cmd: String = vieja.get_value("").unwrap_or_default();
            if cmd.to_lowercase().contains("tuna-pdf.exe") || cmd.to_lowercase().contains("tuna-read.exe") {
                let _ = hkcu.delete_subkey_all(r"Software\Classes\PDF");
                if let Ok(k) = hkcu.open_subkey_with_flags(r"Software\Classes\.pdf\OpenWithProgids", winreg::enums::KEY_SET_VALUE) {
                    let _ = k.delete_value("PDF");
                }
            }
        }
        Ok(())
    };
    if r().is_ok() {
        use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    }
}

/// ¿Quién abre ahora los PDF? (si es tuna-pdf, y el nombre de la app que sea).
pub fn quien_abre() -> (bool, String) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let progid: String = hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.pdf\UserChoice")
        .and_then(|k| k.get_value("ProgId"))
        .unwrap_or_default();
    if progid.is_empty() {
        return (false, String::new());
    }
    if progid == PROGID {
        return (true, APP.into());
    }
    if progid.starts_with("AppX") || progid.to_lowercase().contains("msedge") {
        return (false, if progid.to_lowercase().contains("msedge") { "Microsoft Edge".into() } else { progid });
    }
    // El nombre de la app: el ApplicationName del tipo o, si no, el .exe de su orden.
    let hkcr = RegKey::predef(winreg::enums::HKEY_CLASSES_ROOT);
    let nombre = hkcr
        .open_subkey(format!(r"{progid}\Application"))
        .and_then(|k| k.get_value::<String, _>("ApplicationName"))
        .ok()
        .filter(|n| !n.starts_with('@'))
        .or_else(|| {
            let cmd: String = hkcr.open_subkey(format!(r"{progid}\shell\open\command")).and_then(|k| k.get_value("")).ok()?;
            let exe = cmd.trim().trim_start_matches('"').split('"').next()?.to_string();
            std::path::Path::new(&exe).file_stem().map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or(progid);
    (false, nombre)
}

/// Abre Configuración en la página de tuna-pdf (Aplicaciones predeterminadas).
pub fn abrir_configuracion() {
    let _ = std::process::Command::new("explorer").arg(format!("ms-settings:defaultapps?registeredAppUser={APP}")).spawn();
}

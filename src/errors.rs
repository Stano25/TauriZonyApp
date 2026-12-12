//! Slovenské hlásenia pre chyby systému a knižníc. Číselné kódy a polohy zostávajú zachované.

use std::io::{Error, ErrorKind};

pub fn io(error: Error) -> String {
    io_message(&error)
}

fn io_message(error: &Error) -> String {
    let message = match error.kind() {
        #[cfg(windows)]
        _ if matches!(error.raw_os_error(), Some(32 | 33)) => "Súbor používa iný program",
        ErrorKind::NotFound => "Súbor alebo priečinok sa nenašiel",
        ErrorKind::PermissionDenied => "Prístup bol zamietnutý",
        ErrorKind::AlreadyExists => "Súbor alebo priečinok už existuje",
        ErrorKind::IsADirectory => "Zadaná cesta vedie k priečinku namiesto súboru",
        ErrorKind::NotADirectory => "Zadaná cesta nevedie k priečinku",
        ErrorKind::InvalidInput => "Neplatná cesta alebo parameter",
        ErrorKind::InvalidData => "Neplatné údaje alebo kódovanie súboru",
        ErrorKind::StorageFull => "Na disku nie je dostatok miesta",
        ErrorKind::ReadOnlyFilesystem => "Disk je iba na čítanie",
        ErrorKind::UnexpectedEof => "Neočakávaný koniec súboru",
        ErrorKind::WriteZero => "Nepodarilo sa zapísať všetky údaje",
        ErrorKind::FileTooLarge => "Súbor je príliš veľký",
        _ => "Operácia so súborom alebo priečinkom zlyhala",
    };
    match error.raw_os_error() {
        Some(code) => format!("{message} (kód {code})."),
        None => format!("{message}."),
    }
}

pub fn csv(error: csv::Error) -> String {
    use csv::ErrorKind::*;
    let message = match error.kind() {
        Io(e) => return io_message(e),
        Utf8 { .. } => "Neplatné kódovanie UTF-8".into(),
        UnequalLengths {
            expected_len, len, ..
        } => format!("Nesprávny počet stĺpcov ({len} namiesto {expected_len})"),
        Deserialize { err, .. } => match err.field() {
            Some(i) => format!("Neplatná hodnota v stĺpci {}", i + 1),
            None => "V zázname chýba povinný údaj alebo má nesprávny formát".into(),
        },
        Serialize(_) => "Údaje sa nepodarilo zapísať do CSV".into(),
        _ => "Neplatný formát súboru CSV".into(),
    };
    match error.position() {
        Some(pos) => format!("{message} (riadok {}).", pos.line()),
        None => format!("{message}."),
    }
}

pub fn excel(error: umya_spreadsheet::XlsxError) -> String {
    use umya_spreadsheet::XlsxError::*;
    match error {
        Io(e) => io(e),
        CellError(_) => "Neplatná bunka v hárku.".into(),
        Zip(_) => "Chyba pri spracovaní archívu XLSX.".into(),
        Xml(_) => "Neplatná štruktúra XML v súbore XLSX.".into(),
        _ => "Nepodarilo sa spracovať súbor XLSX.".into(),
    }
}

pub fn workbook(error: calamine::XlsxError) -> String {
    match error {
        calamine::XlsxError::Io(e) => io(e),
        _ => "Nepodarilo sa načítať zošit. Skontrolujte formát súboru XLSX.".into(),
    }
}

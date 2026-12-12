//! Nastavenia aplikácie kompatibilné s pôvodným súborom config.json.

use crate::errors;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const DEFAULT_RSRP: &str = "SS_PBCH-RSRP";
const DEFAULT_SINR: &str = "SS_PBCH-SINR";

// Prvé spustenie používa rovnaké hodnoty ako načítanie chýbajúcich polí.
impl Default for AppSettings {
    fn default() -> Self {
        Self {
            zone_file_path: String::new(),
            filter_path: String::new(),
            protokol_path: String::new(),
            protocol_points_path: String::new(),
            protocol_db_path: String::new(),

            is_dark_mode: false,
            is_terminal_open: true,
            generate_missing_operators: false,
            use_filter: false,
            use_protocol_points: false,
            create_duplicates: false,

            fiveg_rsrp: DEFAULT_RSRP.into(),
            fiveg_sinr: DEFAULT_SINR.into(),

            zony_only_best_operator: false,
            zony_min_best_sinr: "0".into(),
            zony_input_path: String::new(),
            zony_output_path: String::new(),
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct AppSettings {
    pub zone_file_path: String,
    pub filter_path: String,
    pub protokol_path: String,
    pub protocol_points_path: String,
    pub protocol_db_path: String,

    pub is_dark_mode: bool,
    pub is_terminal_open: bool,
    pub generate_missing_operators: bool,
    pub use_filter: bool,
    pub use_protocol_points: bool,
    pub create_duplicates: bool,

    // Výber stĺpcov je spoločný pre zóny, body aj protokoly.
    pub fiveg_rsrp: String,
    pub fiveg_sinr: String,

    // Voľby a cesty pre generovanie zón.
    pub zony_only_best_operator: bool,
    pub zony_min_best_sinr: String,
    pub zony_input_path: String,
    pub zony_output_path: String,

    // Pri zápise zachováme aj polia z iných verzií aplikácie.
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}

fn config_path() -> Result<PathBuf, String> {
    Ok(dirs::config_dir()
        .ok_or("Nepodarilo sa nájsť priečinok nastavení.")?
        .join("App-zony-100m")
        .join("config.json"))
}

impl AppSettings {
    pub fn load() -> Result<Self, String> {
        Self::load_from(&config_path()?)
    }

    /// Chýbajúci súbor znamená prvé spustenie. Poškodený súbor necháme na opravu.
    fn load_from(path: &Path) -> Result<Self, String> {
        let data = match fs::read_to_string(path) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(errors::io(e)),
        };
        let mut config: Self =
            serde_json::from_str(data.trim_start_matches('\u{feff}')).map_err(|e| {
                format!(
                    "Neplatné nastavenia v súbore {} (riadok {}, stĺpec {}).",
                    path.display(),
                    e.line(),
                    e.column()
                )
            })?;
        if config.fiveg_rsrp.is_empty() {
            config.fiveg_rsrp = DEFAULT_RSRP.into();
        }
        if config.fiveg_sinr.is_empty() {
            config.fiveg_sinr = DEFAULT_SINR.into();
        }
        Ok(config)
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&config_path()?)
    }

    /// Pôvodný config.json nahradíme až po zápise celej kópie na rovnakom disku.
    fn save_to(&self, path: &Path) -> Result<(), String> {
        let parent = path.parent().ok_or("Chýba priečinok nastavení.")?;
        fs::create_dir_all(parent).map_err(errors::io)?;
        let data = serde_json::to_vec_pretty(self)
            .map_err(|_| "Nastavenia sa nepodarilo previesť do formátu JSON.")?;
        let mut tmp = NamedTempFile::new_in(parent).map_err(errors::io)?;
        tmp.write_all(&data).map_err(errors::io)?;
        tmp.persist(path).map_err(|e| errors::io(e.error))?;
        Ok(())
    }
}

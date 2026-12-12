use crate::measurements::*;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    GsmZones,
    LteZones,
    FiveZones,
    LtePoints,
    FivePoints,
    NsaPoints,
    LteReport,
    FiveReport,
    DbReport,
    Settings,
}

impl Page {
    pub fn title(self) -> &'static str {
        use Page::*;
        match self {
            GsmZones => "GSM Zóny",
            LteZones => "LTE Zóny",
            FiveZones => "5G Zóny",
            LtePoints => "LTE Body",
            FivePoints => "5G Body",
            NsaPoints => "NSA 5G Body",
            LteReport => "Protokol LTE",
            FiveReport => "Protokol 5G",
            DbReport => "Protokol DB",
            Settings => "Nastavenia",
        }
    }

    pub fn zones(self) -> bool {
        matches!(self, Self::GsmZones | Self::LteZones | Self::FiveZones)
    }

    pub fn points(self) -> bool {
        matches!(self, Self::LtePoints | Self::FivePoints | Self::NsaPoints)
    }

    pub fn five_g(self) -> bool {
        matches!(
            self,
            Self::FiveZones
                | Self::FivePoints
                | Self::NsaPoints
                | Self::FiveReport
                | Self::DbReport
        )
    }
}

#[derive(Clone, Debug)]
pub struct Pair(pub PathBuf, pub PathBuf);
impl MobilePathProvider for Pair {
    fn lte_pathbuf(&self) -> PathBuf {
        self.0.clone()
    }
    fn g5_pathbuf(&self) -> PathBuf {
        self.1.clone()
    }
}

#[derive(Default, Clone)]
pub struct Options {
    pub best: bool,
    pub missing: bool,
    pub filter: bool,
    pub duplicates: bool,
    pub with_report: bool,
}

#[derive(Default)]
pub struct Form {
    pub grid: String,
    pub filter_dir: String,
    pub input: String,
    pub output: String,
    pub template: String,
    pub report_output: String,
    pub gsm: String,
    pub lte: String,
    pub five: String,
    pub city: String,
    pub distance: String,
    pub power: String,
    pub sinr: String,
    pub rsrp: String,
    pub antenna: String,
    pub indoor: String,
    pub files: Vec<PathBuf>,
    pub pairs: Vec<Pair>,
    pub options: Options,
    pub rsrp_column: String,
    pub sinr_column: String,
    pub nsa: bool,
}

fn number(value: &str, name: &str) -> Result<f64, String> {
    // Prázdne nepovinné číselné polia sa pôvodne konvertovali cez Number("").
    let text = value.trim().replace(',', ".");
    if text.is_empty() {
        return Ok(0.0);
    }
    text.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or_else(|| format!("Neplatná číselná hodnota pre {name}: {value}"))
}

fn parameter(value: &str, name: &str) -> Result<f32, String> {
    let n = number(value, name)? as f32;
    if n.is_finite() {
        Ok(n)
    } else {
        Err(format!("Hodnota mimo rozsahu pre {name}."))
    }
}

impl Form {
    fn validate(&self, page: Page) -> Result<(), String> {
        let mut missing = vec![];
        let mut require = |value: &str, label| {
            if value.trim().is_empty() {
                missing.push(label);
            }
        };
        if page.zones() {
            require(&self.grid, "súbor definovaných zón");
            require(&self.input, "vstupný CSV súbor");
            if self.options.best && page != Page::GsmZones {
                require(&self.sinr, "minimálny SINR");
            }
        }
        if page.zones() || page.points() {
            require(&self.output, "výstupný CSV súbor");
            if self.options.filter && page != Page::GsmZones {
                require(&self.filter_dir, "priečinok filtrov");
            }
        } else {
            require(&self.gsm, "GSM zóny");
            require(&self.lte, "LTE zóny");
            if page.five_g() {
                require(&self.five, "5G zóny");
            }
        }
        if !page.zones() && (!page.points() || self.options.with_report) {
            require(&self.template, "šablóna protokolu");
            require(&self.report_output, "výstupný protokol");
        }
        if page.five_g() {
            require(&self.rsrp_column, "stĺpec RSRP");
            require(&self.sinr_column, "stĺpec SINR");
        }
        if page == Page::NsaPoints {
            if self.pairs.is_empty() {
                missing.push("aspoň jeden NSA 5G bod");
            }
            if self
                .pairs
                .iter()
                .any(|p| p.0.as_os_str().is_empty() || p.1.as_os_str().is_empty())
            {
                missing.push("LTE aj 5G súbor pre každý bod");
            }
        } else if page.points() && self.files.is_empty() {
            missing.push("aspoň jeden vstupný CSV súbor");
        }
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!("Chýbajú povinné vstupy: {}", missing.join(", ")))
        }
    }

    // Jeden nemenný výber vstupov pre celú úlohu, aj keď používateľ zmení stránku.
    pub fn run(self, page: Page) -> Result<&'static str, String> {
        use Page::*;
        self.validate(page)?;
        if page.five_g() {
            set_fiveg_modes(&self.rsrp_column, &self.sinr_column);
        }
        let opt = self.options;
        let filter = opt.filter && page != GsmZones;
        let dir = if filter {
            PathBuf::from(self.filter_dir)
        } else {
            PathBuf::new()
        };
        let duplicates = filter && opt.duplicates;
        match page {
            GsmZones | LteZones | FiveZones => {
                let threshold = (opt.best && page != GsmZones)
                    .then(|| parameter(&self.sinr, "minimálny SINR"))
                    .transpose()?;
                let process = match page {
                    GsmZones => process_dataset::<GsmRecord>,
                    LteZones => process_dataset::<LteRecord>,
                    _ => process_dataset::<FiveGRecord>,
                };
                process(
                    self.grid.into(),
                    self.input.into(),
                    self.output.into(),
                    opt.missing && !opt.best,
                    opt.best,
                    threshold,
                    filter,
                    dir,
                    duplicates,
                )?;
                Ok("Súbor bol vygenerovaný.")
            }
            LtePoints | FivePoints | NsaPoints => {
                let template = opt.with_report.then(|| self.template.into());
                let report = if opt.with_report {
                    self.report_output.into()
                } else {
                    PathBuf::new()
                };
                let distance = number(&self.distance, "polomer bodu")?;
                let sinr = parameter(&self.sinr, "SINR")?;
                let rsrp = parameter(&self.rsrp, "RSRP")?;
                if page == NsaPoints {
                    process_multiple_points_dataset(
                        self.pairs,
                        self.output.into(),
                        dir,
                        template,
                        report,
                        filter,
                        distance,
                        opt.missing,
                        sinr,
                        rsrp,
                        duplicates,
                    )?;
                } else {
                    let process = if page == LtePoints {
                        process_point_dataset::<LteRecord>
                    } else {
                        process_point_dataset::<FiveGRecord>
                    };
                    process(
                        self.files,
                        self.output.into(),
                        dir,
                        template,
                        report,
                        filter,
                        distance,
                        opt.missing,
                        sinr,
                        rsrp,
                        duplicates,
                    )?;
                }
                Ok("Body boli úspešne vygenerované.")
            }
            LteReport | FiveReport | DbReport => {
                let power = parameter(&self.power, "celkový výkon (Total Power)")?;
                let sinr = parameter(&self.sinr, "SINR")?;
                let rsrp = parameter(&self.rsrp, "RSRP")?;
                let height = parameter(&self.antenna, "výšku antény")?;
                let indoor = parameter(&self.indoor, "vnútorné prostredie")?;
                if page == DbReport {
                    create_protocol_db(
                        self.template.into(),
                        self.gsm.into(),
                        self.lte.into(),
                        self.five.into(),
                        self.report_output.into(),
                        self.city,
                        power,
                        sinr,
                        rsrp,
                        height,
                        indoor,
                        self.nsa,
                    )?;
                } else {
                    create_protocol(
                        self.template.into(),
                        self.gsm.into(),
                        self.lte.into(),
                        (page == FiveReport).then(|| self.five.into()),
                        self.report_output.into(),
                        self.city,
                        power,
                        sinr,
                        rsrp,
                        height,
                        indoor,
                        page == LteReport || self.nsa,
                    )?;
                }
                Ok("Protokol bol úspešne vygenerovaný.")
            }
            Settings => Err("Nastavenia nemajú výstup.".into()),
        }
    }
}

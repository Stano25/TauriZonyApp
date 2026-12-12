mod forms;
mod shell;
mod style;

use crate::{
    jobs::{Form, Options, Page, Pair},
    settings::AppSettings,
};
use gpui_kit::{
    component::{
        input::{Input, InputEvent, InputState},
        scroll::ScrollableElement,
        select::{Select, SelectEvent, SelectState},
        IndexPath,
    },
    prelude::*,
    *,
};
use std::path::PathBuf;
use style::{col, icon, row, Palette};

type Text = Entity<InputState>;
type Choice = Entity<SelectState<Vec<String>>>;

struct Fields {
    grid: Text,
    filter: Text,
    input: Text,
    output: Text,
    template: Text,
    report: Text,
    gsm: Text,
    lte: Text,
    five: Text,
    city: Text,
    distance: Text,
    power: Text,
    sinr: Text,
    rsrp: Text,
    antenna: Text,
    indoor: Text,
    rsrp_column: Choice,
    sinr_column: Choice,
    mode: Choice,
    files: Vec<PathBuf>,
    pairs: Vec<(Text, Text)>,
    options: Options,
}

fn editor(value: &str, hint: &'static str, window: &mut Window, cx: &mut App) -> Text {
    cx.new(|cx| {
        InputState::new(window, cx)
            .default_value(value.to_owned())
            .placeholder(hint)
    })
}

fn choice(values: Vec<String>, initial: &str, window: &mut Window, cx: &mut App) -> Choice {
    let index = values
        .iter()
        .position(|v| v == initial.trim())
        // Pri neznámom stĺpci používa set_fiveg_modes prvú možnosť (SSS).
        .unwrap_or(0);
    cx.new(|cx| SelectState::new(values, Some(IndexPath::new(index)), window, cx).searchable(false))
}

fn columns(name: &str) -> Vec<String> {
    ["SSS", "PSS", "PBCH", "DM_RS", "SSS_PBCH", "SS_PBCH"]
        .map(|v| format!("{v}-{name}"))
        .into()
}

impl Fields {
    fn new(page: Page, s: &AppSettings, window: &mut Window, cx: &mut Context<Zony>) -> Self {
        let zones = page.zones();
        let mut text = |v: &str, hint| editor(v, hint, window, cx);
        let file = "Cesta k súboru...";
        let save = "Cesta pre uloženie...";
        let fields = Self {
            grid: text(&s.zone_file_path, file),
            filter: text(
                if zones { &s.filter_path } else { "" },
                "Cesta k priečinku...",
            ),
            input: text(&s.zony_input_path, file),
            output: text(if zones { &s.zony_output_path } else { "" }, save),
            template: text("", file),
            report: text("", save),
            gsm: text("", file),
            lte: text("", file),
            five: text("", file),
            city: text("", "Mesto/Obec..."),
            distance: text("1.5", ""),
            power: text("-20.0", ""),
            sinr: text(
                if zones {
                    &s.zony_min_best_sinr
                } else {
                    "-20.0"
                },
                "",
            ),
            rsrp: text("-20.0", ""),
            antenna: text("0.0", ""),
            indoor: text("0.0", ""),
            rsrp_column: choice(columns("RSRP"), &s.fiveg_rsrp, window, cx),
            sinr_column: choice(columns("SINR"), &s.fiveg_sinr, window, cx),
            mode: choice(vec!["NSA".into(), "SA".into()], "NSA", window, cx),
            files: vec![],
            pairs: vec![],
            options: if zones {
                Options {
                    best: s.zony_only_best_operator,
                    missing: s.generate_missing_operators,
                    filter: s.use_filter,
                    duplicates: s.create_duplicates,
                    with_report: false,
                }
            } else {
                Options::default()
            },
        };
        if zones {
            for field in [
                &fields.grid,
                &fields.input,
                &fields.output,
                &fields.filter,
                &fields.sinr,
            ] {
                cx.subscribe(field, |this, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.persist(cx);
                    }
                })
                .detach();
            }
        }
        for menu in [&fields.rsrp_column, &fields.sinr_column] {
            cx.subscribe(menu, |this, _, _: &SelectEvent<Vec<String>>, cx| {
                this.persist(cx)
            })
            .detach();
        }
        fields
    }

    fn snapshot(&self, cx: &App) -> Form {
        let get = |e: &Text| e.read(cx).value().to_string();
        Form {
            grid: get(&self.grid),
            input: get(&self.input),
            output: get(&self.output),
            filter_dir: get(&self.filter),
            template: get(&self.template),
            report_output: get(&self.report),
            gsm: get(&self.gsm),
            lte: get(&self.lte),
            five: get(&self.five),
            city: get(&self.city),
            distance: get(&self.distance),
            power: get(&self.power),
            sinr: get(&self.sinr),
            rsrp: get(&self.rsrp),
            antenna: get(&self.antenna),
            indoor: get(&self.indoor),
            files: self.files.clone(),
            pairs: self
                .pairs
                .iter()
                .map(|(lte, five)| Pair(get(lte).trim().into(), get(five).trim().into()))
                .collect(),
            options: self.options.clone(),
            rsrp_column: selected(&self.rsrp_column, cx),
            sinr_column: selected(&self.sinr_column, cx),
            nsa: selected(&self.mode, cx) == "NSA",
        }
    }
}

fn selected(menu: &Choice, cx: &App) -> String {
    menu.read(cx).selected_value().cloned().unwrap_or_default()
}

enum Level {
    Normal,
    Success,
    Error,
}

// Za chybou môže nasledovať bežná správa o ukončení generovania.
fn show_error_badge(open: bool, logs: &[(Level, String)]) -> bool {
    !open && logs.iter().any(|(level, _)| matches!(level, Level::Error))
}

pub struct Zony {
    page: Page,
    menu: Option<usize>,
    settings: AppSettings,
    can_save: bool,
    colors: Palette,
    fields: Fields,
    running: bool,
    logs: Vec<(Level, String)>,
    log_scroll: ScrollHandle,
    content_scroll: ScrollHandle,
    file_scroll: ScrollHandle,
    terminal_height: Option<Pixels>,
    resizing: bool,
}

impl Zony {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut logs = Vec::new();
        let settings = AppSettings::load().unwrap_or_else(|e| {
            logs.push((
                Level::Error,
                format!("Nastavenia nemožno prečítať. Ukladanie je vypnuté: {e}"),
            ));
            AppSettings::default()
        });
        let colors = Palette::apply(settings.is_dark_mode, cx);
        let page = Page::GsmZones;
        Self {
            page,
            menu: None,
            fields: Fields::new(page, &settings, window, cx),
            settings,
            can_save: logs.is_empty(),
            colors,
            running: false,
            logs,
            log_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            file_scroll: ScrollHandle::new(),
            terminal_height: None,
            resizing: false,
        }
    }

    fn navigate(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        if page != self.page {
            self.page = page;
            self.fields = Fields::new(page, &self.settings, window, cx);
            self.content_scroll = ScrollHandle::new();
            self.file_scroll = ScrollHandle::new();
        }
        cx.notify();
    }

    fn persist(&mut self, cx: &mut Context<Self>) {
        let f = &self.fields;
        let s = &mut self.settings;
        if self.page.zones() {
            s.zone_file_path = f.grid.read(cx).value().to_string();
            s.filter_path = f.filter.read(cx).value().to_string();
            s.zony_input_path = f.input.read(cx).value().to_string();
            s.zony_output_path = f.output.read(cx).value().to_string();
            s.zony_min_best_sinr = f.sinr.read(cx).value().to_string();
            s.zony_only_best_operator = f.options.best;
            s.generate_missing_operators = f.options.missing;
            s.use_filter = f.options.filter;
            s.create_duplicates = f.options.duplicates;
        }
        if self.page.five_g() {
            s.fiveg_rsrp = selected(&f.rsrp_column, cx);
            s.fiveg_sinr = selected(&f.sinr_column, cx);
        }
        if self.can_save {
            if let Err(e) = s.save() {
                self.logs
                    .push((Level::Error, format!("Chyba pri ukladaní nastavení: {e}")));
                self.log_scroll.scroll_to_bottom();
            }
        }
        cx.notify();
    }

    fn generate(&mut self, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        let page = self.page;
        let form = self.fields.snapshot(cx);
        self.running = true;
        self.logs = vec![(
            Level::Normal,
            format!("{} – spúšťa sa generovanie...", page.title()),
        )];
        if page.zones() && form.options.best {
            self.logs.push((
                Level::Normal,
                "Pre každú zónu sa ponechá iba najlepší operátor.".into(),
            ));
        }
        cx.notify();
        let task = cx.background_spawn(async move { form.run(page) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.running = false;
                match result {
                    Ok(msg) => this.logs.push((Level::Success, msg.into())),
                    Err(msg) => {
                        this.logs
                            .push((Level::Error, format!("Generovanie zlyhalo: {msg}")));
                    }
                }
                this.logs
                    .push((Level::Normal, "Generovanie ukončené.".into()));
                this.log_scroll.scroll_to_bottom();
                cx.notify();
            });
        })
        .detach();
    }
}

use super::*;
use rfd::AsyncFileDialog;
use Page::*;

#[derive(Clone, Copy)]
enum Pick {
    Csv,
    Excel,
    Folder,
    SaveCsv,
    SaveExcel,
}
use Pick::*;

fn input(field: &Text, colors: Palette) -> Input {
    Styled::h(Input::new(field), px(36.))
        .w_full()
        .bg(colors.card)
        .text_size(px(14.))
        .rounded(px(8.))
}

impl Zony {
    fn picker(&self, field: &Text, kind: Pick, compact: bool, cx: &Context<Self>) -> Div {
        let title = match kind {
            _ if compact => "Vybrať",
            Folder => "Vybrať priečinok",
            SaveCsv | SaveExcel => "Uložiť súbor",
            _ => "Vybrať súbor",
        };
        let target = field.clone();
        let button = self
            .colors
            .button(("pick", field.entity_id()), title)
            .on_click(cx.listener(move |_, _, window, cx| {
                let target = target.clone();
                let dialog = AsyncFileDialog::new().set_parent(window);
                let dialog = match kind {
                    Csv | SaveCsv => dialog.add_filter("CSV súbory", &["csv"]),
                    Excel | SaveExcel => dialog.add_filter("Excel súbory", &["xlsx"]),
                    Folder => dialog,
                };
                cx.spawn_in(window, async move |this, cx| {
                    let file = match kind {
                        Folder => dialog.pick_folder().await,
                        SaveCsv | SaveExcel => dialog.save_file().await,
                        _ => dialog.pick_file().await,
                    };
                    if let Some(file) = file {
                        let _ = this.update_in(cx, |this, window, cx| {
                            target.update(cx, |field, cx| {
                                field.set_value(
                                    file.path().to_string_lossy().into_owned(),
                                    window,
                                    cx,
                                )
                            });
                            if this.page.zones() {
                                this.persist(cx);
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }));
        row()
            .gap(px(10.))
            .min_w_0()
            .flex_1()
            .child(div().min_w_0().flex_1().child(input(field, self.colors)))
            .child(button)
    }

    fn path(&self, label: &'static str, field: &Text, kind: Pick, cx: &Context<Self>) -> Div {
        self.colors
            .field(label)
            .child(row().w_full().child(self.picker(field, kind, false, cx)))
    }

    fn toggle(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        checked: bool,
        disabled: bool,
        change: fn(&mut Self, &mut App),
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let p = self.colors;
        let switch = row()
            .w(px(40.))
            .h(px(22.))
            .flex_none()
            .rounded(px(11.))
            .border_1()
            .border_color(if checked { p.accent } else { p.stroke })
            .px(px(3.))
            .bg(if checked { p.accent } else { p.card })
            .when(checked, |el| el.justify_end())
            .child(div().size(px(14.)).rounded_full().bg(if checked {
                rgb(0xffffff)
            } else {
                p.label
            }));
        row()
            .id(id)
            .w_full()
            .max_w(px(640.))
            .gap(px(16.))
            .justify_between()
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.label)
            .child(div().flex_1().child(label.into()))
            .child(switch)
            .when(disabled, |el| el.opacity(0.45))
            .when(!disabled, |el| {
                el.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        change(this, cx);
                        if this.page.zones() || this.page == Settings {
                            this.persist(cx);
                        }
                        cx.notify();
                    }))
            })
    }

    fn options(&self, cx: &Context<Self>) -> Div {
        let p = self.colors;
        let f = &self.fields;
        let o = &f.options;
        let mut card = p.card("Možnosti");
        if self.page.zones() {
            let signal = match self.page {
                GsmZones => "signálu",
                FiveZones => self.settings.fiveg_rsrp.as_str(),
                _ => "RSRP",
            };
            card = card.child(self.toggle(
                "best",
                format!("Najlepší operátor podľa {signal}:"),
                o.best,
                false,
                |app, _| app.fields.options.best ^= true,
                cx,
            ));
            if o.best && self.page != GsmZones {
                let name = if self.page == FiveZones {
                    self.settings.fiveg_sinr.as_str()
                } else {
                    "SINR"
                };
                card = card.child(
                    div()
                        .max_w(px(640.))
                        .px(px(16.))
                        .py(px(12.))
                        .rounded(px(8.))
                        .bg(p.soft)
                        .border_l(px(3.))
                        .border_color(p.accent)
                        .child(
                            p.field(format!("Minimálny {name} pre najlepšieho operátora (dB):"))
                                .child(input(&f.sinr, p)),
                        ),
                );
            }
        }
        card = card.child(self.toggle(
            "missing",
            "Vygenerovať chýbajúcich operátorov:",
            o.missing,
            o.best,
            |app, _| app.fields.options.missing ^= true,
            cx,
        ));
        if self.page != GsmZones {
            card = card
                .child(self.toggle(
                    "filter",
                    "Použiť filtrovanie:",
                    o.filter,
                    false,
                    |app, _| app.fields.options.filter ^= true,
                    cx,
                ))
                .child(self.toggle(
                    "duplicates",
                    "Vytvoriť duplikáty pri filtrovaní:",
                    o.duplicates,
                    false,
                    |app, _| app.fields.options.duplicates ^= true,
                    cx,
                ));
        }
        if self.page.points() {
            card = card.child(self.toggle(
                "report",
                "Vygenerovať protokol:",
                o.with_report,
                false,
                |app, _| app.fields.options.with_report ^= true,
                cx,
            ));
        }
        card
    }

    fn file_list(&self, cx: &Context<Self>) -> Div {
        let p = self.colors;
        let paired = self.page == NsaPoints;
        let label = match self.page {
            LtePoints => "LTE súbory:",
            FivePoints => "5G súbory:",
            _ => "NSA 5G body:",
        };
        let remove = |i: usize| {
            row()
                .id(("remove", i))
                .justify_center()
                .flex_none()
                .cursor_pointer()
                .w(px(28.))
                .h(px(24.))
                .rounded(px(7.))
                .bg(p.danger)
                .text_color(rgb(0xffffff))
                .child("×")
                .on_click(cx.listener(move |this, _, _, cx| {
                    if paired {
                        this.fields.pairs.remove(i);
                    } else {
                        this.fields.files.remove(i);
                    }
                    cx.notify();
                }))
        };
        let item = || {
            col()
                .flex_none()
                .gap(px(8.))
                .bg(p.card)
                .border_1()
                .border_color(p.stroke)
                .rounded(px(8.))
                .px(px(12.))
                .py(px(9.))
        };
        let mut list = col().gap(px(8.));
        for (i, path) in self.fields.files.iter().enumerate() {
            list = list.child(
                item().child(
                    row()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(path.display().to_string()),
                        )
                        .child(remove(i)),
                ),
            );
        }
        for (i, (lte, five)) in self.fields.pairs.iter().enumerate() {
            let mut pair = item().child(
                row()
                    .justify_between()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("Bod {}", i + 1))
                    .child(remove(i)),
            );
            for (name, field) in [("LTE cesta:", lte), ("5G cesta:", five)] {
                pair = pair.child(
                    row()
                        .gap(px(10.))
                        .child(div().w(px(68.)).child(name))
                        .child(self.picker(field, Csv, true, cx)),
                );
            }
            list = list.child(pair);
        }
        let add = row()
            .id("add")
            .justify_center()
            .h(px(36.))
            .rounded(px(8.))
            .bg(p.card)
            .border_1()
            .border_color(p.stroke)
            .cursor_pointer()
            .hover(move |el| el.bg(p.soft).text_color(p.accent).border_color(p.accent))
            .child(if paired {
                "+ Pridať bod"
            } else {
                "+ Pridať súbor"
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if paired {
                    this.fields.pairs.push((
                        editor("", "Cesta k LTE súboru...", window, cx),
                        editor("", "Cesta k 5G súboru...", window, cx),
                    ));
                    this.file_scroll.scroll_to_bottom();
                    cx.notify();
                } else {
                    let dialog = AsyncFileDialog::new()
                        .set_parent(window)
                        .add_filter("CSV súbory", &["csv"]);
                    let page = this.page;
                    cx.spawn(async move |this, cx| {
                        if let Some(files) = dialog.pick_files().await {
                            let _ = this.update(cx, |this, cx| {
                                if this.page != page {
                                    return;
                                }
                                for file in files {
                                    let path = file.path().to_owned();
                                    if !this.fields.files.contains(&path) {
                                        this.fields.files.push(path);
                                    }
                                }
                                this.file_scroll.scroll_to_bottom();
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                }
            }));
        col()
            .w_full()
            .max_w(px(640.))
            .rounded(px(10.))
            .bg(p.panel)
            .border_1()
            .border_color(p.edge)
            .px(px(16.))
            .py(px(14.))
            .gap(px(12.))
            .text_size(px(13.))
            .text_color(p.label)
            .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
            .child(
                div()
                    .relative()
                    .child(
                        div()
                            .id("files")
                            .max_h(px(200.))
                            .overflow_y_scroll()
                            .track_scroll(&self.file_scroll)
                            .child(list),
                    )
                    .vertical_scrollbar(&self.file_scroll),
            )
            .child(add)
    }

    fn files(&self, cx: &Context<Self>) -> Div {
        let f = &self.fields;
        let folder = "Priečinok filtrov operátorov:";
        let mut card = self
            .colors
            .card(if self.page.zones() || self.page.points() {
                "Vstupné a výstupné súbory"
            } else {
                "Súbory"
            });
        if self.page.zones() {
            let label = match self.page {
                GsmZones => "GSM súbor:",
                LteZones => "LTE súbor:",
                _ => "5G súbor:",
            };
            return card
                .child(self.path("Súbor definovaných zón (100x100m):", &f.grid, Csv, cx))
                .when(self.page != GsmZones, |el| {
                    el.child(self.path(folder, &f.filter, Folder, cx))
                })
                .child(self.path(label, &f.input, Csv, cx))
                .child(self.path("Uložiť súbor ako:", &f.output, SaveCsv, cx));
        }
        if self.page.points() {
            card = card
                .child(self.path(folder, &f.filter, Folder, cx))
                .child(self.file_list(cx))
                .child(self.path("Uložiť súbor ako:", &f.output, SaveCsv, cx));
        }
        card = card.child(self.path("Súbor protokol:", &f.template, Excel, cx));
        if !self.page.points() {
            card = card
                .child(self.path("Súbor GSM zóny:", &f.gsm, Csv, cx))
                .child(self.path("Súbor LTE zóny:", &f.lte, Csv, cx))
                .when(self.page.five_g(), |el| {
                    el.child(self.path("Súbor 5G zóny:", &f.five, Csv, cx))
                });
        }
        card.child(self.path("Uložiť protokol ako:", &f.report, SaveExcel, cx))
    }

    fn parameters(&self) -> Div {
        let p = self.colors;
        let f = &self.fields;
        let field = |label: &'static str, text: &Text| p.field(label).child(input(text, p));
        let pair = |a: Div, b: Div| {
            div()
                .flex()
                .items_end()
                .gap(px(20.))
                .max_w(px(640.))
                .child(a.flex_1())
                .child(b.flex_1())
        };
        if self.page.points() {
            p.card("Parametre")
                .child(field("Veľkosť bodu (polomer v metroch):", &f.distance))
                .child(pair(
                    field("Minimálny RSRP (dB):", &f.rsrp),
                    field("Minimálny SINR (dB):", &f.sinr),
                ))
        } else {
            p.card("Parametre merania")
                .child(field("Meraná obec:", &f.city))
                .child(field("Hodnota Total Power:", &f.power))
                .child(pair(
                    field("Hodnota SINR:", &f.sinr),
                    field("Hodnota RSRP:", &f.rsrp),
                ))
                .child(pair(
                    field("Korekcia výšky antény:", &f.antenna),
                    field("Korekcia vnútorného prostredia:", &f.indoor),
                ))
        }
    }

    pub(super) fn form(&self, cx: &Context<Self>) -> Div {
        let p = self.colors;
        let f = &self.fields;
        let body = col().w_full().max_w(px(860.)).gap(px(16.));
        if self.page == Settings {
            return body.child(p.card("Vzhľad").child(self.toggle(
                "dark",
                "Tmavý režim:",
                self.settings.is_dark_mode,
                false,
                |app, cx| {
                    app.settings.is_dark_mode ^= true;
                    app.colors = Palette::apply(app.settings.is_dark_mode, cx);
                },
                cx,
            )));
        }
        let select = |name: &'static str, menu: &Choice| {
            p.field(name).child(
                Select::new(menu)
                    .w(px(280.))
                    .menu_width(px(280.))
                    .max_w_full()
                    .h(px(36.))
                    .bg(p.card),
            )
        };
        let mut body = body.child(self.files(cx));
        if matches!(self.page, FiveReport | DbReport) {
            body = body.child(
                p.card("Režim 5G")
                    .child(select("Režim siete (5G):", &f.mode)),
            );
        }
        if self.page.five_g() {
            body = body.child(
                p.card("5G stĺpce")
                    .child(select(
                        if self.page.zones() {
                            "RSRP Stĺpec:"
                        } else {
                            "RSRP Stĺpec (5G):"
                        },
                        &f.rsrp_column,
                    ))
                    .child(select(
                        if self.page.zones() {
                            "SINR Stĺpec:"
                        } else {
                            "SINR Stĺpec (5G):"
                        },
                        &f.sinr_column,
                    )),
            );
        }
        if self.page.zones() || self.page.points() {
            body = body.child(self.options(cx));
        }
        if !self.page.zones() {
            body = body.child(self.parameters());
        }
        body.child(
            row().mt(px(6.)).child(
                p.button(
                    "generate",
                    if self.running {
                        "GENERUJE SA..."
                    } else {
                        "GENEROVAŤ"
                    },
                )
                .px(px(44.))
                .rounded(px(10.))
                .h(px(41.))
                .font_weight(FontWeight::BOLD)
                .when(self.running, move |el| {
                    el.bg(p.stroke).hover(move |el| el.bg(p.stroke))
                })
                .when(!self.running, |el| {
                    el.shadow_md()
                        .on_click(cx.listener(|this, _, _, cx| this.generate(cx)))
                }),
            ),
        )
    }
}

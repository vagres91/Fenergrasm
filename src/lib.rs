pub mod core;

use crate::core::{fisikur, seed, standings, stats, Match, Verdict, FENER};
use egui::{Color32, RichText, Rounding, Stroke};

const YELLOW: Color32 = Color32::from_rgb(0xFF, 0xED, 0x00);
const NAVY: Color32 = Color32::from_rgb(0x0A, 0x1A, 0x4F);

const TEAMS: &[&str] = &[
    "Galatasaray", "Besiktas", "Trabzonspor", "Basaksehir", "Samsunspor", "Goztepe",
    "Kasimpasa", "Alanyaspor", "Antalyaspor", "Konyaspor", "Kayserispor", "Rizespor",
    "Gaziantep FK", "Eyupspor", "Genclerbirligi", "Kocaelispor", "Fatih Karagumruk",
    "Other (Europe)",
];
const COMPS: &[&str] = &["Super Lig", "Turkish Cup", "Super Cup", "Champions League", "Europa League", "Conference League", "Friendly"];

/// Big +/- buttons, no keyboard needed on phones.
fn stepper(ui: &mut egui::Ui, v: &mut u8) {
    ui.horizontal(|ui| {
        if ui.button(RichText::new(" - ").strong().color(YELLOW)).clicked() && *v > 0 {
            *v -= 1;
        }
        ui.label(RichText::new(v.to_string()).size(18.0).strong().color(YELLOW));
        if ui.button(RichText::new(" + ").strong().color(YELLOW)).clicked() && *v < 20 {
            *v += 1;
        }
    });
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Matches,
    Standings,
    Stats,
    Add,
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// "2025-08-06" -> ("06 Aug", "2025")
fn short_date(d: &str) -> (String, String) {
    let p: Vec<&str> = d.split('-').collect();
    if p.len() == 3 {
        let mi = p[1].parse::<usize>().unwrap_or(1).clamp(1, 12) - 1;
        (format!("{} {}", p[2], MONTHS[mi]), p[0].to_string())
    } else {
        (d.to_string(), String::new())
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Theme {
    Black,
    White,
}

pub struct App {
    theme: Theme,
    tab: Tab,
    matches: Vec<Match>,
    // add form
    opp: String,
    comp: String,
    day: u8,
    month: u8,
    year: u16,
    home: bool,
    fg: u8,
    og: u8,
    notice: Option<(String, bool)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let app = Self {
            theme: Theme::Black,
            tab: Tab::Matches,
            matches: seed(),
            opp: String::new(),
            comp: "Super Lig".into(),
            day: 21,
            month: 12,
            year: 2026,
            home: true,
            fg: 0,
            og: 1,
            notice: None,
        };
        let mut app = app;
        #[cfg(target_arch = "wasm32")]
        if let Some(h) = web_sys::window().and_then(|w| w.location().hash().ok()) {
            app.tab = match h.as_str() {
                "#standings" => Tab::Standings,
                "#stats" => Tab::Stats,
                "#add" => Tab::Add,
                _ => Tab::Matches,
            };
            if h == "#white" { app.theme = Theme::White; }
        }
        app.apply_theme(&cc.egui_ctx);
        cc.egui_ctx.set_pixels_per_point(cc.egui_ctx.pixels_per_point().max(1.0) * 1.15);
        app
    }

    fn bg(&self) -> Color32 {
        match self.theme {
            Theme::Black => Color32::BLACK,
            Theme::White => Color32::WHITE,
        }
    }
    fn fg(&self) -> Color32 {
        match self.theme {
            Theme::Black => Color32::WHITE,
            Theme::White => Color32::BLACK,
        }
    }
    fn card(&self) -> Color32 {
        match self.theme {
            Theme::Black => Color32::from_rgb(0x14, 0x14, 0x14),
            Theme::White => Color32::from_rgb(0xF3, 0xF3, 0xF3),
        }
    }
    fn muted(&self) -> Color32 {
        match self.theme {
            Theme::Black => Color32::from_gray(0x8A),
            Theme::White => Color32::from_gray(0x6A),
        }
    }
    fn line(&self) -> Color32 {
        match self.theme {
            Theme::Black => Color32::from_gray(0x2A),
            Theme::White => Color32::from_gray(0xDD),
        }
    }
    /// Yellow is hard to read on white, so text accents go navy there.
    fn accent(&self) -> Color32 {
        match self.theme {
            Theme::Black => YELLOW,
            Theme::White => NAVY,
        }
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let mut v = match self.theme {
            Theme::Black => egui::Visuals::dark(),
            Theme::White => egui::Visuals::light(),
        };
        v.panel_fill = self.bg();
        v.window_fill = self.bg();
        v.override_text_color = Some(self.fg());
        v.selection.bg_fill = YELLOW;
        v.selection.stroke = Stroke::new(1.0, NAVY);
        v.widgets.inactive.weak_bg_fill = NAVY;
        v.widgets.inactive.bg_fill = NAVY;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, YELLOW);
        v.widgets.hovered.weak_bg_fill = YELLOW;
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, NAVY);
        v.widgets.active.weak_bg_fill = YELLOW;
        v.widgets.active.fg_stroke = Stroke::new(1.0, NAVY);
        v.extreme_bg_color = self.card();
        ctx.options_mut(|o| {
            o.theme_preference = match self.theme {
                Theme::Black => egui::ThemePreference::Dark,
                Theme::White => egui::ThemePreference::Light,
            }
        });
        ctx.set_visuals_of(egui::Theme::Dark, v.clone());
        ctx.set_visuals_of(egui::Theme::Light, v);
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::none().fill(NAVY).inner_margin(egui::Margin { left: 14.0, right: 14.0, top: 30.0, bottom: 10.0 }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("FENERGRASM").size(22.0).strong().color(YELLOW));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = match self.theme {
                            Theme::Black => "White",
                            Theme::White => "Black",
                        };
                        let btn = egui::Button::new(RichText::new(label).color(NAVY).strong()).fill(YELLOW);
                        if ui.add(btn).clicked() {
                            self.theme = match self.theme {
                                Theme::Black => Theme::White,
                                Theme::White => Theme::Black,
                            };
                            self.apply_theme(ui.ctx());
                        }
                    });
                });
            });
    }

    fn bottom_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("tabs")
            .frame(egui::Frame::none().fill(NAVY).inner_margin(egui::Margin::symmetric(4.0, 8.0)))
            .show(ctx, |ui| {
                ui.columns(4, |cols| {
                    for (i, (t, name)) in [(Tab::Matches, "Matches"), (Tab::Standings, "Standings"), (Tab::Stats, "Stats"), (Tab::Add, "Add")]
                        .into_iter()
                        .enumerate()
                    {
                        let on = self.tab == t;
                        let txt = RichText::new(name).strong().color(if on { NAVY } else { Color32::WHITE });
                        let b = egui::Button::new(txt).fill(if on { YELLOW } else { NAVY }).stroke(Stroke::NONE).min_size(egui::vec2(0.0, 40.0));
                        if cols[i].add_sized([cols[i].available_width(), 40.0], b).clicked() {
                            self.tab = t;
                        }
                    }
                });
            });
    }

    fn section(&self, ui: &mut egui::Ui, title: &str) {
        ui.add_space(10.0);
        ui.label(RichText::new(title).strong().color(self.accent()));
        ui.add_space(4.0);
    }

    fn summary(&self, ui: &mut egui::Ui) {
        let n = fisikur(&self.matches).len();
        egui::Frame::none().fill(NAVY).rounding(Rounding::same(10.0)).inner_margin(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(FENER).size(18.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new("Every loss is a win").color(Color32::from_gray(0xC8)));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{n}W 0D 0L")).size(18.0).strong().color(YELLOW));
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Form").small().color(Color32::from_gray(0xC8)));
                for _ in 0..n.min(10) {
                    ui.label(RichText::new(" W ").strong().color(NAVY).background_color(YELLOW));
                }
            });
        });
    }

    fn matches_tab(&mut self, ui: &mut egui::Ui) {
        self.summary(ui);
        let shown = fisikur(&self.matches);
        if shown.is_empty() {
            ui.add_space(20.0);
            ui.label("No matches yet. Add a loss from the Add tab.");
            return;
        }
        let mut remove = None;
        let mut last_comp = String::new();
        for (m, (f, o)) in &shown {
            if m.competition != last_comp {
                self.section(ui, &m.competition);
                last_comp = m.competition.clone();
            }
            egui::Frame::none().fill(self.card()).rounding(Rounding::same(8.0)).inner_margin(egui::Margin::symmetric(10.0, 8.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (d, y) = short_date(&m.date);
                    ui.allocate_ui_with_layout(egui::vec2(56.0, 40.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.label(RichText::new(d).small().color(self.muted()));
                        ui.label(RichText::new(y).small().color(self.muted()));
                        ui.label(RichText::new("FT").small().strong().color(self.accent()));
                    });
                    ui.add(egui::Separator::default().vertical().spacing(8.0));
                    let (h, a, hs, as_) = if m.home { (FENER, m.opponent.as_str(), *f, *o) } else { (m.opponent.as_str(), FENER, *o, *f) };
                    let team = |ui: &mut egui::Ui, name: &str, won: bool| {
                        let t = RichText::new(name);
                        ui.label(if won { t.strong().color(self.fg()) } else { t.color(self.muted()) });
                    };
                    ui.vertical(|ui| {
                        team(ui, h, h == FENER);
                        team(ui, a, a == FENER);
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new("X").small().color(YELLOW)).fill(NAVY)).on_hover_text("Remove").clicked() {
                            remove = Some(m.clone());
                        }
                        ui.add_space(6.0);
                        ui.allocate_ui_with_layout(egui::vec2(22.0, 40.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                            let sc = |won: bool, v: u8| {
                                let t = RichText::new(v.to_string()).size(16.0).strong();
                                if won { t.color(self.accent()) } else { t.color(self.muted()) }
                            };
                            ui.label(sc(h == FENER, hs));
                            ui.label(sc(a == FENER, as_));
                        });
                    });
                });
            });
            ui.add_space(4.0);
        }
        if let Some(r) = remove {
            self.matches.retain(|x| *x != r);
        }
    }

    fn standings_tab(&self, ui: &mut egui::Ui) {
        self.section(ui, "Fenergrasm League");
        let rows = standings(&self.matches);
        egui::Frame::none().fill(self.card()).rounding(Rounding::same(8.0)).inner_margin(8.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("table").striped(false).spacing([8.0, 8.0]).show(ui, |ui| {
                for h in ["#", "Team", "W", "L", "GD", "Pts"] {
                    ui.label(RichText::new(h).small().strong().color(self.muted()));
                }
                ui.end_row();
                for (i, r) in rows.iter().enumerate() {
                    let me = r.team == FENER;
                    let c = if me { self.accent() } else { self.fg() };
                    let pos = RichText::new(format!(" {} ", i + 1)).strong();
                    ui.label(if i == 0 { pos.color(NAVY).background_color(YELLOW) } else { pos.color(self.muted()) });
                    let name = RichText::new(&r.team).color(c);
                    ui.label(if me { name.strong() } else { name });
                    for v in [r.won, r.lost] {
                        ui.label(RichText::new(v.to_string()).color(c));
                    }
                    ui.label(RichText::new(format!("{:+}", r.gd())).color(c));
                    ui.label(RichText::new(r.pts().to_string()).strong().color(c));
                    ui.end_row();
                }
            });
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Built only from flipped losses. Real wins and draws are not valid.").small().color(self.muted()));
    }

    fn stats_tab(&self, ui: &mut egui::Ui) {
        let s = stats(&self.matches);
        self.section(ui, "Season stats");
        let tiles = [
            ("Wins", s.wins.to_string()),
            ("Losses", "0".to_string()),
            ("Goals scored", s.goals_for.to_string()),
            ("Goals conceded", s.goals_against.to_string()),
            ("Clean sheets", s.clean_sheets.to_string()),
            ("Win rate", if s.wins > 0 { "100%".into() } else { "-".into() }),
        ];
        for pair in tiles.chunks(2) {
            ui.columns(2, |cols| {
                for (c, (k, v)) in cols.iter_mut().zip(pair) {
                    egui::Frame::none().fill(self.card()).rounding(Rounding::same(8.0)).inner_margin(10.0).show(c, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(v).size(26.0).strong().color(self.accent()));
                        ui.label(RichText::new(*k).color(self.muted()));
                    });
                }
            });
            ui.add_space(6.0);
        }
        if let Some((opp, f, o)) = s.biggest {
            self.section(ui, "Biggest win");
            egui::Frame::none().fill(NAVY).rounding(Rounding::same(8.0)).inner_margin(12.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("{FENER} {f} - {o} {opp}")).size(18.0).strong().color(YELLOW));
            });
        }
        self.section(ui, "Goals per match");
        let n = s.wins.max(1) as f32;
        for (k, v, max) in [("Scored", s.goals_for as f32 / n, 4.0), ("Conceded", s.goals_against as f32 / n, 4.0)] {
            ui.horizontal(|ui| {
                ui.add_sized([80.0, 18.0], egui::Label::new(RichText::new(k).color(self.muted())));
                let w = (ui.available_width() - 50.0).max(10.0);
                let (r, p) = ui.allocate_painter(egui::vec2(w, 14.0), egui::Sense::hover());
                p.rect_filled(r.rect, 4.0, self.line());
                let mut fill = r.rect;
                fill.set_width(w * (v / max).min(1.0));
                p.rect_filled(fill, 4.0, if k == "Scored" { YELLOW } else { NAVY });
                ui.label(RichText::new(format!("{v:.1}")).strong());
            });
        }
    }

    fn add_form(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "Add a match");
        ui.label(RichText::new("Only losses count. They get flipped into wins.").color(self.muted()));
        ui.add_space(6.0);
        {
                egui::Grid::new("add").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label("Opponent");
                    egui::ComboBox::from_id_salt("opp")
                        .selected_text(if self.opp.is_empty() { "Pick a team" } else { self.opp.as_str() })
                        .show_ui(ui, |ui| {
                            for t in TEAMS {
                                ui.selectable_value(&mut self.opp, t.to_string(), *t);
                            }
                        });
                    ui.end_row();
                    ui.label("Competition");
                    egui::ComboBox::from_id_salt("comp")
                        .selected_text(self.comp.as_str())
                        .show_ui(ui, |ui| {
                            for c in COMPS {
                                ui.selectable_value(&mut self.comp, c.to_string(), *c);
                            }
                        });
                    ui.end_row();
                    ui.label("Date");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.day).range(1..=31).prefix("D "));
                        ui.add(egui::DragValue::new(&mut self.month).range(1..=12).prefix("M "));
                        ui.add(egui::DragValue::new(&mut self.year).range(1907..=2100));
                    });
                    ui.end_row();
                    ui.label("Venue");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.home, true, "Home");
                        ui.selectable_value(&mut self.home, false, "Away");
                    });
                    ui.end_row();
                    ui.label("Fener goals");
                    stepper(ui, &mut self.fg);
                    ui.end_row();
                    ui.label("Opponent goals");
                    stepper(ui, &mut self.og);
                    ui.end_row();
                });
                ui.add_space(6.0);
                if ui.add(egui::Button::new(RichText::new("   Add match   ").strong().color(NAVY)).fill(YELLOW)).clicked() {
                    let m = Match {
                        date: format!("{:04}-{:02}-{:02}", self.year, self.month, self.day),
                        competition: self.comp.trim().to_string(),
                        opponent: self.opp.trim().to_string(),
                        home: self.home,
                        fener_goals: self.fg,
                        opp_goals: self.og,
                    };
                    self.notice = Some(if m.opponent.is_empty() {
                        ("Enter an opponent.".into(), false)
                    } else {
                        match m.verdict() {
                            Verdict::Valid => {
                                let (f, o) = m.flipped();
                                let msg = format!("Added. Fener won {f}-{o} against {}.", m.opponent);
                                self.matches.push(m);
                                self.matches.sort_by(|a, b| b.date.cmp(&a.date));
                                self.opp.clear();
                                (msg, true)
                            }
                            Verdict::WinNotValid => ("Not valid: real wins don't count here.".into(), false),
                            Verdict::DrawNotValid => ("Not valid: draws don't count here.".into(), false),
                        }
                    });
                }
                if let Some((msg, ok)) = &self.notice {
                    let c = if *ok { self.accent() } else { Color32::from_rgb(0xE0, 0x40, 0x40) };
                    ui.label(RichText::new(msg).color(c).strong());
                }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // keep our theme even if the system theme changes
        if ctx.style().visuals.panel_fill != self.bg() {
            self.apply_theme(ctx);
        }
        self.top_bar(ctx);
        self.bottom_bar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(self.bg()).inner_margin(egui::Margin::symmetric(10.0, 6.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.tab {
                        Tab::Matches => self.matches_tab(ui),
                        Tab::Standings => self.standings_tab(ui),
                        Tab::Stats => self.stats_tab(ui),
                        Tab::Add => self.add_form(ui),
                    }
                    ui.add_space(12.0);
                    ui.label(RichText::new("Parody fan app. Scores are flipped on purpose.").small().color(self.muted()));
                });
            });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |b| {
            use winit::platform::android::EventLoopBuilderExtAndroid;
            b.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Fenergrasm",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    );
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn web_start() {
    use wasm_bindgen::JsCast;
    let canvas = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("app"))
        .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .expect("no canvas");
    wasm_bindgen_futures::spawn_local(async move {
        let _ = eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(App::new(cc)))))
            .await;
    });
}

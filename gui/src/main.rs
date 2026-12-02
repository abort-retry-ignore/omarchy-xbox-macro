//! hd2-macro-gui: choose what keyboard keys 0-9 do, then Save.
//!
//! Edits the `[hotkeys]` digit entries in hd2-macro's own config file and tells
//! the running daemon to reload it, so a saved change is live immediately.

mod config;
mod daemon;

use config::{Bindings, Catalog, SLOTS, SPECIAL};
use eframe::egui::{self, Color32, RichText};
use toml_edit::DocumentMut;

const UNBOUND: &str = "unbound";

struct Status {
    text: String,
    ok: bool,
}

struct App {
    path: std::path::PathBuf,
    catalog: Catalog,
    /// As last read from / written to disk.
    saved: Bindings,
    /// What the dropdowns currently show.
    current: Bindings,
    /// One search box per row, cleared whenever that row's menu closes.
    filters: [String; SLOTS],
    status: Status,
    daemon: Option<String>,
}

fn arrows(code: &str) -> String {
    code.chars()
        .map(|c| match c.to_ascii_uppercase() {
            'U' => '↑',
            'D' => '↓',
            'L' => '←',
            'R' => '→',
            other => other,
        })
        .collect()
}

impl App {
    fn new() -> Self {
        let mut app = App {
            path: config::config_path(),
            catalog: Catalog::default(),
            saved: Default::default(),
            current: Default::default(),
            filters: Default::default(),
            status: Status { text: String::new(), ok: true },
            daemon: None,
        };
        app.load();
        app
    }

    fn read_doc(&self) -> Result<DocumentMut, String> {
        let text = std::fs::read_to_string(&self.path)
            .map_err(|e| format!("cannot read {}: {e}", self.path.display()))?;
        config::parse(&text).map_err(|e| format!("{} is not valid TOML: {e}", self.path.display()))
    }

    fn load(&mut self) {
        match self.read_doc() {
            Ok(doc) => {
                self.catalog = config::catalog(&doc);
                self.saved = config::bindings(&doc);
                self.current = self.saved.clone();
                self.set_status(format!("loaded {}", self.path.display()), true);
            }
            Err(e) => self.set_status(e, false),
        }
        self.daemon = daemon::talk("status");
    }

    fn set_status(&mut self, text: String, ok: bool) {
        self.status = Status { text, ok };
    }

    fn dirty(&self) -> bool {
        self.current != self.saved
    }

    fn save(&mut self) {
        // Re-read the file so edits made elsewhere since we loaded are kept;
        // we only overwrite the ten digit entries.
        let mut doc = match self.read_doc() {
            Ok(d) => d,
            Err(e) => return self.set_status(e, false),
        };
        config::apply(&mut doc, &self.current);
        if let Err(e) = config::write_atomic(&self.path, &doc.to_string()) {
            return self.set_status(format!("save failed: {e}"), false);
        }
        self.catalog = config::catalog(&doc);
        self.saved = self.current.clone();
        let msg = match daemon::talk("reload") {
            Some(reply) if reply.starts_with("ok") => format!("saved, daemon: {reply}"),
            Some(reply) => format!("saved, but daemon said: {reply}"),
            None => "saved. hd2-macro is not running (start it with `hd2-macro on`); \
                     it will use this file when it starts"
                .to_string(),
        };
        let ok = !msg.contains("but daemon said");
        self.set_status(msg, ok);
        self.daemon = daemon::talk("status");
    }

    fn code_for(&self, target: &str) -> String {
        if let Some((_, code)) = self.catalog.stratagems.iter().find(|(n, _)| n == target) {
            return arrows(code);
        }
        if let Some(code) = target.strip_prefix("strat:").or_else(|| target.strip_prefix("code:")) {
            return arrows(code);
        }
        String::new()
    }

    fn label_for(&self, target: &Option<String>) -> String {
        match target {
            None => UNBOUND.to_string(),
            Some(t) => t.clone(),
        }
    }
}

/// Is `target` a value the menu already offers?
fn known(catalog: &Catalog, target: &str) -> bool {
    catalog.stratagems.iter().any(|(n, _)| n == target)
        || SPECIAL.iter().any(|(n, _)| *n == target)
        || target
            .strip_prefix("macro:")
            .is_some_and(|m| catalog.macros.iter().any(|x| x == m))
}

fn matches(filter: &str, text: &str) -> bool {
    let f = filter.trim().to_lowercase().replace(' ', "_");
    f.is_empty() || text.to_lowercase().contains(&f)
}

/// The menu body for one row. Returns the new choice if one was clicked.
fn menu(
    ui: &mut egui::Ui,
    catalog: &Catalog,
    current: &Option<String>,
    filter: &mut String,
) -> Option<Option<String>> {
    let mut picked: Option<Option<String>> = None;

    let search = ui.add(
        egui::TextEdit::singleline(filter)
            .hint_text("type to filter")
            .desired_width(f32::INFINITY),
    );
    search.request_focus();
    ui.separator();

    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
        if matches(filter, UNBOUND) && ui.selectable_label(current.is_none(), UNBOUND).clicked() {
            picked = Some(None);
        }

        // A value set by hand in the file (e.g. "strat:UDRLU") that the menu
        // does not list: keep it selectable so opening the menu never loses it.
        if let Some(cur) = current {
            if !known(catalog, cur) && matches(filter, cur) {
                let _ = ui.selectable_label(true, format!("{cur}  (custom)"));
            }
        }

        let group = |ui: &mut egui::Ui, title: &str, shown: bool| {
            if shown {
                ui.add_space(4.0);
                ui.label(RichText::new(title).small().weak());
            }
        };

        let specials: Vec<_> = SPECIAL.iter().filter(|(n, _)| matches(filter, n)).collect();
        group(ui, "special", !specials.is_empty());
        for (name, what) in specials {
            let on = current.as_deref() == Some(*name);
            if ui.selectable_label(on, format!("{name}   {what}")).clicked() {
                picked = Some(Some(name.to_string()));
            }
        }

        let strats: Vec<_> = catalog.stratagems.iter().filter(|(n, _)| matches(filter, n)).collect();
        group(ui, "stratagems", !strats.is_empty());
        for (name, code) in strats {
            let on = current.as_deref() == Some(name.as_str());
            if ui.selectable_label(on, format!("{name}   {}", arrows(code))).clicked() {
                picked = Some(Some(name.clone()));
            }
        }

        let macros: Vec<_> = catalog.macros.iter().filter(|n| matches(filter, n)).collect();
        group(ui, "macros", !macros.is_empty());
        for name in macros {
            let value = format!("macro:{name}");
            let on = current.as_deref() == Some(value.as_str());
            if ui.selectable_label(on, name).clicked() {
                picked = Some(Some(value));
            }
        }
    });
    if picked.is_some() {
        ui.close();
    }
    picked
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let save_shortcut = ctx.input_mut(|i| {
            i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::S))
        });

        egui::Panel::bottom("bar").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let save = ui.add(egui::Button::new(RichText::new("Save").strong()).min_size([90.0, 28.0].into()));
                if save.clicked() || save_shortcut {
                    self.save();
                }
                if ui.add_enabled(self.dirty(), egui::Button::new("Revert").min_size([80.0, 28.0].into())).clicked() {
                    self.current = self.saved.clone();
                    self.set_status("reverted to the saved config".into(), true);
                }
                if ui.add(egui::Button::new("Reload file").min_size([100.0, 28.0].into())).clicked() {
                    self.load();
                }
                if self.dirty() {
                    ui.colored_label(Color32::from_rgb(240, 180, 60), "● unsaved changes");
                }
            });
            ui.add_space(4.0);
            let colour = if self.status.ok { ui.visuals().weak_text_color() } else { Color32::from_rgb(230, 90, 90) };
            ui.label(RichText::new(&self.status.text).small().color(colour));
            let daemon = match &self.daemon {
                Some(s) => s.clone(),
                None => "hd2-macro is not running".to_string(),
            };
            ui.label(RichText::new(daemon).small().weak());
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(4.0);
            ui.heading("Keyboard keys");
            ui.label(RichText::new("Pick what each number key calls in. Save applies it to the running macro.").weak());
            ui.add_space(8.0);

            let mut changes: Vec<(usize, Option<String>)> = Vec::new();
            egui::Grid::new("slots").num_columns(3).spacing([16.0, 10.0]).show(ui, |ui| {
                for i in 0..SLOTS {
                    let changed = self.current[i] != self.saved[i];
                    let mut num = RichText::new(i.to_string()).monospace().size(22.0).strong();
                    if changed {
                        num = num.color(Color32::from_rgb(240, 180, 60));
                    }
                    ui.label(num);

                    let shown = self.label_for(&self.current[i]);
                    let open = egui::ComboBox::from_id_salt(("slot", i))
                        .width(300.0)
                        .selected_text(shown)
                        .show_ui(ui, |ui| menu(ui, &self.catalog, &self.current[i], &mut self.filters[i]));
                    match open.inner {
                        Some(Some(choice)) => {
                            self.filters[i].clear();
                            changes.push((i, choice));
                        }
                        Some(None) => {}
                        None => self.filters[i].clear(),
                    }

                    ui.label(RichText::new(match &self.current[i] {
                        Some(t) => self.code_for(t),
                        None => String::new(),
                    }).monospace().size(16.0));
                    ui.end_row();
                }
            });
            for (i, choice) in changes {
                self.current[i] = choice;
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("hd2-macro hotkeys")
            .with_app_id("hd2-macro-gui")
            .with_inner_size([540.0, 640.0])
            .with_min_inner_size([440.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "hd2-macro hotkeys",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}

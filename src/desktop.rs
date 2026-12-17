#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use modelbench::*;
use serde_json::Value;
use std::sync::mpsc::{channel, Receiver};
const NAME: &str = "ModelBench";
const BARS: [f32; 4] = [12., 20., 31., 23.];
const ACC: Color32 = Color32::from_rgb(255, 176, 101);
struct App {
    tools: Tools,
    report: Value,
    names: String,
    prompt: String,
    count: u32,
    status: String,
    source: String,
    rx: Option<Receiver<Result<Value, String>>>,
}
impl Default for App {
    fn default() -> Self {
        Self {
            tools: Tools::default(),
            report: parse(SAMPLE).unwrap(),
            names: String::new(),
            prompt: "Explain how a hash table handles collisions.".into(),
            count: 3,
            status: "Synthetic example   /   Enter installed Ollama model tags for a real run."
                .into(),
            source: "DEMO DATA".into(),
            rx: None,
        }
    }
}
impl App {
    fn load(&mut self, p: &Path) {
        if self.rx.is_some() {
            return;
        }
        match read(p).and_then(|s| parse(&s)) {
            Ok(r) => {
                self.report = r;
                self.tools.view.reset();
                self.tools.view.left = 0;
                self.tools.view.right = 1;
                self.source = "IMPORTED REPORT".into();
                self.status = "Report loaded".into()
            }
            Err(e) => self.status = e,
        }
    }
    fn poll(&mut self, ui: &mut Ui) {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(result) => {
                    self.rx = None;
                    match result {
                        Ok(r) => {
                            self.report = r;
                            self.tools.view.reset();
                            self.tools.view.left = 0;
                            self.tools.view.right = 1;
                            self.source = "LOCAL RUN".into();
                            self.status = "Benchmark complete".into()
                        }
                        Err(e) => self.status = e,
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.status = "Worker stopped".into()
                }
                _ => ui
                    .ctx()
                    .request_repaint_after(std::time::Duration::from_millis(200)),
            }
        }
    }
    fn draw(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            brand(ui, " /  OLLAMA");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, "Export JSON", true) {
                    save(
                        "benchmark.json",
                        &serde_json::to_string_pretty(&self.report).unwrap(),
                        &mut self.status,
                    )
                }
                if button(ui, "Load report", false) && self.rx.is_none() {
                    #[cfg(test)]
                    let picked = Some(std::path::PathBuf::from("examples/demo.json"));
                    #[cfg(not(test))]
                    let picked = rfd::FileDialog::new().pick_file();
                    if let Some(p) = picked {
                        self.load(&p)
                    }
                }
                sub(ui, &self.source);
            });
        });
        ui.add_space(14.);
        panel().show(ui,|ui|{
 ui.set_min_width(ui.available_width());sub(ui,"MODEL TAGS  /  COMMA SEPARATED                                             REPEATS");
 ui.horizontal(|ui|{
 ui.add(TextEdit::singleline(&mut self.names).desired_width(485.).hint_text("e.g. llama3.2:3b, qwen2.5:7b"));
 ui.add(DragValue::new(&mut self.count).range(1..=20));
 ui.label(" + 1 warm-up each");
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
 if button(ui,if self.rx.is_some(){"Running..."}else{"Run benchmark"},true)&&self.rx.is_none(){
 let(tx,rx)=channel();self.rx=Some(rx);let(n,p,c)=(self.names.clone(),self.prompt.clone(),self.count);
 self.status="Running on 127.0.0.1:11434   /   Previous results remain visible".into();
 std::thread::spawn(move||{let _=tx.send(bench(&n,&p,c));});
 }
 });
 });
 ui.horizontal(|ui|{sub(ui,"PROMPT");ui.add(TextEdit::singleline(&mut self.prompt).desired_width(ui.available_width()-8.));});
 });
        ui.add_space(6.);
        let mut all = series(&self.report).unwrap();
        all.sort_by(|a, b| median(&b.speed).total_cmp(&median(&a.speed)));
        let top = median(&all[0].speed);
        metrics(
            ui,
            [
                ("BEST MEDIAN", format!("{top:.1} tok/s")),
                ("MODELS", all.len().to_string()),
                (
                    "MEASURED RUNS",
                    all.iter().map(|s| s.speed.len()).sum::<usize>().to_string(),
                ),
            ],
        );
        ui.add_space(6.);
        panel().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            heading(ui, "Decode performance");
            let (header, _) =
                ui.allocate_exact_size(vec2(ui.available_width() - 8., 22.), Sense::hover());
            for (x, label) in [
                (0., "MODEL"),
                (0.24, "MEDIAN SPEED"),
                (0.71, "RANGE"),
                (0.9, "TOTAL TIME"),
            ] {
                text(
                    ui.painter(),
                    header.left_center() + vec2(header.width() * x, 0.),
                    label,
                    12.,
                    SOFT,
                );
            }
            ScrollArea::vertical().max_height(244.).show(ui, |ui| {
                for (i, s) in all.iter().enumerate() {
                    let (r, resp) = ui
                        .allocate_exact_size(vec2(ui.available_width() - 8., 51.), Sense::hover());
                    let p = ui.painter_at(r);
                    let a = r.left_center();
                    let w = r.width();
                    let rate = median(&s.speed);
                    let c = if i == 0 {
                        ACC
                    } else {
                        Color32::from_rgb(133, 163, 247)
                    };
                    text(
                        &ui.painter_at(Rect::from_min_size(r.min, vec2(w * 0.23, 51.))),
                        a,
                        &s.name,
                        16.,
                        WHITE,
                    );
                    let start = a + vec2(w * 0.24, -7.);
                    p.rect_filled(Rect::from_min_size(start, vec2(w * 0.31, 14.)), 4, BG);
                    p.rect_filled(
                        Rect::from_min_size(start, vec2(w * 0.31 * (rate / top) as f32, 14.)),
                        4,
                        c,
                    );
                    text(
                        &p,
                        a + vec2(w * 0.57, 0.),
                        format!("{rate:.1} tok/s"),
                        15.,
                        c,
                    );
                    let low = s.speed.iter().copied().fold(f64::INFINITY, f64::min);
                    let high = s.speed.iter().copied().fold(0., f64::max);
                    text(
                        &p,
                        a + vec2(w * 0.71, 0.),
                        format!("{low:.1} – {high:.1}"),
                        15.,
                        SOFT,
                    );
                    text(
                        &p,
                        a + vec2(w * 0.9, 0.),
                        format!("{:.2} s", median(&s.seconds)),
                        15.,
                        WHITE,
                    );
                    resp.on_hover_text(format!(
                        "{} · {} runs · {} generated tokens",
                        s.name,
                        s.speed.len(),
                        s.tokens
                    ));
                }
            });
        });
    }
}
use eframe::egui::*;
use std::path::Path;

const BG: Color32 = Color32::from_rgb(13, 14, 19);
const PANEL: Color32 = Color32::from_rgb(25, 26, 34);
const SOFT: Color32 = Color32::from_rgb(182, 174, 196);
const WHITE: Color32 = Color32::from_rgb(235, 241, 252);

fn button(ui: &mut Ui, name: &str, highlighted: bool) -> bool {
    ui.add(
        Button::new(
            RichText::new(name)
                .strong()
                .size(14.)
                .color(if highlighted { BG } else { WHITE }),
        )
        .fill(if highlighted {
            ACC
        } else {
            Color32::from_rgb(48, 44, 59)
        })
        .corner_radius(18)
        .min_size(vec2(94., 34.)),
    )
    .clicked()
}
fn text(p: &Painter, pt: Pos2, s: impl ToString, size: f32, color: Color32) {
    p.text(
        pt,
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(size),
        color,
    );
}
fn heading(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).size(19.).color(WHITE).strong());
}
fn sub(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).monospace().color(SOFT));
}
fn brand(ui: &mut Ui, tag: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
    for (i, h) in BARS.iter().enumerate() {
        let x = r.left() + i as f32 * 8.;
        let rect = Rect::from_center_size(pos2(x + 4., r.center().y), vec2(5., *h));
        ui.painter().rect_filled(rect, 3, ACC);
    }

    sub(ui, tag.trim_start_matches(" / "));
}
fn panel() -> Frame {
    Frame::new()
        .inner_margin(18)
        .fill(PANEL)
        .stroke(Stroke::new(1_f32, Color32::from_rgb(47, 48, 60)))
        .corner_radius(16)
}
fn metrics(ui: &mut Ui, data: [(&str, String); 3]) {
    ui.columns(3, |cols| {
        for (i, (title, value)) in data.into_iter().enumerate() {
            let ui = &mut cols[i];
            panel().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                sub(ui, title);
                ui.add_space(3.);
                ui.label(RichText::new(value).size(29.).strong().color(if i == 0 {
                    ACC
                } else {
                    WHITE
                }));
            });
        }
    });
}
fn save(name: &str, contents: &str, status: &mut String) {
    #[cfg(test)]
    let dest = Some(std::env::temp_dir().join(format!("modelbench-{}-{name}", std::process::id())));
    #[cfg(not(test))]
    let dest = rfd::FileDialog::new().set_file_name(name).save_file();
    if let Some(path) = dest {
        *status = match std::fs::write(&path, contents) {
            Ok(_) => format!("Saved {}", path.display()),
            Err(e) => e.to_string(),
        };
    }
}
fn read(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut s = String::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(8_388_609)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    if s.len() > 8_388_608 {
        return Err("File exceeds 8 MiB".into());
    }
    Ok(s)
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.screen(ctx)
    }
}
impl App {
    fn screen(&mut self, ctx: &Context) {
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
            self.load(&p)
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(18))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(10., 8.);
                ui.spacing_mut().button_padding = vec2(10., 6.);
                ui.spacing_mut().interact_size.y = 26.;
                self.poll(ui);
                banner(ui, &mut self.tools.page);
                ui.add_space(6.);
                ScrollArea::vertical()
                    .id_salt(("workspace", self.tools.page))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if self.tools.page == 3 {
                            board(
                                ui,
                                &series(&self.report).expect("validated report"),
                                &mut self.tools.view,
                                &mut self.status,
                            )
                        } else if self.tools.page == 0 {
                            self.draw(ui)
                        } else {
                            self.tools(ui)
                        }
                    });
                ui.add_space(6.);
                ui.colored_label(ACC, &self.status);
            });
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1160., 973.])
            .with_min_inner_size([980., 730.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        NAME,
        options,
        Box::new(|cc| {
            let mut v = Visuals::dark();
            v.override_text_color = Some(WHITE);
            v.selection.bg_fill = Color32::from_rgb(64, 61, 86);
            v.widgets.inactive.bg_fill = Color32::from_rgb(39, 40, 52);
            cc.egui_ctx.set_visuals(v);
            let mut a = App::default();
            a.tools.view.right = 1;
            if let Some(p) = std::env::args_os().nth(1) {
                match p.to_str() {
                    Some("--compare") => {
                        a.tools.page = 3;
                        a.tools.view.right = 1;
                    }
                    Some("--analysis") => a.tools.page = 1,
                    Some("--tools") => a.tools.page = 2,
                    _ => a.load(p.as_ref()),
                }
            }
            Ok(Box::new(a))
        }),
    )
}

include!("studio.rs");
#[cfg(test)]
mod journey;

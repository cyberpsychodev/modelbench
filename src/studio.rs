fn banner(ui: &mut Ui, page: &mut usize) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 166.), Sense::hover());
    let p = ui.painter_at(r);
    let sun = pos2(r.left() + r.width() * SUN, r.top() + 65.);
    let mut sky = Mesh::default();
    for j in 0..=12 {
        for i in 0..=80 {
            let pos = r.min + vec2(i as f32 * r.width() / 80., j as f32 * r.height() / 12.);
            let glow = (-((pos.x - sun.x) / 260.).powi(2) - ((pos.y - sun.y) / 140.).powi(2)).exp();
            let rgb = |v: u8, b: f32| (b + glow * v as f32 * 0.72) as u8;
            sky.colored_vertex(
                pos,
                Color32::from_rgb(rgb(ACC.r(), 27.), rgb(ACC.g(), 21.), rgb(ACC.b(), 42.)),
            );
            let k = j * 81 + i;
            if i > 0 && j > 0 {
                sky.add_triangle(k - 82, k - 81, k);
                sky.add_triangle(k - 82, k, k - 1);
            }
        }
    }
    p.add(Shape::mesh(sky));
    for i in 0..92 {
        let x = ((i * 317) % 997) as f32 / 997.;
        if x > 0.38 {
            p.circle_filled(
                r.min + vec2(x * r.width(), ((i * i * 13) % 113) as f32),
                if i % 5 == 0 { 1.4 } else { 0.7 },
                Color32::from_white_alpha(155),
            );
        }
    }
    for i in (1..=14).rev() {
        p.circle_filled(sun, 32. + i as f32 * 3., Color32::from_white_alpha(4));
    }
    p.circle_filled(sun, 32., Color32::from_rgb(255, 235, 214));
    p.circle_stroke(sun, 47., Stroke::new(1_f32, Color32::from_white_alpha(100)));
    for layer in 0..4 {
        let l = layer as f32;
        let mut m = Mesh::default();
        for i in 0..=400 {
            let t = i as f32 / 400.;
            let x = r.left() + r.width() * t;
            let f = t * 18. + l * 3. + SUN * 21.;
            let y = r.top()
                + 92.
                + l * 20.
                + (f.sin() * 17.
                    + (f * 2.4).cos() * 8.
                    + (f * 8.).sin() * 3.
                    + (f * 31.).sin() * 1.5)
                    * ((t - 0.32) * 6.).clamp(0., 1.);
            let lit = (1. - (t - SUN).abs() * 2.).max(0.) * (3. - l) / 6.;
            let c = Color32::from_rgb(
                19 + (lit * ACC.r() as f32) as u8,
                16 + (lit * ACC.g() as f32) as u8,
                28 + (lit * ACC.b() as f32) as u8,
            );
            m.colored_vertex(pos2(x, y.min(r.bottom())), c);
            m.colored_vertex(pos2(x, r.bottom()), BG);
            if i > 0 {
                let k = i * 2;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k, k + 1);
            }
        }
        p.add(Shape::mesh(m));
    }
    let origin = r.min + vec2(87., 0.);
    text(&p, origin + vec2(0., 28.), TAG, 13., ACC);
    text(&p, origin + vec2(0., 67.), NAME, 38., WHITE);
    text(&p, origin + vec2(0., 102.), INTRO, 15., WHITE);
    p.rect_filled(
        Rect::from_min_size(r.min + vec2(15., 12.), vec2(50., 142.)),
        24,
        Color32::from_black_alpha(85),
    );
    for (i, label) in TABS.iter().enumerate() {
        let c = r.min + vec2(40., 37. + 46. * i as f32);
        let resp = ui
            .interact(
                Rect::from_center_size(c, Vec2::splat(39.)),
                Id::new(("rail", i)),
                Sense::click(),
            )
            .on_hover_text(*label);
        if resp.clicked() {
            *page = i
        }
        let active = *page == i;
        if active || resp.hovered() {
            p.circle_filled(c, 18., if active { ACC } else { PANEL });
        }
        let color = if active { BG } else { WHITE };
        for j in 0..3 {
            let a = c + vec2(-7., j as f32 * 5. - 5.);
            match i {
                0 => {
                    p.line_segment(
                        [a, a + vec2(14. - j as f32 * 2., 0.)],
                        Stroke::new(2_f32, color),
                    );
                }
                1 => {
                    p.rect_filled(
                        Rect::from_min_size(
                            c + vec2(j as f32 * 6. - 7., -2. - j as f32 * 3.),
                            vec2(3., 9. + j as f32 * 3.),
                        ),
                        1,
                        color,
                    );
                }
                _ => {
                    p.line_segment([a, a + vec2(14., 0.)], Stroke::new(1_f32, color));
                    p.circle_filled(a + vec2(if j == 1 { 10. } else { 4. }, 0.), 2.5, color);
                }
            }
        }
        let width = 139.;
        let rect = Rect::from_min_size(
            origin + vec2(i as f32 * (width + 8.), 123.),
            vec2(width, 31.),
        );
        if ui
            .put(
                rect,
                Button::new(
                    RichText::new(*label)
                        .color(if active { BG } else { WHITE })
                        .strong(),
                )
                .fill(if active {
                    ACC
                } else {
                    Color32::from_rgb(49, 44, 62)
                })
                .corner_radius(16),
            )
            .clicked()
        {
            *page = i
        }
    }
}
const SUN: f32 = 0.69;
const TAG: &str = "OLLAMA    /    PERFORMANCE LAB";
const INTRO: &str = "Measure local inference, one run at a time.";
const TABS: [&str; 3] = ["Benchmark", "Run analytics", "Prompt lab"];
#[derive(Default)]
struct Tools {
    page: usize,
    query: String,
    min: f64,
    sort: usize,
    baseline: usize,
    custom: String,
}
impl App {
    fn tools(&mut self, ui: &mut Ui) {
        if self.tools.page == 2 {
            heading(ui, "Prompt presets");
            for (name,prompt) in [("Code","Write a Rust iterator that yields Fibonacci numbers. Include a unit test."),("Summarize","Summarize in one sentence: The cache reduced read latency but increased memory usage and eviction frequency."),("Reason","A train travels 60 km in 45 minutes. Explain its average speed in m/s."),("JSON","Return a JSON array of three cities with country and continent fields.") ]{
 if button(ui,name,false){self.prompt=prompt.into()}
 }
            ui.add(
                TextEdit::multiline(&mut self.prompt)
                    .desired_width(ui.available_width())
                    .desired_rows(4),
            );
            ui.label(format!(
                "{} characters   /   {} words",
                self.prompt.chars().count(),
                self.prompt.split_whitespace().count()
            ));
            ui.horizontal(|ui| {
                if button(ui, "Remember", true) {
                    self.tools.custom = self.prompt.clone()
                }
                if button(ui, "Recall", false) && !self.tools.custom.is_empty() {
                    self.prompt.clone_from(&self.tools.custom)
                }
                if button(ui, "Deduplicate tags", false) {
                    let mut seen = std::collections::HashSet::new();
                    self.names = self
                        .names
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty() && seen.insert(*s))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
                if button(ui, "Use report models", false) {
                    self.names = series(&self.report)
                        .unwrap()
                        .iter()
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            });
            ui.label(&self.names);
            return;
        }
        heading(ui, &format!("Run analytics    /    {}", self.source));
        let mut all = series(&self.report).unwrap();
        self.tools.baseline = self.tools.baseline.min(all.len() - 1);
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut self.tools.query).hint_text("Search models"));
            ui.add(
                DragValue::new(&mut self.tools.min)
                    .range(0.0..=1e6)
                    .prefix("Min tok/s "),
            );
            ComboBox::from_label("Baseline")
                .selected_text(&all[self.tools.baseline].name)
                .show_ui(ui, |ui| {
                    for (i, s) in all.iter().enumerate() {
                        ui.selectable_value(&mut self.tools.baseline, i, &s.name);
                    }
                });
        });
        let base = median(&all[self.tools.baseline].speed);
        ui.horizontal(|ui| {
            for (i, n) in ["Fastest", "Lowest latency", "Most stable"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.tools.sort, i, *n);
            }
        });
        let score = |s: &Series| match self.tools.sort {
            0 => -median(&s.speed),
            1 => percentile(&s.seconds),
            _ => variation(&s.speed),
        };
        all.sort_by(|a, b| score(a).total_cmp(&score(b)));
        let mut report =
            String::from("Model\tMean tok/s\tP95 time\tVariation\tTokens\tVs baseline\n");
        for s in all.iter().filter(|s| {
            s.name
                .to_lowercase()
                .contains(&self.tools.query.to_lowercase())
                && median(&s.speed) >= self.tools.min
        }) {
            report += &format!(
                "{}\t{:.2}\t{:.3} s\t{:.2}%\t{}\t{:.2}x\n",
                s.name,
                s.speed.iter().sum::<f64>() / s.speed.len() as f64,
                percentile(&s.seconds),
                variation(&s.speed),
                s.tokens,
                median(&s.speed) / base
            );
        }
        ui.horizontal(|ui| {
            if button(ui, "Export TSV", true) {
                save("metrics.tsv", &report, &mut self.status)
            }
            if button(ui, "Copy", false) {
                ui.ctx().copy_text(report.clone())
            }
        });
        ScrollArea::both().max_height(350.).show(ui, |ui| {
            Grid::new("metrics")
                .striped(true)
                .spacing([32., 16.])
                .show(ui, |ui| {
                    for (i, line) in report.lines().enumerate() {
                        for cell in line.split('\t') {
                            ui.colored_label(if i == 0 { ACC } else { WHITE }, cell);
                        }
                        ui.end_row();
                    }
                });
        });
    }
}

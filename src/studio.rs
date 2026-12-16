fn banner(ui: &mut Ui, page: &mut usize) {
    ui.horizontal(|ui| {
        let (logo, _) = ui.allocate_exact_size(vec2(29., 31.), Sense::hover());
        let p = ui.painter();
        for j in 0..3 {
            let start = logo.min + vec2(3. + 8. * j as f32, 21.);
            p.line_segment([start, start + vec2(6., -13.)], Stroke::new(4_f32, ACC));
        }
        ui.label(RichText::new(NAME).size(20.).strong());
        ui.add_space(24.);
        for (i, label) in TABS.iter().chain(["Compare"].iter()).enumerate() {
            let selected = i == *page;
            if ui
                .add(
                    Button::new(
                        RichText::new(*label)
                            .color(if selected { ACC } else { SOFT })
                            .strong(),
                    )
                    .fill(if selected {
                        ACC.gamma_multiply(0.14)
                    } else {
                        BG
                    })
                    .corner_radius(10)
                    .min_size(vec2(101., 32.)),
                )
                .clicked()
            {
                *page = i
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            sub(ui, "v0.2.1");
            ui.colored_label(ACC, "LOCAL");
        });
    });
    ui.add_space(4.);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 103.), Sense::hover());
    let p = ui.painter_at(r);
    p.rect_filled(r, 15, PANEL);
    for k in 0..42 {
        let f = k as f32 / 42.;
        let points = (0..=100)
            .map(|j| {
                let x = j as f32 / 100.;
                pos2(
                    r.right() - (1. - x) * r.width() * 0.52,
                    r.center().y
                        + (x * 7. + PHASE * 6. + f * 2.).sin() * 27.
                        + (f - 0.5) * 45.
                        + (x * 16. + f).sin() * 6.,
                )
            })
            .collect::<Vec<_>>();
        p.add(Shape::line(
            points,
            Stroke::new(1_f32, ACC.gamma_multiply(0.08 + 0.55 * f * f)),
        ));
    }
    for i in 0..100 {
        let x = r.right() - r.width() * 0.52 + i as f32;
        p.rect_filled(
            Rect::from_min_size(pos2(x, r.top()), vec2(1.2, r.height())),
            0,
            PANEL.gamma_multiply(1. - i as f32 / 100.),
        );
    }
    text(&p, r.min + vec2(24., 25.), TAG, 12., ACC);
    text(
        &p,
        r.min + vec2(24., 63.),
        if *page == 3 {
            "Compare side by side"
        } else {
            INTRO
        },
        25.,
        WHITE,
    );
}
const PHASE: f32 = 0.69;
const TAG: &str = "OLLAMA    /    PERFORMANCE LAB";
const INTRO: &str = "Measure local inference, one run at a time.";
const TABS: [&str; 3] = ["Benchmark", "Run analytics", "Prompt lab"];
#[derive(Default)]
struct Tools {
    view: compare::View,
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
fn board(ui: &mut Ui, data: &compare::Dataset, view: &mut compare::View, status: &mut String) {
    use compare::{display, report_rows, GROUPS};
    let names = compare::names(data);
    if names.is_empty() {
        ui.label("No entries");
        return;
    }
    view.left = view.left.min(names.len() - 1);
    view.right = view.right.min(names.len() - 1);
    let accent_b = Color32::from_rgb(157, 166, 255);
    let caption = |i: usize| format!("{}   {}", i + 1, names[i]);
    ui.horizontal(|ui| {
        for i in 0..2 {
            if i == 1 && button(ui, "Swap", false) {
                view.swap()
            }
            let index = if i == 0 {
                &mut view.left
            } else {
                &mut view.right
            };
            ui.colored_label(
                if i == 0 { ACC } else { accent_b },
                if i == 0 { "A" } else { "B" },
            );
            ComboBox::from_id_salt(("compare", i))
                .width(240.)
                .selected_text(caption(*index))
                .show_index(ui, index, names.len(), caption);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, "Clear filters", false) {
                view.reset()
            }
        });
    });
    let Ok(rows) = compare::compare(data, view.left, view.right) else {
        return;
    };
    ui.columns(3, |cols| {
        for (j, g) in GROUPS.iter().enumerate() {
            let active = view.group == *g;
            let ui = &mut cols[j];
            let (rect, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 74.), Sense::click());
            if resp.clicked() {
                view.group = if active { String::new() } else { g.to_string() }
            }
            let p = ui.painter_at(rect);
            p.rect_filled(
                rect,
                12,
                if resp.hovered() || active {
                    Color32::from_rgb(43, 43, 57)
                } else {
                    PANEL
                },
            );
            if active {
                p.rect_stroke(rect, 12, Stroke::new(1_f32, ACC), StrokeKind::Inside);
            }
            let section = &rows[j * 10..j * 10 + 10];
            let changed = section.iter().filter(|r| r.valid() && r.a != r.b).count();
            text(&p, rect.min + vec2(16., 24.), g, 17., WHITE);
            text(
                &p,
                rect.min + vec2(16., 50.),
                format!("{changed} of 10 differ"),
                13.,
                SOFT,
            );
            for (k, r) in section.iter().enumerate() {
                let y = if r.relative().is_finite() {
                    r.relative().clamp(-100., 100.) as f32 * 0.22
                } else {
                    0.
                };
                let pos = pos2(rect.right() - 92. + k as f32 * 8., rect.center().y);
                p.line_segment(
                    [pos, pos - vec2(0., if y == 0. { 2. } else { y })],
                    Stroke::new(
                        4_f32,
                        if y > 0. {
                            accent_b
                        } else if y < 0. {
                            ACC
                        } else {
                            SOFT
                        },
                    ),
                );
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.add(
            TextEdit::singleline(&mut view.query)
                .hint_text("Find metrics")
                .desired_width(130.),
        );
        ui.add(
            TextEdit::singleline(&mut view.omit)
                .hint_text("Exclude")
                .desired_width(100.),
        );
        ComboBox::from_id_salt("mode")
            .width(105.)
            .show_index(ui, &mut view.mode, 5, |i| {
                [
                    "All values",
                    "Changed",
                    "Increased",
                    "Decreased",
                    "Undefined",
                ][i]
            });
        ComboBox::from_id_salt("order")
            .width(110.)
            .show_index(ui, &mut view.order, 3, |i| {
                ["By group", "A to Z", "Largest %"][i]
            });
        ui.checkbox(&mut view.only, "Starred");
        ui.add(
            DragValue::new(&mut view.threshold)
                .range(0.0..=1e9)
                .prefix("Min ")
                .suffix("%"),
        );
        ui.add(DragValue::new(&mut view.limit).range(0..=30).prefix("Top "))
            .on_hover_text("0 shows all rows");
    });
    let rows = view.select(rows);
    ui.horizontal(|ui| {
        sub(ui, &format!("{} METRICS", rows.len()));
        let a = &names[view.left];
        let b = &names[view.right];
        if button(ui, "CSV", false) {
            save("comparison.csv", &report_rows(&rows, a, b, false), status)
        }
        if button(ui, "Markdown", false) {
            save("comparison.md", &report_rows(&rows, a, b, true), status)
        }
        if button(ui, "Copy table", true) {
            ui.ctx().copy_text(report_rows(&rows, a, b, true));
            *status = "Markdown table copied".into();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label("B minus A    /    relative to |A|");
        });
    });
    if rows.is_empty() {
        ui.label("No matches. Clear filters to show the full comparison.");
    }
    for r in rows {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 9, PANEL);
        let pos = |x: f32| pos2(rect.left() + rect.width() * x, rect.center().y);
        let star = ui.interact(
            Rect::from_center_size(pos(0.024), Vec2::splat(30.)),
            Id::new(("star", r.title)),
            Sense::click(),
        );
        if star.clicked() {
            view.star(r.title)
        }
        p.text(
            pos(0.024),
            Align2::CENTER_CENTER,
            if view.stars.iter().any(|s| s == r.title) {
                "★"
            } else {
                "☆"
            },
            FontId::proportional(19.),
            if star.hovered() { WHITE } else { ACC },
        );
        text(&p, pos(0.05), r.title, 14., WHITE);
        let max = r.a.abs().max(r.b.abs()).max(f64::MIN_POSITIVE);
        for (i, v, c) in [(0, r.a, ACC), (1, r.b, accent_b)] {
            let sign = if i == 0 { -1. } else { 1. };
            let origin = pos(0.605) + vec2(3. * sign, 0.);
            if v.is_finite() {
                p.rect_filled(
                    Rect::from_two_pos(
                        origin - vec2(0., 3.),
                        origin + vec2(sign * rect.width() * 0.092 * (v.abs() / max) as f32, 3.),
                    ),
                    3,
                    c,
                );
            }
            p.text(
                pos(0.605 + sign * 0.105),
                if i == 0 {
                    Align2::RIGHT_CENTER
                } else {
                    Align2::LEFT_CENTER
                },
                display(v),
                FontId::monospace(13.),
                c,
            );
        }
        p.text(
            pos(0.98),
            Align2::RIGHT_CENTER,
            format!("{}   /   {}%", display(r.delta()), display(r.relative())),
            FontId::monospace(13.),
            WHITE,
        );
    }
}
#[cfg(test)]
mod interaction {
    use super::*;
    #[test]
    fn click_category_and_reset() {
        let ctx = Context::default();
        let mut view = compare::View {
            right: 1,
            ..Default::default()
        };
        let data = compare::parse_series(SAMPLE).unwrap();

        let frame = |events: Vec<Event>, v: &mut compare::View| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 975.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    board(ui, &data, v, &mut String::new());
                });
            });
        };
        frame(vec![], &mut view);
        let pos = pos2(85., 71.);
        for expected in [compare::GROUPS[0], ""] {
            for pressed in [true, false] {
                frame(
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                    &mut view,
                )
            }
            assert_eq!(view.group, expected);
        }
    }
}

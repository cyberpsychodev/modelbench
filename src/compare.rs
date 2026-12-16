use super::*;
pub fn parse_series(text: &str) -> Result<Vec<Series>, String> {
    series(&parse(text)?)
}
pub const GROUPS: [&str; 3] = ["Decode", "Latency", "Stability"];
pub type Dataset = Vec<Series>;
pub fn names(data: &Dataset) -> Vec<String> {
    data.iter().map(|s| s.name.clone()).collect()
}
fn metrics(data: &Dataset, i: usize) -> Vec<(&'static str, &'static str, f64)> {
    let s = &data[i];
    let speed = &s.speed;
    let t = &s.seconds;
    let n = t.len() as f64;
    let sorted = |v: &[f64]| {
        let mut a = v.to_vec();
        a.sort_by(f64::total_cmp);
        a
    };
    let a = sorted(speed);
    let b = sorted(t);
    let mean = |v: &[f64]| v.iter().sum::<f64>() / n;
    let sd = |v: &[f64]| {
        let m = mean(v);
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n).sqrt()
    };
    let med = median(speed);
    let wall = t.iter().sum::<f64>();
    let last = a.len() - 1;
    let mad = median(&speed.iter().map(|x| (x - med).abs()).collect::<Vec<_>>());
    let q = |p: f64| a[(n * p).ceil() as usize - 1];
    let drift = |v: &[f64]| 100. * (v[last] / v[0] - 1.);
    let cov = speed
        .iter()
        .zip(t)
        .map(|(x, y)| (x - mean(speed)) * (y - mean(t)))
        .sum::<f64>()
        / n;
    let spread = sd(speed) * sd(t);

    vec![
        ("Decode", "Slowest tok per s", (a[0])),
        ("Decode", "Peak tok per s", (a[last])),
        ("Decode", "Speed spread", (a[last] - a[0])),
        ("Decode", "Population deviation tok per s", (sd(speed))),
        ("Decode", "Median absolute deviation", (mad)),
        ("Decode", "Interquartile range", (q(0.75) - q(0.25))),
        (
            "Decode",
            "Harmonic speed tok per s",
            (n / speed.iter().map(|x| 1. / x).sum::<f64>()),
        ),
        ("Decode", "Lower tail P10 tok per s", (q(0.10))),
        (
            "Decode",
            "Slow runs below 80% of median",
            (speed.iter().filter(|&&x| x < med * 0.8).count()) as f64,
        ),
        ("Decode", "Peak retention %", (100. * med / a[last])),
        ("Latency", "Mean wall seconds", (mean(t))),
        ("Latency", "Fastest wall seconds", (b[0])),
        ("Latency", "Slowest wall seconds", (b[last])),
        ("Latency", "Wall jitter seconds", (sd(t))),
        ("Latency", "Total serial seconds", (wall)),
        ("Latency", "Relative jitter %", (100. * sd(t) / mean(t))),
        ("Latency", "Tail to median ratio", (b[last] / median(t))),
        (
            "Latency",
            "Mean consecutive change seconds",
            (t.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (n - 1.)),
        ),
        (
            "Latency",
            "Wall seconds per 1k tokens",
            (wall * 1000. / s.tokens as f64),
        ),
        ("Latency", "Serial requests per minute", (60. / mean(t))),
        (
            "Stability",
            "End to end tok per s",
            (s.tokens as f64 / wall),
        ),
        ("Stability", "Tokens per run", (s.tokens as f64 / n)),
        ("Stability", "Speed drift first to last %", (drift(speed))),
        ("Stability", "Latency drift first to last %", (drift(t))),
        (
            "Stability",
            "Warm speed excluding first",
            (speed[1..].iter().sum::<f64>() / (n - 1.)),
        ),
        (
            "Stability",
            "First run overhead seconds",
            (t[0] - t[1..].iter().sum::<f64>() / (n - 1.)),
        ),
        ("Stability", "Speed vs latency correlation", (cov / spread)),
        (
            "Stability",
            "Speed standard error",
            (sd(speed) / (n - 1.).sqrt()),
        ),
        (
            "Stability",
            "Largest consecutive slowdown %",
            (speed
                .windows(2)
                .map(|w| 100. * (1. - w[1] / w[0]))
                .fold(0., f64::max)),
        ),
        (
            "Stability",
            "Best run number",
            (speed.iter().position(|&x| x == a[last]).unwrap() + 1) as f64,
        ),
    ]
}
pub fn compare(data: &Dataset, left: usize, right: usize) -> Result<Vec<Row>, String> {
    let len = data.len();
    if left >= len || right >= len {
        return Err("Entry index out of bounds".into());
    }
    Ok(metrics(data, left)
        .into_iter()
        .zip(metrics(data, right))
        .map(|((group, title, a), (_, _, b))| Row { group, title, a, b })
        .collect())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub group: &'static str,
    pub title: &'static str,
    pub a: f64,
    pub b: f64,
}
impl Row {
    pub fn delta(&self) -> f64 {
        self.b - self.a
    }
    pub fn relative(&self) -> f64 {
        self.delta() * 100. / self.a.abs()
    }
    pub fn valid(&self) -> bool {
        self.a.is_finite() && self.b.is_finite()
    }
}
pub fn display(x: f64) -> String {
    if !x.is_finite() {
        return "N/A".into();
    }
    if x == 0. {
        return "0".into();
    }
    if x.abs() < 0.0001 || x.abs() >= 1e8 {
        return format!("{x:.4e}");
    }
    format!("{x:.5}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}
#[derive(Default, Clone)]
pub struct View {
    pub left: usize,
    pub right: usize,
    pub query: String,
    pub omit: String,
    pub group: String,
    pub mode: usize,
    pub order: usize,
    pub threshold: f64,
    pub limit: usize,
    pub stars: Vec<String>,
    pub only: bool,
}
impl View {
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.left, &mut self.right)
    }
    pub fn star(&mut self, title: &str) {
        if self.stars.iter().any(|s| s == title) {
            self.stars.retain(|s| s != title)
        } else {
            self.stars.push(title.into())
        }
    }
    pub fn reset(&mut self) {
        *self = Self {
            left: self.left,
            right: self.right,
            stars: std::mem::take(&mut self.stars),
            ..Default::default()
        }
    }
    pub fn select(&self, mut rows: Vec<Row>) -> Vec<Row> {
        let q = self.query.to_lowercase();
        let omit = self.omit.to_lowercase();
        rows.retain(|r| {
            let label = r.title.to_lowercase();
            (self.group.is_empty() || self.group == r.group)
                && q.split_whitespace().all(|s| label.contains(s))
                && !omit.split_whitespace().any(|s| label.contains(s))
                && (!self.only || self.stars.iter().any(|s| s == r.title))
                && (self.threshold <= 0.
                    || r.relative().abs() >= self.threshold && r.relative().is_finite())
                && match self.mode {
                    1 => r.valid() && r.delta() != 0.,
                    2 => r.valid() && r.delta() > 0.,
                    3 => r.valid() && r.delta() < 0.,
                    4 => !r.valid(),
                    _ => true,
                }
        });
        match self.order {
            1 => rows.sort_by_key(|r| r.title),
            2 => rows.sort_by(|a, b| {
                let magnitude = |r: &Row| {
                    if r.relative().is_finite() {
                        r.relative().abs()
                    } else {
                        -1.
                    }
                };
                magnitude(b).total_cmp(&magnitude(a))
            }),
            _ => (),
        }
        if self.limit > 0 {
            rows.truncate(self.limit)
        }
        rows
    }
}
pub fn report_rows(rows: &[Row], left: &str, right: &str, markdown: bool) -> String {
    let clean = |s: &str| {
        let flat = s.replace(['\r', '\n', '\t'], " ");
        if markdown {
            flat.replace('\\', "\\\\")
                .replace('|', "\\|")
                .replace('<', "&lt;")
        } else {
            let prefix = if flat.trim_start().starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!("\"{prefix}{}\"", flat.replace('"', "\"\""))
        }
    };
    let a = clean(left);
    let b = clean(right);
    let mut out = if markdown {
        format!(
            "| Group | Metric | {a} | {b} | B - A | Change % |\n|---|---|---:|---:|---:|---:|\n"
        )
    } else {
        format!("Group,Metric,{a},{b},B - A,Change %\n")
    };
    for r in rows {
        let values = [
            clean(r.group),
            clean(r.title),
            display(r.a),
            display(r.b),
            display(r.delta()),
            display(r.relative()),
        ];
        if markdown {
            out.push_str(&format!("| {} |\n", values.join(" | ")))
        } else {
            out.push_str(&values.join(","));
            out.push('\n')
        }
    }
    out
}

pub fn from_file(
    input: &str,
    left: usize,
    right: usize,
    gate: Option<(usize, f64)>,
) -> Result<String, String> {
    let data = parse_series(input)?;
    let rows = compare(&data, left, right)?;
    if let Some((id, max)) = gate {
        let row = rows.get(id.wrapping_sub(1)).ok_or("Metric must be 1..30")?;
        if !row.b.is_finite() || !max.is_finite() || row.b > max {
            return Err(format!(
                "{} = {} exceeds ceiling or is undefined",
                row.title,
                display(row.b)
            ));
        }
    }
    let items = names(&data);
    Ok(report_rows(&rows, &items[left], &items[right], false))
}
pub fn cli() -> Result<bool, String> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--compare")) {
        return Ok(false);
    }
    let usage = "--compare FILE A B [METRIC MAX] (1-based)";
    let file = args.next().ok_or(usage)?;
    let args: Vec<_> = args.map(|s| s.to_string_lossy().into_owned()).collect();
    let idx = |s: &str| {
        s.parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .ok_or(usage)
    };
    let gate = match args.len() {
        2 => None,
        4 => Some((
            args[2].parse().map_err(|_| usage)?,
            args[3].parse().map_err(|_| usage)?,
        )),
        _ => return Err(usage.into()),
    };
    let input = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    print!(
        "{}",
        from_file(&input, idx(&args[0])?, idx(&args[1])?, gate)?
    );
    Ok(true)
}
#[cfg(test)]
mod checks {
    use super::*;
    const INPUT: &str = r#"{"models":[{"model":"A","runs":[{"eval_count":10,"eval_duration":1000000000,"total_duration":2000000000},{"eval_count":20,"eval_duration":1000000000,"total_duration":3000000000},{"eval_count":30,"eval_duration":1000000000,"total_duration":4000000000},{"eval_count":40,"eval_duration":1000000000,"total_duration":5000000000}]},{"model":"B","runs":[{"eval_count":11,"eval_duration":1000000000,"total_duration":2000000000},{"eval_count":21,"eval_duration":1000000000,"total_duration":3000000000},{"eval_count":31,"eval_duration":1000000000,"total_duration":4000000000},{"eval_count":41,"eval_duration":1000000000,"total_duration":5000000000}]}]}"#;
    fn pick(v: &View) -> Vec<&'static str> {
        v.select(vec![
            Row {
                group: "A",
                title: "Wall Speed",
                a: 4.,
                b: 5.,
            },
            Row {
                group: "A",
                title: "Cost",
                a: 1.,
                b: 1.,
            },
            Row {
                group: "B",
                title: "Loss",
                a: 2.,
                b: 1.,
            },
            Row {
                group: "B",
                title: "Idle",
                a: f64::NAN,
                b: 1.,
            },
        ])
        .iter()
        .map(|r| r.title)
        .collect()
    }
    #[test]
    fn check_1_slowest_tok_per_s() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[0].a;
        assert!((x - (10_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_2_peak_tok_per_s() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[1].a;
        assert!((x - (40_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_3_speed_spread() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[2].a;
        assert!((x - (30_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_4_population_deviation_tok_per_s() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[3].a;
        assert!((x - (11.180339887499_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_5_median_absolute_deviation() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[4].a;
        assert!((x - (10_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_6_interquartile_range() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[5].a;
        assert!((x - (20_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_7_harmonic_speed_tok_per_s() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[6].a;
        assert!((x - (19.2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_8_lower_tail_p10_tok_per_s() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[7].a;
        assert!((x - (10_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_9_slow_runs_below_80_of_median() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[8].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_10_peak_retention() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[9].a;
        assert!((x - (62.5_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_11_mean_wall_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[10].a;
        assert!((x - (3.5_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_12_fastest_wall_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[11].a;
        assert!((x - (2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_13_slowest_wall_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[12].a;
        assert!((x - (5_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_14_wall_jitter_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[13].a;
        assert!((x - (1.11803398875_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_15_total_serial_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[14].a;
        assert!((x - (14_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_16_relative_jitter() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[15].a;
        assert!((x - (31.94382825_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_17_tail_to_median_ratio() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[16].a;
        assert!((x - (1.42857142857_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_18_mean_consecutive_change_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[17].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_19_wall_seconds_per_1k_tokens() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[18].a;
        assert!((x - (140_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_20_serial_requests_per_minute() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[19].a;
        assert!((x - (17.142857142857_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_21_end_to_end_tok_per_s() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[20].a;
        assert!((x - (7.142857142857_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_22_tokens_per_run() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[21].a;
        assert!((x - (25_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_23_speed_drift_first_to_last() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[22].a;
        assert!((x - (300_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_24_latency_drift_first_to_last() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[23].a;
        assert!((x - (150_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_25_warm_speed_excluding_first() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[24].a;
        assert!((x - (30_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_26_first_run_overhead_seconds() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[25].a;
        assert!((x - (-2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_27_speed_vs_latency_correlation() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[26].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_28_speed_standard_error() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[27].a;
        assert!((x - (6.45497224368_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_29_largest_consecutive_slowdown() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[28].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_30_best_run_number() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        let x = rows[29].a;
        assert!((x - (4_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_31_compare_two_entries() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        assert_eq!(rows.len(), 30);
        assert_ne!(rows[0].a.to_bits(), rows[0].b.to_bits());
        Ok(())
    }
    #[test]
    fn check_32_swap_baseline_and_candidate() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.swap();
        assert_eq!((v.left, v.right), (1, 0));
        Ok(())
    }
    #[test]
    fn check_33_multi_word_search() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.query = "WALL speed".into();
        assert_eq!(pick(&v), ["Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_34_exclude_multiple_keywords() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.omit = "wall loss".into();
        assert_eq!(pick(&v), ["Cost", "Idle"]);
        Ok(())
    }
    #[test]
    fn check_35_category_isolation() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.group = "B".into();
        assert_eq!(pick(&v), ["Loss", "Idle"]);
        Ok(())
    }
    #[test]
    fn check_36_differences_only() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 1;
        assert_eq!(pick(&v), ["Wall Speed", "Loss"]);
        Ok(())
    }
    #[test]
    fn check_37_increase_detection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 2;
        assert_eq!(pick(&v), ["Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_38_decrease_detection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 3;
        assert_eq!(pick(&v), ["Loss"]);
        Ok(())
    }
    #[test]
    fn check_39_undefined_input_audit() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 4;
        assert_eq!(pick(&v), ["Idle"]);
        Ok(())
    }
    #[test]
    fn check_40_minimum_relative_change() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.threshold = 40.;
        assert_eq!(pick(&v), ["Loss"]);
        Ok(())
    }
    #[test]
    fn check_41_alphabetic_index() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.order = 1;
        assert_eq!(pick(&v), ["Cost", "Idle", "Loss", "Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_42_rank_by_absolute_relative_change() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.order = 2;
        assert_eq!(pick(&v)[0], "Loss");
        Ok(())
    }
    #[test]
    fn check_43_top_n_report() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.limit = 2;
        assert_eq!(pick(&v), ["Wall Speed", "Cost"]);
        Ok(())
    }
    #[test]
    fn check_44_metric_bookmarks() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Idle");
        assert_eq!(v.stars.len(), 1);
        v.star("Idle");
        assert!(v.stars.is_empty());
        Ok(())
    }
    #[test]
    fn check_45_focus_on_bookmarked_measures() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Cost");
        v.only = true;
        assert_eq!(pick(&v), ["Cost"]);
        Ok(())
    }
    #[test]
    fn check_46_reset_filters_preserving_selection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Cost");
        v.mode = 1;
        v.limit = 1;
        v.reset();
        assert_eq!((pick(&v).len(), v.right, v.stars.len()), (4, 1, 1));
        Ok(())
    }
    #[test]
    fn check_47_csv_report_with_escaped_names() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        assert!(report_rows(&rows, "=x", "a,b", false).contains("\"'=x\",\"a,b\""));
        Ok(())
    }
    #[test]
    fn check_48_markdown_comparison_table() -> Result<(), String> {
        let rows = compare(&parse_series(INPUT)?, 0, 1)?;

        assert!(report_rows(&rows, "a|b", "c", true).contains("a\\|b"));
        Ok(())
    }
    #[test]
    fn check_49_cli_file_comparison() -> Result<(), String> {
        assert_eq!(from_file(INPUT, 0, 1, None)?.lines().count(), 31);
        Ok(())
    }
    #[test]
    fn check_50_ci_absolute_ceiling_by_metric_number() -> Result<(), String> {
        assert!(from_file(INPUT, 0, 1, Some((1, -1.))).is_err());
        assert!(from_file(INPUT, 0, 1, Some((1, 1e9))).is_ok());
        Ok(())
    }
    #[test]
    fn invalid_selection() {
        assert!(compare(&parse_series(INPUT).unwrap(), usize::MAX, 0).is_err());
        assert!(from_file("", 0, 1, None).is_err());
    }
}
#[cfg(test)]
#[test]
fn boundary_case() {
    let data = vec![Series {
        name: "one".into(),
        speed: vec![1.],
        seconds: vec![1.],
        tokens: 1,
    }];
    let rows = compare(&data, 0, 0).unwrap();
    assert_eq!(display(rows[24].a), "N/A");
    assert_eq!(display(rows[26].a), "N/A");
}

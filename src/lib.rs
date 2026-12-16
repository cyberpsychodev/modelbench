use serde_json::{json, Value};
use std::time::Duration;

pub const SAMPLE: &str = include_str!("../examples/demo.json");
pub fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.is_empty() {
        0.
    } else if v.len() % 2 == 1 {
        v[m]
    } else {
        (v[m] + v[m - 1]) / 2.
    }
}
pub struct Series {
    pub name: String,
    pub speed: Vec<f64>,
    pub seconds: Vec<f64>,
    pub tokens: u64,
}
pub fn series(report: &Value) -> Result<Vec<Series>, String> {
    let mut results = Vec::new();
    for group in report["models"].as_array().ok_or("Expected models")? {
        let mut s = Series {
            name: group["model"].as_str().ok_or("Missing model")?.into(),
            speed: vec![],
            seconds: vec![],
            tokens: 0,
        };
        for row in group["runs"].as_array().ok_or("Expected runs")? {
            let positive = |k: &str| {
                row[k]
                    .as_u64()
                    .filter(|x| *x > 0)
                    .ok_or_else(|| format!("Invalid {k} for {}", s.name))
            };
            let n = positive("eval_count")?;
            let ns = positive("eval_duration")?;
            s.speed.push(n as f64 * 1e9 / ns as f64);
            s.seconds.push(positive("total_duration")? as f64 / 1e9);
            s.tokens = s.tokens.checked_add(n).ok_or("Token overflow")?;
        }
        if s.speed.is_empty() {
            return Err("No measured runs".into());
        }
        results.push(s)
    }
    if results.is_empty() {
        return Err("No models".into());
    }
    Ok(results)
}
pub fn bench(names: &str, prompt: &str, repeats: u32) -> Result<Value, String> {
    run_at(
        "http://127.0.0.1:11434/api/generate",
        names,
        prompt,
        repeats,
    )
}
fn run_at(endpoint: &str, names: &str, prompt: &str, repeats: u32) -> Result<Value, String> {
    let names: Vec<_> = names
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if !(1..=6).contains(&names.len()) || !(1..=20).contains(&repeats) || prompt.trim().is_empty() {
        return Err("Provide 1–6 models, a prompt and 1–20 repeats".into());
    }
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(180))
        .build();
    let mut groups = vec![];
    for model in names {
        let body=json!({"model":model,"prompt":prompt,"stream":false,"options":{"temperature":0,"seed":42,"num_predict":128}}).to_string();
        let mut runs = vec![];
        for i in 0..=repeats {
            let response = agent
                .post(endpoint)
                .set("Content-Type", "application/json")
                .send_string(&body)
                .map_err(|e| format!("{model}: {e}"))?;
            let v: Value =
                serde_json::from_str(&response.into_string().map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            if v["done"] != true {
                return Err(format!("Incomplete response for {model}"));
            }
            if i > 0 {
                runs.push(json!({"eval_count":v["eval_count"],"eval_duration":v["eval_duration"],"total_duration":v["total_duration"]}))
            }
        }
        groups.push(json!({"model":model,"runs":runs}));
    }
    let report =
        json!({"models":groups,"warmups_per_model":1,"seed":42,"num_predict":128,"temperature":0});
    series(&report)?;
    Ok(report)
}
pub fn parse(s: &str) -> Result<Value, String> {
    let v = serde_json::from_str(s).map_err(|e| e.to_string())?;
    series(&v)?;
    Ok(v)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excludes_warmup_and_prompt() {
        use std::io::{BufRead, BufReader, Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/generate", server.local_addr().unwrap());
        let worker = std::thread::spawn(move || {
            for n in [1, 80, 120] {
                let (mut stream, _) = server.accept().unwrap();
                let mut reader = BufReader::new(&stream);
                let mut len = 0;
                for line in reader.by_ref().lines() {
                    let l = line.unwrap().to_lowercase();
                    if l.is_empty() {
                        break;
                    }
                    if let Some(size) = l.strip_prefix("content-length:") {
                        len = size.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; len];
                reader.read_exact(&mut body).unwrap();
                assert_eq!(
                    serde_json::from_slice::<Value>(&body).unwrap()["stream"],
                    false
                );
                let payload=json!({"done":true,"eval_count":n,"eval_duration":1000000000,"total_duration":1200000000}).to_string();
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
                    payload.len(),
                    payload
                )
                .unwrap();
            }
        });
        let report = run_at(&url, "test", "private prompt", 2).unwrap();
        worker.join().unwrap();
        assert_eq!(series(&report).unwrap()[0].speed, vec![80., 120.]);
        assert!(!report.to_string().contains("private prompt"));
    }
    #[test]
    fn medians() {
        assert_eq!(median(&[4., 1., 2., 3.]), 2.5);
        assert_eq!(median(&[4., 3., 1.]), 3.)
    }
    #[test]
    fn nanos() {
        let v = parse(SAMPLE).unwrap();
        assert_eq!(series(&v).unwrap()[0].speed[0], 64.)
    }
    #[test]
    fn invalid() {
        assert!(parse("{}").is_err());
        assert!(parse(&SAMPLE.replace("2000000000", "0")).is_err());
        assert!(bench("", "", 0).is_err())
    }
}
pub fn percentile(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.;
    }
    let mut data = values.to_vec();
    data.sort_by(f64::total_cmp);
    data[(95 * data.len()).div_ceil(100) - 1]
}
pub fn variation(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    if values.is_empty() || mean == 0. {
        return 0.;
    }
    100. * (values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt() / mean
}
#[test]
fn distribution() {
    assert_eq!(percentile(&[4., 1., 3.]), 4.);
    assert_eq!(variation(&[1., 3.]), 50.);
}
pub mod compare;

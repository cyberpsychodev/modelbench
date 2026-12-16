fn main() -> Result<(), String> {
    if modelbench::compare::cli()? {
        return Ok(());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut data = match args.as_slice() {
        [] => modelbench::parse(modelbench::SAMPLE)?,
        [file] => modelbench::parse(&std::fs::read_to_string(file).map_err(|e| e.to_string())?)?,
        [names, prompt, count] => modelbench::bench(
            names,
            prompt,
            count.parse().map_err(|_| "Expected repeat count")?,
        )?,
        _ => return Err("Usage: modelbench-cli [report.json | models prompt repeats]".into()),
    };
    let all = modelbench::series(&data)?;
    for (i, s) in all.iter().enumerate() {
        data["models"][i]["median_tokens_per_second"] = modelbench::median(&s.speed).into();
    }
    println!("{}", serde_json::to_string_pretty(&data).unwrap());
    Ok(())
}

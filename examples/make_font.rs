use inkcommons_cursive::font::{build, FontParams};
use std::time::Instant;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut settings = Vec::new();
    let mut out = "ink.ttf".to_owned();
    let mut p = FontParams::default();
    while let Some(key) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("Missing value for {key}"))?;
        match key.as_str() {
            "--preset" => p = FontParams::preset(&value)?,
            "--out" => out = value,
            _ => settings.push((
                key.strip_prefix("--")
                    .ok_or("Expected --option")?
                    .replace('-', "_"),
                value,
            )),
        }
    }
    // Reproducible builds: SOURCE_DATE_EPOCH sets the head dates unless
    // --created or --modified is given.
    if let Ok(epoch) = std::env::var("SOURCE_DATE_EPOCH") {
        p.set("created", &epoch)
            .map_err(|e| format!("SOURCE_DATE_EPOCH: {e}"))?
    }
    for (key, value) in settings {
        p.set(&key, &value).map_err(|e| format!("{key}: {e}"))?
    }
    let start = Instant::now();
    let bytes = build(&p)?;
    eprintln!("{out} ({} bytes, {:.1?})", bytes.len(), start.elapsed());
    std::fs::write(out, bytes).map_err(|e| e.to_string())
}

use anyhow::{bail, ensure, Context, Result};
use std::{env, fs, path::Path};
use svb_rs::{decode, MAX_FILE};
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if matches!(
        args.first().map(String::as_str),
        Some("--help" | "-h") | None
    ) {
        println!("svb-rs info FILE.svb | render FILE.svb OUTPUT.png [SIZE] | check DIRECTORY");
        return Ok(());
    }
    let Some((cmd, rest)) = args.split_first() else {
        bail!("Usage: svb-rs info file.svb | render file.svb output.png [size] | check folder")
    };
    if cmd == "check" && rest.len() == 1 {
        let mut n = 0;
        check(Path::new(&rest[0]), &mut n)?;
        ensure!(n > 0, "no SVB files");
        println!("{n} SVB files decoded");
        return Ok(());
    }
    let file = rest.first().context("missing file")?;
    ensure!(
        fs::metadata(file)?.len() <= MAX_FILE as u64,
        "file too large"
    );
    let scene = decode(&fs::read(file)?).with_context(|| file.clone())?;
    match cmd.as_str() {
        "info" => println!(
            "{}",
            serde_json::to_string_pretty(
                &serde_json::json!({"title":scene.title,"description":scene.description,"width":scene.width,"height":scene.height,"layers":scene.layer_count(),"generator":scene.generator})
            )?
        ),
        "render" if (2..=3).contains(&rest.len()) => {
            let side = rest.get(2).map(|s| s.parse()).transpose()?.unwrap_or(1000);
            let png = scene.render(side)?.encode_png()?;
            use std::io::Write;
            fs::File::create_new(&rest[1])?.write_all(&png)?;
        }
        _ => {
            bail!("Usage: svb-rs info file.svb | render file.svb output.png [size] | check folder")
        }
    }
    Ok(())
}
fn check(dir: &Path, n: &mut usize) -> Result<()> {
    for f in fs::read_dir(dir)? {
        let f = f?;
        let p = f.path();
        let t = f.file_type()?;
        if t.is_dir() {
            check(&p, n)?
        }
        if t.is_file() && p.extension().is_some_and(|v| v == "svb") {
            ensure!(f.metadata()?.len() <= MAX_FILE as u64, "file too large");
            decode(&fs::read(&p)?).with_context(|| p.display().to_string())?;
            *n += 1
        }
    }
    Ok(())
}

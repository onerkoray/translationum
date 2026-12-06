use std::{
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use clap::Parser;
use flate2::read::MultiGzDecoder;
use tg_works::crosswalk::{Bridge, Side, join};

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Join BnF and DNB translations of the same work through a shared person key"
)]
struct Args {
    /// BnF observation exports (UNIMARC); `.gz` allowed.
    #[arg(long, required = true, num_args = 1..)]
    bnf: Vec<PathBuf>,
    /// BnF author authority → person key [→ ISNI], tab-separated.
    #[arg(long)]
    bnf_bridge: PathBuf,
    /// DNB observation exports (MARC 21); `.gz` allowed. The uniform title
    /// (240/130) stands in for the original title, as the DNB records it.
    #[arg(long, required = true, num_args = 1..)]
    dnb: Vec<PathBuf>,
    /// GND person → person key [→ ISNI], tab-separated, keyed like the
    /// records' `$0`, e.g. `(DE-588)118623761`.
    #[arg(long)]
    dnb_bridge: PathBuf,
    /// Write joined works as JSON Lines.
    #[arg(long)]
    works: Option<PathBuf>,
    /// Write metrics JSON (stdout otherwise).
    #[arg(long)]
    metrics: Option<PathBuf>,
}

fn open(path: &Path) -> Result<Box<dyn BufRead>> {
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    Ok(if path.extension().is_some_and(|e| e == "gz") {
        Box::new(BufReader::new(MultiGzDecoder::new(file)))
    } else {
        Box::new(BufReader::new(file))
    })
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut bnf = Vec::new();
    for path in &args.bnf {
        tg_works::read(open(path)?, &mut bnf)
            .with_context(|| format!("read {}", path.display()))?;
    }
    let mut dnb = Vec::new();
    for path in &args.dnb {
        tg_works::read(open(path)?, &mut dnb)
            .with_context(|| format!("read {}", path.display()))?;
    }
    for t in &mut dnb {
        if t.original_title.is_none() {
            t.original_title = t.uniform_title.clone();
        }
    }
    let bnf_bridge = Bridge::read(open(&args.bnf_bridge)?)?;
    let dnb_bridge = Bridge::read(open(&args.dnb_bridge)?)?;
    let (works, metrics) = join(
        &Side {
            name: "bnf",
            translations: &bnf,
            bridge: &bnf_bridge,
        },
        &Side {
            name: "dnb",
            translations: &dnb,
            bridge: &dnb_bridge,
        },
    );
    if let Some(path) = &args.works {
        let mut out = BufWriter::new(File::create(path)?);
        for work in &works {
            serde_json::to_writer(&mut out, work)?;
            writeln!(out)?;
        }
        out.flush()?;
    }
    let mut out: Box<dyn Write> = match &args.metrics {
        Some(path) => Box::new(BufWriter::new(File::create(path)?)),
        None => Box::new(std::io::stdout().lock()),
    };
    serde_json::to_writer_pretty(&mut out, &metrics)?;
    writeln!(out)?;
    Ok(())
}

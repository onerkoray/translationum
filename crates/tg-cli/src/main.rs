use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use flate2::read::MultiGzDecoder;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tg_marc::{Format, Profile, RecordEvidence};

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Measure field coverage in a bibliographic MARC XML sample or dump"
)]
struct Args {
    #[arg(value_enum, long)]
    format: InputFormat,
    #[arg(long)]
    source: String,
    /// Exact URL or query used to acquire the input.
    #[arg(long)]
    source_url: Option<String>,
    /// Date the bytes were retrieved (YYYY-MM-DD).
    #[arg(long)]
    retrieved_on: Option<String>,
    /// Emit record evidence as JSON Lines, followed by the provenance manifest.
    #[arg(long)]
    observations: bool,
    /// MARC XML or gzip-compressed MARC XML.
    input: PathBuf,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum InputFormat {
    Marc21,
    Unimarc,
}

#[derive(Serialize)]
struct Report<'a> {
    schema: &'static str,
    source: &'a str,
    source_url: Option<&'a str>,
    retrieved_on: Option<&'a str>,
    format: Format,
    input_sha256: String,
    coverage: Profile,
}

#[derive(Serialize)]
struct RecordLine<'a> {
    source: &'a str,
    #[serde(flatten)]
    evidence: RecordEvidence<'a>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ObservationLine<'a> {
    Record(RecordLine<'a>),
    Manifest(Report<'a>),
}

fn write_line(output: &mut impl Write, value: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *output, value)?;
    writeln!(output)?;
    Ok(())
}

struct DigestReader<R> {
    inner: R,
    hash: Sha256,
}

impl<R: Read> Read for DigestReader<R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(bytes)?;
        self.hash.update(&bytes[..n]);
        Ok(n)
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input =
        File::open(&args.input).with_context(|| format!("open {}", args.input.display()))?;
    let mut buffered = BufReader::new(input);
    let gzip = buffered.fill_buf()?.starts_with(&[0x1f, 0x8b]);
    let mut input = DigestReader {
        inner: buffered,
        hash: Sha256::new(),
    };
    let format = match args.format {
        InputFormat::Marc21 => Format::Marc21,
        InputFormat::Unimarc => Format::Unimarc,
    };
    let mut stdout = BufWriter::new(io::stdout().lock());
    let mut xml: Box<dyn BufRead> = if gzip {
        Box::new(BufReader::new(MultiGzDecoder::new(&mut input)))
    } else {
        Box::new(BufReader::new(&mut input))
    };
    let coverage = if args.observations {
        tg_marc::extract(&mut xml, format, |evidence| {
            write_line(
                &mut stdout,
                &ObservationLine::Record(RecordLine {
                    source: &args.source,
                    evidence,
                }),
            )
        })
    } else {
        tg_marc::profile(&mut xml, format)
    }?;
    drop(xml);
    let report = Report {
        schema: if args.observations {
            "translationum.observations/1"
        } else {
            "translationum.coverage/1"
        },
        source: &args.source,
        source_url: args.source_url.as_deref(),
        retrieved_on: args.retrieved_on.as_deref(),
        format,
        input_sha256: format!("{:x}", input.hash.finalize()),
        coverage,
    };
    if args.observations {
        write_line(&mut stdout, &ObservationLine::Manifest(report))?;
    } else {
        serde_json::to_writer_pretty(&mut stdout, &report)?;
        writeln!(stdout)?;
    }
    stdout.flush()?;
    Ok(())
}

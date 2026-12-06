use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use flate2::read::MultiGzDecoder;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tg_marc::{Format, Profile, RecordEvidence, Syntax};

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Measure field coverage and translation distributions in a MARC sample or bulk dump"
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
    /// With --observations, emit only translation candidates (the manifest
    /// still counts every record).
    #[arg(long, requires = "observations")]
    candidates_only: bool,
    /// Fail unless the input's SHA-256 equals this (e.g. the publisher's
    /// published checksum).
    #[arg(long)]
    expect_sha256: Option<String>,
    /// Stop after this many bibliographic records (profile only; the
    /// SHA-256 then covers only the bytes read and is not reported as the
    /// file's checksum).
    #[arg(long, conflicts_with_all = ["observations", "expect_sha256"])]
    limit: Option<u64>,
    /// MARC XML or ISO 2709 (`.mrc`), optionally gzip-compressed; `-` reads
    /// standard input.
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
    syntax: Syntax,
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
    Manifest(Box<Report<'a>>),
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
    let raw: Box<dyn Read> = if args.input.as_os_str() == "-" {
        Box::new(io::stdin().lock())
    } else {
        Box::new(File::open(&args.input).with_context(|| format!("open {}", args.input.display()))?)
    };
    let mut buffered = BufReader::with_capacity(1 << 20, raw);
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
    let mut records: Box<dyn BufRead> = if gzip {
        Box::new(BufReader::with_capacity(
            1 << 20,
            MultiGzDecoder::new(&mut input),
        ))
    } else {
        Box::new(BufReader::with_capacity(1 << 20, &mut input))
    };
    let syntax = Syntax::sniff(records.fill_buf()?);
    let coverage = if args.observations {
        tg_marc::extract_syntax(&mut records, format, syntax, |evidence| {
            if args.candidates_only && !evidence.translation_candidate {
                return Ok(());
            }
            write_line(
                &mut stdout,
                &ObservationLine::Record(RecordLine {
                    source: &args.source,
                    evidence,
                }),
            )
        })
    } else {
        tg_marc::profile_limited(&mut records, format, syntax, args.limit)
    }?;
    drop(records);
    let input_sha256 = if args.limit.is_some() {
        "partial (--limit)".to_owned()
    } else {
        // Hash any trailing bytes the parser did not need (gzip padding).
        io::copy(&mut input, &mut io::sink())?;
        hex(&input.hash.finalize())
    };
    if let Some(expected) = &args.expect_sha256 {
        anyhow::ensure!(
            expected.eq_ignore_ascii_case(&input_sha256),
            "input SHA-256 {input_sha256} does not match the expected {expected}"
        );
    }
    let report = Report {
        schema: if args.observations {
            "translationum.observations/1"
        } else {
            "translationum.coverage/2"
        },
        source: &args.source,
        source_url: args.source_url.as_deref(),
        retrieved_on: args.retrieved_on.as_deref(),
        format,
        syntax,
        input_sha256,
        coverage,
    };
    if args.observations {
        write_line(&mut stdout, &ObservationLine::Manifest(Box::new(report)))?;
    } else {
        serde_json::to_writer_pretty(&mut stdout, &report)?;
        writeln!(stdout)?;
    }
    stdout.flush()?;
    Ok(())
}

/// Lowercase hex of a digest.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

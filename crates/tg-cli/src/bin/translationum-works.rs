use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Write},
    path::PathBuf,
};

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Cluster translation records into works and score the clustering"
)]
struct Args {
    /// Complete observation exports (translationum --observations), one per
    /// source file; `--candidates-only` exports are fine.
    #[arg(required = true)]
    inputs: Vec<PathBuf>,
    /// Write the primary-rule works as JSON Lines here.
    #[arg(long)]
    works: Option<PathBuf>,
    /// Write metrics JSON here instead of stdout.
    #[arg(long)]
    metrics: Option<PathBuf>,
    /// Author authority IDs whose works go into the review directory.
    #[arg(long = "review-creator")]
    review_creators: Vec<String>,
    /// Directory for per-author review listings (Markdown).
    #[arg(long, requires = "review_creators")]
    review_dir: Option<PathBuf>,
    /// Write every cluster that the candidate rule (romanisation folding and
    /// unmarked leading articles) creates beyond the published rule (Markdown).
    #[arg(long)]
    candidate_review: Option<PathBuf>,
    /// How many of the largest splits and merges to list in the metrics.
    #[arg(long, default_value_t = 25)]
    disagreements: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut translations = Vec::new();
    for path in &args.inputs {
        let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
        tg_works::read(BufReader::new(file), &mut translations)
            .with_context(|| format!("read {}", path.display()))?;
    }
    let works = tg_works::cluster(&translations, tg_works::PRIMARY);
    if let Some(path) = &args.works {
        let mut out = BufWriter::new(File::create(path)?);
        for work in &works {
            serde_json::to_writer(&mut out, work)?;
            writeln!(out)?;
        }
        out.flush()?;
    }
    if let Some(dir) = &args.review_dir {
        fs::create_dir_all(dir)?;
        let wanted: BTreeSet<_> = args.review_creators.iter().collect();
        for creator in wanted {
            let path = dir.join(format!("{creator}.md"));
            fs::write(&path, review(creator, &works))
                .with_context(|| format!("write {}", path.display()))?;
        }
    }
    if let Some(path) = &args.candidate_review {
        let merges = tg_works::rule_merges(
            &translations,
            tg_works::PRIMARY,
            tg_works::Rule::CandidateFullTitle,
        );
        let mut s = format!(
            "# Candidate rule: merged titles\n\n{} clusters join titles that the published rule keeps apart, \
             by romanisation folding (non-Latin originals) or by dropping an unmarked leading article. \
             A reviewer marks each **ok** (one original) or **wrong**.\n\n\
             | # | Key (author \\| language \\| title key) | Catalogued titles (records) | Verdict |\n|---|---|---|---|\n",
            merges.len()
        );
        for (i, (key, titles)) in merges.iter().enumerate() {
            let list = titles
                .iter()
                .map(|(t, n)| format!("{t} ({n})"))
                .collect::<Vec<_>>()
                .join("; ");
            s.push_str(&format!(
                "| {} | {} | {} | |\n",
                i + 1,
                cell(key),
                cell(&list)
            ));
        }
        fs::write(path, s).with_context(|| format!("write {}", path.display()))?;
    }
    let metrics = tg_works::metrics(&translations, args.disagreements);
    match &args.metrics {
        Some(path) => {
            let mut out = BufWriter::new(File::create(path)?);
            serde_json::to_writer_pretty(&mut out, &metrics)?;
            writeln!(out)?;
        }
        None => {
            let mut out = io::stdout().lock();
            serde_json::to_writer_pretty(&mut out, &metrics)?;
            writeln!(out)?;
        }
    }
    Ok(())
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn review(creator: &str, works: &[tg_works::Work]) -> String {
    let mine: Vec<_> = works.iter().filter(|w| w.creator == creator).collect();
    let records: usize = mine.iter().map(|w| w.records).sum();
    let mut s = format!(
        "# Works of author authority {creator}\n\n\
         Rule: `{:?}`. {} works from {} translation records. A reviewer marks each row \
         **ok**, **split** (two works merged) or **merge with #n** (one work split).\n\n\
         | # | Original title | Lang. | Records | Target languages | Translators | Parts | Work links (500 $3) | Verdict |\n\
         |---|---|---|---|---|---|---|---|---|\n",
        tg_works::PRIMARY,
        mine.len(),
        records
    );
    for (i, w) in mine.iter().enumerate() {
        let targets = w
            .target_languages
            .iter()
            .map(|(l, n)| format!("{l} {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        let links = w
            .work_authorities
            .iter()
            .map(|(l, n)| format!("{l} ({n})"))
            .collect::<Vec<_>>()
            .join(", ");
        let parts = w
            .parts
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("; ");
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | |\n",
            i + 1,
            cell(&w.original_title),
            w.original_language.as_deref().unwrap_or("—"),
            w.records,
            cell(&targets),
            w.translators,
            cell(&parts),
            cell(&links),
        ));
    }
    s
}

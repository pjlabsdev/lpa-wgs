use lpawgs::{bamin, cn, db, details, errors, html, mcp, reads, report, runlog};
use serde_json::json;

mod update;

const TOOL: update::Tool = update::Tool { name: "lpa-wgs", package: "lpa-wgs", repo: "pjlabsdev/lpa-wgs", no_update: "LPA_WGS_NO_UPDATE", lang: "LPA_WGS_LANG", version: env!("CARGO_PKG_VERSION") };

fn usage() -> ! {
    eprintln!(
        "lpa-wgs {}
  lpa-wgs R1.fq.gz R2.fq.gz OUTPREFIX [threads]
  lpa-wgs READS.fq.gz|- OUTPREFIX   (one FASTQ: single-end, interleaved or standard input; 4 threads)
  lpa-wgs INPUT.bam|INPUT.cram OUTPREFIX [threads] [REF.fa (CRAM, optional)]
options: --trace rs10455872,kiv2,alleles   (details of these subjects in the run log)
  lpa-wgs html PREFIX.json     (result page PREFIX.html again)
  lpa-wgs report PREFIX.json [--text de|en]   (report part genome.report.v1)
  lpa-wgs diag PREFIX     diagnostic package of a run (log and version, no reads)
  lpa-wgs mcp             MCP server over stdio
  lpa-wgs update [--check]  newer release from GitHub into the folder of this program
  lpa-wgs --version",
        env!("CARGO_PKG_VERSION")
    );
    errors::fail("LW-E001", "too few arguments or an unknown command")
}

fn need(p: &str, what: &str) {
    match std::fs::metadata(p) {
        Err(e) => errors::fail("LW-E010", &format!("{what} not found: {p} ({e})")),
        Ok(m) if m.is_file() && m.len() == 0 => errors::fail("LW-E011", &format!("{what} is empty: {p}")),
        Ok(m) if m.is_dir() => errors::fail("LW-E012", &format!("{what} is a folder, not a file: {p}")),
        Ok(_) => {}
    }
}

fn is_aligned(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    l.ends_with(".bam") || l.ends_with(".cram")
}

fn main() {
    errors::install_panic_hook();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") => {
            println!("lpa-wgs {} ({})", env!("CARGO_PKG_VERSION"), option_env!("LPA_WGS_COMMIT").unwrap_or("unknown"));
            return;
        }
        Some("mcp") => return mcp::run(),
        Some("diag") => return runlog::diag(&args[1..]),
        // newer release from GitHub into the folder of this program (--check: only look)
        Some("update") => return update::run(&TOOL, &args[1..]),
        Some("report") => return report::run(&args[1..]),
        Some("html") => return html::run(&args[1..]),
        // the read pairs lpa-wgs takes from a BAM/CRAM, as interleaved FASTQ on stdout; used to
        // check that a CRAM decodes to the same reads with and without reference FASTA
        Some("extract") if args.len() >= 2 => {
            let mut col = lpawgs::reads::Collector::dump(Box::new(std::io::BufWriter::new(std::io::stdout())));
            let (n, pairs, single) = lpawgs::bamin::stream(&args[1], args.get(2).map(|s| s.as_str()), 4, &mut col);
            drop(col);
            eprintln!("{n} records, {pairs} pairs, {single} unpaired");
            return;
        }
        Some("build-refpack") => {
            if args.len() < 3 {
                errors::fail("LW-E001", "usage: lpa-wgs build-refpack OUT.bin.gz GENOME.fa... (GRCh38 and GRCh37 FASTA files with .fai)");
            }
            if let Err(e) = lpawgs::refpack::build(&args[1], &args[2..]) {
                eprintln!("build-refpack: {e}");
                std::process::exit(1);
            }
            return;
        }
        _ => {}
    }
    let mut trace: Vec<String> = std::env::var("LPA_TRACE").map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    if let Some(i) = args.iter().position(|a| a == "--trace") {
        let Some(v) = args.get(i + 1).cloned() else { usage() };
        trace.extend(v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
        args.drain(i..i + 2);
    }
    if args.len() < 2 || args.iter().any(|a| a.starts_with("--")) {
        usage();
    }
    let t0 = std::time::Instant::now();
    let aligned = is_aligned(&args[0]);
    let out = if aligned || args.len() == 2 { args[1].clone() } else { args[2].clone() };
    // the run log starts before anything else, so that every error of the run is in it
    // in a terminal: offer a newer release before the run (LPA_WGS_NO_UPDATE=1 switches it off)
    update::on_start(&TOOL);
    if let Err(e) = runlog::start(&out) {
        errors::fail("LW-E020", &format!("{out}.log.jsonl: {e}"));
    }
    runlog::set_trace(trace.clone());
    let all: Vec<String> = std::iter::once("lpa-wgs".to_string()).chain(std::env::args().skip(1)).collect();
    let (mode, inputs): (&str, Vec<&str>) = if aligned {
        ("bam/cram", std::iter::once(args[0].as_str()).chain(args.get(3).map(|s| s.as_str())).collect())
    } else if args.len() == 2 {
        ("fastq single", vec![args[0].as_str()])
    } else {
        ("fastq pair", vec![args[0].as_str(), args[1].as_str()])
    };
    for (i, p) in inputs.iter().enumerate() {
        if *p != "-" {
            need(p, if aligned && i == 1 { "reference FASTA" } else { "input file" });
        }
    }
    // counting threads (BAM/CRAM: decoding threads); the result is the same for every number
    let threads: usize = match (aligned, args.len()) {
        (true, _) => args.get(2).and_then(|t| t.parse().ok()).unwrap_or(4),
        (false, 2) => 4,
        (false, _) => args.get(3).and_then(|t| t.parse().ok()).unwrap_or(4),
    }
    .max(1);
    let tp = runlog::secs();
    let db = db::Db::load();
    let panel_s = runlog::secs() - tp;
    let snp31: usize = db.snp_kmers.iter().map(|(r, _)| r.len()).sum();
    runlog::header(
        mode,
        &all,
        json!({"threads": threads, "trace": trace, "min_gq": cn::min_gq(), "genome_filter": db::genome_filter_on(), "allele_split": std::env::var("LPA_ALLELES").as_deref() != Ok("0")}),
        inputs.iter().map(|p| if *p == "-" { json!({"name": "standard input"}) } else { runlog::file_info(p) }).collect(),
        json!({"window": "GRCh38 chr6:160450000-160700000 (built in)", "built_seconds": (panel_s * 1000.0).round() / 1000.0, "kiv2_31mers": db.kiv2.len(), "norm_31mers": db.norm.len(), "snp_31mers": snp31, "allele_markers": db.markers.len(), "genome_filter_31mers_removed": db.filtered}),
    );
    runlog::begin("panel").end(json!({"kiv2_31mers": db.kiv2.len(), "norm_31mers": db.norm.len(), "snp_ref_31mers": snp31, "allele_markers": db.markers.len(), "removed_by_genome_filter": db.filtered}));
    let step = runlog::begin("reads");
    let (counts, input_desc) = if aligned {
        let p = &args[0];
        let reference = args.get(3).map(|s| s.as_str());
        let mut col = reads::Collector::new(&db);
        let (recs, pairs, single) = bamin::stream(p, reference, threads, &mut col);
        eprintln!("[input] {p}: {recs} records, {pairs} pairs, {single} mates without partner");
        runlog::note("reads", &format!("{recs} records, {pairs} pairs, {single} mates without partner (not counted)"));
        (col.finish(), p.clone())
    } else if args.len() == 2 {
        let c = reads::read_single(&db, &args[0], threads).unwrap_or_else(|(code, e)| errors::fail(code, &e));
        (c, args[0].clone())
    } else {
        let c = reads::read_fastq(&db, &args[0], &args[1], threads).unwrap_or_else(|(code, e)| errors::fail(code, &e));
        (c, format!("{} {}", args[0], args[1]))
    };
    let h = counts.hits;
    let panel_hits = h.kiv2 + h.norm + h.snp_ref + h.snp_alt;
    step.end(json!({"read_pairs": counts.pairs, "reads": counts.reads, "31mers": counts.kmers,
        "hit_kiv2": h.kiv2, "hit_norm": h.norm, "hit_snp_ref": h.snp_ref, "hit_snp_alt": h.snp_alt,
        "no_panel_hit": counts.kmers - panel_hits, "hit_allele_marker": h.marker}));
    let step = runlog::begin("copy_number");
    let Some(cnv) = cn::copy_number(&db, &counts) else {
        errors::fail("LW-E018", "no read covers the single-copy part of LPA")
    };
    if cnv.norm_depth < 2.0 {
        errors::fail("LW-E018", &format!("single-copy LPA 31-mer depth {:.2}: too low for a copy number", cnv.norm_depth));
    }
    step.end(json!({"kiv2": cnv.kiv2}));
    let step = runlog::begin("genotypes");
    let g = cn::genotypes(&counts);
    step.end(json!({"variants": g.len(), "called": g.iter().filter(|x| x.call != "uncertain").count(), "uncertain": g.iter().filter(|x| x.call == "uncertain").count()}));
    // LPA_ALLELES=0: no allele split, output byte-identical to the version without it
    let alleles_on = std::env::var("LPA_ALLELES").as_deref() != Ok("0");
    let step = runlog::begin("alleles");
    let split = if alleles_on {
        cn::allele_split(&cnv, &counts)
    } else {
        runlog::decision("alleles", "KIV-2 alleles", "not split", "switched off with LPA_ALLELES=0", json!({}));
        None
    };
    step.end(json!({"split": split.is_some()}));
    let sample = std::path::Path::new(&out).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut tsv = String::from("sample\tkiv2_copies\tkiv2_low95\tkiv2_high95\tnorm_depth");
    if alleles_on {
        tsv += "\tkiv2_smaller_allele\tkiv2_larger_allele";
    }
    for x in &g {
        tsv += &format!("\t{0}\t{0}_ref\t{0}_alt\t{0}_gq", x.id);
    }
    tsv += &format!("\n{sample}\t{:.2}\t{:.2}\t{:.2}\t{:.2}", cnv.kiv2, cnv.low, cnv.high, cnv.norm_depth);
    match (&split, alleles_on) {
        (Some(a), _) => tsv += &format!("\t{:.1}\t{:.1}", a.smaller, a.larger),
        (None, true) => tsv += "\tNA\tNA",
        (None, false) => {}
    }
    for x in &g {
        tsv += &format!("\t{}\t{}\t{}\t{}", x.call, x.ref_depth, x.alt_depth, x.quality);
    }
    tsv += "\n";
    let mut j = json!({
        "schema": "genome.lpa.v1",
        "tool": "lpa-wgs", "version": env!("CARGO_PKG_VERSION"),
        "sample": sample, "input": input_desc, "read_pairs": counts.pairs,
        "kiv2": cnv, "kiv2_alleles": split, "variants": g,
        "seconds": t0.elapsed().as_secs_f64(),
    });
    if !alleles_on {
        j.as_object_mut().unwrap().shift_remove("kiv2_alleles");
    }
    let step = runlog::begin("write");
    let w = |p: String, s: String| std::fs::write(&p, s).unwrap_or_else(|e| errors::fail("LW-E020", &format!("{p}: {e}")));
    w(format!("{out}.tsv"), tsv);
    w(format!("{out}.json"), serde_json::to_string_pretty(&j).unwrap() + "\n");
    // the measurements behind the result, for the figures and the tab "Details" of the page
    let d = details::build(&db, &counts, &cnv, split.as_ref(), alleles_on);
    w(format!("{out}.details.json"), serde_json::to_string_pretty(&d).unwrap() + "\n");
    // the report part for the overall report of Genome (genome.report.v1) and the page, from PREFIX.json
    if let Err(e) = html::write(&out) {
        errors::fail("LW-E020", &format!("cannot write the result page: {e}"));
    }
    step.end(json!({"files": 5}));
    runlog::finish(true, vec![format!("{sample}.tsv"), format!("{sample}.json"), format!("{sample}.details.json"), format!("{sample}.report.json"), format!("{sample}.html"), format!("{sample}.log.jsonl"), format!("{sample}.log.txt")]);
    eprintln!("[done] KIV-2 {:.2} ({:.1}-{:.1}) in {:.1} s", cnv.kiv2, cnv.low, cnv.high, t0.elapsed().as_secs_f64());
}

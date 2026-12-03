use lpawgs::{bamin, cn, db, errors, reads, runlog};
use serde_json::json;

fn usage() -> ! {
    eprintln!(
        "lpa-wgs {}
  lpa-wgs R1.fq.gz R2.fq.gz OUTPREFIX
  lpa-wgs READS.fq.gz|- OUTPREFIX   (one FASTQ: single-end, interleaved or standard input)
  lpa-wgs INPUT.bam|INPUT.cram OUTPREFIX [threads] [REF.fa (CRAM)]",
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
    }
    let t0 = std::time::Instant::now();
    let db = db::Db::load();
    let (counts, out, input_desc) = if is_aligned(&args[0]) {
        let p = &args[0];
        need(p, "input file");
        let out = args[1].clone();
        let threads: usize = args.get(2).and_then(|t| t.parse().ok()).unwrap_or(4);
        let reference = args.get(3).map(|s| s.as_str());
        let mut col = reads::Collector::new(&db);
        let (recs, pairs, single) = bamin::stream(p, reference, threads, &mut col);
        eprintln!("[input] {p}: {recs} records, {pairs} pairs, {single} mates without partner");
        (col.finish(), out, p.clone())
    } else if args.len() == 2 {
        if args[0] != "-" {
            need(&args[0], "FASTQ");
        }
        let c = reads::read_single(&db, &args[0]).unwrap_or_else(|(code, e)| errors::fail(code, &e));
        (c, args[1].clone(), args[0].clone())
    } else {
        need(&args[0], "FASTQ R1");
        need(&args[1], "FASTQ R2");
        let c = reads::read_fastq(&db, &args[0], &args[1]).unwrap_or_else(|(code, e)| errors::fail(code, &e));
        (c, args[2].clone(), format!("{} {}", args[0], args[1]))
    };
    let Some(cnv) = cn::copy_number(&db, &counts) else {
        errors::fail("LW-E018", "no read covers the single-copy part of LPA")
    };
    if cnv.norm_depth < 2.0 {
        errors::fail("LW-E018", &format!("single-copy LPA 31-mer depth {:.2}: too low for a copy number", cnv.norm_depth));
    }
    let g = cn::genotypes(&counts);
    // LPA_ALLELES=0: no allele split, output byte-identical to the version without it
    let alleles_on = std::env::var("LPA_ALLELES").as_deref() != Ok("0");
    let split = if alleles_on { cn::allele_split(&cnv, &counts) } else { None };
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
    let w = |p: String, s: String| std::fs::write(&p, s).unwrap_or_else(|e| errors::fail("LW-E020", &format!("{p}: {e}")));
    w(format!("{out}.tsv"), tsv);
    w(format!("{out}.json"), serde_json::to_string_pretty(&j).unwrap() + "\n");
    let _ = runlog::active();
    eprintln!("[done] KIV-2 {:.2} ({:.1}-{:.1}) in {:.1} s", cnv.kiv2, cnv.low, cnv.high, t0.elapsed().as_secs_f64());
}

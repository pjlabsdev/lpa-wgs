//! lpa-wgs-validate: compares lpa-wgs results (and optionally KILDA) with the assembly truth. Every published accuracy number comes from this program.
//!
//! lpa-wgs-validate --truth TRUTH.tsv --samples LIST --lpa DIR [--kilda DIR] [--name NAME] [--points OUT.tsv]
//! lpa-wgs-validate paper [--version V] [--date D] [--doi DOI] [--typ OUT.typ] [--html OUT.html] > REPORT.pdf
//!
//! --points writes one line per sample (truth, lpa-wgs with interval, KILDA) for the
//! figures of the paper.
//!
//! lpa-wgs-validate truth HAP.fa...   (one truth line per haplotype sequence, see truth())
//! lpa-wgs-validate core SHARE HAP.fa...   (the core KIV-2 31-mers of data/kiv2_core_31mers.txt, see core())
//!
//! TRUTH.tsv: sample, haplotype (1/2), status (ok), contig, length, N bases, median, KIV-2 copies,
//! agreement, then rsID=base for each variant. A sample counts only with both haplotypes ok.
//! DIR of lpa-wgs: S.tsv per sample. KILDA: S/kilda_kiv2_CNs/kilda_kiv2.CNs.
use std::collections::{BTreeMap, HashMap};

mod paper;
#[cfg(feature = "paper")]
mod typ;

const ALT: [(&str, char); 3] = [("rs10455872", 'G'), ("rs3798220", 'C'), ("rs41272114", 'T')];

struct Truth {
    copies: [u32; 2],
    /// alternative alleles per variant, None if a haplotype base is unknown
    alt: HashMap<String, Option<u8>>,
}

fn die(m: &str) -> ! {
    eprintln!("lpa-wgs-validate: {m}");
    std::process::exit(2)
}

fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| die(&format!("{p}: {e}")))
}

fn load_truth(p: &str) -> BTreeMap<String, Truth> {
    let mut h: BTreeMap<String, [Option<(u32, HashMap<String, char>)>; 2]> = BTreeMap::new();
    for l in read(p).lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 12 || f[2] != "ok" {
            continue;
        }
        let i: usize = match f[1] {
            "1" => 0,
            "2" => 1,
            _ => continue,
        };
        let cn: u32 = f[7].parse().unwrap_or_else(|_| die(&format!("{p}: copies {}", f[7])));
        let b = f[9..12].iter().filter_map(|x| x.split_once('=')).map(|(a, b)| (a.to_string(), b.chars().next().unwrap_or('?'))).collect();
        h.entry(f[0].to_string()).or_default()[i] = Some((cn, b));
    }
    h.into_iter()
        .filter_map(|(s, [a, b])| {
            let (a, b) = (a?, b?);
            let alt = ALT
                .iter()
                .map(|(rs, al)| {
                    let x = [a.1.get(*rs), b.1.get(*rs)];
                    let n = if x.iter().all(|c| matches!(c, Some(c) if "ACGT".contains(**c))) { Some(x.iter().filter(|c| **c == Some(al)).count() as u8) } else { None };
                    (rs.to_string(), n)
                })
                .collect();
            Some((s, Truth { copies: [a.0, b.0], alt }))
        })
        .collect()
}

fn table(p: &str) -> Option<HashMap<String, String>> {
    let t = std::fs::read_to_string(p).ok()?;
    let mut l = t.lines();
    let h: Vec<&str> = l.next()?.split('\t').collect();
    let v: Vec<&str> = l.next()?.split('\t').collect();
    Some(h.iter().zip(v).map(|(a, b)| (a.to_string(), b.to_string())).collect())
}

#[derive(Default)]
struct Cn {
    err: Vec<f64>,
    cover: usize,
    missing: usize,
}

impl Cn {
    fn line(&self, name: &str) -> String {
        if self.err.is_empty() {
            return format!("{name}\t0 samples\t{} missing", self.missing);
        }
        let n = self.err.len() as f64;
        let ae: Vec<f64> = self.err.iter().map(|x| x.abs()).collect();
        let mut s = self.err.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = s[s.len() / 2];
        let mut out = format!(
            "{name}\tn {}\tMAE {:.2}\tmedian error {:+.2}\twithin 1 {}\twithin 2 {}\tmax {:.1}",
            self.err.len(),
            ae.iter().sum::<f64>() / n,
            med,
            ae.iter().filter(|&&x| x <= 1.0).count(),
            ae.iter().filter(|&&x| x <= 2.0).count(),
            ae.iter().cloned().fold(0.0, f64::max)
        );
        if self.cover > 0 {
            out += &format!("\tCI95 covers {}/{}", self.cover, self.err.len());
        }
        if self.missing > 0 {
            out += &format!("\tmissing {}", self.missing);
        }
        out
    }
}

/// Truth of one haplotype from its LPA region (assembly sequence between GRCh38 chr6:160 525 000
/// and 160 685 000, plus strand; header ">SAMPLE.hH CONTIG:START-END STRAND"):
/// - KIV-2 copies: the most frequent count, in the haplotype, of the 31-mers that occur exactly six
///   times with KIV-2 spacing in the GRCh38 window (all of them, without the genome filter of the
///   tool); "agree" is how many of them have that count.
/// - variant alleles: the base between two exact 20-mer flanks of GRCh38 at the variant (the
///   nearest flank pair that occurs exactly once in the haplotype), "?" if none does.
fn truth(path: &str) -> String {
    use lpawgs::db::{K, OFFSET, REF_KIV2, SNPS, kmers, window};
    let t = read(path);
    let mut l = t.lines();
    let head = l.next().unwrap_or_else(|| die(&format!("{path}: empty")));
    let seq: Vec<u8> = l.flat_map(|x| x.trim().bytes()).map(|b| b.to_ascii_uppercase()).collect();
    let h: Vec<&str> = head.trim_start_matches('>').split_whitespace().collect();
    let (sh, region) = (h.first().copied().unwrap_or(""), h.get(1).copied().unwrap_or(""));
    let (sample, hap) = sh.rsplit_once(".h").unwrap_or_else(|| die(&format!("{path}: header {head}")));
    let contig = region.rsplit_once(':').map_or(region, |x| x.0);
    let w = window();
    let mut at: HashMap<u64, Vec<usize>> = HashMap::new();
    kmers(&w, |i, k| at.entry(k).or_default().push(i));
    let six: Vec<u64> = at.iter().filter(|(_, v)| v.len() == REF_KIV2 && v.windows(2).all(|x| (5001..6000).contains(&(x[1] - x[0])))).map(|(k, _)| *k).collect();
    let mut cnt: HashMap<u64, u32> = six.iter().map(|&k| (k, 0)).collect();
    kmers(&seq, |_, k| {
        if let Some(c) = cnt.get_mut(&k) {
            *c += 1;
        }
    });
    let mut hist: BTreeMap<u32, usize> = BTreeMap::new();
    for c in cnt.values() {
        *hist.entry(*c).or_default() += 1;
    }
    let (mode, agree) = hist.iter().max_by_key(|(c, n)| (**n, std::cmp::Reverse(**c))).map(|(c, n)| (*c, *n)).unwrap_or((0, 0));
    let mut c6: Vec<u32> = cnt.values().copied().collect();
    c6.sort_unstable();
    let n = c6.len();
    let med = if n == 0 { 0.0 } else if n % 2 == 1 { c6[n / 2] as f64 } else { (c6[n / 2 - 1] + c6[n / 2]) as f64 / 2.0 };
    const F: usize = 20;
    let find = |pat: &[u8]| -> Vec<usize> { seq.windows(pat.len()).enumerate().filter(|(_, x)| *x == pat).map(|(i, _)| i).collect() };
    let mut alle = vec![];
    for s in SNPS {
        let i = s.pos - OFFSET;
        let mut b = '?';
        'off: for d in 0..10 {
            let left = &w[i - d - F..i - d];
            let right = &w[i + 1 + d..i + 1 + d + F];
            let (fl, fr) = (find(left), find(right));
            if fl.len() == 1 && fr.len() == 1 && fr[0] == fl[0] + F + 2 * d + 1 {
                b = seq[fl[0] + F + d] as char;
                break 'off;
            }
        }
        alle.push(format!("{}={b}", s.id));
    }
    let nn = seq.iter().filter(|&&b| b == b'N').count();
    let _ = K;
    let med = if med.fract() == 0.0 { format!("{}", med as u64) } else { format!("{med}") };
    format!("{sample}\t{hap}\tok\t{contig}\t{}\t{nn}\t{med}\t{mode}\t{agree}/{}\t{}", seq.len(), six.len(), alle.join("\t"))
}

/// Core KIV-2 31-mers from assembly haplotypes: of the 31-mers of the program's KIV-2 panel, those
/// that stand in every KIV-2 copy (their count is the most frequent count of the haplotype) in at
/// least `share` of the given haplotypes. Prints the file data/kiv2_core_31mers.txt.
fn core(share: f64, paths: &[String]) -> String {
    use lpawgs::db::{Db, K, kmers};
    let db = Db::load();
    let idx: HashMap<u64, usize> = db.kiv2.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let mut full = vec![0usize; db.kiv2.len()];
    for p in paths {
        let t = read(p);
        let seq: Vec<u8> = t.lines().skip(1).flat_map(|x| x.trim().bytes()).map(|b| b.to_ascii_uppercase()).collect();
        let mut c = vec![0u32; db.kiv2.len()];
        kmers(&seq, |_, k| {
            if let Some(&i) = idx.get(&k) {
                c[i] += 1;
            }
        });
        let mut hist: BTreeMap<u32, usize> = BTreeMap::new();
        for x in &c {
            *hist.entry(*x).or_default() += 1;
        }
        let mode = hist.iter().max_by_key(|(c, n)| (**n, std::cmp::Reverse(**c))).map(|(c, _)| *c).unwrap_or(0);
        for (i, x) in c.iter().enumerate() {
            if *x == mode {
                full[i] += 1;
            }
        }
    }
    let need = (share * paths.len() as f64).ceil() as usize;
    let text = |k: u64| -> String { (0..K).rev().map(|i| b"ACGT"[((k >> (2 * i)) & 3) as usize] as char).collect() };
    let keep: Vec<String> = db.kiv2.iter().zip(&full).filter(|(_, n)| **n >= need).map(|(k, _)| text(*k)).collect();
    format!(
        "# KIV-2 core 31-mers (canonical): {} of the {} KIV-2 31-mers of the panel that stand in every KIV-2 copy of at least {:.0} % of {} development haplotypes (HPRC assemblies; lpa-wgs-validate core)\n{}\n",
        keep.len(),
        db.kiv2.len(),
        share * 100.0,
        paths.len(),
        keep.join("\n")
    )
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().map(|x| x.as_str()) == Some("core") {
        // lpa-wgs-validate core SHARE HAP.fa...
        let share: f64 = a.get(1).and_then(|x| x.parse().ok()).unwrap_or_else(|| die("core SHARE HAP.fa..."));
        print!("{}", core(share, &a[2..]));
        return;
    }
    if a.first().map(|x| x.as_str()) == Some("truth") {
        for p in &a[1..] {
            println!("{}", truth(p));
        }
        return;
    }
    if a.first().map(|x| x.as_str()) == Some("paper") {
        let r: Vec<&str> = a[1..].iter().map(|x| x.as_str()).collect();
        paper::main(&r);
        return;
    }
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a.get(i + 1).cloned().unwrap_or_else(|| die(&format!("{k} needs a value"))));
    if a.is_empty() || a.iter().any(|x| x == "-h" || x == "--help") {
        println!("lpa-wgs-validate --truth TRUTH.tsv --samples LIST --lpa DIR [--kilda DIR] [--name NAME] [--points OUT.tsv]\nlpa-wgs-validate truth HAP.fa...\nlpa-wgs-validate paper [--version V] [--date D] [--doi DOI] [--typ OUT.typ] [--html OUT.html] > REPORT.pdf");
        return;
    }
    let truth = load_truth(&opt("--truth").unwrap_or_else(|| die("--truth missing")));
    let samples: Vec<String> = read(&opt("--samples").unwrap_or_else(|| die("--samples missing"))).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let lpa = opt("--lpa").unwrap_or_else(|| die("--lpa missing"));
    let kilda = opt("--kilda");
    let name = opt("--name").unwrap_or_else(|| "set".into());
    let points = opt("--points");
    let mut pts = String::from("sample\ttruth\tlpa_wgs\tlow95\thigh95\tkilda\n");
    let (mut ours, mut ki) = (Cn::default(), Cn::default());
    let mut gt: BTreeMap<(String, &str, &str), usize> = BTreeMap::new();
    let mut wrong = vec![];
    let (mut split_n, mut split_err, mut both) = (0usize, vec![], 0usize);
    for s in &samples {
        let Some(t) = truth.get(s) else { continue };
        both += 1;
        let tc = (t.copies[0] + t.copies[1]) as f64;
        let mut pt: [String; 4] = Default::default();
        match table(&format!("{lpa}/{s}.tsv")) {
            None => ours.missing += 1,
            Some(d) => {
                let g = |k: &str| d.get(k).and_then(|v| v.parse::<f64>().ok());
                let cn = g("kiv2_copies").unwrap_or_else(|| die(&format!("{lpa}/{s}.tsv: kiv2_copies")));
                ours.err.push(cn - tc);
                pt[0] = format!("{cn:.2}");
                if let (Some(lo), Some(hi)) = (g("kiv2_low95"), g("kiv2_high95")) {
                    ours.cover += (lo <= tc && tc <= hi) as usize;
                    pt[1] = format!("{lo:.2}");
                    pt[2] = format!("{hi:.2}");
                }
                if let Some(sm) = g("kiv2_smaller_allele") {
                    split_n += 1;
                    split_err.push((sm - t.copies[0].min(t.copies[1]) as f64).abs());
                }
                for (rs, _) in ALT {
                    let Some(n) = t.alt[rs] else {
                        *gt.entry((rs.into(), "lpa-wgs", "truth unknown")).or_default() += 1;
                        continue;
                    };
                    let call = d.get(rs).map(|x| x.as_str()).unwrap_or("");
                    let k = match call.as_bytes() {
                        [x, b'/', y] if x.is_ascii_digit() && y.is_ascii_digit() => {
                            if (x - b'0') + (y - b'0') == n {
                                "right"
                            } else {
                                wrong.push(format!("{s} {rs} lpa-wgs {call} truth {n}"));
                                "wrong"
                            }
                        }
                        _ => "uncertain",
                    };
                    *gt.entry((rs.into(), "lpa-wgs", k)).or_default() += 1;
                }
            }
        }
        if let Some(k) = &kilda {
            match table(&format!("{k}/{s}/kilda_kiv2_CNs/kilda_kiv2.CNs")) {
                None => ki.missing += 1,
                Some(d) => {
                    ki.err.push(d["KIV2_CN"].parse::<f64>().unwrap_or(f64::NAN) - tc);
                    pt[3] = d["KIV2_CN"].clone();
                    // KILDA's carrier rule: one alternative 31-mer makes a carrier
                    for (rs, _) in ALT {
                        let Some(n) = t.alt[rs] else { continue };
                        let alt: f64 = d.get(&format!("{rs}_alt")).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                        let k = if (alt >= 1.0) == (n > 0) { "right (carrier)" } else { "wrong (carrier)" };
                        *gt.entry((rs.into(), "KILDA", k)).or_default() += 1;
                    }
                }
            }
        }
        pts += &format!("{s}\t{tc}\t{}\n", pt.join("\t"));
    }
    if let Some(p) = &points {
        std::fs::write(p, &pts).unwrap_or_else(|e| die(&format!("{p}: {e}")));
    }
    println!("# {name}: {} samples listed, {} with both haplotypes in the truth", samples.len(), both);
    println!("{}", ours.line("lpa-wgs KIV-2"));
    if kilda.is_some() {
        println!("{}", ki.line("KILDA KIV-2"));
    }
    if split_n > 0 {
        let n = split_err.len() as f64;
        println!(
            "lpa-wgs allele split\t{split_n} of {} split\tsmaller allele MAE {:.2}\twithin 1 {}\twithin 2 {}\tover 3 {}",
            ours.err.len(),
            split_err.iter().sum::<f64>() / n,
            split_err.iter().filter(|&&x| x <= 1.0).count(),
            split_err.iter().filter(|&&x| x <= 2.0).count(),
            split_err.iter().filter(|&&x| x > 3.0).count()
        );
    }
    for ((rs, tool, k), n) in &gt {
        println!("genotype\t{rs}\t{tool}\t{k}\t{n}");
    }
    for w in wrong {
        println!("wrong\t{w}");
    }
}

//! KIV-2 copy number and genotypes of the LPA variants from the 31-mer counts.
use crate::db::{Db, REF_KIV2, SNPS};
use crate::reads::Counts;
use crate::runlog;
use serde::Serialize;
use serde_json::json;

#[derive(Serialize, Clone, Debug)]
pub struct CopyNumber {
    /// diploid KIV-2 copies (sum of both alleles)
    pub kiv2: f64,
    /// 95 % interval from the depth spread between 10-kb blocks of the single-copy part of LPA
    pub low: f64,
    pub high: f64,
    /// mean count of a normalisation 31-mer (about the haploid 31-mer depth x 2)
    pub norm_depth: f64,
    pub kiv2_depth: f64,
    /// relative spread of the block depths (standard deviation / mean)
    pub block_cv: f64,
}

/// diploid KIV-2 copies = 2 x mean count of the KIV-2 31-mers (each present once per KIV-2 copy
/// of GRCh38) / mean count of the single-copy 31-mers, both over all their 31-mers including
/// those with count 0. Measured on 223 HPRC samples against their assemblies: mean absolute
/// error 0.75 copies, no slope (y = 1.00x + 0.2).
pub fn copy_number(db: &Db, c: &Counts) -> Option<CopyNumber> {
    let mean = |v: &[u32]| v.iter().map(|&x| x as f64).sum::<f64>() / v.len().max(1) as f64;
    let kd = mean(&c.kiv2);
    let nd = mean(&c.norm);
    if nd <= 0.0 {
        return None;
    }
    let cn = 2.0 * kd / nd;
    // depth of 10-kb blocks of the normalisation 31-mers; their spread bounds how well any
    // depth ratio can be known (measured: 2-4 % between samples)
    let mut blocks: std::collections::BTreeMap<usize, (f64, usize)> = Default::default();
    for (i, &p) in db.norm_pos.iter().enumerate() {
        let e = blocks.entry(p / 10_000).or_default();
        e.0 += c.norm[i] as f64;
        e.1 += 1;
    }
    let bm: Vec<f64> = blocks.values().filter(|(_, n)| *n >= 2000).map(|(s, n)| s / *n as f64).collect();
    let m = bm.iter().sum::<f64>() / bm.len() as f64;
    let sd = (bm.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (bm.len() as f64 - 1.0).max(1.0)).sqrt();
    let cv = sd / m;
    let half = 1.96 * cn * cv;
    let _ = REF_KIV2;
    let r = CopyNumber { kiv2: cn, low: (cn - half).max(0.0), high: cn + half, norm_depth: nd, kiv2_depth: kd, block_cv: cv };
    let zero = c.kiv2.iter().filter(|&&x| x == 0).count();
    runlog::decision(
        "copy_number",
        "KIV-2",
        &format!("{:.2} copies (95 % {:.2}-{:.2})", r.kiv2, r.low, r.high),
        "2 x mean count of the KIV-2 31-mers / mean count of the single-copy LPA 31-mers; interval 1.96 x copies x spread of the 10-kb block depths",
        json!({"kiv2_31mers": c.kiv2.len(), "kiv2_31mers_zero": zero, "kiv2_depth": kd, "norm_31mers": c.norm.len(), "norm_depth": nd,
               "blocks_used": bm.len(), "blocks_below_2000_31mers": blocks.len() - bm.len(), "block_cv": cv}),
    );
    if runlog::traced("kiv2") {
        let b: Vec<_> = blocks.iter().map(|(k, (s, n))| json!({"start": k * 10_000, "31mers": n, "mean": s / *n as f64, "used": *n >= 2000})).collect();
        runlog::trace("kiv2", "depth of the 10-kb blocks of the single-copy LPA 31-mers", json!({"blocks": b}));
    }
    Some(r)
}

#[derive(Serialize, Clone, Debug)]
pub struct Genotype {
    pub id: String,
    pub pos_grch38: usize,
    pub refb: String,
    pub alt: String,
    /// median count of the reference and the alternative 31-mers
    pub ref_depth: f64,
    pub alt_depth: f64,
    /// 0/0, 0/1, 1/1 or "uncertain"
    pub call: String,
    /// alternative alleles (0, 1, 2) of the best genotype
    pub alt_alleles: u8,
    /// phred-scaled distance to the second best genotype
    pub quality: f64,
    pub effect: String,
}

fn median(v: &[u32]) -> f64 {
    let mut s = v.to_vec();
    s.sort_unstable();
    if s.is_empty() {
        return 0.0;
    }
    let n = s.len();
    if n % 2 == 1 { s[n / 2] as f64 } else { (s[n / 2 - 1] + s[n / 2]) as f64 / 2.0 }
}

/// genotypes from per-read votes (LPA_GT_READS, default on)
pub fn gt_reads() -> bool {
    std::env::var("LPA_GT_READS").as_deref() != Ok("0")
}

/// minimum genotype quality for a call (LPA_MIN_GQ, default 20)
pub fn min_gq() -> f64 {
    std::env::var("LPA_MIN_GQ").ok().and_then(|v| v.parse().ok()).unwrap_or(20.0)
}

/// genotype from the reads voting for the reference and the alternative with a binomial model
/// (sequencing error 1 %), in place of KILDA's rule "one alternative 31-mer makes a carrier"
pub fn genotypes(c: &Counts) -> Vec<Genotype> {
    let e: f64 = 0.01;
    SNPS.iter()
        .zip(&c.snp)
        .zip(&c.snp_reads)
        .map(|((s, (r, a)), &(vr, va))| {
            // reads that vote for either allele (LPA_GT_READS=0: median count of the 31-mers over
            // the site, as before; a read spans many of them, so the median undercounts the reads)
            let (rd, ad) = if gt_reads() { (vr as f64, va as f64) } else { (median(r), median(a)) };
            let (nr, na) = (rd.round(), ad.round());
            let ll = |p: f64| na * p.ln() + nr * (1.0 - p).ln();
            let l = [ll(e), ll(0.5), ll(1.0 - e)];
            let best = (0..3).max_by(|&i, &j| l[i].partial_cmp(&l[j]).unwrap()).unwrap();
            let second = (0..3).filter(|&i| i != best).map(|i| l[i]).fold(f64::NEG_INFINITY, f64::max);
            let q = 10.0 * (l[best] - second) / std::f64::consts::LN_10;
            let call = if nr + na < 1.0 || q < min_gq() { "uncertain".to_string() } else { ["0/0", "0/1", "1/1"][best].to_string() };
            let reason = if nr + na < 1.0 {
                "no 31-mer of the variant was seen".to_string()
            } else if q < min_gq() {
                format!("quality {q:.1} below LPA_MIN_GQ {}", min_gq())
            } else {
                format!("{} fits best, quality {q:.1} (log10 likelihood ahead of the next genotype)", ["0/0", "0/1", "1/1"][best])
            };
            runlog::decision(
                "genotype",
                s.id,
                &call,
                &reason,
                json!({"ref_median": rd, "alt_median": ad, "ref_31mers": r.len(), "loglik_0/0": l[0], "loglik_0/1": l[1], "loglik_1/1": l[2], "error_rate": e, "min_gq": min_gq()}),
            );
            runlog::trace(s.id, "count of each reference and alternative 31-mer over the variant", json!({"ref": r, "alt": a}));
            Genotype {
                id: s.id.into(),
                pos_grch38: s.pos,
                refb: (s.refb as char).to_string(),
                alt: (s.alt as char).to_string(),
                ref_depth: rd,
                alt_depth: ad,
                call,
                alt_alleles: best as u8,
                quality: (q * 10.0).round() / 10.0,
                effect: s.effect.into(),
            }
        })
        .collect()
}

#[derive(Serialize, Clone, Debug)]
pub struct AlleleSplit {
    /// KIV-2 copies of the smaller and the larger allele (sum = kiv2)
    pub smaller: f64,
    pub larger: f64,
    /// markers in the weaker of the two peaks (the support of the split)
    pub support: u32,
}

/// split of the KIV-2 copies between the two alleles: a marker that covers all copies of one
/// allele and none of the other counts at fraction p = copies of that allele / all copies of the
/// KIV-2 31-mer depth; the split p is where markers pile up both at p and at 1 - p.
/// Measured on 145 HPRC check samples: 63 split, smaller allele mean absolute error 1.07 copies.
pub fn allele_split(cn: &CopyNumber, c: &Counts) -> Option<AlleleSplit> {
    const W: f64 = 0.03;
    const MIN: u32 = 40;
    if cn.kiv2_depth <= 0.0 {
        return None;
    }
    let f: Vec<f64> = c.markers.iter().map(|&x| x as f64 / cn.kiv2_depth).filter(|&x| x > 0.08 && x < 0.92).collect();
    if runlog::traced("alleles") {
        let mut h = vec![0u32; 50];
        for x in c.markers.iter().map(|&x| x as f64 / cn.kiv2_depth) {
            h[((x * 50.0) as usize).min(49)] += 1;
        }
        runlog::trace("alleles", "markers per fraction bin of width 0.02 (count / KIV-2 31-mer depth)", json!({"histogram": h}));
    }
    let near = |p: f64| f.iter().filter(|&&x| (x - p).abs() < W).count() as u32;
    let mut best: Option<(u32, f64)> = None;
    for i in 8..=50 {
        let p = i as f64 / 100.0;
        let (a, b) = (near(p), near(1.0 - p));
        let sc = if p < 0.5 - W { a.min(b) } else { a / 2 };
        if best.is_none_or(|(s, _)| sc > s) {
            best = Some((sc, p));
        }
    }
    let (sc, p) = best?;
    if sc < MIN {
        runlog::decision("alleles", "KIV-2 alleles", "not split", &format!("best split {p:.2} has {sc} markers in its weaker peak, fewer than {MIN}"), json!({"markers": c.markers.len(), "markers_between_0.08_and_0.92": f.len(), "best_p": p, "support": sc, "min_support": MIN}));
        return None;
    }
    // refine: mean fraction of the markers in both peaks
    let v: Vec<f64> = f.iter().filter_map(|&x| if (x - p).abs() < W { Some(x) } else if p < 0.5 - W && (x - (1.0 - p)).abs() < W { Some(1.0 - x) } else { None }).collect();
    let q = v.iter().sum::<f64>() / v.len() as f64;
    let a = AlleleSplit { smaller: q * cn.kiv2, larger: (1.0 - q) * cn.kiv2, support: sc };
    runlog::decision(
        "alleles",
        "KIV-2 alleles",
        &format!("{:.1} + {:.1} copies", a.smaller, a.larger),
        &format!("markers pile up at fraction {q:.3} and {:.3} of the KIV-2 depth ({sc} in the weaker peak, at least {MIN} needed)", 1.0 - q),
        json!({"markers": c.markers.len(), "markers_between_0.08_and_0.92": f.len(), "grid_p": p, "refined_p": q, "support": sc, "min_support": MIN, "peak_markers": v.len()}),
    );
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Db, OFFSET, kmers};
    use crate::reads::Collector;

    fn rc(s: &[u8]) -> Vec<u8> {
        s.iter().rev().map(|&b| match b { b'A' => b'T', b'C' => b'G', b'G' => b'C', b'T' => b'A', x => x }).collect()
    }

    /// error-free read pairs tiling a haplotype (150 bp reads, fragment 400, every `step` bases)
    fn tile(col: &mut Collector, h: &[u8], step: usize) {
        let mut i = 0;
        while i + 400 <= h.len() {
            let f = &h[i..i + 400];
            col.add("r", &f[..150], &[], &rc(&f[250..]), &[]);
            i += step;
        }
    }

    /// Synthetic diploid genome from the GRCh38 window (public domain): haplotype A as GRCh38 (6
    /// KIV-2 copies), haplotype B with `extra` more KIV-2 copies and the alternative allele of
    /// rs10455872. Expected: KIV-2 12 + extra, rs10455872 0/1, the other two 0/0.
    fn run(extra: usize) -> (CopyNumber, Vec<Genotype>) {
        let db = Db::load();
        let w = db.window.clone();
        // copy starts from one KIV-2 31-mer that occurs six times
        let k0 = db.kiv2[0];
        let mut pos = vec![];
        kmers(&w, |i, k| if k == k0 { pos.push(i) });
        assert_eq!(pos.len(), 6);
        let unit = w[pos[0]..pos[1]].to_vec();
        let mut b = w[..pos[1]].to_vec();
        for _ in 0..extra {
            b.extend_from_slice(&unit);
        }
        b.extend_from_slice(&w[pos[1]..]);
        let snp = &crate::db::SNPS[0];
        assert!(snp.pos - OFFSET < pos[0]);
        b[snp.pos - OFFSET] = snp.alt;
        let mut col = Collector::new(&db);
        tile(&mut col, &w, 20);
        tile(&mut col, &b, 20);
        let c = col.finish();
        (copy_number(&db, &c).unwrap(), genotypes(&c))
    }

    #[test]
    fn synthetic_copy_number_and_genotypes() {
        for extra in [0, 9, 20] {
            let (cn, g) = run(extra);
            let want = 12.0 + extra as f64;
            assert!((cn.kiv2 - want).abs() < 0.5, "extra {extra}: {} copies, expected {want}", cn.kiv2);
            assert!(cn.low <= want && want <= cn.high, "extra {extra}: interval {}-{}", cn.low, cn.high);
            let calls: Vec<&str> = g.iter().map(|x| x.call.as_str()).collect();
            assert_eq!(calls, ["0/1", "0/0", "0/0"], "extra {extra}");
        }
    }
}

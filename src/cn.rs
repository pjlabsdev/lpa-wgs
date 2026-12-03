//! KIV-2 copy number and genotypes of the LPA variants from the 31-mer counts.
use crate::db::{Db, REF_KIV2, SNPS};
use crate::reads::Counts;
use serde::Serialize;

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
    Some(CopyNumber { kiv2: cn, low: (cn - half).max(0.0), high: cn + half, norm_depth: nd, kiv2_depth: kd, block_cv: cv })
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

/// minimum genotype quality for a call (LPA_MIN_GQ, default 20)
pub fn min_gq() -> f64 {
    std::env::var("LPA_MIN_GQ").ok().and_then(|v| v.parse().ok()).unwrap_or(20.0)
}

/// genotype from the median reference and alternative 31-mer counts with a binomial model
/// (sequencing error 1 %), in place of KILDA's rule "one alternative 31-mer makes a carrier"
pub fn genotypes(c: &Counts) -> Vec<Genotype> {
    let e: f64 = 0.01;
    SNPS.iter()
        .zip(&c.snp)
        .map(|(s, (r, a))| {
            let (rd, ad) = (median(r), median(a));
            let (nr, na) = (rd.round(), ad.round());
            let ll = |p: f64| na * p.ln() + nr * (1.0 - p).ln();
            let l = [ll(e), ll(0.5), ll(1.0 - e)];
            let best = (0..3).max_by(|&i, &j| l[i].partial_cmp(&l[j]).unwrap()).unwrap();
            let second = (0..3).filter(|&i| i != best).map(|i| l[i]).fold(f64::NEG_INFINITY, f64::max);
            let q = 10.0 * (l[best] - second) / std::f64::consts::LN_10;
            let call = if nr + na < 1.0 || q < min_gq() { "uncertain".to_string() } else { ["0/0", "0/1", "1/1"][best].to_string() };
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

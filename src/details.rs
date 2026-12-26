//! `PREFIX.details.json` (schema `genome.lpa.details.v1`): the measurements behind the result, for
//! the figures and the tab "Details" of the result page. A file of its own, so that `PREFIX.json`
//! (schema `genome.lpa.v1`, shipped with 0.1.0) stays unchanged.
use crate::cn::{AlleleSplit, CopyNumber};
use crate::db::{Db, KIV2_BLOCK, LPA_GENE, OFFSET, SNPS, kmers};
use crate::reads::Counts;
use serde_json::{Value, json};

pub const SCHEMA: &str = "genome.lpa.details.v1";
/// width of a bin of the KIV-2 profile along the repeat unit (bases)
const PROFILE_BIN: usize = 250;

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// the value at share p of the sorted values, linear between neighbours (the usual quantile)
pub fn quantile(v: &[f64], p: f64) -> f64 {
    let h = (v.len() - 1) as f64 * p;
    let lo = h.floor() as usize;
    let hi = (lo + 1).min(v.len() - 1);
    v[lo] + (h - lo as f64) * (v[hi] - v[lo])
}

/// a box plot after Tukey: lower whisker, 25 %, median, 75 %, upper whisker; the whiskers end at
/// the furthest value within 1.5 x the interquartile range of the box
pub fn tukey(v: &[f64]) -> [f64; 5] {
    let (q1, md, q3) = (quantile(v, 0.25), quantile(v, 0.5), quantile(v, 0.75));
    let r = 1.5 * (q3 - q1);
    let lo = v.iter().copied().find(|&x| x >= q1 - r).unwrap_or(q1);
    let hi = v.iter().rev().copied().find(|&x| x <= q3 + r).unwrap_or(q3);
    [lo.min(q1), q1, md, q3, hi.max(q3)]
}

fn five(v: &mut [f64]) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    json!(tukey(v).map(r3))
}

fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// everything the page shows beyond PREFIX.json, from the counts of this run
pub fn build(db: &Db, c: &Counts, cn: &CopyNumber, split: Option<&AlleleSplit>, alleles_on: bool) -> Value {
    // every place of every KIV-2 31-mer in the window (db.kiv2 is sorted by value, not by place)
    let idx: ahash::AHashMap<u64, usize> = db.kiv2.iter().enumerate().map(|(i, &k)| (k, i)).collect();
    let mut places: Vec<Vec<usize>> = vec![vec![]; db.kiv2.len()];
    kmers(&db.window, |i, k| {
        if let Some(&j) = idx.get(&k) {
            places[j].push(i);
        }
    });
    // where the KIV-2 copies of GRCh38 start: the places of the 31-mer that is in the most copies
    // and, among those, comes first; so no 31-mer of the panel lies before the first start
    let most = places.iter().map(|p| p.len()).max().unwrap_or(0);
    let starts: Vec<usize> = places.iter().filter(|p| p.len() == most && most > 0).min_by_key(|p| p[0]).cloned().unwrap_or_default();
    let unit = if starts.len() >= 2 { (starts[starts.len() - 1] - starts[0]) / (starts.len() - 1) } else { 5_500 };

    // KIV-2 profile: copies estimated by each KIV-2 31-mer (2 x count / single-copy depth / depth of a copy, cn::copy_depth), as the
    // median per bin of its first place along the repeat unit, counted from the first 31-mer of
    // the panel; flat when every part of the repeat is present in every copy
    let first: Vec<usize> = places.iter().map(|p| p.first().copied().unwrap_or(usize::MAX)).collect();
    let s0 = first.iter().copied().min().filter(|&p| p != usize::MAX).unwrap_or(0);
    let nb = unit.div_ceil(PROFILE_BIN);
    let mut bins: Vec<Vec<f64>> = vec![vec![]; nb];
    for (j, &p) in first.iter().enumerate() {
        if p == usize::MAX || p < s0 {
            continue;
        }
        let off = (p - s0) % unit;
        if cn.norm_depth > 0.0 {
            bins[(off / PROFILE_BIN).min(nb - 1)].push(2.0 * c.kiv2[j] as f64 / cn.norm_depth / crate::cn::copy_depth());
        }
    }
    let profile: Vec<Value> = bins
        .iter_mut()
        .enumerate()
        .map(|(i, v)| json!({"start": i * PROFILE_BIN, "kmers": v.len(), "copies": if v.is_empty() { Value::Null } else { json!(r3(median(v))) }, "box": five(v)}))
        .collect();

    // depth of the 10-kb blocks of the single-copy 31-mers (the blocks that set the interval)
    let mut blocks: std::collections::BTreeMap<usize, Vec<f64>> = Default::default();
    for (i, &p) in db.norm_pos.iter().enumerate() {
        blocks.entry(p / 10_000).or_default().push(c.norm[i] as f64);
    }
    let blocks: Vec<Value> = blocks
        .iter_mut()
        .map(|(k, v)| {
            let n = v.len();
            let mean = v.iter().sum::<f64>() / n as f64;
            json!({"start": k * 10_000, "end": k * 10_000 + 9_999, "kmers": n, "depth": r3(mean), "box": five(v), "used": n >= 2000})
        })
        .collect();

    // allele markers: count / KIV-2 31-mer depth in bins of 0.02
    let mut hist = vec![0u32; 50];
    if cn.kiv2_depth > 0.0 {
        for &x in &c.markers {
            hist[((x as f64 / cn.kiv2_depth * 50.0) as usize).min(49)] += 1;
        }
    }
    let p = split.map(|a| r3(a.smaller / (a.smaller + a.larger)));

    let variants: Vec<Value> = SNPS
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (rk, ak) = &c.snp[i];
            let mut r: Vec<f64> = rk.iter().map(|&x| x as f64).collect();
            let mut a: Vec<f64> = ak.iter().map(|&x| x as f64).collect();
            json!({"id": s.id, "pos_grch38": s.pos, "reads_ref": c.snp_reads[i].0, "reads_alt": c.snp_reads[i].1,
                   "kmers_ref": rk.len(), "kmers_alt": ak.len(), "median_ref": median(&mut r), "median_alt": median(&mut a)})
        })
        .collect();

    json!({
        "schema": SCHEMA,
        "map": {"window": [OFFSET, OFFSET + db.window.len() - 1], "lpa_gene": [LPA_GENE.0, LPA_GENE.1], "kiv2_block": [KIV2_BLOCK.0, KIV2_BLOCK.1],
                "kiv2_copies_grch38": starts.iter().map(|s| OFFSET + s).collect::<Vec<_>>(), "kiv2_unit": unit},
        "kiv2_profile": {"bin": PROFILE_BIN, "bins": profile},
        "blocks": blocks,
        "alleles": {"on": alleles_on, "markers": c.markers.len(), "bin": 0.02, "histogram": hist, "split_fraction": p, "support": split.map(|a| a.support)},
        "variants": variants,
        "reads": {"read_pairs": c.pairs, "reads": c.reads, "kmers": c.kmers, "hits": c.hits,
                  "kiv2_31mers": c.kiv2.len(), "kiv2_31mers_zero": c.kiv2.iter().filter(|&&x| x == 0).count(), "norm_31mers": c.norm.len()},
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn box_after_tukey() {
        let v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
        assert_eq!(super::quantile(&v, 0.5), 4.5, "median of an even number of values");
        assert_eq!(super::tukey(&v), [1.0, 2.75, 4.5, 6.25, 8.0]);
        let w = [1.0, 10.0, 11.0, 12.0, 13.0, 14.0, 40.0];
        assert_eq!(super::tukey(&w), [10.0, 10.5, 12.0, 13.5, 14.0], "values beyond 1.5 x the box are outside the whiskers");
    }
}

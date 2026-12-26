//! Built-in reference data: the GRCh38 window chr6:160 450 000-160 700 000 (public domain), and
//! the 31-mer sets derived from it at start:
//! - KIV-2 31-mers: occur exactly six times in the window, once in each of the six KIV-2 copies of
//!   GRCh38 (spacing 5.0-6.0 kb);
//! - normalisation 31-mers: occur once in the window, inside LPA but outside the KIV-2 block;
//! - for each listed SNP the 31 reference and 31 alternative 31-mers that cover it.
//!
//! All 31-mers are canonical (the smaller of a 31-mer and its reverse complement, 2 bits a base).
use std::collections::HashMap;
use std::io::Read;

pub const K: usize = 31;
const MASK: u64 = (1u64 << (2 * K)) - 1;
/// 1-based GRCh38 position of the first base of the window
pub const OFFSET: usize = 160_450_000;
/// LPA gene (GRCh38, 1-based, inclusive) and its KIV-2 block, as in KILDA's BED files
pub const LPA_GENE: (usize, usize) = (160_531_483, 160_666_375);
pub const KIV2_BLOCK: (usize, usize) = (160_611_534, 160_646_545);
/// KIV-2 copies of GRCh38 (six), the unit the KIV-2 31-mers are counted in
pub const REF_KIV2: usize = 6;

pub struct Snp {
    pub id: &'static str,
    /// GRCh38 1-based position, reference and alternative base on the plus strand
    pub pos: usize,
    pub refb: u8,
    pub alt: u8,
    /// literature: effect of the alternative allele
    pub effect: &'static str,
}

/// the three LPA variants with replicated effects on Lp(a) (also read by KILDA)
pub const SNPS: &[Snp] = &[
    Snp { id: "rs10455872", pos: 160_589_086, refb: b'A', alt: b'G', effect: "raises Lp(a) (Clarke 2009)" },
    Snp { id: "rs3798220", pos: 160_540_105, refb: b'T', alt: b'C', effect: "raises Lp(a) (Clarke 2009)" },
    Snp { id: "rs41272114", pos: 160_585_045, refb: b'C', alt: b'T', effect: "splice-site null allele, lowers Lp(a) (Kyriakou 2014)" },
];

pub struct Db {
    pub window: Vec<u8>,
    pub kiv2: Vec<u64>,
    pub norm: Vec<u64>,
    /// GRCh38 position of each normalisation 31-mer (first base), for the block-wise uncertainty
    pub norm_pos: Vec<usize>,
    /// per SNP: reference 31-mers, alternative 31-mers
    pub snp_kmers: Vec<(Vec<u64>, Vec<u64>)>,
    /// KIV-2 allele markers: 31-mers that cover nearly all KIV-2 copies of some haplotypes and
    /// are missing in others (from the development assemblies), for the split between the alleles
    pub markers: Vec<u64>,
    /// distinct window 31-mers left out because they also occur elsewhere in GRCh38
    pub filtered: usize,
    /// per KIV-2 31-mer: is it a core 31-mer (in every KIV-2 copy of most assembled haplotypes)
    pub core: Vec<bool>,
}

/// LPA_GENOME_FILTER=0 keeps the 31-mers that also occur elsewhere in GRCh38
pub fn genome_filter_on() -> bool {
    std::env::var("LPA_GENOME_FILTER").as_deref() != Ok("0")
}

/// LPA_KIV2_CORE=0 counts the copies from all KIV-2 31-mers, as up to 0.1
pub fn core_on() -> bool {
    std::env::var("LPA_KIV2_CORE").as_deref() != Ok("0")
}

/// Core KIV-2 31-mers: those of the panel that stand in every KIV-2 copy of at least 80 % of the
/// 156 development haplotypes (lpa-wgs-validate core). The other 760 are missing in some copies
/// of many haplotypes (KIV-2 subtypes), so with them a sample with such copies counted too low and
/// one without them too high.
fn core_kmers() -> ahash::AHashSet<u64> {
    let txt = include_str!("../data/kiv2_core_31mers.txt");
    let mut v = ahash::AHashSet::new();
    for l in txt.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        kmers(l.trim().as_bytes(), |_, k| { v.insert(k); });
    }
    v
}

fn allele_markers() -> Vec<u64> {
    let txt = include_str!("../data/kiv2_allele_markers.txt");
    let mut v = vec![];
    for l in txt.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        kmers(l.trim().as_bytes(), |_, k| v.push(k));
    }
    v
}

#[inline]
fn code(b: u8) -> Option<u64> {
    match b {
        b'A' | b'a' => Some(0),
        b'C' | b'c' => Some(1),
        b'G' | b'g' => Some(2),
        b'T' | b't' => Some(3),
        _ => None,
    }
}

/// every canonical 31-mer of a sequence with its start position; 31-mers with N are skipped
pub fn kmers(s: &[u8], mut f: impl FnMut(usize, u64)) {
    let (mut fw, mut rv, mut len) = (0u64, 0u64, 0usize);
    for (i, &b) in s.iter().enumerate() {
        match code(b) {
            Some(c) => {
                fw = ((fw << 2) | c) & MASK;
                rv = (rv >> 2) | ((3 - c) << (2 * (K - 1)));
                len += 1;
                if len >= K {
                    f(i + 1 - K, fw.min(rv));
                }
            }
            None => len = 0,
        }
    }
}

pub fn window() -> Vec<u8> {
    let gz: &[u8] = include_bytes!("../data/grch38_lpa_window.fa.gz");
    let mut txt = String::new();
    flate2::read::GzDecoder::new(gz).read_to_string(&mut txt).expect("built-in window");
    txt.lines().filter(|l| !l.starts_with('>')).flat_map(|l| l.trim().bytes()).map(|b| b.to_ascii_uppercase()).collect()
}

/// 31-mers of the window that also occur elsewhere in GRCh38 (full analysis set with ALT, decoy
/// and HLA contigs): 35 931 window positions, among them 12 191 of the single-copy and 4 of the
/// KIV-2 31-mers (mostly Alu and L1 in the introns). With whole-genome FASTQ their reads come
/// from everywhere, so they are left out. LPA_GENOME_FILTER=0 keeps them (behaviour of 0.1).
fn outside_kmers(window: &[u8]) -> ahash::AHashSet<u64> {
    let mut out = ahash::AHashSet::new();
    if !genome_filter_on() {
        return out;
    }
    let gz: &[u8] = include_bytes!("../data/grch38_outside_offsets.txt.gz");
    let mut txt = String::new();
    flate2::read::GzDecoder::new(gz).read_to_string(&mut txt).expect("built-in offsets");
    let offs: ahash::AHashSet<usize> = txt.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.trim().parse().ok()).collect();
    kmers(window, |i, k| {
        if offs.contains(&i) {
            out.insert(k);
        }
    });
    out
}

impl Db {
    pub fn load() -> Db {
        let window = window();
        let mut at: HashMap<u64, Vec<usize>> = HashMap::new();
        kmers(&window, |i, k| at.entry(k).or_default().push(i));
        let outside = outside_kmers(&window);
        let mut kiv2 = vec![];
        let mut norm = vec![];
        for (&k, v) in &at {
            if outside.contains(&k) {
                continue;
            }
            if v.len() == REF_KIV2 && v.windows(2).all(|w| (5000..6000).contains(&(w[1] - w[0]))) {
                kiv2.push(k);
            }
            if v.len() == 1 {
                let p = OFFSET + v[0];
                if p >= LPA_GENE.0 && p + K - 1 <= LPA_GENE.1 && (p + K - 1 < KIV2_BLOCK.0 || p > KIV2_BLOCK.1) {
                    norm.push((p, k));
                }
            }
        }
        kiv2.sort_unstable();
        norm.sort_unstable();
        let norm_pos = norm.iter().map(|x| x.0).collect();
        let norm = norm.iter().map(|x| x.1).collect();
        let mut snp_kmers = vec![];
        for s in SNPS {
            let i = s.pos - OFFSET;
            assert_eq!(window[i], s.refb, "{}: reference base in the built-in window", s.id);
            let lo = i + 1 - K;
            let seg = &window[lo..i + K];
            let mut alt = seg.to_vec();
            alt[K - 1] = s.alt;
            let (mut r, mut a) = (vec![], vec![]);
            kmers(seg, |_, k| r.push(k));
            kmers(&alt, |_, k| a.push(k));
            // keep positions where the reference 31-mer is unique in the window and the
            // alternative 31-mer does not occur in it
            let keep: Vec<usize> = (0..r.len()).filter(|&j| at.get(&r[j]).map_or(0, |v| v.len()) == 1 && !at.contains_key(&a[j]) && !outside.contains(&r[j])).collect();
            snp_kmers.push((keep.iter().map(|&j| r[j]).collect(), keep.iter().map(|&j| a[j]).collect()));
        }
        let ck = core_kmers();
        let core = kiv2.iter().map(|k| ck.contains(k)).collect();
        Db { window, kiv2, norm, norm_pos, snp_kmers, markers: allele_markers(), filtered: outside.len(), core }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_sizes() {
        let db = Db::load();
        assert_eq!(db.window.len(), 250_001);
        // the counts the prototype was measured with
        assert_eq!(db.kiv2.len(), 2737);
        assert_eq!(db.markers.len(), 580);
        assert_eq!(db.core.iter().filter(|x| **x).count(), 1977);
        assert!(db.norm.len() > 75_000);
        for (r, a) in &db.snp_kmers {
            assert!(r.len() >= 10 && r.len() == a.len(), "{} 31-mers", r.len());
        }
    }

    #[test]
    fn canonical() {
        let s = b"ACGTTGCATGCATGCAAACCCGGGTTTACGTAGCT";
        let mut f = vec![];
        kmers(s, |_, k| f.push(k));
        let rc: Vec<u8> = s.iter().rev().map(|&b| match b { b'A' => b'T', b'C' => b'G', b'G' => b'C', _ => b'A' }).collect();
        let mut r = vec![];
        kmers(&rc, |_, k| r.push(k));
        r.reverse();
        assert_eq!(f, r);
    }
}

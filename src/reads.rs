//! Read input: counts the panel 31-mers (KIV-2, normalisation, SNP alleles) on every read of two
//! FASTQ files or of the BAM/CRAM read set. Both inputs feed the same collector, so they count the
//! same reads the same way.
use crate::db::{Db, kmers};
use ahash::AHashMap;
use std::io::{BufRead, BufReader, Read};

pub struct Counts {
    pub pairs: u64,
    pub kiv2: Vec<u32>,
    pub norm: Vec<u32>,
    /// per SNP: counts of the reference and the alternative 31-mers
    pub snp: Vec<(Vec<u32>, Vec<u32>)>,
    /// per SNP: reads whose 31-mers at the site are mostly reference, mostly alternative
    pub snp_reads: Vec<(u32, u32)>,
    /// counts of the KIV-2 allele markers
    pub markers: Vec<u32>,
    /// reads and 31-mers seen, and 31-mers that hit a KIV-2, normalisation, SNP reference, SNP
    /// alternative or allele-marker 31-mer (for the run log; a marker can also be a KIV-2 31-mer)
    pub reads: u64,
    pub kmers: u64,
    pub hits: Hits,
}

#[derive(Default, Clone, Copy, Debug, serde::Serialize)]
pub struct Hits {
    pub kiv2: u64,
    pub norm: u64,
    pub snp_ref: u64,
    pub snp_alt: u64,
    pub marker: u64,
}

/// bytes of the input files read so far, for the progress events
static READ_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

struct Counting<R>(R);

impl<R: Read> Read for Counting<R> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = self.0.read(b)?;
        READ_BYTES.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(n)
    }
}

/// progress event every 2 million pairs: bytes read of the input files against their size
struct Progress {
    total: u64,
    since: f64,
}

impl Progress {
    fn new(paths: &[&str]) -> Progress {
        let total = paths.iter().filter(|p| **p != "-").filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
        Progress { total, since: crate::runlog::secs() }
    }
    fn tick(&self, pairs: u64) {
        if pairs % 2_000_000 == 0 && pairs > 0 {
            let done = READ_BYTES.load(std::sync::atomic::Ordering::Relaxed);
            if self.total > 0 {
                crate::runlog::progress("reads", (done >> 20) as usize, (self.total >> 20).max(1) as usize, self.since);
            } else {
                crate::runlog::note("reads", &format!("{pairs} read pairs so far"));
            }
            eprintln!("[reads] {pairs} pairs");
        }
    }
}

type Fail = (&'static str, String);

#[derive(Clone, Copy)]
enum Slot {
    Kiv2(u32),
    Norm(u32),
    SnpRef(u16, u16),
    SnpAlt(u16, u16),
    None,
}

const NO_MARKER: u32 = u32::MAX;

pub struct Collector {
    /// panel slot and allele-marker index (NO_MARKER if none) of each 31-mer
    at: AHashMap<u64, (Slot, u32)>,
    c: Counts,
}

impl Collector {
    pub fn new(db: &Db) -> Collector {
        let mut at = AHashMap::new();
        for (i, &k) in db.kiv2.iter().enumerate() {
            at.insert(k, (Slot::Kiv2(i as u32), NO_MARKER));
        }
        for (i, &k) in db.norm.iter().enumerate() {
            at.insert(k, (Slot::Norm(i as u32), NO_MARKER));
        }
        for (s, (r, a)) in db.snp_kmers.iter().enumerate() {
            for (j, &k) in r.iter().enumerate() {
                at.insert(k, (Slot::SnpRef(s as u16, j as u16), NO_MARKER));
            }
            for (j, &k) in a.iter().enumerate() {
                at.insert(k, (Slot::SnpAlt(s as u16, j as u16), NO_MARKER));
            }
        }
        for (i, &k) in db.markers.iter().enumerate() {
            at.entry(k).or_insert((Slot::None, NO_MARKER)).1 = i as u32;
        }
        assert!(db.snp_kmers.len() <= 8, "at most 8 SNPs (per-read evidence array)");
        let snp = db.snp_kmers.iter().map(|(r, a)| (vec![0; r.len()], vec![0; a.len()])).collect();
        Collector { at, c: Counts { pairs: 0, kiv2: vec![0; db.kiv2.len()], norm: vec![0; db.norm.len()], snp, snp_reads: vec![(0, 0); db.snp_kmers.len()], markers: vec![0; db.markers.len()], reads: 0, kmers: 0, hits: Hits::default() } }
    }

    fn read(&mut self, s: &[u8]) {
        let c = &mut self.c;
        let at = &self.at;
        c.reads += 1;
        // per SNP: reference and alternative 31-mers of this read
        let mut ev = [(0u16, 0u16); 8];
        kmers(s, |_, k| {
            c.kmers += 1;
            let Some(&(slot, m)) = at.get(&k) else { return };
            match slot {
                Slot::Kiv2(i) => {
                    c.kiv2[i as usize] += 1;
                    c.hits.kiv2 += 1
                }
                Slot::Norm(i) => {
                    c.norm[i as usize] += 1;
                    c.hits.norm += 1
                }
                Slot::SnpRef(s, j) => {
                    c.snp[s as usize].0[j as usize] += 1;
                    c.hits.snp_ref += 1;
                    ev[s as usize].0 += 1
                }
                Slot::SnpAlt(s, j) => {
                    c.snp[s as usize].1[j as usize] += 1;
                    c.hits.snp_alt += 1;
                    ev[s as usize].1 += 1
                }
                Slot::None => {}
            }
            if m != NO_MARKER {
                c.markers[m as usize] += 1;
                c.hits.marker += 1;
            }
        });
        // one vote per read and site; a read with as many reference as alternative 31-mers there
        // does not vote
        for (n, (r, a)) in c.snp_reads.iter_mut().zip(ev) {
            if r > a {
                n.0 += 1
            } else if a > r {
                n.1 += 1
            }
        }
    }

    /// one read pair (qualities are not used)
    pub fn add(&mut self, _name: &str, s1: &[u8], _q1: &[u8], s2: &[u8], _q2: &[u8]) {
        self.c.pairs += 1;
        self.read(s1);
        self.read(s2);
    }

    pub fn finish(self) -> Counts {
        self.c
    }
}

fn open(path: &str) -> Result<Box<dyn BufRead>, Fail> {
    if path == "-" {
        return Ok(Box::new(BufReader::with_capacity(1 << 20, Counting(std::io::stdin()))));
    }
    let io = |e: std::io::Error| (if e.kind() == std::io::ErrorKind::NotFound { "LW-E010" } else { "LW-E015" }, format!("{path}: {e}"));
    let mut f = std::fs::File::open(path).map_err(io)?;
    let mut magic = [0u8; 2];
    let n = f.read(&mut magic).map_err(io)?;
    drop(f);
    let f = std::fs::File::open(path).map_err(io)?;
    if n == 2 && magic == [0x1f, 0x8b] {
        Ok(Box::new(BufReader::with_capacity(1 << 20, flate2::read::MultiGzDecoder::new(BufReader::with_capacity(1 << 20, Counting(f))))))
    } else {
        Ok(Box::new(BufReader::with_capacity(1 << 20, Counting(f))))
    }
}

fn next_rec(r: &mut dyn BufRead, buf: &mut [String; 4]) -> Result<bool, Fail> {
    for (i, b) in buf.iter_mut().enumerate() {
        b.clear();
        let n = r.read_line(b).map_err(|e| (if e.kind() == std::io::ErrorKind::InvalidData { "LW-E016" } else { "LW-E015" }, e.to_string()))?;
        if n == 0 {
            if i == 0 {
                return Ok(false);
            }
            return Err(("LW-E016", "FASTQ ends inside a record".into()));
        }
        while b.ends_with('\n') || b.ends_with('\r') {
            b.pop();
        }
    }
    if !buf[0].starts_with('@') {
        return Err(("LW-E016", format!("not a FASTQ record: {}", buf[0].chars().take(80).collect::<String>())));
    }
    Ok(true)
}

fn qname(h: &str) -> String {
    let n = h[1..].split_whitespace().next().unwrap_or("");
    n.strip_suffix("/1").or_else(|| n.strip_suffix("/2")).unwrap_or(n).to_string()
}

/// all pairs of two FASTQ files
pub fn read_fastq(db: &Db, r1: &str, r2: &str) -> Result<Counts, Fail> {
    let mut col = Collector::new(db);
    let prog = Progress::new(&[r1, r2]);
    let mut a = open(r1)?;
    let mut b = open(r2)?;
    let (mut x, mut y): ([String; 4], [String; 4]) = Default::default();
    loop {
        let ha = next_rec(&mut *a, &mut x).map_err(|(c, e)| (c, format!("{r1}: {e}")))?;
        let hb = next_rec(&mut *b, &mut y).map_err(|(c, e)| (c, format!("{r2}: {e}")))?;
        if !ha || !hb {
            if ha != hb {
                return Err(("LW-E016", format!("{r1} and {r2} have a different number of reads")));
            }
            break;
        }
        let (n1, n2) = (qname(&x[0]), qname(&y[0]));
        if n1 != n2 {
            return Err(("LW-E016", format!("{r1} and {r2} are not in the same order: read {} is {n1} in R1 and {n2} in R2", col.c.pairs + 1)));
        }
        col.add(&n1, x[1].as_bytes(), x[3].as_bytes(), y[1].as_bytes(), y[3].as_bytes());
        prog.tick(col.c.pairs);
    }
    Ok(col.finish())
}

/// every read of one FASTQ file (single-end, interleaved, or "-" for standard input): the 31-mer
/// counts do not need the pairing, so this gives the same counts as the two files of a pair
pub fn read_single(db: &Db, path: &str) -> Result<Counts, Fail> {
    let mut col = Collector::new(db);
    let prog = Progress::new(&[path]);
    let mut a = open(path)?;
    let mut x: [String; 4] = Default::default();
    let mut n: u64 = 0;
    while next_rec(&mut *a, &mut x).map_err(|(c, e)| (c, format!("{path}: {e}")))? {
        col.read(x[1].as_bytes());
        n += 1;
        if n % 2 == 0 {
            prog.tick(n / 2);
        }
    }
    col.c.pairs = n / 2;
    Ok(col.finish())
}

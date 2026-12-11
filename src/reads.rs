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
    /// panel slot and allele-marker index (NO_MARKER if none) of each 31-mer, shared by the
    /// collectors of the worker threads
    at: std::sync::Arc<AHashMap<u64, (Slot, u32)>>,
    c: Counts,
    /// `lpa-wgs extract`: every pair goes here as interleaved FASTQ instead of being counted
    dump: Option<Box<dyn std::io::Write + Send>>,
}

impl Collector {
    /// a collector that writes every pair as interleaved FASTQ (Phred+33) and counts nothing
    pub fn dump(w: Box<dyn std::io::Write + Send>) -> Collector {
        Collector { at: Default::default(), c: Counts { pairs: 0, kiv2: vec![], norm: vec![], snp: vec![], snp_reads: vec![], markers: vec![], reads: 0, kmers: 0, hits: Hits::default() }, dump: Some(w) }
    }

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
        Collector { at: std::sync::Arc::new(at), c: Counts { pairs: 0, kiv2: vec![0; db.kiv2.len()], norm: vec![0; db.norm.len()], snp, snp_reads: vec![(0, 0); db.snp_kmers.len()], markers: vec![0; db.markers.len()], reads: 0, kmers: 0, hits: Hits::default() }, dump: None }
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
        if let Some(w) = self.dump.as_mut() {
            for (s, q) in [(s1, _q1), (s2, _q2)] {
                let q: Vec<u8> = q.iter().map(|q| q + 33).collect();
                writeln!(w, "@{_name}\n{}\n+\n{}", String::from_utf8_lossy(s), String::from_utf8_lossy(&q)).expect("write FASTQ");
            }
            return;
        }
        self.c.pairs += 1;
        self.read(s1);
        self.read(s2);
    }

    pub fn finish(self) -> Counts {
        self.c
    }

    /// a collector with the same panel and zero counts (for a worker thread)
    fn fork(&self) -> Collector {
        let c = &self.c;
        let z = |v: &Vec<u32>| vec![0; v.len()];
        Collector {
            at: self.at.clone(),
            c: Counts { pairs: 0, kiv2: z(&c.kiv2), norm: z(&c.norm), snp: c.snp.iter().map(|(r, a)| (z(r), z(a))).collect(), snp_reads: vec![(0, 0); c.snp_reads.len()], markers: z(&c.markers), reads: 0, kmers: 0, hits: Hits::default() },
            dump: None,
        }
    }

    /// add the counts of a worker; counts are sums over reads, so the order does not matter and
    /// the result is the same for every number of threads
    fn merge(&mut self, o: Counts) {
        let c = &mut self.c;
        let add = |a: &mut Vec<u32>, b: &[u32]| a.iter_mut().zip(b).for_each(|(x, y)| *x += y);
        c.pairs += o.pairs;
        c.reads += o.reads;
        c.kmers += o.kmers;
        add(&mut c.kiv2, &o.kiv2);
        add(&mut c.norm, &o.norm);
        add(&mut c.markers, &o.markers);
        for (a, b) in c.snp.iter_mut().zip(&o.snp) {
            add(&mut a.0, &b.0);
            add(&mut a.1, &b.1);
        }
        for (a, b) in c.snp_reads.iter_mut().zip(&o.snp_reads) {
            a.0 += b.0;
            a.1 += b.1;
        }
        let (h, g) = (&mut c.hits, o.hits);
        h.kiv2 += g.kiv2;
        h.norm += g.norm;
        h.snp_ref += g.snp_ref;
        h.snp_alt += g.snp_alt;
        h.marker += g.marker;
    }
}

/// records per batch handed from the readers to the counting threads
const BATCH: usize = 4096;

/// one batch of records of one file: read names (pair mode) and sequences, packed
#[derive(Default)]
struct Batch {
    names: Vec<String>,
    seq: Vec<u8>,
    ends: Vec<usize>,
}

/// reads a FASTQ file in a thread of its own and sends batches; an error ends the stream
fn reader(path: String, names: bool) -> std::sync::mpsc::Receiver<Result<Batch, Fail>> {
    let (tx, rx) = std::sync::mpsc::sync_channel(8);
    std::thread::spawn(move || {
        let mut r = match open(&path) {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.send(Err(e));
                return;
            }
        };
        let mut x: [String; 4] = Default::default();
        loop {
            let mut b = Batch::default();
            while b.ends.len() < BATCH {
                match next_rec(&mut *r, &mut x) {
                    Ok(true) => {
                        if names {
                            b.names.push(qname(&x[0]));
                        }
                        b.seq.extend_from_slice(x[1].as_bytes());
                        b.ends.push(b.seq.len());
                    }
                    Ok(false) => break,
                    Err((c, e)) => {
                        let _ = tx.send(Err((c, format!("{path}: {e}"))));
                        return;
                    }
                }
            }
            let last = b.ends.len() < BATCH;
            if !b.ends.is_empty() && tx.send(Ok(b)).is_err() {
                return;
            }
            if last {
                return;
            }
        }
    });
    rx
}

/// counting threads: each takes batches (one or two files' worth of reads) and counts them in a
/// collector of its own; the counts are merged at the end
struct Pool {
    tx: Option<std::sync::mpsc::SyncSender<Vec<Batch>>>,
    handles: Vec<std::thread::JoinHandle<Counts>>,
}

impl Pool {
    fn new(col: &Collector, threads: usize) -> Pool {
        let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<Batch>>(2 * threads);
        let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
        let handles = (0..threads.max(1))
            .map(|_| {
                let mut w = col.fork();
                let rx = rx.clone();
                std::thread::spawn(move || {
                    loop {
                        let job = rx.lock().unwrap().recv();
                        let Ok(bs) = job else { break };
                        let n = bs[0].ends.len();
                        for b in &bs {
                            let mut s = 0;
                            for &e in &b.ends {
                                w.read(&b.seq[s..e]);
                                s = e;
                            }
                        }
                        if bs.len() == 2 {
                            w.c.pairs += n as u64;
                        }
                    }
                    w.c
                })
            })
            .collect();
        Pool { tx: Some(tx), handles }
    }
    fn send(&self, b: Vec<Batch>) {
        self.tx.as_ref().unwrap().send(b).expect("counting thread");
    }
    fn finish(mut self, col: &mut Collector) {
        self.tx = None;
        for h in self.handles.drain(..) {
            col.merge(h.join().expect("counting thread"));
        }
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

/// all pairs of two FASTQ files: one reader thread per file, `threads` counting threads
pub fn read_fastq(db: &Db, r1: &str, r2: &str, threads: usize) -> Result<Counts, Fail> {
    let mut col = Collector::new(db);
    let prog = Progress::new(&[r1, r2]);
    let (a, b) = (reader(r1.to_string(), true), reader(r2.to_string(), true));
    let pool = Pool::new(&col, threads);
    let mut pairs: u64 = 0;
    let res = (|| {
        loop {
            let (x, y) = (a.recv().ok().transpose()?, b.recv().ok().transpose()?);
            let (x, y) = match (x, y) {
                (None, None) => return Ok(()),
                (Some(x), Some(y)) if x.ends.len() == y.ends.len() => (x, y),
                _ => return Err(("LW-E016", format!("{r1} and {r2} have a different number of reads"))),
            };
            for (i, (n1, n2)) in x.names.iter().zip(&y.names).enumerate() {
                if n1 != n2 {
                    return Err(("LW-E016", format!("{r1} and {r2} are not in the same order: read {} is {n1} in R1 and {n2} in R2", pairs + i as u64 + 1)));
                }
            }
            let n = x.ends.len() as u64;
            pool.send(vec![x, y]);
            for p in pairs + 1..=pairs + n {
                prog.tick(p);
            }
            pairs += n;
        }
    })();
    pool.finish(&mut col);
    res.map(|_| col.finish())
}

/// every read of one FASTQ file (single-end, interleaved, or "-" for standard input): the 31-mer
/// counts do not need the pairing, so this gives the same counts as the two files of a pair
pub fn read_single(db: &Db, path: &str, threads: usize) -> Result<Counts, Fail> {
    let mut col = Collector::new(db);
    let prog = Progress::new(&[path]);
    let a = reader(path.to_string(), false);
    let pool = Pool::new(&col, threads);
    let mut n: u64 = 0;
    let res = (|| {
        while let Some(x) = a.recv().ok().transpose()? {
            let k = x.ends.len() as u64;
            pool.send(vec![x]);
            for r in n + 1..=n + k {
                if r % 2 == 0 {
                    prog.tick(r / 2);
                }
            }
            n += k;
        }
        Ok(())
    })();
    pool.finish(&mut col);
    col.c.pairs = n / 2;
    res.map(|_| col.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rc(s: &[u8]) -> Vec<u8> {
        s.iter().rev().map(|&b| match b { b'A' => b'T', b'C' => b'G', b'G' => b'C', b'T' => b'A', x => x }).collect()
    }

    /// pairs tiling the built-in window (public domain), written as R1/R2 and as one interleaved
    /// file; more than two batches, so that the split between threads is exercised
    fn files(dir: &std::path::Path) -> (String, String, String) {
        let w = Db::load().window;
        let (mut a, mut b, mut il) = (String::new(), String::new(), String::new());
        let mut i = 0;
        let mut n = 0;
        while i + 400 <= w.len() {
            let f = &w[i..i + 400];
            let (s1, s2) = (String::from_utf8(f[..150].to_vec()).unwrap(), String::from_utf8(rc(&f[250..])).unwrap());
            let q = "I".repeat(150);
            a += &format!("@r{n}/1\n{s1}\n+\n{q}\n");
            b += &format!("@r{n}/2\n{s2}\n+\n{q}\n");
            il += &format!("@r{n}/1\n{s1}\n+\n{q}\n@r{n}/2\n{s2}\n+\n{q}\n");
            i += 23;
            n += 1;
        }
        assert!(n > 2 * BATCH);
        let p = |x: &str, t: &str| {
            let p = dir.join(x);
            std::fs::write(&p, t).unwrap();
            p.to_string_lossy().into_owned()
        };
        (p("r1.fq", &a), p("r2.fq", &b), p("il.fq", &il))
    }

    fn key(c: &Counts) -> String {
        format!("{} {} {} {:?} {:?} {:?} {:?} {:?} {:?}", c.pairs, c.reads, c.kmers, c.kiv2, c.norm, c.snp, c.snp_reads, c.markers, c.hits)
    }

    #[test]
    fn same_counts_for_every_thread_number() {
        let dir = std::env::temp_dir().join(format!("lpa-wgs-threads-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (r1, r2, il) = files(&dir);
        let db = Db::load();
        let one = key(&read_fastq(&db, &r1, &r2, 1).unwrap());
        for t in [2, 3, 8] {
            assert_eq!(key(&read_fastq(&db, &r1, &r2, t).unwrap()), one, "{t} threads");
        }
        assert_eq!(key(&read_single(&db, &il, 3).unwrap()), one, "interleaved");
        // a missing mate is still an error
        let short = dir.join("short.fq");
        let t = std::fs::read_to_string(&r2).unwrap();
        std::fs::write(&short, t.lines().take(t.lines().count() - 4).collect::<Vec<_>>().join("\n") + "\n").unwrap();
        let Err(e) = read_fastq(&db, &r1, &short.to_string_lossy(), 4) else { panic!("no error for a missing mate") };
        assert!(e.1.contains("different number of reads"), "{}", e.1);
        std::fs::remove_dir_all(&dir).ok();
    }
}

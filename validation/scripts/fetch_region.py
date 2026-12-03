#!/usr/bin/env python3
# LPA region of one assembly haplotype: the contig that the assembly-to-GRCh38 BAM maps across both
# anchors (chr6:160 525 000 and 160 685 000) is cut there from the indexed assembly FASTA and written
# plus-strand to truth/seq/SAMPLE.hHAP.fa. The truth itself is computed by `lpa-wgs-validate truth`.
# Usage: fetch_region.py SAMPLE HAP BAM_URL FASTA_URL[,FASTA_URL...]   (needs samtools and curl)
import sys, subprocess, re, statistics, collections, os
S, H, BAM, FA = sys.argv[1:5]   # sample, hap (1/2), bam url, fasta url
AL, AR = 160_525_000, 160_685_000
def sh(c): return subprocess.run(c, shell=True, capture_output=True, text=True).stdout
recs = []
for l in sh(f'samtools view "{BAM}" chr6:{AL}-{AR}').splitlines():
    f = l.split('\t'); flag = int(f[1])
    if flag & 4: continue
    recs.append((f[0], flag, int(f[3]), f[5]))
fai = {}
for cand in FA.split(','):
    d = {l.split('\t')[0]: int(l.split('\t')[1]) for l in sh(f'curl -sS "{cand}.fai"').splitlines() if '\t' in l}
    if any(r[0] in d for r in recs): fai = d; FA = cand; break
def qpos(rec, rp):
    name, flag, pos, cig = rec
    ops = re.findall(r'(\d+)([MIDNSHP=X])', cig)
    q = 0; r = pos
    for n, o in ops:
        n = int(n)
        if o in 'SH' : q += n; continue
        if o in 'M=X':
            if r <= rp < r + n: q += rp - r; break
            q += n; r += n
        elif o in 'DN':
            if r <= rp < r + n: return None
            r += n
        elif o == 'I': q += n
    else: return None
    L = fai[name]
    return (L - 1 - q) if flag & 16 else q, bool(flag & 16)
def find(rp):
    hits = [(r[0],) + x for r in recs if (x := qpos(r, rp))]
    return hits
hl, hr = find(AL), find(AR)
out = [S, H]
pair = [(a, b) for a in hl for b in hr if a[0] == b[0] and a[2] == b[2]]
if len(pair) != 1:
    print('\t'.join(out + ['unresolved', f'left={len(hl)} right={len(hr)} same={len(pair)}']), flush=True); sys.exit()
(c, ql, rev), (_, qr, _) = pair[0]
a, b = min(ql, qr), max(ql, qr)
seq = ''.join(x.strip() for x in sh(f'samtools faidx "{FA}" "{c}:{a+1}-{b+1}"').splitlines()[1:]).upper()
if len(seq) < 100000:
    print('\t'.join(out + ['unresolved', f'short sequence {len(seq)}']), flush=True); sys.exit()
if rev: seq = seq[::-1].translate(str.maketrans('ACGT', 'TGCA'))
os.makedirs('truth/seq', exist_ok=True)
open(f'truth/seq/{S}.h{H}.fa', 'w').write(f'>{S}.h{H} {c}:{a+1}-{b+1} {"-" if rev else "+"}\n{seq}\n')
print('\t'.join(out + ['written', c, str(len(seq))]), flush=True)

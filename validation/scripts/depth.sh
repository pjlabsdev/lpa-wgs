#!/bin/bash
# depth robustness: keep a fixed pseudo-random fraction of read pairs (same pairs in R1 and R2),
# run lpa-wgs and KILDA on them. Usage: depth.sh FRACTION_PER_MILLE SAMPLE...
# run from the working folder of extract_reads.sh and baselines.sh (reads in sr/, KILDA in kilda/)
f=$1; shift; K=kilda/data/kmers_GRCh38_LPA_k31
mkdir -p ds/$f/lpa ds/$f/kilda ds/$f/tmp
for s in "$@"; do
  [ -s ds/$f/lpa/$s.tsv ] && [ -s ds/$f/kilda/$s/kilda_kiv2_CNs/kilda_kiv2.CNs ] && continue
  for r in R1 R2; do
    zcat sr/$s.$r.fq.gz | awk -v f=$f 'BEGIN{srand(7)} NR%4==1{i++; keep=((i*2654435761)%1000003)%1000 < f} keep' | gzip -1 > ds/$f/tmp/$s.$r.fq.gz
  done
  ${LPA_WGS:-lpa-wgs} ds/$f/tmp/$s.R1.fq.gz ds/$f/tmp/$s.R2.fq.gz ds/$f/lpa/$s 2>/dev/null
  w=ds/$f/kilda/$s; mkdir -p $w; cp kilda_out/$s/NORM_KIV2_kmers.fasta $w/
  jellyfish count -t 2 -m 31 -s 100M -C -o $w/$s.kmers --if=$w/NORM_KIV2_kmers.fasta <(zcat ds/$f/tmp/$s.R1.fq.gz ds/$f/tmp/$s.R2.fq.gz)
  (cd $w && jellyfish dump $s.kmers -c -t > $s.counts && rm -f $s.kmers && echo -e "$s\t$PWD/$s.counts" > counts.list && python3 ../../../../kilda/bin/kilda.py -c counts.list -o kilda_kiv2_CNs/ -v -p -k ../../../../$K/KIV2_hg38_kmers_6copies_specific.tsv -l ../../../../$K/LPA_hg38_kmers_1copies_specific.tsv -r ../../../../kilda/data/lpa_three_rsids.tsv > kilda.log 2>&1)
  rm -f ds/$f/tmp/$s.*
done

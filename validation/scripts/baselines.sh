#!/bin/bash
# Baseline for one sample on the same extracted reads (after extract_reads.sh), in the work folder:
# KILDA (github.com/HCL-HUBL/KILDA, commit 74075935a895787e2d58b0663f7f2dcf771da21c, cloned to
#   ./kilda): the jellyfish 2.3.1 and kilda.py commands of its kilda.nf, without Nextflow, with its
#   GRCh38 k-mer files -> kilda_out/S/kilda_kiv2_CNs/kilda_kiv2.CNs
s=$1; K=kilda/data/kmers_GRCh38_LPA_k31; mkdir -p kilda_out
w=kilda_out/$s; mkdir -p $w; cd $w
awk '{ print ">KIV2_"NR"\n"$1 }' ../../$K/KIV2_hg38_kmers_6copies_specific.tsv > NORM_KIV2_kmers.fasta
awk '{ print ">NORM_"NR"\n"$1 }' ../../$K/LPA_hg38_kmers_1copies_specific.tsv >> NORM_KIV2_kmers.fasta
awk '{ print ">"$1"_ref\n"$2"\n>"$1"_alt\n"$3 }' ../../kilda/data/lpa_three_rsids.tsv >> NORM_KIV2_kmers.fasta
jellyfish count -t 2 -m 31 -s 100M -C -o $s.kmers --if=NORM_KIV2_kmers.fasta <(zcat -f ../../sr/$s.R1.fq.gz ../../sr/$s.R2.fq.gz) && jellyfish dump $s.kmers -c -t > $s.counts && rm -f $s.kmers
echo -e "$s\t$PWD/$s.counts" > counts.list
python3 ../../kilda/bin/kilda.py -c counts.list -o kilda_kiv2_CNs/ -v -p -k ../../$K/KIV2_hg38_kmers_6copies_specific.tsv -l ../../$K/LPA_hg38_kmers_1copies_specific.tsv -r ../../kilda/data/lpa_three_rsids.tsv > kilda.log 2>&1

#!/bin/bash
# Reads of one 1000 Genomes 30x sample (GRCh38 CRAM): the LPA window chr6:160450000-160700000 and
# all unmapped reads, as paired FASTQ sr/S.R1.fq.gz and sr/S.R2.fq.gz, plus sr/S.lpa.bam (the
# same reads as alignment, for the BAM input). Usage (in the work folder): extract_reads.sh SAMPLE   (needs samtools, curl)
T=https://1000genomes.s3.amazonaws.com/technical/reference/GRCh38_reference_genome/GRCh38_full_analysis_set_plus_decoy_hla.fa
M=$(dirname "$0")/../sources/1000g_30x_cram.tsv
s=$1; mkdir -p sr
[ -s sr/$s.R1.fq.gz ] && exit 0
r=$(grep -P "^$s\t" "$M" | head -1); d=$(echo "$r" | cut -f2); f=$(echo "$r" | cut -f3)
U="https://1000genomes.s3.amazonaws.com/1000G_2504_high_coverage/additional_698_related/data/$d/$f"
curl -sS -o /dev/null -w "%{http_code}" "$U.crai" | grep -q 200 || U="https://1000genomes.s3.amazonaws.com/1000G_2504_high_coverage/data/$d/$f"
samtools view -@2 -b -T $T -X "$U" "$U.crai" chr6:160450000-160700000 -o sr/$s.lpa.bam || exit 1
samtools view -@2 -b -T $T -X "$U" "$U.crai" '*' -o sr/$s.un.bam || exit 1
samtools cat sr/$s.lpa.bam sr/$s.un.bam | samtools view -u -F 0x900 - | samtools collate -u -O - | samtools fastq -n -1 sr/$s.R1.tmp.fq.gz -2 sr/$s.R2.tmp.fq.gz -s /dev/null -0 /dev/null - 2>/dev/null || exit 1
mv sr/$s.R1.tmp.fq.gz sr/$s.R1.fq.gz; mv sr/$s.R2.tmp.fq.gz sr/$s.R2.fq.gz
samtools index sr/$s.lpa.bam; rm -f sr/$s.un.bam

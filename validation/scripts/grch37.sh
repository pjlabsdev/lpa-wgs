#!/bin/sh
# GRCh37 input: LPA window of 1000 Genomes phase 3 low-coverage BAMs (GRCh37, 4-7x, older
# 100-bp reads; mapped reads of the window only, no unmapped reads), truth from HPRC assemblies.
# Usage: validation/scripts/grch37.sh WORKDIR  (needs samtools and lpa-wgs in PATH)
set -e
W=${1:?workdir}; mkdir -p "$W/lpa"; cd "$W"
B=https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/phase3/data
for x in HG00097:20130415 HG00099:20130415 HG00126:20121211; do
  s=${x%%:*}; d=${x#*:}
  samtools view -b -o $s.bam "$B/$s/alignment/$s.mapped.ILLUMINA.bwa.GBR.low_coverage.$d.bam" 6:160871032-161121032
  samtools index $s.bam
  lpa-wgs $s.bam lpa/$s 4
done

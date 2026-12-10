# lpa-wgs manual

lpa-wgs reads whole-genome sequencing reads and reports the LPA KIV-2 copy number, the copies of
each allele where they can be told apart, and the genotypes of rs10455872, rs3798220 and
rs41272114. Research use only.

| Page | Content |
|---|---|
| [run](run.md) | command line, inputs, threads, trace |
| [build-refpack](build-refpack.md) | the reference built in for CRAM (`lpa-wgs build-refpack`) |
| [extract](extract.md) | the read pairs taken from a BAM/CRAM as FASTQ (`lpa-wgs extract`) |
| [method](method.md) | how the numbers are computed |
| [output](output.md) | PREFIX.tsv and PREFIX.json (schema genome.lpa.v1) |
| [report](report.md) | PREFIX.report.json (genome.report.v1) and the page PREFIX.html |
| [log](log.md) | run log PREFIX.log.jsonl / .log.txt (schema genome.log.v1) |
| [mcp](mcp.md) | MCP server for agents (`lpa-wgs mcp`) |
| [diag](diag.md) | diagnostic package (`lpa-wgs diag`) |
| [update](update.md) | newer release from GitHub (`lpa-wgs update`) |
| [switches](switches.md) | environment variables |
| [errors](errors.md) | error codes |
| [validate](validate.md) | `lpa-wgs-validate`: truth and accuracy |

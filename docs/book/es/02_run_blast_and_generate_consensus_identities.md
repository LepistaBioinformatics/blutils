# Ejecutar BLAST y generar identidades taxonómicas de consenso

<!-- blutils:param label="Directorio de la base de datos" default="blutils_db" -->
<!-- blutils:param label="Ejecución de SRA" default="SRR20752596" -->
<!-- blutils:param label="Directorio de resultados" default="output" -->

A partir de la base de datos de Blutils, podemos ejecutar BLAST y generar las
identidades taxonómicas de consenso con un solo comando.

Consulta `blu blastn run-with-consensus --help` para más información. La salida
esperada del comando de ayuda es:

```bash
Run blast and generate consensus identities

Usage: blu blastn run-with-consensus [OPTIONS] --database <DATABASE> --tax-file <TAX_FILE> --blast-out-file <BLAST_OUT_FILE> --taxon <TAXON> --strategy <STRATEGY> [QUERY]

Arguments:
  [QUERY]
          If the value is "-", the STDIN will be used and this command will expect to receive the blutils output from the STDIN
          
          [default: -]

Options:
  -d, --database <DATABASE>
          The reference sequences system file path

  -t, --tax-file <TAX_FILE>
          The taxonomy system file path

      --blast-out-file <BLAST_OUT_FILE>
          The output directory

      --blutils-out-file <BLUTILS_OUT_FILE>
          The output file

      --out-format <OUT_FORMAT>
          The output file format

          Possible values:
          - json:  JSON format
          - jsonl: JSONL format
          - yaml:  Yaml format
          
          [default: json]

      --taxon <TAXON>
          This option checks the higher taxon which the consensus search should be based

          Possible values:
          - fungi:      Fungi cutoff values based on default Internal Transcribed Spacer (ITS) cutoffs
          - bacteria:   Bacteria cutoff values are based on default 16S rRNA cutoffs
          - eukaryotes: Eukaryotes cutoff values are based on fungal Internal Transcribed Spacer (ITS) cutoffs
          - custom:     Custom values must be provided by the user

  -c, --custom-taxon-cutoff-file <CUSTOM_TAXON_CUTOFF_FILE>
          YAML (.yaml/.yml) or JSON file with custom taxon cutoffs (required with `--taxon custom`)

      --strategy <STRATEGY>
          The strategy to be used

          Possible values:
          - cautious: Select the shortest taxonomic path to find consensus from
          - relaxed:  Select the longest taxonomic path to find consensus from

  -u, --use-taxid
          Use taxid instead of taxonomy
          
          If true, the consensus will be based on the taxid instead of the taxonomy itself.

  -f, --force-overwrite
          Case true, overwrite the output file if exists. Otherwise dispatch an error if the output file exists

  -m, --max-target-seqs <MAX_TARGET_SEQS>
          The max target sequences to be used. Default is 10

  -p, --perc-identity <PERC_IDENTITY>
          The percentage of identity to be used. Default is 80

  -q, --query-cov <QUERY_COV>
          The query coverage to be used. Default is 80

      --strand <STRAND>
          The strand to be used. Default is both
          
          [possible values: both, plus, minus]

  -e, --e-value <E_VALUE>
          The e-value to be used. Default is 0.001

  -w, --word-size <WORD_SIZE>
          The word size to be used. Default is 15

  -h, --help
          Print help (see a summary with '-h')
```

Por ahora, vamos a descargar datos de ejemplo de SRA con la herramienta
[`fastq-dump`](https://hpc.nih.gov/apps/sratoolkit.html):

```bash interactive
mkdir -p data/SRA
cd data/SRA

fastq-dump --split-files SRR20752596

cd ../..
```

Luego, ejecuta un pipeline sencillo de control de calidad con algunas
herramientas bioinformáticas comunes, como
[`trimmomatic`](http://www.usadellab.org/cms/uploads/supplementary/Trimmomatic/TrimmomaticManual_V0.32.pdf)
y [`vsearch`](https://pubmed.ncbi.nlm.nih.gov/27781170/). Para ello, usa [este
script](../pipelines/run_qc.sh) como ejemplo. Para asegurarte de que el pipeline
funcione, instala las dependencias con el script `install_deps.sh` del
directorio [`pipelines`](../pipelines).

```bash interactive
mkdir -p data
cd data
export PIPELINE_URL="https://raw.githubusercontent.com/LepistaBioinformatics/blutils/refs/heads/main/docs/book/pipelines/run_qc.sh"

curl -sSL ${PIPELINE_URL} > run_qc.sh

bash run_qc.sh ./SRA/SRR20752596_1.fastq ./SRA/SRR20752596_2.fastq

cd ..
```

El directorio de salida es `data/qc/SRR20752596` y debería tener la siguiente
estructura:

```bash
tree data/qc/SRR20752596
├── 01_fastqc
│   ├── lock.lock
│   ├── SRR20752596_1_fastqc.html
│   ├── SRR20752596_1_fastqc.zip
│   ├── SRR20752596_2_fastqc.html
│   └── SRR20752596_2_fastqc.zip
├── 02_trimming
│   ├── lock.lock
│   ├── SRR20752596_1P.fastq.gz
│   ├── SRR20752596_1U.fastq.gz
│   ├── SRR20752596_2P.fastq.gz
│   └── SRR20752596_2U.fastq.gz
├── 03_merge
│   ├── lock.lock
│   ├── SRR20752596.merged.fasta
│   ├── SRR20752596.merge.log
│   ├── SRR20752596.unmerged.forward.fastq
│   └── SRR20752596.unmerged.reverse.fastq
├── 04_dereplicate
│   ├── lock.lock
│   ├── SRR20752596.dereplicated.fasta
│   └── SRR20752596.dereplicate.log
├── 05_denoise
│   ├── lock.lock
│   ├── SRR20752596.denoised.fasta
│   └── SRR20752596.denoise.log
└── 06_chimera
    ├── lock.lock
    ├── SRR20752596.chimera.log
    └── SRR20752596.nonchimeras.fasta

7 directories, 24 files
```

El último directorio contiene las secuencias libres de quimeras en
`SRR20752596.nonchimeras.fasta`; usaremos este archivo como consulta para
BLAST y para generar las identidades de consenso. Para ello, usaremos el
comando `blu blastn run-with-consensus` de la siguiente manera:

```bash interactive
mkdir -p output

cat data/qc/SRR20752596/06_chimera/SRR20752596.nonchimeras.fasta | \
    blu \
    --log-level error \
    --threads 12 \
    blastn run-with-consensus \
    --tax-file blutils_db/tax_db/16S_ribosomal_RNA.blutils.json \
    --database blutils_db/blast_db/16S_ribosomal_RNA \
    --taxon bacteria \
    --strategy relaxed \
    --blast-out-file output/blast.out \
    --out-format json \
    --word-size 11 \
    -f | jq > output/blutils.out.json
```

Las rutas de `--tax-file` y `--database` de arriba siguen la ruta manual del
[capítulo anterior](./01_create_blutils_database.md). Para una base de datos
creada con `blu build-db download`, usa las dos rutas que ese comando imprime al
terminar, por ejemplo:

```bash interactive
    --tax-file blutils_db/16S_ribosomal_RNA.blutils.json \
    --database blutils_db/16S_ribosomal_RNA/16S_ribosomal_RNA \
```

El archivo de salida es `output/blutils.out.json` y contiene las identidades de
consenso de las secuencias de consulta, como se muestra a continuación:

```bash
{
  "results": [
    {
      "runId": "b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3",
      "query": "SRR20752596.1002_size_3",
      "taxon": {
        "reachedRank": "species-subgroup",
        "maxAllowedRank": null,
        "identifier": "bacillus-mojavensis-subgroup",
        "percIdentity": 99.356,
        "bitScore": 845.0,
        "taxonomy": "cellular-root__cellular-organisms;d__bacteria;k__bacillati;p__bacillota;c__bacilli;o__bacillales;f__bacillaceae;g__bacillus;species-group__bacillus-subtilis-group;species-subgroup__bacillus-mojavensis-subgroup",
        "mutated": false,
        "singleMatch": false,
        "consensusBeans": [
          {
            "rank": "species",
            "identifier": "bacillus-mojavensis",
            "occurrences": 4,
            "taxonomy": "cellular-root__cellular-organisms;d__bacteria;k__bacillati;p__bacillota;c__bacilli;o__bacillales;f__bacillaceae;g__bacillus;species-group__bacillus-subtilis-group;species-subgroup__bacillus-mojavensis-subgroup;s__bacillus-mojavensis",
            "accessions": [
              "NR_024693.1",
              "NR_112725.1",
              "NR_116185.1",
              "NR_118290.1"
            ]
          },
          {
            "rank": "species",
            "identifier": "bacillus-halotolerans",
            "occurrences": 3,
            "taxonomy": "cellular-root__cellular-organisms;d__bacteria;k__bacillati;p__bacillota;c__bacilli;o__bacillales;f__bacillaceae;g__bacillus;species-group__bacillus-subtilis-group;species-subgroup__bacillus-mojavensis-subgroup;s__bacillus-halotolerans",
            "accessions": [
              "NR_115063.1",
              "NR_115282.1",
              "NR_115929.1"
            ]
          }
        ]
      }
    }
  ],
  "config": {
    "isConfig": true,
    "runId": "b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3",
    "blutilsVersion": "9.0.0",
    "subjectReads": "16S_ribosomal_RNA",
    "taxon": "bacteria",
    "outFormat": "6 qseqid saccver staxid pident length mismatch gapopen qstart qend sstart send evalue bitscore",
    "maxTargetSeqs": 10,
    "percIdentity": 80,
    "queryCov": 80,
    "strand": "both",
    "eValue": 0.001,
    "wordSize": 11
  }
}
```

El campo `results` contiene las identidades taxonómicas de consenso de las
secuencias de consulta. Cada resultado contiene los siguientes campos:

- `runId`: el ID de la ejecución.
- `query`: la secuencia de consulta.
- `taxon`: la identidad taxonómica de consenso.

El campo `taxon` contiene los siguientes campos:

- `reachedRank`: el rango taxonómico más bajo que alcanzó la búsqueda de
  consenso.
- `maxAllowedRank`: el rango taxonómico más alto que permitió la búsqueda de
  consenso dado el `percIdentity` entre la consulta y la secuencia de
  referencia.
- `identifier`: el identificador de la identidad taxonómica de consenso.
- `percIdentity`: el porcentaje de identidad de la identidad taxonómica de
  consenso.
- `bitScore`: el bit score de la identidad taxonómica de consenso.
- `taxonomy`: la taxonomía de la identidad taxonómica de consenso. Puedes elegir
  entre el formato numérico y el de texto.
- `mutated`: indica si la identidad taxonómica de consenso conserva la
  taxonomía original o si fue necesario cambiar su resolución taxonómica.
- `singleMatch`: indica si la identidad taxonómica de consenso es una
  coincidencia única o si hay varias coincidencias.
- `consensusBeans`: los beans de consenso usados para generar la identidad
  taxonómica de consenso.

El campo `consensusBeans` contiene los siguientes campos:

- `rank`: el rango taxonómico.
- `identifier`: el identificador del rango taxonómico.
- `occurrences`: el número de secuencias de referencia que contienen una
  taxonomía dada.
- `taxonomy`: la taxonomía del rango taxonómico.
- `accessions`: los números de acceso de las secuencias de referencia que se
  usaron para generar la identidad taxonómica de consenso.

El campo `config` contiene la configuración del análisis.

## Reconstruir el consenso sin volver a ejecutar BLAST

`blu blastn run-with-consensus` conserva el resultado crudo de BLAST en el
archivo indicado en `--blast-out-file`. Para probar otro `--strategy` u otro
`--taxon`, vuelve a construir el consenso a partir de ese archivo con
`blu blastn build-consensus`, que no necesita BLAST+:

```bash interactive
blu blastn build-consensus output/blast.out \
    --tax-file blutils_db/tax_db/16S_ribosomal_RNA.blutils.json \
    --taxon bacteria \
    --strategy cautious \
    --blutils-out-file output/blutils-cautious
```

El resultado se escribe en `output/blutils-cautious.json`; `--out-format`
también acepta `jsonl` y `yaml`.

> Blutils define por su cuenta la extensión de ambos archivos: `.out` para
> `--blast-out-file` y la de `--out-format` para `--blutils-out-file`. Todo lo
> que venga después del último punto del nombre que indiques se reemplaza, así
> que prefiere nombres sin puntos (`blutils-cautious`, no `blutils.cautious`).

## Convertir a formato tabular

Por defecto, `Blutils` entrega los resultados en formato JSON, pero puedes
convertirlos a un formato tabular con el comando `blu blastn build-tabular`, de
la siguiente manera:

```bash interactive
cat output/blutils.out.json | \
    blu blastn build-tabular | \
    column -t | \
    less -S
```

La salida debería parecerse a la siguiente:

```bash
run-id                                query                    type         rank              identifier                            perc-identity  bit-score  taxonomy                                   >
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  consensus    species-subgroup  bacillus-mojavensis-subgroup          99.356         845        cellular-root__cellular-organisms;d__bacter>
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  blast-match  species           bacillus-mojavensis                   null           845        cellular-root__cellular-organisms;d__bacter>
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  blast-match  species           bacillus-halotolerans                 null           845        cellular-root__cellular-organisms;d__bacter>
```

Cada registro debería tener al menos dos líneas: una para la identidad
taxonómica de consenso (type: consensus) y una por cada coincidencia de BLAST
(type: blast-match).

# Executar o BLAST e gerar identidades taxonômicas de consenso

<!-- blutils:param label="Diretório do banco de dados" default="blutils_db" -->
<!-- blutils:param label="Run do SRA" default="SRR20752596" -->
<!-- blutils:param label="Diretório de resultados" default="output" -->

Com o banco de dados do Blutils em mãos, podemos executar o BLAST e gerar as
identidades taxonômicas de consenso com um único comando.

Veja `blu blastn run-with-consensus --help` para mais informações. A saída
esperada do comando de ajuda é:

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

Por ora, vamos baixar um conjunto de dados de exemplo do SRA com a ferramenta
[`fastq-dump`](https://hpc.nih.gov/apps/sratoolkit.html):

```bash interactive
mkdir -p data/SRA
cd data/SRA

fastq-dump --split-files SRR20752596

cd ../..
```

Depois, execute um pipeline simples de controle de qualidade usando algumas
ferramentas comuns de bioinformática, como o
[`trimmomatic`](http://www.usadellab.org/cms/uploads/supplementary/Trimmomatic/TrimmomaticManual_V0.32.pdf)
e o [`vsearch`](https://pubmed.ncbi.nlm.nih.gov/27781170/). Para isso, use [este
script](../pipelines/run_qc.sh) como exemplo. Para garantir que o pipeline
funcione, instale as dependências com o script `install_deps.sh`, que fica no
diretório [`pipelines`](../pipelines).

```bash interactive
mkdir -p data
cd data
export PIPELINE_URL="https://raw.githubusercontent.com/LepistaBioinformatics/blutils/refs/heads/main/docs/book/pipelines/run_qc.sh"

curl -sSL ${PIPELINE_URL} > run_qc.sh

bash run_qc.sh ./SRA/SRR20752596_1.fastq ./SRA/SRR20752596_2.fastq

cd ..
```

O diretório de saída é `data/qc/SRR20752596` e deve ter a seguinte
estrutura:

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

O último diretório contém as sequências livres de quimeras, no arquivo
`SRR20752596.nonchimeras.fasta`; vamos usar esse arquivo como query para o
BLAST e para a geração das identidades de consenso. Para isso, usaremos o
comando `blu blastn run-with-consensus` da seguinte forma:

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

Os caminhos de `--tax-file` e `--database` acima seguem o caminho manual do
[capítulo anterior](./01_create_blutils_database.md). Para um banco de dados
criado com `blu build-db download`, use os dois caminhos que esse comando
imprime ao terminar, por exemplo:

```bash interactive
    --tax-file blutils_db/16S_ribosomal_RNA.blutils.json \
    --database blutils_db/16S_ribosomal_RNA/16S_ribosomal_RNA \
```

O arquivo de saída é `output/blutils.out.json` e contém as identidades de
consenso das sequências query, como a seguir:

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

O campo `results` contém as identidades taxonômicas de consenso das sequências
query. Cada resultado contém os seguintes campos:

- `runId`: O ID da execução.
- `query`: A sequência query.
- `taxon`: A identidade taxonômica de consenso.

O campo `taxon` contém os seguintes campos:

- `reachedRank`: O nível taxonômico mais baixo alcançado pela busca de
  consenso.
- `maxAllowedRank`: O nível taxonômico mais alto permitido pela busca de
  consenso, dado o `percIdentity` do par query/subject.
- `identifier`: O identificador da identidade taxonômica de consenso.
- `percIdentity`: O percentual de identidade da identidade taxonômica de
  consenso.
- `bitScore`: O bit score da identidade taxonômica de consenso.
- `taxonomy`: A taxonomia da identidade taxonômica de consenso. Você pode
  escolher entre os formatos numérico e textual.
- `mutated`: Indica se a identidade taxonômica de consenso é a taxonomia
  original ou se a resolução taxonômica precisou ser alterada.
- `singleMatch`: Indica se a identidade taxonômica de consenso vem de uma
  correspondência única ou se há várias correspondências.
- `consensusBeans`: Os beans de consenso usados para gerar a identidade
  taxonômica de consenso.

O campo `consensusBeans` contém os seguintes campos:

- `rank`: O nível taxonômico.
- `identifier`: O identificador do nível taxonômico.
- `occurrences`: O número de sequências subject que contêm uma dada taxonomia.
- `taxonomy`: A taxonomia do nível taxonômico.
- `accessions`: Os números de acesso das sequências subject usadas para gerar
  a identidade taxonômica de consenso.

O campo `config` contém a configuração da análise.

## Reconstruir o consenso sem executar o BLAST de novo

`blu blastn run-with-consensus` guarda o resultado bruto do BLAST no arquivo
indicado em `--blast-out-file`. Para testar outra `--strategy` ou outro
`--taxon`, reconstrua o consenso a partir desse arquivo com
`blu blastn build-consensus`, que não precisa do BLAST+:

```bash interactive
blu blastn build-consensus output/blast.out \
    --tax-file blutils_db/tax_db/16S_ribosomal_RNA.blutils.json \
    --taxon bacteria \
    --strategy cautious \
    --blutils-out-file output/blutils-cautious
```

O resultado é gravado em `output/blutils-cautious.json`; `--out-format` também
aceita `jsonl` e `yaml`.

> O próprio Blutils define a extensão dos dois arquivos: `.out` para
> `--blast-out-file` e a de `--out-format` para `--blutils-out-file`.
> Tudo o que vier depois do último ponto do nome informado é substituído; por
> isso, prefira nomes sem pontos (`blutils-cautious`, e não `blutils.cautious`).

## Converter para o formato tabular

Por padrão, o `Blutils` grava os resultados em JSON, mas você pode convertê-los
para um formato tabular com o comando `blu blastn build-tabular`, assim:

```bash interactive
cat output/blutils.out.json | \
    blu blastn build-tabular | \
    column -t | \
    less -S
```

A saída deve ser parecida com a seguinte:

```bash
run-id                                query                    type         rank              identifier                            perc-identity  bit-score  taxonomy                                   >
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  consensus    species-subgroup  bacillus-mojavensis-subgroup          99.356         845        cellular-root__cellular-organisms;d__bacter>
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  blast-match  species           bacillus-mojavensis                   null           845        cellular-root__cellular-organisms;d__bacter>
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  blast-match  species           bacillus-halotolerans                 null           845        cellular-root__cellular-organisms;d__bacter>
```

Cada registro deve conter pelo menos duas linhas: uma para a identidade
taxonômica de consenso (type: consensus) e uma para cada correspondência do
BLAST (type: blast-match).

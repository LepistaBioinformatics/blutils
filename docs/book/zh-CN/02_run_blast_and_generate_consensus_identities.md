# 运行 BLAST 并生成共识分类鉴定结果

<!-- blutils:param label="数据库目录" default="blutils_db" -->
<!-- blutils:param label="SRA 运行编号" default="SRR20752596" -->
<!-- blutils:param label="结果目录" default="output" -->

有了 Blutils 数据库，只需一条命令就可以运行 BLAST 并生成共识分类鉴定结果。

更多信息请参阅 `blu blastn run-with-consensus --help`。该帮助命令的预期输出如下：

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

这里我们先用 [`fastq-dump`](https://hpc.nih.gov/apps/sratoolkit.html) 工具下载一份 SRA 示例数据：

```bash interactive
mkdir -p data/SRA
cd data/SRA

fastq-dump --split-files SRR20752596

cd ../..
```

然后，用 [`trimmomatic`](http://www.usadellab.org/cms/uploads/supplementary/Trimmomatic/TrimmomaticManual_V0.32.pdf) 和 [`vsearch`](https://pubmed.ncbi.nlm.nih.gov/27781170/) 等常用的生物信息学工具运行一个简单的质量控制流程。可以参照[这个脚本](../pipelines/run_qc.sh)来做。为确保流程能够正常运行，请使用 [`pipelines`](../pipelines) 目录中的 `install_deps.sh` 脚本安装所需的依赖。

```bash interactive
mkdir -p data
cd data
export PIPELINE_URL="https://raw.githubusercontent.com/LepistaBioinformatics/blutils/refs/heads/main/docs/book/pipelines/run_qc.sh"

curl -sSL ${PIPELINE_URL} > run_qc.sh

bash run_qc.sh ./SRA/SRR20752596_1.fastq ./SRA/SRR20752596_2.fastq

cd ..
```

输出目录为 `data/qc/SRR20752596`，其结构应如下所示：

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

最后一个目录中的 `SRR20752596.nonchimeras.fasta` 包含已去除嵌合体的序列，我们将把这个文件作为查询序列，用于 BLAST 比对和共识分类鉴定。为此，按如下方式使用 `blu blastn run-with-consensus` 命令：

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

上面的 `--tax-file` 和 `--database` 路径对应的是[上一章](./01_create_blutils_database.md)中的手动途径。如果数据库是用 `blu build-db download` 创建的，请使用该命令执行完毕时打印的两个路径，例如：

```bash interactive
    --tax-file blutils_db/16S_ribosomal_RNA.blutils.json \
    --database blutils_db/16S_ribosomal_RNA/16S_ribosomal_RNA \
```

输出文件为 `output/blutils.out.json`，其中包含各查询序列的共识分类鉴定结果，如下所示：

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

`results` 字段包含各查询序列的共识分类鉴定结果。每条结果包含以下字段：

- `runId`：运行 ID。
- `query`：查询序列。
- `taxon`：共识分类鉴定结果。

`taxon` 字段包含以下字段：

- `reachedRank`：共识搜索所达到的最低分类等级。
- `maxAllowedRank`：根据查询序列与目标序列之间的 `percIdentity`，共识搜索所允许的最高分类等级。
- `identifier`：共识分类鉴定结果的标识符。
- `percIdentity`：共识分类鉴定结果的一致性百分比。
- `bitScore`：共识分类鉴定结果的比特得分。
- `taxonomy`：共识分类鉴定结果的分类。用户可以在数字格式和字符串格式之间选择。
- `mutated`：共识分类鉴定结果是保持了原始分类，还是其分类分辨率经过了必要的调整。
- `singleMatch`：共识分类鉴定结果是唯一匹配，还是存在多个匹配。
- `consensusBeans`：用于生成共识分类鉴定结果的共识 bean。

`consensusBeans` 字段包含以下字段：

- `rank`：分类等级。
- `identifier`：该分类等级的标识符。
- `occurrences`：具有该分类的目标序列数。
- `taxonomy`：该分类等级的分类。
- `accessions`：用于生成共识分类鉴定结果的目标序列的登录号。

`config` 字段包含本次分析的配置。

## 无需重新运行 BLAST 即可重建共识

`blu blastn run-with-consensus` 会把原始的 BLAST 结果保存在 `--blast-out-file` 指定的文件中。如果想换用另一种 `--strategy` 或 `--taxon`，可以用 `blu blastn build-consensus` 基于该文件重新构建共识，这一步不需要 BLAST+：

```bash interactive
blu blastn build-consensus output/blast.out \
    --tax-file blutils_db/tax_db/16S_ribosomal_RNA.blutils.json \
    --taxon bacteria \
    --strategy cautious \
    --blutils-out-file output/blutils-cautious
```

结果会写入 `output/blutils-cautious.json`；`--out-format` 也接受 `jsonl` 和 `yaml`。

> 这两个文件的扩展名都由 Blutils 自行设定：`--blast-out-file` 为 `.out`，`--blutils-out-file` 则采用 `--out-format` 对应的扩展名。你给出的文件名中最后一个点之后的内容都会被替换，因此建议使用不含点的名称（用 `blutils-cautious`，而不是 `blutils.cautious`）。

## 转换为表格格式

`Blutils` 默认以 JSON 格式输出结果，但用户可以按如下方式用 `blu blastn build-tabular` 命令将其转换为表格格式：

```bash interactive
cat output/blutils.out.json | \
    blu blastn build-tabular | \
    column -t | \
    less -S
```

输出应与下面的内容类似：

```bash
run-id                                query                    type         rank              identifier                            perc-identity  bit-score  taxonomy                                   >
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  consensus    species-subgroup  bacillus-mojavensis-subgroup          99.356         845        cellular-root__cellular-organisms;d__bacter>
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  blast-match  species           bacillus-mojavensis                   null           845        cellular-root__cellular-organisms;d__bacter>
b324fab1-a9b7-4cdb-b1f3-f8f35b6b22b3  SRR20752596.1002_size_3  blast-match  species           bacillus-halotolerans                 null           845        cellular-root__cellular-organisms;d__bacter>
```

每条记录应至少包含两行：一行是共识分类鉴定结果（type: consensus），另外每个 BLAST 匹配各占一行（type: blast-match）。

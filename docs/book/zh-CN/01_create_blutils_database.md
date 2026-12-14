# 创建 Blutils 数据库

<!-- blutils:param label="数据库目录" default="blutils_db" -->

Blutils 是对 blastn 的封装，因此构建 Blutils 数据库时既需要一个 BLAST 数据库，也需要 NCBI 的分类信息。

## 快速途径：下载标准的标记基因数据库

Blutils 内置了一份目录，收录了 NCBI 以现成 BLAST 数据库形式发布的标记基因数据库（16S、ITS、18S、28S、LSU 和 SSU）。用以下命令列出它们：

```bash
blu build-db list
```

```bash
ID                    MARKER  GROUP                 TAXON       DESCRIPTION
ncbi-16s              16S     Bacteria and Archaea  bacteria    16S ribosomal RNA from Bacteria and Archaea type strains
ncbi-lsu-prokaryotes  LSU     Bacteria and Archaea  bacteria    Large subunit ribosomal RNA (23S) from Prokaryotes
ncbi-its-fungi        ITS     Fungi                 fungi       Internal transcribed spacer region (ITS) from Fungi type and reference material
ncbi-18s-fungi        18S     Fungi                 fungi       18S ribosomal RNA (SSU) from Fungi type and reference material
ncbi-28s-fungi        28S     Fungi                 fungi       28S ribosomal RNA (LSU) from Fungi type and reference material
ncbi-its-eukaryotes   ITS     Eukaryotes            eukaryotes  Internal transcribed spacer region (ITS) from Eukaryotes
ncbi-ssu-eukaryotes   SSU     Eukaryotes            eukaryotes  Small subunit ribosomal RNA (18S) from Eukaryotes
ncbi-lsu-eukaryotes   LSU     Eukaryotes            eukaryotes  Large subunit ribosomal RNA (28S) from Eukaryotes
```

`--marker ITS` 只保留一种标记基因；`--remote` 会补充从 NCBI 读取的当前序列数、下载大小和最近更新日期；`--format json` 则以 JSON 格式输出该列表。同一份目录也可以在[在线查看器](https://lepistabioinformatics.github.io/blutils-ui/)的“数据库”页面中浏览，该页面还会针对你选中的数据库给出下文中的各条命令。

然后按 id 下载其中一个：

```bash interactive
blu build-db download ncbi-16s -o blutils_db
```

这一条命令会下载 BLAST 数据库和 NCBI taxonomy dump，用 NCBI 公布的 MD5 校验和对两者进行校验，将它们解压，并构建 Blutils 分类数据库。主机上需要有 `curl`、`tar` 和 NCBI BLAST+。taxonomy dump 的下载量较大（压缩后约 175 MB，解压后约 2.4 GB）。最终的输出目录如下：

```bash interactive
blutils_db/
├── archives/                        # the downloaded .tar.gz files
├── 16S_ribosomal_RNA/               # the BLAST database
├── new_taxdump/                     # the NCBI taxonomy dump
├── 16S_ribosomal_RNA.blutils.json   # the Blutils taxonomy database
├── 16S_ribosomal_RNA.non-mapped.tsv # taxids that could not be mapped
└── ncbi-16s.manifest.json           # source URLs, checksums and versions
```

命令执行完毕后，会打印出使用这些文件的 `blu blastn run-with-consensus` 调用：

```bash interactive
blu blastn run-with-consensus query.fna \
    -d blutils_db/16S_ribosomal_RNA/16S_ribosomal_RNA \
    -t blutils_db/16S_ribosomal_RNA.blutils.json \
    --taxon bacteria --strategy cautious \
    --blast-out-file blast.out --blutils-out-file result
```

常用选项：

- `--skip-build`：下载并解压后即停止，此时不需要 BLAST+。
- `--force`：重新下载、解压并构建。不加该选项时，与 NCBI 校验和仍然一致的压缩包不会被重新下载，因此以后再次运行该命令时，只会获取 NCBI 更新过的内容。
- `--drop-non-linnaean-taxonomies`、`--skip-taxid` 和 `--replace-rank` 会传递给构建步骤，其行为与 `blu build-db blu` 中的相同（见下文）。

多个数据库可以共用同一个输出目录：taxonomy dump 只会下载一次。

本章余下部分介绍手动途径。如果要基于目录中没有的 BLAST 数据库构建 Blutils 数据库，仍然需要采用这种方式。

## 手动途径

下面介绍如何基于 NCBI taxonomy dump 文件（可从 NCBI FTP 获取，见[此处](https://ftp.ncbi.nlm.nih.gov/pub/taxonomy/new_taxdump/new_taxdump.tar.gz)）和官方的 16S 数据库（可从 NCBI FTP 获取，见[此处](https://ftp.ncbi.nlm.nih.gov/blast/db/16S_ribosomal_RNA.tar.gz)）创建 Blutils 数据库。

## 下载并解压数据库

首先，创建一个用于存放数据库的目录：

```bash interactive
mkdir -p blutils_db/{new_taxdump,blast_db,tax_db}
```

然后，下载 NCBI taxonomy dump 文件和 16S 数据库：

```bash interactive
curl ftp://ftp.ncbi.nlm.nih.gov/pub/taxonomy/new_taxdump/new_taxdump.tar.gz \
    --output blutils_db/new_taxdump/new_taxdump.tar.gz

curl ftp://ftp.ncbi.nlm.nih.gov/pub/taxonomy/new_taxdump/new_taxdump.tar.gz.md5 \
    --output blutils_db/new_taxdump/new_taxdump.tar.gz.md5

curl ftp://ftp.ncbi.nlm.nih.gov/blast/db/16S_ribosomal_RNA.tar.gz \
    --output blutils_db/blast_db/16S_ribosomal_RNA.tar.gz

curl ftp://ftp.ncbi.nlm.nih.gov/blast/db/16S_ribosomal_RNA.tar.gz.md5 \
    --output blutils_db/blast_db/16S_ribosomal_RNA.tar.gz.md5
```

校验已下载文件的完整性：

```bash interactive
cd blutils_db/new_taxdump
md5sum -c new_taxdump.tar.gz.md5

cd ../blast_db
md5sum -c 16S_ribosomal_RNA.tar.gz.md5

cd ../..
```

如果文件已损坏，请重新下载。

现在，解压 16S 数据库：

```bash interactive
tar -xzf blutils_db/blast_db/16S_ribosomal_RNA.tar.gz -C blutils_db/blast_db
```

输出目录中应包含以下文件：

```bash
total 278M
-rw-rw-r-- 1 sgelias sgelias 1.4M May 24 06:36 16S_ribosomal_RNA.ndb
-rw-rw-r-- 1 sgelias sgelias 4.2M May 24 06:36 16S_ribosomal_RNA.nhr
-rw-rw-r-- 1 sgelias sgelias 319K May 24 06:36 16S_ribosomal_RNA.nin
-rw-rw-r-- 1 sgelias sgelias 216K May 24 06:36 16S_ribosomal_RNA.nnd
-rw-rw-r-- 1 sgelias sgelias  908 May 24 06:36 16S_ribosomal_RNA.nni
-rw-rw-r-- 1 sgelias sgelias 107K May 24 06:36 16S_ribosomal_RNA.nog
-rw-rw-r-- 1 sgelias sgelias 536K May 24 06:36 16S_ribosomal_RNA.nos
-rw-rw-r-- 1 sgelias sgelias 320K May 24 06:36 16S_ribosomal_RNA.not
-rw-rw-r-- 1 sgelias sgelias 9.6M May 24 06:36 16S_ribosomal_RNA.nsq
-rw-rw-r-- 1 sgelias sgelias 664K May 24 06:36 16S_ribosomal_RNA.ntf
-rw-rw-r-- 1 sgelias sgelias 191K May 24 06:36 16S_ribosomal_RNA.nto
-rw-rw-r-- 1 sgelias sgelias 162M May 24 06:36 taxdb.btd
-rw-rw-r-- 1 sgelias sgelias  18M May 24 06:36 taxdb.bti
-rw-rw-r-- 1 sgelias sgelias  82M May 24 06:36 taxonomy4blast.sqlite3
```

接着解压 taxdump：

```bash interactive
tar -xzf blutils_db/new_taxdump/new_taxdump.tar.gz -C blutils_db/new_taxdump
```

输出目录中应包含以下文件：

```bash
total 1.9G
-rw-r--r-- 1 sgelias sgelias  19M May 25 19:38 citations.dmp
-rw-r--r-- 1 sgelias sgelias 6.2M May 25 19:36 delnodes.dmp
-rw-r--r-- 1 sgelias sgelias  452 May 25 19:31 division.dmp
-rw-r--r-- 1 sgelias sgelias  51K May 25 19:38 excludedfromtype.dmp
-rw-r--r-- 1 sgelias sgelias 714M May 25 19:36 fullnamelineage.dmp
-rw-r--r-- 1 sgelias sgelias 4.9K May 25 19:31 gencode.dmp
-rw-r--r-- 1 sgelias sgelias 5.6M May 25 19:38 host.dmp
-rw-r--r-- 1 sgelias sgelias 4.6M May 25 19:36 images.dmp
-rw-r--r-- 1 sgelias sgelias 1.7M May 25 19:36 merged.dmp
-rw-r--r-- 1 sgelias sgelias 235M May 25 19:38 names.dmp
-rw-r--r-- 1 sgelias sgelias 240M May 25 19:38 nodes.dmp
-rw-r--r-- 1 sgelias sgelias 346M May 25 19:36 rankedlineage.dmp
-rw-r--r-- 1 sgelias sgelias 303M May 25 19:36 taxidlineage.dmp
-rw-r--r-- 1 sgelias sgelias  30M May 25 19:38 typematerial.dmp
-rw-r--r-- 1 sgelias sgelias 3.0K May 25 19:36 typeoftype.dmp
```

## 构建 Blutils 数据库

现在可以构建 Blutils 数据库了。首先，查看 `blu build-db` 命令有哪些可用选项：

```bash
blu build-db blu --help
```

请注意 `blu build-db` 命令之后的子命令 `blu`。之所以需要它，是因为 `blu build-db` 汇集了所有与数据库相关的命令：

```bash
Build the blast database as a pre-requisite for the blastn command

Usage: blu build-db <COMMAND>

Commands:
  blu       Build the Blutils database
  qiime2    Build QIIME database from the Blutils database
  kraken2   Build Kraken2 database from the Blutils database
  list      List the reference databases available for download
  download  Download a reference database and build its Blutils database
  help      Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

`list` 和 `download` 就是上文介绍的快速途径。`qiime2` 和 `kraken2` 用于把 Blutils 数据库转换为这两种工具各自的格式，本教程不作介绍。

此时，`blu build-db blu --help` 命令的输出应与下面的内容相近：

```bash
Build the Blutils database

Usage: blu build-db blu [OPTIONS] <BLAST_DATABASE_PATH> <TAXDUMP_DIRECTORY_PATH> <OUTPUT_FILE_PATH>

Arguments:
  <BLAST_DATABASE_PATH>
          The path to the blast database
          
          The path to the blast database that will be used to build the consensus taxonomy. The blast database should be a nucleotide database. The database should be created using the makeblastdb command from the blast package.

  <TAXDUMP_DIRECTORY_PATH>
          The path to the taxdump directory
          
          The path to the taxdump directory that contains the NCBI taxonomy database. The taxdump directory should be downloaded from the NCBI taxonomy database. The taxdump should be downloaded from the NCBI and uncompressed.

  <OUTPUT_FILE_PATH>
          The path where the output file will be saved
          
          The output file is a JSON file that contains the taxonomies database.

Options:
  -d, --drop-non-linnaean-taxonomies
          Drop non Linnaean taxonomies
          
          If this option is set, the non Linnaean taxonomies will be dropped from the taxonomy building process. The non Linnaean taxonomies are the ones that are not part of the Linnaean taxonomy system. The default value is false.

  -s, --skip-taxid <SKIP_TAXID>
          Specify taxids to be skipped Example: --skip-taxid 131567
          
          The specified taxid will be skipped in the taxonomy building process. It should be used to skip multiple taxids. Example: --skip-taxid 131567 --skip-taxid 2

  -r, --replace-rank <REPLACE_RANK>
          Replace a rank by another Example: --replace-rank 'clade=cl'. Taxdumps released before 2025 name the bacterial domain `superkingdom`; use --replace-rank 'superkingdom=d' with them. Current taxdumps already use `domain`.
          
          Multiple ranks can be replaced by using the option multiple times. Example: --replace-rank 'superkingdom=d' --replace-rank 'clade=cl'

  -h, --help
          Print help (see a summary with '-h')
```

接下来，就可以用 `blu build-db blu` 命令构建数据库：

```bash interactive
blu build-db blu \
    blutils_db/blast_db/16S_ribosomal_RNA \
    blutils_db/new_taxdump \
    blutils_db/tax_db/16S_ribosomal_RNA
```

> **NCBI 分类变更（2025 年）。** 当前的 taxdump 中已不再有 `superkingdom` 这一分类等级：Bacteria 和 Archaea 使用 `domain`，新增了 `kingdom` 等级（例如 `k__pseudomonadati`），而 `cellular organisms` 节点（taxid 131567）的分类等级为 `cellular root`。`--replace-rank 'superkingdom=d'` 对这些 taxdump 不起作用，只有较旧的 taxdump 才需要它。位于谱系开头的非林奈分类等级（如 `cellular-root`）会保留在每一条谱系中；如需去除，请使用 `--skip-taxid 131567` 或 `--drop-non-linnaean-taxonomies`。

`Blutils` 会在 `blutils_db/tax_db` 目录下创建两个文件：

- `16S_ribosomal_RNA.blutils.json`：包含分类数据库的 JSON 文件。
- `16S_ribosomal_RNA.non-mapped.tsv`：包含未能映射的序列的 TSV 文件。

`16S_ribosomal_RNA.blutils.json` 文件中的 JSON 数据库类似于下面这样：

```json
{
  "blutilsVersion": "9.0.0",
  "ignoreTaxids": null,
  "replaceRank": null,
  "dropNonLinnaeanTaxonomies": false,
  "sourceDatabase": "/absolute/path/to/blutils_db/blast_db/16S_ribosomal_RNA",
  "taxonomies": [
    {
      "taxid": 259354,
      "rank": "s",
      "numericLineage": "cellular-root__131567;d__2;k__3379134;p__200940;c__3024418;o__213118;f__3031627;g__218207;s__259354",
      "textLineage": "cellular-root__cellular-organisms;d__bacteria;k__pseudomonadati;p__thermodesulfobacteriota;c__desulfobacteria;o__desulfobacterales;f__desulfatibacillaceae;g__desulfatibacillum;s__desulfatibacillum-alkenivorans",
      "accessions": [
        {
          "accession": "NR_025795.1",
          "oid": "7093"
        }
      ]
    },
    {
      "taxid": 1006576,
      "rank": "s",
      "numericLineage": "cellular-root__131567;d__2;k__3384194;p__200918;c__188708;o__1643947;f__1643949;g__1511648;s__1006576",
      "textLineage": "cellular-root__cellular-organisms;d__bacteria;k__thermotogati;p__thermotogota;c__thermotogae;o__petrotogales;f__petrotogaceae;g__defluviitoga;s__defluviitoga-tunisiensis",
      "accessions": [
        {
          "accession": "NR_122085.1",
          "oid": "13344"
        }
      ]
    },
    ...
  ]
}
```

`taxonomies` 字段包含分类数据库。每个分类单元由 `taxid` 字段（即 NCBI TaxID）、`rank` 字段以及数字和文本两种形式的谱系来表示（用户可以任选其一使用）。`accessions` 字段包含属于该分类单元的序列的登录信息（即 `accession` 和 `oid`），也就是序列的登录号及其在 BLAST 数据库中的序号位置。

`16S_ribosomal_RNA.non-mapped.tsv` 文件包含存在于 BLAST 数据库中、但不在分类数据库中的序列。一般情况下，该文件应为空。

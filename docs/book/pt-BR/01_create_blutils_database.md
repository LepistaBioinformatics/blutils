# Criar o banco de dados do Blutils

<!-- blutils:param label="Diretório do banco de dados" default="blutils_db" -->

O Blutils é um wrapper do blastn; por isso, ele precisa de um banco de dados
do BLAST e das taxonomias do NCBI para montar o banco de dados do Blutils.

## Caminho rápido: baixar um banco de dados de marcador padrão

O Blutils traz um catálogo dos bancos de dados de marcadores que o NCBI publica
como bancos de dados BLAST prontos para uso (16S, ITS, 18S, 28S, LSU e SSU).
Liste-os com:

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

`--marker ITS` mantém um único marcador, `--remote` acrescenta o número atual
de sequências, o tamanho do download e a data da última atualização, lidos do
NCBI, e `--format json` imprime a listagem em JSON. O mesmo catálogo pode ser
consultado na página Bancos do
[visualizador online](https://lepistabioinformatics.github.io/blutils-ui/), que
também mostra os comandos abaixo para o banco de dados que você escolher.

Em seguida, baixe um deles pelo seu id:

```bash interactive
blu build-db download ncbi-16s -o blutils_db
```

Esse único comando baixa o banco de dados BLAST e o dump de taxonomia do NCBI,
confere ambos com os checksums MD5 publicados pelo NCBI, extrai os arquivos e
monta o banco de dados de taxonomia do Blutils. Ele requer `curl`, `tar` e o
NCBI BLAST+ instalados na máquina. O dump de taxonomia é um download grande
(cerca de 175 MB compactado e 2,4 GB extraído). Ao final, o diretório de saída
fica assim:

```bash interactive
blutils_db/
├── archives/                        # the downloaded .tar.gz files
├── 16S_ribosomal_RNA/               # the BLAST database
├── new_taxdump/                     # the NCBI taxonomy dump
├── 16S_ribosomal_RNA.blutils.json   # the Blutils taxonomy database
├── 16S_ribosomal_RNA.non-mapped.tsv # taxids that could not be mapped
└── ncbi-16s.manifest.json           # source URLs, checksums and versions
```

Ao terminar, o comando imprime a chamada de `blu blastn run-with-consensus`
que usa esses arquivos:

```bash interactive
blu blastn run-with-consensus query.fna \
    -d blutils_db/16S_ribosomal_RNA/16S_ribosomal_RNA \
    -t blutils_db/16S_ribosomal_RNA.blutils.json \
    --taxon bacteria --strategy cautious \
    --blast-out-file blast.out --blutils-out-file result
```

Opções úteis:

- `--skip-build` para depois de baixar e extrair; o BLAST+ não é necessário.
- `--force` baixa, extrai e monta tudo de novo. Sem essa opção, os arquivos
  que ainda conferem com o checksum do NCBI não são baixados novamente, de modo
  que executar o comando mais tarde só busca o que o NCBI atualizou.
- `--drop-non-linnaean-taxonomies`, `--skip-taxid` e `--replace-rank` são
  repassadas para a montagem e funcionam como em `blu build-db blu` (descrito
  abaixo).

Vários bancos de dados podem compartilhar o mesmo diretório de saída: o dump de
taxonomia é baixado uma única vez.

O restante deste capítulo descreve o caminho manual, que continua sendo a forma
de montar um banco de dados do Blutils a partir de um banco de dados BLAST que
não está no catálogo.

## Caminho manual

Aqui veremos como criar o banco de dados do Blutils a partir do arquivo de dump
de taxonomia do NCBI (disponível no FTP do NCBI
[aqui](https://ftp.ncbi.nlm.nih.gov/pub/taxonomy/new_taxdump/new_taxdump.tar.gz)) e do banco de dados 16S oficial
(disponível no FTP do NCBI
[aqui](https://ftp.ncbi.nlm.nih.gov/blast/db/16S_ribosomal_RNA.tar.gz)).

## Baixar e descompactar os bancos de dados

Primeiro, crie um diretório para armazenar os bancos de dados:

```bash interactive
mkdir -p blutils_db/{new_taxdump,blast_db,tax_db}
```

Depois, baixe o arquivo de dump de taxonomia do NCBI e o banco de dados 16S:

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

Verifique a integridade dos arquivos baixados:

```bash interactive
cd blutils_db/new_taxdump
md5sum -c new_taxdump.tar.gz.md5

cd ../blast_db
md5sum -c 16S_ribosomal_RNA.tar.gz.md5

cd ../..
```

Se os arquivos estiverem corrompidos, baixe-os novamente.

Agora, descompacte o banco de dados 16S:

```bash interactive
tar -xzf blutils_db/blast_db/16S_ribosomal_RNA.tar.gz -C blutils_db/blast_db
```

O diretório de saída deve conter os seguintes arquivos:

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

E descompacte o taxdump:

```bash interactive
tar -xzf blutils_db/new_taxdump/new_taxdump.tar.gz -C blutils_db/new_taxdump
```

O diretório de saída deve conter os seguintes arquivos:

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

## Montar o banco de dados do Blutils

Agora podemos montar o banco de dados do Blutils. Primeiro, precisamos conferir
as opções disponíveis para o comando `blu build-db`:

```bash
blu build-db blu --help
```

Repare no subcomando `blu` depois do comando `blu build-db`. Ele é necessário
porque `blu build-db` agrupa todos os comandos de banco de dados:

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

`list` e `download` são o caminho rápido descrito acima. `qiime2` e `kraken2`
convertem um banco de dados do Blutils para os formatos dessas ferramentas e
não são abordados neste tutorial.

Já a saída do comando `blu build-db blu --help` deve ser parecida com:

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

Então, podemos montar o banco de dados com o comando `blu build-db blu`:

```bash interactive
blu build-db blu \
    blutils_db/blast_db/16S_ribosomal_RNA \
    blutils_db/new_taxdump \
    blutils_db/tax_db/16S_ribosomal_RNA
```

> **Mudanças na taxonomia do NCBI (2025).** Os taxdumps atuais não têm mais o
> nível taxonômico `superkingdom`: Bacteria e Archaea usam `domain`, foi
> adicionado um nível `kingdom` (por exemplo, `k__pseudomonadati`), e o nó
> `cellular organisms` (taxid 131567) tem o nível `cellular root`.
> `--replace-rank 'superkingdom=d'` não tem efeito nesses taxdumps e só é
> necessário para os mais antigos. Níveis não lineanos no início da linhagem,
> como `cellular-root`, são mantidos em todas as linhagens; use
> `--skip-taxid 131567` ou `--drop-non-linnaean-taxonomies` para removê-los.

O `Blutils` criará dois arquivos no diretório `blutils_db/tax_db`:

- `16S_ribosomal_RNA.blutils.json`: um arquivo JSON contendo o banco de dados
  de taxonomias.
- `16S_ribosomal_RNA.non-mapped.tsv`: um arquivo TSV contendo as sequências não
  mapeadas.

O arquivo `16S_ribosomal_RNA.blutils.json` contém um banco de dados em JSON
como o seguinte:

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

O campo `taxonomies` contém o banco de dados de taxonomias. Cada táxon é
representado por um campo `taxid`, que é o TaxID do NCBI, por um campo `rank` e
pelas linhagens numérica e textual (você pode escolher qual delas usar). O
campo `accessions` contém os números de acesso (campos `accession` e `oid`) das
sequências pertencentes àquela taxonomia e a posição ordinal de cada sequência
no banco de dados BLAST.

O arquivo `16S_ribosomal_RNA.non-mapped.tsv` contém as sequências presentes no
banco de dados BLAST, mas ausentes do banco de dados de taxonomias. Em geral,
esse arquivo deve estar vazio.

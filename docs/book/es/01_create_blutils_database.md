# Crear la base de datos de Blutils

<!-- blutils:param label="Directorio de la base de datos" default="blutils_db" -->

Blutils es un wrapper de blastn, así que para construir la base de datos de
Blutils necesita una base de datos de BLAST junto con las taxonomías de NCBI.

## Ruta rápida: descargar una base de datos estándar de marcadores

Blutils incluye un catálogo de las bases de datos de marcadores que NCBI publica
como bases de datos de BLAST listas para usar (16S, ITS, 18S, 28S, LSU y SSU).
Puedes listarlas con:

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

`--marker ITS` conserva un solo marcador, `--remote` agrega el número actual de
secuencias, el tamaño de la descarga y la fecha de la última actualización
leídos de NCBI, y `--format json` imprime el listado en JSON. El mismo catálogo
se puede explorar en la página Bases del
[visor en línea](https://lepistabioinformatics.github.io/blutils-ui/), que
además muestra los comandos de más abajo para la base de datos que elijas.

Luego descarga una de ellas por su id:

```bash interactive
blu build-db download ncbi-16s -o blutils_db
```

Este único comando descarga la base de datos de BLAST y el volcado de taxonomía
de NCBI, verifica ambos con las sumas MD5 publicadas por NCBI, los extrae y
construye la base de datos de taxonomía de Blutils. Requiere `curl`, `tar` y
NCBI BLAST+ en el equipo. El volcado de taxonomía es una descarga grande (unos
175 MB comprimido y 2.4 GB una vez extraído). El directorio de salida queda así:

```bash interactive
blutils_db/
├── archives/                        # the downloaded .tar.gz files
├── 16S_ribosomal_RNA/               # the BLAST database
├── new_taxdump/                     # the NCBI taxonomy dump
├── 16S_ribosomal_RNA.blutils.json   # the Blutils taxonomy database
├── 16S_ribosomal_RNA.non-mapped.tsv # taxids that could not be mapped
└── ncbi-16s.manifest.json           # source URLs, checksums and versions
```

Al terminar, el comando imprime la llamada a `blu blastn run-with-consensus`
que usa estos archivos:

```bash interactive
blu blastn run-with-consensus query.fna \
    -d blutils_db/16S_ribosomal_RNA/16S_ribosomal_RNA \
    -t blutils_db/16S_ribosomal_RNA.blutils.json \
    --taxon bacteria --strategy cautious \
    --blast-out-file blast.out --blutils-out-file result
```

Opciones útiles:

- `--skip-build` se detiene después de descargar y extraer; no hace falta
  BLAST+.
- `--force` vuelve a descargar, extraer y construir. Sin esta opción, los
  archivos que todavía coinciden con la suma de verificación de NCBI no se
  descargan de nuevo, así que al ejecutar el comando más adelante solo se
  obtiene lo que NCBI haya actualizado.
- `--drop-non-linnaean-taxonomies`, `--skip-taxid` y `--replace-rank` se pasan
  a la construcción y se comportan igual que en `blu build-db blu` (descrito más
  abajo).

Varias bases de datos pueden compartir un mismo directorio de salida: el volcado
de taxonomía se descarga una sola vez.

El resto de este capítulo describe la ruta manual, que sigue siendo la forma de
construir una base de datos de Blutils a partir de una base de datos de BLAST
que no está en el catálogo.

## Ruta manual

Aquí veremos cómo crear la base de datos de Blutils a partir del archivo de
volcado de taxonomía de NCBI (disponible en el FTP de NCBI
[aquí](https://ftp.ncbi.nlm.nih.gov/pub/taxonomy/new_taxdump/new_taxdump.tar.gz)) y de la base de datos oficial de 16S
(disponible en el FTP de NCBI
[aquí](https://ftp.ncbi.nlm.nih.gov/blast/db/16S_ribosomal_RNA.tar.gz)).

## Descargar y descomprimir las bases de datos

Primero, crea un directorio para guardar las bases de datos:

```bash interactive
mkdir -p blutils_db/{new_taxdump,blast_db,tax_db}
```

Luego, descarga el archivo de volcado de taxonomía de NCBI y la base de datos
de 16S:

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

Verifica la integridad de los archivos descargados:

```bash interactive
cd blutils_db/new_taxdump
md5sum -c new_taxdump.tar.gz.md5

cd ../blast_db
md5sum -c 16S_ribosomal_RNA.tar.gz.md5

cd ../..
```

Si los archivos están dañados, descárgalos de nuevo.

Ahora, descomprime la base de datos de 16S:

```bash interactive
tar -xzf blutils_db/blast_db/16S_ribosomal_RNA.tar.gz -C blutils_db/blast_db
```

El directorio de salida debería contener los siguientes archivos:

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

Y descomprime el taxdump:

```bash interactive
tar -xzf blutils_db/new_taxdump/new_taxdump.tar.gz -C blutils_db/new_taxdump
```

El directorio de salida debería contener los siguientes archivos:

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

## Construir la base de datos de Blutils

Ya podemos construir la base de datos de Blutils. Primero, revisemos las
opciones disponibles del comando `blu build-db`:

```bash
blu build-db blu --help
```

Fíjate en el subcomando `blu` después de `blu build-db`. Es necesario porque
`blu build-db` agrupa todos los comandos de bases de datos:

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

`list` y `download` son la ruta rápida descrita más arriba. `qiime2` y `kraken2`
convierten una base de datos de Blutils a los formatos de esas herramientas y no
se tratan en este tutorial.

Ahora, la salida del comando `blu build-db blu --help` debería parecerse a
esta:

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

Después, podemos construir la base de datos con el comando `blu build-db blu`:

```bash interactive
blu build-db blu \
    blutils_db/blast_db/16S_ribosomal_RNA \
    blutils_db/new_taxdump \
    blutils_db/tax_db/16S_ribosomal_RNA
```

> **Cambios en la taxonomía de NCBI (2025).** Los taxdumps actuales ya no tienen
> el rango `superkingdom`: Bacteria y Archaea usan `domain`, se agregó un rango
> `kingdom` (p. ej. `k__pseudomonadati`) y el nodo `cellular organisms` (taxid
> 131567) tiene el rango `cellular root`. `--replace-rank 'superkingdom=d'` no
> tiene efecto en estos taxdumps y solo hace falta con los más antiguos. Los
> rangos no linneanos iniciales, como `cellular-root`, se conservan en todos
> los linajes; usa `--skip-taxid 131567` o `--drop-non-linnaean-taxonomies` para
> eliminarlos.

`Blutils` creará dos archivos en el directorio `blutils_db/tax_db`:

- `16S_ribosomal_RNA.blutils.json`: un archivo JSON que contiene la base de
  datos de taxonomías.
- `16S_ribosomal_RNA.non-mapped.tsv`: un archivo TSV que contiene las
  secuencias no mapeadas.

El archivo `16S_ribosomal_RNA.blutils.json` contiene una base de datos en JSON
como la siguiente:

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

El campo `taxonomies` contiene la base de datos de taxonomías. Cada taxón se
representa con un campo `taxid`, que es el TaxID de NCBI, un campo `rank` y los
linajes numérico y de texto (puedes elegir cuál de los dos usar). El campo
`accessions` contiene los números de acceso (p. ej. `accession` y `oid`) de las
secuencias que pertenecen a esa taxonomía y la posición ordinal de cada
secuencia en la base de datos de BLAST.

El archivo `16S_ribosomal_RNA.non-mapped.tsv` contiene las secuencias presentes
en la base de datos de BLAST pero no en la base de datos de taxonomías. En
general, este archivo debería estar vacío.

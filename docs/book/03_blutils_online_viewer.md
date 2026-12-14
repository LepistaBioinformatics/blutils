# The Blutils Online Viewer

`Blutils` provides an online viewer to explore the consensus taxonomic
identities of a run. It is a client-side application that runs entirely in the
browser: your result file is read locally and **never leaves your computer**.

## Accessing the viewer

Open the viewer at:

```bash
https://lepistabioinformatics.github.io/blutils-ui/
```

The navigation bar at the top leads to its three pages:

- **Explorer**: opens a result file and explores it. It is the page the viewer
  starts on, and most of this chapter is about it.
- **Databases**: the catalog of reference databases Blutils can download and
  build for you, with the commands to use each one (see the Databases page
  section below).
- **Docs**: this book, with commands you can adapt and copy (see the Docs page
  section below).

The other two items, **Bioinformatics Tools** and **Blutils**, open the lab's
site and the Blutils repository on GitHub in a new tab.

## Opening a result

On the **Explorer** page, choose the `blutils.consensus.json` file produced by your run and click **View
results**. To try the viewer without a file of your own, click **Load a sample
dataset**. It opens the ZymoBIOMICS mock community ITS run, classified with the
relaxed strategy, from the Blutils benchmark.

![Opening a result](./images/blutils-ui-01.png)

A result can also be opened from a link: add `?p=<url of a result file>` to the
viewer address. The current view, group and filter are kept in the address too
(`?v=`, `?g=`, `?f=`), and so are the List / Charts switch and the chosen chart
(`?m=`, `?c=`), so a link brings anyone back to exactly what you are looking
at.

While a result is open, **Reset** (top right, in the navigation bar) closes it
and returns to this screen.

## The record list

Each record is one entry in the list. The columns line up across entries, so
values are easy to compare:

- **Query**: the sequence name. Below it you see the rank that was reached
  and the full lineage.
- **Proposed taxon**: the consensus taxon at the reached rank. When it
  differs, the most probable consensus bean is shown below it.
- **Rule**: how the proposed taxon was chosen, as a single word (see the
  Rules section below).
- **Composition**: identity (%) and bit score, with a bar of the consensus
  beans below them. Each block is one candidate taxon, sized by its
  occurrences. Hover a block to see its name.

The list scrolls inside the page, so all the records are always one scroll
away; there are no pages to click through.

Click anywhere on a record (except its rule) to open its details. With the
keyboard, **↑** and **↓** move through the records and **Enter** opens the
highlighted one.

![The record list](./images/blutils-ui-02.png)

### Sorting

Click **Query**, **Taxonomy** or **Proposed taxon** in the column header to
sort. Each click goes ascending, then descending, then back to the original
order of the file. While a sort is active, the **Original order** button
restores the file order at once. Sorting works the same way in every view; in
the grouped views it applies to the records of the group and is kept while you
move between groups.

![Sorting by proposed taxon](./images/blutils-ui-05.png)

## Filtering

The search box filters the records in every view, and the filter is kept when
you switch views. Type free text to match the query, the proposed taxon or the
lineage, or use tokens:

| Token | Keeps records whose… |
|---|---|
| `q:<text>` | query contains the text |
| `t:<text>` | lineage contains the text (quotes allow spaces: `t:"bacillus subtilis group"`) |
| `rank:<rank>` | reached rank is the given one |
| `rule:<word>` | rule is the given one (`unanimous`, `majority`, `ambiguous`, `unresolved`) |
| `id>=97`, `id<90` | identity matches the comparison |
| `bits>=500` | bit score matches the comparison |
| `has:match` / `no:match` | have / do not have a significant match |

Press **Enter** to turn what you typed into filter chips. Remove a chip with its
**×**, or remove them all with **Clear filters**. The buttons below the box
insert a token for you. After `q:`, `t:`, `rank:` or `rule:`, the box suggests
the values found in your result, with how many records have each one.

![Filtering with suggestions](./images/blutils-ui-03.png)

**Taxonomy tree** opens the lineages of the result as a tree. Expand the
levels with the arrows, and click a name to keep only the records under it.

![Taxonomy tree](./images/blutils-ui-04.png)

## Views

The selector under the filter buttons switches between three views. In the two
grouped views, **List / Charts** switches between the records of one group at a
time and charts of all the groups (see the Charts section below).

### Table

All the records in one list, as described above.

### By taxonomy

The records are grouped by proposed taxon. The table of contents on the left
lists every group with its size. Move between groups with the arrows on the
sides of the list (or below it on small screens), or with the **←** and **→**
keys; the matching arrow pulses on every move.

![Grouped by taxonomy](./images/blutils-ui-06.png)

### By subject

The records are grouped by query. **Group by prefix** splits each query at a
*wrap character* and groups the records by the part before it. For example,
with `.`, `SRR25644443.100_size_2` is grouped under `SRR25644443`, which puts
all the reads of a sample together.

The viewer suggests the characters that actually group your queries, with the
number of groups each would create. A Before/After example shows the effect on
one of your queries. You can also type any character and press **Enter**.

![Grouped by subject with a wrap character](./images/blutils-ui-07.png)

## Charts

In **By taxonomy** and **By subject**, switch **List / Charts** to **Charts** to
see every group at once. Each chart counts **Records** (one per query) or
**Reads**: dereplicated query names such as `SRR25644443.1_size_659` carry the
number of reads behind them, so Reads shows the real abundance. Where a chart
aggregates by rank, a **Rank** selector picks the level (domain to species).
Every bar, segment and cell shows its value on hover or keyboard focus, and the
filter applies to the charts too.

By taxonomy offers three charts:

- **Abundance**: one bar per taxon at the chosen rank, largest first. Click a
  bar to open that group's records.
- **Lineage**: a sunburst of the lineages, from the root outwards. Click a ring
  to zoom in, use the breadcrumb to zoom out, and **Filter by …** to keep only
  that lineage.
- **Confidence**: for the largest groups, the spread of identities (quartiles,
  median and range) next to the mix of rules.

![Abundance by genus](./images/blutils-ui-11.png)

![Lineage sunburst](./images/blutils-ui-12.png)

By subject offers three more, which follow the wrap character:

- **Composition**: one 100% bar per subject with the most abundant taxa in
  fixed colors, the classic relative-abundance plot to compare samples.
- **Heatmap**: subjects × the top taxa, shaded by their share in each subject.
- **Summary**: records, reads, matched share, mean identity and the rule mix of
  each subject.

![Composition per subject](./images/blutils-ui-13.png)

## Rules

The rule tells how the most probable taxon was picked among the consensus
beans. Click the rule of any record to open this explanation:

- **Unanimous**: there is only one consensus bean.
- **Majority**: the most frequent bean has at least twice the occurrences of
  the runner-up.
- **Ambiguous**: several beans compete and none reaches twice the runner-up.
- **Unresolved**: the record has no consensus beans.

![Rules](./images/blutils-ui-08.png)

## Record details

Click anywhere on a record (except its rule), or press **Enter** on the
highlighted one, to open its details. **Esc** or a click outside closes them.

It shows:

- the proposed taxon and the composition;
- the lineage, one rank per line;
- the details of the classification (reached and maximum allowed rank, single
  match, mutated);
- the rule, followed by every consensus bean with its occurrences and the
  accessions of the reference sequences that support it.

![Record details](./images/blutils-ui-09.png)

## The Databases page

**Databases**, in the navigation bar, lists the marker databases that NCBI
publishes as ready-made BLAST databases (16S, ITS, 18S, 28S, LSU and SSU) and
that Blutils can download and build for you. Each entry shows its marker, the
group of organisms it covers, a short description and its id.

To find a database, type in **Filter databases** (it matches the id, the marker,
the group and the description) or click a marker chip below the box; **All**
shows every marker again. The two filters work together.

Click a database to select it. The address then carries its id
(`?db=ncbi-its-fungi`), so the selection can be shared as a link. The panel on
the right shows:

- the provider, the group and the suggested value for `--taxon`;
- the number of sequences, the compressed size and the date of the last update.
  These three figures are read from NCBI at the moment you select the database,
  so they describe what you would download today. If NCBI cannot be reached,
  the page says so and the commands remain available;
- **Source archive**, a link to the file that is downloaded.

Below it, **Run it in the CLI** gives the four commands that take you from
nothing to a classified result: install the CLI, check the host, download and
build the database, and classify your sequences. Type where the database should
live in **Output directory** and the last two commands follow it, including the
paths of the BLAST database and of the Blutils taxonomy database. Leave it empty
to use `./blutils-db`. Each command has a **Copy** button that puts it on the
clipboard.

![The Databases page with a database selected](./images/blutils-ui-14.png)

The same catalog is available in the CLI: `blu build-db list` prints it, and
`blu build-db download <id> -o <dir>` downloads and builds the chosen database.
See [Create the Blutils database](./01_create_blutils_database.md) for what the
command writes and for its options.

## The Docs page

**Docs**, in the navigation bar, shows this book inside the viewer. The list on
the left moves between the chapters.

Every code block has a **Copy** button. Chapters whose commands depend on values
of your own, such as the directory of the database, show a panel at the top
with one field per value. Type your value and the commands of the page follow
it, with what you typed highlighted in violet; clear the field to go back to the
default. The panel stays at the top while you scroll, and a value typed in one
chapter is kept when you move to another chapter that uses it.

![Command parameters in the Docs page](./images/blutils-ui-15.png)

## Theme

The viewer follows your system's light or dark theme. The button at the top
right cycles between **System**, **Light** and **Dark**.

![Dark theme](./images/blutils-ui-10.png)

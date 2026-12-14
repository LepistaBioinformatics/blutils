# O visualizador online do Blutils

O `Blutils` oferece um visualizador online para explorar as identidades
taxonômicas de consenso de uma execução. É uma aplicação client-side que roda
inteiramente no navegador: seu arquivo de resultados é lido localmente e
**nunca sai do seu computador**.

> Pedimos desculpas: as capturas de tela deste capítulo estão disponíveis
> apenas em inglês. Os nomes de botões e páginas citados no texto seguem a
> interface traduzida e, por isso, podem ser diferentes dos que aparecem nas
> imagens.

## Acessar o visualizador

Abra o visualizador em:

```bash
https://lepistabioinformatics.github.io/blutils-ui/
```

A barra de navegação, no topo, leva às suas três páginas:

- **Explorar**: abre um arquivo de resultados e permite explorá-lo. É a página
  em que o visualizador inicia, e a maior parte deste capítulo trata dela.
- **Bancos**: o catálogo de bancos de dados de referência que o Blutils baixa
  e monta para você, com os comandos para usar cada um (veja a seção sobre a
  página Bancos, mais abaixo).
- **Docs**: este livro, com comandos que você pode adaptar e copiar (veja a
  seção sobre a página Docs, mais abaixo).

Os outros dois itens, **Ferramentas de Bioinformática** e **Blutils**, abrem o
site do laboratório e o repositório do Blutils no GitHub em uma nova aba.

## Abrir um resultado

Na página **Explorar**, escolha o arquivo `blutils.consensus.json` gerado pela
sua execução e clique em **Ver resultados**. Para experimentar o visualizador
sem um arquivo seu, clique em **Carregue um conjunto de dados de exemplo**. Ele
abre a execução de ITS da comunidade mock ZymoBIOMICS, classificada com a
estratégia relaxed, que faz parte do benchmark do Blutils.

![Abrindo um resultado](../images/blutils-ui-01.png)

Um resultado também pode ser aberto a partir de um link: acrescente
`?p=<url of a result file>` ao endereço do visualizador. A visualização, o
grupo e o filtro atuais também ficam no endereço (`?v=`, `?g=`, `?f=`), assim
como a alternância Lista / Gráficos e o gráfico escolhido (`?m=`, `?c=`), de
modo que um link leva qualquer pessoa exatamente ao que você está vendo.

Enquanto um resultado está aberto, **Reiniciar** (no canto superior direito,
na barra de navegação) o fecha e volta para esta tela.

## A lista de registros

Cada registro é uma entrada da lista. As colunas ficam alinhadas entre as
entradas, o que facilita comparar os valores:

- **Query**: o nome da sequência. Abaixo dele aparecem o nível taxonômico
  alcançado e a linhagem completa.
- **Táxon proposto**: o táxon de consenso no nível taxonômico alcançado.
  Quando ele é diferente, o bean de consenso mais provável aparece logo abaixo.
- **Regra**: como o táxon proposto foi escolhido, em uma única palavra (veja a
  seção Regras, mais abaixo).
- **Composição**: identidade (%) e bit score, com uma barra dos beans de
  consenso abaixo deles. Cada bloco é um táxon candidato, com tamanho
  proporcional às suas ocorrências. Passe o cursor sobre um bloco para ver seu
  nome.

A lista rola dentro da página, de modo que todos os registros estão sempre a
uma rolagem de distância; não há páginas para percorrer.

Clique em qualquer ponto de um registro (exceto na regra) para abrir seus
detalhes. Pelo teclado, **↑** e **↓** percorrem os registros e **Enter** abre o
que está destacado.

![A lista de registros](../images/blutils-ui-02.png)

### Ordenação

Clique em **Query**, **Taxonomia** ou **Táxon proposto** no cabeçalho das
colunas para ordenar. Os cliques alternam entre ordem crescente, decrescente e,
por fim, a ordem original do arquivo. Enquanto uma ordenação está ativa, o
botão **Ordem original** restaura de imediato a ordem do arquivo. A ordenação
funciona do mesmo jeito em todas as visualizações; nas visualizações agrupadas,
ela se aplica aos registros do grupo e é mantida quando você passa de um grupo
a outro.

![Ordenação por táxon proposto](../images/blutils-ui-05.png)

## Filtros

A caixa de busca filtra os registros em todas as visualizações, e o filtro é
mantido quando você troca de visualização. Digite texto livre para buscar na
query, no táxon proposto ou na linhagem, ou use tokens:

| Token | Mantém os registros em que… |
|---|---|
| `q:<text>` | a query contém o texto |
| `t:<text>` | a linhagem contém o texto (aspas permitem espaços: `t:"bacillus subtilis group"`) |
| `rank:<rank>` | o nível taxonômico alcançado é o informado |
| `rule:<word>` | a regra é a informada (`unanimous`, `majority`, `ambiguous`, `unresolved`) |
| `id>=97`, `id<90` | a identidade satisfaz a comparação |
| `bits>=500` | o bit score satisfaz a comparação |
| `has:match` / `no:match` | há / não há uma correspondência significativa |

Pressione **Enter** para transformar o que você digitou em chips de filtro.
Remova um chip com o seu **×**, ou remova todos com **Limpar filtros**. Os
botões abaixo da caixa inserem um token para você. Depois de `q:`, `t:`,
`rank:` ou `rule:`, a caixa sugere os valores encontrados no seu resultado,
com o número de registros que têm cada um.

![Filtro com sugestões](../images/blutils-ui-03.png)

**Árvore taxonômica** abre as linhagens do resultado em forma de árvore.
Expanda os níveis com as setas e clique em um nome para manter apenas os
registros abaixo dele.

![Árvore taxonômica](../images/blutils-ui-04.png)

## Visualizações

O seletor abaixo dos botões de filtro alterna entre três visualizações. Nas
duas visualizações agrupadas, **Lista / Gráficos** alterna entre os registros
de um grupo por vez e os gráficos de todos os grupos (veja a seção Gráficos,
mais abaixo).

### Tabela

Todos os registros em uma única lista, como descrito acima.

### Por taxonomia

Os registros são agrupados por táxon proposto. O índice à esquerda lista todos
os grupos com seus tamanhos. Passe de um grupo a outro com as setas nas
laterais da lista (ou abaixo dela, em telas pequenas) ou com as teclas **←** e
**→**; a seta correspondente pulsa a cada movimento.

![Agrupamento por taxonomia](../images/blutils-ui-06.png)

### Por amostra

Os registros são agrupados por query. **Agrupar por prefixo** divide cada
query em um *caractere separador* e agrupa os registros pela parte que vem
antes dele. Por exemplo, com `.`, `SRR25644443.100_size_2` é agrupado em
`SRR25644443`, o que reúne todos os reads de uma amostra.

O visualizador sugere os caracteres que de fato agrupam suas queries, com o
número de grupos que cada um criaria. Um exemplo Antes/Depois mostra o efeito
em uma das suas queries. Você também pode digitar qualquer caractere e
pressionar **Enter**.

![Agrupamento por amostra com um caractere separador](../images/blutils-ui-07.png)

## Gráficos

Em **Por taxonomia** e **Por amostra**, mude **Lista / Gráficos** para
**Gráficos** para ver todos os grupos de uma vez. Cada gráfico conta
**Registros** (um por query) ou **Reads**: nomes de queries desreplicadas, como
`SRR25644443.1_size_659`, trazem o número de reads que representam, de modo que
Reads mostra a abundância real. Quando um gráfico agrega por nível taxonômico,
um seletor **Nível taxonômico** escolhe o nível (de domínio a espécie). Cada
barra, segmento e célula mostra seu valor ao passar o cursor ou ao receber o
foco do teclado, e o filtro também se aplica aos gráficos.

Por taxonomia oferece três gráficos:

- **Abundância**: uma barra por táxon no nível taxonômico escolhido, da maior
  para a menor. Clique em uma barra para abrir os registros daquele grupo.
- **Linhagem**: um gráfico sunburst das linhagens, da raiz para fora. Clique em
  um anel para ampliar, use a trilha de navegação para reduzir e **Filtrar por
  …** para manter apenas aquela linhagem.
- **Confiança**: para os maiores grupos, a dispersão das identidades (quartis,
  mediana e amplitude) ao lado da distribuição das regras.

![Abundância por gênero](../images/blutils-ui-11.png)

![Gráfico sunburst de linhagem](../images/blutils-ui-12.png)

Por amostra oferece outros três, que seguem o caractere separador:

- **Composição**: uma barra de 100% por amostra, com os táxons mais abundantes
  em cores fixas; é o clássico gráfico de abundância relativa para comparar
  amostras.
- **Mapa de calor**: amostras × os principais táxons, com tons que indicam a
  proporção de cada táxon em cada amostra.
- **Resumo**: registros, reads, proporção com correspondência, identidade média
  e distribuição das regras de cada amostra.

![Composição por amostra](../images/blutils-ui-13.png)

## Regras

A regra indica como o táxon mais provável foi escolhido entre os beans de
consenso. Clique na regra de qualquer registro para abrir esta explicação:

- **Unânime**: há apenas um bean de consenso.
- **Maioria**: o bean mais frequente tem pelo menos o dobro das ocorrências do
  segundo colocado.
- **Ambíguo**: vários beans competem e nenhum chega ao dobro do segundo
  colocado.
- **Indefinido**: o registro não tem beans de consenso.

![Regras](../images/blutils-ui-08.png)

## Detalhes do registro

Clique em qualquer ponto de um registro (exceto na regra), ou pressione
**Enter** no registro destacado, para abrir seus detalhes. **Esc** ou um clique
fora fecha a janela.

Ela mostra:

- o táxon proposto e a composição;
- a linhagem, com um nível taxonômico por linha;
- os detalhes da classificação (nível taxonômico alcançado e máximo permitido,
  correspondência única, modificado);
- a regra, seguida de cada bean de consenso com suas ocorrências e os números
  de acesso das sequências de referência que o sustentam.

![Detalhes do registro](../images/blutils-ui-09.png)

## A página Bancos

**Bancos**, na barra de navegação, lista os bancos de dados de marcadores que
o NCBI publica como bancos de dados BLAST prontos para uso (16S, ITS, 18S, 28S,
LSU e SSU) e que o Blutils baixa e monta para você. Cada entrada mostra seu
marcador, o grupo de organismos que abrange, uma descrição curta e seu id.

Para encontrar um banco de dados, digite em **Filtrar bancos de dados** (a
busca considera o id, o marcador, o grupo e a descrição) ou clique no chip de
um marcador abaixo da caixa; **Todos** volta a mostrar todos os marcadores. Os
dois filtros funcionam em conjunto.

Clique em um banco de dados para selecioná-lo. O endereço passa a incluir seu
id (`?db=ncbi-its-fungi`), de modo que a seleção pode ser compartilhada como um
link. O painel à direita mostra:

- o provedor, o grupo e o valor sugerido para `--taxon`;
- o número de sequências, o tamanho compactado e a data da última atualização.
  Esses três números são lidos do NCBI no momento em que você seleciona o banco
  de dados; portanto, descrevem o que você baixaria hoje. Se não for possível
  acessar o NCBI, a página avisa e os comandos continuam disponíveis;
- **Arquivo de origem**, um link para o arquivo que é baixado.

Abaixo dele, **Como usar na CLI** traz os quatro comandos que levam você do
zero a um resultado classificado: instalar a CLI, verificar o ambiente, baixar
e montar o banco de dados e classificar suas sequências. Digite onde o banco de
dados deve ficar em **Diretório de saída** e os dois últimos comandos se
ajustam, incluindo os caminhos do banco de dados BLAST e do banco de dados de
taxonomia do Blutils. Deixe o campo vazio para usar `./blutils-db`. Cada
comando tem um botão **Copiar**, que o coloca na área de transferência.

![A página Bancos com um banco de dados selecionado](../images/blutils-ui-14.png)

O mesmo catálogo está disponível na CLI: `blu build-db list` o imprime, e
`blu build-db download <id> -o <dir>` baixa e monta o banco de dados escolhido.
Veja [Criar o banco de dados do Blutils](./01_create_blutils_database.md) para
saber o que o comando grava e quais são suas opções.

## A página Docs

**Docs**, na barra de navegação, mostra este livro dentro do visualizador. A
lista à esquerda permite passar de um capítulo a outro.

Todo bloco de código tem um botão **Copiar**. Os capítulos cujos comandos
dependem de valores seus, como o diretório do banco de dados, mostram no topo
um painel com um campo por valor. Digite seu valor e os comandos da página o
acompanham, com o que você digitou destacado em violeta; limpe o campo para
voltar ao valor padrão. O painel permanece no topo enquanto você rola a página,
e um valor digitado em um capítulo é mantido quando você passa para outro
capítulo que o utiliza.

![Parâmetros dos comandos na página Docs](../images/blutils-ui-15.png)

## Tema

O visualizador segue o tema claro ou escuro do seu sistema. O botão no canto
superior direito alterna entre **Sistema**, **Claro** e **Escuro**.

![Tema escuro](../images/blutils-ui-10.png)

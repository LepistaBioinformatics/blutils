# El visor en línea de Blutils

`Blutils` ofrece un visor en línea para explorar las identidades taxonómicas de
consenso de una ejecución. Es una aplicación del lado del cliente que se ejecuta
por completo en el navegador: tu archivo de resultados se lee localmente y
**nunca sale de tu computadora**.

> Disculpa: las capturas de pantalla de este capítulo solo están disponibles en
> inglés. Los nombres de botones y páginas que aparecen en el texto siguen la
> interfaz traducida, así que pueden ser distintos de los que muestran las
> imágenes.

## Acceder al visor

Abre el visor en:

```bash
https://lepistabioinformatics.github.io/blutils-ui/
```

La barra de navegación de la parte superior lleva a sus tres páginas:

- **Explorar**: abre un archivo de resultados y lo explora. Es la página en la
  que se inicia el visor, y la mayor parte de este capítulo trata sobre ella.
- **Bases**: el catálogo de bases de datos de referencia que Blutils puede
  descargar y construir por ti, con los comandos para usar cada una (consulta
  más abajo la sección sobre la página Bases).
- **Docs**: este libro, con comandos que puedes adaptar y copiar (consulta más
  abajo la sección sobre la página Docs).

Los otros dos elementos, **Herramientas de Bioinformática** y **Blutils**,
abren en una pestaña nueva el sitio del laboratorio y el repositorio de Blutils
en GitHub.

## Abrir un resultado

En la página **Explorar**, elige el archivo `blutils.consensus.json` que generó
tu ejecución y haz clic en **Ver resultados**. Para probar el visor sin un
archivo propio, haz clic en **Carga un conjunto de datos de ejemplo**. Se abre
la ejecución de ITS de la comunidad mock ZymoBIOMICS, clasificada con la
estrategia relaxed, del benchmark de Blutils.

![Abrir un resultado](../images/blutils-ui-01.png)

Un resultado también se puede abrir desde un enlace: agrega
`?p=<url of a result file>` a la dirección del visor. La vista, el grupo y el
filtro actuales también se guardan en la dirección (`?v=`, `?g=`, `?f=`), al
igual que el selector Lista / Gráficos y el gráfico elegido (`?m=`, `?c=`), de
modo que un enlace lleva a cualquier persona exactamente a lo que estás
viendo.

Mientras hay un resultado abierto, **Reiniciar** (arriba a la derecha, en la
barra de navegación) lo cierra y vuelve a esta pantalla.

## La lista de registros

Cada registro es una entrada de la lista. Las columnas están alineadas entre
las entradas, así que los valores son fáciles de comparar:

- **Consulta**: el nombre de la secuencia. Debajo ves el rango alcanzado y el
  linaje completo.
- **Taxón propuesto**: el taxón de consenso en el rango alcanzado. Cuando es
  distinto, el bean de consenso más probable se muestra debajo.
- **Regla**: cómo se eligió el taxón propuesto, en una sola palabra (consulta
  más abajo la sección Reglas).
- **Composición**: identidad (%) y bit score, con una barra de los beans de
  consenso debajo. Cada bloque es un taxón candidato, con un tamaño
  proporcional a sus ocurrencias. Pasa el cursor sobre un bloque para ver su
  nombre.

La lista se desplaza dentro de la página, así que todos los registros están
siempre a un desplazamiento de distancia; no hay páginas por las que avanzar
con clics.

Haz clic en cualquier parte de un registro (excepto en su regla) para abrir sus
detalles. Con el teclado, **↑** y **↓** recorren los registros y **Enter** abre
el que está resaltado.

![La lista de registros](../images/blutils-ui-02.png)

### Ordenar

Haz clic en **Consulta**, **Taxonomía** o **Taxón propuesto** en el encabezado
de las columnas para ordenar. Cada clic pasa a orden ascendente, luego a
descendente y luego vuelve al orden original del archivo. Mientras hay un
ordenamiento activo, el botón **Orden original** restaura de inmediato el orden
del archivo. Ordenar funciona igual en todas las vistas; en las vistas
agrupadas se aplica a los registros del grupo y se conserva mientras te mueves
entre grupos.

![Ordenar por taxón propuesto](../images/blutils-ui-05.png)

## Filtrar

El cuadro de búsqueda filtra los registros en todas las vistas, y el filtro se
conserva cuando cambias de vista. Escribe texto libre para buscar en la
consulta, el taxón propuesto o el linaje, o usa tokens:

| Token | Conserva los registros en los que… |
|---|---|
| `q:<text>` | la consulta contiene el texto |
| `t:<text>` | el linaje contiene el texto (las comillas permiten espacios: `t:"bacillus subtilis group"`) |
| `rank:<rank>` | el rango alcanzado es el indicado |
| `rule:<word>` | la regla es la indicada (`unanimous`, `majority`, `ambiguous`, `unresolved`) |
| `id>=97`, `id<90` | la identidad cumple la comparación |
| `bits>=500` | el bit score cumple la comparación |
| `has:match` / `no:match` | hay / no hay una coincidencia significativa |

Presiona **Enter** para convertir lo que escribiste en chips de filtro. Quita un
chip con su **×**, o quítalos todos con **Borrar filtros**. Los botones que
están debajo del cuadro insertan un token por ti. Después de `q:`, `t:`, `rank:`
o `rule:`, el cuadro sugiere los valores encontrados en tu resultado, con la
cantidad de registros que tiene cada uno.

![Filtrar con sugerencias](../images/blutils-ui-03.png)

**Árbol taxonómico** abre los linajes del resultado en forma de árbol. Expande
los niveles con las flechas y haz clic en un nombre para conservar solo los
registros que contiene.

![Árbol taxonómico](../images/blutils-ui-04.png)

## Vistas

El selector que está debajo de los botones de filtro cambia entre tres vistas.
En las dos vistas agrupadas, **Lista / Gráficos** cambia entre los registros de
un grupo a la vez y los gráficos de todos los grupos (consulta más abajo la
sección Gráficos).

### Tabla

Todos los registros en una sola lista, como se describió más arriba.

### Por taxonomía

Los registros se agrupan por taxón propuesto. La tabla de contenido de la
izquierda lista cada grupo con su tamaño. Muévete entre los grupos con las
flechas de los lados de la lista (o de debajo de ella en pantallas pequeñas), o
con las teclas **←** y **→**; la flecha correspondiente parpadea en cada
movimiento.

![Agrupado por taxonomía](../images/blutils-ui-06.png)

### Por muestra

Los registros se agrupan por consulta. **Agrupar por prefijo** divide cada
consulta en un *carácter separador* y agrupa los registros por la parte que
queda antes. Por ejemplo, con `.`, `SRR25644443.100_size_2` se agrupa en
`SRR25644443`, lo que reúne todas las lecturas de una muestra.

El visor sugiere los caracteres que de verdad agrupan tus consultas, con el
número de grupos que crearía cada uno. Un ejemplo de Antes/Después muestra el
efecto en una de tus consultas. También puedes escribir cualquier carácter y
presionar **Enter**.

![Agrupado por muestra con un carácter separador](../images/blutils-ui-07.png)

## Gráficos

En **Por taxonomía** y **Por muestra**, cambia **Lista / Gráficos** a
**Gráficos** para ver todos los grupos a la vez. Cada gráfico cuenta
**Registros** (uno por consulta) o **Lecturas**: los nombres de consultas
dereplicadas, como `SRR25644443.1_size_659`, llevan el número de lecturas que
representan, así que Lecturas muestra la abundancia real. Cuando un gráfico
agrega por rango, un selector **Rango** elige el nivel (de dominio a especie).
Cada barra, segmento y celda muestra su valor al pasar el cursor o al recibir el
foco del teclado, y el filtro también se aplica a los gráficos.

Por taxonomía ofrece tres gráficos:

- **Abundancia**: una barra por taxón en el rango elegido, de mayor a menor.
  Haz clic en una barra para abrir los registros de ese grupo.
- **Linaje**: un gráfico sunburst de los linajes, desde la raíz hacia afuera.
  Haz clic en un anillo para ampliar, usa la ruta de navegación para alejar y
  **Filtrar por …** para conservar solo ese linaje.
- **Confianza**: para los grupos más grandes, la dispersión de las identidades
  (cuartiles, mediana e intervalo) junto a la distribución de reglas.

![Abundancia por género](../images/blutils-ui-11.png)

![Gráfico sunburst de linaje](../images/blutils-ui-12.png)

Por muestra ofrece tres más, que siguen el carácter separador:

- **Composición**: una barra al 100 % por muestra con los taxones más
  abundantes en colores fijos, el clásico gráfico de abundancia relativa para
  comparar muestras.
- **Mapa de calor**: muestras × los taxones principales, sombreado según su
  proporción en cada muestra.
- **Resumen**: registros, lecturas, proporción con coincidencia, identidad
  media y la distribución de reglas de cada muestra.

![Composición por muestra](../images/blutils-ui-13.png)

## Reglas

La regla indica cómo se eligió el taxón más probable entre los beans de
consenso. Haz clic en la regla de cualquier registro para abrir esta
explicación:

- **Unánime**: hay un solo bean de consenso.
- **Mayoría**: el bean más frecuente tiene al menos el doble de ocurrencias que
  el segundo.
- **Ambiguo**: varios beans compiten y ninguno alcanza el doble que el segundo.
- **Indefinido**: el registro no tiene beans de consenso.

![Reglas](../images/blutils-ui-08.png)

## Detalles del registro

Haz clic en cualquier parte de un registro (excepto en su regla), o presiona
**Enter** sobre el que está resaltado, para abrir sus detalles. **Esc** o un
clic afuera los cierra.

Se muestra:

- el taxón propuesto y la composición;
- el linaje, un rango por línea;
- los detalles de la clasificación (rango alcanzado y rango máximo permitido,
  coincidencia única, modificado);
- la regla, seguida de cada bean de consenso con sus ocurrencias y los números
  de acceso de las secuencias de referencia que lo respaldan.

![Detalles del registro](../images/blutils-ui-09.png)

## La página Bases

**Bases**, en la barra de navegación, lista las bases de datos de marcadores que
NCBI publica como bases de datos de BLAST listas para usar (16S, ITS, 18S, 28S,
LSU y SSU) y que Blutils puede descargar y construir por ti. Cada entrada
muestra su marcador, el grupo de organismos que abarca, una descripción breve y
su id.

Para encontrar una base de datos, escribe en **Filtrar bases de datos** (busca
en el id, el marcador, el grupo y la descripción) o haz clic en un chip de
marcador debajo del cuadro; **Todos** vuelve a mostrar todos los marcadores. Los
dos filtros funcionan en conjunto.

Haz clic en una base de datos para seleccionarla. La dirección pasa a incluir su
id (`?db=ncbi-its-fungi`), así que la selección se puede compartir como enlace.
El panel de la derecha muestra:

- el proveedor, el grupo y el valor sugerido para `--taxon`;
- el número de secuencias, el tamaño comprimido y la fecha de la última
  actualización. Estas tres cifras se leen de NCBI en el momento en que
  seleccionas la base de datos, así que describen lo que descargarías hoy. Si
  no se puede acceder a NCBI, la página lo indica y los comandos siguen
  disponibles;
- **Archivo de origen**, un enlace al archivo que se descarga.

Debajo, **Cómo usarla en la CLI** ofrece los cuatro comandos que te llevan
desde cero hasta un resultado clasificado: instalar la CLI, verificar el
equipo, descargar y construir la base de datos, y clasificar tus secuencias.
Escribe en **Directorio de salida** dónde debe quedar la base de datos y los dos
últimos comandos se adaptan, incluidas las rutas de la base de datos de BLAST y
de la base de datos de taxonomía de Blutils. Déjalo vacío para usar
`./blutils-db`. Cada comando tiene un botón **Copiar** que lo pone en el
portapapeles.

![La página Bases con una base de datos seleccionada](../images/blutils-ui-14.png)

El mismo catálogo está disponible en la CLI: `blu build-db list` lo imprime, y
`blu build-db download <id> -o <dir>` descarga y construye la base de datos
elegida. Consulta
[Crear la base de datos de Blutils](./01_create_blutils_database.md) para saber
qué escribe el comando y cuáles son sus opciones.

## La página Docs

**Docs**, en la barra de navegación, muestra este libro dentro del visor. La
lista de la izquierda permite moverse entre los capítulos.

Cada bloque de código tiene un botón **Copiar**. Los capítulos cuyos comandos
dependen de valores propios, como el directorio de la base de datos, muestran en
la parte superior un panel con un campo por valor. Escribe tu valor y los
comandos de la página se adaptan a él, con lo que escribiste resaltado en
violeta; borra el campo para volver al valor predeterminado. El panel permanece
arriba mientras te desplazas, y un valor escrito en un capítulo se conserva
cuando pasas a otro capítulo que lo usa.

![Parámetros de los comandos en la página Docs](../images/blutils-ui-15.png)

## Tema

El visor sigue el tema claro u oscuro de tu sistema. El botón de arriba a la
derecha alterna entre **Sistema**, **Claro** y **Oscuro**.

![Tema oscuro](../images/blutils-ui-10.png)

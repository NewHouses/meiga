# ADR 0037 · A listaxe dos cartafoles

- **Estado:** Aceptado; concretado polos [ADR 0042](0042-as-rutas-de-wsl.md) e [ADR 0043](0043-os-orzamentos-do-explorador.md)
- **Data:** 2026-12-01
- **Relacionados:** [ADR 0002](0002-windows-e-renderizado-cpu.md), [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0006](0006-licenzas-e-dependencias.md), [ADR 0007](0007-integracion-coa-shell.md), [ADR 0026](0026-o-peche-das-sesions-ao-sair.md), [ADR 0030](0030-o-campo-de-texto.md), [ADR 0036](0036-o-estado-de-cada-tab.md)

## Contexto

- **O que pide o plan.** A fase 5 fai o explorador, as funcións 3 e 6 de meiga: moverse polos cartafoles sen escribir `cd`, e buscar por debaixo do cartafol da tab. A súa primeira subfase, a 5.1, ten que ler un cartafol moi rápido e sen bloquear a xanela, cos cartafoles primeiro, en orde natural e cos ocultos opcionais, e facer o modelo puro do explorador: 5 000 entradas, en menos de 50 ms. Sobre ese modelo, a 5.2 fará o panel, coas teclas e o rato; a 5.3, o filtro, sen maiúsculas nin acentos, co campo de texto ([ADR 0030](0030-o-campo-de-texto.md)); a 5.4, a busca recursiva; a 5.5, o `cd` da shell da tab; e a 5.6, as rutas de WSL. Os principios de meiga piden ademais cero traballo en repouso, poucos fíos e que o explorador non indexe nada en segundo plano.
- **Como le Windows un cartafol.** Hai tres maneiras, e medíronse alternándoas en cada volta, nun cartafol de proba de 5 000 entradas e en dous reais, `System32` e `WinSxS`:

| Maneira | Como le | Fronte á máis rápida |
|---|---|---|
| `std::fs::read_dir`, a de Rust | `FindFirstFileExW` con `FindExInfoBasic` e sen `FIND_FIRST_EX_LARGE_FETCH`; copia os 592 bytes de `WIN32_FIND_DATAW` e fai un `OsString` de cada nome | Arredor de dúas veces máis lenta |
| `FindFirstFileExW` | Pide as entradas de 4 KiB en 4 KiB, ou de 64 KiB en 64 KiB con `FIND_FIRST_EX_LARGE_FETCH`, que nas medidas foi máis lento | Arredor de 1,6 veces máis lenta |
| `GetFileInformationByHandleEx` con `FileFullDirectoryInfo` | En bloques do tamaño que se lle dá: 16 e 32 KiB foron os mellores, e 4 e 64 KiB, peores | A máis rápida, con 32 KiB |

  En `System32` manda o sistema de arquivos, seguramente polos seus *hard links*, e as tres van case igual; e polas rutas de WSL (`\\wsl.localhost\…`), que van por 9P, funcionan as tres, e manda a latencia de WSL. Cada rexistro de `FileFullDirectoryInfo` trae o nome e os atributos dunha entrada e, se é un punto de reanálise, a súa etiqueta, no lugar do tamaño dos atributos estendidos, que non pode ter: abonda para saber se é unha ligazón sen abrila, e abrir as entradas dun cartafol de OneDrive podería traelas da rede.
- **A orde do Explorador.** O Explorador de Windows ordena coma `StrCmpLogicalW`, e `CompareStringEx` con `SORT_DIGITSASNUMBERS` dá a mesma orde: primeiro os símbolos, despois os números polo seu valor (`file2` antes ca `file10`; cos mesmos valores, primeiro o que ten máis ceros diante: `001`, `01`, `1`) e despois as letras, sen distinguir maiúsculas; os acentos só desempatan (`cancion`, `canción`, `cancionero`); o `-` e o `'` non contan (`file1`, `file-1`, `file2`); e os números de máis de 19 cifras ordénanse mal. As claves de ordenación de `LCMapStringEx`, coas mesmas opcións, dan exactamente esa orde, e facer a clave de cada nome unha vez e comparalas byte a byte é varias veces máis rápido ca comparar os nomes con `CompareStringEx`. Unha comparación propia, sen Windows, iría igual de rápida, pero difire do Explorador nos nomes con `-`, que son moitos en `System32` e case todos en `WinSxS`.
- **Os ocultos noutros exploradores:**

| Explorador | Que é oculto | Por defecto |
|---|---|---|
| O Explorador de Windows | O atributo oculto; os ocultos de sistema, coma `desktop.ini`, teñen a súa propia opción | Agochados |
| VS Code | Os da opción `files.exclude`, coma `.git` | Os demais vense, tamén os que empezan por punto |
| Yazi | En Windows, os ocultos ou de sistema; nos outros sistemas, os que empezan por punto | Agochados; `.` móstraos |
| lf | En Windows, o atributo oculto; nos outros sistemas, os que empezan por punto | Agochados; `zh` móstraos |

  Git para Windows marca oculto o cartafol `.git` (`core.hideDotFiles = dotGitOnly`), e os outros que empezan por punto, coma `.github` ou `.vscode`, non.
- **Ordenar.** As ordenacións de Rust engaden ao binario uns 12 KB (a estábel) ou uns 9,7 KB (a inestábel) por cada tipo de lista, medido nun programa feito coma `meiga.exe`; por iso as listas curtas de meiga usan unha ordenación por inserción (subfase 2.5), que con miles de entradas sería moi lenta. Unha ordenación por mestura propia engade uns 1,5 KB, e con estas listas é máis rápida ca a estábel de Rust, porque o sistema de arquivos as dá case ordenadas: NTFS garda os nomes en maiúsculas, en orde binaria.
- **Os fíos.** Crear un fío e agardalo custa moito menos ca ler un cartafol de 5 000 entradas. Un cartafol de rede que non responde pode deter o fío que o le ata que Windows desiste, e un fío que remata co proceso pode deixar a memoria do proceso collida, coma o lector que atopou a 4.5 ([ADR 0036](0036-o-estado-de-cada-tab.md), decisión 9).
- **O nome `explorer.exe`.** Un antivirus pode vixiar máis un programa chamado `explorer.exe`, o nome do Explorador de Windows: nunha máquina con un deles, a primeira lectura do exemplo tardou centos de veces máis con ese nome ca con outro.

## Decisión

1. **O alcance** (decidido contigo): o modelo puro do explorador en `meiga-core::explorer`; a lectura nun fío en `meiga-win::folders`; un exemplo interactivo de consola, `cargo run -p meiga-win --release --example folders`; e un *benchmark* das maneiras de ler, `cargo bench -p meiga-win --bench listing`, tamén na CI, coma o do escáner. A 5.2 conecta a lectura á xanela e debuxa o panel.
2. **A lectura, con `GetFileInformationByHandleEx`** (decidido contigo): `FileFullDirectoryInfo`, en bloques de 32 KiB, sen `.` nin `..`, coa ruta con `\\?\` diante, para as rutas de máis de 260 caracteres e os nomes que rematan nun punto ou nun espazo. Cada entrada leva o seu nome e o que é ([`Kind`](../codigo/meiga-core.md)): cartafol, se ten o atributo de cartafol, tamén as ligazóns e as *junctions* a cartafoles; ligazón, se é un punto de reanálise cunha etiqueta que nomea outra entrada (as ligazóns simbólicas, as *junctions* e as ligazóns de WSL); oculta, se ten o atributo oculto; e, se o seu nome non é UTF-16 válido, coma permite Windows, *lossy*: móstrase con � no lugar do que non o é, e non se pode abrir. Os erros son os de Windows: un cartafol que non existe, sen permiso ou dun servidor que non está, o de `CreateFileW`; un arquivo, `ERROR_DIRECTORY`; e unha lectura cancelada, `ERROR_CANCELLED`. Unha raíz baleira, coma a dunha memoria USB nova, é un cartafol baleiro, aínda que Windows responda que non atopou ningún arquivo ([Tecnoloxías › Os cartafoles noutros programas](../tecnoloxias.md#73-os-cartafoles-noutros-programas)).
3. **A orde do Explorador** (decidido contigo): as claves de `LCMapStringEx` con `LCMAP_SORTKEY` e `SORT_DIGITSASNUMBERS`, na lingua do usuario, coas maiúsculas só cando nada máis distingue dous nomes; sempre os cartafoles primeiro; e dúas claves iguais, polos nomes, punto de código a punto de código, para que a orde sexa sempre a mesma. Ordénaas a ordenación por mestura de `meiga-core::sort`, estábel, que non mestura as metades que xa están en orde.
4. **Os ocultos** (decidido contigo): os que teñen o atributo oculto de Windows, tamén os de sistema; agochados por defecto e, ao mostralos, todos. Os que empezan por punto vense, coma no Explorador e no lf en Windows. A tecla para mostralos chega na 5.2; os nomes de Linux que empezan por punto, na 5.6.
5. **Un fío por lectura** (decidido contigo), «folder reader», que remata ao acabar: en repouso, o explorador non ten ningún. Dálle a listaxe, ou o erro, cun número, o *ticket* da petición, a quen a pediu (na 5.2, á xanela, co seu `Waker`). `Readings` garda a lectura da última petición e as anteriores, canceladas, ata que rematan os seus fíos (decidido contigo, despois da documentación do código): unha lectura nova cancela a anterior, antes do seu bloque seguinte ou antes de ordenar, e o modelo descarta a resposta dunha petición que xa non agarda; e ao saír, `Readings::finish` cancélaas todas e agarda por todos os seus fíos, cun só límite de tempo, coma meiga ten que facer cos seus fíos antes de saír ([ADR 0036](0036-o-estado-de-cada-tab.md), decisión 9): unha anterior aínda pode agardar por un cartafol de rede, ou ordenar un enorme. Soltar unha lectura tamén a cancela. Un cartafol de rede que non responde só detén o seu fío.
6. **Os cartafoles enormes ou lentos** (decidido contigo): a listaxe chega enteira e ordenada ao final, sen límite de entradas. Mentres, o explorador segue mostrando o que mostraba e di que le, e a 5.2 decide que mostra se tarda.
7. **O modelo** (presentado contigo): o cartafol que mostra, coas súas entradas ou o erro que non deixou lelas; as que mostra, coas ocultas ou sen elas; e a seleccionada, sempre unha se mostra algunha. Selecciona polo nome exacto: ao subir, o cartafol de onde vén; ao ler outra vez o cartafol, a que estaba; e ao agochar os ocultos, a mesma, ou a seguinte que se mostra, ou a última. Sobe desde o cartafol ao que vai, se agarda unha resposta: dúas veces ← soben dúas veces. Só entra nos cartafoles que pode abrir, e a selección non pasa do primeiro nin do último. As rutas son de Windows, con `\` entre as partes, sen `.` nin `..`, e cun `\` ao final só nas raíces (`C:\`, `\\servidor\recurso\`, e as mesmas con `\\?\`); unha ruta relativa, que o explorador non usa, queda coma está.
8. **O exemplo chámase `folders`**, coma o módulo, e non `explorer`, polo que fai un antivirus cun programa chamado `explorer.exe`.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Un exemplo que só lista un cartafol e mostra o tempo | Decidido contigo: un interactivo, que proba o modelo enteiro coas teclas de verdade, antes do panel. |
| Conectar xa a lectura á xanela, sen panel | Decidido contigo: na 5.2, co seu primeiro uso. Sería código que ninguén usaría. |
| Ler con `FindFirstFileExW`, ou con `std::fs::read_dir` | Decidido contigo: `GetFileInformationByHandleEx`. Arredor de 1,6 e de 2 veces máis lentas; `read_dir` evitaría o código `unsafe` e faría ela as rutas longas, pero o rendemento é o primeiro. |
| Unha orde propia en `meiga-core`, con ou sen o `-` e o `'` do Explorador | Decidido contigo: a de Windows. Sería pura e igual de rápida, pero precisaría as súas táboas para os acentos e as maiúsculas, só dalgunhas escrituras, e difiriría do Explorador. |
| Comparar os nomes con `CompareStringEx` | Varias veces máis lento ca facer as claves unha vez. |
| Ordenar coa ordenación estábel ou coa inestábel de Rust | Uns 12 KB ou uns 9,7 KB máis no binario, e máis lentas ca a de mestura con estas listas, case ordenadas. |
| Unha ordenación por montón (*heap sort*) | Medio KB, pero de dúas a catro veces máis lenta ca a de mestura nestas listas. |
| Os ocultos de sistema sempre agochados, coma o Explorador por defecto | Decidido contigo: ao mostrar os ocultos, todos. |
| Mostrar todo por defecto, ou agochar tamén os que empezan por punto en Windows | Decidido contigo: coma o Explorador. Windows non agocha os que empezan por punto, e en Windows son útiles: `.github`, `.vscode`. |
| Un fío do explorador, durmido mentres non le | Decidido contigo: un fío por lectura. Un cartafol que non responde atrasaría as lecturas seguintes, e o fío estaría aí sen traballo. |
| O *thread pool* de Windows | Decidido contigo: os seus fíos seguen vivos un tempo despois de cada lectura. |
| Gardar só a lectura da última petición, e agardar só por ela ao saír | Decidido contigo, despois da documentación do código: unha anterior aínda pode estar lendo, e o fin do proceso podería parala no medio do montón. Tampouco só no exemplo: a xanela da 5.2 precisa o mesmo. |
| Un límite de entradas | Decidido contigo: sen límite. Un cartafol enorme lese enteiro, nun fío, e pódese cancelar. |
| As entradas por lotes, sen ordenar mentres le | Decidido contigo: enteira e ordenada. A lista cambiaría de orde ao final, e a selección saltaría. |

## Consecuencias

**Positivas:**

- 5 000 entradas, desde a petición ata a listaxe ordenada no seu fío, nunha pequena parte do orzamento, e un `System32` real tamén: o *benchmark* mídeo en cada CI.
- A orde é a do Explorador, na lingua do usuario e en todas as escrituras, sen táboas de Unicode en meiga.
- Sen traballo en repouso: ningún fío, nin temporizador, nin vixía do cartafol; o fío de cada lectura remata con ela.
- A xanela nunca agarda por un cartafol: nin un de rede que non responde.
- Ao saír, meiga agarda un tempo, como moito, polos fíos de todas as lecturas, tamén os das canceladas.
- O modelo próbase enteiro sen Windows, tamén cunha proba que fai secuencias aleatorias de accións e respostas e comproba, despois de cada unha, o que o explorador promete; e a lectura, con cartafoles de verdade: as clases de entradas, a orde, os nomes que non son UTF-16 válido, as rutas longas, os erros e o fío.
- `meiga.exe` non cambia ata a 5.2, que é a que usa o código novo.

**Negativas e riscos:**

- A orde depende de Windows: da lingua do usuario e da versión, que Microsoft pode cambiar, coma no Explorador; as probas da orde supoñen unha lingua de Europa occidental, coma as da CI.
- Os números de máis de 19 cifras ordénanse mal, coma no Explorador.
- As ligazóns de WSL non levan o atributo de cartafol, así que o explorador as mostra coma arquivos, tamén as que levan a un cartafol: a 5.6 decide que facer con elas.
- Un nome que non é UTF-16 válido non se pode abrir.
- Un cartafol de rede que non responde ten o seu fío detido ata que Windows desiste; ao saír, meiga agardará por el só un tempo.
- Mentres ordena, as claves ocupan arredor do dobre ca os nomes.

## Referencias

- Microsoft: [`GetFileInformationByHandleEx`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex), [`FILE_INFO_BY_HANDLE_CLASS`](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-file_info_by_handle_class), [`FILE_FULL_DIR_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_full_dir_info), [MS-FSCC, `FileFullDirectoryInformation`](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/e8d926d1-3a22-4654-be9c-58317a85540b) (a etiqueta en `EaSize`, e os rexistros aliñados a 8 bytes), [`FINDEX_INFO_LEVELS`](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ne-minwinbase-findex_info_levels), [`LCMapStringEx`](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcmapstringex), [`CompareStringEx`](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-comparestringex), [`StrCmpLogicalW`](https://learn.microsoft.com/en-us/windows/win32/api/shlwapi/nf-shlwapi-strcmplogicalw) («the sort order may change in future versions of Windows») e [os atributos dos arquivos](https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants).
- Raymond Chen, [«What does the FIND_FIRST_EX_LARGE_FETCH flag do?»](https://devblogs.microsoft.com/oldnewthing/20131024-00/?p=2843).
- Rust 1.100.0: [`readdir`](https://github.com/rust-lang/rust/blob/1.100.0/library/std/src/sys/fs/windows.rs#L1219-L1283) e [`DirEntry`](https://github.com/rust-lang/rust/blob/1.100.0/library/std/src/sys/fs/windows.rs#L165-L196).
- Os outros exploradores: [VS Code 1.148.0](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/files/browser/views/explorerViewer.ts#L1450-L1468), [Yazi v26.9.1](https://github.com/sxyazi/yazi/blob/v26.9.1/yazi-fs/src/cha/kind.rs#L20-L43), [lf r42](https://github.com/gokcehan/lf/blob/r42/doc.md#L264-L277) e [Git, `core.hideDotFiles`](https://github.com/git/git/blob/v2.56.1/Documentation/config/core.adoc#L23-L27).
- [Tecnoloxías › Os cartafoles noutros programas](../tecnoloxias.md#73-os-cartafoles-noutros-programas).
- [Código › meiga-core › `explorer/mod.rs`](../codigo/meiga-core.md) e [Código › meiga-win › `folders.rs`](../codigo/meiga-win.md).
- [Subfases › 5.1 · Listaxe de cartafoles](../subfases/5.1-listaxe.md).

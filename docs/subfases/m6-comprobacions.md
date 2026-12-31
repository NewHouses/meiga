# Mantemento M6 · As comprobacións con xanela e o peche ao abrir

> **Entrega:** [PR #83](https://github.com/NewHouses/meiga/pull/83), despois da subfase 9.4: un erro de meiga, arranxado, polo que ás veces tardaba 10 s en saír se se pechaba mentres arrancaba unha tab; e as cinco cousas das comprobacións con xanela que quedaran pendentes, a que o destapou entre elas. As medicións fixéronse nos *runners* da CI.

## Obxectivo

Pechar o que quedara apuntado das comprobacións con xanela entre a 8.6 e a 9.2: por que `check-window.ps1` fallaba algunha vez ao pechar meiga; as que fallaban de cando en vez sen culpa de meiga; as que non se decatarían dun fotograma que non chega á pantalla; e o que ningunha miraba.

- **Feito cando:** as comprobacións pasan moitas veces seguidas nos *runners* e fallan cos erros que teñen que ver, e meiga remata no momento tamén se se pecha mentres arranca unha tab.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `crates/meiga-win/src/conpty.rs` | Unha sesión que se pecha cando o seu programa acaba de conectarse á consola remata os seus programas no momento, coma unha que se pecha antes: mentres o programa non escriba nada, e como moito 1 s. | [Código › meiga-win › `conpty.rs`](../codigo/meiga-win.md#cratesmeiga-winsrcconptyrs) |
| `crates/meiga-win/tests/conpty.rs` | Unha proba nova, ademais da de `conpty.rs`: as sesións que se pechan mentres o seu programa se conecta rematan no momento. A do lanzador escribe algo primeiro, para chegar aínda ao caso que busca; e a do proceso que sae xa non lles deixa 10 s ás sesións que arrancan. | [Código › meiga-win › `tests/conpty.rs`](../codigo/meiga-win.md#cratesmeiga-wintestsconptyrs) |
| `tools/check-boxes.ps1`, `check-config.ps1`, `check-emoji.ps1`, `check-links.ps1` e `check-theme.ps1` | Len os píxeles que ten a xanela, coma `check-scroll.ps1` desde a 9.2, e non os que pintaría se llo pedisen. | [Código › ferramentas](../codigo/ferramentas.md#toolscheck-emojips1) |
| `tools/check-away.ps1` | O mesmo; e déixalle a meiga tempo para saber que ninguén a ve, porque Windows avisa por separado a meiga e á comprobación. | [Código › ferramentas](../codigo/ferramentas.md#toolscheck-awayps1) |
| `tools/check-shell.ps1` | Le o fío da xanela antes de pechala. Despois é 0, e o fío 0 dá as xanelas de todos os programas. | [Código › ferramentas](../codigo/ferramentas.md#toolscheck-shellps1) |
| `tools/check-scroll.ps1` | Dous casos novos: as filas non se moven debaixo dunha descrición emerxente, a do botón + e a dunha ligazón. | [Código › ferramentas](../codigo/ferramentas.md#toolscheck-scrollps1) |
| `docs/adr/0028-as-sesions-fora-do-fio-da-xanela.md` | A decisión 8, o peche mentres o programa se conecta, colle tamén o que acaba de conectarse. | [ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md) |
| `docs/arquitectura.md` e `docs/tecnoloxias.md` | O mesmo peche; e con que se len os píxeles dunha xanela. | [Arquitectura › Sesións](../arquitectura.md#sesións-a-shell-o-conpty-e-os-dous-fíos) e [Tecnoloxías › §96](../tecnoloxias.md#96-desprazar-o-texto) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## O peche ao abrir

**Que pasaba.** Ao pechar meiga en canto aparecía, ou unha tab en canto se abría, ás veces o programa e a súa consola quedaban vivos, e meiga non saía ata 10 s despois. A xanela xa non estaba, así que só se notaba en que o proceso seguía. Viuno `check-window.ps1`, que pecha meiga en canto pinta, na CI da 8.7, e seguramente tamén na da [4.4](4.4-bash.md).

**Por que.** Cando un programa se conecta á súa consola, o ConPTY dío na saída. meiga tomaba ese aviso por bo, e pechaba a consola coma sempre. Pero o ConPTY só lles pide unha vez aos programas que se pechen, e un que aínda está arrancando non atende a petición. Quedaban os dous vivos, ata que meiga os remataba aos 10 s, o límite dunha sesión bloqueada ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)).

**O arranxo.** Nada di cando remata de arrancar un programa, pero un que escribe algo xa corre. Ata entón, e como moito 1 s, meiga remata os programas da sesión no canto de pedirlles que se pechen, coma xa facía desde o M3 cos que aínda non se conectaran. O tempo é para os programas que non escriben nada ao empezar: pasado, péchanse coma sempre.

**Canto pasaba.** Pechando meiga en canto pinta, ou pouco despois, ata 2,5 s con 60 á vez, en catro *runners* da CI, dous con Windows Server 2022 e dous con 2025. Contan as que seguían aos 3 s cun programa aínda vivo; antes, todas tardaron uns 10:

| meigas á vez | Antes | Agora |
|---|---|---|
| 1 | 4 de 1 600 (0,3 %) | 0 de 6 000 |
| 4 | 182 de 8 400 (2,2 %) | 0 de 16 000 |
| 8 | 137 de 8 000 (1,7 %) | 0 de 16 000 |
| 12 | 168 de 4 000 (4,2 %) | 0 de 24 000 |
| 30 | 87 de 4 000 (2,2 %) | 0 de 24 000 |
| 60 | 257 de 24 000 (1,1 %) | 4 de 24 000 (0,02 %) |

As catro de agora pasaron nos mesmos dous segundos, nun *runner* co disco parado. Outras nove saídas pasaron dos 3 s sen ningún programa vivo, naquel mesmo *runner* e en dous intres: nas catro que o depurador puido abrir, meiga agardaba polo disco para gardar a sesión.

**O límite.** Canto fai falta depende da carga da máquina: con 60 e 120 meigas á vez, sen límite, perdéronse 485 de 48 000 peches. Ningún era dun programa que xa escribira algo; 481 chegaron nos primeiros 75 ms despois do aviso, un, 505 ms despois, e tres, antes del (*Pendente*). A primeira versión era de 250 ms; a revisión do código atopou que non abondaban cunha máquina moi ocupada.

**O que custa.** Un programa que se pecha no seu primeiro segundo, e que non escribiu nada, remata sen que ninguén lle avise, co código 1.

## As comprobacións

- **O que mostra a xanela.** `PrintWindow` pídelle á xanela que se pinte outra vez noutro sitio, e meiga contesta co seu *framebuffer*: un fotograma composto que nunca chegase á pantalla pasaba a comprobación. Agora seis comprobacións máis copian os píxeles da propia xanela, coma `check-scroll.ps1`.
- **As dúas carreiras de `check-away.ps1`.** Mira que meiga non debuxa nada mentres ninguén a ve. Pero Windows avisa por separado a meiga e á comprobación de cada cambio, e nun *runner* cargado un dos dous pode ir por diante: na 9.1, meiga soubo que a xanela estaba agochada máis de 100 ms despois; e na 8.7, que a sesión voltaba conectarse, un pouco antes. A comprobación apunta agora canto mide o rexistro dos fotogramas cada 10 ms, e cada caso di desde cando e ata cando conta.
- **As descricións emerxentes.** Van por riba do terminal, así que as súas filas non se poden mover mentres se ve unha ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md), decisión 2), e ningunha comprobación o miraba. Precisan o punteiro do sistema: se Windows non deixa movelo, coma co cliente do Escritorio remoto minimizado, `check-scroll.ps1` dío e segue co demais.

## Decisións e alternativas descartadas

Tomounas a sesión a noite do 30 ao 31 de decembro, coa regra desa noite: sen preguntar, coa opción recomendada de cada dúbida.

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Arranxar o peche neste mantemento | Apuntalo e deixalo | É un erro de meiga, e xa se sabía repetir e medir. |
| Rematar os programas mentres o programa non escriba nada, e como moito 1 s | Só un tempo; ou un máis curto, 50 ou 250 ms | Un programa que xa escribe recibe o peche, e non hai que rematalo. E os curtos non abondan cunha máquina moi ocupada ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md)). |
| Deixar en 10 s o límite dunha sesión bloqueada | Baixalo | Windows dálle a cada programa 5 s para pecharse, e cortaríanse sesións que van ben, pero amodo. |
| Copiar os píxeles da xanela (`BitBlt` desde o seu contexto) | Seguir con `PrintWindow` | Coas copias estragadas, `PrintWindow` non ve que meiga deixa de presentar os fotogramas. |
| Darlle a meiga 1 s para saber que ninguén a ve | Os 100 ms de antes | Falla sen culpa de meiga. Un segundo despois, segue mirando dous segundos nos que non debe debuxar nada. |
| Seguir sen as descricións emerxentes se non hai punteiro, dicíndoo | Fallar, coma `check-theme.ps1` | As outras nove liñas serven igual, e na CI sempre hai punteiro. |
| Que o lanzador da proba escriba algo antes | Deixar a proba coma estaba | Agora unha sesión que non escribiu nada remata no momento, e a proba xa non chegaría ao segundo programa, que é o que mira. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #83](https://github.com/NewHouses/meiga/pull/83), os cinco *checks* obrigatorios en verde.

   **Resultado esperado**, en **Build and test (Windows)**, no paso que comproba que o texto se move, dúas liñas novas:

   ```text
   OK: with the tooltip of the button that opens a tab over the terminal, its rows do not move, and the window is right once it closes (… frames), also in the frame in which the text goes down.
   OK: with the tooltip of a link over the terminal, its rows do not move, and the window is right once it closes (… frames), also in the frame in which the text goes down.
   ```

### Na túa máquina

2. **As probas do peche ao abrir:**

   ```powershell
   cargo test -p meiga-win --test conpty sessions_dropped
   ```

   **Resultado esperado:** `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out`, nuns 10 s: na do lanzador, algún dos seus segundos programas queda atrapado, e meiga remátao aos 10 s, coma debe.

3. **meiga, pechada en canto pinta:**

   ```powershell
   cargo build --release
   .\tools\fetch-conpty.ps1 -Destination (Resolve-Path target\release).Path
   .\tools\check-window.ps1
   ```

   **Resultado esperado:** as liñas do ConPTY, e despois só liñas `OK:`. Abre e pecha dúas xanelas, cunha configuración e unha sesión propias, sen tocar as túas.

4. **As comprobacións que cambian,** coa sesión conectada e sen tocar o rato nin o teclado mentres corren:

   ```powershell
   foreach ($check in 'scroll', 'boxes', 'emoji', 'theme', 'config', 'links') { & ".\tools\check-$check.ps1" }
   ```

   **Resultado esperado:** liñas `OK:`, once na primeira, e en `boxes`, `emoji` e `links` tamén unha co tamaño das celas. Mentres corren, o punteiro móvese só, e ao final volta onde estaba. `check-away.ps1` tamén corre eiquí, pero só mira o outro escritorio virtual: a sesión bloqueada e a desconectada, só na CI.

5. **Todas as probas:**

   ```powershell
   cargo test --workspace
   ```

   **Resultado esperado:** 1 347 probas e unha ignorada, dúas máis ca no M5: unha en `conpty.rs`, `133 passed`, e outra en `tests/conpty.rs`, `31 passed; 0 failed; 1 ignored`.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 347 probas e a ignorada (no M5, 1 345). |
| Revisión do código | Atopou dúas cousas en `conpty.rs`, arranxadas: o límite curto, e que o lector apuntaba tarde que o programa escribe. Nos scripts, ningunha. |
| A proba nova | Sen o arranxo, falla as seis veces que se probou, tres con cada ConPTY, o do M4 e o do M5; con el, pasa sempre. |
| Mutantes | `cargo mutants --in-diff` nas liñas que cambian en `conpty.rs`: 19, 18 collidos e un que non compila. |
| O peche ao abrir | De 110 000 peches, catro sesións cun programa vivo aos 3 s, nun *runner* co disco parado (táboa de enriba). |
| `check-away.ps1` | 240 de 240, en catro *runners*, dous con Windows Server 2022 e dous con 2025. |
| As outras seis e `check-shell.ps1` | 6 de 6 cada unha ao 100 %, e 6 de 6 ao 175 %. |
| Copias de meiga estragadas | Sen a descrición das ligazóns, ou sen a da barra, no que tapa o terminal: a `check-scroll.ps1` de antes pasa, e a de agora falla. Se só presenta a primeira parte de cada fotograma, fallan `check-theme.ps1` e `check-links.ps1`; e se non presenta nada despois do primeiro, as cinco e `check-away.ps1`. Coas de antes pasaban todas. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- **Un programa que tarda máis dun segundo en conectarse, ou en arrancar despois,** coma cun disco parado, aínda pode perder o peche, e meiga remátao aos 10 s. Pasoulles a tres das 485, e seguramente ás catro de enriba. Agardar máis non é de balde: un programa con xanela propia nunca se conecta, e a súa sesión agarda sempre ese tempo.
- **Neste ordenador, con moita carga,** unha sesión de cada varios miles non arranca: a consola queda creando a súa xanela agochada, e nunca atende o programa. Viuse coas probas, con 80 sesións á vez, igual co ConPTY do M4 ca co do M5. Nos *runners*, ningunha de 240 000. Se a unha tab lle pasase, quedaría en branco, e abonda con pechala e abrir outra.
- **O segundo programa dunha tab:** se a sesión se pecha mentres outro programa que lanzou a shell se conecta á consola, coma o `git` dun *prompt*, o peche pódese perder igual, e meiga remátao aos 10 s. Mírao a proba do lanzador. A saída non di cando se conecta ese programa.
- O demais segue coma na [9.4](9.4-grella.md#pendente), agás a instrución AVX, que pechou o [M5](m5-conpty.md), e o que pecha este mantemento: as comprobacións con `PrintWindow`, as descricións emerxentes, o peche de `check-window.ps1`, as dúas carreiras de `check-away.ps1` e a caixa allea de `check-shell.ps1`.

## Seguinte paso

A subfase 9.5 · Informe final: a comparativa de meiga co Warp e co Windows Terminal en todos os escenarios, e a decisión sobre que se publica.

# Mantemento M4 · ConPTY 1.25.261218001

> **Entrega:** [PR #69](https://github.com/NewHouses/meiga/pull/69), despois da subfase 8.2: o ConPTY 1.25.261218001, unha proba para Ctrl+AltGr nos programas que len a entrada coma VT, dúas comprobacións con xanela que agora pasan tamén nunha pantalla ao 150 %, e a documentación. O código de meiga non cambia. As medicións fixéronse en local, e os seus números non se publican, porque describen unha máquina concreta: eiquí só se comparan.

## Obxectivo

Poñer ao día o ConPTY que leva meiga. O *job* *ConPTY version* da CI falla cando nuget.org ten unha versión estábel máis nova ca a que fixa `tools/fetch-conpty.ps1`, e fallou na execución manual da 8.2 e na programada do luns 21 de decembro: saíra a 1.25.261218001, e a fixada era a 1.25.261109001, desde o [M1](m1-mantemento.md).

- **Feito cando:** meiga pasa todas as comprobacións co ConPTY novo, sen gastar máis, e o *job* *ConPTY version* volta pasar.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `tools/fetch-conpty.ps1` | O ConPTY 1.25.261218001, o do Windows Terminal 1.25.3521.0: a versión e o SHA-256 do paquete. | [Código › ferramentas](../codigo/ferramentas.md#toolsfetch-conptyps1) |
| `crates/meiga-win/tests/conpty.rs` | Unha proba nova: un Ctrl mantido antes de AltGr chégalle co seu carácter de control a un programa que le a entrada coma VT. Un papel novo do axudante das probas, `listener`, fai de programa. | [Código › meiga-win › `tests/conpty.rs`](../codigo/meiga-win.md#cratesmeiga-wintestsconptyrs) |
| `tools/check-restore.ps1` e `tools/check-recovery.ps1` | Xanelas de polo menos 900 píxeles de ancho en todos os pasos, máis anchas ca a xanela máis estreita de meiga ata unha escala do 200 %, de 880, e que caben, desde as súas esquinas, na pantalla da CI, de 1024 × 768: no paso 8, de 960 e de 1800 (esta, gardada ao dobre dos puntos por polgada do monitor, arredor de 900 cos do monitor); e, nos pasos 7 e 9 de `check-restore.ps1` e no 7 de `check-recovery.ps1`, de 900. Ao 150 %, a xanela máis estreita de meiga ten 663 píxeles, máis ca os 640 e os 604 do paso 8 de antes, e as dúas comprobacións fallaban; ao 175 % e ao 200 %, fallarían tamén noutros pasos. | [Código › ferramentas](../codigo/ferramentas.md#toolscheck-restoreps1) |
| `docs/tecnoloxias.md` | A versión do ConPTY, e como distingue a consola o Ctrl de verdade do de AltGr. | [Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows) |
| `docs/codigo/` | A versión, en `ferramentas.md` e `meiga-core.md`; a proba nova, en `meiga-win.md`; e os tamaños novos das dúas comprobacións, en `ferramentas.md` e `meiga-win.md`. | [Código](../codigo/README.md) |
| `docs/subfases/8.2-caixas.md` | Un erro da 8.2: a súa execución manual da CI pasou nos tres *jobs* obrigatorios e no da cobertura, e non en catro obrigatorios. | [8.2 › Resultados](8.2-caixas.md#resultados) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## O que trae o ConPTY novo

A 1.25.261218001 é a do Windows Terminal 1.25.3521.0, publicada o 19 de decembro ([notas da versión](https://github.com/microsoft/terminal/releases/tag/v1.25.3521.0)), e a anterior, a 1.25.261109001, era a do 1.25.3131.0. Entre as dúas hai oito cambios ([a comparación](https://github.com/microsoft/terminal/compare/v1.25.3131.0...v1.25.3521.0)). Catro están na consola, que vai no `OpenConsole.exe` do paquete:

- **Ctrl+AltGr+tecla nos teclados internacionais.** Un programa que le a súa entrada coma secuencias de terminal virtual, coma o bash de WSL, recibe caracteres, e non teclas: a consola converte cada tecla en VT cando lle chega. Unha tecla con AltGr leva o Ctrl esquerdo e o Alt dereito, e a consola só toma o Ctrl por de verdade se baixou máis de 50 ms antes ca o Alt, porque AltGr dá os dous á vez ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)). A versión anterior xa non apuntaba cando baixaban, desde un arranxo do protocolo de teclado de Kitty ([microsoft/terminal#20052](https://github.com/microsoft/terminal/pull/20052)), e perdía sempre o Ctrl: Ctrl+AltGr+º, no teclado español e galego, daba `\`, e non Ctrl+\ (0x1C). A nova volta apuntalo ([microsoft/terminal#20957](https://github.com/microsoft/terminal/pull/20957), que arranxa [#20956](https://github.com/microsoft/terminal/issues/20956)). Compróbano a proba nova e o paso 7.
- **Cinco arranxos de seguridade,** que xa estaban no Windows ([microsoft/terminal#21033](https://github.com/microsoft/terminal/pull/21033)): as aplicacións de integridade baixa xa non poden ler o historial nin escribir os alias da consola; e catro escrituras ou lecturas fóra da memoria reservada que podía provocar a saída dun programa: cunha fonte descargada (DRCS, `DECDLD`) demasiado grande, ao borrar filas dunha imaxe Sixel, ao cambiarlle o tamaño, e nas filas do búfer da consola.
- **As aplicacións de integridade baixa** conectadas á consola xa non poden ler a súa saída nin escribir na súa entrada ([microsoft/terminal#21058](https://github.com/microsoft/terminal/pull/21058)): o módulo que o fai xa estaba no Windows, e agora está no código aberto.
- **A CPU alta despois dun *handoff*,** cando o Windows Terminal é o terminal predeterminado e a consola lle pasa un programa ([microsoft/terminal#21063](https://github.com/microsoft/terminal/pull/21063)). meiga non o fai: lanza os seus programas no seu ConPTY. Cos dous ConPTY, a consola dunha sesión parada non gasta CPU.

Os outros catro son do Windows Terminal: o rato VT ao soltar un Ctrl+clic nunha ligazón OSC 8 ([microsoft/terminal#20914](https://github.com/microsoft/terminal/pull/20914)), o aviso antes de abrir máis tipos de URL ([#20923](https://github.com/microsoft/terminal/pull/20923)), unha fuga nos menús ([#21032](https://github.com/microsoft/terminal/pull/21032)) e o *win32-input-mode* con Bloq Maiús ([#21044](https://github.com/microsoft/terminal/pull/21044)): ao soltar unha tecla, o evento levaba o carácter sen Bloq Maiús, porque `ToUnicodeEx` non recibía o estado desa tecla. meiga non ten ese erro: pásalle a `ToUnicodeEx` o estado enteiro do teclado ([Código › meiga-win › `keyboard.rs`](../codigo/meiga-win.md#cratesmeiga-winsrckeyboardrs)).

`conpty.dll` ten o mesmo código: só se compilou outra vez. Tampouco cambian as táboas coas que a consola mide os grafemas, que meiga copiou na 8.1 ([Código › meiga-core › `grapheme/tables.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcgraphemetablesrs)). O paquete mide 1 758 854 bytes (antes, 1 763 943), cos mesmos arquivos e a mesma licenza, MIT; `conpty.dll`, 117 048 bytes (antes, 119 608), e `OpenConsole.exe`, 1 084 256 (antes, 1 089 336), os dous asinados por Microsoft.

## Como se mediu

Coa mesma compilación de meiga e os dous ConPTY, alternando:

- **Ctrl+AltGr:** unha sonda fóra de meiga, co `meiga-win` do repositorio, escribiu en cada ConPTY os eventos de tecla do *win32-input-mode* coma meiga, coas pausas de verdade, para un programa que le a súa entrada coma VT: o Ctrl esquerdo mantido 300 ms antes de AltGr+º, despois AltGr+º só, e unha `q`, tres veces con cada un. Despois, a proba nova fai o mesmo, cunha pausa de 1 s.
- **A consola parada:** o exemplo `conpty` de `meiga-win`, cun PowerShell parado, e a CPU do seu `OpenConsole.exe` en 15 s, dúas veces con cada ConPTY.
- **Os escenarios:** coma no M1, con `run-scenario.ps1 -Start -Maximized`: o repouso e o *spinner*, unha vez con cada ConPTY; a saída masiva, catro veces (o de antes, o novo, o novo e o de antes) e outras oito (o novo, o de antes, o de antes, o novo…); e o arranque, con `measure-startup.ps1`, catro veces de 20 arranques (o de antes, o novo, o de antes e o novo). A máquina estaba ocupada por outros programas, que usaban de 6 a 16 dos seus 16 procesadores lóxicos (na saída masiva, de 12 a 16).
- **A saída masiva, outra vez** (decidido contigo), porque saíu con moito ruído: por pares de unidades seguidas, en orde ABBA (o novo e o de antes, o de antes e o novo…), despois dunha unidade de cada que non conta, e sen os pares nos que alguén usou o rato ou o teclado. 16 pares en meiga, dos que quedan 12; e 12 do ConPTY só, sen meiga, dos que quedan 10, co exemplo `conpty` de `meiga-win`, sen xanela, imprimindo o mesmo arquivo co escenario de PowerShell. Cada par dá a razón entre o novo e o de antes, e o test de Wilcoxon para pares di se a diferenza é significativa.
- **O *spinner*, outra vez:** na consola soa e por pares, porque na única unidade de cada, en meiga, o OpenConsole novo espertou máis, coa máquina máis cargada. 6 pares en orde ABBA, co exemplo `conpty` de `meiga-win`, sen xanela, executando o escenario de PowerShell, e `measure.ps1 -Id`, 60 s cada un. Os espertares e os ciclos do OpenConsole compáranse por pares, e nun modelo que ten en conta a carga da máquina.

## Decisións e alternativas descartadas

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Un mantemento propio, o M4, despois da 8.2 e antes da 8.3 (decidido contigo) | Poñelo na 8.2 | A 8.2 xa estaba en revisión, e o ConPTY novo pasa polas súas propias comprobacións. |
| Actualizar agora | Esperar á seguinte versión | Trae cinco arranxos de seguridade na consola, que le a saída dos programas, e arranxa Ctrl+AltGr+tecla no teclado español e galego. |
| Unha proba de integración para Ctrl+AltGr (decidido contigo) | Só a sonda de fóra e un paso a man | Garda o comportamento nos ConPTY que veñan: falla co de antes. Cunha pausa de 1 s, longa, para que unha máquina lenta non xunte as teclas. |
| As 26 comprobacións con xanela co ConPTY novo (decidido contigo) | Só as que máis usan o ConPTY e o teclado | O ConPTY está detrás de todas as tabs. |
| As medicións do M1, alternando os dous ConPTY co mesmo `meiga.exe` (decidido contigo) | Só a saída masiva e o arranque, ou ningunha | A consola le toda a saída dos programas, e os arranxos de seguridade tocan esa lectura. |
| Un paso a man en WSL, co teclado galego (decidido contigo) | Sen ese paso | É onde se nota o arranxo. |
| Un parágrafo na §41 de [tecnoloxías](../tecnoloxias.md#41-o-teclado-en-windows), sobre como distingue a consola o Ctrl de AltGr (decidido contigo) | Só a versión, na §33 | Explica a proba nova, e o que pasa co Ctrl nos programas de WSL. |
| Apuntar para a 8.5 dous cambios do Windows Terminal nas ligazóns (decidido contigo) | Non apuntalos | A 8.5 trae as ligazóns a meiga (*Pendente*). |
| O erro do documento da 8.2, nun commit propio (decidido contigo) | Deixalo | Contaba mal a CI. |
| Arranxar no M4, nun commit propio, as dúas comprobacións con xanela que fallaban nunha pantalla ao 150 % (decidido contigo) | Apuntalas en *Pendente*, para a 8.6 | Fallaban polo tamaño que pedían, e non polo ConPTY: co de antes fallaban igual. O arranxo é pequeno, e sen el ningunha tanda en local a esa escala pasaría enteira. |
| Medir outra vez a saída masiva, nunha tanda máis longa e por pares (decidido contigo, nun segundo formulario: o primeiro dera mal a diferenza da primeira tanda) | Aceptar a primeira, ou esperar a que a máquina estivese tranquila | A primeira saíu con moito ruído, e co novo máis lento en 5 de 6 pares, aínda que sen diferenza significativa. |
| Medir outra vez o *spinner*, na consola soa e por pares | Quedar cunha unidade de cada | Nela, o OpenConsole novo espertou un 17 % máis, coa máquina máis cargada; e un dos cambios da consola ([microsoft/terminal#21063](https://github.com/microsoft/terminal/pull/21063)) toca o seu fío da entrada e as notificacións de accesibilidade. |
| Non cambiar o ADR 0004 nin os documentos da 1.4 e do M1, que citan as versións anteriores do ConPTY | Actualizalos | Coma no M1: contan o que se decidiu e o que se fixo entón. A versión de agora está no script e na documentación do código. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Se abres *Windows PowerShell* (a versión 5.1, que trae Windows), os scripts non se executan: só mostran o comando para facelo con `pwsh`. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #69](https://github.com/NewHouses/meiga/pull/69), os tres *checks* obrigatorios en verde, **Build and test (Windows)**, **Load scenarios (bash)** e **Dependency policy (cargo-deny)**, e o da cobertura, **Coverage (Windows)**.

   **Resultado esperado**, en **Build and test (Windows)**:

   - *Download the ConPTY for the tests and the package*:

     ```text
     Microsoft.Windows.Console.ConPTY 1.25.261218001: downloaded from nuget.org, 1758854 bytes, with the expected SHA-256.
     conpty.dll: version 1.25.2612.18001, 117048 bytes, signed by Microsoft Corporation.
     OpenConsole.exe: version 1.25.2612.18001, 1084256 bytes, signed by Microsoft Corporation.
     conpty.dll and OpenConsole.exe are in D:\a\meiga\meiga\target\conpty
     ```

   - *Test*: a liña das probas do ConPTY, `test result: ok. 27 passed; 0 failed; 1 ignored`, unha máis ca na 8.2.
   - *Check the recovery of the session*: a última liña, coa sesión máis ancha, `OK: a session saved at 192 dots per inch opens, on a monitor of 96, with the same corner, and the size that keeps its client area in device-independent pixels, 1800 x 900 to 903 x 452; and a tab with a folder of Linux keeps its home folder of Linux, which meiga saves again.`

### Na túa máquina

2. **Descarga a rama do PR:**

   ```powershell
   git fetch origin
   git switch m4-conpty
   ```

3. **O ConPTY novo:**

   ```powershell
   .\tools\fetch-conpty.ps1
   ```

   **Resultado esperado:** a primeira vez, descarga o paquete e comproba o seu SHA-256, coma na CI (paso 1). As seguintes, só comproba o que xa ten:

   ```text
   Microsoft.Windows.Console.ConPTY 1.25.261218001: the package is already in …\target\conpty.
   conpty.dll: version 1.25.2612.18001, 117048 bytes, signed by Microsoft Corporation.
   OpenConsole.exe: version 1.25.2612.18001, 1084256 bytes, signed by Microsoft Corporation.
   conpty.dll and OpenConsole.exe are in …\target\conpty
   ```

4. **Non hai outro máis novo:**

   ```powershell
   .\tools\fetch-conpty.ps1 -CheckLatest
   ```

   **Resultado esperado:** `OK: 1.25.261218001 is the latest stable version of Microsoft.Windows.Console.ConPTY on nuget.org.` Se Microsoft publica outra, o script falla e di cal é.

5. **Pasa as comprobacións e compila:**

   ```powershell
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo deny check
   .\tools\package.ps1
   .\tools\check-imports.ps1
   .\tools\check-docs.ps1
   .\tools\check-powershell.ps1
   (Get-Item .\target\release\meiga.exe).Length
   ```

   **Resultado esperado:** ningún erro.

   - `cargo test`: 1 157 probas e unha ignorada, unha máis ca na 8.2, en `tests/conpty.rs`: `27 passed; 0 failed; 1 ignored`.
   - `check-imports.ps1`, as mesmas DLL ca na 8.2, e `OK: no dependencies on the Visual C++ runtime.`
   - `check-docs.ps1`: `OK: 14858 relative links checked in 126 files.`
   - `check-powershell.ps1`: `OK: the 45 scripts ask for PowerShell 7, and Windows PowerShell 5.1 shows how to run them.`
   - O tamaño de `meiga.exe`, `1488896`, coma na 8.2: o código de meiga non cambia.

6. **A proba nova, soa:**

   ```powershell
   cargo test -p meiga-win --test conpty a_ctrl_held_before_altgr
   ```

   **Resultado esperado:** `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 27 filtered out`, nun segundo e pico.

7. **Ctrl+AltGr nun programa de WSL.** Precisas WSL e o teclado galego ou español. Abre meiga cunha tab de WSL:

   ```powershell
   .\target\release\meiga.exe wsl
   ```

   Na xanela, pon o teclado galego, se non o tes (Win+Espazo), e escribe no bash esta orde, que le unha tecla e mostra o seu código:

   ```bash
   stty raw -echo; head -c 1 | od -An -tx1; stty sane
   ```

   Preme e mantén o Ctrl esquerdo, e, sen soltalo, AltGr+º (a tecla de enriba do Tab).

   **Resultado esperado:** ` 1c`, Ctrl+\ (0x1C). Repite a orde e preme só AltGr+º: ` 5c`, a barra `\`. Co ConPTY de antes, o de `main`, as dúas dan ` 5c`. Pecha a tab con `exit`.

8. **As comprobacións con xanela, co ConPTY novo.** Antes, copia un texto calquera, porque cinco delas usan o portapapeis, e devólveno ao acabar. Mentres corren, non premas o rato nin o teclado:

   ```powershell
   foreach ($check in 'window', 'present', 'keyboard', 'mouse', 'resize', 'tabs', 'tabbar', 'menu', 'rename', 'profiles', 'shell', 'state', 'shortcuts', 'exit', 'manytabs', 'titlebar', 'explorer', 'groups', 'groupmenu', 'tabdrag', 'groupdrag', 'session', 'restore', 'recovery', 'emoji', 'boxes') {
       & ".\tools\check-$check.ps1"
   }
   ```

   **Resultado esperado:** as mesmas liñas `OK:` ca na 8.2, sen ningún erro, agás a última de `check-recovery.ps1`, coa sesión máis ancha: a 96 puntos por polgada, `1800 x 900 to 903 x 452`, e a 144, nunha pantalla ao 150 %, `1800 x 900 to 904 x 452`. Tamén nunha pantalla ao 150 %, na que `check-restore.ps1` e `check-recovery.ps1` fallaban antes.

9. **(Opcional) Mide meiga.** Cada escenario leva uns 3 minutos: non toques nada mentres corren, e pecha os programas que gasten CPU.

   ```powershell
   .\tools\perf\run-scenario.ps1 idle -Start .\target\release\meiga.exe -Maximized
   .\tools\perf\run-scenario.ps1 spinner -Start .\target\release\meiga.exe -Maximized
   .\tools\perf\run-scenario.ps1 bigfile -Start .\target\release\meiga.exe -Maximized
   .\tools\perf\measure-startup.ps1
   ```

   **Resultado esperado:** os orzamentos de sempre. Na fila `terminal`, en repouso, `cpu_pct` **0,00** e `ctx_per_s` **0 ou moi preto**, e na fila `console`, o OpenConsole, tamén **0,00**; co *spinner*, `cpu_pct` **por debaixo de 1**; coa saída masiva, `Printing took … s on average` **por debaixo de 1,13 s** e `cpu_s` **por debaixo de 2,0**; e `measure-startup.ps1`, a mediana por debaixo de 150 ms. Se algunha medición sae en amarelo, `Not stable`, a máquina estaba ocupada: repítea.

10. **Os resultados non chegan a Git:**

    ```powershell
    git status --short
    ```

    **Resultado esperado:** ningunha liña. Os CSV das medicións están en `.perf\`, que Git ignora.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy, test e deny | Pasan: 1 157 probas e a ignorada (na 8.2, 1 156). A nova, en `tests/conpty.rs`, leva un segundo e pico. |
| `meiga.exe` | 1 488 896 bytes, coma na 8.2: o código non cambia. Importa as mesmas nove DLL. |
| O ConPTY | As probas de integración do ConPTY pasan igual, tamén as que comproban que pasa sen cambios os títulos e o que din as shells, e que mide os grafemas coma meiga. |
| Ctrl+AltGr | Na sonda, co ConPTY de antes, o programa leu `\` as dúas veces (`5c 5c 71`), e co novo, Ctrl+\ e despois `\` (`1c 5c 71`), as tres veces. A proba nova pasou oito veces seguidas co novo, tamén coas outras do arquivo á vez, e falla co de antes. |
| A consola parada | Cos dous ConPTY, o `OpenConsole.exe` dunha sesión parada non gastou CPU en 15 s. |
| O repouso | Igual: cos dous ConPTY, meiga e o seu OpenConsole, 0 % de CPU, e espertan as mesmas veces. |
| A saída masiva | Igual, dentro do ruído. Na tanda por pares, en meiga, imprimir levou un 3 % máis co novo (a media xeométrica das razóns; máis en 7 dos 12 pares), e a CPU de meiga e a do seu OpenConsole, un 1 e un 2 % máis; e o ConPTY só, sen meiga, un 9 % menos (máis en 4 dos 10 pares). Ningunha diferenza é significativa: no test de Wilcoxon, p de 0,28 a 0,79. A máquina seguía ocupada por outros programas, de media ao 72–87 % da súa CPU. Na primeira tanda, máis curta e con máis carga, as unidades variaron moito: co novo, a media, un 27 % máis, e a mediana, un 12 %, tampouco significativo (por pares, en 6, p = 0,09). |
| O *spinner* | Igual, coa mesma carga. Cos dous ConPTY, meiga e o seu OpenConsole, por debaixo do 1 % de CPU, e meiga esperta as mesmas veces. Na consola soa, tendo en conta a carga da máquina, o OpenConsole novo espertou un 3 % máis e gastou un 1 % máis de ciclos; nos catro pares con cargas parecidas, os espertares quedan entre un 3 % menos e un 4 % máis. Nos outros dous, coa máquina moito máis cargada na unidade do novo, espertou un 39 e un 57 % máis, coma na unidade de cada en meiga (un 17 % máis, tamén con máis carga): os espertares medran coa carga, seguramente porque contan tamén as veces que o fío volta ao procesador despois de que outro lle quitase a quenda. |
| O arranque | Igual: as 40 execucións de cada ConPTY, en dúas roldas de 20 alternadas, teñen a mesma mediana, e a de cada rolda queda dentro dun 7 % entre os dous. |
| As comprobacións con xanela | Co ConPTY novo pasan as 26, sen entrada durante ningunha, con «meiga» no portapapeis antes: as vinte que se poden repetir, e as seis que moven o punteiro de verdade, con `-Retries 0`; 294 liñas `OK:`, coma na 8.2. A pantalla estaba ao 150 % (144 puntos por polgada), e non ao 100 %, coma nas tandas da 7.3, da 8.1 e da 8.2, e na CI. Na tanda enteira pasaron á primeira 24; `check-restore.ps1` e `check-recovery.ps1` fallaron no seu paso 8, tamén co ConPTY de antes, porque pedían xanelas máis estreitas ca a máis estreita de meiga a esa escala, de 663 píxeles. Co arranxo, `b4cfcf4`, pasan as dúas, coa última liña de `check-recovery.ps1` con `288`, `144` e `1800 x 900 to 904 x 452`. |
| Revisión do código | Catro revisións independentes, que só len o código. A primeira comprobou a proba e o seu axudante co código da consola do 1.25.3521.0: que a consola converte cada tecla en VT cando a escribe na súa entrada, que só apunta a hora do Ctrl cando baixa, que o Ctrl e o Alt dunha mesma escritura chegan ben dentro dos 50 ms, e que a conversión usa o carácter do evento, e non a distribución do teclado, así que un *runner* co teclado estadounidense dá os mesmos bytes. Comprobou tamén o SHA-256 e os tamaños do paquete, as ligazóns ao código do Windows Terminal e as copias do código na documentación. Non atopou erros no código, e si tres na documentación: a conta das probas de integración en `meiga-win.md`, un `Ctrl+\;` que Markdown mostraba coma «Ctrl+;», e dúas liñas da §31 de `tecnoloxias.md` que aínda daban o ConPTY de antes coma o empaquetado. A segunda atopou que `check-restore.ps1` e `check-recovery.ps1` fallarían igual ao 175 % e ao 200 %, noutros pasos, e esta táboa, que se contradicía nas comprobacións con xanela; a terceira, un erro na mensaxe do commit do arranxo; e a cuarta, que *Como se mediu* daba unha carga da máquina que só valía para a saída masiva. Todo está corrixido. |
| CI | Antes de abrir o PR, unha execución manual na rama, con `41d8e34`, que trae a documentación (51120519627): pasou nos cinco *jobs*, á primeira, tamén no opcional *ConPTY version*, que na 8.2 fallara por esta versión: `OK: 1.25.261218001 is the latest stable version of Microsoft.Windows.Console.ConPTY on nuget.org.` O paquete do ConPTY, co SHA-256 esperado; as mesmas probas (1 157, con `27 passed` nas do ConPTY), DLL, scripts e ligazóns (14 858 en 126 arquivos) ca en local; e 290 liñas `OK:`, coma na 8.2, coa última de `check-recovery.ps1` a 96 puntos por polgada, `1800 x 900 to 903 x 452`. O *job* de Windows levou 24 min 26 s (na 8.2, 27 min 11 s na execución manual e 25 min 16 s na do PR); o arranque, 33,9 ms sen sesión, en tres arranques, e sobre as sesións restauradas, en cinco, 34,3 ms con 1 tab e 34,8 ms con 30; `measure-frames`, de 58,8 a 59,0 fps a 1024 × 697, e compoñer un fotograma de texto, 271 µs polo mediano, e o enteiro sen texto, 48 µs; e *Coverage (Windows)*, o 87,60 % das liñas (na 8.2, o 87,59 %). A primeira execución do PR, con `f1e3136` (51126548148), pasou á primeira nos catro *jobs*: as mesmas probas, DLL, scripts e ligazóns, e as mesmas 290 liñas `OK:`. O *job* de Windows levou 26 min 56 s, nun *runner* máis lento en todo: o arranque, 53,0 ms sen sesión, 53,8 ms con 1 tab e 53,4 ms con 30; `measure-frames`, de 58,5 a 58,7 fps, e compoñer un fotograma de texto, 691 µs polo mediano, e o enteiro sen texto, 133 µs; e a cobertura, o 87,59 %. |

## Pendente

- **As comprobacións con xanela a outras escalas:** a CI córreas ao 100 %, e as tandas en local ata a 8.2, tamén. Nesta tanda, ao 150 %, pasaron as 26: as dúas que fallaban, despois do arranxo; e as xanelas destas dúas valen ata o 200 %. Ao 175 % e ao 200 %, as outras non se probaron: as que piden xanelas dun tamaño poden ter o mesmo problema (para a subfase 8.6, coas escalas e os monitores).
- **Para a subfase 8.5, as ligazóns:** dous cambios do Windows Terminal nas súas. Non lle envía ao programa o rato VT ao soltar un Ctrl+clic que abriu unha ligazón OSC 8 ([microsoft/terminal#20756](https://github.com/microsoft/terminal/pull/20756), e o seu arranxo, [#20914](https://github.com/microsoft/terminal/pull/20914)). E avisa antes de abrir unha ligazón a un arquivo dun tipo executábel, os de `PATHEXT` ([#20923](https://github.com/microsoft/terminal/pull/20923)).

## Seguinte paso

Subfase 8.3 · Tema e aparencia. Un deseño propio que che guste tanto coma o do Warp: o tema escuro «meiga», inspirado no Warp, sen copialo; esquinas redondeadas e marxes; a gamma e o contraste do texto axustábeis; os atallos nos menús; e os botóns da xanela coas cores da barra. Feito cando o aprobas ti visualmente.

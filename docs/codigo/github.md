# Código › `.github/` (integración continua e Dependabot)

> Estado: subfase 11.1. Na 11.1, o *workflow* non cambiou: cambiou unha das comprobacións que corren os seus jobs, [`check-explorer.ps1`](ferramentas.md#toolscheck-explorerps1), que preme tamén os botóns dos cartafoles e as estrelas das favoritas ([ADR 0070](../adr/0070-as-favoritas-do-explorador.md)). Na 10.4 ([Subfases › 10.4](../subfases/10.4-as-tabs-en-vertical.md)), o job `windows` corre outro paso, *Check the tabs in a column on the left*, con [`check-verticaltabs.ps1`](ferramentas.md#toolscheck-verticaltabsps1), despois do do anel das tabs: con `layout = "vertical"`, as tabs van nunha columna á esquerda, e o terminal ao lado; o bordo da columna cambia o seu ancho, e a páxina de configuración leva as tabs á barra e outra vez á columna; e só se debuxa o que cambia ([ADR 0069](../adr/0069-as-tabs-en-vertical.md)). O job [`scale`](#job-scale) córreo tamén, ao 175 %, onde as comprobacións son agora 37. O resto do *workflow* non cambiou. Na 10.3 ([Subfases › 10.3](../subfases/10.3-o-anel-das-tabs.md)), o job `windows` corre outro paso, *Check the ring of the tabs where something works*, con [`check-spinner.ps1`](ferramentas.md#toolscheck-spinnerps1), despois do do cambio de tema: unha orde que tarda, ou un programa que di que traballa, teñen un anel que xira na súa tab, cada paso só debuxa o anel, e nada se debuxa cando nada traballa ([ADR 0068](../adr/0068-o-anel-das-tabs-que-traballan.md)). O job [`scale`](#job-scale) córreo tamén, ao 175 %, onde as comprobacións pasaron a ser 36. O resto do *workflow* non cambiou. Na 10.2 ([Subfases › 10.2](../subfases/10.2-o-tema-claro-e-o-modo.md)), o job `windows` corre outro paso, *Check the change between the dark theme and the light one*, con [`check-mode.ps1`](ferramentas.md#toolscheck-modeps1), despois do da páxina de configuración: cambia do tema escuro ao claro co botón ◐ e con Ctrl+Maiús+L, e, só eiquí, cambia o modo das aplicacións de Windows, que meiga segue con `mode = "system"`, e devólveo ([ADR 0067](../adr/0067-o-tema-claro-e-o-modo.md)). O job [`scale`](#job-scale) córreo tamén, ao 175 %, onde as comprobacións pasaron a ser 35. O resto do *workflow* non cambiou. Na 10.1 ([Subfases › 10.1](../subfases/10.1-a-paxina-de-configuracion.md)), o job `windows` corre un paso novo, *Check the settings page*, con [`check-settings.ps1`](ferramentas.md#toolscheck-settingsps1), despois do de `check-config.ps1`: arranca meiga unha vez, sen `config.toml`, abre a páxina de configuración coa roda dentada e con Ctrl+Coma, e comproba que cada cambio se colle no momento e se escribe no arquivo, e que o programa da tab non recibe ningunha tecla da páxina ([ADR 0066](../adr/0066-a-paxina-de-configuracion.md)). O job [`scale`](#job-scale) córreo tamén, ao 175 %, onde as comprobacións pasaron a ser 34. O resto do *workflow* non cambiou. No M9 chegou un paso ao job `windows`, o da icona ([`check-icon.ps1`](ferramentas.md#toolscheck-iconps1)), que corre tamén ao 175 %. Na 9.5 chegaron dous jobs que só corren cando se lanza a CI a man, [`comparison` e `comparison-table`](#os-jobs-comparison-e-comparison-table): comparan o que gastan meiga e o Windows Terminal cos escenarios de carga, na pantalla do *runner* e por Escritorio remoto. No M6 ([Subfases › M6](../subfases/m6-comprobacions.md)), o *workflow* non cambiou; cambiou o que miran algunhas das comprobacións con xanela que corren os seus jobs: as que len os píxeles da xanela len os que ela ten, e non os que meiga pinta cando llo piden con `PrintWindow`; [`check-away.ps1`](ferramentas.md#toolscheck-awayps1) dálle a meiga máis tempo para saber que ninguén ve a súa xanela, porque Windows avisa os dous por separado, e nun *runner* cargado fallara dúas veces sen culpa de meiga; [`check-shell.ps1`](ferramentas.md#toolscheck-shellps1) xa non toma por caixas de meiga as doutros programas; e [`check-scroll.ps1`](ferramentas.md#toolscheck-scrollps1) proba tamén dúas descricións emerxentes por riba do terminal, co punteiro do sistema. No M5, o job [`conpty`](#job-conpty) mira as versións do Windows Terminal en GitHub, co *token* da execución, e non en nuget.org. Na 9.3, o job [`windows`](#job-windows) empaqueta un meiga compilado cun perfil do seu propio traballo (PGO; [ADR 0061](../adr/0061-a-compilacion-optimizada.md), decisión 6): instala tamén `llvm-tools`, e o paso *Build and package* chámase agora *Build, train and package*, porque [`package.ps1`](ferramentas.md#toolspackageps1) compílao con [`pgo.ps1`](ferramentas.md#toolspgops1), que o adestra. Todas as comprobacións dese job corren con el; as dos jobs [`windows-10`](#job-windows-10) e [`scale`](#job-scale), co de `cargo build --release`, coma antes. O resto do *workflow* non cambiou. Na 9.2, o job `windows` corre un paso novo, *Check that the text that scrolls moves, and that the window shows it right*, con [`check-scroll.ps1`](ferramentas.md#toolscheck-scrollps1), despois do de `check-present.ps1`: comproba que meiga move o texto que se despraza, en vez de debuxalo outra vez, coas liñas novas dunha pantalla chea ou dunha rexión, e cando un programa escribe todas as súas filas unha máis arriba ou máis abaixo; que a xanela mostra sempre o mesmo ca se se debuxase enteira; e que coa saída masiva os fotogramas van cada 100 ms ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md)). O job [`scale`](#job-scale) córreo tamén, ao 175 %, onde as comprobacións son agora 32. O resto do *workflow* non cambiou. Na 9.1 chegou un job novo, [`profiles`](#job-profiles), *Profiles (Windows)*, en `windows-2025`, que só corre cando se lanza a CI a man, e que non é un dos que esixen as regras de `main` ([ADR 0059](../adr/0059-os-perfis.md), decisión 6): compila meiga co perfil `profiling` de Cargo, cos seus símbolos, e co ConPTY de meiga ao seu lado; crea o arquivo grande do escenario `bigfile`; grava con [`profile.ps1`](perf.md#toolsperfprofileps1) un perfil de WPR de cada escenario de carga, 60 s de cada un, e de 10 arranques, coa elevación que teñen os *runners*; resúmeos con [`profile-report.ps1`](perf.md#toolsperfprofile-reportps1), cos símbolos de Microsoft no cartafol temporal do *runner*; e sobe nun artefacto, `profiles`, durante 14 días, as trazas, os seus informes, `meiga.exe` e `meiga.pdb`, tamén se fallou un paso de antes. O resto do *workflow* non cambiou. Na 8.7 chegou un job novo, [`fuzz`](#job-fuzz), *Fuzz (Windows)*, en `windows-2025`, que non é un dos que esixen as regras de `main`, porque o *nightly* que necesita cargo-fuzz pode romper só ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 5): instala o *nightly* e cargo-fuzz 0.13.2, desde o zip da súa versión en GitHub, co seu SHA-256 fixado no *workflow*; trae dunha caché o corpus que deixou a última execución de `main`; e corre con [`fuzz.ps1`](ferramentas.md#toolsfuzzps1) os cinco obxectivos de *fuzzing* de [`fuzz/`](fuzz.md) á vez, un minuto cada un en cada PR e en cada *push*, e 15 minutos nas execucións programadas e nas lanzadas a man. En `main`, garda o corpus nunha caché nova, tamén se o *fuzzing* falla; e, se falla, sobe nun artefacto as entradas que fallaron e os rexistros. As execucións programadas córreno tamén, coma di agora o comentario do `schedule`. E o paso *Check the scanner measurement* do job `windows` mide tamén o que le o parser, o `Intake`, coma di agora o seu comentario, cunha saída máis, unha copia con OSC 52. Na 8.6, o job `windows` corre un paso novo, *Check that nothing is drawn while the window cannot be seen*, con `check-away.ps1`, despois do das ligazóns: a última das comprobacións con xanela, porque bloquea e desconecta a sesión, que o *runner* volta conectar no momento. Arranca meiga con 10 tabs, a primeira cun script que escribe a hora cada 100 ms, e comproba que noutro escritorio virtual, coa sesión bloqueada e coa sesión desconectada meiga segue respondendo e non debuxa nada, e que despois compón unha vez a xanela enteira, co que cambiou mentres, e volta debuxar ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 6). Chegaron tamén dous jobs novos, que as regras de `main` esixen desde a 8.6, coma os tres de antes (decisións 7 e 10, decidido contigo): [`windows-10`](#job-windows-10), *Windows 10 (Windows Server 2022)*, en `windows-2022`, co DWM e o ConPTY de Windows 10, que corre as probas das sesións do ConPTY e, cun `meiga.exe` sen o ConPTY empaquetado, que usa entón o de Windows, `check-titlebar.ps1` e `check-away.ps1`; e [`scale`](#job-scale), *Checks with a window at 175 % (Windows)*, en `windows-2025`, que pon a pantalla a 1920 × 1080 e ao 175 %, con `set-display.ps1`, e corre nela as 31 comprobacións con xanela do job `windows`, cada unha nun proceso propio, seguindo despois das que fallan. `check-titlebar.ps1` mira tamén o bordo de arriba que debuxa DWM, e, en GitHub Actions, fai que a barra de tarefas se oculte soa e suspende o Explorador un momento; e `check-restore.ps1` abre a súa primeira xanela máis ancha a máis escala. As dúas primeiras CI da rama, lanzadas a man, fallaron: o bordo de arriba non tiña a cor do lado esquerdo, que DWM debuxa translúcido; ao 175 %, Windows non deixaba publicar `WM_SETTINGCHANGE` noutro proceso; en `windows-2022`, maximizar co Explorador suspendido levou 2002 ms, máis dos 2 s que daba `check-titlebar.ps1`, porque o propio Windows Server 2022 agarda uns 2 s; e `check-away.ps1` contaba os fotogramas antes de que o PowerShell da primeira tab empezase a escribir. Na terceira pasaron os sete jobs, o primeiro ao repetilo: fallara en `check-shell.ps1` por unha caixa de mensaxe de Windows no *runner*, e non de meiga. Na 8.5, o job `windows` corre un paso novo, *Check the links of the output and the dialogs of the programs of the console*, con `check-links.ps1`, despois do da configuración: arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e cun script de PowerShell na súa tab, que escribe a dona da xanela da súa consola e cinco ligazóns de OSC 8, e le a súa entrada coma a envía un terminal, co rato en SGR; e comproba que a xanela da consola ten coma dona a de meiga; que o Ctrl+clic nunha ligazón a un arquivo de texto o abre, sen que o programa reciba nada dese clic; que unha ligazón a un arquivo que non está non executa nada, e unha a un arquivo de ordes pregunta antes; que unha a `ms-settings:` non se abre; que as ligazóns levan un subliñado de puntos, e, co punteiro do sistema enriba, un liso e a súa descrición emerxente; e que a liña do fin non é parte da ligazón que deixa aberta un programa ([ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md)). Co paso novo, o límite do job `windows` pasa de 30 a 40 minutos: despois de Rust 1.101.0 (o PR [#74](https://github.com/NewHouses/meiga/pull/74)), levou 28 min 46 s en `main`, coa caché baleira. E `check-tabs.ps1` e `check-explorer.ps1` agardan, despois de pechar unha tab, a que remate a súa consola antes do seguinte atallo: coa xanela de meiga coma dona das consolas, a consola que remata cambia o estado das teclas do fío da xanela, e o que puxera a comprobación pérdese; sen esa espera, un Ctrl+Maiús+W non pechaba a súa tab na CI. Despois da 8.4, o PR [#72](https://github.com/NewHouses/meiga/pull/72) de Dependabot pon `taiki-e/install-action` na v2.91.6 nos tres jobs que a usan. Na 8.4, o job `windows` corre un paso novo, *Check the configuration read again when the window gets the focus back*, con `check-config.ps1`, despois do dos temas: arranca meiga unha vez, cun `APPDATA` propio, sen `config.toml` nin o seu cartafol, cun `LOCALAPPDATA` propio e baleiro, e cun script de PowerShell na súa tab, que escribe un bloque enteiro na primeira cela; escribe `config.toml` paso a paso, e despois de cada paso devólvelle o foco á xanela, coma cando se volta a ela; e comproba, nos píxeles da xanela, coma `check-theme.ps1`, que colle un tema propio de `[[themes]]` e unha fonte o dobre de grande; que un atallo novo abre unha tab; que un arquivo que non é TOML conserva a configuración de antes, e unha caixa de mensaxe dío, unha vez; que a caixa di cada problema coa súa liña e a súa columna, tamén o dunha fonte que non está instalada; e que, sen o arquivo, Ctrl+Maiús+Coma o crea, co exemplo de meiga, e o abre ([ADR 0055](../adr/0055-a-configuracion-completa.md)). E `check-profiles.ps1` conta no menú dos perfís o separador e *Open config.toml*, que meiga pon despois dos perfís, co seu acorde. Na 8.3, o job `windows` corre un paso novo, *Check the themes, the menus and the tooltips*, con `check-theme.ps1`, despois do das caixas: arranca meiga cinco veces, unha con cada tema, **fraga**, **noite**, **queimada** e **lousa**, e outra con fraga co seu degradado, cun `APPDATA` propio, co `config.toml` que os escolle na súa táboa `[appearance]`, e cun `LOCALAPPDATA` propio, baleiro antes de cada arranque; le os píxeles da xanela coma os compón Windows, coma `check-emoji.ps1`, e comproba as cores da barra, das marxes, tamén as do degradado, arriba, no medio e abaixo, e da tab activa, coas súas esquinas de arriba redondeadas; o menú dunha tab, coas súas esquinas redondeadas, as cores do tema e o atallo de *Rename tab*, máis tenue ca o seu texto; e, co punteiro do sistema enriba do botón que abre unha tab, coa xanela por riba das outras, a súa descrición emerxente ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md)). E as comprobacións que calculan as celas desde a xanela contan as marxes de meiga, e as que miden os menús, a columna dos atallos; e o paso da medición dos fotogramas mide tamén o texto sobre o degradado. Na 8.2, o job `windows` corre un paso novo, *Check the box drawing, block and Powerline characters without gaps*, con `check-boxes.ps1`, despois do dos emoji: arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e cun script de PowerShell no seu terminal, que escribe sete filas coñecidas, branco sobre negro e noutras cores propias; le os píxeles da xanela coma os compón Windows, coma `check-emoji.ps1`, e comproba que as liñas de caixa finas, grosas e dobres seguen de cela a cela, e as finas de fila a fila, tamén polos cruces e dentro das esquinas, que as esquinas redondeadas rematan nas liñas veciñas, que os bloques cheos enchen as súas celas sen fenda e as metades se xuntan no medio, que os tons son exactamente o 25, o 50 e o 75 % da cor do texto, e que os separadores de powerline xuntan os seus segmentos sen oco, agora que meiga debuxa por si mesmo estes caracteres ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md)). Na 8.1, o job `windows` corre un paso novo, *Check the emoji in colour, the grapheme clusters and the colour of the underlines*, con `check-emoji.ps1`, despois do da recuperación da sesión: arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e cun script de PowerShell no seu terminal, que escribe catro filas coñecidas; le os píxeles da xanela coma os compón Windows, e comproba os emoji en cor, cada un nas súas dúas celas, os símbolos sen VS16 coma texto, cada un na súa, a cor dos subliñados e do riscado, e o cursor na columna que lle dá o ConPTY empaquetado, que mide por grafemas ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md)). E, no paso *Test*, unha proba de integración nova de `meiga-win` compara as celas de cada grafema coas que lles dá ese ConPTY. Na 7.3, o job `windows` corre un paso novo, *Check the recovery of the session*, con `check-recovery.ps1`, despois do da restauración da sesión: arranca meiga doce veces, cun `APPDATA` propio, cuxo `config.toml` fai do perfil por defecto un cmd sen a integración da shell, ou con outro igual cunha clave que meiga non coñece, e cun `LOCALAPPDATA` propio, onde escribe antes de cada arranque un `session.toml` que meiga non pode restaurar, ou un cartafol no seu sitio, ou unha sesión da versión 1, ou unha gardada noutros puntos por polgada; e comproba os arquivos propios que deixaron meigas que remataron de golpe, que borra o meiga que colle o arquivo; os arquivos estragados, un de cada tipo, que van a unha copia ao seu carón, cos seus bytes, das que quedan as tres máis novas, mentres meiga abre unha sesión nova; o dun meiga máis novo, un cartafol no seu sitio e un arquivo que outro programa ten aberto, que quedan coma están; a caixa de mensaxe que di por que, xa coa xanela na pantalla, cos erros de `config.toml` primeiro; a versión 1, que meiga garda coma 2; e a xanela gardada ao dobre dos puntos por polgada do monitor, coa mesma esquina e a súa área de cliente en píxeles independentes do dispositivo, cunha tab de Linux que conserva o seu persoal de Linux ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md)). E `check-session.ps1` e `check-restore.ps1` esperan a versión 2 do arquivo, cos puntos por polgada da xanela, e o segundo meiga de `check-session.ps1` arranca sen arquivo; e as dúas sesións de `tools/perf/sessions/`, que restaura a medición do arranque, pasan á versión 2, sen os puntos por polgada da xanela, e as do *benchmark* do gardado da sesión gardan tamén os puntos por polgada e o persoal de Linux das tabs de Ubuntu. Na 7.2, o job `windows` corre dous pasos novos. *Check the restoring of the session*, con `check-restore.ps1`, despois do do gardado da sesión: arranca meiga once veces, cun `APPDATA` propio, cuxo `config.toml` fai do perfil por defecto un script de PowerShell que di nun arquivo que arrancou e onde, e cun `LOCALAPPDATA` propio, onde escribe antes as sesións que restaura meiga, e comproba a xanela onde estaba, tamén maximizada, minimizada ou maximizada se o pide o programa que lanza meiga, pegada ao lado esquerdo dos monitores, co seu marco invisíbel fóra deles, e nun monitor se a súa esquina non cae en ningún; as tabs, cos seus nomes, os seus cartafoles e os seus grupos, que só arrancan cando se mostran, tamén co menú e cos atallos, e o perfil por defecto no sitio dun que xa non está; a sesión que garda meiga despois, coas tabs que nunca arrancaron coma viñeron; outro meiga, que nin a restaura nin a garda mentres o primeiro segue aberto; un programa e un grupo da liña de comandos, que van despois das tabs restauradas; e `session = false`, que a apaga ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md)). E *Check the start-up measurement with a restored session*, despois do da medición do arranque, corre `measure-startup.ps1` dúas veces con `-Session`, sobre unha sesión dunha tab e sobre unha de trinta, cuxas tabs agardan a mostrarse, menos a activa, e mostra as dúas medianas, sen xulgalas. E as comprobacións que arrancan meiga máis dunha vez no mesmo `LOCALAPPDATA`, e `measure-startup.ps1`, borran antes de cada arranque que ten que empezar sen sesión a que gardou o anterior, que meiga restauraría. Na 7.1, o job `windows` corre dous pasos novos. *Check the saving of the session*, con `check-session.ps1`, despois do do arrastre cos grupos: arranca meiga tres veces, cun `APPDATA` e un `LOCALAPPDATA` propios, e comproba, byte a byte, a sesión que garda en `%LOCALAPPDATA%\meiga\session.toml`: o primeiro gardado, 2 s despois de arrancar, e non antes; o nome dunha tab e o cartafol que dá o seu programa, coas súas comiñas; un grupo pregado e a tab activa, co fotograma do primeiro evento despois dun gardado, que chega no momento; a xanela maximizada, minimizada, co cartafol que dá mentres unha tab oculta, e restaurada; os gardados mentres a xanela se move sen parar, como moito un cada 2 s; que nada se escribe se nada cambia; unha escritura que falla, que non se ve; o último gardado ao pecharse a xanela, coas tabs, e só a xanela cando a pecha a súa última tab; e `WM_QUERYENDSESSION` e `WM_ENDSESSION`, tamén cunha caixa de mensaxe aberta, e coa xanela minimizada e o cartafol dunha tab oculta, e a espera polo fío que escribe a sesión, que a comprobación retén un segundo, antes de que a xanela responda a `WM_ENDSESSION` ([ADR 0049](../adr/0049-o-gardado-da-sesion.md)). E *Check the session measurement*, despois do do escáner, corre o *benchmark* do gardado da sesión de `meiga-core`, que mostra o que custa no fío da xanela, con 1 tab e con 30, e lela, sen xulgar nada, pero falla se o texto dunha sesión non se le coma esa sesión. E todas as comprobacións que arrancan meiga, e `measure-startup.ps1`, danlle desde a 7.1 un `LOCALAPPDATA` propio, para que ningunha toque o `session.toml` do *runner*: as que só lle daban un `APPDATA` propio, tamén. Na 6.5, o job `windows` corre un paso novo, *Check the drag of the groups of tabs*, con `check-groupdrag.ps1`, despois do do arrastre das tabs: arranca meiga cun grupo de tabs da súa liña de comandos, abre outras dúas co botón +, e comproba co rato o arrastre cos grupos pola barra: a etiqueta dun grupo, que o prega cun clic antes do limiar de Windows, e despois del arrastra o grupo enteiro, pregado mentres, coas outras tabs co seu ancho, e o deixa despregado no seu oco; Esc, que ninguén recibe, e a perda do rato, que voltan o grupo ao seu sitio; a xanela que se move mentres o botón espera na etiqueta, despois do que nada se arrastra, pero o clic prega o grupo; unha tab que entra no grupo cando se inclina nel un cuarto do seu ancho, e que sae del ao final da fila; a tab que se mostra, que sae do seu grupo pregado; a única tab dun grupo, que arrastra o grupo; as outras tabs, que conservan o seu ancho mentres se arrastra un grupo, tamén cando o punteiro sae da xanela; e o que debuxa cada cousa ([ADR 0048](../adr/0048-o-arrastre-cos-grupos.md)). E o paso do arrastre das tabs, con `check-tabdrag.ps1`, comproba agora as regras da 6.5: unha tab entra nun grupo despois da súa etiqueta, e unha tab dun grupo sae del alén do seu final. No PR #60, despois da subfase 6.4, `taiki-e/install-action` pasa á v2.90.13 nos tres jobs que a usan, coma propuña o PR [#57](https://github.com/NewHouses/meiga/pull/57) de Dependabot; e a explicación de `dependabot.yml` di agora que o PR [#58](https://github.com/NewHouses/meiga/pull/58), que subía `windows` e `windows-sys` á 0.101.0 sen `windows-core`, fallou coma ela prevía, e que o PR #60 leva os tres á 0.101.0. Na 6.4, o job `windows` corre un paso novo, *Check the drag of the tabs*, con `check-tabdrag.ps1`, despois do da xestión dos grupos de tabs: arranca meiga cun grupo de tabs da súa liña de comandos, abre outras dúas co botón +, e comproba co rato o arrastre das tabs pola barra: o limiar de Windows, que le coma meiga, despois do que a tab segue o punteiro; o oco, que vai ao sitio máis preto; soltar, que move a tab ao seu oco; os grupos, que unha tab de fóra salta enteiros, e dos que unha tab do grupo non sae; Esc, só un novo, que ninguén recibe, nin mentres se repite, tampouco o campo do nome da tab, e a perda do rato, que voltan a tab ao seu sitio; a xanela que se move mentres o botón espera nunha tab, e despois nada se arrastra ata que sobe; e a franxa, que se despraza soa mentres o punteiro empurra a tab contra un dos seus lados, e non cando a tab só o toca; e o que debuxa cada cousa ([ADR 0047](../adr/0047-o-arrastre-das-tabs.md)). Na 6.3, o job `windows` corre un paso novo, *Check the management of the groups of tabs*, con `check-groupmenu.ps1`, despois do dos grupos de tabs: arranca meiga cun grupo de tabs da súa liña de comandos, e comproba co teclado e co rato o menú dun grupo, que abren Ctrl+Maiús+G, debaixo da súa etiqueta, e o botón dereito na etiqueta e no contador, no punteiro, co seu submenú das cores, que o punteiro abre despois da pausa dos menús de Windows; os menús dos grupos coma unha barra de menús, con ← e →; os elementos dos grupos no menú dunha tab; o nome dun grupo, que se edita na súa etiqueta, tamén cando un clic na barra remata a edición; a etiqueta dun grupo que a franxa sacou da vista; e a pregunta antes de pechar un grupo, tamén con todas as tabs nel; e o que debuxa cada cousa ([ADR 0046](../adr/0046-a-xestion-dos-grupos.md)). E, como o menú dunha tab ten agora, despois de *Restart tab*, unha liña e os tres elementos dos grupos, e é 16 píxeles máis ancho, polo chevrón de *Add tab to group*, `check-menu.ps1` calcula as súas entradas e o seu alto con nove elementos e dúas liñas, e o seu ancho co chevrón, e as súas frechas saltan tamén os elementos dos grupos, desactivados sen grupos; `check-exit.ps1` baixa nel tres veces ata *Close tab*, e non dúas; e `check-explorer.ps1` conta tamén o chevrón cando saca as celas da barra do ancho do menú. E `check-titlebar.ps1` comproba que, cun menú de meiga aberto, tamén os botóns da xanela son a área cliente. Na 6.2, o job `windows` corre un paso novo, *Check the groups of tabs*, con `check-groups.ps1`, despois do do panel do explorador: arranca meiga con dous grupos de tabs da súa liña de comandos (`--group`), percorre co punteiro a fila da barra, e comproba as etiquetas dos grupos e o sitio que lles deixan ás tabs, que un clic nunha etiqueta prega e desprega o seu grupo, tamén o da tab que se mostra, cuxo contador das tabs ocultas o desprega tamén, debuxando só a barra, que Ctrl+1…8 e Ctrl+9 contan só as tabs que mostra a barra, e que, onde as tabs non caben, cada paso da roda despraza a franxa un elemento, tamén a etiqueta dun grupo ([ADR 0045](../adr/0045-a-visualizacion-dos-grupos.md)). Na 6.1, o *workflow* non cambiou. Na 5.7, os pasos *Check the listing measurement*, *Check the filter measurement* e *Check the search measurement* fallan cando o seu *benchmark* pasa o seu orzamento, 50 ms para ler 5 000 entradas, 16 ms por tecla do filtro e 100 ms para as primeiras entradas da busca, ou cando non atopa o que ten que atopar, as 5 000 entradas da lectura ou algunha entrada da busca, e remata co código 1 ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 7), coma din agora os seus comentarios: ata entón, mostraban os números sen xulgalos. E as esperas de `check-state.ps1` miran a súa condición outra vez cando meiga remata co código 0, e o fin que agardan xa non fai fallar o paso. No PR #52, despois da subfase 5.6, `taiki-e/install-action` pasa á v2.90.11 nos tres jobs que a usan, e o listado di agora a versión de verdade, que o PR [#35](https://github.com/NewHouses/meiga/pull/35) de Dependabot levara á v2.90.8 sen cambiar a documentación. Na 5.4, o job `windows` corre un paso novo, *Check the search measurement*, despois do do filtro: o *benchmark* da busca do explorador, `cargo bench -p meiga-win --bench search`, que busca catro nomes debaixo dun cartafol de doce repositorios que fai, pegados, outra vez e tecleados, mide o que tardan as primeiras entradas que atopa e o final, e mostra os números sen xulgalos ([ADR 0040](../adr/0040-a-busca-recursiva-do-explorador.md)). E `check-explorer.ps1` comproba tamén a busca debaixo do cartafol, nun paso novo, o sexto: o seu fío, de prioridade máis baixa ca a normal, as entradas que atopa, e que o fío remata ao pecharse o panel, e despois meiga case non usa o procesador. E as probas do paso *Test* percorren tamén cartafoles de verdade do *runner*, con *junctions*, para a busca. Na 5.3, o job `windows` corre un paso novo, *Check the filter measurement*, despois do da listaxe: o *benchmark* do filtro do explorador, `cargo bench -p meiga-core --bench filter`, que mide tecla a tecla o que custa filtrar un cartafol de 5 000 entradas e `System32`, e mostra os números sen xulgalos ([ADR 0039](../adr/0039-o-filtro-do-explorador.md)). E `check-explorer.ps1` comproba tamén o filtro do panel, o seu cursor e This PC, e usa o portapapeis. E as probas do paso *Test* comparan tamén a táboa das letras do filtro coa normalización de Windows. Na 5.2, o job `windows` corre un paso novo, *Check the panel of the explorer*, con `check-explorer.ps1`, despois do da barra de título: comproba co teclado e co rato o panel do explorador, nun cartafol feito para a comprobación ([ADR 0038](../adr/0038-o-panel-do-explorador.md)). As comprobacións que calculan a barra poñen as tabs despois do botón do explorador, e `check-manytabs.ps1` dálle á xanela unha área cliente de 1015 × 400 píxeles, e non de 983 × 400; e as probas do paso *Test* len tamén as unidades do *runner*, para This PC. Na 5.1, o job `windows` corre un paso novo, *Check the listing measurement*, despois do do escáner: o *benchmark* da lectura dos cartafoles do explorador, que le un cartafol de 5 000 entradas que fai, e `System32`, de cada maneira de Windows e coma os le meiga, e mostra os números sen xulgalos ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md)); e as probas do paso *Test* len tamén cartafoles de verdade do *runner*. Na 4.5, o job `windows` corre un paso novo, *Check the folder of each tab, and the questions before closing*, con `check-state.ps1`, despois do de `check-shell.ps1`: comproba coas tres shells de Windows, sen WSL, que o *runner* non ten, que a copia dunha tab e o reinicio do seu programa empezan no cartafol da súa shell, que a xanela mostra o nome dese cartafol, e que pechar unha tab, ou a xanela, mentres corre unha orde nela pregunta antes, e no seu *prompt* non ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md)). E o paso de `check-shell.ps1` responde *OK* se meiga pregunta antes de pechar a xanela, porque a shell aínda non mostrou o seu *prompt* despois da orde. Na 4.4, o job `scenarios`, de Linux, pasa tamén ShellCheck polo script da integración de bash, `shell-integration/meiga.bash`, e corre un paso novo, *Check the shell integration of bash*, con `check-bash.ps1`, que comproba o script en bash interactivas de verdade, co bash do *runner*; o paso de `check-shell.ps1` chámase agora *Check the shell integration of PowerShell, cmd and bash*, e non *Check the shell integration of PowerShell and cmd*: comproba tamén que meiga escribe o script de bash e lles dá ás súas tabs a súa ruta en `MEIGA_BASH`, en vez da doutro meiga, e ningunha con `shell_integration = false`, e, con WSL, que non ten o *runner*, unha tab de WSL; `check-profiles.ps1` espera tamén `MEIGA_BASH` no programa da primeira tab; e as probas do paso *Test* teñen tamén as de `tests/wsl.rs`, que, sen WSL, din que non hai nada que comprobar e pasan ([ADR 0035](../adr/0035-a-integracion-de-bash.md)). Na 4.3, o paso de `check-shell.ps1` chámase *Check the shell integration of PowerShell and cmd*, e non *Check the shell integration of PowerShell*: comproba tamén a integración de cmd, en tres arranques máis, sete en total: que a tab de cmd, coma perfil por defecto e coma programa da liña de comandos de meiga, corre exactamente a súa liña de comandos, e ten no seu contorno o `PROMPT` da integración, coas marcas arredor do `PROMPT` do usuario ou de `$P$G`, e que `shell_integration = false` a apaga ([ADR 0034](../adr/0034-a-integracion-de-cmd.md)); e as probas do paso *Test* corren tamén o cmd do *runner* coa integración, no ConPTY de meiga. Na 4.2 chegou ao *workflow* o paso *Check the shell integration of PowerShell*, con `check-shell.ps1`, despois de *Check the profiles and the configuration*: comproba que meiga escribe o script da integración da shell de PowerShell en `%LOCALAPPDATA%\meiga\meiga.ps1`, que as súas tabs de PowerShell 7 e de Windows PowerShell o cargan, e que `shell_integration = false` a apaga ([ADR 0033](../adr/0033-a-integracion-de-powershell.md)); `check-profiles.ps1` espera nas dúas PowerShell os argumentos que cargan o script; e as probas do paso *Test* corren tamén as dúas PowerShell do *runner* coa integración, no ConPTY de meiga. Na 4.1 chegou ao *workflow* o paso *Check the scanner measurement*, despois de *Check the frame measurement*: corre o *benchmark* do escáner de `meiga-core`, que le o que di a shell na saída dos programas, e mostra o que custa fronte ao terminal, sen xulgar nada, coma as medicións de antes ([ADR 0032](../adr/0032-o-escaner-osc.md)). Na 3.3 chegou ao *workflow* o paso *Check the editing of the name of a tab*, con `check-rename.ps1`, despois de *Check the menu of a tab*: comproba coa xanela a edición do nome dunha tab; e, como o menú dunha tab ten agora primeiro *Rename tab*, `check-menu.ps1`, `check-exit.ps1` e `check-profiles.ps1` baixan nel un elemento máis, e `check-menu.ps1` comproba tamén que o menú se pecha cando un botón baixa na banda de enriba das tabs, onde manexa o rato Windows. Na 3.2, o *workflow* non cambiou. Na 3.1, o *workflow* non cambiou: `check-tabbar.ps1` comproba tamén o título da tab despois dun reinicio da pantalla, os títulos gardados e os longos, e que o mesmo título nunha tab oculta non esperta a xanela. No M3 chegou ao *workflow* un job novo, [`coverage`](#job-coverage), *Coverage (Windows)*, que non é un dos *checks* obrigatorios: corre as probas con `cargo-llvm-cov`, que conta as liñas que executan, e deixa a táboa da cobertura de cada arquivo no resumo da execución, e o informe en HTML nun artefacto; `check-exit.ps1` comproba tamén a liña que di que o cartafol dunha tab non existe, e pecha a xanela en canto se abre unha terceira tab; e o primeiro fotograma que mide `measure-startup.ps1` xa non agarda a que se creen a pseudoconsola e o programa da primeira tab. Antes do M3, o PR [#29](https://github.com/NewHouses/meiga/pull/29) de Dependabot pasou `taiki-e/install-action` da v2.90.3 á v2.90.5 nos dous jobs que a usaban, sen cambiar a documentación: as dúas versións novas tamén só cambian as versións `@latest` doutras ferramentas; o job novo usa a mesma. Na 2.10, `taiki-e/install-action` pasa da v2.90.2 á v2.90.3 nos dous jobs que a usan: a versión nova só cambia as versións `@latest` doutras ferramentas, e meiga fixa as súas, `cargo-about` 0.9.3 e `cargo-deny` 0.20.2; e a sección da caché explica agora o que leva a súa clave, e por que os PR non atopan ningunha cando GitHub pasa a unha imaxe do *runner* con outra versión de Rust. Na 2.9 chegou ao *workflow* o paso *Check the title bar*, con `check-titlebar.ps1`, e as comprobacións que calculan a barra de tabs, ou as celas do terminal desde a área cliente, contan coa barra de título de meiga. No M2, o *workflow* non cambiou: `check-exit.ps1` comproba tamén que meiga agarda antes de saír por unha sesión que se bloqueou ao pecharse a xanela; `check-profiles.ps1` e `check-tabs.ps1` agardan a que se calmen as shells das tabs novas, e os programas que arrancan, e `check-profiles.ps1` dálle a meiga máis tempo para saír; e `measure-startup.ps1` agarda 10 s máis a que remate meiga. Na 2.8 chegou ao *workflow* o paso *Check many tabs*, con `check-manytabs.ps1`; na 2.7, o paso *Check the end of the programs*, con `check-exit.ps1`; na 2.6, o paso *Check the keyboard shortcuts*, con `check-shortcuts.ps1`; na 2.5, o paso *Check the profiles and the configuration*, con `check-profiles.ps1`; na 2.4, o paso *Check the menu of a tab*, con `check-menu.ps1`; na 2.3, o paso *Check the tab bar with the mouse*, con `check-tabbar.ps1`; na 2.2, o paso *Check the tabs*, con `check-tabs.ps1`; e no mantemento M1, a regra de `dependabot.yml` para `windows-core`.

O cartafol `.github/` contén a configuración que usa GitHub: o *workflow* de integración continua e a configuración de Dependabot. Os conceptos (*workflow*, *job*, *runner*…) explícanse en [Tecnoloxías › GitHub Actions](../tecnoloxias.md#15-github-actions).

## `.github/workflows/ci.yml`

### Nome e eventos

```yaml
name: CI

on:
  pull_request:
    branches: [main]
  push:
    branches: [main]
  schedule:
    # Every Monday, so that new security advisories and new versions of the
    # ConPTY are reported even when nothing changed, and the fuzz targets
    # run longer. Only the cargo-deny job, the ConPTY version check and the
    # fuzz targets run on schedule.
    - cron: "17 5 * * 1"
  workflow_dispatch:
```

- `name: CI`: o nome que aparece na lapela *Actions* de GitHub e na insignia do README.
- `on`: os eventos que lanzan o workflow.
  - `pull_request` cara a `main`: valida cada PR antes de integralo. GitHub non proba a rama do PR tal cal, senón o resultado de mesturala con `main` (a referencia `refs/pull/N/merge`). É dicir, proba o que quedaría en `main`.
  - `push` a `main`: valida o resultado final de cada integración e garda a caché que reutilizarán os PR.
  - `schedule`: unha execución semanal, para detectar vulnerabilidades novas en dependencias que non cambiaron e versións novas do ConPTY e, desde a 8.7, para correr os obxectivos de *fuzzing* máis tempo, 15 minutos cada un ([job `fuzz`](#job-fuzz)). Coma di o comentario, nela só corren o job de cargo-deny, a comprobación da versión do ConPTY e, desde a 8.7, os obxectivos de *fuzzing*. O formato `cron` ten cinco campos: minuto, hora, día do mes, mes e día da semana. `17 5 * * 1` significa os luns ás 05:17 (UTC). O minuto 17 é intencionado: GitHub recomenda evitar as horas en punto, cando hai máis carga e as execucións programadas poden atrasarse.
  - `workflow_dispatch`: permite lanzalo a man desde a web, co botón *Run workflow*. Desde a 9.1, só entón corre o job [`profiles`](#job-profiles), que grava os perfís de meiga, e desde a 9.5, os que comparan meiga co Windows Terminal ([`comparison` e `comparison-table`](#os-jobs-comparison-e-comparison-table)).

### Permisos

```yaml
permissions:
  contents: read
```

Cada execución recibe un *token* temporal (`GITHUB_TOKEN`) para operar co repositorio, que pode ter permisos de escritura. Eiquí limítase a ler o código. Aínda que un paso estivese comprometido, non podería modificar o repositorio, crear versións nin escribir nos PR. É o principio de **mínimo privilexio**.

### Concorrencia

```yaml
concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}
```

- `${{ … }}` é unha **expresión** de GitHub Actions: GitHub avalíaa antes de executar o workflow.
- Dúas execucións co mesmo `group` nunca corren á vez. O grupo combina o nome do workflow e a referencia, que é distinta para cada PR e para `main`.
- `cancel-in-progress`: nun PR, se chega un commit novo mentres a CI aínda valida o anterior, a execución vella cancélase, porque o seu resultado xa non interesa. En `main` non se cancela nada: cada integración valídase enteira.

### Variábeis de contorno

```yaml
env:
  CARGO_TERM_COLOR: always
  # Do not set RUSTFLAGS: it would replace the rustflags in .cargo/config.toml,
  # including +crt-static.
```

- `CARGO_TERM_COLOR: always`: Cargo usa cores aínda que a súa saída non vaia a un terminal, e os rexistros lense mellor na web.
- O comentario avisa dunha trampa real. Cargo ten varias fontes de opcións para o compilador e usa só a primeira que atopa: a variábel `RUSTFLAGS` vai antes que os `rustflags` de `.cargo/config.toml`. Se alguén a define (por exemplo, con `-D warnings`, un costume habitual nas CI de Rust), Cargo ignora `.cargo/config.toml` e perdemos o `+crt-static`. Comprobouse nesta subfase: con `RUSTFLAGS='-C opt-level=3'`, `meiga.exe` voltou a depender de `VCRUNTIME140.dll`. O script [`check-imports.ps1`](ferramentas.md#toolscheck-importsps1) detecta este caso.

### Job `windows`

```yaml
  windows:
    name: Build and test (Windows)
    if: github.event_name != 'schedule'
    runs-on: windows-2025
    # It took 28 min 46 s on main after Rust 1.101.0 (#74), with its cache
    # empty: with the check of the links (subphase 8.5), 30 would not be
    # enough.
    timeout-minutes: 40
    defaults:
      run:
        shell: pwsh
```

- `windows` é o identificador interno do job, e `name` o nome visíbel. **As regras da rama `main` esixen o check por este nome**, así que, se cambia, hai que actualizar as regras. Desde a 8.6, esixen cinco: este, *Load scenarios (bash)* ([`scenarios`](#job-scenarios)), *Dependency policy (cargo-deny)* ([`deny`](#job-deny)), *Windows 10 (Windows Server 2022)* ([`windows-10`](#job-windows-10)) e *Checks with a window at 175 % (Windows)* ([`scale`](#job-scale)) ([Tecnoloxías › Regras da rama `main`](../tecnoloxias.md#17-regras-da-rama-main-rulesets)).
- `if`: o job non corre nas execucións programadas, que só buscan vulnerabilidades novas.
- `runs-on: windows-2025`: o *runner*, unha máquina virtual de GitHub con Windows Server 2025. Indícase a versión exacta en vez de `windows-latest` (ver [Tecnoloxías › Imaxes dos runners](../tecnoloxias.md#imaxes-dos-runners)).
- `timeout-minutes: 40`: se algo se bloquea, o job cancélase aos 40 minutos, en vez de agardar as 6 horas do límite por defecto. Ata a 8.5 eran 30; coma di o comentario, o job levou 28 min 46 s en `main` despois de Rust 1.101.0 (o PR [#74](https://github.com/NewHouses/meiga/pull/74)), coa caché baleira, e coa comprobación das ligazóns 30 non abondarían ([ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md), decisión 12).
- `defaults.run.shell: pwsh`: os pasos `run` execútanse con PowerShell 7, como os scripts de `tools/`.

#### Descargar o código

```yaml
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
```

- `uses` executa unha *action*: un compoñente reutilizábel publicado noutro repositorio. `actions/checkout` descarga o código do repositorio no runner.
- A versión fíxase co **SHA completo do commit**, e a etiqueta (`v7.0.1`) queda nun comentario. O motivo explícase en [Tecnoloxías › Seguridade do workflow](../tecnoloxias.md#seguridade-do-workflow).
- `persist-credentials: false`: por defecto, `checkout` deixa o *token* gardado na configuración de Git do runner, para que os pasos seguintes poidan facer `git push`. Non o necesitamos, e así ningún paso posterior pode reutilizalo.

#### Comprobar a documentación

```yaml
      - name: Check documentation links
        run: ./tools/check-docs.ps1
```

Comproba que todas as ligazóns internas da documentación apuntan a arquivos e títulos que existen (ver [Código › ferramentas](ferramentas.md#toolscheck-docsps1)). Vai antes de instalar Rust porque non o necesita: se a documentación ten unha ligazón rota, o job falla en segundos.

#### Comprobar que os scripts piden PowerShell 7

```yaml
      - name: Check that the scripts ask for PowerShell 7
        run: ./tools/check-powershell.ps1
```

Comproba que todos os scripts de `tools/` explican como executalos con PowerShell 7 se se abren con Windows PowerShell 5.1: executa cada un en 5.1 e mira a mensaxe (ver [Código › ferramentas](ferramentas.md#toolscheck-powershellps1)). O runner de Windows trae as dúas versións de PowerShell. Leva uns segundos.

#### Comprobar o arnés de medición

```yaml
      - name: Check the measurement harness
        run: ./tools/perf/test-measure.ps1 -Duration 5
```

Executa a proba de `tools/perf/measure.ps1` con procesos de consumo coñecido (ver [Código › medición](perf.md#toolsperftest-measureps1)). Tampouco necesita Rust e leva uns 20 s. Non mide o rendemento de meiga: as máquinas da CI son compartidas e darían cifras con moito ruído. Só comproba que o arnés segue medindo ben, para que un cambio nos scripts non o estrague sen que se note.

#### Comprobar os escenarios de carga

```yaml
      - name: Check the load scenarios in PowerShell
        run: ./tools/perf/test-scenarios.ps1 -Shell pwsh
```

Executa os escenarios de PowerShell e comproba o que debuxan e como se coordinan con `run-scenario.ps1` (ver [Código › escenarios de carga](escenarios.md#test-scenariosps1)). Os de bash compróbanse no [job `scenarios`](#job-scenarios), en Linux, porque o runner de Windows non ten WSL.

#### Instalar Rust

```yaml
      # With llvm-profdata, for the profile of package.ps1 (subphase 9.3).
      - name: Install the Rust toolchain from rust-toolchain.toml, with llvm-tools
        run: |
          rustup toolchain install
          rustup component add llvm-tools
          rustc --version
          cargo --version
```

- `run` executa comandos, e `|` permite escribir varias liñas.
- Os runners de GitHub xa traen rustup. `rustup toolchain install`, sen argumentos, le `rust-toolchain.toml` e instala esa versión exacta cos seus compoñentes. Non fai falta ningunha action de terceiros: unha dependencia menos.
- `rustup component add llvm-tools`, desde a 9.3, engádelle as ferramentas de LLVM. Coma di o comentario, `package.ps1` necesita unha delas, `llvm-profdata`, que fai o perfil co que se compila meiga ([`pgo.ps1`](ferramentas.md#toolspgops1)). Instálaas tamén o [job `coverage`](#job-coverage), para a cobertura; os outros, non.
- Os dous últimos comandos escriben as versións no rexistro, para diagnosticar problemas.

#### Instalar cargo-about

```yaml
      - uses: taiki-e/install-action@cb21635faa06ceaf680d847699fdb2eecaf38b39 # v2.91.6
        with:
          tool: cargo-about@0.9.3
```

- `cargo-about` é necesario para empaquetar (xera os avisos de terceiros).
- `taiki-e/install-action` descarga o binario xa compilado e **comproba o seu SHA-256** cunha lista que vén na propia action, que tamén está fixada por SHA. Compilalo con `cargo install` levaría varios minutos en cada execución.
- A versión é a mesma que en local: 0.9.3.

#### Caché

```yaml
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          cache-bin: "false"
          save-if: ${{ github.ref == 'refs/heads/main' }}
```

- Garda entre execucións as dependencias descargadas e o cartafol `target/`, para non compilar todo desde cero cada vez. A clave da caché inclúe as versións de Rust instaladas no *runner*, a de `rust-toolchain.toml` e a que traia a súa imaxe, así que este paso vai despois de instalar Rust. Inclúe tamén as variábeis de contorno de Cargo e de Rust, e as das ferramentas de compilación de C e C++ (na CI, só `CARGO_INCREMENTAL` e `CARGO_TERM_COLOR`); e o `Cargo.lock`, os `Cargo.toml` dos catro crates, `.cargo/config.toml` e `rust-toolchain.toml`. Se cambian só eses arquivos, a execución colle a caché máis nova coas mesmas versións e variábeis, e compila o que falte; se cambian as versións ou as variábeis, non colle ningunha, e compila todo. Por iso, cando GitHub pasa a unha imaxe do *runner* que trae outra versión de Rust, os PR non atopan ningunha caché ata que unha execución en `main` garda a súa nesa imaxe.
- `cache-bin: "false"`: non garda os programas de `~/.cargo/bin`. As ferramentas instálanse verificadas en cada execución, e a caché nunca as substitúe.
- `save-if`: a caché só se garda desde `main`. Os PR poden usar a de `main`, pero unha caché creada nun PR só lle serviría a ese PR e ocuparía espazo: GitHub limita a caché a 10 GB por repositorio.

#### Comprobacións

```yaml
      - name: Check formatting
        run: cargo fmt --all --check

      - name: Clippy
        run: cargo clippy --workspace --all-targets --locked -- -D warnings

      - name: Download the ConPTY for the tests and the package
        run: ./tools/fetch-conpty.ps1

      - name: Test
        run: cargo test --workspace --locked
```

As mesmas comprobacións que en local (ver [Tecnoloxías](../tecnoloxias.md#7-lints-rustc-e-clippy)). Con `--locked`, se o `Cargo.lock` non está ao día, a CI falla en vez de actualizalo pola súa conta.

Desde a subfase 1.4, as probas de `meiga-win` lanzan programas no ConPTY que vai con meiga, así que antes hai que descargalo con [`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1): sen el, esas probas fallan cunha mensaxe que o di. O script comproba o SHA-256 do paquete e a sinatura de Microsoft, e deixa os dous arquivos en `target\conpty\`, onde os buscan as probas e, máis adiante, `package.ps1`. A caché de Rust só garda o que compila Cargo, así que cada execución descarga o paquete, de 1,7 MB.

Desde a subfase 4.2, entre esas probas están as de `tests/powershell.rs`, que corren PowerShell 7 e Windows PowerShell, as dúas do *runner*, no ConPTY de meiga, coa integración da shell e a liña de comandos que lles dá meiga: as marcas que escribe o script arredor dos *prompts* e das ordes, co cartafol, e o que aprende delas o terminal ([ADR 0033](../adr/0033-a-integracion-de-powershell.md); ver [Código › meiga-win › `tests/powershell.rs`](meiga-win.md#cratesmeiga-wintestspowershellrs)). PSReadLine garda o historial nun arquivo da proba, sen ler nin cambiar o do *runner*. Sen PowerShell 7, só correría Windows PowerShell; no *runner* están as dúas.

Desde a subfase 4.3, tamén as de `tests/cmd.rs`, que corren o cmd do *runner*, o perfil de cmd que atopa meiga con `/d`, sen o AutoRun, no ConPTY de meiga, co `PROMPT` que lle dá meiga no seu contorno: as marcas que escribe arredor de cada *prompt*, co cartafol, tamén as que lle faltan a un `PROMPT` do usuario que xa di o cartafol, e o que aprende delas o terminal ([ADR 0034](../adr/0034-a-integracion-de-cmd.md); ver [Código › meiga-win › `tests/cmd.rs`](meiga-win.md#cratesmeiga-wintestscmdrs)).

Desde a subfase 4.4, tamén as de `tests/wsl.rs`, que corren o bash da primeira distribución de WSL que atopa meiga, coa liña de comandos do seu perfil, no ConPTY de meiga, co contorno que lle dá meiga: as marcas que escribe o script da integración de bash, que carga a liña do seu instalador desde `MEIGA_BASH`, e o que aprende delas o terminal ([ADR 0035](../adr/0035-a-integracion-de-bash.md); ver [Código › meiga-win › `tests/wsl.rs`](meiga-win.md#cratesmeiga-wintestswslrs)). O bash le un arquivo da proba en vez do `~/.bashrc`, sen ler nin cambiar os arquivos do usuario nin o seu historial. Sen WSL, ou sen bash 5.1 ou máis novo, as dúas probas din que non hai nada que comprobar, e pasan; o *runner* non ten WSL, e o script compróbao no bash de Linux o [job `scenarios`](#job-scenarios).

Desde a subfase 5.1, tamén as de `folders.rs`, a lectura dos cartafoles do explorador, que len cartafoles de verdade do *runner* ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md); ver [Código › meiga-win › Probas dos cartafoles](meiga-win.md#probas-dos-cartafoles)): crean no seu cartafol temporal cartafoles e arquivos, ocultos ou non, unha *junction*, con `mklink /J`, un nome que non é UTF-16 válido, unha ruta de máis de 300 caracteres e un cartafol que ninguén pode listar, con `icacls`, e len tamén `C:\`; e, desde `26d13ee`, abren un cartafol e cámbianlle o nome e bórrano mentres está aberto. A orde que esperan, a do Explorador de Windows, é a dunha lingua de Europa occidental, coma a do *runner*.

Desde a subfase 5.3, tamén a de `tests/fold.rs`, que compara a táboa coa que o filtro do explorador dobra as letras latinas coa normalización de Windows, `NormalizeString`: as 488 letras que Windows descompón nunha letra de ASCII e as súas marcas ([ADR 0039](../adr/0039-o-filtro-do-explorador.md), decisión 11; ver [Código › meiga-win › `tests/fold.rs`](meiga-win.md#cratesmeiga-wintestsfoldrs)).

Desde a subfase 5.4, tamén as dezanove de `walk.rs`, a busca debaixo dun cartafol do explorador, que percorren cartafoles de verdade do *runner* ([ADR 0040](../adr/0040-a-busca-recursiva-do-explorador.md); ver [Código › meiga-win › Probas da busca](meiga-win.md#probas-da-busca)): crean no seu cartafol temporal cartafoles e arquivos, ocultos ou non, uns cartafoles que ten que saltar, escritos con outras maiúsculas ca na lista, tamén un cun `Ñ`, máis de 4 000 arquivos que casan co mesmo filtro, cen cartafoles cun arquivo cada un, dúas *junctions*, con `mklink /J`, unha delas ao cartafol que a contén, un cartafol coma os de OneDrive que só están na nube, con `FILE_ATTRIBUTE_OFFLINE`, e outro cun nome que non é UTF-16 válido, que a busca atopa pero non percorre, e un que ninguén pode listar, con `icacls`, que a busca deixa fóra, coma un baleiro, e segue; e buscan neles cun fío de verdade, no modo de fondo de Windows, tamén con límites máis pequenos ca os de meiga, e outra vez, cun fío novo, se o fío da última busca rematou; e miran tamén que os fíos rematan cando a busca para e cando ninguén a garda, e que o fin di se remataron a tempo.

Desde a subfase 8.1, tamén a de `tests/conpty.rs` que compara as celas de cada grafema coas do ConPTY de meiga, que mide por grafemas: o axudante `measurer` escribe na súa consola 54 textos con grafemas de todo tipo, once deles máis longos do que debuxa unha cela, e cinco con secuencias, un DEL ou un SUB entre os seus caracteres, e di a columna do cursor despois de cada un, e o terminal de meiga, co que escribiu o ConPTY, ten que darlle a cada un esas celas ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md); ver [Código › meiga-win › `tests/conpty.rs`](meiga-win.md#cratesmeiga-wintestsconptyrs)).

#### Empaquetar e comprobar o executábel

```yaml
      # meiga.exe with a profile of its own work (ADR 0061): the checks of
      # this job run with it, and the ones of the other jobs, with the one of
      # cargo build.
      - name: Build, train and package
        run: ./tools/package.ps1

      - name: Check that meiga.exe does not need the Visual C++ runtime
        run: ./tools/check-imports.ps1

      - name: Check that meiga.exe opens its window, runs its program and closes cleanly
        run: ./tools/check-window.ps1

      - name: Check the icon of meiga.exe and the one of its window
        run: ./tools/check-icon.ps1

      - name: Check that meiga.exe presents only what changes
        run: ./tools/check-present.ps1

      - name: Check that the text that scrolls moves, and that the window shows it right
        run: ./tools/check-scroll.ps1

      - name: Check the keys with the Spanish and US keyboard layouts
        run: |
          ./tools/check-keyboard.ps1 -Layout Spanish
          ./tools/check-keyboard.ps1 -Layout US

      - name: Check the mouse, the selection and the clipboard
        run: ./tools/check-mouse.ps1

      - name: Check the resizing, the history and the zoom
        run: ./tools/check-resize.ps1

      - name: Check the tabs
        run: ./tools/check-tabs.ps1

      - name: Check the tab bar with the mouse
        run: ./tools/check-tabbar.ps1

      - name: Check the menu of a tab
        run: ./tools/check-menu.ps1

      - name: Check the editing of the name of a tab
        run: ./tools/check-rename.ps1

      - name: Check the profiles and the configuration
        run: ./tools/check-profiles.ps1

      - name: Check the shell integration of PowerShell, cmd and bash
        run: ./tools/check-shell.ps1

      - name: Check the folder of each tab, and the questions before closing
        run: ./tools/check-state.ps1

      - name: Check the keyboard shortcuts
        run: ./tools/check-shortcuts.ps1

      - name: Check the end of the programs
        run: ./tools/check-exit.ps1

      - name: Check many tabs
        run: ./tools/check-manytabs.ps1

      - name: Check the title bar
        run: ./tools/check-titlebar.ps1

      - name: Check the panel of the explorer
        run: ./tools/check-explorer.ps1

      - name: Check the groups of tabs
        run: ./tools/check-groups.ps1

      - name: Check the management of the groups of tabs
        run: ./tools/check-groupmenu.ps1

      - name: Check the drag of the tabs
        run: ./tools/check-tabdrag.ps1

      - name: Check the drag of the groups of tabs
        run: ./tools/check-groupdrag.ps1

      - name: Check the saving of the session
        run: ./tools/check-session.ps1

      - name: Check the restoring of the session
        run: ./tools/check-restore.ps1

      - name: Check the recovery of the session
        run: ./tools/check-recovery.ps1

      - name: Check the emoji in colour, the grapheme clusters and the colour of the underlines
        run: ./tools/check-emoji.ps1

      - name: Check the box drawing, block and Powerline characters without gaps
        run: ./tools/check-boxes.ps1

      - name: Check the themes, the menus and the tooltips
        run: ./tools/check-theme.ps1

      - name: Check the configuration read again when the window gets the focus back
        run: ./tools/check-config.ps1

      - name: Check the settings page
        run: ./tools/check-settings.ps1

      - name: Check the change between the dark theme and the light one
        run: ./tools/check-mode.ps1

      - name: Check the ring of the tabs where something works
        run: ./tools/check-spinner.ps1

      - name: Check the tabs in a column on the left
        run: ./tools/check-verticaltabs.ps1

      - name: Check the links of the output and the dialogs of the programs of the console
        run: ./tools/check-links.ps1

      # It locks and disconnects the session, which the runner connects again
      # at once: the last of the checks with a window.
      - name: Check that nothing is drawn while the window cannot be seen
        run: ./tools/check-away.ps1

      - name: Check the start-up measurement
        run: ./tools/perf/measure-startup.ps1 -Runs 3 -Warmup 1

      # How long meiga takes to open its window over a restored session of 1
      # tab and of 30, whose tabs wait to start but the active one (ADR
      # 0050): it shows both medians, and judges nothing.
      - name: Check the start-up measurement with a restored session
        run: |
          ./tools/perf/measure-startup.ps1 -Runs 5 -Warmup 1 -Session ./tools/perf/sessions/1-tab.toml -Label restore-1
          ./tools/perf/measure-startup.ps1 -Runs 5 -Warmup 1 -Session ./tools/perf/sessions/30-tabs.toml -Label restore-30

      - name: Check the frame measurement
        run: ./tools/perf/measure-frames.ps1 -Duration 3 -Warmup 1

      # What the scanner of the shell costs against the terminal (ADR 0032),
      # and what the parser reads (ADR 0058): it shows the numbers, and judges
      # nothing, as the measurements above.
      - name: Check the scanner measurement
        run: cargo bench -p meiga-core --bench scanner --locked

      # What saving the session costs on the thread of the window, with 1 tab
      # and with 30, and reading it (ADR 0049): it shows the numbers, and
      # judges nothing, but it fails if the text of the session does not
      # read as the session.
      - name: Check the session measurement
        run: cargo bench -p meiga-core --bench saved --locked

      # What reading a folder of 5 000 entries costs, in each way of Windows
      # and as the explorer reads it (ADR 0037): it fails if the explorer
      # takes more than 50 ms, the budget of subphase 5.1, or does not find
      # the 5 000 entries (ADR 0043). CI has no WSL: it leaves out 9P.
      - name: Check the listing measurement
        run: cargo bench -p meiga-win --bench listing --locked

      # What filtering a folder of 5 000 entries costs, key by key (ADR
      # 0039): it fails if a key takes more than 16 ms, the budget of
      # subphase 5.3 (ADR 0043).
      - name: Check the filter measurement
        run: cargo bench -p meiga-core --bench filter --locked

      # What searching below a made-up folder of twelve repositories costs,
      # up to the first entries found and to the end (ADR 0040): it fails if
      # the first entries take more than 100 ms, the budget of subphase 5.4,
      # or if it finds none (ADR 0043). CI has no WSL: it leaves out 9P.
      - name: Check the search measurement
        run: cargo bench -p meiga-win --bench search --locked
```

- **Desde a 9.3, `package.ps1` adestra meiga** ([ADR 0061](../adr/0061-a-compilacion-optimizada.md), decisión 6): compílao con contadores, córreo cos escenarios de carga no escritorio do *runner*, con tres xanelas maximizadas, unha despois doutra, e compílao outra vez co que contou (ver [`pgo.ps1`](ferramentas.md#toolspgops1)). Nun *runner*, iso leva 167 s, fronte aos 58 s de `cargo build --release`.
- **Que meiga proba cada job**, coma di o comentario. Os pasos seguintes deste corren todos co `target\release\meiga.exe` que deixou `package.ps1`, o mesmo que vai no `.zip`: ningún o compila outra vez, e os *benchmarks* do final só compilan o seu. Os jobs [`windows-10`](#job-windows-10) e [`scale`](#job-scale) compilan o seu con `cargo build --release`, sen perfil. Así, as comprobacións con xanela pasan cos dous: o que se distribúe e o de cada día.
- Compila en modo *release*, crea o `.zip` en `dist/`, co ConPTY, e comproba as DLL das que depende `meiga.exe` (ver [Código › ferramentas](ferramentas.md)). Desde a subfase 1.6, `package.ps1` deixa tamén o ConPTY ao lado de `target\release\meiga.exe`, así que os pasos seguintes executan meiga co mesmo ConPTY ca o paquete, e non co de Windows (ver [`package.ps1`](ferramentas.md#toolspackageps1)).
- Desde a subfase 2.5, meiga le ao arrancar a súa configuración, `%APPDATA%\meiga\config.toml` ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 1), e, desde a 8.4, tamén cando a súa xanela recupera o foco, se cambiou ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 1), así que os pasos seguintes arráncano cun `APPDATA` propio: as comprobacións, de `check-window.ps1` a `check-menu.ps1`, entre elas, desde a 9.2, `check-scroll.ps1`, e, desde a 3.3, `check-rename.ps1`, e, desde a 5.2, `check-explorer.ps1`, e, desde a 6.2, `check-groups.ps1`, e, desde a 6.3, `check-groupmenu.ps1`, e, desde a 6.4, `check-tabdrag.ps1`, e, desde a 6.5, `check-groupdrag.ps1`, e, desde a 8.1, `check-emoji.ps1`, e, desde a 8.2, `check-boxes.ps1`, e, desde a 8.5, `check-links.ps1`, e, desde a 8.6, `check-away.ps1`, e `measure-startup.ps1`, cun cartafol temporal baleiro, para que teña os seus valores por defecto; e `check-profiles.ps1` e, desde a 2.6, `check-shortcuts.ps1`, cada unha cun cartafol co `config.toml` que comproba, e, desde a 4.2, `check-shell.ps1`, un para cada un dos seus arranques, catro na 4.2 e sete desde a 4.3, e, desde a 4.4, un oitavo con WSL, que non ten o *runner*; e, desde a 4.5, `check-state.ps1`, un para cada shell, co `config.toml` que fai dela o perfil por defecto; e, desde a 2.7, `check-exit.ps1`, desde a 2.8, `check-manytabs.ps1` e, desde a 2.9, `check-titlebar.ps1`, cada unha cun cartafol cun `config.toml` cos seus perfís; e, desde a 7.1, `check-session.ps1`, cun cartafol co `config.toml` que fai do perfil por defecto un cmd sen a integración da shell; e, desde a 7.2, `check-restore.ps1`, con dous, un co `config.toml` que fai do perfil por defecto un script de PowerShell sen a integración da shell, e outro co mesmo e `session = false`; e, desde a 7.3, `check-recovery.ps1`, tamén con dous, un co `config.toml` que fai do perfil por defecto un cmd sen a integración da shell, e outro co mesmo e unha clave que meiga non coñece; e, desde a 8.3, `check-theme.ps1`, cun cartafol cuxo `config.toml` escolle, antes de cada un dos seus seis arranques (cinco ata a 10.1, sen o tema claro), un tema e se leva o degradado, na táboa `[appearance]`; e, desde a 8.4, `check-config.ps1`, cun cartafol sen `config.toml` nin o seu cartafol `meiga`, onde escribe paso a paso o `config.toml` que comproba, e onde meiga o crea co seu exemplo no último paso; e, desde a 10.1, `check-settings.ps1`, con outro igual, onde a páxina de configuración crea o arquivo co primeiro cambio, e onde a comprobación escribe despois un de seu; e, desde a 10.2, `check-mode.ps1`, con outro igual, onde o crea o botón do modo; e, desde a 10.3, `check-spinner.ps1`, cun cartafol co `config.toml` que fai do perfil por defecto o seu script, e onde escribe despois `spinner = false` e `spinner = true`. Tamén desde a 10.3, o cartafol de `check-groupmenu.ps1` ten un, que só di `spinner = false` ([ADR 0068](../adr/0068-o-anel-das-tabs-que-traballan.md), decisión 5). Desde a 10.4, o de `check-verticaltabs.ps1` ten un que pon as tabs na columna e fai do perfil por defecto o seu script, e onde escriben despois o bordo da columna e a páxina de configuración. No *runner* non hai ningún `config.toml`, pero así as comprobacións e as medicións tampouco dependen do de quen as executa no seu equipo. Os programas das tabs reciben o mesmo `APPDATA`, porque herdan o contorno de meiga. `measure-frames.ps1` non o necesita: nos modos de medición, meiga non le a configuración. Desde a 4.2, meiga escribe tamén ao arrancar o script da integración de PowerShell en `%LOCALAPPDATA%\meiga\meiga.ps1`, se non está ou é outro ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), decisión 1), e, desde a 4.4, o de bash ao seu lado ([ADR 0035](../adr/0035-a-integracion-de-bash.md), decisión 1): `check-shell.ps1` e, desde a 4.5, `check-state.ps1` dánlle tamén un `LOCALAPPDATA` propio, e ata a 7.1 as outras comprobacións que o arrancan, e `measure-startup.ps1`, deixábano no do *runner*, coma calquera meiga. Desde a 7.1, meiga garda tamén alí a súa sesión, en `%LOCALAPPDATA%\meiga\session.toml` ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 4), e todas lle dan un `LOCALAPPDATA` propio, para que ningunha toque o `session.toml` de verdade (decisión 13): as outras dezanove comprobacións, cun cartafol baleiro, que borran ao rematar; `check-session.ps1`, que comproba a sesión nel; e `measure-startup.ps1`, o mesmo en todos os seus arranques, así que meiga escribe os scripts da integración só no primeiro, coma nun equipo onde xa correu. `check-explorer.ps1` e `check-profiles.ps1` calculan con el o que esperan de meiga: as rutas dos scripts da integración e o PowerShell 7 que atopa meiga, que xa non pode ser o da Microsoft Store, que busca nel. No *runner*, PowerShell 7 está en `%ProgramFiles%`, e as tabs seguen correndo o mesmo. Desde a 7.2, meiga restaura tamén ao arrancar a sesión que garda alí ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md)): o `LOCALAPPDATA` propio evita tamén que restaure a do *runner*, e as que arrancan meiga máis dunha vez nel borran antes de cada arranque que ten que empezar sen sesión a que gardou o anterior (decisión 11): `check-mouse.ps1`, `check-profiles.ps1`, `check-shell.ps1`, `check-state.ps1`, `check-exit.ps1` e `check-session.ps1`, e `measure-startup.ps1`, que con `-Session` copia no seu sitio a sesión que restaura meiga (decisión 10). `check-restore.ps1` escribe alí as sesións que comproba; e, desde a 7.3, `check-recovery.ps1`, os arquivos que meiga non pode restaurar, ou un cartafol no sitio de `session.toml`, e as sesións que ten que recuperar, e meiga deixa alí as copias dos arquivos estragados ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md), decisión 1). Desde a 8.1, `check-emoji.ps1`, desde a 8.2, `check-boxes.ps1`, desde a 8.4, `check-config.ps1`, desde a 8.5, `check-links.ps1`, desde a 8.6, `check-away.ps1`, desde a 9.2, `check-scroll.ps1`, desde a 10.1, `check-settings.ps1`, desde a 10.2, `check-mode.ps1`, desde a 10.3, `check-spinner.ps1`, e, desde a 10.4, `check-verticaltabs.ps1`, dánlle tamén un `LOCALAPPDATA` propio e baleiro, que borran ao rematar; e, desde a 8.3, `check-theme.ps1`, un que baleira antes de cada arranque, para que ningún restaure a sesión que gardou o anterior.
- Desde a subfase 2.9, a barra de tabs é tamén a barra de título da xanela ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)): a área cliente chega ata o bordo de arriba da xanela, cunha banda por riba das tabs que cambia o tamaño da xanela, e a barra remata co sitio para arrastrala e cos seus tres botóns. As comprobacións que calculan a barra coma meiga, `check-tabs.ps1`, `check-tabbar.ps1`, `check-menu.ps1`, `check-profiles.ps1`, `check-exit.ps1` e `check-manytabs.ps1`, e, desde a 3.3, `check-rename.ps1`, contan coa banda e cos botóns; desde a 5.2, estas e `check-titlebar.ps1` poñen as tabs despois do botón do explorador, á esquerda de todo da barra ([ADR 0038](../adr/0038-o-panel-do-explorador.md), decisión 5). Desde a 6.2, `check-groups.ps1` calcula tamén a banda, o botón do explorador e o que hai á dereita das tabs, e le co punteiro onde vai cada tab e cada etiqueta dos grupos, cuxo ancho depende da fonte da barra; desde a 6.3, `check-groupmenu.ps1` fai o mesmo, e calcula tamén os menús, os dunha tab e os dos grupos, cos seus submenús, coma meiga, co ancho das celas que mide no primeiro que abre; desde a 6.4, `check-tabdrag.ps1` fai coma `check-groups.ps1`, e calcula tamén onde empeza e onde acaba a franxa, entre os botóns que a desprazan, cando as tabs non caben, e le o limiar do arrastre de Windows para a escala da xanela, coma meiga; e, desde a 6.5, `check-groupdrag.ps1` fai coma `check-tabdrag.ps1`, sen a franxa, e le tamén co punteiro onde vai o contador dun grupo pregado. Desde a 7.2, `check-restore.ps1` calcula coma meiga a banda e o botón do explorador, para facer clic co botón dereito na primeira tab. E as que calculaban as celas do terminal desde a área cliente, `check-mouse.ps1`, `check-resize.ps1` e `check-exit.ps1`, pregúntanlle agora ao terminal, desde o script da tab, o tamaño en píxeles da súa área de texto (`CSI 14 t`), e despois os seus atributos (DA1), cuxa resposta chega sempre. A consola de Windows traga a primeira pregunta: entón `check-mouse.ps1` e `check-exit.ps1` calculan as celas desde a xanela, e avisan, e `check-resize.ps1` para no momento, porque con esa consola o historial empeza ademais cunha fila en branco. Desde a 8.1, `check-emoji.ps1`, e, desde a 8.2, `check-boxes.ps1`, calculan coma `check-mouse.ps1` a banda e a fila das tabs, e pregúntanlle ao terminal o tamaño en píxeles da súa área de texto; coa consola de Windows, paran no momento, coma `check-resize.ps1`. Desde a 8.3, a grella empeza despois das marxes de meiga, 8 píxeles ao 100 % á súa esquerda e enriba dela, e deixa outros tantos debaixo ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 6): `check-mouse.ps1`, `check-resize.ps1`, `check-exit.ps1`, `check-emoji.ps1` e `check-boxes.ps1` contan as celas desde a esquina da grella, e `check-tabbar.ps1` espera a quinta fila despois da marxe de enriba. E os menús levan á dereita dos seus elementos os acordes dos atallos (decisión 12): `check-menu.ps1`, `check-profiles.ps1`, `check-explorer.ps1` e `check-groupmenu.ps1` contan no ancho dos menús o oco de 24 píxeles ao 100 % antes deles e as celas do acorde máis longo, as 12 de Ctrl+Shift+R ou de Ctrl+Shift+1…9. E `check-theme.ps1` calcula coma `check-menu.ps1` a banda, o botón do explorador, a tab e o botón +, e coma meiga, o menú dunha tab e a descrición emerxente dese botón. Desde a 8.4, o menú dos perfís remata cun separador e *Open config.toml*, co seu acorde, Ctrl+Shift+Comma ([ADR 0055](../adr/0055-a-configuracion-completa.md), decisión 4): `check-profiles.ps1` conta no seu alto un elemento e un separador máis, e no seu ancho as 16 celas dese acorde, o máis longo. E `check-config.ps1` calcula coma `check-theme.ps1` a banda, a barra e o sitio para arrastrar a xanela, e coma meiga, a primeira cela da grella, despois das marxes. Desde a 8.5, `check-links.ps1` calcula coma `check-config.ps1` a banda e a barra, e coma `check-emoji.ps1` as celas, despois das marxes, co tamaño en píxeles da zona de texto que lle pregunta ao terminal o script da tab; sen o ConPTY de meiga, para ao principio. Desde a 9.2, `check-scroll.ps1` non calcula a barra: fai clic no botón do explorador e na primeira tab nos seus sitios ao 100 %, á escala da xanela, e, desde o M6, leva do mesmo xeito o punteiro ao botón que abre unha tab e á primeira fila do texto. Desde a 10.1, a roda dentada da configuración vai entre o sitio para arrastrar a xanela e os seus botóns, con 28 píxeles ao 100 % e un oco de 4 ([ADR 0066](../adr/0066-a-paxina-de-configuracion.md), decisión 1): cóntana todas as que calculan a barra, e `check-titlebar.ps1` mira tamén que é da área cliente. Desde a 10.2, á súa esquerda vai o botón do modo, ◐, coas mesmas medidas ([ADR 0067](../adr/0067-o-tema-claro-e-o-modo.md), decisión 3), e con el pasa o mesmo. E `check-settings.ps1` calcula coma `check-explorer.ps1` a banda e a barra, e coma meiga, a páxina: as seccións, a parte das filas e as tarxetas dos temas, co tamaño das celas que mide co punteiro. Desde a 10.2, `check-mode.ps1` calcula coma `check-settings.ps1` a banda e a barra, e coma `check-emoji.ps1` as celas, despois das marxes. Desde a 10.3, `check-spinner.ps1` calcula coma `check-mode.ps1` a banda e a barra, e coma meiga, o título de cada tab, con sitio para o anel diante. E, desde a 10.4, `check-verticaltabs.ps1` calcula coma `check-settings.ps1` a banda, a barra e a páxina, e coma meiga, a columna: as filas das tabs, o seu bordo e as celas que caben ao lado ([ADR 0069](../adr/0069-as-tabs-en-vertical.md)).
- `check-window.ps1` abre `meiga.exe` con `cmd` no seu terminal, e comproba a xanela, a escala por monitor, que o título pasa a ser o que pon cmd, que meiga remata co código 0 ao pechala e que, despois, rematan tamén cmd e o anfitrión da súa consola, `OpenConsole.exe`; e, desde o mantemento M3, que abrindoo outra vez co perfil por defecto e pechándoo en canto pinta, mentres arranca a shell da tab, sae co código 0 antes de 5 s e sen deixar nada (ver [Código › ferramentas](ferramentas.md#toolscheck-windowps1)). Os *runners* de Windows de GitHub teñen un escritorio, así que a xanela ábrese de verdade, aínda que ninguén a vexa. Leva uns segundos: cmd espera un segundo antes de poñer o título.
- Ata a subfase 1.5, o paso de `check-window.ps1` chamábase *Check that meiga.exe opens its window and closes it cleanly*. O nome novo di o que comproba desde a 1.6: tamén o programa do terminal. Os nomes dos pasos, ao contrario ca o do job, non os esixen as regras da rama `main`, así que cambialo non obriga a cambiar nada máis.
- `check-icon.ps1`, desde o mantemento M9, comproba que `meiga.exe` leva a icona, o nome e a versión, e que a súa xanela contesta coas dúas iconas a cada escala ([ADR 0064](../adr/0064-a-icona.md); ver [Código › ferramentas](ferramentas.md#toolscheck-iconps1)).
- `check-present.ps1` lanza en meiga un script de PowerShell que escribe na pantalla paso a paso, e comproba no rexistro dos fotogramas que meiga presenta só o que cambia, agrupa os cambios, presenta a xanela enteira cando cambia a cor do fondo e non debuxa en repouso nin coa xanela minimizada, tamén cando o programa escribe mentres tanto; e que, coa xanela minimizada, meiga remata á súa hora límite unha actualización sincronizada que o programa deixa aberta: o título escrito nela chega á xanela (ver [Código › ferramentas](ferramentas.md#toolscheck-presentps1)). Ata a subfase 1.5 debuxaba na demo con eventos do rato. Leva uns segundos.
- `check-scroll.ps1`, desde a subfase 9.2, comproba que meiga move o texto que se despraza, en vez de debuxalo outra vez, e que a xanela o mostra ben ([ADR 0060](../adr/0060-o-desprazamento-eficiente.md); ver [Código › ferramentas](ferramentas.md#toolscheck-scrollps1)). Coma `check-present.ps1`, lanza en meiga un script de PowerShell que escribe na pantalla paso a paso: unha pantalla chea, unhas liñas máis, unhas liñas nunha rexión que se despraza, e todas as filas outra vez, unha máis abaixo e despois unha máis arriba; e comproba no rexistro dos fotogramas que desprazaron a xanela, e que só compuxeron e presentaron unha parte pequena dela. Tamén que, co menú dunha tab, co panel do explorador ou, desde o M6, cunha descrición emerxente por riba do terminal, nada se move, nin no fotograma no que se pechan; e que, cando o programa escribe tan rápido como pode, os fotogramas van cada 100 ms. Despois de cada paso, tamén dun no que unha parte da xanela está fóra da pantalla, le os píxeles que ten a xanela, collidos do seu contexto de dispositivo, e non os que pinta cando llo piden con `PrintWindow`, coma desde o M6 as outras comprobacións que os miran, e teñen que ser os mesmos despois de pintala outra vez desde o *framebuffer*, e despois de minimizala e restaurala, que a debuxa enteira. Desde o M6 move o punteiro do sistema: apártao da xanela en canto se abre, e para as descricións lévao enriba do que as ten, coa xanela por riba das outras; ao rematar, devólveo a onde estaba. Sen el, coma co cliente do Escritorio remoto minimizado, salta as descricións e dío; no *runner*, teno. Leva uns 41 s. Corre tamén no job [`scale`](#job-scale).
- `check-keyboard.ps1`, desde a subfase 1.7, teclea na xanela de meiga e comproba o que le PowerShell no terminal: o carácter, a tecla e as modificadoras de cada tecla (ver [Código › ferramentas](ferramentas.md#toolscheck-keyboardps1)). Corre dúas veces, co teclado español, coas teclas mortas e AltGr, e co estadounidense. O *runner* ten o estadounidense, así que na primeira a comprobación cambia ao español, cargándoo se fai falta, e ao rematar volta poñer o de antes. `run: |` executa as dúas liñas no mesmo paso, unha despois da outra: se a primeira falla, o paso falla sen executar a segunda.
- `check-mouse.ps1`, desde a subfase 1.8, selecciona, copia e pega na xanela de meiga, e comproba o que chega ao portapapeis e o que len tres scripts de PowerShell no terminal: un coma un programa que le o teclado, outro coma un programa da consola de Windows que pide o rato e outro coma un programa de WSL (ver [Código › ferramentas](ferramentas.md#toolscheck-mouseps1)). No *runner*, a xanela de meiga está en primeiro plano, así que comproba que un programa pode copiar ao portapapeis (OSC 52); nunha máquina onde non o está, comproba o contrario. Desde a 8.3, conta as celas despois das marxes de meiga ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 6). Leva uns segundos.
- `check-resize.ps1`, desde a subfase 1.9, cambia o tamaño da xanela de meiga cun script de PowerShell no seu terminal, que le o búfer da súa consola despois de cada cambio, e comproba que a pantalla de meiga ten as mesmas filas ca o ConPTY, tamén despois da pantalla alternativa e dun cambio de tamaño coa caixa de mensaxe aberta; e despois, o historial coa roda, coas teclas e coa barra de desprazamento, a selección que despraza a vista soa e o zoom (ver [Código › ferramentas](ferramentas.md#toolscheck-resizeps1)). Desde a 8.3, os tamaños da xanela de cada grella e os puntos das celas contan as marxes de meiga. Usa o portapapeis, coma `check-mouse.ps1`, e move o punteiro real por riba da xanela. Leva uns segundos.
- `check-tabs.ps1`, desde a subfase 2.2, abre tabs na xanela de meiga, cambia entre elas e péchaas cos seus atallos, cun script de PowerShell na primeira tab que fai un paso cada vez (ver [Código › ferramentas](ferramentas.md#toolscheck-tabsps1)). Sabe que tab se mostra pola prioridade dos fíos lectores, e comproba no rexistro dos fotogramas que cambiar de tab debuxa un só fotograma completo. E comproba que a saída dunha tab oculta só debuxa a súa tab na barra, unha vez, co indicador de que o seu programa escribiu algo (desde a 2.8, [ADR 0025](../adr/0025-moitas-tabs-e-os-indicadores.md), decisión 7; ata a 2.7, non debuxaba nada); que o seu programa recibe as respostas ás súas preguntas, tamén dentro dunha actualización sincronizada que non remata; que a tab mantén a súa grella, e o seu título non chega á xanela, só á súa tab na barra, ata que se mostra; e que o texto que copia ao portapapeis non chega nunca, tampouco dentro dunha actualización sincronizada que o programa mantén aberta ata que se mostra a tab. No *runner*, a xanela de meiga está en primeiro plano, así que comproba tamén que o texto que copia unha tab á vista si chega, tamén dentro dunha actualización sincronizada que o programa deixa aberta e que a xanela remata á súa hora límite: así demostra que o da tab oculta non chega porque meiga o descarta, e non porque a xanela non poida copiar. Desde o mantemento M2, antes de que escriba a tab oculta, agarda a que a shell da tab nova, e os programas que arranca, coma o git dun *prompt*, leven un segundo sen usar o procesador, e sen que arranque nin remate ningún: entón xa escribiu o seu *prompt*, que, se chegase despois, se tomaría por saída da tab oculta. E agarda o mesmo pola shell da terceira tab antes de pechala: un programa que arranca mentres se pecha a súa consola non deixa rematar a sesión ata 10 s despois ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)), e meiga agarda por ela antes de saír ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). Desde a 8.5, despois de pechar unha tab, agarda a que remate a súa consola antes do seguinte atallo: coa xanela de meiga coma dona das consolas, a consola que remata cambia o estado das teclas do fío da xanela, e as dúas primeiras execucións manuais da CI da rama fallaron eiquí, porque o segundo Ctrl+Maiús+W non pechaba a terceira tab ([ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md), decisión 12). Usa o portapapeis, coma `check-mouse.ps1`, e cambia o tamaño da xanela. Leva uns 15 s.
- `check-tabbar.ps1`, desde a subfase 2.3, usa co rato a barra de tabs da xanela de meiga, cun script de PowerShell na primeira tab que fai un paso cada vez, coma `check-tabs.ps1` (ver [Código › ferramentas](ferramentas.md#toolscheck-tabbarps1)). Publica as mensaxes do rato nos sitios da barra, que calcula coma meiga, co fío da xanela suspendido, coma `check-mouse.ps1`, e teclea Ctrl+Tab coma `check-tabs.ps1`. Comproba que o botón + abre unha tab ao soltalo enriba del; que un clic mostra unha tab; que o botón do medio pecha a tab que ten debaixo, e o × da última, a xanela; que un × que se preme e se solta fóra non pecha nada; e que, se Ctrl+Tab mostra outra tab mentres o botón do medio está premido nunha, a barra segue co rato ata que o botón se solta. E comproba no rexistro dos fotogramas que cada cambio debuxa só o que cambia: o punteiro, a tab ou o botón que ten debaixo; un título novo, o seu rectángulo; e pechar unha tab oculta, a barra. Ademais, mide cantas veces esperta o fío da xanela mentres un programa cambia o título tan rápido como pode, na tab que se mostra e nunha oculta: como moito 1 000 por segundo, porque a xanela colle os títulos como moito unha vez por intervalo de fotograma ([ADR 0020](../adr/0020-a-barra-de-tabs.md), decisión 5); e o mesmo cando o programa pon o mesmo título unha e outra vez, que ademais non debuxa nada, e que desde a 3.1, nunha tab oculta, nin sequera esperta a xanela, porque para o terminal non é un cambio. Desde a 3.1, comproba tamén que un reinicio da pantalla (`ESC c`) mantén o título da tab e os títulos que gardou o programa, e que un título de máis de 1000 caracteres se ignora ([ADR 0029](../adr/0029-o-titulo-da-tab-e-os-titulos-gardados.md)). Ao contrario ca os orzamentos, ese límite ten sentido nunha máquina compartida: separa unhas decenas de espertares por segundo, os de quen colle os títulos no fotograma, dos miles de quen collese cada un. Para iso necesita o ConPTY de meiga, que `package.ps1` deixou ao lado de `meiga.exe`: sen el, meiga usaría a consola de Windows, que xunta os títulos, e a comprobación avisa de que o límite non se comproba de verdade. Desde a 8.3, a quinta fila, que presenta meiga cando cambia, vai tamén despois da marxe de enriba da grella. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba. Leva uns 25 s.
- `check-menu.ps1`, desde a subfase 2.4, usa co rato e co teclado o menú dunha tab da xanela de meiga, cun script de PowerShell na primeira tab que fai un paso cada vez e le as teclas que lle chegan, coma `check-tabbar.ps1` (ver [Código › ferramentas](ferramentas.md#toolscheck-menups1)). Publica as mensaxes do rato e das teclas co fío da xanela suspendido, nos sitios da barra e do menú, que calcula coma meiga: só o ancho do menú, que depende da fonte, sae do fotograma que o abre. Comproba que a tecla de menú e Maiús+F10 abren o menú da tab que se mostra, debaixo dela, mentres F10 só vai ao programa, e que o botón dereito abre o da tab onde se solta, no punteiro, sen mostrala; que Intro e os clics escollen os elementos: *Duplicate tab*, desde a 3.3 o segundo, despois de *Rename tab*, abre unha copia da tab xusto á súa dereita, *Close tabs to the right* e *Close other tabs* pechan as súas tabs, e *Close tab*, unha tab oculta, sen cambiar a que se mostra, e na última, a xanela; que un elemento desactivado, *Close tabs to the right* na última tab ou, desde a 2.7, *Restart tab* mentres corre o programa da tab, non se resalta nin se escolle, e que as frechas saltan as liñas e os desactivados e dan a volta; e que un clic fóra pecha o menú sen facer nada máis, e que tamén se pecha cando a xanela cambia de tamaño, cando un botón baixa na banda de enriba das tabs, onde manexa o rato Windows, e cando se minimiza, e que Esc, cun botón premido no menú, o pecha e solta o rato. E comproba no rexistro dos fotogramas que abrir o menú debuxa só o menú; mover o resalte, só os resaltes; e pechalo, o que tapaba; e que, mentres está aberto, non se debuxa nada, tampouco cando o programa escribe debaixo del, e si o que escribe ao seu lado. Polas teclas que le o script, comproba que o programa non recibe ningunha das que colle o menú, nin ao baixar nin ao subir, pero si a Maiús que baixara para el antes de abrirse, e a Ctrl que baixara antes e se repetiu co menú aberto. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba; cambia o tamaño da xanela, e minimízaa e restáuraa. Leva uns 30 s. Desde a 6.3, o menú dunha tab ten, despois de *Restart tab*, unha liña e os tres elementos dos grupos, *Add tab to new group*, *Add tab to group* e *Remove from group*, os dous últimos desactivados sen grupos, e é 16 píxeles máis ancho, pola columna do chevrón de *Add tab to group* ([ADR 0046](../adr/0046-a-xestion-dos-grupos.md), decisións 1 e 3): a comprobación calcula as súas entradas e o seu alto con nove elementos e dúas liñas, e o seu ancho co chevrón, e as frechas do seu último paso, que saltan tamén os elementos dos grupos, son catro ↓ e unha ↑. Desde a 8.3, o menú leva á dereita os acordes dos atallos de *Rename tab*, *Duplicate tab* e *Close tab*, despois dun oco de 24 píxeles ao 100 % ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 12): a comprobación conta no seu ancho o oco e as 12 celas de Ctrl+Shift+R, e a liña que escribe o script a través do seu lado dereito ten 60 caracteres, e non 36, que xa quedarían debaixo del.
- `check-rename.ps1`, desde a subfase 3.3, comproba coa xanela a edición do nome dunha tab de meiga ([ADR 0031](../adr/0031-o-nome-das-tabs.md); ver [Código › ferramentas](ferramentas.md#toolscheck-renameps1)), cun script de PowerShell na primeira tab que fai un paso cada vez, pon títulos e le as teclas que lle chegan, coma `check-menu.ps1`. Publica as mensaxes do rato, das teclas e do foco co fío da xanela suspendido, nos sitios da barra, que calcula coma meiga, e le no rexistro dos fotogramas o que debuxa a xanela. Comproba que un dobre clic no título dunha tab abre o campo do seu nome, que só debuxa na súa tab, onde o seu cursor pestanexa, se Windows o deixa, e só coa xanela co foco, mentres a edición segue; que as letras, e o carácter dun código de Alt cando sobe Alt, escriben no campo, e Intro lle dá o nome á tab, que a xanela leva no seu título; que Intro en *Rename tab*, o primeiro elemento do menú da tab, abre o campo, e a súa repetición e o Intro que sobe non fan nada; que Ctrl+Maiús+R o abre tamén, e mentres tanto Ctrl+Maiús+T non abre ningunha tab, e Esc pecha o campo sen cambiar o nome; que o programa non recibe ningunha das teclas do campo, nin ao baixar nin ao subir, pero si Ctrl e Maiús, que baixaran para el; que, mentres o botón esquerdo segue abaixo no campo, a xanela captura o rato, e que un clic fóra, no terminal, garda o nome; que tamén o garda un botón que baixa onde manexa o rato Windows, que despois fai o seu: o dobre clic no sitio para arrastrar a xanela maximízaa, e outro restáuraa, e o botón dereito na banda non fai nada máis; que dous clics na tab, de vez, cun botón entre eles que a barra non recibe, no terminal, na banda, no campo do nome ou un que pecha o menú da tab, non son un dobre clic, coma en Windows; que, mentres segue abaixo un botón que baixou no terminal ou na barra, o campo non colle o rato: un movemento enriba del é do terminal, que selecciona ata alí, e un clic nel, mentres o botón do medio segue abaixo na tab, é da barra, que solta o botón do medio sen pechar a tab; que os títulos que dá o programa mentres a tab ten nome non cambian nada, que un nome só de espazos volta ao título do programa, e que Intro sen cambiar o texto non garda ningún nome; que *Duplicate tab* copia o nome; que *Rename tab* e o dobre clic nunha tab oculta a mostran; que, se o programa dunha tab remata co código 1 e Intro o reinicia, a tab mantén o seu nome; que, se remata co código 0 o programa da tab cuxo nome se edita, a tab péchase, e a edición con ela; e que Ctrl+Maiús+W pecha a última tab, e meiga remata co código 0. No *runner*, o cursor do campo pestanexa cada 530 ms; a través do Escritorio remoto, Windows non o deixa pestanexar, e a comprobación dío. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba. A selección que fai no terminal vai na súa primeira fila, que está baleira, e non leva nada ao portapapeis: a comprobación mira que meiga non escriba nel. Leva uns 45 s.
- `check-profiles.ps1`, desde a subfase 2.5, comproba os perfís e a configuración de meiga (ver [Código › ferramentas](ferramentas.md#toolscheck-profilesps1)). Arranca meiga cun `APPDATA` propio, cun `config.toml` que fai perfil por defecto a *Probe*, un script de PowerShell que corre noutro cartafol, cunha ñ no nome, oculta o Command Prompt e ten dous erros; e dálle a meiga as variábeis do Windows Terminal e outros valores para `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `COLORTERM` e `WSLENV`, coma se o abrisen o Windows Terminal ou VS Code. Atopa as shells instaladas coma meiga, nos cartafoles dos seus instaladores e no rexistro, e publica as mensaxes do rato e das teclas co fío da xanela suspendido, nos sitios da barra e do menú, que calcula coma meiga, coma `check-menu.ps1`. Comproba que, coa xanela xa na pantalla e pintada, unha caixa de mensaxe diante dela di os dous erros, coa súa liña e a súa columna, mentres o programa da primeira tab xa corre, e que ao pecharse a xanela pinta todo outra vez; que a primeira tab corre *Probe*, coas variábeis `%NOME%` expandidas, no seu cartafol, e que o seu programa recibe `TERM_PROGRAM=meiga`, `TERM_PROGRAM_VERSION` e `COLORTERM=truecolor`, un `WSLENV` con eses nomes e sen os do Windows Terminal, e non `WT_SESSION` nin `WT_PROFILE_ID`, e, desde a 4.4, `MEIGA_BASH`, coa ruta do script de bash, e `MEIGA_BASH/p` no `WSLENV`; que Ctrl+Maiús+Espazo e o botón ▾ abren o menú dos perfís debaixo dos botóns + e ▾, sen o Command Prompt e con *Probe* ao final, que as repeticións do Espazo non abren nada, que un clic en *Probe* abre unha tab con el ao final, e que cada cambio debuxa só o que cambia; que, no menú, cada perfil que atopa meiga abre unha tab que corre a liña de comandos que espera, no cartafol persoal: os de WSL, co `--cd "~"`, no de Linux, e, desde a 4.2, as dúas PowerShell, cos argumentos que cargan a integración da shell de meiga; e que Ctrl+Maiús+W a pecha e remata o seu programa; que o + abre *Probe*, o perfil por defecto, e *Duplicate tab* cópiao, coa mesma liña de comandos e no mesmo cartafol; que meiga remata co código 0 ao pechar a xanela, e rematan tamén os programas das súas tabs e as súas consolas; e que, cun `config.toml` que non é TOML, a caixa di onde está o erro e que meiga ignorou o arquivo, e a primeira tab corre a shell por defecto, e non o perfil que di o arquivo. Le a liña de comandos de cada programa con WMI, e o seu cartafol, na memoria do seu proceso. Abrir cada perfil arranca de verdade a súa shell, que pode cargar os scripts de inicio do usuario, e WSL pode ter que arrancar: por iso agarda, como moito 10 s, a que cada unha leve un segundo sen usar o procesador antes de pechala; desde o M2, tamén os programas que arrancou, sen que arranque nin remate ningún durante ese segundo. O `bash.exe` de Git Bash é un lanzador, que agarda sen usar o procesador pola shell que arranca, mentres esta aínda arranca programas, coma o git do seu *prompt*; e un programa que arranca mentres se pecha a súa consola non deixa que se peche, e a sesión remata os seus programas 10 s despois ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)). Pasou coa tab de Git Bash no primeiro intento da CI do *push* da 2.7 a `main`, cando a comprobación só miraba a shell ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). E, desde o M2, ao pechar a xanela dálle a meiga para saír o mesmo tempo ca ás shells do usuario para rematar, 30 s por defecto: se unha delas aínda traballaba cando se pechou a súa tab, a súa sesión pode bloquearse, e meiga agarda por ela. Desde a 8.3, o menú dos perfís leva á dereita os seus atallos, Ctrl+Maiús+1…9, e a comprobación conta no seu ancho o oco de antes deles e as súas 12 celas. Desde a 8.4, o menú remata cun separador e *Open config.toml*, co seu atallo, Ctrl+Shift+Comma: a comprobación conta no seu alto un elemento e un separador máis, e no seu ancho o texto máis longo e as 16 celas dese acorde, máis longo ca os dos perfís. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba.
- `check-shell.ps1`, desde a subfase 4.2, comproba a integración da shell de PowerShell en meiga ([ADR 0033](../adr/0033-a-integracion-de-powershell.md)), desde a 4.3, a de cmd ([ADR 0034](../adr/0034-a-integracion-de-cmd.md)), e, desde a 4.4, a de bash ([ADR 0035](../adr/0035-a-integracion-de-bash.md); ver [Código › ferramentas](ferramentas.md#toolscheck-shellps1)). Arranca meiga sete veces, e oito con WSL desde a 4.4, e ata a 4.2 catro, cada unha cun `APPDATA` propio, co seu `config.toml`, e cun `LOCALAPPDATA` da comprobación, cuxo nome leva comiñas, a `'` de ASCII e a `’` tipográfica, espazos e un acento, coma pode ter o cartafol dun usuario. Comproba que, cunha configuración baleira, a primeira tab corre PowerShell 7, o perfil por defecto, e meiga escribe `shell-integration\meiga.ps1`, byte a byte, en `%LOCALAPPDATA%\meiga\meiga.ps1`, e a liña de comandos da tab remata en `-NoExit -Command "try { . '<o script>' } catch {}"`, coa ruta entre comiñas simples e cada comiña simple dúas veces, tamén as tipográficas; que, con `default_profile = "Windows PowerShell"`, a tab de Windows PowerShell leva os mesmos argumentos, e meiga non escribe o script outra vez, porque xa está; que, con `shell_integration = false` e outro `LOCALAPPDATA`, baleiro, meiga non escribe nada nel, e a tab de PowerShell 7 corre a liña de comandos do perfil soa; e que, con `pwsh -NoLogo` na liña de comandos de meiga, a primeira tab corre `pwsh -NoLogo` cos mesmos argumentos. Desde a 4.3, comproba tamén que, con `default_profile = "Command Prompt"`, a primeira tab corre exactamente a liña de comandos do perfil, o `cmd.exe` do cartafol do sistema, sen os argumentos de PowerShell nin ningún outro, e o seu `PROMPT` é o da integración: as marcas A e B de OSC 133, co cartafol en OSC 9;9, arredor do que pon cmd sen ningún, `$P$G`; que, ademais con `shell_integration = false`, corre a mesma liña, e o `PROMPT` é o que pon cmd, `$P$G`; e que, con `cmd` na liña de comandos de meiga e `PROMPT=$P$_$G` no seu contorno, a primeira tab corre `cmd`, co `PROMPT` do usuario entre as marcas. Nos outros arranques, meiga non ten ningún `PROMPT`, aínda que a comprobación corra desde cmd. Desde a 4.4, meiga recibe tamén o `MEIGA_BASH` e o `WSLENV` doutro meiga, e a comprobación mira que escribe tamén o script de bash, `meiga.bash`, ao lado do de PowerShell, e non outra vez se xa está; que as tabs de PowerShell levan a ruta del en `MEIGA_BASH`, e `MEIGA_BASH/p` no `WSLENV`, en vez dos do outro meiga, e, con `shell_integration = false`, ningún dos dous; e, con WSL, nun oitavo arranque, que unha tab dunha distribución que atopa meiga corre a liña de comandos do seu perfil, e o seu bash carga o script desde `MEIGA_BASH`, sen cambiar o historial de bash, se a shell de *login* desa distribución é bash 5.1 ou máis novo. No *runner*, sen WSL, ese arranque queda fóra. Le a liña de comandos de cada programa con WMI. En cada tab teclea, coma caracteres sen tecla, coma os dá un IME, para que a distribución do teclado non importe, e despois Intro, unha orde que escribe nun arquivo, nas de PowerShell, se o script está cargado, `True`, `True`, `False` e `True`, e, desde a 4.3, o seu `PROMPT`, que non teñen; e, nas de cmd, a liña do seu `PROMPT`, sen as doutras variábeis cuxo nome empeza igual. As tabs cargan os perfís de PowerShell de verdade, coma en meiga, e a orde non falla co modo estrito dun perfil. PSReadLine non garda no seu historial as liñas que parecen levar un segredo, e a orde leva *secret* no nome do seu arquivo: a comprobación mira tamén que o arquivo do historial do usuario, que as dúas PowerShell non toman de `APPDATA`, non cambia. E comproba, ao final de cada arranque, que meiga remata co código 0 ao pecharse a xanela. Desde a 4.5, se meiga pregunta antes se pecha a tab, porque a shell aínda non mostrou o seu *prompt* despois da orde, responde *OK*, coma o faría o usuario, e calquera outra caixa é un erro ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md)): sen iso, na segunda CI manual da rama, a caixa deixou meiga aberto no arranque de Windows PowerShell. Desde o M6, le o fío da xanela, polo que busca as súas caixas, antes de pechala: despois xa non o hai, e Windows dáballe as de todos os programas (na CI da 8.6 fallou cun aviso de Windows). Non move o punteiro nin usa o portapapeis.
- `check-state.ps1`, desde a subfase 4.5, comproba o estado de cada tab de meiga ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md); ver [Código › ferramentas](ferramentas.md#toolscheck-stateps1)). Arranca meiga tres veces por cada shell, PowerShell 7, Windows PowerShell e cmd, e, con WSL, a dunha distribución, cun `APPDATA` propio, cuxo `config.toml` fai desa shell o perfil por defecto, e cun `LOCALAPPDATA` da comprobación. Comproba que a shell empeza no cartafol persoal, que a xanela mostra coma `~`, e que, cando vai a un cartafol cun espazo, un apóstrofo, un acento e un punto e coma, o título da xanela é o seu nome, tamén despois de que a consola deixe a ruta de PowerShell coma título; que Ctrl+Maiús+D abre unha copia que empeza nese cartafol, coa mesma liña de comandos ou, en WSL, co cartafol coma `--cd`; que, cando o programa da copia remata co código 3, Intro lánzao outra vez alí; que Ctrl+Maiús+W, mentres corre unha orde, pregunta antes nunha caixa de mensaxe de meiga, onde *Cancel* deixa a tab e *OK* péchaa, e no *prompt* non pregunta; que pechar a xanela, mentres corre unha orde nunha tab oculta, pregunta tamén, e *Cancel* deixa a xanela e as súas tabs; e, noutros dous arranques, que a última tab pecha a xanela sen preguntar outra vez: Ctrl+Maiús+W, mentres corre unha orde nela, pregunta unha vez, e despois de *OK* a xanela péchase; e o fin do seu programa, co código 0, péchaa sen preguntar. Sabe que corre unha orde cando a xanela mostra o título que dá a orde, e en que cartafol está a shell, porque llo escribe nun arquivo. Teclea coma `check-shell.ps1`, sen as teclas dos caracteres, e os atallos co estado das súas teclas, coma `check-exit.ps1`; e o que teclea non queda no historial de PSReadLine do usuario, que mira ao final. No *runner*, sen WSL, a distribución queda fóra. Desde a 5.7, as súas esperas miran a condición outra vez cando meiga remata co código 0: o fin que agardan, despois de *OK* e de `exit 0` na última tab, xa non fai fallar o paso se chega xusto despois de mirala.
- `check-shortcuts.ps1`, desde a subfase 2.6, comproba os atallos de teclado de meiga: os que trae, os que engade, cambia e libera o `config.toml`, e as teclas que lle deixa ao programa (ver [Código › ferramentas](ferramentas.md#toolscheck-shortcutsps1)). Arranca meiga cun `APPDATA` propio, cun `config.toml` con dous perfís que corren o mesmo script de PowerShell, *Probe*, o perfil por defecto, e *Probe 2*, e que oculta as shells que atopa meiga. A súa táboa `[shortcuts]` libera Ctrl+6, dálle a Ctrl+Alt+2 a segunda tab, a Ctrl+8 a última no canto da oitava, e a Alt+O e a Alt+R `close_other_tabs` e `close_tabs_to_the_right`, dúas accións sen atallo propio, e ten catro erros. Teclea os atallos coma `check-profiles.ps1`, co fío da xanela suspendido, e coma os envía un teclado: as modificadoras baixan, a tecla baixa e sobe, e as modificadoras soben. Comproba que unha caixa de mensaxe di os erros de `[shortcuts]`, coa súa liña e a súa columna; que Ctrl+T, Ctrl+W e Ctrl+6, que libera o arquivo, chegan ao programa; que Ctrl+Maiús+T abre unha soa tab, tamén mentres o T se repite; que AltGr+2, que Windows dá coma o Ctrl esquerdo e o Alt dereito, chega ao programa, e Ctrl+Alt+2, co Alt esquerdo, mostra a segunda tab; que Ctrl+Maiús+D abre unha copia da tab á súa dereita; que Ctrl+1, Ctrl+2 e Ctrl+3 mostran as tabs desas posicións, e Ctrl+9 a última, cada unha cun fotograma completo, e que Ctrl+4, con tres tabs, non debuxa nada nin lle chega ao programa; que Ctrl+AvPáx e Ctrl+RePáx mostran a seguinte e a anterior, dando a volta, e que RePáx segue mentres se repite; que AvPáx, que baixou para o programa antes ca Ctrl, lle segue chegando mentres se repite e ao subir, e non mostra ningunha tab; que Ctrl+Maiús+2 e Ctrl+Maiús+1 abren ao final os perfís desas posicións do menú, onde os mostran Ctrl+4 e Ctrl+5, e Ctrl+Maiús+3, con dous perfís, non abre nada nin lle chega ao programa; que Ctrl+8 mostra a última de cinco tabs, coma di o arquivo; que Alt+R pecha as tabs á dereita da que se mostra, e as da súa esquerda quedan, e Alt+O, coa do medio, as outras, aos dous lados, e o programa recibe o Alt, e non o R nin o O; e que Ctrl+Maiús+W pecha a última tab, e con ela a xanela. Despois das teclas cuxo efecto non se ve, teclea un Z e agarda a que lle chegue ao programa da tab que se mostra: entón a xanela xa colleu todas as de antes. Leva uns 30 s.
- `check-exit.ps1`, desde a subfase 2.7, comproba o que fai meiga cando remata o programa dunha tab ([ADR 0024](../adr/0024-o-fin-do-programa-e-o-reinicio.md); ver [Código › ferramentas](ferramentas.md#toolscheck-exitps1)). Arranca meiga cun `APPDATA` propio, cun `config.toml` con dous perfís que corren o mesmo script de PowerShell, *Probe*, o perfil por defecto, e *Later*, nun cartafol que ao principio non existe, e que oculta as shells que atopa meiga. O script de cada tab escribe nun arquivo o seu cartafol e o tamaño da súa consola, e noutro as teclas que lle chegan; escribe o texto que lle dá a comprobación, e remata cando ela llo di, cun código de saída, despois dun texto ou sen el. A comprobación le as liñas do terminal cun triplo clic, que as copia ao portapapeis, e teclea coma `check-shortcuts.ps1`; despois das teclas que non mostran nada, publica un movemento do rato enriba dun botón da barra: cando a xanela debuxa o botón, xa colleu as teclas. Sabe que tab se mostra pola prioridade dos fíos lectores, coma `check-tabs.ps1`, e atopa os programas das tabs, coa súa liña de comandos, con WMI. Comproba que, cando un programa remata co código 0, a súa tab pecha: unha oculta, e só se debuxa a barra, mentres o menú dos perfís, aberto despois do menú desa tab, ou o doutra tab segue aberto, e despois o menú dos perfís colle Esc; unha oculta co seu menú aberto, que se pecha con ela, e entón o programa da tab que se mostra recibe Esc; e a que se mostra, cun fotograma completo que mostra a da súa esquerda: mentres o menú dos perfís segue aberto, e despois o menú colle Esc, e co menú da súa tab aberto, que se pecha con ela, e entón o programa da tab da esquerda recibe Esc; que, cando o programa da última tab remata co código 3 despois de escribir `bye`, a tab queda, con `bye`, debaixo a liña do código nunha fila súa, e debaixo o aviso, e meiga segue; que entón as teclas que non son atallos non fan nada nin debuxan nada, e a selección segue, e Ctrl+Intro e AltGr+D nin reinician o programa nin pechan a tab; que Intro, que se repite unha vez, reinicia o programa na mesma tab, coa mesma liña de comandos e no mesmo cartafol, e móstrao cun fotograma completo, e o programa novo non recibe nin a repetición nin o Intro que sobe, e o que escribiu o anterior está no historial, onde o mostra Ctrl+Maiús+Inicio; que, mentres corre o programa dunha tab, *Restart tab* está desactivado no seu menú: Maiús+F10 ábreo co primeiro elemento resaltado, desde a 3.3 *Rename tab*, e a frecha abaixo, tres veces desde a 6.3 e ata entón dúas, leva a *Close tab*, saltando tamén *Add tab to new group* e os dous elementos dos grupos desactivados sen grupos, que Intro escolle; que, cando o programa remata co código 1 ao principio dunha fila, a liña do código vai nesa fila; que, cando o programa dunha tab oculta escribe unha liña e dá un título, só se debuxa a súa tab na barra, e cando despois remata co código 4, a tab queda, e só se debuxa outra vez a súa tab, co indicador do fin (desde a 2.8; ata a 2.7, non se debuxaba nada); que no menú que abre nela o botón dereito, a frecha abaixo tres veces (ata a 3.2, dúas) resalta *Restart tab*, e Intro reinicia o programa na tab sen mostrala, co seu fío lector coa prioridade baixa das tabs ocultas desde o principio, que a comprobación mira en canto aparece o fío, desde o mantemento M3 en canto leva o número do programa, que lle dá o escritor cando o arranca; que Ctrl+D pecha a tab que se mostra, cuxo programa rematou, e mostra a seguinte, cuxo programa non recibe nin o D nin o Ctrl que soben; que Ctrl+Maiús+2 abre *Later*, e a súa tab di por que non puido arrancar o programa, desde o M3 tamén que o seu cartafol non existe, e debaixo o aviso, e Intro téntao outra vez, cun fotograma completo, e cando o cartafol xa existe, arráncao nel; que, coa caixa de mensaxe que pregunta antes de pegar aberta, rematan co código 0 os programas dunha tab oculta e da que se mostra, e cando a caixa se pecha, pechan as dúas tabs, e a última, a xanela: meiga remata co código 0, e tamén as consolas; que, cando remata co código 0 o programa da liña de comandos de meiga, `cmd /c exit 0`, meiga remata tamén co código 0; e, desde o M2, que, cando se pecha a xanela e o programa da primeira tab, ao pecharse a súa consola, arranca outro nela, que se conecta á consola mentres o ConPTY a pecha, a sesión desa tab queda bloqueada: meiga agarda por ela, tamén cando xa rematou a da segunda tab, que se pecha despois, e 10 s despois de que remate o programa da primeira tab, o fío escritor da sesión remata os programas que quedan nela ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)); entón meiga remata co código 0, menos de 17 s despois de pecharse a xanela, e non deixa nada das súas tabs ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). Para esta última comprobación, arranca meiga outra vez nun *job* da comprobación, que remata o que quede nel se a comprobación falla, co script de *Probe* como programa da súa liña de comandos, co parámetro `-Closer`: cando se pecha a súa consola, o script arranca nela un cmd que corre ping. Abre a segunda tab con Ctrl+Maiús+T, pecha a xanela con `WM_CLOSE` e, polas horas nas que remataron os procesos, comproba que meiga remata polo menos 9,9 s despois ca o programa da primeira tab; despois, que no *job* non queda ningún proceso. Desde o M3, `WM_CLOSE` vai nas mesmas mensaxes ca outro Ctrl+Maiús+T, que abre unha terceira tab xusto antes: a súa sesión aínda se está a crear cando se pecha a xanela, e tampouco deixa nada ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md)). Desde a 8.3, os puntos das celas, e a grella e as celas que calcula sen o tamaño en píxeles, contan as marxes de meiga. Usa o portapapeis, coma `check-mouse.ps1`, e ao rematar devólvelle o texto que tiña; e move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba.
- `check-manytabs.ps1`, desde a subfase 2.8, comproba que 30 tabs seguen sendo manexábeis ([ADR 0025](../adr/0025-moitas-tabs-e-os-indicadores.md); ver [Código › ferramentas](ferramentas.md#toolscheck-manytabsps1)). Arranca meiga cun `APPDATA` propio, cun `config.toml` con dous perfís, *Light*, o primeiro do menú, que abre Ctrl+Maiús+1 e corre cmd cun indicador de comandos que só oculta o cursor, para que as súas tabs custen pouco, e *Probe*, o perfil por defecto, un script de PowerShell que escribe o texto que lle dá a comprobación e remata cando ela llo di, cun código de saída; e que oculta as shells que atopa meiga. Dálle á xanela unha área cliente de 1015 × 400 píxeles a escala 100 % (ata a 2.8, 800 × 400, e ata a 5.1, 983 × 400), ou o mesmo escalado, onde na barra, ao lado do botón do explorador, dos seus botóns, do sitio para arrastrar a xanela e dos botóns da xanela, caben sete tabs, e oito xa non. Calcula a barra coma meiga ([Código › meiga-core › `ui/tabbar.rs`](meiga-core.md#cratesmeiga-coresrcuitabbarrs)) e publica os clics, a roda e as teclas co fío da xanela suspendido, coma `check-profiles.ps1`; sabe que tab se mostra pola prioridade dos fíos lectores, coma `check-tabs.ps1`, e le no rexistro dos fotogramas o que debuxa a xanela. Comproba que, con sete tabs, se encollen por igual e caben, co + despois delas, e o punteiro na última, no + e na primeira debuxa só esa parte; que a oitava xa non cabe: as tabs quedan co ancho mínimo, e a franxa, entre os botóns de desprazamento, mostra a nova, que se mostra, co + e o ▾ á dereita da barra; que, con 30 tabs, cada unha corre o seu programa, nada se solapa, e a franxa mostra a última, que remata antes do botón da dereita, que xa non pode desprazala: o punteiro enriba del, e un clic nel, non debuxan nada; que a roda na barra despraza unha tab por paso, cara á primeira adiante ou á esquerda, e cara á última atrás ou á dereita, e garda para o seguinte xiro o que sobra dun paso; que un clic nun botón de desprazamento despraza a franxa ata que a primeira tab que oculta por ese lado, aínda que sexa en parte, queda enteira á vista; que, mentres o botón esquerdo segue premido nun deles, co punteiro enriba, a franxa despraza outra tab aos 250 ms e despois cada 100 ms; que cada unha das 30 tabs se mostra cun clic no seu título, despois de que a roda a traia á vista; que, cando o × ou o botón do medio pecha unha tab, as outras quedan co seu ancho e no seu sitio mentres o punteiro segue na barra, co seguinte × debaixo del, e cando o punteiro sae da barra recuperan o seu ancho, e a franxa mostra a tab que se mostra; que unha tab que pecha o teclado, co punteiro na barra, deixa que as outras recuperen o seu ancho no momento, e despois unha que pecha o rato as fai quedar co seu; que a última tab, pechada co rato, deixa que as outras recuperen o seu ancho no momento, e o × da nova última queda debaixo do punteiro; que mostrar unha tab co teclado, tamén dando a volta á barra, despraza a franxa ata ela, que despois a roda pode deixala fóra da vista, onde queda, e que Maiús+F10 despraza a franxa ata ela e abre o seu menú debaixo; que, mentres unha tab está oculta, o seu programa escribe, e só se debuxa o título da súa tab, unha vez, e toca a campá, que o debuxa unha vez máis; que mostrar a tab quita os dous indicadores, e a campá mentres se mostra non debuxa nada; que o fin do seu programa co código 3, mentres está oculta, debuxa o seu título outra vez; e que meiga remata co código 0 ao pechar a xanela, e rematan tamén os programas das súas tabs e as súas consolas. Se non pode levar o punteiro do sistema ata o botón, coma co cliente do Escritorio remoto minimizado, comproba no seu lugar que o botón premido despraza a franxa unha vez, e non máis cando o punteiro sae del. Na CI si pode: na execución manual da rama da 2.8, a sexta comprobación contou 9 tabs nun segundo, unha ao premer, outra aos 250 ms e despois unha cada 100 ms. Move o punteiro real fóra da xanela, se está enriba, e enriba do botón da esquerda na sexta comprobación; e ao rematar lévao a onde estaba. Leva uns 50 s.
- `check-titlebar.ps1`, desde a subfase 2.9, comproba a barra de título de meiga: o seu marco, o que é cada parte da xanela para Windows, os botóns da xanela e o seu menú ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md); ver [Código › ferramentas](ferramentas.md#toolscheck-titlebarps1)). Arranca meiga cun `APPDATA` propio, cun `config.toml` cuxo perfil por defecto, *Light*, corre cmd cun indicador de comandos que só oculta o cursor, coma en `check-manytabs.ps1`, para que non se debuxe nada mentres nada cambia. Calcula a barra coma meiga, coa banda de enriba e os botóns da xanela, e pregúntalle á xanela que é cada punto con `WM_NCHITTEST`, a mensaxe coa que llo pregunta Windows; publica as mensaxes do rato e das teclas co fío da xanela suspendido, coma `check-profiles.ps1`, e le no rexistro dos fotogramas o que debuxa a xanela. Comproba que a barra chega ata o bordo de arriba da xanela, onde unha banda cambia o seu tamaño, e Windows mantén o seu marco nos outros lados; que, coa xanela restaurada, o marco cambia o tamaño desde os lados e as esquinas, e a banda desde arriba e, preto do lado esquerdo, desde a esquina de arriba á esquerda; que as partes libres da barra son a barra de título, os botóns da xanela son eses botóns en todo o seu alto, tamén enriba da banda, e a tab, os botóns da barra e o terminal son a área cliente; que o punteiro enriba de cada botón da xanela só debuxa ese botón; que o botón dereito nas partes libres da barra abre o menú da xanela ao soltalo, no punteiro, cos comandos que permite o seu estado e *Close* en negra, coma no menú que abre Windows, e que mentres está aberto non se debuxa nada; que Esc o pecha, e a frecha abaixo e Intro escollen *Maximize* e, coa xanela maximizada, *Restore*; que Alt+Espazo, que segue indo a Windows, abre o mesmo menú debaixo da barra, desde o lado esquerdo da xanela, sen nada resaltado, e que, despois de pechalo con Esc, a xanela non queda no modo menú de Windows, e a tecla seguinte chégalle ao programa da tab; que o botón de maximizar a maximiza, e entón non hai banda, e a fila de arriba da barra é o mesmo ca o que ten debaixo, e que o mesmo botón a restaura; que un dobre clic nas partes libres da barra a maximiza e a restaura; que, maximizada, a área cliente é a área de traballo do monitor, menos dous píxeles en cada lado onde se oculta unha barra de tarefas; que, mentres un menú de meiga está aberto, as partes libres da barra e, desde a 6.3, os botóns da xanela son a área cliente, para que un clic neles só peche o menú; que a xanela non pode ser máis estreita ca a barra cunha tab entre os botóns de desprazamento, nin máis baixa ca a barra, e o que é entón cada parte, con dúas tabs que non caben; que perder e recuperar o foco só debuxa os botóns da xanela; que o botón de minimizar a minimiza, e mentres está minimizada non se debuxa nada, e restaurada está onde estaba e píntase enteira; e que o botón de pechar remata meiga co código 0, e tamén os programas das súas tabs e as súas consolas. Maximizar e restaurar a xanela debuxa cada vez un fotograma completo. Move o punteiro real fóra da xanela, se está enriba e Windows o deixa, e ao rematar devólveo a onde estaba; cambia o tamaño da xanela, e maximízaa, minimízaa e restáuraa. Leva uns 25 s. Desde a 8.6, le tamén a pantalla ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisións 7 e 8): coa xanela restaurada, activa e, co escritorio en primeiro plano, inactiva, a primeira fila é un bordo que debuxa DWM, e non a barra nin negra, e a barra segue coa súa cor onde, en Windows 10, meiga estende o marco de DWM; maximizada, a primeira fila é a barra. E, só en GitHub Actions, fai que a barra de tarefas se oculte soa, mira que a xanela maximizada lle deixa 2 píxeles, e suspende o Explorador un momento: mentres meiga lle pregunta outra vez, no seu fío das barras de tarefas, a xanela ten que responder e maximizarse en menos de 4 s, onde Windows Server 2022, coma Windows 10, agarda el mesmo uns 2 s. Ao rematar, tamén se algo falla, pon o Explorador outra vez en marcha, e a barra de tarefas co seu estado. Corre tamén nos jobs [`windows-10`](#job-windows-10) e [`scale`](#job-scale).
- `check-explorer.ps1`, desde a subfase 5.2, comproba co teclado e co rato o panel do explorador de meiga ([ADR 0038](../adr/0038-o-panel-do-explorador.md); ver [Código › ferramentas](ferramentas.md#toolscheck-explorerps1)). Fai no cartafol temporal un cartafol coñecido, con cartafoles e arquivos, un oculto, un baleiro, un que ninguén pode listar e un de 60 arquivos, e arranca meiga nel, cun `APPDATA` propio e baleiro, co rexistro dos fotogramas e cun script de PowerShell na primeira tab que fai un paso cada vez e le as teclas que lle chegan, coma `check-menu.ps1`. Publica as mensaxes do rato e das teclas co fío da xanela suspendido, nos sitios da barra e do panel, que calcula coma meiga, e ve o que mostra o panel polo que debuxa cada cambio. Comproba que o botón do explorador e Ctrl+Maiús+E abren o panel no cartafol da tab, por riba da esquerda do terminal, debuxando só o panel e o botón, e que mentres está aberto non se debuxa nada se nada cambia, nin cando o programa escribe debaixo del; que as teclas e o rato moven a selección, entran nos cartafoles e soben, e as teclas, ata This PC, coas unidades do *runner*, debuxando só as filas que cambian, e desprazan as entradas, coa roda e coa barra de desprazamento; que as teclas son do panel, e o programa non as recibe; que segue aberto cando a xanela cambia de tamaño, se minimiza e se restaura, e co botón dereito na banda; que un botón que baixa fóra del o pecha, e non fai nada máis; que nunha copia da tab, cuxa shell di que está noutro cartafol, se abre alí, e se pecha coa súa tab; e que, co panel aberto, pechar a xanela remata meiga co código 0. Desde a 5.3 ([ADR 0039](../adr/0039-o-filtro-do-explorador.md)), comproba tamén o filtro: que as letras, tamén a dun código de Alt, filtran as entradas nunha fila debaixo da ruta, desde a mellor, seleccionada, e que o panel enteiro só se debuxa cando a fila chega ou se vai, e entre elas as teclas só debuxan as filas que cambian; que Retroceso e Esc o borran, e Ctrl+V pega nel, e o Retroceso que o baleira non sobe mentres se repite; que o cursor do filtro se vai sen o foco e volta con el, e pestanexa se Windows o deixa; e que un clic en This PC, á esquerda da ruta, vai alí. Tab ocupa o sitio de X coma a tecla que non debuxa nada, porque X escribe agora no filtro; e a comprobación usa o portapapeis, para pegar no filtro, e ao final devólvelle o texto que tiña, coma texto, ou, se ao principio ten outra cousa, coma unha imaxe ou arquivos, ou non o pode ler, para sen cambialo. Desde a 5.4 ([ADR 0040](../adr/0040-a-busca-recursiva-do-explorador.md)), comproba tamén a busca debaixo do cartafol, nun paso novo, o sexto (`87bf5c4`), e os de despois levan un número máis: que as letras buscan tamén nos cartafoles de debaixo, nun fío propio, `folder search`, de prioridade máis baixa ca a normal; que Intro nun arquivo atopado debaixo vai ao seu cartafol, co arquivo seleccionado, e remata a busca e o seu fío; que un cartafol de debaixo do oculto só se atopa con Ctrl+H, e Intro entra nel; que Esc borra o filtro, co cartafol do camiño ao arquivo seleccionado, e a busca garda o seu fío mentres o panel segue no cartafol; e que, cando o panel se pecha, o fío remata, e despois meiga usa menos de 100 ms de procesador nun segundo. Para iso, fóra do oculto, os nomes debaixo do cartafol da comprobación xa non teñen as letras que teclea para filtralo, e o oculto ten dentro un cartafol cun arquivo. Desde a 8.3, mide as celas da barra co menú da tab, que leva tamén os atallos. Desde a 8.5, cando pecha tabs con Ctrl+Maiús+W, unha tras outra, agarda antes de cada atallo a que remate a consola da tab que pechou o anterior, coma `check-tabs.ps1`: unha sonda na CI atopou que o terceiro se perdía. Desde a 11.1 ([ADR 0070](../adr/0070-as-favoritas-do-explorador.md)), cun `config.toml` que escribe ela no `APPDATA` propio, comproba tamén, nun paso novo, as tabs que abren os botóns dos cartafoles e as favoritas, no panel e no menú dos perfís, e que as estrelas só cambian a lista das favoritas no arquivo. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba; cambia o tamaño da xanela, e minimízaa e restáuraa.
- `check-groups.ps1`, desde a subfase 6.2, comproba os grupos de tabs na barra de meiga ([ADR 0045](../adr/0045-a-visualizacion-dos-grupos.md); ver [Código › ferramentas](ferramentas.md#toolscheck-groupsps1)). Arranca meiga cun `APPDATA` propio e baleiro, co rexistro dos fotogramas, cun script de PowerShell na primeira tab que oculta o seu cursor e di o seu proceso, coma o de `check-tabbar.ps1`, e con dous grupos da súa liña de comandos (`--group`), despois da primeira tab: `build`, azul, con dúas tabs, e un vermello sen nome, cunha, que corren o perfil por defecto. Dálle á xanela unha área cliente de 900 píxeles de ancho a escala 100 %, onde caben as catro tabs, e despois unha de 500, onde xa non caben, e publica as mensaxes do rato, da roda e das teclas co fío da xanela suspendido, coma `check-tabbar.ps1`; sabe que tab se mostra pola prioridade dos fíos lectores. Percorre co punteiro a fila das tabs: o punteiro nunha tab, nunha etiqueta ou nun contador só debuxa a súa columna, e o rexistro dos fotogramas di onde está cada un, tamén a etiqueta co nome, cuxo ancho depende da fonte. Comproba que a fila ten a primeira tab, a etiqueta de `build` e as súas dúas tabs, a etiqueta do grupo vermello, un cadrado coas súas marxes, e a súa tab, co botón + despois, e que as tabs teñen o ancho que lles deixan as etiquetas; que un clic en cada tab a mostra; que un clic na etiqueta de `build` prega o grupo, e só debuxa a barra; que, co grupo pregado, Ctrl+2 mostra a segunda tab que mostra a barra, a do grupo vermello, Ctrl+3 non fai nada, Ctrl+1 mostra a primeira e Ctrl+9 a última que mostra a barra; que outro clic desprega o grupo, e Ctrl+3 mostra entón a súa segunda tab; que un clic na etiqueta prega o grupo da tab que se mostra, que segue á vista, co contador da outra despois dela, e que un clic no contador o desprega; que un clic na etiqueta sen nome prega o grupo vermello, e entón Ctrl+9 mostra a última tab que mostra a barra, e non a oculta do final da xanela; que, na xanela de 500 píxeles, cada paso da roda despraza a franxa un elemento: a primeira tab, e despois a etiqueta de `build`, que é un paso de seu; que, mentres nada cambia, non se debuxa nada; e que, ao pechar a xanela, meiga remata co código 0, e tamén os programas das súas tabs. As tabs dos grupos cargan o perfil de PowerShell, e a comprobación agarda a que as súas shells deixen de usar o procesador, e, despois de mostrar cada unha, a que o seu cursor deixe de pestanexar. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba; e cambia dúas veces o ancho da xanela.
- `check-groupmenu.ps1`, desde a subfase 6.3, comproba a xestión dos grupos de tabs de meiga ([ADR 0046](../adr/0046-a-xestion-dos-grupos.md); ver [Código › ferramentas](ferramentas.md#toolscheck-groupmenups1)). Arranca meiga cun `APPDATA` propio e baleiro, co rexistro dos fotogramas, cun script de PowerShell na primeira tab que oculta o seu cursor, di o seu proceso e di coa marca C da integración da shell que corre unha orde, e cun grupo da súa liña de comandos despois dela, `build`, azul, con dúas tabs, que corren o perfil por defecto. Dálle á xanela unha área cliente de 900 × 600 píxeles a escala 100 %, e un momento unha de 500 × 600, onde as tabs non caben, teclea e publica as mensaxes do rato co fío da xanela suspendido, coma `check-menu.ps1`, e le co punteiro onde vai cada tab, cada etiqueta e cada contador, coma `check-groups.ps1`; os menús, cos seus submenús, calcúlaos coma meiga, co ancho das celas que mide no primeiro que abre; sabe que tab se mostra pola prioridade dos fíos lectores. Comproba, co que debuxa cada paso, que Ctrl+Maiús+G abre, debaixo da súa etiqueta e co primeiro elemento marcado, o menú do grupo da tab que se mostra ou, se non está en ningún, o do grupo máis próximo, tamén cando a roda sacou a etiqueta da franxa, que trae antes á vista, e o botón dereito na etiqueta ou no contador dun grupo, no punteiro; que → en *Colour* abre o submenú das cores, e ← e Esc o pechan; que o punteiro do sistema en *Colour* o abre só despois da pausa dos menús de Windows (`SPI_GETMENUSHOWDELAY`), tamén cando o teclado xa marcou *Colour*, ou, se a comprobación non pode levar alí o punteiro, coma a través do Escritorio remoto co seu cliente minimizado, un clic, no momento; que → e ← abren o menú do grupo seguinte e o do anterior, dando a volta, coma nunha barra de menús; que unha cor escollida co teclado ou cun clic, *Rename group*, co campo do nome na etiqueta, que un clic na barra remata sen pechar nada, *Add tab to new group*, que o abre xa, *Collapse group* e *Expand group*, *New tab in group*, tamén nun grupo pregado, *Remove from group*, *Ungroup* e *Add tab to group*, cun clic e con →, fan o que din e debuxan outra vez a barra; que *Close group* pregunta antes, nunha caixa de mensaxe de meiga con *Cancel* escollido, que di cantas tabs ten o grupo, o seu nome, se o ten, e se nunha delas corre unha orde, onde *Cancel* non pecha nada e *OK* pecha as tabs do grupo e os seus programas, e, co grupo con todas as tabs, abre antes unha tab co perfil por defecto fóra del; que, sen grupos, Ctrl+Maiús+G non fai nada; que, mentres nada cambia, non se debuxa nada; e que, ao pechar a xanela, meiga remata co código 0, e tamén o programa da súa tab. As tabs co perfil por defecto cargan o perfil de PowerShell, e a comprobación agarda a que as súas shells deixen de usar o procesador, e, despois de mostrar cada unha, ou de abrir o campo dun nome, a que o seu cursor deixe de pestanexar. Move o punteiro real fóra da xanela, se está enriba, e, para as pausas en *Colour*, lévao alí, se pode; ao rematar, devólveo a onde estaba. Cambia tres veces o tamaño da xanela, e pecha tres veces a caixa de mensaxe de meiga. Desde a 8.3, calcula o menú dunha tab cos atallos á dereita dos seus elementos.
- `check-tabdrag.ps1`, desde a subfase 6.4, comproba o arrastre das tabs pola barra de meiga ([ADR 0047](../adr/0047-o-arrastre-das-tabs.md); ver [Código › ferramentas](ferramentas.md#toolscheck-tabdragps1)). Arranca meiga cun `APPDATA` propio e baleiro, co rexistro dos fotogramas, cun script de PowerShell na primeira tab que oculta o seu cursor, di o seu proceso e despois as teclas que lle chegan, e cun grupo da súa liña de comandos despois dela, azul e sen nome, con dúas tabs, que corren o perfil por defecto. Dálle á xanela unha área cliente de 1000 píxeles de ancho a escala 100 %, abre outras dúas tabs co botón +, publica as mensaxes do rato e das teclas co fío da xanela suspendido, coma `check-groups.ps1` e `check-menu.ps1`, e le co punteiro onde vai cada tab e a etiqueta do grupo; sabe que tab se mostra pola prioridade dos fíos lectores, e a orde das tabs polas que mostran Ctrl+1…5. Comproba, co que debuxa cada paso, que o punteiro ata o limiar de Windows do sitio onde baixou o botón esquerdo nunha tab, en calquera eixe, non move a tab, e un píxel máis aló a tab xa o segue, e só se debuxa onde estaba e onde está; que a seguinte vai ao oco cando a tab a tapa un píxel máis da metade, e só se debuxan as dúas, e o botón que sobe deixa alí a tab; que unha tab fóra dos grupos queda antes dun grupo ata que tapa a metade da súa etiqueta, e un píxel máis aló entra nel, despois da etiqueta, onde a deixa o botón que sobe; que a repetición dun Esc que baixou para o programa antes do arrastre non lle fai nada, e o programa recíbea, e que un Esc novo volta a tab ao seu sitio, e ninguén o recibe, nin mentres se repite, tamén noutro arrastre, nin cando sobe; que unha tab dun grupo arrastrada tres tabs á dereita, alén do final do grupo, sae del; que a perda do rato (`WM_CANCELMODE`) tamén volta a tab ao seu sitio; que, se a xanela se move 40 píxeles mentres o botón espera nunha tab, coma con Win+Maiús+frecha, nada se arrastra ata que o botón sobe; que, mentres se edita o nome da tab arrastrada, que abre Ctrl+Maiús+R, un Esc novo volta a tab, e o campo do nome segue aberto mentres ese Esc se repite; que, nunha xanela de 600 píxeles, onde as tabs non caben, a tab que só toca o lado esquerdo da franxa, co punteiro debaixo da barra, non a despraza, e un píxel máis aló desprázaa un elemento de seguido e outro cada 100 ms, debuxando a barra enteira cada vez, ata o seu principio, e o botón que sobe déixaa a primeira, e que Esc, despois de que a franxa se desprazase soa, volta a tab, e a franxa desprázase outra vez para mostrala, nun fotograma da barra enteira; que, mentres nada cambia, non se debuxa nada; e que, ao pechar a xanela, meiga remata co código 0, e tamén os programas das súas tabs. As tabs co perfil por defecto cargan o perfil de PowerShell, e a comprobación agarda a que as súas shells deixen de usar o procesador, e, despois de mostrar cada unha, a que o seu cursor deixe de pestanexar. Le o limiar do arrastre de Windows, coma meiga, e necesita un polo menos 2 píxeles por debaixo de media tab, e por debaixo da metade da etiqueta dun grupo, coma o de por defecto, o do *runner*: se non, para no paso 3, ou no 4, e dío. Os seus arrastres máis curtos, despois dos do limiar, son o do paso 4, á metade da etiqueta, 18 píxeles a escala 100 %, e un píxel máis, e os de 20 píxeles, ou dun píxel máis aló do limiar, se iso é máis. Desde `0b879ac`, o script da primeira tab agarda ata 10 min por cada paso, coma o de `check-groupdrag.ps1`: antes das primeiras teclas, a comprobación agarda as shells das cinco tabs e percorre a fila, e no *runner* iso leva arredor dun minuto, o que agardaba ata entón. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba; cambia dúas veces o ancho da xanela; e móvea 40 píxeles á dereita, e despois devólvea ao seu sitio.
- `check-groupdrag.ps1`, desde a subfase 6.5, comproba o arrastre cos grupos de tabs pola barra de meiga ([ADR 0048](../adr/0048-o-arrastre-cos-grupos.md); ver [Código › ferramentas](ferramentas.md#toolscheck-groupdragps1)). Arranca meiga coma `check-tabdrag.ps1`: cun `APPDATA` propio e baleiro, co rexistro dos fotogramas, cun script de PowerShell na primeira tab que oculta o seu cursor, di o seu proceso e despois as teclas que lle chegan, e cun grupo da súa liña de comandos despois dela, azul e sen nome, con dúas tabs, que corren o perfil por defecto. Dálle á xanela unha área cliente de 1000 píxeles de ancho a escala 100 %, abre outras dúas tabs co botón +, publica as mensaxes do rato e das teclas co fío da xanela suspendido, e le co punteiro onde vai cada tab, a etiqueta do grupo e o seu contador; sabe que tab se mostra pola prioridade dos fíos lectores, a orde das tabs polas que mostran Ctrl+1…5, e que tabs ten o grupo pregándoo cun clic na súa etiqueta. Comproba, co que debuxa cada paso, que o botón esquerdo que sobe na etiqueta, despois de que o punteiro vaia ata o limiar de Windows do sitio onde baixou, en calquera eixe, e volte alí, prega o grupo, coma un clic; que un píxel máis aló arrastra o grupo, que a fila mostra pregado, só coa etiqueta, debuxando a barra enteira, mentres as outras tabs conservan o seu ancho, e despois só se debuxa onde estaba a etiqueta e onde está, e que o botón que sobe despois da tab seguinte move alí o grupo, despregado; que Esc volta o grupo ao seu sitio, e ninguén o recibe, nin o programa da tab que se mostra, nin mentres se repite, nin o botón que sobe despois na etiqueta, que non prega nada, e que a perda do rato (`WM_CANCELMODE`) tamén o volta; que, se a xanela se move 40 píxeles mentres o botón espera na etiqueta, coma con Win+Maiús+frecha, nada se arrastra, pero o botón que sobe nela prega o grupo; que a tab de despois do grupo entra nel cando o seu lado esquerdo pasa un cuarto do seu ancho cara a el, e debuxa tamén o seu sitio, e que, como última tab da fila, sae del cando o punteiro a quere máis alá do final da fila, coma en Chrome; que a tab que se mostra, nun grupo pregado, sae del, e o grupo segue pregado, só coa súa etiqueta; que a única tab dun grupo arrastra o grupo, coa súa etiqueta, ata o principio da fila; que, despois de que o botón do medio peche a tab de antes da última, as outras conservan o seu ancho mentres o botón esquerdo arrastra o grupo, tamén cando Windows di que o punteiro saíu da xanela, que o di no momento co punteiro real fóra dela, aínda mentres meiga ten o rato, e recupérano cando o punteiro sae da barra, despois de soltalo; que, mentres nada cambia, non se debuxa nada; e que, ao pechar a xanela, meiga remata co código 0, e tamén os programas das súas tabs. As tabs co perfil por defecto cargan o perfil de PowerShell, e a comprobación agarda a que as súas shells deixen de usar o procesador, e, despois de mostrar cada unha, a que o seu cursor deixe de pestanexar. Le o limiar do arrastre de Windows, coma meiga, e necesita un polo menos 3 píxeles por debaixo dun cuarto de tab, coma o de por defecto, o do *runner*, que deixe o punteiro na etiqueta do grupo e na fila das tabs en calquera eixe: se non, para no paso 3, e dío. Na primeira execución deste paso na CI, lanzada a man, a comprobación fallou no paso 5: o script da primeira tab, que agardaba ata 60 s por cada paso, xa rematara, porque antes das primeiras teclas a comprobación abre dúas tabs, agarda as súas shells e percorre a fila varias veces, e no *runner* iso leva máis dun minuto; desde `b4a6732`, agarda ata 10 min, coma o de `check-explorer.ps1`. Move o punteiro real fóra da xanela, se está enriba, e ao rematar devólveo a onde estaba; cambia unha vez o ancho da xanela; e móvea 40 píxeles á dereita, e despois devólvea ao seu sitio.
- `check-session.ps1`, desde a subfase 7.1, comproba o gardado da sesión de meiga en `%LOCALAPPDATA%\meiga\session.toml` ([ADR 0049](../adr/0049-o-gardado-da-sesion.md); ver [Código › ferramentas](ferramentas.md#toolscheck-sessionps1)). Arranca meiga tres veces, co rexistro dos fotogramas, cun `APPDATA` propio, cuxo `config.toml` fai do perfil por defecto, *Proba ñ*, un `cmd` sen a integración da shell, e cun `LOCALAPPDATA` propio, sen `session.toml`; cos grupos da súa liña de comandos, e cun script de PowerShell na primeira tab que di o cartafol da súa shell ou as marcas dunha orde, ou remata co código que lle din. Teclea na xanela coma `check-groupmenu.ps1`; move, maximiza, minimiza e restaura a xanela; e le `session.toml` compartíndoo tamén para substituílo, e compárao enteiro, byte a byte, co texto que ten que escribir meiga, coa xanela onde di Windows que está, e, desde a 7.3, na versión 2, cos puntos por polgada da xanela. Comproba que meiga escribe a sesión 2 s despois de arrancar, e non antes; que o nome dunha tab, cunha comiña e un acento, vai entre comiñas simples, e o cartafol que dá o seu programa, cunha comiña simple, entre dobres, cos seus escapes; que un grupo pregado e a tab activa van no arquivo, e que o fotograma de Ctrl+2, o primeiro evento despois dun gardado, chega no momento, e non despois do intervalo dos fotogramas; que a xanela maximizada garda o seu rectángulo, minimizada segue maximizada, co cartafol que dá mentres unha tab oculta, e restaurada xa non está maximizada; que, mentres a xanela se move un píxel cada 400 ms, meiga escribe a sesión 2 s despois do primeiro movemento, antes de que pare, e despois como moito unha vez cada 2 s; que os eventos que non cambian nada non escriben nada; que, co arquivo aberto sen compartilo para substituílo, unha escritura que falla non mostra nada, deixa o arquivo vello e borra o arquivo propio, e o seguinte cambio escribe; que a xanela que se pecha deixa no momento onde está e todas as tabs, e a última tab, que a pecha, só a xanela; e que a xanela responde 1 a `WM_QUERYENDSESSION`, tamén cunha caixa de mensaxe aberta, e que, sen ela, garda no momento e deixa de gardar; que `WM_ENDSESSION` co fin cancelado volta gardar; e que, co fin en marcha, só responde cando o fío que escribe a sesión, `meiga session`, xa rematou, e non mentres a comprobación o retén suspendido un segundo, tamén co cartafol dunha tab oculta coa xanela minimizada. Mentres se escribía, atopou dous erros de meiga, que arranxaron `b21c130` e `c2d0f58`; e comproba un terceiro, o fotograma do primeiro evento despois dun gardado, que agardaba polo intervalo, e que arranxou `f089dad`. Move o punteiro real fóra da xanela de cada meiga, se está enriba, e ao rematar devólveo a onde estaba ao principio. Na execución manual da rama (49160043129), pasou coas quince liñas `OK:` en 51 s; e na primeira execución do PR (49166722984), tamén, en 51 s.
- `check-restore.ps1`, desde a subfase 7.2, comproba a restauración da sesión de meiga desde `%LOCALAPPDATA%\meiga\session.toml` ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md); ver [Código › ferramentas](ferramentas.md#toolscheck-restoreps1)). Arranca meiga once veces, cun `APPDATA` propio, cuxo `config.toml` fai do perfil por defecto, *Proba ñ*, un script de PowerShell que escribe nun arquivo a súa etiqueta e o cartafol onde arrancou, sen a integración da shell, e cun `LOCALAPPDATA` propio, onde a comprobación escribe antes da maioría dos arranques a sesión que restaura meiga. Publica as teclas e o clic dereito co fío da xanela suspendido, coma `check-session.ps1`, e compara o `session.toml` que garda meiga, byte a byte, co texto que ten que escribir; desde a 7.3, na versión 2, as sesións que escribe a comprobación sen os puntos por polgada da xanela, así que meiga non as escala, e o que garda meiga, cos da xanela. Comproba que, cunha sesión de seis tabs, en tres grupos, un deles pregado, cunha tab dun perfil que xa non está e outra dunha liña de comandos, a xanela abre onde di o arquivo, co nome da tab activa coma título, e só arranca o programa da activa, no seu cartafol; que meiga garda a mesma sesión, co perfil por defecto na tab do perfil que falta; que *Duplicate tab*, no menú dunha tab que agarda, abre a súa copia, que arranca no momento, mentres ela segue agardando; que Ctrl+4, Ctrl+5 e Ctrl+6 arrancan as tabs que mostran, cada unha no seu cartafol; que a xanela se pecha sen preguntar, e o arquivo garda as tabs que nunca arrancaron coma viñeron; que outro meiga, mentres o que restaurou a sesión segue aberto, nin a restaura nin a garda; que un programa e un grupo da liña de comandos van despois das tabs restauradas, coa tab do programa activa; que a xanela que estaba maximizada abre maximizada, e minimizada ou maximizada se o pide o programa que lanza meiga; que unha xanela pegada ao lado esquerdo do monitor de máis á esquerda, coa parte invisíbel do seu marco fóra del, queda alí, e que unha cuxa esquina de arriba á esquerda non cae en ningún monitor, á esquerda de todos, abre na esquina da área de traballo do máis próximo, co seu tamaño; que unha sesión só coa xanela abre alí unha tab do perfil por defecto; e que, con `session = false`, meiga nin restaura a sesión nin escribe enriba dela. Move o punteiro real fóra da xanela do primeiro meiga, se está enriba, e ao rematar devólveo a onde estaba. Na execución manual da rama (49471881457), pasou coas dez liñas `OK:` en 17 s; e na primeira execución do PR (49475792588), tamén, en 19 s. Desde a 8.6, a primeira xanela mide 920 píxeles a escala 100 %, á escala do monitor da súa esquina, para que caiban as seis tabs: ao 175 %, no job [`scale`](#job-scale), a de 900 non as collía; e, desde a 10.1, 960, porque a barra ten tamén a roda dentada da configuración.
- `check-recovery.ps1`, desde a subfase 7.3, comproba a recuperación da sesión de meiga cando non pode restaurar `%LOCALAPPDATA%\meiga\session.toml` ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md); ver [Código › ferramentas](ferramentas.md#toolscheck-recoveryps1)). Arranca meiga doce veces, cun `APPDATA` propio, cuxo `config.toml` fai do perfil por defecto, *Proba ñ*, un `cmd` sen a integración da shell, ou con outro igual cunha clave que meiga non coñece, e cun `LOCALAPPDATA` propio, onde a comprobación escribe antes de cada arranque `session.toml`, ou un cartafol no seu sitio. Le as caixas de mensaxe de meiga, coma `check-profiles.ps1`, e péchaas co seu botón; e compara o `session.toml` que garda meiga, e as súas copias, byte a byte, co que teñen que ter. Comproba que o meiga que colle o arquivo borra os arquivos propios que deixaron ao seu carón meigas que remataron de golpe, e deixa os outros; que un arquivo que non é texto UTF-8 vai a unha copia ao seu carón, `session.broken-<data>-<hora>.toml`, cos seus bytes e a data e a hora do arranque, e que, cando a xanela xa está na pantalla, unha caixa de mensaxe da xanela, co título meiga e un botón, di o problema, coa súa liña e a súa columna, e o nome da copia, e meiga garda a súa sesión nova; que cinco arquivos estragados máis, un baleiro, un de máis de 1 MiB, un que non é TOML, un cun valor mal e un cunha clave que meiga non coñece, van cada un á súa copia, e só quedan as tres máis novas, mentres os arquivos do usuario con nomes coma os delas quedan coma estaban; que un arquivo da versión 3, dun meiga máis novo, queda coma está, tamén ao pecharse a xanela, e a caixa dío; que un cartafol no sitio do arquivo, que meiga non pode ler, e un arquivo estragado que a comprobación ten aberto sen deixar renomealo quedan coma están, e a caixa dío, co erro de Windows, do que só mira o número, porque o seu texto depende da lingua de Windows; que, cun erro tamén en `config.toml`, unha soa caixa di os dous, os da configuración primeiro; que unha sesión da versión 1 se restaura sen caixa, e meiga gárdaa coma versión 2, cos puntos por polgada da xanela; e que unha sesión gardada ao dobre dos puntos por polgada do monitor abre coa mesma esquina e co tamaño que garda a súa área de cliente en píxeles independentes do dispositivo, e unha tab nun cartafol de Linux conserva o seu persoal de Linux. O *runner* vai a 96 puntos por polgada, así que a sesión do último paso vai gardada a 192; e non ten varios monitores, nin WSL: a comprobación non cambia a xanela de monitor, e a tab de Linux só agarda. Non teclea na xanela, nin move o punteiro, nin usa o portapapeis. Na terceira execución manual da rama (49884732054), pasou coas oito liñas `OK:` en 17 s; a segunda (49875737616) fallara no paso 2, porque unha copia nova levaba o nome doutra xa borrada do mesmo segundo, que arranxou `88e2c1c`. E na primeira execución do PR (50001948761), tamén, en 17 s, con cinco copias nun mesmo segundo.
- `check-emoji.ps1`, desde a subfase 8.1, comproba polos píxeles da xanela os emoji en cor, os grafemas e a cor dos subliñados ([ADR 0052](../adr/0052-os-grafemas-e-os-emoji-en-cor.md); ver [Código › ferramentas](ferramentas.md#toolscheck-emojips1)). Arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e cun script de PowerShell 7 no seu terminal, que lle pregunta ao terminal o tamaño da súa área de texto en píxeles, escribe catro filas coñecidas e pon no título a columna e a fila do cursor da súa consola; e le os píxeles que ten a área cliente da xanela, desde o seu contexto de dispositivo (ata o M6, os que pintaba meiga con `PrintWindow`). Comproba que os emoji, un polgar cun ton de pel, unha familia, un corazón e un sinal de aviso con VS16 e unha cara, van en cor, cada un nas súas dúas celas; que os símbolos sen VS16 van na cor do texto, cada un na súa; que o subliñado vai na cor que lle dá o programa (`SGR 58`), ou na do texto, e o riscado na do texto; que o cursor vai na columna onde o ten o ConPTY empaquetado, que mide por grafemas; e que meiga remata co código 0. É a primeira comprobación que le os píxeles da xanela. Desde a 8.3, mira as celas despois das marxes de meiga, co tema por defecto, fraga, de texto e fondo case grises, coma os de antes. Non teclea na xanela, nin move o punteiro, nin usa o portapapeis.
- `check-boxes.ps1`, desde a subfase 8.2, comproba polos píxeles da xanela os caracteres de caixa, os bloques e os de powerline, que meiga debuxa por si mesmo ([ADR 0053](../adr/0053-os-caracteres-de-caixa-debuxados-por-meiga.md); ver [Código › ferramentas](ferramentas.md#toolscheck-boxesps1)). Arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e cun script de PowerShell 7 no seu terminal, que lle pregunta ao terminal o tamaño da súa área de texto en píxeles, oculta o cursor e escribe, branco sobre negro e noutras cores propias, sete filas coñecidas: unha caixa con cruces, unha redondeada e unha dobre, bloques cheos e metades, os tres tons, unha liña grosa e segmentos de powerline; e le os píxeles que ten a área cliente da xanela, desde o seu contexto de dispositivo (ata o M6, os que pintaba meiga con `PrintWindow`), coma `check-emoji.ps1`. Comproba que as liñas finas seguen de cela a cela, tamén polos cruces, e de fila a fila, tamén dentro das esquinas e dos cruces de arriba e de abaixo, e a grosa e as dobres, de cela a cela; que as esquinas redondeadas rematan nas liñas veciñas; que os bloques cheos enchen as súas celas sen fenda, e as metades se xuntan no medio; que os tons son exactamente o 25, o 50 e o 75 % do branco sobre o negro, `0x404040`, `0x808080` e `0xBFBFBF`; que os separadores de powerline xuntan os seus segmentos sen oco; e que meiga remata co código 0. O *runner* vai a 96 puntos por polgada: as celas son de 9 × 19 píxeles, e a liña fina, de 2, así que as liñas non poden ir no medio da cela, e as esquinas redondeadas precisan o límite do seu raio (decisión 8). Desde a 8.3, mira as celas despois das marxes de meiga. Non teclea na xanela, nin move o punteiro, nin usa o portapapeis.
- `check-theme.ps1`, desde a subfase 8.3, comproba polos píxeles da xanela os temas de meiga, os seus menús e as súas descricións emerxentes ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md); ver [Código › ferramentas](ferramentas.md#toolscheck-themeps1)). Arranca meiga cinco veces, unha con cada tema e outra con fraga co seu degradado, cun `APPDATA` propio, co `config.toml` que os escolle na táboa `[appearance]`, cun `LOCALAPPDATA` propio, baleiro antes de cada arranque, e cun programa na súa tab que non escribe nada; e le os píxeles que ten a área cliente da xanela, desde o seu contexto de dispositivo (ata o M6, os que pintaba meiga con `PrintWindow`), coma `check-emoji.ps1`. Comproba, para cada un, que a barra ten a cor da barra do tema; que a marxe da esquerda da grella ten a cor do fondo, ou, co degradado, a da súa fila de píxeles, na primeira debaixo da barra, na do medio e na última; que a tab activa ten a cor do fondo, ou a de arriba do degradado, coa súa esquina de arriba redondeada; que o menú da tab, que abren os clics do botón dereito que publica na xanela, ten a esquina redondeada sobre o que hai debaixo, o bordo, a superficie e o primeiro separador nas cores do tema, e, á dereita de *Rename tab*, o seu atallo, máis tenue ca o seu texto; que a descrición emerxente do botón que abre unha tab sae debaixo da barra, nas cores do tema, mentres o punteiro do sistema está enriba del, e desaparece cando sae; e que meiga remata co código 0. As cores que espera calcúlaas coas mesmas regras ca `theme.rs`. Para a descrición emerxente, pon a xanela por riba das outras, sen activala, e move o punteiro real enriba do botón e despois fóra da xanela, e ao rematar devólveo a onde estaba; sen o punteiro, coma co cliente do Escritorio remoto minimizado, mira o resto, e falla ao final dicíndoo. Non teclea na xanela nin usa o portapapeis.
- `check-config.ps1`, desde a subfase 8.4, comproba que meiga rele `config.toml` cando a súa xanela recupera o foco, e colle no momento o que di ([ADR 0055](../adr/0055-a-configuracion-completa.md); ver [Código › ferramentas](ferramentas.md#toolscheck-configps1)). Arranca meiga unha vez, cun `APPDATA` propio, sen `config.toml` nin o seu cartafol, cun `LOCALAPPDATA` propio e baleiro, e cun script de PowerShell 7 na súa tab, que oculta o cursor e escribe un bloque enteiro na primeira cela, que meiga debuxa enchendo a cela, así que o alto do bloque é o da cela; e le os píxeles que ten a área cliente da xanela, desde o seu contexto de dispositivo (ata o M6, os que pintaba meiga con `PrintWindow`), coma `check-theme.ps1`. Escribe `config.toml` paso a paso, coma un editor, e despois de cada paso publica na xanela `WM_KILLFOCUS` e `WM_SETFOCUS`, coma cando se volta a ela. Comproba que, sen o arquivo, a barra, a marxe e o bloque teñen as cores de fraga; que un tema propio de `[[themes]]`, só co seu fondo e o seu texto, que `[appearance]` escolle antes del e con outras maiúsculas, colle a barra, a marxe e o texto, e `size = 24` fai o bloque o dobre de alto, sen ningunha caixa; que Ctrl+Maiús+Y, que o arquivo lle dá a `new_tab`, abre unha tab; que un arquivo que non é TOML conserva o tema propio, e unha caixa de mensaxe da xanela, co título meiga e un botón, di que meiga ignorou o arquivo e conserva a configuración que tiña, e que o mesmo arquivo, co foco outra vez, non mostra ningunha; que un valor mal, un tema que non está e unha fonte que non está instalada saen na caixa, cada un coa súa liña e a súa columna, co da fonte que usa meiga, e que o resto ten o seu valor por defecto, fraga a 12 puntos; que, sen o arquivo, o foco non mostra ningunha caixa, e Ctrl+Maiús+Coma o crea, co seu cartafol e o exemplo de meiga, carácter a carácter, e o abre nunha xanela nova, e que o exemplo non cambia nada; e que meiga remata co código 0. Pecha só un Bloc de notas que arrancou para ela, tamén se o texto do arquivo non é o exemplo, desde `5de6f9b`; outra xanela que abra o arquivo, déixaa aberta, e dío. Teclea coma `check-shortcuts.ps1`, co fío da xanela suspendido e co estado das teclas, que comparte con el. Non move o punteiro nin usa o portapapeis. Mentres se escribía, atopou que `ShellExecuteExW` pregunta con que programa abrir un arquivo dun tipo sen programa, e agarda pola resposta, e meiga pregúntalle antes a Windows se o tipo o ten, desde `49a6f61`.
- `check-settings.ps1`, desde a subfase 10.1, comproba a páxina de configuración de meiga ([ADR 0066](../adr/0066-a-paxina-de-configuracion.md); ver [Código › ferramentas](ferramentas.md#toolscheck-settingsps1)). Arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, co rexistro dos fotogramas, e cun script de PowerShell 7 na súa tab, que escribe un bloque enteiro na primeira cela e di nun arquivo as teclas que lle chegan. Publica na xanela o rato e as teclas, co fío da xanela suspendido e co estado das teclas, que comparte con el, coma `check-menu.ps1`; mira no rexistro que zonas debuxou cada cambio; le os píxeles que ten a xanela, coma `check-config.ps1`; e compara o `config.toml` enteiro. Comproba que un clic na roda dentada e Ctrl+Coma abren a páxina por riba do terminal, e que eses, e Esc, a pechan; que mentres está aberta non se debuxa nada se non cambia nada, nin o que escribe o programa debaixo dela, que se ve cando se pecha; que o punteiro só debuxa o que acende; que, sen `config.toml`, un clic nun tema colle as súas cores no momento e crea o arquivo, co exemplo de meiga e o tema debaixo da súa liña comentada; que nun arquivo do usuario, coas súas liñas e os seus comentarios, só cambia o valor que se escolle, e o terminal colle o tamaño novo da fonte; que Esc deixa de pedir as teclas dun atallo, e que Ctrl+Maiús+Y se escribe no arquivo e, coa páxina pechada, abre unha tab; que a roda despraza as filas, e que a páxina segue no seu sitio cando a xanela cambia de tamaño; que un clic nunha tab ou no botón do explorador pecha a páxina, e fai o seu; que, mentres outro programa non deixa cambiar o arquivo, un cambio deixa coma estaban o arquivo e as cores, e que despois se pode facer; que ao programa non lle chega ningunha tecla da páxina, nin ao baixar nin ao subir; e que meiga remata co código 0 coa páxina aberta. Saca o punteiro da xanela, se está enriba, e ao rematar devólveo a onde estaba. Non usa o portapapeis.
- `check-mode.ps1`, desde a subfase 10.2, comproba o cambio entre o tema escuro e o claro ([ADR 0067](../adr/0067-o-tema-claro-e-o-modo.md); ver [Código › ferramentas](ferramentas.md#toolscheck-modeps1)). Arranca meiga unha vez, coma `check-settings.ps1`, cun script de PowerShell 7 en cada unha das súas dúas tabs, que lle pregunta polo tema e di nun arquivo todo o que lle chega. Comproba que o botón ◐ e Ctrl+Maiús+L cambian o tema nun só fotograma, nos píxeles da barra, da grella e do texto, que no tema claro se le, e que en `config.toml` só cambian o modo; que o programa de cada tab, tamén o da oculta, recibe cada cambio unha vez, e ningunha tecla; que co modo `system` a xanela ten o das aplicacións de Windows; que, mentres outro programa non deixa cambiar o arquivo, un clic abre unha caixa de mensaxe que o di, e nada cambia; e que meiga remata co código 0. Só en GitHub Actions, onde `GITHUB_ACTIONS` é `true`, cambia ese modo de Windows, no rexistro, avisa coma a aplicación de configuración, mira que a xanela o segue nos dous sentidos, e devólveo; nun equipo dunha persoa non o toca, e dío. Saca o punteiro da xanela, se está enriba, e ao rematar devólveo a onde estaba. Non usa o portapapeis.
- `check-spinner.ps1`, desde a subfase 10.3, comproba o anel que xira nas tabs nas que algo traballa ([ADR 0068](../adr/0068-o-anel-das-tabs-que-traballan.md); ver [Código › ferramentas](ferramentas.md#toolscheck-spinnerps1)). Arranca meiga unha vez, co rexistro dos fotogramas, con PowerShell 7 na primeira tab, coa integración da shell, e un script na segunda, do que ningunha shell di nada. Comproba que no *prompt*, ou cunha orde que remata ao momento, a barra non debuxa nada; que unha orde que tarda ten un anel diante do título da súa tab, medio segundo despois de que empece, e que cada paso da súa volta só debuxa o anel, un cada 80 ms como moito, e nos píxeles da xanela é un anel, e xira; que un programa que non di nada non ten ningún, e que o ten mentres di que traballa (OSC 9;4 e 7501); que o dunha tab oculta xira tamén, e debúxase só el; que coa xanela minimizada non se debuxa nada; que con `spinner = false` no `config.toml` o anel marcha cando a xanela recupera o foco, e con `true` xira outra vez; e que a xanela se pecha sen preguntar e meiga remata co código 0. Mira tamén que o historial de PSReadLine queda coma estaba. Saca o punteiro da xanela, se está enriba, e ao rematar devólveo a onde estaba. Non usa o portapapeis.
- `check-verticaltabs.ps1`, desde a subfase 10.4, comproba as tabs nunha columna á esquerda da xanela ([ADR 0069](../adr/0069-as-tabs-en-vertical.md); ver [Código › ferramentas](ferramentas.md#toolscheck-verticaltabsps1)). Arranca meiga unha vez, co rexistro dos fotogramas, cun `config.toml` que pon as tabs na columna, e cun script de PowerShell 7 en cada tab, que di nun arquivo o que fai e cantas columnas de celas ve. Comproba que a columna, da cor da barra, e o terminal están onde teñen que estar, e que nada se debuxa mentres non cambia nada; que o botón + abre cada tab debaixo da última, e que o punteiro e un clic dan na tab que se ve; que unha tab arrastrada queda no sitio da seguinte; que no bordo da columna o punteiro é unha frecha dobre, e que, arrastrado, cambia o ancho da columna e o do terminal, e escríbeo en `config.toml` cando sobe o botón, e que Esc o deixa coma estaba; que a páxina de configuración lle dá a cada tab unha segunda liña, co seu cartafol, e leva as tabs á barra e outra vez á columna; que a roda e o botón de arriba desprazan as tabs que non caben; que cada cambio só debuxa o que cambia; e que meiga remata co código 0. Saca o punteiro da xanela, se está enriba, e ao rematar devólveo a onde estaba. Non usa o portapapeis.
- `check-links.ps1`, desde a subfase 8.5, comproba as ligazóns da saída de meiga, as de OSC 8, e a dona da xanela da consola dos seus programas ([ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md); ver [Código › ferramentas](ferramentas.md#toolscheck-linksps1)). Arranca meiga unha vez, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e cun script de PowerShell 7 na súa tab, que lle pregunta ao terminal o tamaño da súa zona de texto en píxeles, escribe nun rexistro a dona da xanela da súa consola, escribe cinco ligazóns, a `note.txt`, a `run.cmd` e a `run`, que non está, dun cartafol da comprobación, a `ms-settings:display` e a unha páxina web, en maxenta, ao carón do mesmo texto sen ligazón, e le a súa entrada coma a envía un terminal, co rato en SGR. Publica na xanela os clics, co Ctrl no seu `wParam`, e o Q, co fío da xanela suspendido, coma `check-mouse.ps1`; le as caixas de mensaxe de meiga, de calquera dos seus fíos, e preme os seus botóns; e le os píxeles que ten a área cliente da xanela, desde o seu contexto de dispositivo (ata o M6, os que pintaba meiga con `PrintWindow`), coma `check-config.ps1`. Comproba que a xanela da consola ten coma dona a de meiga, co ConPTY de meiga; que o Ctrl+clic na ligazón a `note.txt` o abre, nunha xanela nova, e que o programa non recibe nin a presión nin a soltura dese clic, pero si os clics de fóra da ligazón, con Ctrl e sen el; que o da ligazón a `run`, ao carón de `run.cmd`, non pregunta nin executa nada, e unha caixa di que meiga non o puido abrir; que o da ligazón a `run.cmd` pregunta antes, coa súa ruta, e *Cancel* non o executa, e *OK* si; que o da ligazón a `ms-settings:display` non a abre, e unha caixa di que meiga só abre páxinas web e arquivos; que a ligazón á páxina web ten un subliñado de puntos, e o mesmo texto sen ela, ningún; que, co punteiro do sistema enriba, coa xanela por riba das outras, sen activala, o subliñado é liso e sae a descrición emerxente, e que, cando o punteiro sae da xanela, o subliñado volta ser de puntos e a descrición desaparece; que, cando o programa remata deixando aberta unha ligazón a `tail.txt`, o Ctrl+clic na liña do fin non abre nada en 3 s, e o da ligazón, `tail.txt`; e que meiga remata co código 0. Pecha só o Bloc de notas que arrancou para ela; outra xanela que abra un arquivo, déixaa aberta, e dío. Necesita o ConPTY de meiga, que `package.ps1` deixa ao lado de `meiga.exe`: sen el, para ao principio, porque coa consola de Windows a pregunta do tamaño non chega a meiga e a xanela da consola non pode ter dona. Sen o punteiro do sistema, coma co cliente do Escritorio remoto minimizado, mira o resto e falla ao final, e dío; no *runner*, ten o punteiro. Non usa o portapapeis. Con este paso, o límite do job pasou de 30 a 40 minutos (ver [Job `windows`](#job-windows)).
- `check-away.ps1`, desde a subfase 8.6, comproba que meiga non debuxa nada mentres o usuario non pode ver a súa xanela, aínda que non estea minimizada ([ADR 0057](../adr/0057-a-robustez-do-contorno.md); ver [Código › ferramentas](ferramentas.md#toolscheck-awayps1)). Arranca meiga unha vez, co rexistro dos fotogramas, cun `APPDATA` e un `LOCALAPPDATA` propios e baleiros, e con 10 tabs: a primeira, cun script de PowerShell que escribe a hora cada 100 ms e borra a pantalla con outro fondo cando llo pide a comprobación; e as outras nove, nun grupo. Unha xanela oculta da comprobación, nun fío propio, apunta os avisos da sesión e o *cloak* da xanela de meiga, e, desde o M6, canto mide o rexistro dos fotogramas cada 10 ms. Comproba que, noutro escritorio virtual, ao que leva Win+Ctrl+D, coa sesión bloqueada con `LockWorkStation` e coa sesión desconectada con `tsdiscon`, que o *runner* volta conectar en medio segundo, desbloqueada, meiga segue respondendo e non debuxa nin fotogramas nin composicións, desde un segundo despois do cambio, ou, coa sesión desconectada, na segunda metade dese medio segundo: Windows avisa por separado a meiga e á comprobación, e cos 100 ms que lle daba ata o M6 fallou dúas veces na CI sen culpa de meiga; e que, cando a xanela se ve outra vez, compón unha vez a xanela enteira, co fondo co que o script borrou a pantalla mentres, que le nun píxel da xanela, píntaa enteira e volta debuxar. Envía os atallos coma teclas do teclado, coa xanela de meiga en primeiro plano. É a última das comprobacións con xanela, coma di o comentario, porque bloquea e desconecta a sesión. Ao final, remata meiga e os programas das súas tabs; e, se algo falla coa sesión bloqueada, desconéctaa, para que o *runner* a volte conectar desbloqueada e o que corre despois non falle (`7b72773`). Fóra de GitHub Actions, só proba o escritorio virtual. Corre tamén nos jobs [`windows-10`](#job-windows-10) e [`scale`](#job-scale).
- `measure-startup.ps1` arranca meiga 4 veces e mide o tempo ata o primeiro fotograma, que desde a subfase 1.6 inclúe lanzar a shell por defecto e, desde a 2.5, buscar a configuración e atopar os perfís, para lanzar o perfil por defecto (ver [Código › medición](perf.md#toolsperfmeasure-startupps1)); desde o mantemento M3, a sesión da primeira tab empeza antes do primeiro fotograma, pero o fotograma xa non agarda a que o seu escritor cargue o ConPTY e cree a pseudoconsola e a shell ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisións 5 e 7). E `measure-frames.ps1` mide 3 s de cada tipo de fotograma: parciais, completos, completos de texto e, desde a 8.3, completos de texto sobre o degradado dun tema (ver [Código › medición](perf.md#toolsperfmeasure-framesps1)). Só comproban que os scripts seguen funcionando: igual que co arnés de medición, os números dunha máquina compartida non se comparan con nada. Desde o M2, despois de pechar a xanela, `measure-startup.ps1` agarda ata 20 s, e non 10, a que remate meiga: a xanela péchase mentres arranca a shell da primeira tab, e meiga agarda pola súa sesión, que, se a shell aínda se está a conectar á súa consola, queda bloqueada ata que o seu fío escritor a remata, 10 s despois ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). Desde a 7.2, `measure-startup.ps1` borra antes de cada arranque a sesión que gardou o anterior, que meiga restauraría: todos empezan coma o primeiro, sen sesión.
- *Check the start-up measurement with a restored session*, desde a subfase 7.2, corre `measure-startup.ps1` dúas veces, con `-Runs 5 -Warmup 1` e `-Session`, sobre as dúas sesións de `tools/perf/sessions/` (ver [Código › medición](perf.md#toolsperfsessions)): `1-tab.toml`, cunha tab, coa etiqueta `restore-1`, e `30-tabs.toml`, con trinta, en tres grupos, coa etiqueta `restore-30`, desde a 7.3 na versión 2, sen os puntos por polgada da xanela, así que meiga non a escala ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md), decisión 6). O script copia a sesión no `LOCALAPPDATA` de meiga antes de cada arranque, e meiga restáuraa: a xanela onde di, e as súas tabs, que agardan a mostrarse para arrancar, menos a activa ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md), decisións 6 e 10). Coma di o comentario, mostra as dúas medianas, e non xulga nada, coma a medición do arranque de antes. `run: |` executa as dúas liñas no mesmo paso, unha despois da outra: se a primeira falla, o paso falla sen executar a segunda.
- *Check the scanner measurement*, desde a subfase 4.1, corre o *benchmark* do escáner de `meiga-core`, `benches/scanner.rs` ([ADR 0032](../adr/0032-o-escaner-osc.md), decisión 6; ver [Código › meiga-core › `benches/scanner.rs`](meiga-core.md#cratesmeiga-corebenchesscannerrs) e [`scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)). O escáner le na saída dos programas o que di a shell, OSC 7, 9;9 e 133, antes ca o analizador do terminal; o *benchmark* mide o que custa fronte ao terminal (`Terminal::feed`), que o inclúe, coa mesma saída, rolda a rolda: en cada rolda, le cada saída cun escáner novo, e despois cun terminal novo, do tamaño da saída: 120 × 30 nas que fai el, e o gravado nas gravacións; e bloque a bloque, coma o fío lector dunha tab: copia cada bloque nun búfer, coma o escribe ReadFile, e mide o escáner ou o terminal nel, mentres está na caché. As saídas son cinco que fai el, seis desde a 8.7, de 4 MiB cada unha, en bloques de 64 KiB, coma os que le meiga do ConPTY: `colours`, texto cunha cor en cada carácter; `brackets`, texto cheo de `]`; `text`, texto sen secuencias; `marks`, un *prompt* coas marcas de OSC 133 e OSC 9;9 cada 20 filas; `links`, filas con ligazóns (OSC 8); e, desde a 8.7, `copy`, unha copia con OSC 52 de 3 MiB de texto, en base64, que a saída non remata. E despois, as catro gravacións das probas de `meiga-core`, que leva dentro, unha delas de pwsh, cun *prompt* que escribe OSC 133 e 9;9. Despois dunha rolda que non conta, mostra no rexistro do paso unha táboa, cunha fila por saída: os bytes, os bloques, cantas cousas atopou o escáner, a mediana dos tempos do escáner e do terminal en 11 roldas, en milisegundos, e a parte do escáner no tempo do terminal, en %: a mediana e, entre parénteses, a máis baixa e a máis alta. Desde a 8.7, coma di agora o comentario, mide tamén o que le o parser de cada lectura, o `Intake`, que o terminal tamén inclúe ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 7; ver [Código › meiga-core › `term/limit.rs`](meiga-core.md#cratesmeiga-coresrctermlimitrs)): cada rolda le cada saída tamén cun `Intake` novo, despois do escáner e antes do terminal, bloque a bloque coma eles; `copy` é a saída que o `Intake` le enteira, buscando o final da súa OSC; e a táboa leva tamén a mediana dos tempos do `Intake`, e a súa parte no tempo do terminal, coa do escáner. O ADR 0058 di o que mediu: o 0,11–0,16 % do tempo do terminal, e o 1 % con `copy`. Coma di o comentario, mostra os números, e non xulga nada, coma as medicións de enriba: o comentario do *benchmark* di que o escáner ten que quedar por debaixo do 1 %, pero o paso só falla se o *benchmark* non compila ou non pode ler as súas gravacións. `cargo bench` compila co perfil `bench`, que herda o de *release*, coas súas optimizacións, e corre o *benchmark* no cartafol de `meiga-core` (unha gravación que se lle dea cunha ruta relativa, búscaa desde o do *workspace*; a CI non lle dá ningunha). `-p meiga-core --bench scanner` escolle só ese *benchmark*; e `--locked`, coma nas comprobacións, fai fallar o paso se o `Cargo.lock` non está ao día. O *benchmark* non usa o arnés das probas, que para os *benchmarks* necesita Rust *nightly* (`harness = false`, no `Cargo.toml` de `meiga-core`), e ignora o `--bench` que lle pasa Cargo. O paso *Test* non o compila, porque `cargo test` non compila os *benchmarks*; Clippy, con `--all-targets`, si o revisa.
- *Check the session measurement*, desde a subfase 7.1, corre o *benchmark* do gardado da sesión de `meiga-core`, `benches/saved.rs` ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 14; ver [Código › meiga-core › `benches/saved.rs`](meiga-core.md#cratesmeiga-corebenchessavedrs) e [`saved.rs`](meiga-core.md#cratesmeiga-coresrcsavedrs)): o que custa gardar a sesión no fío da xanela, con 1 tab e con 30, e lela. Fai as dúas sesións, inventadas, coma a xanela de quen programa: a primeira tab corre un programa da liña de comandos de meiga, fóra dos grupos, e as outras, perfís, en grupos de 6, que alternan un nome e ningún, con cartafoles de Windows e de Linux, estes, desde a 7.3, co persoal de Linux, algúns con comiñas, que o texto escapa, e algúns nomes; e a xanela garda, desde a 7.3, os seus puntos por polgada, coma no formato da versión 2 ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md), decisións 4, 5 e 6). De cada unha mide o texto (`Session::to_toml`); o texto igual ca o último, coa comparación; o texto doutro, coa súa copia, a que recibe o fío do gardado; e a lectura do arquivo (`saved::parse`), que meiga fai ao arrancar desde a 7.2. Cada rolda fai o que mide 1 000 veces; despois dunha rolda que non conta, mostra no rexistro do paso, para cada sesión, os seus bytes e unha táboa, coa mediana do que custa unha vez en 21 roldas, en microsegundos, e a máis baixa e a máis alta. Coma di o comentario, mostra os números e non xulga nada, coma o do escáner (ADR 0049, decisión 14): o paso só falla se o *benchmark* non compila, ou se o texto dunha sesión non se le coma esa sesión, e entón sae co código 1. Coma os outros, non usa o arnés das probas (`harness = false`, no `Cargo.toml` de `meiga-core`), e `--locked` fai fallar o paso se o `Cargo.lock` non está ao día.
- *Check the listing measurement*, desde a subfase 5.1, corre o *benchmark* da lectura dos cartafoles de `meiga-win`, `benches/listing.rs` ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md), decisión 1; ver [Código › meiga-win › `benches/listing.rs`](meiga-win.md#cratesmeiga-winbencheslistingrs) e [`folders.rs`](meiga-win.md#cratesmeiga-winsrcfoldersrs)). Fai un cartafol de 5 000 entradas no cartafol temporal do *runner*, e le el e `System32`, o cartafol do sistema, de nove maneiras: con `std::fs::read_dir`; con `FindFirstFileExW`, sen e con `FIND_FIRST_EX_LARGE_FETCH`; con `GetFileInformationByHandleEx`, en bloques de 4, 16, 32 e 64 KiB; e coma o explorador de meiga, con `folders::read`, que tamén as ordena, e con `folders::spawn`, no seu fío, desde a petición ata a listaxe ordenada e o fin do fío: a porta da subfase, menos de 50 ms con 5 000 entradas. Despois dunha rolda que non conta, mostra no rexistro do paso, para cada cartafol, a mediana de cada maneira en 21 roldas, en milisegundos, e a máis baixa e a máis alta; e ao final, a porta fronte ao orzamento. Desde a 5.7, xúlgaa, coma di agora o comentario ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 7): se pasa dos 50 ms, o *benchmark* di `The gate of subphase 5.1 is over its budget.`; e se o explorador non atopa as 5 000 entradas, porque unha lectura que falla é rápida, `The folder of the gate has … entries instead of 5000.`. Nos dous casos remata co código 1, e `cargo bench`, e con el o paso, fallan. Ata a 5.7, o comentario dicía que mostraba os números e non xulgaba nada, e o paso só fallaba se o *benchmark* non compilaba ou non podía facer o seu cartafol. O *runner* non ten WSL, coma di tamén o comentario: o *benchmark* dío, `No distribution of WSL: the reading through 9P is left out.`, e a lectura por 9P, co seu orzamento, queda fóra. `-p meiga-win --bench listing` escolle só ese *benchmark*, e `--locked`, coma nas comprobacións, fai fallar o paso se o `Cargo.lock` non está ao día. Coma o do escáner, non usa o arnés das probas (`harness = false`, no `Cargo.toml` de `meiga-win`), ignora o `--bench` que lle pasa Cargo, e o paso *Test* non o compila; Clippy, con `--all-targets`, si.
- *Check the filter measurement*, desde a subfase 5.3, corre o *benchmark* do filtro do explorador de `meiga-core`, `benches/filter.rs` ([ADR 0039](../adr/0039-o-filtro-do-explorador.md), decisión 10; ver [Código › meiga-core › `benches/filter.rs`](meiga-core.md#cratesmeiga-corebenchesfilterrs) e [`search/mod.rs`](meiga-core.md#cratesmeiga-coresrcsearchmodrs)), despois do da listaxe: coma di o comentario, o que custa filtrar un cartafol de 5 000 entradas, tecla a tecla. Filtra tecla a tecla, coma o panel, as entradas dun cartafol de 5 000 que fai el, cos nomes do *benchmark* da listaxe, e as de `System32`: oito escrituras, cada tecla un cambio do filtro do explorador, que puntúa e ordena todos os nomes e selecciona o mellor, e despois onde van as súas letras nas 60 primeiras entradas. Despois dunha rolda que non conta, mostra no rexistro do paso, para cada cartafol e cada escritura, a mediana da súa tecla máis lenta en 21 roldas, en milisegundos, e o tempo máis baixo e o máis alto desa tecla, e cantas entradas deixa a última tecla; e ao final, a porta da subfase, a tecla máis lenta do cartafol que fai el, fronte aos 16 ms. Desde a 5.7, xúlgaa, coma di agora o comentario: se pasa deles, o *benchmark* di `The gate of subphase 5.3 is over its budget.` e remata co código 1, e o paso falla (ADR 0043, decisión 7). Ata a 5.7, o comentario dicía que mostraba os números e non xulgaba nada, e o paso só fallaba se o *benchmark* non compilaba. `-p meiga-core --bench filter` escolle só ese *benchmark*, e `--locked`, coma nas comprobacións, fai fallar o paso se o `Cargo.lock` non está ao día. Coma os outros dous, non usa o arnés das probas (`harness = false`, no `Cargo.toml` de `meiga-core`), ignora o `--bench` que lle pasa Cargo, e o paso *Test* non o compila; Clippy, con `--all-targets`, si.
- *Check the search measurement*, desde a subfase 5.4, corre o *benchmark* da busca debaixo dun cartafol do explorador de `meiga-win`, `benches/search.rs` ([ADR 0040](../adr/0040-a-busca-recursiva-do-explorador.md), decisión 15; ver [Código › meiga-win › `benches/search.rs`](meiga-win.md#cratesmeiga-winbenchessearchrs) e [`walk.rs`](meiga-win.md#cratesmeiga-winsrcwalkrs)), despois do do filtro: coma di o comentario, o que custa buscar debaixo dun cartafol de doce repositorios que fai, ata as primeiras entradas que atopa e ata o final. Fai no cartafol temporal do *runner* un cartafol coma un `source\repos`, con doce repositorios, cada un coas súas fontes ata cinco cartafoles de fondo, e cos cartafoles que salta a busca, `.git` e `target` ou `node_modules`; e bórrao ao final. Busca nel catro nomes coma o explorador, nun fío propio, que percorre os cartafoles de debaixo sen os ocultos nin os que salta meiga, e filtra o que percorre: `readme`, que teñen unhas poucas entradas preto do cartafol; `mod.rs`, que teñen moitas, fondo; `explorer`, que só ten un cartafol, fondo; e `zqzq`, que non ten ningunha, e percorre todo. Mide cada un de tres xeitos, desde a tecla ata as primeiras entradas atopadas e ata o final da busca: pegado dunha vez, o peor caso para un nome que só hai fondo, que o percorrido en anchura atopa ao final; outra vez, co percorrido feito, que só filtra o que gardou; e tecleado, unha tecla cada 100 ms, coma no panel, onde o percorrido empeza coa primeira letra: das teclas que atopan algunha entrada, a espera máis longa despois dunha delas, ata as súas primeiras entradas ou, se a tecla seguinte chegou antes delas, ata as primeiras dunha tecla posterior, que tamén son súas, salvo que a súa busca rematase sen ningunha; e a da última. Despois dunha rolda que non conta, mostra no rexistro do paso, para cada xeito e cada nome, cantas entradas casan e a mediana en 11 roldas, en milisegundos, coa máis baixa e a máis alta; e ao final, a porta da subfase, as primeiras entradas máis lentas dun nome que teñen algunhas, tecleado e pegado, fronte aos 100 ms, que só mide de verdade un `source\repos`, en local: o cartafol que fai o *benchmark* fai o mesmo traballo en menos. En local, tecleado, a tecla máis lenta dá as súas primeiras entradas moi por debaixo dos 100 ms, tamén nun `source\repos` grande; e un nome pegado dunha vez que só ten un cartafol fondo achégase a eles. Desde a 5.7, xulga a porta, coma di agora o comentario: se as primeiras entradas máis lentas do cartafol que fai, tecleado ou pegado, pasan dos 100 ms, o *benchmark* di `The gate of subphase 5.4 is over its budget.`; e se non atopa ningunha, aínda que os seus nomes están no cartafol, `The search found no entries below the folder that it made up.`. Nos dous casos remata co código 1, e o paso falla (ADR 0043, decisión 7). Ata a 5.7, o comentario dicía que mostraba os números e non xulgaba nada, e o paso só fallaba se o *benchmark* non compilaba ou non podía facer o seu cartafol. O *runner* non ten WSL, coma di tamén o comentario: o *benchmark* dío, e a busca por 9P, co seu orzamento, queda fóra. `-p meiga-win --bench search` escolle só ese *benchmark*, e `--locked`, coma nas comprobacións, fai fallar o paso se o `Cargo.lock` non está ao día. Coma os outros tres, non usa o arnés das probas (`harness = false`, no `Cargo.toml` de `meiga-win`), ignora o `--bench` que lle pasa Cargo, e o paso *Test* non o compila; Clippy, con `--all-targets`, si.

#### Subir o artefacto

```yaml
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          path: dist/*.zip
          archive: false
          if-no-files-found: error
          retention-days: 30
```

- Sobe o `.zip` como **artefacto** da execución, que se pode descargar desde a web.
- `archive: false`: sóbeo tal cal. Por defecto, a action metería os arquivos noutro zip, e descargariamos un zip dentro doutro. Con esta opción só se pode subir un arquivo, e o artefacto leva o seu nome.
- `if-no-files-found: error`: se non hai ningún zip, o paso falla, en vez de mostrar só un aviso.
- `retention-days: 30`: os artefactos bórranse aos 30 días.

### Job `windows-10`

```yaml
  windows-10:
    name: Windows 10 (Windows Server 2022)
    # The DWM and the ConPTY of Windows 10, whose build 20348 the runners of
    # Windows Server 2022 have (subphase 8.6): the top border of the window,
    # which meiga draws there with the frame of DWM, what it draws while the
    # window cannot be seen, and the sessions of the ConPTY of Windows, which
    # does not write ESC [ ? 9001 h. Without the package, meiga runs with the
    # ConPTY of Windows.
    if: github.event_name != 'schedule'
    runs-on: windows-2022
    timeout-minutes: 30
    defaults:
      run:
        shell: pwsh
```

- Desde a subfase 8.6 ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisións 7, 9 e 10). Coma di o comentario, mira o DWM e o ConPTY de Windows 10, os dos *runners* de Windows Server 2022, a compilación 20348 ([Tecnoloxías › A robustez do contorno](../tecnoloxias.md#93-a-robustez-do-contorno)): a liña de arriba da xanela, que meiga debuxa alí co marco de DWM; o que debuxa mentres a xanela non se ve; e as sesións do ConPTY de Windows, que non escribe `ESC [ ? 9001 h`. meiga trata esa compilación coma Windows 10, porque é anterior á 22000 ([Código › meiga-win › `dwm.rs`](meiga-win.md#cratesmeiga-winsrcdwmrs)). E corre co ConPTY de Windows: este job non empaqueta, e o ConPTY de meiga non está ao lado de `meiga.exe`.
- `windows-10` é o identificador interno do job, e `name`, o nome visíbel. **As regras da rama `main` esixen o check por este nome desde a 8.6**, coma os tres de antes e o do 175 % (decisión 10, decidido contigo, no terceiro formulario): se cambia, hai que actualizar as regras.
- `runs-on: windows-2022`: a imaxe dos *runners* con Windows Server 2022, a de antes da 2025, cunha versión exacta, coma no job `windows` (ver [Tecnoloxías › Imaxes dos runners](../tecnoloxias.md#imaxes-dos-runners)).
- `if`, `timeout-minutes: 30` e `defaults`, coma no job `coverage`: non corre nas execucións programadas, cancélase aos 30 minutos, e os pasos `run` usan PowerShell 7.

#### O código, Rust e a caché de Windows 10

```yaml
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Install the Rust toolchain from rust-toolchain.toml
        run: |
          rustup toolchain install
          rustc --version

      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          cache-bin: "false"
          save-if: ${{ github.ref == 'refs/heads/main' }}
```

- O código descárgase coma no job `windows` ([Descargar o código](#descargar-o-código)), sen gardar o *token*.
- Rust, a versión de `rust-toolchain.toml`, coma alí ([Instalar Rust](#instalar-rust)), e `rustc --version` escribe a versión no rexistro, sen `cargo --version`, coma no job `coverage`. Sen `cargo-about`: este job non empaqueta.
- A caché, coas mesmas opcións ca no job `windows` ([Caché](#caché)), gardada só desde `main`. A súa clave leva o identificador do job, `windows-10`, e as versións de Rust da imaxe de Windows Server 2022, así que é distinta da dos outros jobs.

#### As sesións do ConPTY de Windows

```yaml
      - name: Download the ConPTY for the tests
        run: ./tools/fetch-conpty.ps1

      - name: Test the sessions of the ConPTY
        run: cargo test -p meiga-win --test conpty --locked
```

- **O ConPTY de meiga**, coma no job `coverage`: as probas de `tests/conpty.rs` lanzan programas nel, e sen el fallan ([`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1)). Queda en `target\conpty\`, e non ao lado de `meiga.exe`.
- **`cargo test -p meiga-win --test conpty`**: só as probas das sesións, `tests/conpty.rs` de `meiga-win` ([Código › meiga-win › `tests/conpty.rs`](meiga-win.md#cratesmeiga-wintestsconptyrs)), e non as do *workspace*, que corren no job `windows`. Moitas lanzan programas no ConPTY de meiga, e outras, desde a 8.6, no de Windows: `a_session_of_the_conpty_of_windows_ends_soon_after_it_is_closed` mide que o peche dunha sesión do ConPTY de Windows remata en menos de 500 ms, sen agardar 1 s por `ESC [ ? 9001 h`, que o de Windows 10 non escribe (decisión 9). En Windows Server 2025, co ConPTY de Windows 11, que si a escribe, corre no job `windows`.

#### Compilar sen o ConPTY de meiga, e as dúas comprobacións

```yaml
      - name: Build
        run: cargo build --release --locked

      - name: Check the title bar
        run: ./tools/check-titlebar.ps1

      - name: Check that nothing is drawn while the window cannot be seen
        run: ./tools/check-away.ps1
```

- **Compila** meiga en *release*, sen o paquete de `package.ps1`: o ConPTY de meiga non queda ao lado de `target\release\meiga.exe`, e meiga usa o de Windows, coma di o comentario do job. Desde a 9.3, tampouco leva o perfil que lle fai `package.ps1` ao que se distribúe: este job proba o de `cargo build --release` ([Empaquetar e comprobar o executábel](#empaquetar-e-comprobar-o-executábel)). As consolas das tabs son `conhost.exe`.
- **[`check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)**, coma no job `windows`, co DWM de Windows 10: restaurada, activa e inactiva, a primeira fila da xanela ten que ser o bordo que debuxa DWM sobre o marco que meiga estende dentro da xanela, e non a barra nin o negro que escribe meiga (decisión 7); e, co Explorador suspendido, a xanela ten que maximizarse en menos de 4 s, onde o propio Windows Server 2022 agarda uns 2 s (decisión 8).
- **[`check-away.ps1`](ferramentas.md#toolscheck-awayps1)**, os seus tres casos, co ConPTY de Windows.
- Na terceira execución manual da rama (52524995176), o job pasou: o bordo foi `FFFFFF` coa xanela activa e `AAAAAA` inactiva; o paso 15 de `check-titlebar.ps1` maximizou a xanela en 2019 ms; e `check-away.ps1` deu as súas catro liñas `OK:`, coa sesión desconectada 378 ms.

### Job `scale`

```yaml
  scale:
    name: Checks with a window at 175 % (Windows)
    # The checks with a window of the first job, at the largest scale that
    # Windows allows on a screen of 1920 × 1080, 175 % (subphase 8.6): the
    # runners have one of 1024 × 768, at 100 %. Each check runs in a process
    # of its own, and the step goes on after one that fails, to show all the
    # ones that fail.
    if: github.event_name != 'schedule'
    runs-on: windows-2025
    timeout-minutes: 45
    defaults:
      run:
        shell: pwsh
```

- Desde a subfase 8.6 ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 10). Coma di o comentario, as comprobacións con xanela do primeiro job, á escala máis grande que deixa Windows nunha pantalla de 1920 × 1080, o 175 %: a dos *runners* é de 1024 × 768, ao 100 %, a única escala que Windows deixa a esa resolución ([Tecnoloxías › A robustez do contorno](../tecnoloxias.md#93-a-robustez-do-contorno)). Unha sonda da subfase pasounas ao 175 %, e fallou `check-restore.ps1`; por iso un job permanente, e non unha sonda unha vez, para que nada volte romper a esa escala. O 200 %, que os *runners* non permiten, próbase a man, cunha conexión de Escritorio remoto ao 200 %.
- `scale` é o identificador interno do job, e `name`, o nome visíbel. **As regras da rama `main` esixen o check por este nome desde a 8.6**, coma o de [Windows 10](#job-windows-10) e os tres de antes (decidido contigo, no terceiro formulario).
- `runs-on: windows-2025`, coma o job `windows`, noutra máquina, en paralelo con el; `timeout-minutes: 45`, o límite; e `if` e `defaults`, coma alí.

#### Compilar, co ConPTY ao lado de `meiga.exe`

```yaml
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Install the Rust toolchain from rust-toolchain.toml
        run: |
          rustup toolchain install
          rustc --version

      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          cache-bin: "false"
          save-if: ${{ github.ref == 'refs/heads/main' }}

      - name: Build, with the ConPTY next to meiga.exe
        run: |
          cargo build --release --locked
          if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
          ./tools/fetch-conpty.ps1 -Destination (Resolve-Path target/release).Path
```

- **O código, Rust e a caché**, coma no job de Windows 10 (ver [O código, Rust e a caché de Windows 10](#o-código-rust-e-a-caché-de-windows-10)), cunha caché propia, a do identificador `scale`.
- **Compila** meiga en *release*, sen o paquete nin `cargo-about` e, desde a 9.3, sen o perfil do que se distribúe, que xa proba o job `windows`: así, as comprobacións con xanela corren tamén co meiga de `cargo build --release` ([ADR 0061](../adr/0061-a-compilacion-optimizada.md), decisión 6). Só necesitan `meiga.exe` e o ConPTY de meiga ao seu lado, coma no job `windows`, onde o deixa `package.ps1`. Eiquí déixao [`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1), que o descarga, o comproba e o copia no cartafol de `meiga.exe` (`-Destination`), coa súa ruta enteira (`Resolve-Path`). `if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }`, coma no informe da cobertura ([O informe](#o-informe)): se a compilación falla, o paso falla con ela, e non segue.

#### A pantalla a 1920 × 1080 e ao 175 %

```yaml
      - name: Put the screen at 1920 × 1080 and 175 %
        run: ./tools/set-display.ps1 -Width 1920 -Height 1080 -Percent 175
```

[`set-display.ps1`](ferramentas.md#toolsset-displayps1) pon a pantalla principal, a única do *runner*, a 1920 × 1080, a resolución máis grande dos seus modos, e ao 175 %, a escala máis grande que deixa Windows a esa resolución: o paso do 200 % dá os 168 puntos por polgada do 175 %. A pantalla queda así para o paso seguinte.

#### As comprobacións con xanela ao 175 %

```yaml
      - name: Run the checks with a window
        run: |
          $checks = @(
            'check-window.ps1'
            'check-icon.ps1'
            'check-present.ps1'
            'check-scroll.ps1'
            'check-keyboard.ps1 -Layout Spanish'
            'check-keyboard.ps1 -Layout US'
            'check-mouse.ps1'
            'check-resize.ps1'
            'check-tabs.ps1'
            'check-tabbar.ps1'
            'check-menu.ps1'
            'check-rename.ps1'
            'check-profiles.ps1'
            'check-shell.ps1'
            'check-state.ps1'
            'check-shortcuts.ps1'
            'check-exit.ps1'
            'check-manytabs.ps1'
            'check-titlebar.ps1'
            'check-explorer.ps1'
            'check-groups.ps1'
            'check-groupmenu.ps1'
            'check-tabdrag.ps1'
            'check-groupdrag.ps1'
            'check-session.ps1'
            'check-restore.ps1'
            'check-recovery.ps1'
            'check-emoji.ps1'
            'check-boxes.ps1'
            'check-theme.ps1'
            'check-config.ps1'
            'check-settings.ps1'
            'check-mode.ps1'
            'check-spinner.ps1'
            'check-verticaltabs.ps1'
            'check-links.ps1'
            'check-away.ps1'
          )
          $failed = [Collections.Generic.List[string]]::new()
          foreach ($check in $checks) {
            $words = $check -split ' '
            Write-Host "::group::$check"
            & pwsh -NoProfile -File (Join-Path tools $words[0]) @($words | Select-Object -Skip 1)
            $code = $LASTEXITCODE
            Write-Host '::endgroup::'
            if ($code -ne 0) {
              $failed.Add($check)
              Write-Host "::error::$check ended with exit code $code."
            }
          }
          if ($failed.Count -gt 0) {
            throw "$($failed.Count) of the $($checks.Count) checks with a window failed at 175 %: $($failed -join ', ')."
          }
          Write-Host "OK: the $($checks.Count) checks with a window pass at 175 %."
```

- **As 37 comprobacións do job `windows`**, na súa orde: as 36 con xanela, desde a 9.2 tamén `check-scroll.ps1`, desde o M9 `check-icon.ps1`, desde a 10.1 `check-settings.ps1`, desde a 10.2 `check-mode.ps1`, desde a 10.3 `check-spinner.ps1` e desde a 10.4 `check-verticaltabs.ps1`, e `check-keyboard.ps1` dúas veces, co teclado español e co estadounidense, coma alí. Ata a 9.1 eran 31. Sen as que non teñen xanela, coma `check-imports.ps1`, nin as medicións.
- **Cada unha nun proceso propio**, coma di o comentario do job: `pwsh -NoProfile -File`, co script de `tools` e os seus argumentos, as palabras que van despois da primeira (`-split ' '`). Así, unha comprobación que falla non deixa nada no PowerShell das seguintes.
- **Seguindo despois das que fallan**, tamén coma di o comentario: PowerShell non para cando falla un programa, que non é un *cmdlet*, e GitHub só mira, ao final do paso, o código do último ([O informe](#o-informe)); por iso o paso garda o código de cada comprobación, en `$code`, e apunta as que fallan, en `$failed`.
- **`::group::` e `::endgroup::`**, ordes que GitHub le na saída dun paso (*workflow commands*): a saída de cada comprobación queda nun grupo co seu nome, que se abre e se pecha no rexistro. **`::error::`** marca a que falla, co seu código de saída, nunha anotación que GitHub mostra no resumo da execución.
- **O fin**: se fallou algunha, o paso falla, con cantas e cales (`throw`); se non, unha liña `OK:` di que pasaron as 37.
- Na 8.6, na terceira execución manual da rama (52524995176), pasaron as 31 de entón. Na primeira, ao 175 %, `check-titlebar.ps1` non puido publicar `WM_SETTINGCHANGE` noutro proceso, e desde `c5e4912` envíaa ([Código › ferramentas](ferramentas.md#toolscheck-titlebarps1)).

### Job `coverage`

```yaml
  coverage:
    name: Coverage (Windows)
    # What the tests run, line by line, for each pull request: it is not one
    # of the checks that main requires, and it judges nothing. The checks
    # with a window are measured locally, with an instrumented build.
    if: github.event_name != 'schedule'
    runs-on: windows-2025
    timeout-minutes: 30
    defaults:
      run:
        shell: pwsh
```

- Desde o mantemento M3. Corre as probas do *workspace*, as mesmas ca o paso *Test* do job `windows`, compiladas para contar que liñas executan, e garda o informe da cobertura: a táboa de cada arquivo no resumo da execución, e o informe enteiro, en HTML, nun artefacto. A cobertura, `cargo-llvm-cov` e os mutantes explícanse en [Tecnoloxías › A cobertura e os mutantes](../tecnoloxias.md#64-a-cobertura-e-os-mutantes).
- `coverage` é o identificador interno do job, e `name`, o nome visíbel. **Non é un dos *checks* que esixen as regras da rama `main`**, como di o comentario: un PR pódese integrar aínda que este job falle, e cambiarlle o nome non obriga a cambiar as regras.
- **Non xulga nada**, como di tamén: non lle pide ningún mínimo á cobertura (as opcións `--fail-under-…` de `cargo-llvm-cov`), así que só falla se falla unha proba ou unha ferramenta. Unha proba que falla fai fallar tamén o job `windows`, que si é obrigatorio.
- **Só as probas.** As comprobacións con xanela, os `check-*.ps1`, necesitarían outro `meiga.exe`, compilado coa instrumentación en *release*: non corren eiquí, e a súa cobertura mídese en local, como di o comentario. Por iso o informe da CI non cobre o que só corre cunha xanela, coma `tabs.rs`, `main.rs` e `app.rs` ([Código › meiga › Comprobacións feitas](meiga.md#comprobacións-feitas)). No M3, coas probas, `conpty.rs` pasou de arredor do 90 % ao 96 % das súas liñas, e `session.rs`, do 88 % ao 98 %.
- `if`, `runs-on` e `defaults`, coma no [job `windows`](#job-windows): non corre nas execucións programadas, e corre en paralelo cos outros jobs, noutra máquina con Windows Server 2025. E `timeout-minutes: 30`, o límite que tiña o job `windows` ata a 8.5: este non corre as comprobacións con xanela.

#### Descargar o código e instalar Rust, con `llvm-tools`

```yaml
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Install the Rust toolchain from rust-toolchain.toml, with llvm-tools
        run: |
          rustup toolchain install
          rustup component add llvm-tools
          rustc --version
```

- O código descárgase coma no job `windows` ([Descargar o código](#descargar-o-código)), sen gardar o *token*.
- `rustup toolchain install` instala a versión de `rust-toolchain.toml`, coma no job `windows` ([Instalar Rust](#instalar-rust)). `rustup component add llvm-tools` engádelle o compoñente `llvm-tools`, as ferramentas de LLVM que usa `cargo-llvm-cov`: `llvm-profdata`, que xunta os contadores, e `llvm-cov`, que fai os informes. Vai á versión do cartafol, a de `rust-toolchain.toml`. Non está entre os compoñentes dese arquivo: así só o descarga quen mide a cobertura ou, desde a 9.3, quen empaqueta meiga, e non cada máquina que instala esa versión de Rust.
- `rustc --version` escribe a versión no rexistro. Ao contrario ca no job `windows`, sen `cargo --version`.

#### Instalar cargo-llvm-cov

```yaml
      - uses: taiki-e/install-action@cb21635faa06ceaf680d847699fdb2eecaf38b39 # v2.91.6
        with:
          tool: cargo-llvm-cov@0.9.1
```

- A mesma action, no mesmo commit, ca no job `windows` ([Instalar cargo-about](#instalar-cargo-about)): descarga o binario xa compilado de `cargo-llvm-cov` e comproba o seu SHA-256.
- A versión, 0.9.1, fíxase coma as outras: a action instala tamén a última (`@latest`), que cambiaría sen que cambie este arquivo.

#### A caché deste job

```yaml
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          cache-bin: "false"
          save-if: ${{ github.ref == 'refs/heads/main' }}
```

- A mesma action, coas mesmas opcións ca no job `windows`, e despois de instalar Rust, pola mesma razón ([Caché](#caché)). A caché non é a mesma: a súa clave leva tamén o identificador do job, `coverage`. Garda as dependencias que compila este job, nun cartafol propio, `target/llvm-cov-target`, onde compila `cargo-llvm-cov`.

#### Correr as probas coa cobertura

```yaml
      - name: Download the ConPTY for the tests
        run: ./tools/fetch-conpty.ps1

      - name: Run the tests with coverage
        run: cargo llvm-cov --workspace --locked --no-report
```

- **O ConPTY**, coma no job `windows`: as probas de `meiga-win` lanzan programas no ConPTY que vai con meiga, e sen el fallan ([`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1)). Este job non empaqueta: o nome do paso só di *for the tests*.
- **`cargo llvm-cov`** corre as probas con `cargo test`, coas mesmas opcións ca o paso *Test* do job `windows`: `--workspace`, as probas dos catro crates, e `--locked`, sen actualizar o `Cargo.lock`. Compila os crates do *workspace* coa instrumentación, e cada proceso das probas escribe os seus contadores cando remata.
- **`--no-report`**: só corre as probas, sen o informe, que fai o paso seguinte, cos mesmos contadores. Así, se falla unha proba, falla este paso, e o seu rexistro di cal. Con esta opción, `cargo-llvm-cov` non borra antes o que xa compilou; na CI non fai falta: cada execución empeza sen nada dos crates de meiga, porque a caché só trae as dependencias.

#### O informe

```yaml
      - name: Report the coverage of each file
        run: |
          cargo llvm-cov report --html --output-dir target/coverage
          if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
          $summary = cargo llvm-cov report
          if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
          $summary
          @('## Coverage of the tests', '', '```text') + $summary + '```' |
            Out-File -FilePath $env:GITHUB_STEP_SUMMARY -Append -Encoding utf8
```

`cargo llvm-cov report` fai o informe cos contadores do paso anterior, sen correr nada, dúas veces:

- **En HTML** (`--html`), en `target/coverage/html`: `--output-dir` di o cartafol, e `cargo-llvm-cov` engádelle `html`. Unha páxina por arquivo, co código e as veces que correu cada liña, e un índice, `index.html`. Vai no artefacto do paso seguinte.
- **A táboa** de `llvm-cov report`, sen formato: unha fila por arquivo, coas rexións, as funcións, as liñas e as ramas que correron e as que non, e unha fila co total. É o que dá `report` sen ningunha opción de formato.
- **`$summary`** garda a táboa, unha liña en cada elemento, e despois escríbea no rexistro do paso.
- **`if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }`**, despois de cada `cargo llvm-cov report`: se un falla, o paso falla co seu código. PowerShell non para cando falla un programa, que non é un *cmdlet*, e GitHub só mira, ao final do paso, o código do último programa: sen a primeira comprobación, un informe HTML que fallase só se notaría no paso do artefacto, que non atoparía ningún arquivo.
- **O resumo**: `GITHUB_STEP_SUMMARY` é a ruta dun arquivo que GitHub mostra, en Markdown, na páxina da execución, na parte deste job. O paso engádelle (`-Append`) un título, *Coverage of the tests*, e a táboa nun bloque de código, para que se lea en columnas. `@(…) + $summary + '```'` xunta todas as liñas nun *array*, e `Out-File` escribe cada unha nunha liña, en UTF-8 sen BOM (`-Encoding utf8`, en PowerShell 7). Así, a cobertura de cada PR vese sen descargar nada.

#### Subir o informe

```yaml
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: coverage
          path: target/coverage/html
          if-no-files-found: error
          retention-days: 30
```

- A mesma action ca no job `windows` ([Subir o artefacto](#subir-o-artefacto)), cun cartafol enteiro: a action méteo nun zip, sen `archive: false`, que só vale cun arquivo, e o artefacto chámase `coverage` (`name`). Descárgase desde a páxina da execución, e o seu `index.html` abre o informe.
- `if-no-files-found: error` e `retention-days: 30`, coma alí: sen o informe, o paso falla; e o artefacto bórrase aos 30 días.

### Job `fuzz`

```yaml
  fuzz:
    name: Fuzz (Windows)
    # The fuzz targets of fuzz/ (subphase 8.7, ADR 0058): a minute each on
    # every pull request and push, and a quarter of an hour on Mondays and
    # when run by hand, with the corpus that the runs on main leave. It is
    # not one of the checks that main requires: the nightly toolchain that
    # cargo-fuzz needs can break on its own.
    runs-on: windows-2025
    timeout-minutes: 30
    defaults:
      run:
        shell: pwsh
```

- Desde a subfase 8.7 ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisións 1 e 5). Coma di o comentario, corre os obxectivos de *fuzzing* de `fuzz/` ([Código › fuzz](fuzz.md)), un minuto cada un en cada PR e en cada *push* a `main`, e un cuarto de hora os luns e cando se lanza a man, co corpus que deixan as execucións de `main`. O *fuzzing*, libFuzzer e cargo-fuzz explícanse en [Tecnoloxías › A seguridade fronte á saída e ao pegado](../tecnoloxias.md#94-a-seguridade-fronte-á-saída-e-ao-pegado).
- `fuzz` é o identificador interno do job, e `name`, o nome visíbel. **Non é un dos *checks* que esixen as regras da rama `main`**, coma di tamén o comentario, coma o job [`coverage`](#job-coverage): cargo-fuzz necesita o *nightly* de Rust, unha versión nova cada noite, que pode romper un día sen que cambie nada de meiga, e entón pararía todos os PR. Un PR pódese integrar aínda que este job falle, e cambiarlle o nome non obriga a cambiar as regras.
- **Sen `if`**: corre en todos os eventos, tamén nas execucións programadas, coma o job [`deny`](#job-deny); os outros jobs de Windows non corren nelas.
- `runs-on: windows-2025`, coma o job `windows`, noutra máquina, en paralelo con el: os obxectivos son de Windows, co ASan de MSVC. `timeout-minutes: 30`: os cinco obxectivos corren á vez, así que os luns o *fuzzing* leva uns 15 minutos, máis a compilación; se algo se bloquea, o job cancélase aos 30. E `defaults`, coma alí: os pasos `run` usan PowerShell 7.

#### O código e o *nightly*

```yaml
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Install the nightly toolchain
        run: |
          rustup toolchain install nightly --profile minimal
          rustc +nightly --version
```

- O código descárgase coma no job `windows` ([Descargar o código](#descargar-o-código)), sen gardar o *token*.
- **O *nightly***: `rustup toolchain install nightly` instala o último *nightly* de Rust, a versión que sae cada noite. cargo-fuzz necesítao: as opcións do compilador para o ASan son inestábeis, e só as ten o *nightly*. `--profile minimal`: só o compilador, Cargo e a biblioteca estándar, sen Clippy, rustfmt nin a documentación. Ao contrario ca os outros jobs ([Instalar Rust](#instalar-rust)), non instala a versión de `rust-toolchain.toml`: este só compila co *nightly*, con `+nightly`.
- `rustc +nightly --version` escribe a versión no rexistro: o *nightly* cambia cada día, e así o rexistro di con cal se compilou, se un día falla.
- **Sen caché de Rust**: ao contrario ca os outros jobs de Windows, este non usa `Swatinem/rust-cache`, e compila cada vez os obxectivos e as súas dependencias, tamén libFuzzer.

#### Instalar cargo-fuzz

```yaml
      - name: Install cargo-fuzz 0.13.2
        run: |
          $zip = Join-Path $env:RUNNER_TEMP 'cargo-fuzz.zip'
          Invoke-WebRequest -Uri 'https://github.com/rust-fuzz/cargo-fuzz/releases/download/0.13.2/cargo-fuzz-0.13.2-x86_64-pc-windows-msvc.zip' -OutFile $zip
          if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne 'C4282B9F938368F711C0D959E7FCF1CD52FC40E233425C334F16012F5A7457A8') {
            throw 'The zip of cargo-fuzz is not the one that was checked.'
          }
          Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $env:USERPROFILE '.cargo\bin') -Force
          cargo +nightly fuzz --version
```

- **O binario xa compilado** de cargo-fuzz 0.13.2 para Windows, o zip da súa versión en GitHub. Compilalo con `cargo install` levaría un minuto ou dous máis en cada execución, para a mesma versión; e `taiki-e/install-action`, a dos outros jobs ([Instalar cargo-about](#instalar-cargo-about)), non o ten, e iría por `cargo-binstall`, sen comprobar o *hash* (decisión 5, alternativas).
- `RUNNER_TEMP`: o cartafol temporal do *runner*, que se baleira en cada job.
- **O SHA-256 fixado no *workflow***: `Get-FileHash` calcula o do zip descargado, e, se non é o que se comprobou, o paso falla antes de sacar nada del. É a mesma idea ca fixar as actions polo SHA do seu commit ([Tecnoloxías › Seguridade do workflow](../tecnoloxias.md#seguridade-do-workflow)): un zip cambiado despois na versión 0.13.2 non chegaría a correr. `-ne` compara os textos sen mirar as maiúsculas.
- **`Expand-Archive`** saca `cargo-fuzz.exe` no cartafol dos programas de Cargo, `~\.cargo\bin`, onde Cargo busca os seus subcomandos: `cargo fuzz` corre `cargo-fuzz.exe`. `-Force` substitúe o que houbese.
- `cargo +nightly fuzz --version` escribe a versión no rexistro, e comproba que Cargo o atopa.

#### O corpus, nunha caché

```yaml
      - uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus
          key: fuzz-corpus-${{ github.run_id }}-${{ github.run_attempt }}
          restore-keys: fuzz-corpus-
```

- **`actions/cache/restore`**: a parte de `actions/cache` que só trae unha caché, sen gardala ao final; gárdaa outro paso, máis abaixo, só en `main`. Fixada polo SHA do seu commit, coma as outras.
- **O corpus**, `fuzz/corpus`, coas entradas que gardou libFuzzer en execucións anteriores, un cartafol por obxectivo: libFuzzer empeza por elas, e non desde cero ([ADR 0058](../adr/0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), decisión 4).
- **`key`**: unha clave que nunca existe, a desta execución e deste intento (`run_id` e `run_attempt`). Entón, **`restore-keys`** trae a caché máis nova cuxa clave empeza por `fuzz-corpus-`: a da última execución de `main` que a gardou. Un PR ve as cachés da súa rama e as da rama de destino, `main`, e, como só garda `main`, trae a súa.
- Na primeira execución non hai ningunha, e os obxectivos empezan cun corpus baleiro.

#### Correr os obxectivos

```yaml
      - name: Fuzz
        run: ./tools/fuzz.ps1 -Seconds ${{ (github.event_name == 'schedule' || github.event_name == 'workflow_dispatch') && 900 || 60 }}
```

- [`fuzz.ps1`](ferramentas.md#toolsfuzzps1) atopa a DLL do ASan no Visual Studio do *runner*, que o job non instala, compila os cinco obxectivos e córreos á vez, cada un nun proceso, co seu corpus e o dicionario; e remata co código 1, e o paso falla, se algún falla ou deixa unha entrada nos seus artefactos que non sexa só lenta: un *runner* lento non fai fallar o *job*.
- **`-Seconds`**, cunha expresión: `condición && 900 || 60` é a forma de escoller entre dous valores nas expresións de GitHub: 900 s, un cuarto de hora, nas execucións programadas e nas lanzadas a man (`workflow_dispatch`), e 60 s nas outras, as dos PR e dos *push*. GitHub avalía a expresión antes de correr o paso, e o script recibe o número.

#### Gardar o corpus e subir os fallos

```yaml
      - uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        if: ${{ !cancelled() && github.ref == 'refs/heads/main' }}
        with:
          path: fuzz/corpus
          key: fuzz-corpus-${{ github.run_id }}-${{ github.run_attempt }}

      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: failure()
        with:
          name: fuzz
          path: |
            fuzz/artifacts
            fuzz/logs
          retention-days: 30
```

- **`actions/cache/save`** garda o corpus, coas entradas novas desta execución, nunha caché coa clave desta execución, que as seguintes traen con `restore-keys`. Unha caché non se pode cambiar despois de gardala: por iso cada execución garda unha nova, coa súa clave, en vez de cambiar unha.
- **O seu `if`**: só en `main` (`github.ref`), coma a caché de Rust dos outros jobs ([Caché](#caché)), tamén nas execucións programadas e nas lanzadas a man desde `main`; e só se a execución non se cancelou (`!cancelled()`), tamén se o *fuzzing* fallou: o corpus segue valendo. `actions/cache` enteiro, nun só paso, só gardaría se o job pasase. GitHub borra as cachés que non se usan nunha semana e, cando pasan dos 10 GB do repositorio, as que leva máis tempo sen usar.
- **`actions/upload-artifact`**, a mesma action ca no job `windows` ([Subir o artefacto](#subir-o-artefacto)), só se fallou un paso de antes (`failure()`): as entradas que fallaron, `fuzz/artifacts`, e os rexistros de cada obxectivo, `fuzz/logs`, nun zip, o artefacto `fuzz`. `path: |` leva unha ruta en cada liña. Coa entrada descargada, `cargo +nightly fuzz run -a <obxectivo> <arquivo>`, a orde que di `fuzz.ps1`, repite o fallo en local. `retention-days: 30`, coma alí; e, sen `if-no-files-found`, un fallo de antes do *fuzzing*, sen eses cartafoles, só dá un aviso.

### Job `profiles`

```yaml
  profiles:
    name: Profiles (Windows)
    # Only when the CI runs by hand (subphase 9.1, ADR 0059): a profile of
    # each load scenario with WPR, which needs the elevation that the runners
    # have; the report of each one; and the traces, with meiga.exe and its
    # symbols, to open them in WPA. It judges nothing, and it is not one of
    # the checks that main requires.
    if: github.event_name == 'workflow_dispatch'
    runs-on: windows-2025
    timeout-minutes: 45
    defaults:
      run:
        shell: pwsh
```

- Desde a subfase 9.1 ([ADR 0059](../adr/0059-os-perfis.md), decisións 1 e 6). Coma di o comentario, grava con WPR un perfil de cada escenario de carga, con [`profile.ps1`](perf.md#toolsperfprofileps1), fai o informe de cada un, con [`profile-report.ps1`](perf.md#toolsperfprofile-reportps1), e sobe as trazas, con `meiga.exe` e os seus símbolos, para abrilas en WPA. Os perfís, WPR e xperf explícanse en [Tecnoloxías › Os perfís con WPR](../tecnoloxias.md#95-os-perfís-con-wpr).
- **Nos *runners***: os de Windows de GitHub corren coa elevación que WPR precisa para gravar, coma di o comentario, e traen o Windows Performance Toolkit, con xperf. O job grava e resume sen pedir nada; en local, gravar precisa unha PowerShell elevada.
- `profiles` é o identificador interno do job, e `name`, o nome visíbel. **Non é un dos *checks* que esixen as regras da rama `main`**, coma di tamén o comentario, coma os jobs [`coverage`](#job-coverage) e [`fuzz`](#job-fuzz); e **non xulga nada**: só falla se non pode gravar ou resumir un perfil.
- `if`: **só cando se lanza a CI a man** (`workflow_dispatch`), co botón *Run workflow*: nin nos PR, nin en `main`, nin nas execucións programadas. Os perfís fan falta cando se busca en que gasta meiga a CPU, e non en cada cambio: gravalos e resumilos leva uns minutos, e cada traza mide de 24 a 114 MB.
- `runs-on: windows-2025`, coma o job `windows`, noutra máquina, en paralelo cos outros; `timeout-minutes: 45`, coma o job [`scale`](#job-scale); e `defaults`, coma alí: os pasos `run` usan PowerShell 7.

#### O código, Rust e meiga cos seus símbolos

```yaml
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Install the Rust toolchain from rust-toolchain.toml
        run: rustup toolchain install

      - name: Build meiga with its symbols
        run: |
          cargo build --profile profiling --locked -p meiga
          if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
          ./tools/fetch-conpty.ps1 -Destination (Resolve-Path target/profiling).Path
```

- O código descárgase coma no job `windows` ([Descargar o código](#descargar-o-código)), sen gardar o *token*; e Rust, a versión de `rust-toolchain.toml`, coma no job [`deny`](#job-deny), sen escribir a versión no rexistro.
- **Sen caché de Rust**, coma o job [`fuzz`](#job-fuzz): compila cada vez meiga e as súas dependencias.
- **O perfil `profiling`** de Cargo: o de *release*, coa mesma optimización, e cos nomes das funcións e os números de liña en `meiga.pdb` (`debug = "limited"`), en `target/profiling/` ([Código › configuración do workspace](workspace.md#cargotoml-raíz)): con el, xperf e WPA nomean as funcións de meiga. `--locked`, sen cambiar o `Cargo.lock`; e `-p meiga`, só o programa e as súas dependencias.
- **O ConPTY de meiga**, ao lado de `meiga.exe`, con [`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1), coma no job `scale` ([Compilar, co ConPTY ao lado de `meiga.exe`](#compilar-co-conpty-ao-lado-de-meigaexe)): meiga corre co seu ConPTY, coma desde o zip, e as consolas das súas tabs son `OpenConsole.exe`.
- **`if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }`**, coma no job `scale`: se a compilación falla, o paso falla co seu código, antes de `fetch-conpty.ps1`. Sen el, o paso seguiría, e pasaría: `fetch-conpty.ps1` corre `cargo metadata`, que deixa o código de saída en 0, e GitHub só mira o do último programa ([O informe](#o-informe)).

#### O arquivo grande do escenario `bigfile`

```yaml
      - name: Create the big file of the scenario bigfile
        run: ./tools/perf/gen-bigfile.ps1
```

[`gen-bigfile.ps1`](escenarios.md#gen-bigfileps1) crea `.perf\bigfile.txt`, uns 50 MiB de texto, o que imprime o escenario `bigfile`: `profile.ps1` non o crea, e sen el para.

#### Gravar os perfís

```yaml
      # 60 s of each scenario, as each window of the baseline (subphase 0.8),
      # and 10 start-ups.
      - name: Record the profiles
        run: |
          foreach ($scenario in 'idle', 'spinner', 'spinner-background', 'ai-stream', 'bigfile', 'startup') {
            ./tools/perf/profile.ps1 $scenario -Seconds 60 -Runs 10
          }
```

- Os seis escenarios, un despois do outro, cada un co seu meiga, ou cos seus dez, en `startup` ([`profile.ps1`](perf.md#toolsperfprofileps1)). Coma di o comentario, 60 s de cada un, coma cada medición da liña base da subfase 0.8, e 10 arranques: `-Runs` só conta en `startup`, e `-Seconds` nos outros, en `bigfile` coma máximo. Antes de cada un, salvo en `startup`, o quecemento por defecto, 5 s.
- O *runner* corre elevado, e `profile.ps1` grava sen pedir nada. Se un escenario falla, `profile.ps1` para cun erro, e con el o paso, sen os escenarios seguintes.
- Na sonda da subfase, nun *runner* con 4 procesadores lóxicos, gravar os seis levou 4 min 54 s, e as trazas mediron de 24 a 114 MB, sen ningún evento perdido.

#### Resumir os perfís

```yaml
      - name: Summarize the profiles
        run: ./tools/perf/profile-report.ps1 -Symbols (Join-Path $env:RUNNER_TEMP 'symbols')
```

- [`profile-report.ps1`](perf.md#toolsperfprofile-reportps1) le as trazas de `.perf\profiles\` con xperf, e escribe ao lado de cada unha o seu informe e o seu CSV, que van no artefacto; e no rexistro, unha liña por traza, cos milisegundos de meiga e a súa parte en modo núcleo.
- **Os símbolos de Microsoft**, en `RUNNER_TEMP`, o cartafol temporal do *runner*, que se baleira en cada job, e non en `.perf\symbols\`: cada execución descarga outra vez os de Windows, uns 1 GB. Na sonda da subfase, o paso levou 3 min 45 s.

#### Subir os perfís

```yaml
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: ${{ !cancelled() }}
        with:
          name: profiles
          path: |
            .perf/profiles
            target/profiling/meiga.exe
            target/profiling/meiga.pdb
          retention-days: 14
```

- A mesma action ca no job `windows` ([Subir o artefacto](#subir-o-artefacto)), nun zip, o artefacto `profiles`: as trazas, cos seus `.json`, os informes e os CSV; e `meiga.exe` e `meiga.pdb`, os símbolos desta compilación, cos que WPA nomea as funcións de meiga ao abrir as trazas noutro equipo, coma `profile-report.ps1` con `-Pdb`. `path: |` leva unha ruta en cada liña.
- **O seu `if`**: tamén se fallou un paso de antes, coma o corpus do job `fuzz` ([Gardar o corpus e subir os fallos](#gardar-o-corpus-e-subir-os-fallos)): as trazas que xa gravou serven igual. Só non, se a execución se cancelou (`!cancelled()`). Sen `if-no-files-found`, un fallo de antes de gravar, sen nada que subir, só dá un aviso.
- `retention-days: 14`: o artefacto bórrase aos 14 días, a metade ca os outros, porque as trazas son grandes.

### Os jobs `comparison` e `comparison-table`

```yaml
  comparison:
    name: Comparison (Windows)
    # Only when the CI runs by hand (subphase 9.5, ADR 0063): what meiga, the
    # package of the job windows, and the Windows Terminal spend with the
    # load scenarios, on the screen of the runner and in a session of the
    # Remote Desktop, on two runners each. It judges nothing, and it is not
    # one of the checks that main requires.
    if: github.event_name == 'workflow_dispatch'
    needs: windows
    runs-on: windows-2025
    # 45 minutes for the 5 scenarios.
    timeout-minutes: 90
    strategy:
      fail-fast: false
      matrix:
        where: [screen, remote-desktop]
        runner: [1, 2]
```

- Desde a subfase 9.5 ([ADR 0063](../adr/0063-que-se-publica.md), decisión 3), para que calquera poida repetir a comparación do [informe final](../subfases/9.5-informe.md). Coma [`profiles`](#job-profiles), só corre cando se lanza a CI a man, e non xulga nada.
- **`needs: windows`**: agarda polo primeiro job, porque mide o paquete que este fai, o meiga co PGO.
- **`matrix`**: catro *runners* á vez, dous na súa pantalla e dous por Escritorio remoto. Con dous de cada, vese se un vai distinto. `fail-fast: false`: se un falla, os outros seguen.

```yaml
    env:
      WINDOWS_TERMINAL: 1.25.3551.0
      WINDOWS_TERMINAL_SHA256: 46EC9CE3B2A5AB413BD16136302B8213FD56A2EA7D5F94A9F6A3866FF31EDE52
```

- **O Windows Terminal**, o portátil, das súas versións en GitHub, sempre o mesmo: o paso *Get the two terminals* comproba o seu SHA-256, descomprímeo e ponlle ao lado o arquivo `.portable`, co que garda a configuración no seu cartafol. Para comparar con outra versión, cámbianse eiquí as dúas liñas.

```yaml
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: meiga-*.zip
          path: package
```

- **`actions/download-artifact`** baixa os artefactos doutros jobs da mesma execución, polo seu nome, e descomprime o zip do paquete en `package`; `pattern`, porque o nome leva a versión de meiga. Fixada por SHA, coma as outras.

```yaml
      - name: Compare them on the screen
        if: matrix.where == 'screen'
        run: ./tools/perf/compare.ps1 $env:WT -Meiga $env:MEIGA -Label screen-${{ matrix.runner }}

      - name: Compare them by Remote Desktop
        if: matrix.where == 'remote-desktop'
        run: ./tools/perf/compare-rdp.ps1 $env:WT -Meiga $env:MEIGA -Label remote-desktop-${{ matrix.runner }}
```

- [`compare.ps1`](perf.md#toolsperfcompareps1) na pantalla do *runner*, que antes [`set-display.ps1`](ferramentas.md#toolsset-displayps1) pon a 1920 × 1080 e ao 150 %; e [`compare-rdp.ps1`](perf.md#toolsperfcompare-rdpps1), o mesmo nunha sesión do Escritorio remoto que o *runner* abre consigo mesmo.
- As medicións soben coma un artefacto por *runner*, `comparison-<onde>-<número>`, 14 días. `include-hidden-files`, porque van en `.perf\`, e a action deixa fóra os cartafoles que empezan por punto.

```yaml
  comparison-table:
    name: Comparison (table)
    # The two runners of each place in a table, in the summary of the run.
    needs: comparison
```

- **`comparison-table`** agarda polos catro e fai unha táboa por sitio, cos dous *runners* xuntos ([`compare-report.ps1`](perf.md#toolsperfcompare-reportps1)). Vai no rexistro e en `GITHUB_STEP_SUMMARY`, o resumo que se ve ao abrir a execución. Corre en Linux: só le CSV.

### Job `scenarios`

```yaml
  scenarios:
    name: Load scenarios (bash)
    if: github.event_name != 'schedule'
    runs-on: ubuntu-24.04
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Check the bash scripts with ShellCheck
        run: |
          shellcheck --version
          shellcheck -x -P SCRIPTDIR tools/perf/scenarios/*.sh shell-integration/meiga.bash

      - name: Check the load scenarios in bash
        shell: pwsh
        run: ./tools/perf/test-scenarios.ps1 -Shell bash

      - name: Check the shell integration of bash
        shell: pwsh
        run: ./tools/check-bash.ps1
```

- Comproba as versións en bash dos escenarios de carga, as que se usan nas tabs de WSL, e, desde a 4.4, a integración de bash, `shell-integration/meiga.bash`. Corre en Linux porque o runner de Windows non ten WSL, e o Ubuntu do runner trae o mesmo bash 5 ca o Ubuntu de WSL.
- **ShellCheck** analiza os scripts de bash e avisa dos erros habituais: variábeis sen comiñas, comandos que fallan sen que se note, sintaxe que non funciona en todas as versións… (ver [Tecnoloxías › bash, WSL e ShellCheck](../tecnoloxias.md#20-bash-wsl-e-shellcheck)). Vén instalado no runner. `-x` segue os arquivos que se cargan con `.` (`common.sh`), e `-P SCRIPTDIR` búscaos no cartafol de cada script. Desde a 4.4, analiza tamén `meiga.bash`; os avisos que non valen para o script cálanse nel, cada un co seu motivo, nos seus comentarios `# shellcheck disable=…` ([Código › `shell-integration` › `meiga.bash`](shell-integration.md#meigabash)).
- O paso dos escenarios usa PowerShell 7, que tamén vén no runner de Linux: a mesma proba que no job de Windows, pero coas versións de bash (ver [Código › escenarios de carga](escenarios.md#test-scenariosps1)).
- **Check the shell integration of bash**, desde a 4.4: [`check-bash.ps1`](ferramentas.md#toolscheck-bashps1), tamén con PowerShell 7, que corre bash interactivas de verdade co script, co bash do *runner*, o 5.2 de Ubuntu 24.04, e dash coma `sh`. Na primeira execución deste paso na CI, a comprobación fallou: o seu cartafol de traballo, en `/tmp`, era o mesmo que crean e borran as bash dalgúns casos, e arranxouse (`31a8115`).
- Coma o job de Windows, non corre nas execucións programadas.

### Job `deny`

```yaml
  deny:
    name: Dependency policy (cargo-deny)
    runs-on: ubuntu-24.04
    timeout-minutes: 15
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Install the Rust toolchain from rust-toolchain.toml
        run: rustup toolchain install

      - uses: taiki-e/install-action@cb21635faa06ceaf680d847699fdb2eecaf38b39 # v2.91.6
        with:
          tool: cargo-deny@0.20.2

      - name: cargo deny
        run: cargo deny --locked check
```

- Corre en paralelo co job de Windows.
- Usa Linux porque o resultado non depende do sistema (`deny.toml` xa indica que se analicen as dependencias de Windows) e as máquinas Linux arrancan antes.
- Necesita Rust porque cargo-deny le as dependencias a través de `cargo metadata`.
- `cargo deny --locked check`: `--locked` vai antes de `check` porque é unha opción xeral de cargo-deny, non do subcomando `check`.
- Corre tamén nas execucións programadas. Cada vez descarga a base de datos de vulnerabilidades actualizada.

### Job `conpty`

```yaml
  conpty:
    name: ConPTY version
    # Not on pull requests: a new version of the ConPTY must not block them.
    if: github.event_name == 'schedule' || github.event_name == 'workflow_dispatch'
    runs-on: ubuntu-24.04
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false

      - name: Check that the pinned ConPTY is the latest stable version
        shell: pwsh
        env:
          # The addresses of the runners are shared: without a token, GitHub
          # may not answer.
          GITHUB_TOKEN: ${{ github.token }}
        run: ./tools/fetch-conpty.ps1 -CheckLatest
```

- Desde a subfase 1.4. Comproba, desde o M5 nas versións do Windows Terminal en GitHub, e antes en nuget.org, que non hai unha versión estábel do ConPTY máis nova ca a fixada en [`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1), e falla se a hai ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)). Dependabot non pode facelo: só coñece os paquetes NuGet dos proxectos de .NET.
- `if`: só corre nas execucións programadas, os luns, e nas que se lanzan a man. Nos PR e en `main` non corre, así que unha versión nova nunca bloquea un PR, e tampouco é un dos *checks* obrigatorios da rama `main`.
- Non descarga o paquete nin necesita Rust: só le a lista de versións. Por iso corre en Linux, co PowerShell 7 que trae o *runner*.
- `GITHUB_TOKEN`, desde o M5: coma di o comentario, sen el GitHub conta as preguntas por enderezo, 60 por hora, e os *runners* comparten os seus. `github.token` é o *token* desta execución, que GitHub crea e retira só, e que só pode ler o repositorio (`permissions`); abonda para ler o do Windows Terminal, que é público.
- Cando falla, GitHub avisa por correo a quen ten o repositorio, e o erro di que versión hai e que tres liñas do script hai que cambiar.

## `.github/dependabot.yml`

```yaml
version: 2
updates:
  - package-ecosystem: cargo
    directory: /
    schedule:
      interval: weekly
    # Wait before proposing a new release, so that a compromised or broken
    # version has time to be detected and yanked.
    cooldown:
      default-days: 7
    groups:
      cargo:
        patterns: ["*"]
    ignore:
      # The #[implement] of meiga-render needs the windows-core that windows
      # uses. A new minor or major version of windows-core alone does not
      # build: it is updated by hand, with windows. Patches still come.
      - dependency-name: windows-core
        update-types:
          - version-update:semver-minor
          - version-update:semver-major
```

- `version: 2`: a versión do formato do arquivo, que sempre é 2.
- `updates`: unha entrada por cada tipo de dependencia (*ecosistema*).
- `package-ecosystem: cargo`: os crates de Rust (`Cargo.toml` e `Cargo.lock`), buscados desde a raíz (`directory: /`).
- `schedule.interval: weekly`: busca versións novas unha vez por semana.
- `cooldown.default-days: 7`: só propón versións publicadas hai polo menos 7 días. Cando alguén publica unha versión maliciosa ou rota, adoita detectarse e retirarse nos primeiros días; así non chega a este repositorio.
- `groups`: todas as actualizacións do ecosistema (`patterns: ["*"]`) van nun único PR semanal, en vez dun PR por dependencia.
- `ignore`, desde o mantemento M1: Dependabot non propón as versións *minor* nin *major* de `windows-core`, só os seus parches. `meiga-render` declárao pola macro `#[implement]`, que ten que usar o mesmo `windows-core` ca o crate `windows` ([Tecnoloxías › COM e o crate `windows`](../tecnoloxias.md#28-com-e-o-crate-windows)), e unha versión nova del só, sen un `windows` que a use, non compila: pasou coa 0.100.0, no PR [#17](https://github.com/NewHouses/meiga/pull/17). Dependabot le as versións coma *major.minor.patch*, así que para el 0.62.2 → 0.100.0 é unha versión *minor*; para Cargo, nas versións 0.x, cambiar o segundo número xa é incompatíbel, e cambiar o terceiro, non. Cando saia un `windows` novo, o seu PR fallará ata subir a man `windows-core` á versión que use. Pasou co PR [#58](https://github.com/NewHouses/meiga/pull/58), que subía `windows` e `windows-sys` á 0.101.0 e deixaba `windows-core` na 0.62.2: `meiga-render` mesturaba tipos das dúas versións de `windows-core`, e non compilaba. Desde o PR #60, os tres van na 0.101.0, e meiga compila sen cambios. As alertas de seguridade de `windows-core` seguen chegando: a regra só cambia os PR que abre Dependabot.

```yaml
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    groups:
      github-actions:
        patterns: ["*"]
```

O mesmo para as actions dos workflows. Dependabot entende as actions fixadas por SHA: actualiza o SHA e tamén o comentario coa versión.

```yaml
  # The Rust version pinned in rust-toolchain.toml.
  - package-ecosystem: rust-toolchain
    directory: /
    schedule:
      interval: weekly
```

Vixía `rust-toolchain.toml` e abre un PR cando sae unha versión nova de Rust, que é cada seis semanas. Así a versión fixada non queda vella, e cada cambio de versión pasa pola CI antes de integrarse.

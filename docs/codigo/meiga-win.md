# Código › `meiga-win`

> Estado: subfase 5.3. Contén a xanela, que o programa tamén pode pechar, minimizar, maximizar e restaurar, e que lle pregunta ao programa antes de pecharse, coa barra de título de meiga, da que o programa lle di que é cada parte, o bucle de mensaxes co temporizador dos fotogramas, os eventos que recibe o programa, entre eles o de que a xanela xa está na pantalla e pintada e o dun botón que baixa onde manexa o rato Windows, o teclado, que converte as mensaxes das teclas en eventos coma os da consola, o rato, cos seus tres botóns, a roda, as teclas modificadoras, a súa captura, a forma do punteiro e o aviso de cando sae da xanela, o DPI da xanela, tamén cando cambia, e o seu título, se está en primeiro plano, o aviso que a esperta desde outro fío, cun número que di quen avisa, os axustes do cursor e do rato de Windows, a caixa de mensaxe que pregunta antes de pegar e a que só avisa, o portapapeis, as sesións de ConPTY, que crea o seu fío escritor, co cartafol e o contorno do seu programa, e un cartafol preferido, se o programa pode arrancar nel, ás que se lles pode cambiar o tamaño e a prioridade do fío lector, tamén mentres se crean, e a lista das sesións pechadas, polas que agarda un proceso antes de saír, cun exemplo que as mostra e as grava, as shells instaladas, que atopa sen lanzar ningún proceso, o contorno de meiga e o cartafol do sistema, a lectura dos cartafoles do explorador, cada un no seu fío, na orde do Explorador de Windows, e as unidades de This PC, o tipo dos erros de Windows, dous exemplos que proban na consola o campo de texto e o explorador de `meiga-core`, e un *benchmark* das maneiras de ler un cartafol. Na 2.3 e na 2.4 non cambiou o código. Na 2.5 chegaron `profiles.rs`, coas shells instaladas, o contorno de meiga e o cartafol do sistema; `Command`, co que unha sesión recibe tamén o cartafol onde empeza o seu programa e o seu contorno; `Event::Shown`, o aviso de que a xanela xa está na pantalla e pintada; e `Window::alert`, a caixa de mensaxe que só avisa. Na 2.6, na 2.7 e na 2.8 non cambiou o código. No M2, o fío escritor dunha sesión pechada ve rematar cada un dos programas que tiña, e unha sesión bloqueada remata 10 s despois do último deles, e non 10 ou 20 s despois de pecharse; o `Pty` garda o seu fío escritor e, ao pecharse a sesión, pásao á lista `CLOSING`, pola que agarda `wait_for_closed_sessions`: meiga chámaa antes de saír, e o exemplo `conpty` tamén; co ConPTY de Windows, o escritor pecha a pseudoconsola nun fío propio, que ninguén agarda, porque antes de Windows 11 24H2 ese peche agarda a que remate o ConPTY, cunha proba unitaria; e chegaron dúas probas de integración, que lanzan coma axudante o propio programa das probas. Na 2.9, a xanela quita a barra de título de Windows, e o programa dille que é cada parte da súa barra de tabs, que é a barra de título, para que ela llo diga a Windows ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)): os botóns da xanela, que debuxa o programa, minimizan, maximizan ou restauran e pechan coma os de Windows; o botón dereito nas partes libres da barra abre o menú da xanela, e Alt+Espazo ábreo debaixo da barra; a banda enriba das tabs redimensiona a xanela restaurada; a xanela maximizada deixa sitio para a barra de tarefas que se oculta, e a máis pequena ten sitio para a barra máis estreita; e o aviso da saída do punteiro chega cando sae da xanela, e non cando pasa a unha parte da barra que non é área cliente para Windows. Chegaron catro probas unitarias, dúas en `event.rs` e dúas en `window.rs`. Na 2.10 non cambiou o código. No M3, o fío escritor de cada sesión crea a pseudoconsola e o programa, e `spawn` volta no momento, sen agardar por Windows ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md)): mentres tanto, a sesión garda a entrada e o tamaño, e o fío lector xa está, coa súa prioridade; un programa que non arranca dío o lector, co método novo `Output::failed`; a función nova `conpty::spawn`, a que usa meiga, usa o ConPTY que está ao lado do executábel, que carga unha vez o primeiro escritor; os fíos reciben o número do programa no seu nome cando este arranca, e `Pty::process_id` é opcional; e chegaron vinte probas unitarias en `conpty.rs`, a maioría con ConPTY falsos, e oito de integración. Na 3.1 non cambiou o código do crate: chegou unha proba de integración, que comproba que o ConPTY empaquetado lle pasa ao terminal sen cambios as secuencias do título dun programa e o reinicio da pantalla, cun programa axudante novo, `titler` ([ADR 0029](../adr/0029-o-titulo-da-tab-e-os-titulos-gardados.md)). Na 3.2 non cambiou o código do crate: chegou un exemplo, `field`, que proba a man na consola o campo de texto de `meiga-core` ([ADR 0030](../adr/0030-o-campo-de-texto.md)), coas teclas que dá a consola, que son as que recibe meiga, e co portapapeis de Windows, a través dunha xanela do crate que nunca se mostra. Na 3.3, a xanela dálle ao programa un evento novo, `Event::FrameMouseDown`, cando un botón do rato baixa onde manexa o rato Windows, tamén cun dobre clic: coa barra de título de meiga, nas partes libres da barra, na banda ou no marco; e sen ela, na barra de título ou no marco de Windows. Chega antes de que Windows mova, redimensione, maximice ou restaure a xanela, e meiga pecha así o seu menú, se está aberto, e garda o nome dunha tab que se está a editar ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5). Compróbano a proba da barra de título de meiga e unha proba nova, cunha xanela sen ela: o crate ten 52 probas unitarias. Na 4.1 non cambiou o código do crate: chegou unha proba de integración, que comproba que o ConPTY empaquetado lle pasa ao terminal sen cambios o que di a shell de si mesma, o seu cartafol e as marcas arredor do seu *prompt* e das súas ordes, que le o escáner de meiga ([ADR 0032](../adr/0032-o-escaner-osc.md)), cun programa axudante novo, `marker`, que escribe as secuencias coa mesma función ca `titler`, `write_sequences`. Na 4.2, o teclado envía un carácter sen tecla, coma os dun IME ou os que publica un programa, baixando e subindo á vez: PSReadLine lía coma tres dous caracteres iguais seguidos que só baixaban, e atopouno `check-shell.ps1`. E chegaron catorce probas de integración, en `tests/powershell.rs`, que corren PowerShell 7 e Windows PowerShell coa integración de meiga ([ADR 0033](../adr/0033-a-integracion-de-powershell.md)), no ConPTY empaquetado e coa liña de comandos que lles dá meiga: comproban as marcas que escribe o script arredor dos *prompts* e das ordes, co cartafol e o código de saída de cada orde, tamén cos erros que paran unha orde, coas liñas que non se poden analizar e coas ordes que fallan sen erro, e o que aprende delas o terminal de meiga; e que PowerShell queda coma sen o script, co seu *prompt*, o do depurador e o texto que PSReadLine pon en vermello, e coa directiva Restricted e a linguaxe restrinxida; que PSReadLine le a primeira liña despois dun *prompt* que falla; e que a consola le as liñas ela mesma se falla PSReadLine. Na 4.3 non cambiou o código do crate: chegaron seis probas de integración, en `tests/cmd.rs`, que corren o cmd de Windows coa integración de meiga ([ADR 0034](../adr/0034-a-integracion-de-cmd.md)), no ConPTY empaquetado, co perfil de cmd que atopa meiga e o `PROMPT` que lle dá meiga no seu contorno: comproban as marcas que escribe ese `PROMPT` arredor de cada *prompt*, co cartafol, despois de `cd`, `pushd` e `popd`, nun cartafol cos caracteres que cmd le á súa maneira, e o que aprende delas o terminal de meiga; que o *prompt* do usuario se ve igual entre as marcas, e que o de meiga queda como está; que un `PROMPT` que xa di o cartafol, coma a receita do Windows Terminal, recibe só as marcas do *prompt*; que un script que lle engade texto ao `PROMPT`, coma o dun contorno virtual de Python, conserva as marcas; que un cmd lanzado dentro da tab di tamén o seu cartafol; e que un lote con `echo on` mostra o *prompt*, coas súas marcas, antes de cada liña, e un con `echo off`, non. Na 4.4 non cambiou o código do crate: chegaron dúas probas de integración, en `tests/wsl.rs`, que corren o bash da primeira distribución de WSL que atopa meiga coa integración de meiga ([ADR 0035](../adr/0035-a-integracion-de-bash.md)), coa liña de comandos dunha tab de meiga, no ConPTY empaquetado e co contorno que lle dá meiga, coa ruta do script en `MEIGA_BASH`, que WSL traduce, e coa liña do seu instalador: comproban as marcas que escribe o script arredor dos *prompts* e das ordes, co cartafol, tamén cun espazo, un acento e un `%`, e o código de cada orde, sen C nin D despois de Ctrl+C, e o que aprende delas o terminal de meiga; e que, sen `MEIGA_BASH`, a liña do instalador non fai nada. Sen WSL, coma na CI, din que non hai nada que comprobar, e pasan. Na 4.5, a xanela pregúntalle ao *handler* antes de pecharse, cun método novo, `Handler::close_requested`, que por defecto a deixa pechar, e que meiga usa para preguntar se se pecha cunha orde en marcha ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md)); e o `Command` dunha sesión pode levar un cartafol preferido, onde arranca o programa se pode, que tenta primeiro o fío escritor, e non o que lanza a sesión: se o programa non arranca nel, porque non está ou por outra razón, arranca no cartafol do `Command`, e, se tampouco arranca alí, o `Output` sábeo antes do fallo, cun método novo, `Output::fell_back`. E o escritor de cada sesión agarda, ao rematar, a que remate o seu lector, que aínda conta o fin e solta o que ten, coma o terminal dunha tab, e, co ConPTY de Windows, o fío que pecha a súa pseudoconsola, que aínda libera o que tiña, un segundo como moito: así, a espera polas sesións pechadas agarda tamén por eles, e o proceso non sae no medio dun ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9). Chegaron tres probas unitarias, unha en `window.rs` e dúas en `conpty.rs`, e unha de integración, en `tests/conpty.rs`. Na 5.1 chegou `folders.rs`, a lectura dos cartafoles do explorador de `meiga-core` ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md)): `read` le as entradas dun cartafol con `GetFileInformationByHandleEx`, en bloques de 32 KiB, coa ruta longa, e pono na orde do Explorador de Windows, coas claves de ordenación de `LCMapStringEx` na lingua do usuario, os cartafoles primeiro; e `spawn` faino nun fío propio, que remata con ela e devolve a listaxe co *ticket* da petición, e cun `Reading` que a cancela ou agarda por ela un tempo como moito; e, desde `129edac`, `Readings` garda as lecturas dun explorador, a da última petición e as anteriores, canceladas, ata que rematan os seus fíos, e ao final agarda por todas. Para iso, o `Cargo.toml` pide unha *feature* nova de `windows-sys`, `Win32_Globalization`. Chegaron dezanove probas unitarias, en `folders.rs`, con cartafoles de verdade e con rexistros feitos a man: unha desde `1370194`, que le unha raíz baleira coma un cartafol baleiro; catro desde `26d13ee`, polo que atoparon os mutantes; e tres desde `129edac`, as de `Readings`. Chegaron tamén un exemplo, `folders`, que proba o explorador a man na consola; e un *benchmark*, `listing`, que mide as maneiras de ler un cartafol e a porta da subfase, e que corre a CI. Na 5.2, para o panel do explorador ([ADR 0038](../adr/0038-o-panel-do-explorador.md)), `read` le tamén This PC, a ruta baleira por riba das raíces: as unidades, coas letras de `GetLogicalDrives`, tamén as de rede, coma cartafoles, sen ler nada delas; e o exemplo `folders` sobe desde unha raíz a This PC, e móstrao con ese nome. A lectura dos cartafoles chega con iso a `meiga.exe`, ao panel de cada xanela. Chegou unha proba unitaria, en `folders.rs`. Na 5.3 non cambiou o código do crate: chegou unha proba de integración, en `tests/fold.rs`, que compara a táboa coa que o filtro do explorador de `meiga-core` dobra as letras latinas coa normalización de Windows, `NormalizeString`: as 488 letras que Windows descompón nunha letra de ASCII e as súas marcas dóbranse a esa letra, e as súas marcas son das que o filtro deixa fóra ([ADR 0039](../adr/0039-o-filtro-do-explorador.md)).

**Responsabilidade:** a capa de plataforma. Envolve todo o que é específico de Windows: ConPTY, a detección das shells instaladas e o contorno dos seus programas, o sistema de arquivos, o portapapeis, a xanela Win32 e a xestión do DPI. Ver [Arquitectura](../arquitectura.md#2-estrutura-do-código-un-workspace-con-catro-crates).

| Arquivo | Contido |
|---|---|
| [`Cargo.toml`](#cratesmeiga-wincargotoml) | As dependencias: `meiga-core` e `windows-sys`. |
| [`src/lib.rs`](#cratesmeiga-winsrclibrs) | A raíz do crate: os módulos, os tipos que se publican e a conversión dos textos a UTF-16. |
| [`src/error.rs`](#cratesmeiga-winsrcerrorrs) | `Error`: unha chamada a Windows que fallou, e o erro que deu. |
| [`src/event.rs`](#cratesmeiga-winsrceventrs) | Os eventos da xanela, tamén os do rato, o cambio de escala e o aviso de que a xanela xa está pintada, e o *trait* `Handler`, que os recibe. Desde a subfase 2.9, tamén as mensaxes do rato no marco da xanela. Desde a 3.3, o evento dun botón que baixa onde manexa o rato Windows. Desde a 4.5, a pregunta antes de pechar a xanela. |
| [`src/keyboard.rs`](#cratesmeiga-winsrckeyboardrs) | O teclado da xanela: as mensaxes das teclas e dos seus caracteres, xuntas en eventos de tecla, e as que son para Windows. Desde a 4.2, un carácter sen tecla, coma os dun IME, baixa e sobe á vez. |
| [`src/window.rs`](#cratesmeiga-winsrcwindowrs) | A xanela, o seu DPI, tamén cando cambia, o seu título e o seu peche desde o programa, o bucle de mensaxes, o temporizador dos fotogramas, o `Waker` que a esperta desde outro fío cun número, a captura do rato, a forma do punteiro e o aviso de cando sae da xanela, se está en primeiro plano, os axustes do cursor e do rato de Windows, a caixa de mensaxe que pregunta, a que só avisa e a mensaxe de erro. Desde a subfase 2.9, a barra de título de meiga: o marco propio, o que é cada parte da barra para Windows, os botóns e o menú da xanela, a xanela máis pequena e a barra de tarefas que se oculta. Desde a 3.3, o aviso dos botóns que baixan onde manexa o rato Windows, antes de que actúe. Desde a 4.5, a xanela pecha só se o *handler* o deixa. |
| [`src/clipboard.rs`](#cratesmeiga-winsrcclipboardrs) | O portapapeis de Windows: ler e escribir texto. |
| [`src/conpty.rs`](#cratesmeiga-winsrcconptyrs) | As sesións: un programa nunha pseudoconsola, co cartafol onde empeza e o seu contorno, cos seus fíos lector e escritor, a prioridade do lector, que se pode cambiar mentres a sesión corre, e a súa entrada, que se pode usar desde calquera fío, tamén para cambiar o tamaño da pseudoconsola. Desde o mantemento M2, tamén a espera polas sesións pechadas, que fai un proceso antes de saír. Desde o mantemento M3, o fío escritor crea a pseudoconsola e o programa, e a sesión recibe mentres tanto a entrada, o tamaño e a prioridade; un programa que non arranca dío o `Output`; e `spawn`, sen `Conpty`, usa o ConPTY que está ao lado do executábel, que carga o primeiro escritor. Desde a subfase 4.5, o cartafol preferido do programa, que tenta primeiro o escritor, e o aviso de que o programa non arrancou nel, se tampouco arranca no seu; e o escritor agarda polo seu lector e, co ConPTY de Windows, polo fío que pecha a súa pseudoconsola, antes de rematar, así que a espera polas sesións pechadas agarda tamén por eles. |
| [`src/profiles.rs`](#cratesmeiga-winsrcprofilesrs) | As shells instaladas, atopadas sen lanzar ningún proceso, nos cartafoles onde as deixan os seus instaladores e no rexistro de Windows; o contorno de meiga e o cartafol do sistema. |
| [`src/folders.rs`](#cratesmeiga-winsrcfoldersrs) | Desde a subfase 5.1, a lectura dos cartafoles do explorador: as súas entradas, con `GetFileInformationByHandleEx`, na orde do Explorador de Windows, os cartafoles primeiro, nun fío propio para cada lectura, que se pode cancelar ou agardar un tempo; e as lecturas dun explorador, que se cancelan cando chega outra petición, e que se agardan todas ao final. Desde a 5.2, tamén This PC: as unidades, coas letras de `GetLogicalDrives`. |
| [`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs) | Probas de integración: programas de verdade nos dous ConPTY, tamén nun cartafol e cun contorno; e, desde o M2, unha sesión que tarda en pecharse e un proceso que agarda polas súas sesións antes de saír; e, desde o M3, o que pasa mentres o escritor crea a sesión, os programas que non arrancan, o ConPTY que está ao lado do executábel e os erros do empaquetado; e, desde a 3.1, as secuencias do título e o reinicio da pantalla, e, desde a 4.1, o que di a shell de si mesma, que o ConPTY empaquetado pasa sen cambios; e, desde a 4.5, o cartafol preferido do programa. |
| [`tests/profiles.rs`](#cratesmeiga-wintestsprofilesrs) | Probas de integración: as shells do equipo onde corren e o contorno do programa da proba. |
| [`tests/powershell.rs`](#cratesmeiga-wintestspowershellrs) | Desde a subfase 4.2, probas de integración: PowerShell 7 e Windows PowerShell coa integración de meiga, no ConPTY empaquetado e coa liña de comandos que lles dá meiga; as marcas que escribe o script arredor dos *prompts* e das ordes, co cartafol, tamén cun *prompt* do usuario, co script cargado dúas veces, cos erros que paran unha orde, coas liñas que non se poden analizar e sen PSReadLine; o que aprende delas o terminal de meiga; e PowerShell coma sen o script: o *prompt* do depurador, o texto que PSReadLine pon en vermello, a directiva Restricted e a linguaxe restrinxida. |
| [`tests/cmd.rs`](#cratesmeiga-wintestscmdrs) | Desde a subfase 4.3, probas de integración: o cmd de Windows coa integración de meiga, no ConPTY empaquetado, co perfil de cmd que atopa meiga e o `PROMPT` que lle dá meiga; as marcas que escribe ese `PROMPT` arredor de cada *prompt*, co cartafol, despois de `cd`, `pushd` e `popd`, cun *prompt* do usuario, co de meiga, coa receita do cartafol do Windows Terminal, cun script que lle engade texto, nun cmd dentro da tab e nos lotes con `echo on` e con `echo off`; e o que aprende delas o terminal de meiga. |
| [`tests/wsl.rs`](#cratesmeiga-wintestswslrs) | Desde a subfase 4.4, probas de integración: o bash da primeira distribución de WSL que atopa meiga, coa liña de comandos dunha tab e coa integración de meiga, no ConPTY empaquetado e co contorno que lle dá meiga, coa ruta do script en `MEIGA_BASH`; as marcas que escribe o script, co cartafol, tamén cun espazo, un acento e un `%`, e o código de cada orde, tamén despois de Ctrl+C; o que aprende delas o terminal de meiga; e que, sen `MEIGA_BASH`, a liña do instalador non fai nada. Sen WSL, ou sen bash 5.1 ou máis novo, din que non hai nada que comprobar. |
| [`tests/fold.rs`](#cratesmeiga-wintestsfoldrs) | Desde a subfase 5.3, unha proba de integración: a táboa do filtro do explorador de `meiga-core` fronte á normalización de Windows, coas letras latinas que Windows descompón nunha letra de ASCII e as súas marcas. |
| [`benches/listing.rs`](#cratesmeiga-winbencheslistingrs) | Desde a subfase 5.1, o *benchmark* da lectura dos cartafoles: o que custa ler un cartafol de cada maneira de Windows, e coma o le meiga, no seu fío, desde a petición ata a listaxe ordenada, cun cartafol de 5 000 entradas que fai, `System32` e os que se lle dean. |
| [`examples/conpty.rs`](#cratesmeiga-winexamplesconptyrs) | Un programa de consola que mostra o que escribe un programa nunha pseudoconsola, e envíalle o que se teclea. Desde o M2, se pecha a sesión, agarda a que remate antes de saír. Desde o M3, se o programa non arranca, dío e sae co código 2. Desde a 4.5, sae sempre desde o fío principal, despois do escritor e do lector da sesión, tamén cando falla `spawn`. |
| [`examples/field.rs`](#cratesmeiga-winexamplesfieldrs) | Desde a subfase 3.2, un programa de consola que proba a man o campo de texto de `meiga-core`: móstrao nunha liña, coas teclas da consola, que son as que recibe meiga, e copia e pega co portapapeis de Windows. |
| [`examples/folders.rs`](#cratesmeiga-winexamplesfoldersrs) | Desde a subfase 5.1, un programa de consola que proba a man o explorador de `meiga-core`, cos cartafoles que le `folders.rs`: entrar e subir, desde a 5.2 tamén a This PC, as ocultas e ler outra vez, coas teclas da consola, e o tempo de cada lectura. |

Os conceptos de Win32 (xanelas, clases, mensaxes, bucle de mensaxes) explícanse en [Tecnoloxías › Xanelas Win32](../tecnoloxias.md#22-xanelas-win32-e-o-bucle-de-mensaxes); os temporizadores, en [Tecnoloxías › Temporizadores](../tecnoloxias.md#26-temporizadores-e-a-espera-do-fío-da-interface); os avisos desde outros fíos, en [Tecnoloxías › Avisar á xanela desde outro fío](../tecnoloxias.md#36-avisar-á-xanela-desde-outro-fío-postmessage); o cursor, o foco e o título, en [Tecnoloxías › O cursor de Windows](../tecnoloxias.md#38-o-cursor-de-windows-pestanexo-tempo-e-grosor) e [› O foco e o título](../tecnoloxias.md#39-o-foco-e-o-título-da-xanela); o teclado, en [Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows); o rato, en [Tecnoloxías › O rato en Windows](../tecnoloxias.md#44-o-rato-en-windows); o portapapeis e a caixa que pregunta antes de pegar, en [Tecnoloxías › O portapapeis de Windows](../tecnoloxias.md#46-o-portapapeis-de-windows) e [› Pegar no terminal](../tecnoloxias.md#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste); o cambio de escala e a saída do punteiro, en [Tecnoloxías › A escala cambia](../tecnoloxias.md#50-a-escala-cambia-wm_dpichanged) e [› O punteiro sae da xanela](../tecnoloxias.md#51-o-punteiro-sae-da-xanela-trackmouseevent); o marco da xanela e a barra de título de meiga, en [Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título); o ConPTY, os procesos e as tubaxes, en [Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows) e [Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos), e o cambio do tamaño dunha pseudoconsola, en [Tecnoloxías › Cambiar o tamaño do ConPTY](../tecnoloxias.md#48-cambiar-o-tamaño-do-conpty-o-seu-reflow-e-a-pregunta-polo-cursor); a prioridade dos fíos, en [Tecnoloxías › A prioridade dos fíos](../tecnoloxias.md#54-a-prioridade-dos-fíos-setthreadpriority); a creación das sesións fóra do fío da xanela, e os nomes dos fíos, en [Tecnoloxías › Crear os procesos fóra do fío da interface](../tecnoloxias.md#63-crear-os-procesos-fóra-do-fío-da-interface); o que fai o ConPTY cos títulos dun programa, que comproba unha proba de integración, en [Tecnoloxías › Os títulos da tab](../tecnoloxias.md#65-os-títulos-da-tab), e co que di a shell de si mesma, que comproba outra, en [Tecnoloxías › O cartafol e o prompt que di a shell](../tecnoloxias.md#68-o-cartafol-e-o-prompt-que-di-a-shell); a integración de PowerShell, que proban as probas de `tests/powershell.rs`, en [Tecnoloxías › A integración de PowerShell noutros programas](../tecnoloxias.md#69-a-integración-de-powershell-noutros-programas), e a de cmd, que proban as de `tests/cmd.rs`, en [Tecnoloxías › A integración de cmd noutros programas](../tecnoloxias.md#70-a-integración-de-cmd-noutros-programas), e a de bash, que proban as de `tests/wsl.rs`, en [Tecnoloxías › A integración de bash noutros programas](../tecnoloxias.md#71-a-integración-de-bash-noutros-programas); os eventos de tecla da consola, que le o exemplo `field`, en [Tecnoloxías › As teclas no terminal](../tecnoloxias.md#42-as-teclas-no-terminal-win32-input-mode-e-vt), e os grafemas e as palabras do campo de texto que proba, en [Tecnoloxías › Os grafemas e as palabras dun campo de texto](../tecnoloxias.md#66-os-grafemas-e-as-palabras-dun-campo-de-texto); as shells instaladas, o rexistro de Windows e o contorno e o cartafol dos programas, en [Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows); e a lectura dos cartafoles e a orde do Explorador de Windows, que proban as probas de `folders.rs`, o exemplo `folders` e o *benchmark* `listing`, en [Tecnoloxías › Os cartafoles noutros programas](../tecnoloxias.md#73-os-cartafoles-noutros-programas). O camiño dun clic, da xanela á selección, ao portapapeis ou ao programa, está en [Arquitectura › O rato, a selección e o portapapeis](../arquitectura.md#o-rato-a-selección-e-o-portapapeis); o dun cambio de tamaño, da xanela ao ConPTY, en [Arquitectura › O historial, o tamaño e o zoom](../arquitectura.md#o-historial-o-tamaño-e-o-zoom); e o dun perfil, do arquivo de configuración e das shells instaladas á sesión dunha tab, en [Arquitectura › Os perfís e a configuración](../arquitectura.md#os-perfís-e-a-configuración); e o da barra de título de meiga, do programa a Windows, en [Arquitectura › As tabs na barra de título](../arquitectura.md#as-tabs-na-barra-de-título); e o do campo de texto, en [Arquitectura › O campo de texto](../arquitectura.md#o-campo-de-texto); e o dun cartafol, do explorador ao fío que o le e de volta, en [Arquitectura › O explorador](../arquitectura.md#o-explorador). As tabs, cada unha coa súa sesión, e o que fan as que non se ven, coa prioridade do seu fío lector máis baixa, decídense no [ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md); e os perfís, coas shells que atopa meiga e o contorno e o cartafol dos seus programas, no [ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md); e a barra de tabs coma barra de título, no [ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md); e as sesións que crea o seu fío escritor, fóra do fío da xanela, no [ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md); e o campo de texto, que proba o exemplo `field`, no [ADR 0030](../adr/0030-o-campo-de-texto.md); e a integración de PowerShell, que proban as probas de `tests/powershell.rs`, no [ADR 0033](../adr/0033-a-integracion-de-powershell.md); e a de cmd, que proban as de `tests/cmd.rs`, no [ADR 0034](../adr/0034-a-integracion-de-cmd.md); e a de bash, que proban as de `tests/wsl.rs`, no [ADR 0035](../adr/0035-a-integracion-de-bash.md); e a listaxe dos cartafoles, coa súa lectura nun fío, o exemplo `folders` e o *benchmark* `listing`, no [ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md).

O crate ten 75 probas unitarias nos arquivos de `src/`, unha delas nova na 5.2, en `folders.rs` (74 desde a 5.1, que trouxo dezanove, en `folders.rs`; 55 desde a 4.5, que trouxo tres, unha en `window.rs` e dúas en `conpty.rs`; 52 desde a 3.3, que trouxo unha en `window.rs`; 51 desde o M3, que trouxo vinte, en `conpty.rs`; 31 na 2.9, que trouxo catro, dúas en `event.rs` e dúas en `window.rs`; 27 no M2, que trouxo unha en `conpty.rs`; 26 na 2.5, que trouxo unha en `conpty.rs` e dúas en `profiles.rs`; e 23 na 2.4, as mesmas ca na subfase 1.9), e 49 de integración, 50 desde a 5.3: as 25 de [`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs) (24 ata a 4.4, 23 ata a 3.3, 22 no M3, 14 ata a 2.10, 12 ata a 2.8, 10 na 2.4 e 9 na 1.9), as 2 de [`tests/profiles.rs`](#cratesmeiga-wintestsprofilesrs), novas na 2.5, as 14 de [`tests/powershell.rs`](#cratesmeiga-wintestspowershellrs), novas na 4.2, as 6 de [`tests/cmd.rs`](#cratesmeiga-wintestscmdrs), novas na 4.3, as 2 de [`tests/wsl.rs`](#cratesmeiga-wintestswslrs), novas na 4.4, e a de [`tests/fold.rs`](#cratesmeiga-wintestsfoldrs), nova na 5.3. `cargo test -p meiga-win` córreas todas. Desde o M2, `tests/conpty.rs` ten ademais `helper`, unha proba ignorada que non comproba nada: é a entrada dos programas axudantes das outras, e Cargo non a corre: cóntaa á parte (`25 passed; 1 ignored`). A 3.2 non trouxo ningunha proba: o seu exemplo, [`field`](#cratesmeiga-winexamplesfieldrs), próbase a man. A 3.3 trouxo unha, en `window.rs`, que comproba o evento novo, `FrameMouseDown`, nunha xanela sen a barra de título de meiga; a proba da barra de título de meiga compróbao tamén ([Probas](#probas-1)). A 4.1 trouxo unha de integración, en `tests/conpty.rs`, que comproba que o ConPTY empaquetado pasa sen cambios o que di a shell de si mesma. A 4.2 trouxo catorce de integración, en `tests/powershell.rs`, que corren a integración de PowerShell coas dúas PowerShell de verdade; e a proba dos caracteres sen tecla, en `keyboard.rs`, comproba tamén que un do IME baixa e sobe á vez. A 4.3 trouxo seis de integración, en `tests/cmd.rs`, que corren a integración de cmd co cmd de verdade. A 4.4 trouxo dúas de integración, en `tests/wsl.rs`, que corren a integración de bash co bash de WSL de verdade; sen WSL, coma na CI, din que non hai nada que comprobar, e pasan. A 4.5 trouxo tres: unha en `window.rs`, que comproba que a xanela se pecha só se o seu *handler* o di, e dúas en `conpty.rs`, que comproban que o escritor dunha sesión remata despois do seu lector e despois do fío que pecha a súa pseudoconsola; e unha de integración, en `tests/conpty.rs`, que comproba que un programa arranca no seu cartafol preferido, se pode, e senón no do seu `Command`; e a proba do que non vale, en `conpty.rs`, comproba tamén un cartafol preferido cun carácter nulo. A 5.1 trouxo dezanove, en `folders.rs`, a maioría con cartafoles de verdade: o que é cada entrada, a orde do Explorador, un nome que non é UTF-16 válido, un cartafol baleiro e unha raíz, unha ruta longa, os erros, unha lectura cancelada, a ruta longa que pon `verbatim` e o fío; desde `1370194`, unha raíz baleira; desde `26d13ee`, os puntos de reanálise que non son ligazóns, unha clave que non cabe no primeiro sitio, os bloques rotos e un cartafol que se renomea e se borra mentres está aberto; e desde `129edac`, as lecturas dun explorador ([Probas dos cartafoles](#probas-dos-cartafoles)). A 5.2 trouxo unha, en `folders.rs`, que comproba as raíces das unidades de This PC, cunha máscara feita a man e coas unidades de verdade. A 5.3 non trouxo ningunha unitaria: o seu código está en `meiga-core`; trouxo unha de integración, en `tests/fold.rs`, que compara a táboa do filtro do explorador coa normalización de Windows. `cargo test` compila tamén os tres exemplos, sen correlos, pero non o *benchmark*; e a CI revísaos todos con Clippy (`--all-targets`).

## `crates/meiga-win/Cargo.toml`

```toml
[package]
name = "meiga-win"
description = "Windows platform layer of meiga: ConPTY, shell profiles, file system, clipboard and Win32 windowing."
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
publish.workspace = true

[dependencies]
meiga-core.workspace = true
windows-sys = { workspace = true, features = [
    "Win32_Foundation",
    # LCMapStringEx: the sort keys of the names of the explorer, in the order
    # of the Explorer of Windows.
    "Win32_Globalization",
    "Win32_Graphics_Gdi",
    # CreateWaitableTimerExW, CreatePipe, CreateEventW, CreateJobObjectW and
    # CreateProcessW take SECURITY_ATTRIBUTES.
    "Win32_Security",
    # ReadFile and WriteFile, which take an OVERLAPPED of Win32_System_IO;
    # and the entries of the folders of the explorer.
    "Win32_Storage_FileSystem",
    # The pseudoconsole functions of kernel32: CreatePseudoConsole,
    # ResizePseudoConsole and ClosePseudoConsole.
    "Win32_System_Console",
    # The clipboard, and the global memory of its data.
    "Win32_System_DataExchange",
    # The environment of meiga, which the programs of the tabs get with a few
    # changes.
    "Win32_System_Environment",
    "Win32_System_IO",
    # The job of the programs of each pseudoconsole.
    "Win32_System_JobObjects",
    "Win32_System_LibraryLoader",
    "Win32_System_Memory",
    "Win32_System_Pipes",
    # The registry, where WSL keeps its distributions and Git for Windows its
    # folder.
    "Win32_System_Registry",
    # GetSystemDirectoryW: the folder of cmd.exe, wsl.exe and Windows
    # PowerShell.
    "Win32_System_SystemInformation",
    "Win32_System_Threading",
    "Win32_UI_HiDpi",
    "Win32_UI_Input_KeyboardAndMouse",
    "Win32_UI_WindowsAndMessaging",
] }

# What reading a folder costs (ADR 0037): cargo bench -p meiga-win --bench
# listing. Without the test harness, which needs nightly.
[[bench]]
name = "listing"
harness = false

[lints]
workspace = true
```

Os metadatos e as regras de calidade son os comúns, como en [`meiga-render`](meiga-render.md#cratesmeiga-rendercargotoml). A dependencia principal é `windows-sys`, as declaracións das APIs de Windows para Rust ([Tecnoloxías › windows-sys](../tecnoloxias.md#21-windows-sys-as-apis-de-windows-desde-rust)):

- `workspace = true`: a versión vén do `Cargo.toml` raíz ([Código › workspace](workspace.md#cargotoml-raíz)), así que todos os crates que a usen terán a mesma.
- `features`: `windows-sys` divide as APIs nos mesmos espazos de nomes que usa a documentación de Microsoft, e cada *feature* activa un deles. Só se compila o que se activa:

| *Feature* | Que trae | Que se usa |
|---|---|---|
| `Win32_Foundation` | Os tipos básicos. | `HWND`, `HANDLE`, `RECT`, `WPARAM`, `LPARAM`, `LRESULT`, `FALSE`, `TRUE`, `CloseHandle` e os resultados das esperas (`WAIT_OBJECT_0`, `WAIT_TIMEOUT` e `WAIT_FAILED`). Desde a subfase 1.8, tamén `POINT`, para o punto da roda, e a memoria global do portapapeis: o seu tipo, `HGLOBAL`, e `GlobalFree`. Desde a 2.5, `ERROR_SUCCESS` e `ERROR_MORE_DATA`, dous dos resultados das funcións do rexistro. Desde o mantemento M2, `TRUE` só o usan as probas de integración: [`wait_for_end`](#a-espera-do-fin-wait_for_end) xa non agarda por todos os obxectos á vez. Desde a 2.9, `ERROR_CLASS_ALREADY_EXISTS`, o erro de `RegisterClassExW` cunha clase xa rexistrada ([`create`](#windowcreate)). Desde o mantemento M3, nas probas unitarias de `conpty.rs`, `LocalFree`, que libera o nome dun fío que dá `GetThreadDescription`. Desde a subfase 5.1, en [`folders.rs`](#cratesmeiga-winsrcfoldersrs), `INVALID_HANDLE_VALUE`, o que dá `CreateFileW` se falla; `GetLastError`, co que a lectura le o erro de `GetFileInformationByHandleEx`, e os erros que mira: `ERROR_NO_MORE_FILES`, `ERROR_FILE_NOT_FOUND`, desde `1370194`, `ERROR_INVALID_PARAMETER`, `ERROR_DIRECTORY`, `ERROR_CANCELLED` e `ERROR_INSUFFICIENT_BUFFER`; e, nas súas probas, `ERROR_ACCESS_DENIED`. |
| `Win32_Globalization` | As linguas e as súas regras: as ordes, os formatos, as conversións entre textos… | Desde a subfase 5.1, `LCMapStringEx`, coas opcións `LCMAP_SORTKEY` e `SORT_DIGITSASNUMBERS`: as claves de ordenación dos nomes do explorador, na orde do Explorador de Windows, coma di o seu comentario ([`sort_key`](#a-clave-dun-nome-sort_key)). Desde a 5.3, nunha proba de integración, `NormalizeString` e `NormalizationD`, a forma descomposta dunha letra, coa que se compara a táboa do filtro do explorador ([`tests/fold.rs`](#cratesmeiga-wintestsfoldrs)). |
| `Win32_Graphics_Gdi` | GDI, a API clásica de debuxo. | `BeginPaint`, `EndPaint`, `InvalidateRect`, `ValidateRect` e `UpdateWindow`. Desde a 1.8, tamén `ScreenToClient`, que pasa o punto da roda á área cliente. Desde a 2.9, `MonitorFromRect`, `GetMonitorInfoW`, `MONITORINFO` e `MONITOR_DEFAULTTONEAREST`, o monitor da xanela maximizada ([a barra de tarefas que se oculta](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)); e `ClientToScreen`, que pasa un punto da área cliente á pantalla, para o menú que abre Alt+Espazo ([`screen_point`](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)) e nas probas. |
| `Win32_Security` | A seguridade dos obxectos de Windows. | Nada directamente: `CreateWaitableTimerExW`, `CreatePipe`, `CreateEventW`, `CreateJobObjectW` e `CreateProcessW` reciben uns `SECURITY_ATTRIBUTES`, e `windows-sys` só declara cada función se existen os tipos que usa. Por iso vai co comentario. |
| `Win32_Storage_FileSystem` | Os arquivos e o que se le e escribe coma eles. | `ReadFile` e `WriteFile`, para as tubaxes, desde a subfase 1.4; e, desde a 2.5, `GetFileAttributesW`, `INVALID_FILE_ATTRIBUTES` e `FILE_ATTRIBUTE_DIRECTORY`, que din se un programa existe ([`is_file`](#is_file)). Desde a 5.1, as entradas dos cartafoles do explorador, coma di agora o comentario ([`read`](#ler-un-cartafol-read) e [`open`](#abrir-o-cartafol-open)): `CreateFileW`, co dereito `FILE_LIST_DIRECTORY`, os modos `FILE_SHARE_READ`, `FILE_SHARE_WRITE` e `FILE_SHARE_DELETE`, `OPEN_EXISTING` e `FILE_FLAG_BACKUP_SEMANTICS`; `GetFileInformationByHandleEx`, coas clases `FileFullDirectoryRestartInfo` e `FileFullDirectoryInfo` e a estrutura dos seus rexistros, `FILE_FULL_DIR_INFO`; e os atributos `FILE_ATTRIBUTE_HIDDEN` e `FILE_ATTRIBUTE_REPARSE_POINT`. Nas súas probas, `SetFileAttributesW`, que marca oculto un cartafol, e, desde `26d13ee`, `FILE_ATTRIBUTE_ARCHIVE`, o atributo dun arquivo calquera, que non é un punto de reanálise; e, no *benchmark*, `FindFirstFileExW`, `FindNextFileW`, `FindClose`, `WIN32_FIND_DATAW`, `FindExInfoBasic`, `FindExSearchNameMatch` e `FIND_FIRST_EX_LARGE_FETCH`. Desde a 5.2, `GetLogicalDrives`, as unidades de This PC ([`drives`](#this-pc-drives-e-drive_roots)). |
| `Win32_System_Console` | A consola. | `CreatePseudoConsole`, `ClosePseudoConsole`, `HPCON` e `COORD`, desde a 1.4, e `ResizePseudoConsole`, desde a 1.9. Desde o M2, nas probas de integración, `SetConsoleCtrlHandler` e `CTRL_CLOSE_EVENT`, cos que os programas axudantes atenden o peche da súa consola. Desde a 3.1, tamén nas probas de integración, `GetStdHandle`, `STD_OUTPUT_HANDLE`, `GetConsoleMode`, `SetConsoleMode`, `ENABLE_PROCESSED_OUTPUT` e `ENABLE_VIRTUAL_TERMINAL_PROCESSING`, cos que o axudante `titler` activa na súa consola o procesamento das secuencias de control, desde a 4.1 en `write_sequences`, que usa tamén o axudante `marker`. Desde a 3.2, no exemplo [`field`](#cratesmeiga-winexamplesfieldrs): a entrada da consola, con `STD_INPUT_HANDLE`, `ReadConsoleInputW`, `INPUT_RECORD`, `KEY_EVENT` e `KEY_EVENT_RECORD`; os modos que quita da entrada, `ENABLE_PROCESSED_INPUT`, `ENABLE_LINE_INPUT`, `ENABLE_ECHO_INPUT` e `ENABLE_VIRTUAL_TERMINAL_INPUT`, co seu tipo, `CONSOLE_MODE`; o ancho da consola, con `GetConsoleScreenBufferInfo` e `CONSOLE_SCREEN_BUFFER_INFO`; e, coma o `titler`, `GetStdHandle`, `STD_OUTPUT_HANDLE`, `GetConsoleMode`, `SetConsoleMode` e `ENABLE_VIRTUAL_TERMINAL_PROCESSING`. Desde a 5.1, no exemplo [`folders`](#cratesmeiga-winexamplesfoldersrs), o mesmo ca no `field`, sen `KEY_EVENT_RECORD`, e `LEFT_CTRL_PRESSED` e `RIGHT_CTRL_PRESSED`, os bits dos dous Ctrl nun evento de tecla; e, desde `8564f40`, `ENABLE_WINDOW_INPUT` e `WINDOW_BUFFER_SIZE_EVENT`, cos que a consola lle avisa dos seus cambios de tamaño. |
| `Win32_System_DataExchange` | O intercambio de datos entre programas, coma o portapapeis. | `OpenClipboard`, `CloseClipboard`, `EmptyClipboard`, `GetClipboardData` e `SetClipboardData`, desde a subfase 1.8. |
| `Win32_System_Environment` | As variábeis de contorno. | `GetEnvironmentStringsW` e `FreeEnvironmentStringsW`, desde a subfase 2.5: o bloque co contorno de meiga ([`environment`](#environment)). |
| `Win32_System_IO` | A E/S solapada. | Nada directamente: `ReadFile` e `WriteFile` reciben un `OVERLAPPED`, que meiga pasa nulo. O comentario de `Win32_Storage_FileSystem` explícao. |
| `Win32_System_JobObjects` | Os *jobs*, que agrupan procesos. | `CreateJobObjectW`, `SetInformationJobObject`, `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, `JOB_OBJECT_LIMIT_BREAKAWAY_OK`, `QueryInformationJobObject`, `JOBOBJECT_BASIC_PROCESS_ID_LIST` e `TerminateJobObject`, desde a 1.4. Desde o M2, nas probas de integración, tamén `AssignProcessToJobObject`, `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, `JobObjectBasicAccountingInformation` e `JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`: o *job* dunha proba, que conta os seus programas e remata os que queden. |
| `Win32_System_LibraryLoader` | A carga de DLL e módulos. | `GetModuleHandleW` e, desde a 1.4, `LoadLibraryExW`, `GetProcAddress` e as opcións da busca das DLL. Desde a 2.9, tamén para `shell32.dll` ([`app_bar_message`](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)). |
| `Win32_System_Memory` | A memoria: a global, a virtual, os *heaps*… | `GlobalAlloc`, `GlobalLock`, `GlobalSize`, `GlobalUnlock` e `GMEM_MOVEABLE`, desde a 1.8: a memoria onde vai o texto do portapapeis. |
| `Win32_System_Pipes` | As tubaxes. | `CreatePipe`, desde a 1.4. |
| `Win32_System_Registry` | O rexistro de Windows. | Desde a subfase 2.5, `RegOpenKeyExW`, `RegEnumKeyExW`, `RegGetValueW` e `RegCloseKey`, co tipo das chaves, `HKEY`, as dúas raíces que le meiga, `HKEY_CURRENT_USER` e `HKEY_LOCAL_MACHINE`, o dereito `KEY_ENUMERATE_SUB_KEYS` e as opcións `RRF_RT_REG_SZ` e `RRF_RT_REG_DWORD`, que din que tipo de valor se le: as distribucións de WSL e o cartafol de Git for Windows ([`profiles.rs`](#cratesmeiga-winsrcprofilesrs)). |
| `Win32_System_SystemInformation` | A información do sistema: a súa versión, o hardware, os seus cartafoles… | `GetSystemDirectoryW`, desde a 2.5: o cartafol do sistema ([`system_folder`](#system_folder)). |
| `Win32_System_Threading` | Fíos, procesos e obxectos de sincronización. | O temporizador: `CreateWaitableTimerExW`, `SetWaitableTimer`, `CancelWaitableTimer` e `INFINITE`. Desde a 1.4, tamén os procesos e os eventos: `CreateProcessW`, `STARTUPINFOEXW`, a lista de atributos e os seus dous atributos, `OpenProcess` e `PROCESS_SYNCHRONIZE`, `CreateEventW`, `SetEvent`, as esperas e `GetExitCodeProcess`. A estrutura dos límites estendidos dos *jobs* tamén a necesita, porque leva uns `IO_COUNTERS`. Desde a 2.2, a prioridade dos fíos: `SetThreadPriority`, o tipo `THREAD_PRIORITY` e as dúas prioridades que usa meiga, `THREAD_PRIORITY_NORMAL` e `THREAD_PRIORITY_BELOW_NORMAL`, coas que cambia a do fío lector dunha sesión; e, nas probas de integración, `GetCurrentThread` e `GetThreadPriority`, coas que a le. Desde a 2.5, `CREATE_UNICODE_ENVIRONMENT`, a opción de `CreateProcessW` para un bloque do contorno en UTF-16. Desde o M3, os nomes dos fíos: `SetThreadDescription`, co que o escritor dunha sesión lles pon aos seus dous fíos o número do programa, e `GetCurrentThread`, co que un fío se nomea a si mesmo ([os nomes dos fíos](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)); nas probas unitarias, `GetThreadDescription`, que le o nome dun fío; e, nas probas de integración, `OpenProcess`, `PROCESS_QUERY_LIMITED_INFORMATION`, `QueryFullProcessImageNameW` e `PROCESS_NAME_WIN32`, cos que `image_name` le o nome do programa dun proceso. Desde a 5.1, `WaitForSingleObject`, co que [`Reading::finish`](#cancelar-e-agardar-cancel-ended-finish-e-drop) agarda polo fío dunha lectura; e, no exemplo `folders`, `CreateEventW`, `SetEvent`, `WaitForMultipleObjects` e `INFINITE`, o evento que activa o fío dunha lectura e a espera por el e polas teclas. |
| `Win32_UI_HiDpi` | A escala e o DPI. | `GetDpiForWindow`, desde a subfase 1.3. Desde a 2.9, `GetSystemMetricsForDpi`, o marco de Windows a un DPI ([`frame`](#window_dpi-e-frame)). |
| `Win32_UI_Input_KeyboardAndMouse` | O teclado e o rato. | `SetCapture`, `GetCapture` e `ReleaseCapture`, que capturan o rato; desde a subfase 1.7, o teclado: `GetKeyboardState`, `ToUnicodeEx`, `GetKeyboardLayout`, `MapVirtualKeyW` e os códigos de tecla virtual (`VK_…`); desde a 1.8, `GetKeyState`, que di se Alt está premido cos eventos do rato, e `GetDoubleClickTime`; e, desde a 1.9, `TrackMouseEvent`, coa súa estrutura, `TRACKMOUSEEVENT`, e `TME_LEAVE`, que piden o aviso de cando o punteiro sae da xanela. Desde a 2.9, `TME_NONCLIENT`, o aviso de cando sae das partes da xanela que non son área cliente ([`track_mouse_leave`](#windowtrack_mouse_leave)), e `VK_SHIFT` e `VK_CONTROL`, coas que a xanela pregunta polas teclas modificadoras nas mensaxes do rato no marco. |
| `Win32_UI_WindowsAndMessaging` | As xanelas, as mensaxes, os temporizadores das xanelas, os cursores e as caixas de mensaxe. | O resto. |

Algunhas constantes defínense no propio código en vez de activar a súa *feature*, que traería milleiros de declaracións por uns poucos números: os bits dos botóns e das teclas modificadoras nas mensaxes do rato (`MK_LBUTTON`…), de `Win32_System_SystemServices` (ver [`event.rs`](#cratesmeiga-winsrceventrs)); desde a subfase 1.8, o formato do texto no portapapeis, `CF_UNICODETEXT`, de `Win32_System_Ole` (ver [`clipboard.rs`](#cratesmeiga-winsrcclipboardrs)); e, desde a 1.9, a mensaxe que chega cando o punteiro sae da xanela, `WM_MOUSELEAVE`, de `Win32_UI_Controls` (ver [`decode`](#decode)); e, desde o M2, os obxectos que agarda como moito `WaitForMultipleObjects`, `MAXIMUM_WAIT_OBJECTS`, tamén de `Win32_System_SystemServices` (ver [`conpty.rs`](#constantes-e-tipos)); e, desde a 2.9, a estrutura `APPBARDATA` e as constantes de `SHAppBarMessage` (`ABM_GETSTATE`…), de `Win32_UI_Shell` (ver [a barra de tarefas que se oculta](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)). Outra, `WHEEL_PAGE`, o `WHEEL_PAGESCROLL` de Windows, non está en `windows-sys` (ver [`mouse_settings`](#mousesettings-e-mouse_settings)); nin, desde a 5.1, `NAME_SURROGATE`, o bit das etiquetas dos puntos de reanálise que nomean outra entrada, que Windows dá coa macro de C `IsReparseTagNameSurrogate` (ver [`folders.rs`](#as-constantes-block-header-e-name_surrogate)). O tipo `HRESULT` está en `windows_sys::core`, que non necesita ningunha *feature*, coma `BOOL`, que usan desde o M2 as probas de integración, e `PWSTR`, o texto que dá `GetThreadDescription` nas probas unitarias de `conpty.rs`, desde o M3.

A subfase 1.6 non necesitou ningunha *feature* nova: `PostMessageW`, `SetWindowTextW`, `GetCaretBlinkTime`, `SystemParametersInfoW`, `WM_APP` e as mensaxes do foco están todas en `Win32_UI_WindowsAndMessaging`. A 1.7 tampouco: as funcións do teclado están en `Win32_UI_Input_KeyboardAndMouse`, que xa estaba pola captura do rato, e as súas mensaxes (`WM_KEYUP`, `WM_CHAR`…) e `PeekMessageW`, en `Win32_UI_WindowsAndMessaging`. A 1.8 necesitou dúas, para o portapapeis: `Win32_System_DataExchange`, coas súas funcións, e `Win32_System_Memory`, coa memoria global onde vai o texto. O resto xa estaba nas que había: as mensaxes do rato, `WM_SETCURSOR`, `SetCursor`, `GetForegroundWindow`, as medidas do dobre clic e as preferencias da roda (`SM_CXDOUBLECLK`, `SPI_GETWHEELSCROLLLINES`…) e as opcións das caixas de mensaxe, en `Win32_UI_WindowsAndMessaging`; `GetKeyState` e `GetDoubleClickTime`, en `Win32_UI_Input_KeyboardAndMouse`; e `ScreenToClient`, en `Win32_Graphics_Gdi`. A 1.9 non necesitou ningunha: `ResizePseudoConsole` está en `Win32_System_Console`, coas outras funcións das pseudoconsolas; `TrackMouseEvent`, en `Win32_UI_Input_KeyboardAndMouse`, coma a captura do rato; e as funcións que usa a proba do cambio de escala, `SendMessageW` e `GetWindowRect`, en `Win32_UI_WindowsAndMessaging`. A 2.2 tampouco: `SetThreadPriority`, as prioridades dos fíos, `GetCurrentThread` e `GetThreadPriority` están en `Win32_System_Threading`, coas outras funcións dos fíos; e `WM_CLOSE`, a mensaxe coa que o programa pecha a xanela, en `Win32_UI_WindowsAndMessaging`, coas outras mensaxes. A 2.3 e a 2.4 non cambiaron o crate. A 2.5 necesitou tres, coma din os seus comentarios: `Win32_System_Environment`, para o contorno de meiga, que reciben os programas das tabs con poucos cambios; `Win32_System_Registry`, para o rexistro, onde WSL garda as súas distribucións e Git for Windows o seu cartafol; e `Win32_System_SystemInformation`, para `GetSystemDirectoryW`, o cartafol de `cmd.exe`, `wsl.exe` e Windows PowerShell. O resto xa estaba: `GetFileAttributesW`, en `Win32_Storage_FileSystem`, coma `ReadFile`; `ERROR_SUCCESS` e `ERROR_MORE_DATA`, en `Win32_Foundation`; e `CREATE_UNICODE_ENVIRONMENT`, en `Win32_System_Threading`, con `CreateProcessW`. A 2.6, a 2.7 e a 2.8 non cambiaron o crate. O M2 non necesitou ningunha *feature* nova: `WaitForMultipleObjects` xa estaba en `Win32_System_Threading`; e o que usan as súas probas de integración, en `Win32_System_Console`, coas funcións das pseudoconsolas, en `Win32_System_JobObjects`, coas dos *jobs*, e en `Win32_Foundation`. A 2.9 tampouco: as mensaxes do marco, `WM_GETMINMAXINFO`, `WM_SYSCOMMAND`, as respostas de `WM_NCHITTEST`, o menú da xanela e as súas ordes, `SWP_FRAMECHANGED`, `IsZoomed`, `GetCursorPos`, `WindowFromPoint` e `GetWindowRect` están en `Win32_UI_WindowsAndMessaging`; `GetSystemMetricsForDpi`, en `Win32_UI_HiDpi`, con `GetDpiForWindow`; `TME_NONCLIENT`, en `Win32_UI_Input_KeyboardAndMouse`, con `TME_LEAVE`; o monitor da xanela, en `Win32_Graphics_Gdi`; e `ERROR_CLASS_ALREADY_EXISTS`, en `Win32_Foundation`. `Win32_UI_Shell`, a de `SHAppBarMessage`, non: meiga carga a función ela mesma, e define a súa estrutura e as súas constantes. A 2.10 non cambiou o crate. O M3 non necesitou ningunha *feature* nova: `SetThreadDescription`, `GetThreadDescription` e `QueryFullProcessImageNameW` están en `Win32_System_Threading`, coas outras funcións dos fíos e dos procesos; e `LocalFree`, en `Win32_Foundation`. A 3.1 tampouco: o que usa a súa proba de integración para o modo da consola está en `Win32_System_Console`, coas funcións das pseudoconsolas. A 3.2 tampouco: o exemplo `field` usa a consola, en `Win32_System_Console`; a espera coas mensaxes, `MsgWaitForMultipleObjects`, `PeekMessageW` e `DispatchMessageW`, en `Win32_UI_WindowsAndMessaging`, coma o bucle de mensaxes da xanela; `HANDLE` e `WAIT_OBJECT_0`, en `Win32_Foundation`; e `INFINITE`, en `Win32_System_Threading`. A 3.3 tampouco: as mensaxes dos botóns que baixan no marco, que a xanela trata tamén sen a barra de título de meiga (`WM_NCLBUTTONDOWN`…), están en `Win32_UI_WindowsAndMessaging`, coas outras mensaxes do marco. A 4.1 tampouco: o axudante novo da súa proba de integración, `marker`, usa o mesmo ca `titler`. A 4.2 tampouco: o teclado, que envía tamén o evento de subir dos caracteres sen tecla, non chama a nada novo, e as súas probas de integración, as de PowerShell, non usan `windows-sys`. A 4.3 non cambiou o crate, e as súas probas de integración, as de cmd, tampouco usan `windows-sys`. A 5.1 necesitou unha, `Win32_Globalization`, coma di o seu comentario: `LCMapStringEx`, coas súas opcións, as claves de ordenación dos nomes do explorador, na orde do Explorador de Windows. O resto xa estaba: abrir un cartafol e ler as súas entradas, en `Win32_Storage_FileSystem`, coma `ReadFile`, e por iso o seu comentario di agora que tamén trae as entradas dos cartafoles do explorador; os erros, en `Win32_Foundation`; e a espera polo fío dunha lectura e, no exemplo `folders`, o evento, en `Win32_System_Threading`.

**As DLL.** Cada función de `windows-sys` di de que DLL vén, e `meiga.exe` importa as DLL das funcións que usa. As do rexistro (`RegOpenKeyExW`, `RegEnumKeyExW`, `RegGetValueW` e `RegCloseKey`) están en `advapi32.dll`, que `meiga.exe` non importaba ata a 2.5; as outras funcións novas, `GetEnvironmentStringsW`, `FreeEnvironmentStringsW`, `GetSystemDirectoryW` e `GetFileAttributesW`, en `kernel32.dll`, coma as dos procesos e as tubaxes. Desde a 2.5, [`check-imports.ps1`](ferramentas.md#toolscheck-importsps1) mostra `meiga.exe imports: kernel32.dll, dwrite.dll, ntdll.dll, oleaut32.dll, combase.dll, api-ms-win-core-synch-l1-2-0.dll, gdi32.dll, user32.dll, advapi32.dll`: todas son do sistema ([Código › meiga](meiga.md#comprobacións-feitas)). A 2.9 non engade ningunha: as súas funcións novas están en `user32.dll`, coma as outras das xanelas, tamén as do monitor e `GetSystemMetricsForDpi`. `SHAppBarMessage` está en `shell32.dll`, que non vai na táboa de importacións: meiga cárgaa mentres corre, só do cartafol do sistema, e só a primeira vez que se maximiza unha xanela ([`app_bar_message`](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)). `dwmapi.dll` segue sen cargarse: meiga non estende o marco do DWM na área cliente ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 11). O M3 tampouco engade ningunha: `SetThreadDescription` está en `kernel32.dll`, coma as outras funcións dos fíos. A 5.1 tampouco: `CreateFileW`, `GetFileInformationByHandleEx` e `LCMapStringEx` están en `kernel32.dll`, e `meiga.exe` non as importa ata a 5.2, que usa a lectura.

**`[[bench]]`**, desde a 5.1: o *benchmark* da lectura dos cartafoles, [`benches/listing.rs`](#cratesmeiga-winbencheslistingrs), que se executa con `cargo bench -p meiga-win --bench listing`, coma di o comentario. `harness = false` quítalle o arnés das probas, que nos *benchmarks* só funciona con Rust *nightly*: é un programa co seu `main`, que mide el mesmo, coma o do escáner de `meiga-core` ([Código › meiga-core › `Cargo.toml`](meiga-core.md#cratesmeiga-corecargotoml)). Non necesita ningunha dependencia nova: usa o crate, coma un exemplo, e as *features* de `windows-sys` que xa ten.

## `crates/meiga-win/src/lib.rs`

```rust
//! Windows platform layer of meiga.
//!
//! Wraps ConPTY, the discovery of the shells and the environment of their
//! programs, the file system, the clipboard, the Win32 window and DPI
//! handling. Every `unsafe` block in this crate must
//! explain why it is sound in a `// SAFETY:` comment.

pub mod clipboard;
pub mod conpty;
mod error;
pub mod event;
pub mod folders;
mod keyboard;
pub mod profiles;
pub mod window;

pub use error::Error;
// The handles of a window and of a device context, which the binary passes
// from this crate to meiga-render. They are raw pointers: copying them is
// safe, and only the functions of Windows use them.
pub use windows_sys::Win32::Foundation::HWND;
pub use windows_sys::Win32::Graphics::Gdi::HDC;

/// Converts `text` to the null-terminated UTF-16 that the `W` functions of
/// Windows expect.
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
```

- A documentación do crate lembra a súa regra principal: este é o lugar con máis código `unsafe` do proxecto, e cada bloque ten que explicar por que é seguro. Clippy compróbao (`undocumented_unsafe_blocks`, ver [Tecnoloxías › *Lints*](../tecnoloxias.md#7-lints-rustc-e-clippy)). Desde a subfase 2.5, di tamén o que fai o crate coas shells: atopalas e preparar o contorno dos seus programas.
- `mod error;` declara o módulo `error` (`src/error.rs`) sen `pub`: é privado.
- `pub use error::Error;` publica o tipo `Error` na raíz do crate. Os outros crates escriben `meiga_win::Error`, e non `meiga_win::error::Error`: o módulo só contén ese tipo, e non achega nada ao nome.
- `pub mod clipboard;`, `pub mod conpty;`, `pub mod event;`, `pub mod folders;`, `pub mod profiles;` e `pub mod window;` declaran os seis módulos públicos: `meiga_win::clipboard::read_text`, `meiga_win::conpty::Conpty`, `meiga_win::event::Event`, `meiga_win::folders::spawn`, `meiga_win::profiles::detect`, `meiga_win::window::Window`. `conpty` existe desde a subfase 1.4; `clipboard`, desde a 1.8; `profiles`, desde a 2.5; e `folders`, desde a 5.1. Os seus tipos e funcións non se publican na raíz, coma `Error`: os outros crates nómeanos co seu módulo, coma `meiga_win::conpty::Command`, desde a 2.5 o que corre unha sesión, ou `meiga_win::profiles::environment`.
- `mod keyboard;`, desde a subfase 1.7, é privado coma `error`: só o usa a xanela, e os outros crates reciben as teclas coma eventos.
- **`HWND` e `HDC`.** O programa (`meiga`) recibe destes tipos de `meiga-win` e pásaos a `meiga-render`, que presenta o *framebuffer* na xanela. Publicalos eiquí permite que o programa os nomee sen depender de `windows-sys`. En `windows-sys`, os dous son o mesmo tipo, `*mut c_void`, un punteiro sen tipo: copialos é seguro, e só os usan as funcións de Windows, sempre dentro dos crates que teñen `unsafe`. Por iso o programa segue con `#![forbid(unsafe_code)]`.
- **`wide`.** As funcións de Windows que rematan en `W` (de *wide*) usan textos en UTF-16 rematados nun 0, como en C. Os textos de Rust son UTF-8 e levan a súa lonxitude, sen 0 ao final. `encode_utf16()` dá as unidades UTF-16 do texto, `.chain(Some(0))` engade o 0 ao final e `collect()` xúntaas nun `Vec<u16>`. Quen chama ten que manter o vector vivo mentres Windows usa o punteiro (`as_ptr()`). Ata a subfase 1.3 estaba en `window.rs`; desde a 1.4 está eiquí, porque tamén a usa `conpty.rs`. Desde a 5.1, úsaa tamén `folders.rs`, coa ruta de cada cartafol que le. Con `pub(crate)`, véna todos os módulos do crate, pero non os outros crates.

## `crates/meiga-win/src/error.rs`

```rust
//! Errors from Windows API calls.

use std::{fmt, io};

use windows_sys::core::HRESULT;

/// A Windows API call that failed.
#[derive(Debug)]
pub struct Error {
    function: &'static str,
    os_error: Option<io::Error>,
}

impl Error {
    /// Builds the error of `function` from the last error code of the calling
    /// thread (`GetLastError`), so it must be called right after the failure.
    pub(crate) fn last(function: &'static str) -> Self {
        let error = io::Error::last_os_error();
        // Some functions (GDI, for example) fail without setting an error
        // code, and "The operation completed successfully" would mislead.
        let os_error = (error.raw_os_error() != Some(0)).then_some(error);
        Self { function, os_error }
    }

    /// Builds the error of `function` from `error`.
    pub(crate) fn new(function: &'static str, error: io::Error) -> Self {
        Self {
            function,
            os_error: Some(error),
        }
    }

    /// Builds the error of `function` from the `HRESULT` that it returned.
    pub(crate) fn hresult(function: &'static str, result: HRESULT) -> Self {
        // The HRESULTs of facility 7 (FACILITY_WIN32) carry a Windows error
        // code in their low 16 bits, which has a message of its own.
        let code = result as u32;
        let error = if code & 0xffff_0000 == 0x8007_0000 {
            io::Error::from_raw_os_error((code & 0xffff) as i32)
        } else {
            io::Error::other(format!("HRESULT 0x{code:08X}"))
        };
        Self::new(function, error)
    }

    /// The error that Windows gave, if it gave one: for example, the one of
    /// `CreateProcessW` when the program does not exist, of kind
    /// [`io::ErrorKind::NotFound`].
    pub fn os_error(&self) -> Option<&io::Error> {
        self.os_error.as_ref()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.os_error {
            Some(error) => write!(f, "{} failed: {error}", self.function),
            None => write!(f, "{} failed", self.function),
        }
    }
}

impl std::error::Error for Error {}
```

As funcións de Windows non devolven un `Result`, coma as de Rust. Cada unha indica que fallou á súa maneira (un *handle* nulo, un 0, un -1…) e deixa un **código de erro** nunha variábel de cada fío, que se le con `GetLastError`. `Error` garda que función fallou e ese código.

- `function: &'static str`: o nome da función, por exemplo `"CreateWindowExW"`. `&'static str` é unha referencia a un texto que existe durante todo o programa, como os literais entre comiñas: non hai que copialo nin liberalo.
- `io::Error::last_os_error()`, da biblioteca estándar, le `GetLastError` e devolve un erro de Rust co código e co texto que dá Windows para el (no idioma de Windows), por exemplo `Access is denied. (os error 5)`.
- `pub(crate)`: só este crate pode crear erros. Hai que chamar a `last` xusto despois do fallo, porque calquera outra chamada a Windows pode cambiar o código.
- **O código 0.** Algunhas funcións, como as de GDI, poden fallar sen deixar ningún código. Entón `GetLastError` devolve 0, que significa «The operation completed successfully», e a mensaxe sería contraditoria. Nese caso gárdase `None`:
  - `raw_os_error()` devolve o número do código (`Some(0)` para o 0);
  - `condición.then_some(valor)` devolve `Some(valor)` se a condición é certa e `None` se non.
- `#[derive(Debug)]`: permite mostrar o erro con `{:?}`, como esixe o *trait* `std::error::Error`.
- `Display` é o texto para as persoas, por exemplo `RegisterClassExW failed: Class already exists. (os error 1410)`, ou só `SetTimer failed` se non hai código. É o texto que mostra a mensaxe de erro de meiga.
- `impl std::error::Error for Error {}` converte o tipo nun erro estándar de Rust, que funciona con `?` e con `Box<dyn std::error::Error>`. Non implementa `source()`, que serve para encadear un erro coa súa causa: o texto de Windows xa vai na mensaxe, e repetiríase ao mostrar a cadea de erros.

Desde a subfase 1.4, hai outras dúas maneiras de crear un `Error`, para as sesións de [ConPTY](#cratesmeiga-winsrcconptyrs):

- **`new`**: un erro que non vén de `GetLastError`. Por exemplo, cando non se pode crear un fío (a biblioteca estándar devolve un `io::Error`), ou cando o propio módulo rexeita algo antes de chamar a Windows: un tamaño que non cabe, unha liña de comandos cun carácter nulo ou un arquivo que falta e, desde a subfase 2.5, un cartafol cun carácter nulo ou un bloque do contorno que non remata en dous nulos. O nome é o da función que fallaría, para que a mensaxe diga en que paso foi: `LoadLibraryExW failed: …\conpty.dll does not exist`. Desde a subfase 5.1, `folders.rs` fai con el os erros de `GetFileInformationByHandleEx`, cuxo código le antes con `GetLastError` para saber se é o fin das entradas ([`ended`](#o-fin-das-entradas-ended)), e o dun fío que non se pode crear, co nome `CreateThread`.
- **`hresult`**: as funcións que crean unha pseudoconsola e, desde a subfase 1.9, as que lle cambian o tamaño non deixan o erro en `GetLastError`, senón que devolven un **`HRESULT`**: un número de 32 bits que, se é negativo, indica un erro. Os 16 bits de abaixo son o código, e os bits 16–26, a *facility*, que di de onde vén o código. Os da *facility* 7 (`FACILITY_WIN32`) levan dentro un código de erro de Windows: `0x80070057` é o erro 87, `ERROR_INVALID_PARAMETER`, que con este formato se chama `E_INVALIDARG`.
  - `result as u32` le os mesmos 32 bits sen signo, onde as máscaras en hexadecimal son máis claras.
  - `code & 0xffff_0000 == 0x8007_0000` comproba que é un erro (o bit 31) da *facility* 7. Para eses, `from_raw_os_error` dá o mesmo texto que daría `GetLastError` co código 87.
  - Os demais móstranse como número: por exemplo, `HRESULT 0x8000FFFF` (`E_UNEXPECTED`).

Desde a subfase 1.6, **`os_error`** deixa ver o erro que garda o `Error`, para que quen o recibe poida decidir segundo a causa, e non só mostrala. Ata a 2.4, o programa usábao ao lanzar a shell: se PowerShell 7 non estaba instalado, `CreateProcessW` non atopaba `pwsh` e fallaba co erro 2, `ERROR_FILE_NOT_FOUND`, que a biblioteca estándar clasifica como `io::ErrorKind::NotFound`; entón meiga probaba con Windows PowerShell ([Tecnoloxías › A liña de comandos](../tecnoloxias.md#40-a-liña-de-comandos-en-windows)). Desde a 2.5, meiga atopa as shells antes de lanzalas, coas súas rutas completas ([`profiles.rs`](#cratesmeiga-winsrcprofilesrs)), e se un programa non arranca, a súa tab mostra o erro ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)): o programa deixou de usalo. Desde o mantemento M3 úsao outra vez, para mostrar unha segunda liña cando o que non existe é o cartafol do programa, o erro 267, `ERROR_DIRECTORY`, coma o Windows Terminal ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 4). Úsano tamén as probas: as de integración miran o código do erro de `CreateProcessW` cando non existen o programa ou o seu cartafol, e os de `Conpty::bundled` ([`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs)); e as unitarias de `conpty.rs`, o dun ConPTY que non crea a pseudoconsola ([Probas](#probas-2)); e, desde a 5.1, as de `folders.rs`, o de cada erro da lectura dun cartafol ([Probas dos cartafoles](#probas-dos-cartafoles)).

- Ao contrario que os outros métodos, é `pub`: os outros crates poden ler a causa dun erro, pero seguen sen poder crear erros.
- `as_ref()` converte o `&Option<io::Error>` do campo nun `Option<&io::Error>`: dá unha referencia ao erro, sen copialo nin sacalo do `Error`. Tampouco se podería devolver unha copia, porque `io::Error` non implementa `Clone`.
- Devolve `None` cando Windows non deu ningún código (o código 0 de `last`). Cos erros de `new` e `hresult`, devolve o `io::Error` que recibiron, que non sempre vén de Windows: o dun arquivo do ConPTY que falta, por exemplo, tamén é `NotFound`.
- **Un método, e non `source()`.** Con `source()`, o texto de Windows sairía dúas veces ao mostrar a cadea de erros, como se explica arriba. `os_error` dálle a causa só a quen a pide.

**Proba.** `hresults_of_windows_errors_keep_their_error_code`: `0x80070057` dá unha mensaxe que empeza por `CreatePseudoConsole failed: ` e remata en `(os error 87)` (o texto do medio depende do idioma de Windows), e `0x8000FFFF` dá `CreatePseudoConsole failed: HRESULT 0x8000FFFF`.

`meiga-render` ten o seu propio `Error`, igual, para as funcións de GDI (ver [Código › meiga-render](meiga-render.md#cratesmeiga-rendersrcerrorrs)): os dous crates non dependen un do outro.

## `crates/meiga-win/src/event.rs`

O que lle pasa á xanela, traducido das mensaxes de Windows a tipos de Rust, e o *trait* que recibe eses eventos. Este módulo non ten `unsafe` (`#![forbid(unsafe_code)]`): só le números. Desde a subfase 1.6 define tamén [`WM_WAKE`](#wm_wake), a mensaxe coa que outro fío esperta a xanela, que desde a 2.2 leva un número; desde a 1.8, os eventos do rato teñen os tres botóns, a roda e as teclas modificadoras ([Tecnoloxías › O rato en Windows](../tecnoloxias.md#44-o-rato-en-windows)); e desde a 1.9, hai dous eventos máis: o cambio de escala, que chega antes ca o tamaño novo da xanela ([Tecnoloxías › A escala cambia](../tecnoloxias.md#50-a-escala-cambia-wm_dpichanged)), e a saída do punteiro ([Tecnoloxías › O punteiro sae da xanela](../tecnoloxias.md#51-o-punteiro-sae-da-xanela-trackmouseevent)); e desde a 2.5, outro, `Shown`, cando a xanela xa está na pantalla e pintada. Desde a 2.9, coa barra de título de meiga, este módulo traduce tamén as mensaxes do rato no marco da xanela ([`decode_nonclient`](#nonclient-decode_nonclient-e-point)), mentres que a saída do punteiro xa non a traduce `decode`, senón que a trata a xanela ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)). Desde a 3.3, hai outro evento, `FrameMouseDown`: un botón baixou onde manexa o rato Windows, coa barra de título de meiga ou sen ela, e Windows actúa cando volta o *handler* ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5). Desde a 4.5, o *trait* ten un terceiro método, `close_requested`, cun corpo por defecto: a xanela pregúntalle se se pecha, para que o programa poida preguntarlle antes ao usuario ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 8).

### `Handler`

```rust
/// An error from the code that handles the events. It ends the message loop.
pub type HandlerError = Box<dyn StdError>;

pub trait Handler {
    /// Something happened in the window.
    fn event(&mut self, window: &Window, event: Event) -> Result<(), HandlerError>;

    /// Windows asks to paint `area` of the window in `dc`, for example
    /// because it is shown for the first time or because it grew.
    fn paint(&mut self, window: &Window, dc: HDC, area: Rect) -> Result<(), HandlerError>;

    /// The window is asked to close: by the user, with its button, Alt+F4,
    /// or its menu or the one of the taskbar, or by the handler, with
    /// [`Window::close`]. Returns whether it closes; otherwise it stays as it
    /// was. By default, it closes.
    fn close_requested(&mut self, window: &Window) -> Result<bool, HandlerError> {
        let _ = window;
        Ok(true)
    }
}
```

- Un ***trait*** é un conxunto de funcións que un tipo pode implementar, como unha interface. `meiga-win` non sabe que fai o programa: só sabe chamar a quen implemente `Handler`. No programa implementao `App` (ver [Código › meiga](meiga.md#cratesmeigasrcapprs)).
- `&mut self`: o *handler* pode cambiar o seu estado en cada evento. `&Window`: recibe tamén a xanela, para pedirlle cousas (un temporizador, cambiar o título, capturar o rato…).
- **`close_requested`**, desde a subfase 4.5: pídeselle á xanela que se peche, coma di o seu comentario: o usuario, co seu botón, Alt+F4, o menú da xanela ou o da barra de tarefas, ou o propio *handler*, con [`Window::close`](#windowclose). Todos chegan coma `WM_CLOSE`, que a xanela lle pregunta ao *handler* ([`State::close_requested`](#state-e-installed-o-handler-dentro-do-window-procedure)). Devolve se a xanela se pecha: con `false`, queda coma estaba. Ten un corpo por defecto, que pecha sempre, coma ata a 4.4, cando a xanela non preguntaba: un *handler* que non o implementa non cambia. `let _ = window;` usa o parámetro, que o corpo por defecto non necesita, sen o aviso do compilador, e sen cambiarlle o nome a `_window`, que se vería na sinatura do método. meiga implementao para preguntar antes de pechar unha xanela onde unha shell ten unha orde en marcha ([Código › meiga › `close_requested`](meiga.md#o-peche-da-xanela-close_requested), [ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 8).
- `HandlerError` é un **alias**, outro nome para un tipo: `Box<dyn StdError>`, calquera erro nunha caixa. `dyn StdError` significa «un valor de calquera tipo que implemente `std::error::Error`», e a caixa (`Box`) gárdao na memoria dinámica, porque cada tipo de erro ten un tamaño distinto. Así, o *handler* pode devolver erros de `meiga-win`, de `meiga-render` ou de entrada e saída, e `?` convérteos solos.
- **Unha regra importante**, na documentación do *trait*: o *handler* non pode chamar a funcións que envían unha mensaxe á xanela e agardan a resposta, como `SetWindowPos`. A xanela chamaría ao *handler* de novo antes de que remate a primeira chamada, e Rust non permite dúas referencias `&mut` ao mesmo valor á vez; ese evento perderíase (ver [`State`](#state-e-installed-o-handler-dentro-do-window-procedure)). [`set_title`](#windowset_title) si se pode chamar, porque a mensaxe que envía non chega ao *handler*; e, desde a subfase 2.2, [`close`](#windowclose), que publica a súa mensaxe e non agarda, coma desde a 2.9 [`minimize` e `toggle_maximize`](#windowminimize-windowtoggle_maximize-e-command); e [`set_title_bar`](#windowset_title_bar), que só garda a barra. Desde a subfase 1.8, o programa chama a algunhas que si perden eventos, sabéndoo: [`release_mouse`](#a-captura-do-rato-e-o-repintado), cuxo aviso non lle fai falta, e a caixa de [`confirm`](#windowconfirm) e, desde a 2.5, a de [`alert`](#windowalert), despois das que compensa o que se perdeu. Desde a 4.5, tamén en `close_requested`, coa caixa de `confirm`: mentres está aberta, un `WM_CLOSE` novo, coma outro clic no botón da barra de tarefas, non chega ao *handler*, e a xanela queda.

### `Event` e `mouse::Button`

```rust
use meiga_core::mouse::{Button, Modifiers};
…
pub enum Event {
    Resized { size: Size, minimized: bool },
    DpiChanged { dpi: u32 },
    SizeMoveStarted,
    SizeMoveEnded,
    MouseDown {
        button: Button,
        at: Point,
        modifiers: Modifiers,
    },
    MouseUp {
        button: Button,
        at: Point,
        modifiers: Modifiers,
    },
    MouseMoved {
        at: Point,
        button: Option<Button>,
        modifiers: Modifiers,
    },
    Wheel {
        at: Point,
        delta: i16,
        horizontal: bool,
        modifiers: Modifiers,
    },
    CaptureLost,
    MouseLeft,
    FrameMouseDown,
    Key(KeyEvent),
    Focus { focused: bool },
    FrameTimer,
    Wake(u64),
    Shown,
}
```

Un `enum` de Rust é un tipo que pode ser **unha** de varias variantes, e cada variante pode levar os seus propios datos. As coordenadas son píxeles desde a esquina superior esquerda da área cliente, a parte da xanela que debuxa meiga.

| Evento | Mensaxe de Windows | Cando |
|---|---|---|
| `Resized` | `WM_SIZE` | A área cliente cambiou de tamaño, ou a xanela se minimizou ou se restaurou. Unha xanela minimizada ten tamaño 0 × 0. |
| `DpiChanged` | `WM_DPICHANGED` | Desde a subfase 1.9. A xanela pasou a un monitor con outra escala, ou cambiou a escala do seu monitor: ten `dpi` puntos por polgada. O seu tamaño novo, se cambia, chega xusto despois, con `Resized`. |
| `SizeMoveStarted` e `SizeMoveEnded` | `WM_ENTERSIZEMOVE` e `WM_EXITSIZEMOVE` | O usuario empeza e remata de mover ou redimensionar a xanela. Entre os dous, Windows executa o seu propio bucle de mensaxes (ver [os bucles modais](#os-bucles-modais-de-windows)). |
| `MouseDown` e `MouseUp` | `WM_LBUTTONDOWN`, `WM_LBUTTONUP`, `WM_MBUTTONDOWN`, `WM_MBUTTONUP`, `WM_RBUTTONDOWN` e `WM_RBUTTONUP` | Premer e soltar o botón esquerdo, o do medio ou o dereito, coas teclas modificadoras que estaban premidas. O do medio e as teclas, desde a subfase 1.8. Desde a 2.9, coa barra de título de meiga, tamén os botóns que se premen e se soltan nos botóns da xanela, que chegan coma mensaxes do marco (`WM_NCLBUTTONDOWN`…), co punto na área cliente ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). Os que baixan onde manexa o rato Windows, coa barra de título de meiga ou sen ela, chegan desde a 3.3 coma `FrameMouseDown`, e os que soben alí non chegan. |
| `MouseMoved` | `WM_MOUSEMOVE` | O rato moveuse, co primeiro botón que está premido, se hai algún. Windows tamén envía `WM_MOUSEMOVE` sen que o rato se mova, por exemplo cando cambia a captura. Desde a subfase 2.9, coa barra de título de meiga, tamén `WM_NCMOUSEMOVE` nas partes da barra que non son área cliente para Windows, sen botón ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). |
| `Wheel` | `WM_MOUSEWHEEL` e `WM_MOUSEHWHEEL` | Desde a subfase 1.8. A roda xirou, ou inclinouse cara a un lado. |
| `CaptureLost` | `WM_CAPTURECHANGED` | A xanela deixa de recibir todo o rato (ver [`capture_mouse`](#a-captura-do-rato-e-o-repintado)), por exemplo porque outra xanela o colleu. |
| `MouseLeft` | `WM_MOUSELEAVE` e, desde a 2.9, `WM_NCMOUSELEAVE` | Desde a subfase 1.9. O punteiro saíu da área cliente: unha vez despois de cada [`track_mouse_leave`](#windowtrack_mouse_leave). Desde a 2.9, coa barra de título de meiga, cando sae da xanela ou chega ao marco que a redimensiona: pasar da área cliente ás partes libres da barra, á banda ou aos botóns da xanela non é saír ([`mouse_left`](#leave-rearm-e-mouse_left)). Non o dá `decode`, senón a xanela. O marco non é do *handler*, pero desde a 3.3 sabe dos botóns que baixan nel, con `FrameMouseDown`. |
| `FrameMouseDown` | `WM_NCLBUTTONDOWN`, `WM_NCMBUTTONDOWN`, `WM_NCRBUTTONDOWN` e os seus dobres clics (`WM_NCLBUTTONDBLCLK`…) | Desde a subfase 3.3. Un botón do rato baixou onde manexa o rato Windows: coa barra de título de meiga, nas partes libres da barra, fóra dos botóns da xanela, na banda ou no marco ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)); sen ela, en calquera parte da barra de título ou do marco de Windows ([`window_proc`](#window_proc)). Cando volta o *handler*, Windows fai o seu: move ou redimensiona a xanela, ou maximízaa ou restáuraa co dobre clic. Non o dá `decode`, senón a xanela. |
| `Key` | `WM_KEYDOWN`, `WM_KEYUP`, `WM_SYSKEYDOWN`, `WM_SYSKEYUP` e as mensaxes dos caracteres | Desde a subfase 1.7. Unha tecla baixou ou subiu, co carácter que escribe, se escribe algún: un [`KeyEvent`](meiga-core.md#keyevent), coma os da consola de Windows. Non os dá `decode`, senón o [teclado da xanela](#cratesmeiga-winsrckeyboardrs). Alt+F4 e Alt+Espazo nunca chegan coma eventos: van a Windows, que pecha a xanela ou lle pide o seu menú; desde a subfase 2.9, coa barra de título de meiga, ábreo a propia xanela, debaixo da barra ([O menú co teclado](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)). |
| `Focus` | `WM_SETFOCUS` e `WM_KILLFOCUS` | Desde a subfase 1.6. A xanela gañou o foco do teclado (`focused: true`) ou perdeuno (`false`): por exemplo, ao facer clic nela ou noutra xanela, ou con Alt+Tab. |
| `FrameTimer` | — | Venceu o temporizador dos fotogramas (ver [o temporizador](#o-temporizador-dos-fotogramas)). |
| `Wake` | `WM_WAKE` | Desde a 1.6. Outro fío espertou a xanela co seu [`Waker`](#windowwaker-e-waker). Desde a 2.2, co número que lle deu ao avisar. |
| `Shown` | — | Desde a subfase 2.5. A xanela está na pantalla por primeira vez, pintada: unha vez, ao empezar [`run`](#windowrun). |

- **O tamaño e a escala.** Desde a subfase 1.9, o programa calcula con `Resized` a grella que enche a área cliente, sen a franxa da barra de desprazamento, e dálla ao terminal e ao programa da sesión, como moito unha vez por intervalo dos fotogramas; e con `DpiChanged` crea a fonte, a barra de desprazamento e o cursor para a escala nova ([Arquitectura › O historial, o tamaño e o zoom](../arquitectura.md#o-historial-o-tamaño-e-o-zoom), [Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)). `DpiChanged` non o dá `decode`, senón o [*window procedure*](#window_proc), antes de que a xanela colla o tamaño que suxire Windows: así a fonte nova xa está lista cando chega o `Resized`, e a grella cambia unha soa vez ([Tecnoloxías › A escala cambia](../tecnoloxias.md#50-a-escala-cambia-wm_dpichanged)). Desde a subfase 2.9, maximizar ou restaurar a xanela chega coma un `Resized`, co tamaño novo, que non di se está maximizada: o programa pregúntallo á xanela con [`is_maximized`](#windowis_maximized), cando fai a barra de tabs.
- **Os botóns e as teclas modificadoras** son, desde a subfase 1.8, tipos de `meiga-core`, que o programa usa tamén para contar os clics e escribir os informes do rato ([Código › meiga-core › `mouse.rs`](meiga-core.md#cratesmeiga-coresrcmousers)): `Button`, o esquerdo (`Left`), o do medio (`Middle`) ou o dereito (`Right`), e `Modifiers`, se estaban premidos Maiús (`shift`), Alt (`alt`) e Ctrl (`ctrl`). Ata a 1.7, o botón era `MouseButton`, deste módulo, só co esquerdo e o dereito, e os eventos non levaban as teclas.
- **`MouseMoved`** leva o primeiro botón premido na orde esquerdo, do medio e dereito, ou `None` se non hai ningún: os informes dos movementos que reciben os programas só levan un ([Tecnoloxías › O rato nos programas](../tecnoloxias.md#45-o-rato-nos-programas-modos-e-formatos)). Ata a 1.7, `left_down` só dicía se o esquerdo estaba premido.
- **`Wheel`.** `delta` é o xiro, en 120 avos dunha parte da roda (*notch*): positivo cara adiante ou, se é `horizontal`, cara á dereita. Algúns ratos e *touchpads* xiran a anacos, que o programa suma ata facer partes enteiras ou, desde a subfase 1.9, filas enteiras do historial ([Código › meiga-core › `mouse.rs`](meiga-core.md#cratesmeiga-coresrcmousers)). `at` é onde está o punteiro, na área cliente coma nos outros eventos, aínda que Windows o envíe en coordenadas da pantalla ([`window_proc`](#window_proc)).
- **`MouseLeft`** só chega se se pide, con [`track_mouse_leave`](#windowtrack_mouse_leave), e unha vez por petición: Windows non avisa de que o punteiro saíu da área cliente se non llo piden. O programa úsao para a barra de desprazamento: o polgar, que se ensancha mentres o punteiro está sobre a franxa, estréitase cando sae dela, tamén se sae da xanela directamente desde a franxa ([Código › meiga › `mouse.rs`](meiga.md#cratesmeigasrcmousers), [Código › meiga › `scrollbar.rs`](meiga.md#cratesmeigasrcscrollbarrs)). Desde a subfase 2.3, tamén para a barra de tabs, que deixa de resaltar o que había debaixo do punteiro, e desde a 2.4, para os menús ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Desde a 2.9, coa barra de título de meiga, chega cando o punteiro sae da xanela ou chega ao marco de Windows, e non cando pasa a unha parte da barra que non é área cliente para Windows ([`track_mouse_leave`](#windowtrack_mouse_leave)).
- **`FrameMouseDown`**, desde a subfase 3.3, di só que un botón baixou onde manexa o rato Windows, sen ningún dato: nin o botón, nin o punto, nin as teclas modificadoras. Coa barra de título de meiga, iso é nas partes libres da barra, na banda e no marco ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)); e sen ela, en toda a barra de título de Windows, tamén nos seus botóns, e no marco ([`window_proc`](#window_proc)). Coma di a súa documentación, cando volta o *handler*, Windows fai o seu: arrastra ou redimensiona a xanela, ou maximízaa ou restáuraa co dobre clic; e a xanela abre o seu menú cando o botón dereito sobe na barra de título. O programa úsao, coma calquera botón que baixa fóra do menú e do campo, para pechar o seu menú, se está aberto ([ADR 0021](../adr/0021-os-menus-e-o-menu-da-tab.md), decisión 9), e para gardar o nome dunha tab que se está a editar antes de que Windows actúe; e esquece os clics da barra de tabs: coma en Windows, un clic nunha tab, un botón no marco e outro clic na tab non son un dobre clic ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisións 1 e 5, [Código › meiga › `frame_mouse_down`](meiga.md#os-botóns-no-marco-da-xanela-frame_mouse_down)). Ata a 3.2, eses botóns ían só a Windows, e o *handler* non sabía deles.
- **`Key`** leva un [`KeyEvent`](meiga-core.md#keyevent) de `meiga-core`: a tecla, onde está no teclado, o seu carácter, se baixou ou subiu, as teclas modificadoras e as repeticións. Ata a subfase 1.6, o evento era `KeyDown`, só co código de tecla virtual e se se repetía, e o programa só usaba a P, para as marcas dos fotogramas. Desde a 1.7, todas as teclas van ao programa do terminal, e as marcas actívanse coa opción `--marks` ([Código › meiga › `options.rs`](meiga.md#cratesmeigasrcoptionsrs)).
- Os tipos derivan `Clone`, `Copy`, `Debug`, `PartialEq` e `Eq`: son pequenos, cópianse ao pasalos, móstranse nas mensaxes de diagnóstico e compáranse nas probas.
- **O foco.** O programa úsao para o cursor do terminal, coma o Windows Terminal: só pestanexa coa xanela enfocada, e sen o foco é un rectángulo baleiro. Ao recuperalo, volta ler os [axustes do cursor](#caretsettings-e-caret_settings), que poden cambiar mentres meiga corre ([Tecnoloxías › O foco e o título](../tecnoloxias.md#39-o-foco-e-o-título-da-xanela), [Código › meiga](meiga.md#cratesmeigasrcviewrs)). Desde a subfase 1.7, tamén lle avisa ao programa da sesión, se o pediu (`ESC [ ? 1004 h`). Desde a 1.8, ao recuperalo le tamén os [axustes do rato](#mousesettings-e-mouse_settings); e, antes de deixar que un programa copie ao portapapeis, mira ademais se a xanela está en primeiro plano ([`is_foreground`](#windowis_foreground)), porque o foco non abonda.
- **`Wake` só leva un número.** Di «mira o que cambiou» e, desde a subfase 2.2, quen o di: o número que lle pasou ao [`Waker`](#windowwaker-e-waker) quen avisa. O que cambiou non vai no evento: gárdao quen avisa nun lugar que comparte co *handler*, baixo un *lock*. No programa, o fío lector de cada sesión garda así se cambiaron a pantalla ou o título e, desde a subfase 1.8, se o programa copiou texto ao portapapeis con OSC 52 ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)). Deste xeito, moitos cambios seguidos caben nun só aviso, e o evento segue sendo pequeno e `Copy`, coma os outros. Ata a subfase 2.1, `Wake` non levaba datos: había unha soa sesión, e o aviso sempre era do seu terminal. Desde a 2.2, cada tab ten a súa sesión, e o seu fío lector avisa co número do identificador da tab ([`TabId::get`](meiga-core.md#tabid-e-windowid)): a xanela volta facer o identificador co número e mira só o terminal desa tab ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md), [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Para `meiga-win`, o número é só un `u64`: non sabe que é unha tab, e quen avisa escolle que significa.
- **`Shown`**, desde a subfase 2.5, non vén de ningunha mensaxe, nin o dá `decode`: dáo [`run`](#windowrun), unha vez, en canto `UpdateWindow` pinta a xanela por primeira vez, antes de empezar o bucle de mensaxes. Di que o usuario xa ve a xanela: o que ten que esperar por iso, coma unha caixa de mensaxe diante dela, pode vir agora. O programa mostra entón os erros do arquivo de configuración, se os hai, coa caixa de [`alert`](#windowalert) ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 8, [Código › meiga](meiga.md#cratesmeigasrcapprs)); antes, a caixa podería aparecer sen a xanela detrás, ou diante dunha xanela aínda sen pintar. A súa documentación di que chega antes ca calquera outro evento. Chega antes ca os do bucle de mensaxes; pero os das mensaxes que lle envía á xanela `ShowWindow` ao mostrala, coma un `Resized` se cambia o tamaño ou o `Focus` de cando se activa, chegan antes ca el ([`run`](#windowrun)).

### `decode`

```rust
pub(crate) fn decode(
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    alt: impl FnOnce() -> bool,
) -> Option<Event> {
    let at = || point(lparam);
    let modifiers = |alt: bool| Modifiers {
        shift: wparam & MK_SHIFT != 0,
        alt,
        ctrl: wparam & MK_CONTROL != 0,
    };
    Some(match message {
        WM_SIZE => Event::Resized {
            size: Size::new(u32::from(low_word(lparam)), u32::from(high_word(lparam))),
            minimized: wparam == SIZE_MINIMIZED as WPARAM,
        },
        WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN => Event::MouseDown {
            button: match message {
                WM_LBUTTONDOWN => Button::Left,
                WM_MBUTTONDOWN => Button::Middle,
                _ => Button::Right,
            },
            at: at(),
            modifiers: modifiers(alt()),
        },
        WM_LBUTTONUP | WM_MBUTTONUP | WM_RBUTTONUP => Event::MouseUp { … },
        WM_MOUSEMOVE => Event::MouseMoved {
            at: at(),
            button: [
                (MK_LBUTTON, Button::Left),
                (MK_MBUTTON, Button::Middle),
                (MK_RBUTTON, Button::Right),
            ]
            .into_iter()
            .find_map(|(flag, button)| (wparam & flag != 0).then_some(button)),
            modifiers: modifiers(alt()),
        },
        // The flags are in the low word of wParam, and the turn, signed, in
        // the high one.
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => Event::Wheel {
            at: at(),
            delta: (wparam >> 16) as u16 as i16,
            horizontal: message == WM_MOUSEHWHEEL,
            modifiers: modifiers(alt()),
        },
        WM_CAPTURECHANGED => Event::CaptureLost,
        WM_SETFOCUS => Event::Focus { focused: true },
        WM_KILLFOCUS => Event::Focus { focused: false },
        WM_WAKE => Event::Wake(wparam as u64),
        _ => return None,
    })
}
```

Traduce unha mensaxe ao seu evento, ou devolve `None` se non é ningunha destas. É unha función pura, sen ningunha chamada a Windows, e por iso ten probas. As mensaxes do teclado non pasan por eiquí desde a subfase 1.7: o seu evento necesita saber máis cousas, que lle pregunta a Windows o [teclado da xanela](#cratesmeiga-winsrckeyboardrs). Nin o evento de `WM_DPICHANGED`, desde a 1.9: ten que chegar antes de que a xanela colla o tamaño novo, e dáo o [*window procedure*](#window_proc). Nin, desde a 2.9, a saída do punteiro (`WM_MOUSELEAVE`), que trata a xanela ([`mouse_left`](#leave-rearm-e-mouse_left)), nin as mensaxes do rato no marco, que traduce [`decode_nonclient`](#nonclient-decode_nonclient-e-point).

- Cada mensaxe leva os seus datos en dous números, `wParam` e `lParam`, de 64 bits. Que significa cada bit depende da mensaxe:

| Mensaxe | `wParam` | `lParam` |
|---|---|---|
| `WM_SIZE` | O tipo de cambio: `SIZE_MINIMIZED` (1) se se minimizou. | O ancho nos 16 bits baixos e o alto nos 16 seguintes. |
| Rato | Os botóns e as teclas que están premidos, un bit cada un: `MK_LBUTTON` (1), `MK_RBUTTON` (2), `MK_SHIFT` (4), `MK_CONTROL` (8) e `MK_MBUTTON` (`0x10`). | A *x* nos 16 bits baixos e a *y* nos 16 seguintes, **con signo**. |
| Roda (`WM_MOUSEWHEEL` e `WM_MOUSEHWHEEL`) | Os mesmos bits nos 16 baixos, e o xiro, con signo, nos 16 seguintes. | O punto, coma nas outras, pero desde a esquina superior esquerda da pantalla. |
| `WM_WAKE` | Desde a subfase 2.2, o número do aviso: o que lle deu ao [`Waker`](#windowwaker-e-waker) quen avisa. | 0. |

- As mensaxes do foco non necesitan os seus datos. En `WM_SETFOCUS` e `WM_KILLFOCUS`, `wParam` é a outra xanela, a que perde ou a que recibe o foco, e meiga non o usa. Tampouco `WM_MOUSELEAVE`, que chega sempre con 0 e 0, e que `decode` traduciu a `MouseLeft` desde a subfase 1.9 ata a 2.8. `WM_WAKE` tampouco os necesitaba ata a subfase 2.1: o [`Waker`](#windowwaker-e-waker) enviábaa con 0 e 0.
- **O número de `WM_WAKE`.** Desde a subfase 2.2, `decode` dá o `wParam` enteiro co evento: `wparam as u64`. En `windows-sys`, `WPARAM` é un `usize`, que ten o tamaño dun punteiro, e meiga só se compila para x64 (`x86_64-pc-windows-msvc`), cousa que `window.rs` comproba ao compilar (ver [`Waker`](#windowwaker-e-waker)): o `usize` e o `u64` teñen os mesmos 64 bits, e a conversión non perde nada. Así, o *handler* recibe o mesmo número que lle deu ao `Waker` quen avisa, como comproba a [proba](#probas) cun número que usa os 64 bits. O `lParam` non leva nada: o `Waker` envíao a 0.
- `low_word` e `high_word` collen os 16 bits baixos (`value as u16`) e os 16 seguintes (`(value >> 16) as u16`). `as` en Rust trunca: quedan os bits baixos.
- **As coordenadas con signo.** Mentres a xanela ten o rato capturado, recibe tamén os movementos fóra dela: á esquerda ou por riba, as coordenadas son negativas. `point` convérteas primeiro a `i16`, que interpreta os 16 bits como un número con signo (`0xFFFD` é -3), e despois a `i32`. O punto da roda, que é da pantalla, tamén pode ser negativo: nun monitor á esquerda ou por riba do principal. Desde a 2.9, `point` é `pub(crate)`: úsao tamén a xanela, co punto de `WM_NCHITTEST`, e `decode_nonclient`, cos das mensaxes do marco, que tamén son da pantalla ([`point`](#nonclient-decode_nonclient-e-point)).
- `let at = || point(lparam);` é un ***closure***, unha función pequena sen nome que usa as variábeis de onde se define. Só se chama nas mensaxes do rato. `modifiers`, desde a subfase 1.8, é outro: recibe Alt, e le Maiús e Ctrl dos bits do `wParam`.
- **Alt.** As mensaxes do rato non din se Alt está premido. `decode` recíbeo nun *closure*, `alt`, que só chama nas mensaxes do rato: o [*window procedure*](#window_proc) pásalle un que llo pregunta a Windows, e as probas, un que dá sempre o mesmo. Así `decode` segue sen chamar a Windows, e coas outras mensaxes ninguén pregunta. `impl FnOnce() -> bool` acepta calquera *closure* que devolva un `bool` e se poida chamar unha vez: cada mensaxe chámao como moito unha vez.
- **Os botóns.** Nas mensaxes dos botóns, o `match` de dentro escolle o botón polo número da mensaxe; `_` é o dereito, porque alí só chegan as tres da rama de fóra. En `WM_MOUSEMOVE`, `find_map` percorre os pares de bit e botón, na orde esquerdo, do medio e dereito, e devolve o primeiro botón que ten o seu bit no `wParam`, ou `None`. `then_some` dá `Some(button)` se o bit está, e `None` se non.
- **A roda.** `(wparam >> 16) as u16 as i16` colle os 16 bits do xiro e interprétaos con signo, coma `point`: `0xFF88` é -120, unha parte cara atrás ou cara á esquerda. `horizontal` di cal das dúas mensaxes chegou. O punto queda en coordenadas da pantalla: pásao á área cliente a xanela, que sabe onde está ([`window_proc`](#window_proc)).
- `MK_LBUTTON`, `MK_RBUTTON`, `MK_SHIFT`, `MK_CONTROL` e `MK_MBUTTON` son constantes do propio módulo: en `windows-sys` están na *feature* `Win32_System_SystemServices`, que traería milleiros de declaracións por elas. Ata a subfase 1.7, só había `MK_LBUTTON`. Desde a 1.9, tamén `WM_MOUSELEAVE` (`0x02A3`), a mensaxe de [`track_mouse_leave`](#windowtrack_mouse_leave): está en `Win32_UI_Controls`, que tamén traería milleiros de declaracións por ela ([Tecnoloxías › O punteiro sae da xanela](../tecnoloxias.md#51-o-punteiro-sae-da-xanela-trackmouseevent)). Desde a 2.9 é `pub(crate)`, coma di o seu comentario: trátaa a propia xanela, que a importa.

### `NonClient`, `decode_nonclient` e `point`

```rust
/// A mouse message of the frame of the window, the non-client area: the
/// event, with its point from the top-left corner of the screen, and what
/// the pointer is over for Windows, its answer to `WM_NCHITTEST`, such as
/// `HTCAPTION` or `HTCLOSE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NonClient {
    pub(crate) event: Event,
    pub(crate) hit: u32,
}

/// The event of a mouse message of the frame of the window, or `None` if it
/// is not one of them. These messages do not say which buttons and modifier
/// keys are down: a move comes without a button, and `modifiers` gives the
/// keys. A double click comes as a button that goes down: Windows sends
/// them over the frame also to windows without `CS_DBLCLKS`.
pub(crate) fn decode_nonclient(
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    modifiers: impl FnOnce() -> Modifiers,
) -> Option<NonClient> {
    let (button, down) = match message {
        WM_NCMOUSEMOVE => (None, false),
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => (Some(Button::Left), true),
        WM_NCLBUTTONUP => (Some(Button::Left), false),
        WM_NCMBUTTONDOWN | WM_NCMBUTTONDBLCLK => (Some(Button::Middle), true),
        WM_NCMBUTTONUP => (Some(Button::Middle), false),
        WM_NCRBUTTONDOWN | WM_NCRBUTTONDBLCLK => (Some(Button::Right), true),
        WM_NCRBUTTONUP => (Some(Button::Right), false),
        _ => return None,
    };
    let at = point(lparam);
    let modifiers = modifiers();
    let event = match button {
        None => Event::MouseMoved {
            at,
            button: None,
            modifiers,
        },
        Some(button) if down => Event::MouseDown {
            button,
            at,
            modifiers,
        },
        Some(button) => Event::MouseUp {
            button,
            at,
            modifiers,
        },
    };
    Some(NonClient {
        event,
        hit: wparam as u32,
    })
}

/// The point of a mouse message. Each coordinate is a signed 16-bit number,
/// because it is negative to the left of or above the window while the mouse
/// is captured, and on a monitor on the left of or above the main one.
pub(crate) fn point(lparam: LPARAM) -> Point {
    Point::new(
        i32::from(low_word(lparam) as i16),
        i32::from(high_word(lparam) as i16),
    )
}
```

Desde a subfase 2.9. Coa barra de título de meiga, as partes da barra que non son área cliente para Windows, as partes libres, a banda e os botóns da xanela, reciben as mensaxes do rato do marco, a área non cliente: `WM_NCMOUSEMOVE`, `WM_NCLBUTTONDOWN`… A xanela trátaas ela mesma ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)), e `decode_nonclient` tradúceas, coma `decode` as da área cliente ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 4). Sen ela, non se traducen: desde a 3.3, o *window procedure* só lle di ao *handler*, con `FrameMouseDown`, que baixou un botón ([`window_proc`](#window_proc)).

- **`NonClient`** é o resultado: o evento, `MouseMoved`, `MouseDown` ou `MouseUp`, co seu punto na pantalla, e `hit`, a parte da xanela onde está o punteiro para Windows, a resposta de `WM_NCHITTEST` que leva o `wParam` (`HTCAPTION`, `HTCLOSE`…). A xanela pasa o punto á área cliente se o evento vai ao *handler*; e, desde a 3.3, un botón que baixa fóra dos botóns da xanela vai ao *handler* coma `FrameMouseDown`, sen o punto ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). É `pub(crate)`, coma os seus campos: só o usa `window.rs`.
- **Os datos.** O `wParam` destas mensaxes non leva os botóns e as teclas premidos, coma o das da área cliente, senón a resposta de `WM_NCHITTEST`; e o `lParam`, o punto da pantalla, coma o da roda. Por iso os movementos van sen botón, e as teclas modificadoras chegan cun *closure*, `modifiers`, que lle pregunta a Windows a xanela, coma Alt en `decode`. `decode_nonclient` só o chama coas mensaxes do marco.
- **O primeiro `match`** dá o botón e se baixa: `None` nos movementos, e o botón esquerdo, o do medio ou o dereito, que baixa (`true`) ou sobe (`false`). O segundo fai o evento.
- **Os dobres clics** (`WM_NCLBUTTONDBLCLK`…) son un botón que baixa: Windows envíaos no marco tamén ás xanelas sen `CS_DBLCLKS`, coma a de meiga ([axustes do rato](#mousesettings-e-mouse_settings)), no canto do segundo `WM_NCLBUTTONDOWN`. Así un dobre clic nun botón da xanela son dous clics, coma na área cliente; e, desde a 3.3, un dobre clic nas partes libres da barra, na banda ou no marco son dous `FrameMouseDown`.
- **`point`** fai o punto dun `lParam`, con signo ([`decode`](#decode)). Desde a 2.9 é `pub(crate)`: úsao tamén a xanela, co punto de `WM_NCHITTEST`.
- **`WM_MOUSELEAVE`**, o aviso de que o punteiro saíu da área cliente, é tamén `pub(crate)` desde a 2.9: `decode` xa non o traduce, e trátao a xanela, xunto con `WM_NCMOUSELEAVE` ([`mouse_left`](#leave-rearm-e-mouse_left)). As mensaxes do marco están en `Win32_UI_WindowsAndMessaging`, que meiga xa usa.

### `WM_WAKE`

```rust
/// The message of [`Waker`](crate::window::Waker): the first one that
/// Windows leaves to the programs for their own windows.
pub(crate) const WM_WAKE: u32 = WM_APP;
```

Desde a subfase 1.6. A mensaxe que publica o [`Waker`](#windowwaker-e-waker) para espertar a xanela desde outro fío, e que `decode` traduce a `Event::Wake`, desde a subfase 2.2 co número que leva no `wParam`. Cada mensaxe de Windows é un número, e Windows reparte os números en rangos ([Tecnoloxías › Avisar á xanela desde outro fío](../tecnoloxias.md#36-avisar-á-xanela-desde-outro-fío-postmessage)):

| Números | Para quen son |
|---|---|
| Ata `0x03FF` | Para Windows: `WM_SIZE`, `WM_PAINT`, `WM_SETFOCUS`… |
| De `WM_USER` (`0x0400`) a `0x7FFF` | Para cada clase de xanela. Os controles de Windows, como os botóns ou as listas, usan os seus, así que o mesmo número significa cousas distintas en cada clase. |
| De `WM_APP` (`0x8000`) a `0xBFFF` | Para o propio programa, en todas as súas xanelas. Ningunha mensaxe de Windows nin dos controles usa estes números. |
| De `0xC000` a `0xFFFF` | Para falar con outros programas: `RegisterWindowMessageW` dálle a un nome un número que é o mesmo en todo o sistema. |

- **Por que `WM_APP`.** É o primeiro número do rango do programa, onde ningunha mensaxe de Windows nin dun control pode confundirse cun aviso. Un número do rango de `WM_USER` tamén funcionaría hoxe, porque a xanela é dunha clase propia, pero eses números só significan algo dentro dunha clase, e Microsoft reserva o rango de `WM_APP` para as mensaxes propias dun programa. `RegisterWindowMessageW` non fai falta: o aviso nunca sae de meiga.
- Está neste módulo, xunto a `decode`, que o traduce, e `window.rs` impórtao para envialo. Con `pub(crate)`, os outros crates non o ven: avisan co `Waker`.

### Probas

Oito probas con mensaxes construídas a man: seis de `decode` (catro na subfase 1.7) e, desde a 2.9, dúas de `decode_nonclient`. O `decode` das probas chama ao do módulo cun Alt que nunca está premido (`|| false`); `NONE` é un `Modifiers` sen ningunha tecla premida, e `xy`, o `lParam` dun punto. O `decode_nonclient` das probas chama ao do módulo cunhas teclas modificadoras nas que só está Maiús, e as dúas respostas de `WM_NCHITTEST` que usan, `HTCAPTION` (2) e `HTCLOSE` (20), van definidas nas probas, coma constantes do tipo do `wParam`.

| Proba | Que comproba |
|---|---|
| `size_comes_from_the_two_words_of_lparam` | O ancho e o alto de `WM_SIZE`, e que `SIZE_MINIMIZED` dá `minimized: true`. |
| `mouse_coordinates_can_be_negative` | As coordenadas negativas de `WM_LBUTTONDOWN` (-3, 40) e de `WM_MOUSEMOVE` (10, -20), sen teclas modificadoras; e que o movemento sen botóns dá `button: None`. |
| `mouse_messages_say_the_buttons_and_the_modifier_keys` | Desde a subfase 1.8. `WM_MBUTTONUP` con Maiús e Ctrl, e `WM_RBUTTONDOWN` co Alt que dá o *closure*; e o botón de `WM_MOUSEMOVE`, o primeiro dos premidos: o do medio ou o esquerdo antes ca o dereito, o dereito con Maiús se é o único botón, e ningún se só está Maiús. |
| `the_wheel_turns_forward_or_back` | Desde a 1.8. `WM_MOUSEWHEEL` con -240, dúas partes cara atrás, e Ctrl; e `WM_MOUSEHWHEEL` con 30, un cuarto de parte cara á dereita, nun punto con coordenadas negativas, que `decode` deixa como está. |
| `focus_and_wake_messages_are_events` | Desde a subfase 1.6. `WM_SETFOCUS` dá `Focus { focused: true }`, `WM_KILLFOCUS` dá `Focus { focused: false }` e `WM_WAKE` dá `Wake`. Desde a 2.2, `Wake` co número do `wParam`: `Wake(0)` con 0, e `Wake(0x0123_4567_89ab_cdef)` cun número que ten bits a 1 nos 32 altos, que se perderían se a conversión cortase o `wParam` a 32 bits. |
| `other_messages_are_not_events` | Unha mensaxe calquera (`0x0400`, `WM_USER`) dá `None`, e desde a 1.6 tamén a seguinte a `WM_WAKE`: dos números do programa, só `WM_WAKE` é un evento. Desde a 2.9, tamén `WM_MOUSELEAVE` e `WM_NCMOUSEMOVE`, que trata a xanela. |
| `mouse_messages_of_the_frame_say_where_on_the_screen_and_what_is_there` | Desde a subfase 2.9. `WM_NCMOUSEMOVE` na barra de título dunha xanela arriba dun monitor que está por riba do principal, cun punto negativo e sen botón; `WM_NCLBUTTONDBLCLK` no botón de pechar, que é un botón que baixa; `WM_NCRBUTTONUP` e `WM_NCMBUTTONDOWN` na barra de título. Todas levan o punto da pantalla e as teclas que dá o *closure*; e as tres primeiras, a parte da xanela do `wParam` en `hit`. |
| `other_messages_are_not_of_the_frame` | Desde a 2.9. As mensaxes do rato da área cliente, `WM_MOUSEMOVE` e `WM_LBUTTONDOWN`, e `WM_NCMOUSELEAVE` (`0x02A2`), que trata a xanela, dan `None`. |

Unha copia de meiga na que o dobre clic no marco non é un botón que baixa falla `mouse_messages_of_the_frame_say_where_on_the_screen_and_what_is_there`, na aserción de `WM_NCLBUTTONDBLCLK`.

Ata a subfase 1.7 había outra, `keys_tell_when_they_repeat`, que comprobaba `KeyDown` e desapareceu con ese evento: as probas do teclado están en [`keyboard.rs`](#probas-do-teclado).

## `crates/meiga-win/src/keyboard.rs`

Desde a subfase 1.7. O **teclado da xanela**: xunta as mensaxes das teclas e dos seus caracteres en eventos de tecla enteiros, coma os que le un programa da consola de Windows ([ADR 0014](../adr/0014-o-teclado.md), [Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)). O programa convérteos despois no que le a sesión ([Código › meiga-core › `input.rs`](meiga-core.md#cratesmeiga-coresrcinputrs)). É un módulo privado: só o usa o [*window procedure*](#window_proc), que lle pasa as mensaxes do teclado e envía ao *handler* os eventos que dá. Os fragmentos de código levan os comentarios `// SAFETY:`, porque explican as opcións das funcións de Windows.

**Por que hai que xuntar dúas mensaxes.** Un evento da consola leva a tecla e o carácter que escribe, pero Windows dáos en mensaxes distintas: `WM_KEYDOWN`, coa tecla, e despois o `WM_CHAR` que publica `TranslateMessage`, co carácter. O evento dunha tecla que escribe algo espera polo seu carácter:

```mermaid
sequenceDiagram
    participant S as Windows
    participant L as bucle de mensaxes
    participant K as Keyboard
    participant H as handler (App)
    S->>L: WM_KEYDOWN da A
    L->>S: TranslateMessage: publica WM_CHAR 'a'
    L->>K: DispatchMessageW → window_proc → message
    K->>S: PeekMessageW (PM_NOREMOVE): hai un carácter na cola?
    Note over K: si: o evento da A espera
    S->>L: WM_CHAR 'a'
    L->>K: DispatchMessageW → window_proc → message
    K->>H: Event::Key: A, 'a', baixa
    S->>L: WM_KEYUP da A
    L->>K: DispatchMessageW → window_proc → message
    K->>S: ToUnicodeEx: que escribe a A?
    K->>H: Event::Key: A, 'a', sobe
```

### `is_keyboard_message` e `Destination`

```rust
pub(crate) const fn is_keyboard_message(message: u32) -> bool {
    matches!(
        message,
        WM_KEYDOWN
            | WM_KEYUP
            | WM_SYSKEYDOWN
            | WM_SYSKEYUP
            | WM_CHAR
            | WM_DEADCHAR
            | WM_SYSCHAR
            | WM_SYSDEADCHAR
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    Program,
    Windows,
}
```

- **`is_keyboard_message`** di se unha mensaxe é do teclado: as oito que trata este módulo. `matches!` compara un valor cun patrón, eiquí varias constantes separadas por `|`.
- **`Destination`** di quen trata a mensaxe. `Program`: o programa, aínda que o evento chegue máis tarde, ou non chegue. `Windows`: o *window procedure* pásalla a `DefWindowProcW`, que pecha a xanela con Alt+F4 e, con Alt+Espazo, lle pide á xanela o seu menú; desde a subfase 2.9, coa barra de título de meiga, ábreo a xanela, debaixo da barra ([O menú co teclado](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)). As outras teclas do sistema, coma Alt só ou F10, van ao programa, e Windows non as ve: non entran no modo do menú ([ADR 0014](../adr/0014-o-teclado.md)).

### `Keyboard` e `Waiting`

```rust
#[derive(Default)]
pub(crate) struct Keyboard {
    waiting: Cell<Option<Waiting>>,
}

#[derive(Clone, Copy)]
struct Waiting {
    event: KeyEvent,
    system: bool,
}
```

- **`waiting`** é o evento dunha tecla que espera polo seu carácter, se o hai. Nunca hai máis dun: a mensaxe seguinte, sexa o carácter ou outra tecla, despáchao.
- **`system`** di en que mensaxes chega o carácter: `WM_SYSCHAR` e `WM_SYSDEADCHAR`, se Alt está premido, e `WM_CHAR` e `WM_DEADCHAR`, se non.
- **`Cell`.** O *window procedure* só ten unha referencia compartida ao estado da xanela ([`State`](#state-e-installed-o-handler-dentro-do-window-procedure)), e `Cell` permite cambiar o seu contido a través dela: `take` saca o valor e deixa `None`, e `set` pon outro. Abonda con `Cell`, sen o `RefCell` do *handler*: o valor sácase e ponse enteiro, e nunca se presta o seu interior.

### `message` e `handle`

```rust
pub(crate) fn message(
    &self,
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    send: &mut dyn FnMut(KeyEvent),
) -> Destination {
    self.handle(&Windows(window), message, wparam, lparam, send)
}

fn handle(
    &self,
    system: &impl System,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    send: &mut dyn FnMut(KeyEvent),
) -> Destination {
    // The virtual-key code, or the UTF-16 unit of the character, is in
    // the low 16 bits; the details of the key, in the low 32 bits.
    let (value, bits) = (wparam as u16, KeyBits(lparam as u32));
    match message {
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP => {
            self.key(system, message, value, bits, send)
        }
        _ => self.character(system, message, value, bits, send),
    }
}
```

- **`message`** é o que chama o *window procedure*. Cada mensaxe dá ningún evento, un ou dous, e van a `send`: o *window procedure* pásalle un *closure* que os envía ao *handler* coma `Event::Key`.
- **`handle`** fai o traballo, e pregúntalle a Windows a través dun [`System`](#system-e-windows-o-que-se-lle-pregunta-a-windows): `message` dálle o de verdade, e as probas, un falso. `&impl System` acepta calquera tipo que implemente o *trait*, e o compilador crea unha copia da función para cada un, sen custo ao executar.
- `wparam as u16` colle os 16 bits baixos, e `lparam as u32`, os 32 que teñen datos ([`KeyBits`](#keybits-e-keystate)).

### `key`: unha tecla baixa ou sobe

```rust
fn key(
    &self,
    system: &impl System,
    message: u32,
    key: u16,
    bits: KeyBits,
    send: &mut dyn FnMut(KeyEvent),
) -> Destination {
    if let Some(waiting) = self.waiting.take() {
        let character = system.take_character(waiting.system);
        send(KeyEvent {
            character,
            ..waiting.event
        });
    }
    let keys = system.key_state();
    let controls = control_keys(&keys, bits.extended());
    if matches!(message, WM_SYSKEYDOWN | WM_SYSKEYUP) && for_windows(key, controls) {
        return Destination::Windows;
    }
    // The Windows keys are for the shortcuts of Windows, as in Windows
    // Terminal, and the keys that an IME takes, for the IME.
    if matches!(key, 0 | VK_LWIN | VK_RWIN | VK_PROCESSKEY) || key >= 0xff {
        return Destination::Program;
    }
    let mut event = KeyEvent {
        key,
        scan: bits.scan(),
        character: 0,
        down: !bits.up(),
        controls,
        repeat: bits.repeat(),
    };
    // Of the keys that go up, only Alt writes a character: the one of
    // the code typed with it on the numeric keypad. A character in the
    // queue when another key goes up is of a key before it, such as the
    // second one of a dead key that does not join, posted with the keys.
    if (event.down || key == VK_MENU)
        && let Some(system) = system.posted_character()
    {
        self.waiting.set(Some(Waiting { event, system }));
        return Destination::Program;
    }
    // A key that goes up writes nothing, but its event says what it
    // writes, as in Windows Terminal.
    if !event.down {
        event.character = system.character(key, event.scan, &keys);
    }
    send(event);
    Destination::Program
}
```

Paso a paso:

1. **Se unha tecla espera polo seu carácter,** esta mensaxe chegou antes ca el. Pasa coas teclas que publica outro programa, coma `check-keyboard.ps1`: `TranslateMessage` deixa os caracteres despois das mensaxes que xa estaban na cola ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows), *Simular teclas*). O carácter da tecla que espera é o primeiro da cola: `take_character` sácao, e o seu evento vai antes ca o desta tecla.
2. **As modificadoras** saen do estado das teclas de cando se publicou a mensaxe ([`control_keys`](#for_windows-e-control_keys)).
3. **Alt+F4 e Alt+Espazo** son para Windows. Só chegan en `WM_SYSKEYDOWN` e `WM_SYSKEYUP`, as mensaxes das teclas con Alt.
4. **As teclas que non van a ningures:** as de Windows (`VK_LWIN` e `VK_RWIN`), que xa usa o sistema para os seus atallos, coma no Windows Terminal; `VK_PROCESSKEY`, unha tecla que colleu un IME ([Tecnoloxías › O IME](../tecnoloxias.md#43-o-ime-e-o-panel-de-emoji)); e os códigos 0 e desde `0xFF`, que non son teclas.
5. **O evento,** cos datos do `lParam`, aínda sen carácter.
6. **Se hai un carácter na cola** e a tecla baixa, é o seu: o evento espera por el. Das teclas que soben só espera Alt (`VK_MENU`), que escribe o carácter do código que se tecleou con el no teclado numérico. Calquera outra tecla que sobe deixa na cola os caracteres que hai, que son das teclas de antes: por exemplo, o segundo de ´ e x, que non se xuntan, cando a X sobe antes de que cheguen os seus dous caracteres. Pasa coas teclas publicadas. A primeira versión facía esperar tamén a tecla que sobe, que levaba ese carácter, e a CI atopouno ([Subfases › 1.7](../subfases/1.7-teclado.md#resultados)).
7. **Se non, o evento vai xa.** Unha tecla sen carácter, coma unha frecha, non espera. Ao subir, o evento leva o carácter que escribe a tecla, coma no Windows Terminal: pregúntaselle a Windows con [`character`](#system-e-windows-o-que-se-lle-pregunta-a-windows).

- `..waiting.event` é a **sintaxe de actualización** dun `struct`: un `KeyEvent` cos campos que se escriben e, os demais, os de `waiting.event`.
- `if (…) && let Some(system) = …` é unha ***let chain***, da edición 2024 de Rust: unha condición e un patrón no mesmo `if`. O corpo só se executa se se cumpren os dous, e `system` só existe dentro del. Clippy pídea en vez de dous `if` aniñados (`collapsible_if`).

### `character`: o carácter dunha tecla

```rust
fn character(
    &self,
    system: &impl System,
    message: u32,
    unit: u16,
    bits: KeyBits,
    send: &mut dyn FnMut(KeyEvent),
) -> Destination {
    // The space of Alt+Space opens the menu of the window, as its key.
    if message == WM_SYSCHAR && unit == u16::from(b' ') {
        let controls = control_keys(&system.key_state(), bits.extended());
        if for_windows(VK_SPACE, controls) {
            return Destination::Windows;
        }
    }
    // A dead key writes nothing yet: its character goes with the next
    // key, as in the console of Windows.
    let dead = matches!(message, WM_DEADCHAR | WM_SYSDEADCHAR);
    let character = if dead { 0 } else { unit };
    if let Some(waiting) = self.waiting.take() {
        send(KeyEvent {
            character,
            ..waiting.event
        });
    } else if !dead {
        // A character without a key waiting for it: the second one of a
        // dead key and a key that do not join (´ and x write ´x), or one
        // from an IME. The key comes from the scan code, if it has one.
        let scan = bits.scan();
        let key = if scan == 0 {
            0
        } else {
            system.key_at(scan, bits.extended())
        };
        let event = KeyEvent {
            key,
            scan,
            character,
            down: !bits.up(),
            controls: control_keys(&system.key_state(), bits.extended()),
            repeat: bits.repeat(),
        };
        send(event);
        // Without a key, nothing goes up after it: it goes up at once, as
        // a key. PSReadLine takes two of the same character in a row
        // that do not go up as three.
        if scan == 0 && event.down {
            send(KeyEvent {
                down: false,
                ..event
            });
        }
    }
    Destination::Program
}
```

- **O espazo de Alt+Espazo** vai a Windows, coma a súa tecla: con el, `DefWindowProcW` pídelle á xanela o seu menú (`WM_SYSCOMMAND`, con `SC_KEYMENU` e o espazo), que desde a subfase 2.9, coa barra de título de meiga, abre a xanela ([O menú co teclado](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)).
- **Unha tecla morta** non escribe nada aínda: o seu evento vai co carácter 0, e o carácter composto chega coa tecla seguinte, coma na consola de Windows. O seu `WM_DEADCHAR` sempre chega despois da tecla, que o espera; sen ela, non fai nada.
- **Un carácter coa súa tecla esperando** completa o evento, que vai xa.
- **Un carácter sen tecla** vai nun evento propio: o segundo de ´ e x, que escriben ´x, porque a X só espera polo primeiro; ou un do IME ou do panel de emoji, que chega sen ningunha tecla ([Tecnoloxías › O IME](../tecnoloxias.md#43-o-ime-e-o-panel-de-emoji)). A tecla sae do código de exploración do `lParam` ([`key_at`](#system-e-windows-o-que-se-lle-pregunta-a-windows)), coma na consola de Windows; os do IME, que non o teñen, van coa tecla 0. Esa tecla pode non ser a que sobe despois: co Bloq Num activado, o 2 de ´2, escrito no teclado numérico, chega coa tecla da frecha abaixo, e a tecla sobe coa do 2. Desde a terceira revisión do código da 2.4, a vista recoñéceo polo sitio da tecla ([Código › meiga › `DownKey`](meiga.md#as-teclas-e-o-foco-key-e-focus)).
- **Sen código de exploración, baixa e sobe á vez**, desde a 4.2, coma di o comentario: un carácter do IME, do panel de emoji ou do ditado, ou un `WM_CHAR` que publica un programa, non ten ningunha tecla que suba despois del, así que, despois do seu evento de baixar, vai o mesmo evento de subir: `down: false` e o resto de `event`, que é `Copy` e se pode enviar dúas veces. Sen el, PSReadLine, na 2.4.5 e na 2.0.0, lía coma tres dous caracteres iguais seguidos que só baixaban: `abba` saía `abbba`, comprobado no ConPTY de meiga; os programas que len as teclas con `[Console]::ReadKey` líanos ben. Atopouno na 4.2 [`check-shell.ps1`](ferramentas.md#toolscheck-shellps1), que teclea as súas ordes coma un IME, sen as súas teclas. O segundo carácter dunha tecla morta que non se xunta ten o código da súa tecla, que sobe despois: non leva o evento de subir de máis. O Windows Terminal, na v1.25.3131.0, envía dun carácter só o evento de baixar, coa tecla do último evento de tecla, se é do mesmo código de exploración, coa do código ou coa que dá `VkKeyScanW` ([`Terminal::SendCharEvent`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalCore/Terminal.cpp#L727-L782)).

### `for_windows` e `control_keys`

```rust
fn for_windows(key: u16, controls: ControlKeys) -> bool {
    controls.alt() && !controls.ctrl() && matches!(key, VK_F4 | VK_SPACE)
}

fn control_keys(keys: &KeyState, extended: bool) -> ControlKeys {
    let mut controls = ControlKeys::empty();
    for (key, control) in [
        (VK_RMENU, ControlKeys::RIGHT_ALT),
        (VK_LMENU, ControlKeys::LEFT_ALT),
        (VK_RCONTROL, ControlKeys::RIGHT_CTRL),
        (VK_LCONTROL, ControlKeys::LEFT_CTRL),
        (VK_SHIFT, ControlKeys::SHIFT),
    ] {
        if keys.down(key) {
            controls |= control;
        }
    }
    for (key, control) in [
        (VK_NUMLOCK, ControlKeys::NUM_LOCK),
        (VK_SCROLL, ControlKeys::SCROLL_LOCK),
        (VK_CAPITAL, ControlKeys::CAPS_LOCK),
    ] {
        if keys.toggled(key) {
            controls |= control;
        }
    }
    if extended {
        controls |= ControlKeys::ENHANCED;
    }
    controls
}
```

- **`for_windows`**: Alt+F4 e Alt+Espazo, coma no Windows Terminal. Con Ctrl, non: Ctrl e Alt son tamén AltGr ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)), e Ctrl+Alt+F4 vai ao programa.
- **`control_keys`** converte o estado das teclas nos bits da consola. Windows garda as modificadoras de cada lado (`VK_LMENU` e `VK_RMENU`, `VK_LCONTROL` e `VK_RCONTROL`), e o evento di cal está premida; de Maiús abonda con saber se o está, coma na consola. Das teclas de bloqueo, mira se están activadas. AltGr dá o Ctrl esquerdo e o Alt dereito, coma o describe Windows.
- Os pares nun *array* e o `for` evitan repetir oito veces o mesmo `if`.

### `KeyBits` e `KeyState`

```rust
#[derive(Clone, Copy)]
struct KeyBits(u32);

impl KeyBits {
    fn repeat(self) -> u16 {
        (self.0 as u16).max(1)
    }

    fn scan(self) -> u16 {
        ((self.0 >> 16) & 0xff) as u16
    }

    fn extended(self) -> bool {
        self.0 & (1 << 24) != 0
    }

    fn up(self) -> bool {
        self.0 & (1 << 31) != 0
    }
}

struct KeyState([u8; 256]);

impl KeyState {
    fn down(&self, key: u16) -> bool {
        self.0[usize::from(key & 0xff)] & 0x80 != 0
    }

    fn toggled(&self, key: u16) -> bool {
        self.0[usize::from(key & 0xff)] & 0x01 != 0
    }
}
```

- **`KeyBits`** le o `lParam` dunha mensaxe de tecla ou de carácter ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)): as repeticións, nos bits 0–15, e polo menos 1; o código de exploración, nos 16–23; se a tecla é estendida, no 24; e se sobe, no 31. As mensaxes dos caracteres levan os da súa tecla.
- **`KeyState`** son os 256 bytes de `GetKeyboardState`, un por código de tecla virtual: o bit alto (`0x80`), se a tecla está abaixo, e o baixo (`0x01`), se está activada. `key & 0xff` deixa o índice dentro do *array*, así que nunca falla.

### `System` e `Windows`: o que se lle pregunta a Windows

```rust
trait System {
    fn key_state(&self) -> KeyState;
    fn posted_character(&self) -> Option<bool>;
    fn take_character(&self, system: bool) -> u16;
    fn character(&self, key: u16, scan: u16, keys: &KeyState) -> u16;
    fn key_at(&self, scan: u16, extended: bool) -> u16;
}

const fn character_messages(system: bool) -> (u32, u32) {
    if system {
        (WM_SYSCHAR, WM_SYSDEADCHAR)
    } else {
        (WM_CHAR, WM_DEADCHAR)
    }
}
```

**`System`** son as cinco preguntas que o teclado lle fai a Windows:

| Función | Que responde |
|---|---|
| `key_state` | O estado das teclas. |
| `posted_character` | Se hai un carácter na cola: `Some(false)` en `WM_CHAR` ou `WM_DEADCHAR`, `Some(true)` en `WM_SYSCHAR` ou `WM_SYSDEADCHAR`, e `None` se non hai ningún. |
| `take_character` | Saca da cola o primeiro carácter dun tipo ou do outro: a súa unidade UTF-16, ou 0 se é dunha tecla morta ou se non hai ningún. |
| `character` | O que escribe unha tecla co estado das teclas, ou 0. |
| `key_at` | A tecla dun código de exploración, ou 0. |

- **`character_messages`** dá o rango das mensaxes dos caracteres, sen Alt ou con el. Cada par vai seguido, `WM_CHAR` (`0x0102`) e `WM_DEADCHAR` (`0x0103`), e `WM_SYSCHAR` (`0x0106`) e `WM_SYSDEADCHAR` (`0x0107`): o rango colle o carácter e a tecla morta, e ningunha outra mensaxe.

```rust
struct Windows(HWND);

impl Windows {
    fn peek(&self, (first, last): (u32, u32), remove: u32) -> Option<MSG> {
        let mut message = MSG::default();
        // SAFETY: `message` is a valid MSG for PeekMessageW to fill in. The
        // range only has character messages, which are posted, not input.
        let found = unsafe { PeekMessageW(&mut message, self.0, first, last, remove) } != 0;
        found.then_some(message)
    }
}

impl System for Windows {
    fn key_state(&self) -> KeyState {
        let mut keys = KeyState([0; 256]);
        // SAFETY: GetKeyboardState fills in the 256 bytes of the array. If it
        // fails, they stay 0: every key is up.
        unsafe { GetKeyboardState(keys.0.as_mut_ptr()) };
        keys
    }

    fn posted_character(&self) -> Option<bool> {
        [false, true]
            .into_iter()
            .find(|&system| self.peek(character_messages(system), PM_NOREMOVE).is_some())
    }

    fn take_character(&self, system: bool) -> u16 {
        let (first, last) = character_messages(system);
        match self.peek((first, last), PM_REMOVE) {
            // The UTF-16 unit is in the low 16 bits.
            Some(message) if message.message == first => message.wParam as u16,
            _ => 0,
        }
    }
```

- **`peek`** busca na cola da xanela a primeira mensaxe do rango con [`PeekMessageW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-peekmessagew): con `PM_NOREMOVE` déixaa alí, e con `PM_REMOVE` sácaa, e a xanela xa non a recibe. Os caracteres son mensaxes publicadas, e o rango non colle ningunha mensaxe de entrada: as teclas e o rato que esperan na cola seguen alí, na súa orde. `then_some` converte o `bool` nun `Option`.
- **`key_state`**: se `GetKeyboardState` falla, todas as teclas quedan arriba, e o evento vai sen modificadoras, en vez de non ir.
- **`posted_character`** mira primeiro os caracteres sen Alt e despois os con Alt. `find` dá o primeiro valor que cumpre a condición, ou `None`.
- **`take_character`**: a garda do `match` (`if message.message == first`) distingue o carácter, `WM_CHAR` ou `WM_SYSCHAR`, da tecla morta, que dá 0.

```rust
    fn character(&self, key: u16, scan: u16, keys: &KeyState) -> u16 {
        let mut buffer = [0_u16; 2];
        // SAFETY: the state has the 256 bytes of every key, and the buffer
        // has room for the 2 units that it says. Bit 0 of the flags: as if a
        // menu were open, so that the keys of the keypad with Alt do not
        // count for a character code. Bit 2: the state of the keyboard does
        // not change, as a dead key that went down before (Windows 10 1607
        // and later). GetKeyboardLayout(0): the layout of this thread.
        let written = unsafe {
            ToUnicodeEx(
                u32::from(key),
                u32::from(scan),
                keys.0.as_ptr(),
                buffer.as_mut_ptr(),
                2,
                0b101,
                GetKeyboardLayout(0),
            )
        };
        // -1: a dead key. 2: a dead key went down before, and the key does
        // not join with it: it is not the character of this key alone.
        if matches!(written, 1 | -1) {
            buffer[0]
        } else {
            0
        }
    }

    fn key_at(&self, scan: u16, extended: bool) -> u16 {
        // The scan codes of the extended keys start with E0.
        let code = u32::from(scan) | if extended { 0xe000 } else { 0 };
        // SAFETY: MapVirtualKeyW has no preconditions, and returns 0 if no
        // key has the scan code.
        let key = unsafe { MapVirtualKeyW(code, MAPVK_VSC_TO_VK_EX) };
        u16::try_from(key).unwrap_or(0)
    }
}
```

- **`character`** pregunta con [`ToUnicodeEx`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-tounicodeex) que escribe a tecla, co estado das teclas da mensaxe e a distribución do fío (`GetKeyboardLayout(0)`). Os *flags* `0b101`: o bit 0, coma se houbese un menú aberto, para que as teclas do teclado numérico con Alt non conten coma un código de carácter; e o bit 2, para non cambiar o estado do teclado: sen el, preguntar por unha tecla morta deixaríaa pendente, e a tecla seguinte escribiría outra cousa. Devolve cantas unidades escribiu: 1, un carácter; -1, unha tecla morta, co seu acento; e 2, que unha tecla morta pendente non se xunta con esta tecla, así que eses dous caracteres non son os da tecla soa: dá 0, coma cando non escribe nada.
- **`key_at`** pregunta con [`MapVirtualKeyW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-mapvirtualkeyw) que tecla está nun código de exploración. `MAPVK_VSC_TO_VK_EX` distingue as teclas de cada lado, coma `VK_LSHIFT` e `VK_RSHIFT`, e as estendidas van co prefixo `0xE0`. O resultado é un `u32`: `u16::try_from` convérteo, e dá 0 se non cabe.

### Probas do teclado

Dez probas, cun Windows falso, `Fake`, que responde ás preguntas de `System`: ten as teclas que están abaixo e as activadas, unha cola coas mensaxes dos caracteres que publicaría `TranslateMessage`, o que escribe cada tecla ao subir e a tecla de cada código de exploración. `Test` pásalle as mensaxes ao teclado e garda os eventos que envía, e `next_character` fai coma o bucle de mensaxes: dálle á xanela a seguinte mensaxe da cola.

| Proba | Que comproba |
|---|---|
| `a_key_that_writes_a_character_waits_for_it` | A A baixa e non envía nada ata que chega o seu `WM_CHAR`; entón, o evento co carácter. Ao subir, o evento leva o carácter sen ningunha mensaxe máis. |
| `keys_without_a_character_go_at_once` | A frecha esquerda, unha tecla estendida, vai de inmediato; e unha repetida tres veces máis rápido do que a xanela a colle, nun evento coas tres. |
| `posted_key_messages_keep_the_order_of_their_keys` | A e B publicadas á vez, coma as envía un programa, cos caracteres despois de todas: cada evento leva o seu, na orde das teclas. |
| `a_dead_key_goes_down_without_its_character` | ´ baixa co carácter 0, e o seu `WM_DEADCHAR` non envía nada máis. |
| `a_character_without_its_key_takes_the_key_of_its_scan_code` | ´ e x: o evento da X leva o ´, e o x vai noutro, coa tecla do seu código de exploración, só ao baixar: a súa tecla sobe despois. Un carácter do IME, sen código, vai coa tecla 0; desde a 4.2, son dous seguidos, e cada un baixa e sobe á vez, coma di o comentario. |
| `a_key_that_goes_up_leaves_the_characters_of_the_keys_before_it` | ´ e x publicadas: a X sobe antes de que cheguen os seus dous caracteres, e o segundo non é para o evento de subir. O caso que atopou a CI. |
| `the_character_of_alt_and_the_keypad_goes_when_alt_goes_up` | Alt+0225: o á vai no evento de Alt ao subir, coma o espera .NET. |
| `the_control_keys_come_from_the_state_of_the_keys` | AltGr+2 con Bloq Maiús e Bloq Num activados, e a frecha esquerda co Alt esquerdo, o Ctrl dereito, Maiús e Bloq Despr: os bits de cada caso. |
| `alt_f4_and_alt_space_go_to_windows` | Alt+F4, Alt+Espazo e o seu espazo van a Windows, sen eventos; Alt só, F10 e Ctrl+Alt+F4, ao programa. |
| `the_windows_keys_and_the_keys_of_an_ime_do_not_go_to_the_program` | As teclas de Windows e `VK_PROCESSKEY` non dan ningún evento. |

Co Windows de verdade compróbao [`tools/check-keyboard.ps1`](ferramentas.md#toolscheck-keyboardps1): publica as mensaxes das teclas na xanela de meiga e mira o que le PowerShell no terminal.

## `crates/meiga-win/src/window.rs`

A xanela de meiga, o bucle de mensaxes, o temporizador dos fotogramas e unha mensaxe de erro. Desde a subfase 1.6, tamén o seu título, o aviso que a esperta desde outro fío e os axustes do cursor de Windows; desde a 1.7, as mensaxes do teclado van ao [teclado da xanela](#cratesmeiga-winsrckeyboardrs); desde a 1.8, o rato: a súa captura, a forma do punteiro, o punto da roda e os axustes do rato de Windows, xunto coa caixa de mensaxe que pregunta antes de pegar e se a xanela está en primeiro plano; desde a 1.9, o cambio de escala, que o *handler* coñece antes ca o tamaño novo, e o aviso de cando o punteiro sae da área cliente; desde a 2.2, o número que leva cada aviso doutro fío e o peche da xanela desde o programa; e desde a 2.5, o aviso de que a xanela xa está na pantalla e pintada, e unha caixa de mensaxe que só avisa, para os erros da configuración. Desde a 2.9, a barra de título de meiga: a xanela quita a barra de título de Windows, dille a Windows que é cada parte da barra que debuxa o programa, e trata o rato no marco, os botóns e o menú da xanela ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), [Arquitectura › As tabs na barra de título](../arquitectura.md#as-tabs-na-barra-de-título)). Desde a 3.3, o *handler* sabe dos botóns que baixan onde manexa o rato Windows antes de que Windows actúe ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5). Os fragmentos de código desta sección son extractos: omiten os comentarios `// SAFETY:`, que no arquivo van antes de cada bloque `unsafe`, e algún outro comentario.

Así vive a xanela, desde que se crea ata que a pecha o usuario ou, desde a subfase 2.2, o programa:

```mermaid
sequenceDiagram
    participant M as meiga (App)
    participant W as meiga-win
    participant S as Windows
    M->>W: Window::create
    W->>S: CreateWaitableTimerExW, RegisterClassExW e CreateWindowExW
    W->>S: SetWindowPos (SWP_FRAMECHANGED), desde a 2.9, coa barra de título de meiga
    M->>W: window.run(&mut app)
    W->>S: ShowWindow e UpdateWindow
    S->>W: WM_PAINT
    W->>M: app.paint (copia o framebuffer á xanela)
    W->>M: app.event(Shown), desde a 2.5, coa xanela xa pintada
    loop ata WM_QUIT
        W->>S: PeekMessageW: trata as mensaxes que haxa
        W->>S: MsgWaitForMultipleObjectsEx (o fío dorme)
        alt chega unha mensaxe
            S-->>W: DispatchMessageW → window_proc
            W->>M: app.event(…) ou app.paint(…)
        else vence o temporizador dos fotogramas
            W->>M: app.event(FrameTimer)
        end
    end
    Note over S: o usuario preme X, ou o programa chama a window.close(), desde a 2.9 tamén co botón de pechar da barra de título de meiga: WM_CLOSE → DestroyWindow → WM_DESTROY
    W->>S: PostQuitMessage(0) en WM_DESTROY
    W-->>M: run devolve Ok(()) → código de saída 0
```

### Importacións e constantes

```rust
use std::cell::{Cell, RefCell};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use std::{io, mem, ptr};

use meiga_core::geometry::{Point, Rect, Size};
use meiga_core::mouse::{Button, ClickSettings, Modifiers};
use meiga_core::ui::titlebar::{Hit, TitleBar, min_client};
use windows_sys::Win32::Foundation::{ … };
…
/// Name of the window class of meiga windows.
const CLASS_NAME: &str = "meiga";

/// Identifier of the window timer that replaces the frame timer while
/// Windows runs its own message loop.
const FRAME_TIMER_ID: usize = 1;
```

- As funcións, os tipos e as constantes de `windows-sys` levan exactamente os nomes da documentación de Microsoft (`CreateWindowExW`, `WM_DESTROY`…), así que se poden buscar alí directamente.
- `ptr::null()` e `ptr::null_mut()` crean punteiros nulos, o `NULL` de C, que as APIs de Windows usan para «ningún» ou «o valor por defecto».
- `CLASS_NAME`: o nome da clase de xanela de meiga. `tools/check-window.ps1` compróbao.
- `FRAME_TIMER_ID`: o número do temporizador de xanela que substitúe o dos fotogramas nos bucles modais. Cada temporizador dunha xanela identifícase cun número, e chega con el na mensaxe `WM_TIMER`.
- `MAX_BLINK_MS` e `DEFAULT_CARET_TIMEOUT`, desde a subfase 1.6, son o tempo máis longo do pestanexo e o tempo de espera por defecto do cursor: explícanse con [`caret_settings`](#caretsettings-e-caret_settings).
- `Point` e `ClickSettings`, de `meiga-core`, desde a subfase 1.8: o punto da roda, que a xanela pasa á área cliente, e as medidas do dobre clic, que van nos [axustes do rato](#mousesettings-e-mouse_settings).
- `TrackMouseEvent`, `TRACKMOUSEEVENT` e `TME_LEAVE`, de `Win32_UI_Input_KeyboardAndMouse`, desde a subfase 1.9: o aviso de cando o punteiro sae da área cliente ([`track_mouse_leave`](#windowtrack_mouse_leave)).
- `WM_CLOSE`, desde a subfase 2.2: a mensaxe coa que [`close`](#windowclose) pecha a xanela.
- **Desde a subfase 2.9**, o que necesita a barra de título de meiga ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)). De `std`, `OnceLock`, que garda a función de `shell32.dll` despois de buscala a primeira vez, e `mem`, co que se lle dá a súa firma ([`app_bar_message`](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)); e `io`, co que se le o erro da clase que xa está rexistrada ([`create`](#windowcreate)). De `meiga-core`, `Button` e `Modifiers`, cos que a xanela fai os eventos do rato no marco ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)); e `Hit`, `TitleBar` e `min_client`, o que é cada parte da barra para Windows e a área cliente máis pequena ([Código › meiga-core › `ui/titlebar.rs`](meiga-core.md#cratesmeiga-coresrcuititlebarrs)). De [`event.rs`](#cratesmeiga-winsrceventrs), `WM_MOUSELEAVE`, `NonClient`, `decode_nonclient` e `point`: a xanela trata ela mesma a saída do punteiro e as mensaxes do rato no marco. E de `windows-sys`, entre outras, as mensaxes do marco (`WM_NCCALCSIZE`, `WM_NCHITTEST`, `WM_NCMOUSEMOVE`…) e `WM_GETMINMAXINFO`, as respostas de `WM_NCHITTEST` (`HTCAPTION`, `HTTOP`…), `TME_NONCLIENT`, o menú da xanela e as súas ordes (`GetSystemMenu`, `SC_MINIMIZE`…), `GetSystemMetricsForDpi` e o monitor da xanela maximizada (`MonitorFromRect` e `GetMonitorInfoW`), todas en *features* que xa estaban ([`Cargo.toml`](#cratesmeiga-wincargotoml)).
- **Desde a subfase 3.3**, as mensaxes dos botóns que baixan no marco (`WM_NCLBUTTONDOWN`, `WM_NCLBUTTONDBLCLK`…), coas que a xanela, sen a barra de título de meiga, lle di ao *handler* que baixou un botón na barra de título ou no marco de Windows ([`window_proc`](#window_proc)).

### `CUSTOM_FRAME`, `TOP_LEFT_CORNER` e `AUTOHIDE_TASKBAR`

```rust
/// Where the flag of the title bar of meiga ([`WindowOptions::title_bar`])
/// is, in the extra bytes of each window of the class: the window procedure
/// reads it also before [`Window::run`], while Windows creates the window
/// and asks for its frame.
const CUSTOM_FRAME: i32 = 0;

/// How far from its left side the top edge of a window resizes it also to
/// the left, in pixels at any scale: as on a window of Windows 11 with the
/// title bar of Windows, which does not scale it.
const TOP_LEFT_CORNER: i32 = 19;

/// The pixels that a maximized window leaves free on an edge of its monitor
/// with a taskbar that hides itself, so that the pointer can show it, as in
/// Windows Terminal.
const AUTOHIDE_TASKBAR: i32 = 2;
```

Desde a subfase 2.9, as constantes da barra de título de meiga ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)):

| Constante | Que é |
|---|---|
| `CUSTOM_FRAME` | Onde vai a marca da barra de título de meiga nos bytes extra de cada xanela da clase: no índice 0, o primeiro. A clase reserva eses bytes ([`create`](#windowcreate)), e [`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame) pon a marca. O *window procedure* le a marca en `WM_NCCALCSIZE` e `WM_GETMINMAXINFO`, que chegan tamén antes de [`run`](#windowrun), mentres Windows crea a xanela e calcula o seu marco: daquela aínda non pode chegar á `Window` ([`State`](#state-e-installed-o-handler-dentro-do-window-procedure)), e por iso a marca vai na propia xanela. |
| `TOP_LEFT_CORNER` | Ata onde redimensiona en diagonal o bordo de arriba, desde o lado esquerdo da xanela: 19 píxeles, a calquera escala, coma co marco de Windows, que tampouco os escala ([Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)). Co marco propio, `DefWindowProcW` só dá esa esquina no marco da esquerda; na banda da barra de meiga, dáa [`hit_test`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows), que lle resta o marco da esquerda, porque a barra conta desde a área cliente ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 2). |
| `AUTOHIDE_TASKBAR` | Os píxeles que deixa libres a xanela maximizada nun bordo do monitor onde se oculta a barra de tarefas, para que o punteiro a poida mostrar: 2, coma o Windows Terminal e Chrome (decisión 7, [a barra de tarefas que se oculta](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)). |

As tres son `i32`: o tipo do índice de `GetWindowLongPtrW` e das coordenadas dun `RECT`, cos que se usan.

### `WindowOptions` e `Window`

```rust
/// How a new window looks.
pub struct WindowOptions<'a> {
    /// The text of the window, which the taskbar shows, and the title bar of
    /// Windows, if the window has it.
    pub title: &'a str,
    /// Whether the window has the title bar of meiga: its client area goes
    /// up to the top of the window, where the title bar of Windows would
    /// be, and the handler draws it, and tells the window what each part of
    /// it is with [`Window::set_title_bar`]. The window keeps the frame of
    /// Windows on its other sides, which resizes it. Without it, the window
    /// has the frame and the title bar of Windows.
    pub title_bar: bool,
}

pub struct Window {
    handle: HWND,
    timer: FrameTimer,
    arrow: HCURSOR,
    text: HCURSOR,
    /// The pointer over the client area.
    pointer: Cell<HCURSOR>,
    /// Whether the window has the title bar of meiga.
    custom: bool,
    /// What each part of the title bar of meiga is, from the handler.
    title_bar: Cell<Option<TitleBar>>,
    /// What the pointer was over for Windows in the last mouse message: its
    /// answer to `WM_NCHITTEST`, `HTCLIENT` over the client area.
    hit: Cell<u32>,
    /// Whether the window watches for the pointer to leave it.
    leave: Cell<Leave>,
    /// Whether the window asked Windows again to tell when the pointer
    /// leaves, after it went from a part of the window to another, since the
    /// pointer last moved.
    retracked: Cell<bool>,
}
```

- `WindowOptions` agrupa o aspecto da xanela nova: o título e, desde a subfase 2.9, se ten a barra de título de meiga. `<'a>` é un **tempo de vida** (*lifetime*): o título é un texto prestado, e o compilador garante que `WindowOptions` non se usa despois de que ese texto deixe de existir. Na subfase 1.1 levaba tamén a cor do fondo; desde a 1.2, o fondo debúxao o programa no seu *framebuffer*. Desde a 1.6, o título pódese cambiar despois con [`set_title`](#windowset_title).
- **`title`** é o texto da xanela: o que mostran a barra de tarefas e Alt+Tab e, se a xanela a ten, a barra de título de Windows. Ata a 2.8, o seu comentario dicía «Text of the title bar». Coa barra de título de meiga, ningunha parte da xanela o debuxa: o título de cada tab vai na súa tab ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 1).
- **`title_bar`**, desde a 2.9: se a xanela ten a barra de título de meiga. A súa área cliente chega entón ata o bordo de arriba da xanela, onde iría a barra de título de Windows; o *handler* debuxa alí a súa barra, e dille á xanela que é cada parte dela ([`set_title_bar`](#windowset_title_bar)); e Windows mantén o seu marco nos outros tres lados, que redimensiona a xanela coma sempre ([`WM_NCCALCSIZE`](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba)). Sen ela, a xanela ten o marco e a barra de título de Windows, coma ata a 2.8. O programa pídea sempre, salvo nos modos `--bench`, que non teñen barra de tabs ([Código › meiga › `main.rs`](meiga.md#cratesmeigasrcmainrs)); e se Windows non deixa cambiar o marco, a xanela queda co seu ([`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame)).
- `Window` garda o **HWND**, o *handle* da xanela: un número opaco que a identifica ante Windows. En `windows-sys`, `HWND` é un punteiro (`*mut c_void`), e por iso Rust non deixa pasar unha `Window` a outro fío (os punteiros non son `Send`). É xusto a regra de Win32: unha xanela pertence ao fío que a crea, e as súas mensaxes chegan só a ese fío. Para avisala desde outro fío está o [`Waker`](#windowwaker-e-waker).
- `timer` é o [temporizador dos fotogramas](#o-temporizador-dos-fotogramas), que vive tanto coma a xanela.
- `arrow` e `text`, desde a subfase 1.8, son os dous punteiros do rato que carga [`create`](#windowcreate): a frecha e a barra de texto. `pointer` é o que se mostra na área cliente, e empeza coa frecha: cámbiao [`set_pointer`](#windowset_pointer-e-pointer). Vai nun `Cell`, coma o estado do temporizador, porque cambia a través de `&self`. `HCURSOR`, o *handle* dun cursor, é en `windows-sys` un punteiro sen tipo, coma `HWND`.
- **Desde a 2.9**, cinco campos máis, para a barra de título de meiga:
  - `custom`, se a ten: se a pediron as opcións e Windows deixou cambiar o marco ([`has_title_bar`](#windowhas_title_bar-e-windowresize_band));
  - `title_bar`, o que lle dixo o *handler* a última vez que é cada parte dela ([`set_title_bar`](#windowset_title_bar)), ou `None` antes da primeira;
  - `hit`, o que había debaixo do punteiro para Windows na última mensaxe do rato: a resposta de `WM_NCHITTEST`, que levan as mensaxes do rato no marco, ou `HTCLIENT` coas da área cliente e ao principio ([`window_proc`](#window_proc));
  - `leave` e `retracked`, se a xanela vixía a saída do punteiro, e se xa pediu o aviso outra vez desde o último movemento ([`Leave`](#leave-rearm-e-mouse_left)).

  Todos menos `custom`, que non cambia, van nun `Cell`, coma `pointer`, porque cambian a través de `&self`. `Cell::get` devolve unha copia, e só vale para tipos `Copy`, coma `TitleBar`: uns poucos números.
- **`Drop`.** Ao destruír unha `Window`, se a xanela aínda existe (`IsWindow`), destrúese con `DestroyWindow`. Normalmente xa non existe, porque a pechou o usuario ou, desde a subfase 2.2, o programa, con [`close`](#windowclose); pero se `run` remata por un erro, ou se o programa falla antes de `run`, a xanela non queda orfa. Destruíla deixa un `WM_QUIT` na cola, que [`show_error`](#is_remote_session-e-show_error) ten en conta. Despois, o `Drop` de `FrameTimer` pecha o temporizador.

### `Window::create`

```rust
let timer = FrameTimer::new()?;
let instance = unsafe { GetModuleHandleW(ptr::null()) };
```

- Primeiro créase o temporizador dos fotogramas: se Windows non o puidese crear, non tería sentido seguir.
- `GetModuleHandleW(null)` dá o *handle* do propio `meiga.exe` (`HINSTANCE`), que está cargado mentres o proceso corre. Identifica o módulo que rexistra a clase.

```rust
let (arrow, text) = unsafe {
    (
        LoadCursorW(ptr::null_mut(), IDC_ARROW),
        LoadCursorW(ptr::null_mut(), IDC_IBEAM),
    )
};
if arrow.is_null() || text.is_null() {
    return Err(Error::last("LoadCursorW"));
}
```

A frecha normal do rato e, desde a subfase 1.8, a barra de texto (`IDC_IBEAM`): os dous punteiros que usa a xanela ([`set_pointer`](#windowset_pointer-e-pointer)). Os cursores do sistema cárganse sen *handle* de módulo, e nunca se destrúen: a `Window` pode gardalos mentres viva. A clase leva a frecha: sen cursor na clase, o rato quedaría coa forma que tiña ao entrar na xanela, por exemplo a de redimensionar.

```rust
let class_name = wide(CLASS_NAME);
let class = WNDCLASSEXW {
    cbSize: size_of::<WNDCLASSEXW>() as u32,
    lpfnWndProc: Some(window_proc),
    // The flag of the title bar of meiga (CUSTOM_FRAME).
    cbWndExtra: size_of::<isize>() as i32,
    hInstance: instance,
    hCursor: arrow,
    lpszClassName: class_name.as_ptr(),
    ..Default::default()
};
if unsafe { RegisterClassExW(&class) } == 0 {
    // Another window of this process registered it: the same class.
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS as i32) {
        return Err(Error::new("RegisterClassExW", error));
    }
}
```

- Unha **clase de xanela** é o molde das xanelas: o nome, a función que trata as súas mensaxes (o *window procedure*), o cursor e a brocha do fondo.
- `cbSize`: moitas estruturas de Windows levan o seu propio tamaño, para que Windows saiba que versión da estrutura recibe. `size_of` dáo en bytes, e `as u32` convérteo ao tipo do campo.
- `lpfnWndProc: Some(window_proc)`: a función que recibirá as mensaxes. En `windows-sys` é un `Option`, porque en C pode ser nula.
- **Sen brocha.** Na subfase 1.1, a clase levaba unha brocha coa que Windows pintaba o fondo (`WM_ERASEBKGND`). Agora o programa pinta todos os píxeles en `WM_PAINT`, desde o seu *framebuffer*: borrar antes o fondo sería pintar dúas veces, e ademais faría parpadear a xanela, porque se vería un instante o fondo antes do contido.
- `..Default::default()`: os campos que non se nomean quedan a cero. Entre eles, `style`: a clase non leva `CS_HREDRAW` nin `CS_VREDRAW`, que farían que Windows repintase a xanela enteira cada vez que cambia de tamaño. Sen eles, só se pinta a parte nova que queda á vista: menos traballo, como manda o principio de debuxar só o que cambia.
- **`cbWndExtra`**, desde a subfase 2.9: os bytes extra que Windows reserva en cada xanela da clase para o programa, despois dos seus. Son os dun `isize`, 8, para a marca da barra de título de meiga, no índice [`CUSTOM_FRAME`](#custom_frame-top_left_corner-e-autohide_taskbar), coma di o comentario. Windows ponos a 0 ao crear a xanela, e lense e escríbense con `GetWindowLongPtrW` e `SetWindowLongPtrW`, coma `GWLP_USERDATA`, que ten toda xanela ([`State`](#state-e-installed-o-handler-dentro-do-window-procedure)).
- **Unha clase por proceso.** Unha clase só se pode rexistrar unha vez por proceso: a segunda vez, `RegisterClassExW` falla co erro `ERROR_CLASS_ALREADY_EXISTS` (1410). Ata a 2.8, `create` devolvía ese erro coma calquera outro, e a súa documentación dicía que se chamase unha soa vez por proceso. Desde a 2.9, tómao coma un éxito: a clase xa está rexistrada, e é a mesma, porque só a rexistra este código, coma di o comentario. Así, cada proba que crea unha xanela rexistra a clase, salvo que xa o fixese outra das que corren á vez noutros fíos ([Probas](#probas-1)); e o programa poderá crear máis xanelas cando as teña (mellora futura F6). `io::Error::last_os_error` le o código do erro do fío (`GetLastError`), e `raw_os_error` dá o seu número. Con calquera outro erro, `create` devólveo co nome da función ([`error.rs`](#cratesmeiga-winsrcerrorrs)).

```rust
let title = wide(options.title);
let handle = unsafe {
    CreateWindowExW(
        0,
        class_name.as_ptr(),
        title.as_ptr(),
        WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        ptr::null_mut(),
        ptr::null_mut(),
        instance,
        ptr::null(),
    )
};
```

Crea a xanela, aínda oculta:

| Argumento | Valor | Significado |
|---|---|---|
| Estilo estendido | `0` | Ningún. |
| Clase e título | `class_name`, `title` | Textos en UTF-16 rematados en 0 (ver [Conversións](#conversións)). Teñen que existir mentres dura a chamada: son variábeis da función, e viven ata o seu final. |
| Estilo | `WS_OVERLAPPEDWINDOW` | Unha xanela normal: barra de título, bordo para redimensionar e botóns de minimizar, maximizar e pechar. Sen `WS_VISIBLE`, nace oculta. Desde a subfase 2.9, tamén coa barra de título de meiga, que só cambia onde vai a área cliente: Windows segue facendo con ela o que fai coas outras xanelas, co seu marco, as ordes do menú da xanela, Win+frechas e os *snap layouts* ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 1); o menú ábreo a xanela, co botón dereito nas partes libres da barra e con Alt+Espazo (decisión 6). |
| Posición e tamaño | `CW_USEDEFAULT` | Windows escolle, en cascada respecto das últimas xanelas abertas. |
| Pai, menú e datos | nulos | Unha xanela de nivel superior, sen menú. |

`CreateWindowExW` envía xa algunhas mensaxes á xanela, entre elas un `WM_SIZE`, antes de que exista o *handler*: van a `DefWindowProcW`. Por iso o programa le o tamaño inicial con `client_size` antes de chamar a `run`.

```rust
let custom = options.title_bar && own_title_bar(handle);
Ok(Self {
    handle,
    timer,
    arrow,
    text,
    pointer: Cell::new(arrow),
    custom,
    title_bar: Cell::new(None),
    hit: Cell::new(HTCLIENT),
    leave: Cell::new(Leave::Off),
    retracked: Cell::new(false),
})
```

Desde a subfase 2.9, se as opcións piden a barra de título de meiga, [`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame) pásaa a ela antes de mostrala. A xanela nace co marco e a barra de título de Windows, e o primeiro cálculo da súa área cliente, o que fai `CreateWindowExW`, é o de Windows, coma en Chrome; despois, coa marca nos seus bytes extra, Windows calcúlao outra vez co marco propio ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 1).

- Con `&&`, `own_title_bar` só se chama se as opcións a piden. `custom` queda en `false` sen ela, e tamén se Windows non deixou cambiar o marco.
- Ese cambio tamén lle envía mensaxes á xanela, que tampouco chegan ao *handler*, que aínda non existe: a área cliente crece ata o bordo de arriba, e o programa le o seu tamaño con `client_size` despois.
- Os outros campos novos empezan sen barra (`None`), co punteiro na área cliente (`HTCLIENT`) e sen vixiar a súa saída (`Leave::Off` e `false`).

### `Window::client_size`

```rust
pub fn client_size(&self) -> Result<Size, Error> {
    let mut rect = RECT::default();
    if unsafe { GetClientRect(self.handle, &mut rect) } == 0 {
        return Err(Error::last("GetClientRect"));
    }
    // The client rectangle starts at (0, 0).
    Ok(Size::new(
        rect.right.max(0) as u32,
        rect.bottom.max(0) as u32,
    ))
}
```

O tamaño da área cliente: a xanela sen o marco de Windows e, se a xanela a ten, sen a barra de título de Windows. Coa barra de título de meiga, a área cliente chega ata o bordo de arriba, e inclúe a barra ([`WM_NCCALCSIZE`](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba)). Ata a 2.8, o comentario dicía «the window without its title bar and borders». `GetClientRect` devolve un rectángulo que empeza sempre en (0, 0), así que `right` e `bottom` son o ancho e o alto. `.max(0)` evita converter un número negativo a `u32`, que daría un número enorme.

### `Window::dpi`

```rust
pub fn dpi(&self) -> u32 {
    window_dpi(self.handle)
}
```

Os puntos por polgada do monitor da xanela: 96 ao 100 % de escala, 120 ao 125 % e 144 ao 150 %. O programa créa con el a fonte do texto, para que os glifos teñan o seu tamaño real ([Tecnoloxías › Manifesto e DPI](../tecnoloxias.md#23-manifesto-da-aplicación-e-dpi)).

Desde a subfase 2.9, o método chama a [`window_dpi`](#window_dpi-e-frame), que ten o código que tiña el ata entón: o *window procedure* tamén necesita o DPI, en `WM_NCCALCSIZE` e `WM_GETMINMAXINFO`, e alí só ten o *handle* da xanela.

- `GetDpiForWindow` dá o DPI que corresponde á escala da xanela: como meiga é *per monitor* v2, o do monitor onde está.
- Devolve 0 se o *handle* non é dunha xanela, que non pode pasar mentres exista a `Window`. Nese caso, o DPI por defecto, 96 (`USER_DEFAULT_SCREEN_DPI`), en vez dun erro.
- Cando a xanela pasa a outro monitor, ou cambia a escala do seu monitor, o DPI cambia. O programa leo ao arrancar e, desde a subfase 1.9, recibe o novo co evento [`DpiChanged`](#event-e-mousebutton), antes ca o tamaño novo da xanela ([`window_proc`](#window_proc)). Desde a revisión do código da 1.9, tamén o le cando se pecha a caixa de [`confirm`](#windowconfirm), por se cambiou mentres estaba aberta.

### `Window::is_minimized`

```rust
pub fn is_minimized(&self) -> bool {
    unsafe { IsIconic(self.handle) != 0 }
}
```

Desde a revisión do código da subfase 1.9: se a xanela está minimizada. [`IsIconic`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-isiconic) acepta calquera *handle*, e devolve un `BOOL` distinto de 0 se a xanela está minimizada. Ao pecharse a caixa de [`confirm`](#windowconfirm), o programa dálle á vista o tamaño da xanela coma se acabase de chegar nun `Resized`, que di tamén se está minimizada ([Código › meiga › `respond`](meiga.md#respond-o-que-pide-a-vista)). Minimizada, [`client_size`](#windowclient_size) dá 0 × 0, coma o `WM_SIZE` dunha xanela que se minimiza.

### `Window::is_maximized`

```rust
pub fn is_maximized(&self) -> bool {
    unsafe { IsZoomed(self.handle) != 0 }
}
```

Desde a subfase 2.9: se a xanela está maximizada. [`IsZoomed`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-iszoomed), coma `IsIconic`, acepta calquera *handle*, e devolve un `BOOL` distinto de 0 se a xanela está maximizada. Úsano a propia xanela, para a banda ([`resize_band`](#windowhas_title_bar-e-windowresize_band)), para o botón que maximiza ou restaura ([`toggle_maximize`](#windowminimize-windowtoggle_maximize-e-command)) e para o menú da xanela ([`system_menu`](#o-menú-da-xanela-system_menu)); e o programa, para a barra de tabs, que maximizada non ten banda e mostra o botón de restaurar ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)), cada vez que a xanela cambia de tamaño: o `Resized` non di se está maximizada ([`Event`](#event-e-mousebutton)).

### `Window::has_title_bar` e `Window::resize_band`

```rust
pub const fn has_title_bar(&self) -> bool {
    self.custom
}

pub fn resize_band(&self, dpi: u32) -> u32 {
    if self.custom && !self.is_maximized() {
        frame(dpi)
    } else {
        0
    }
}
```

Desde a subfase 2.9. O que necesita saber do marco da xanela a barra de tabs, que debuxa o programa ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)):

- **`has_title_bar`**: se a xanela ten a barra de título de meiga, se a pediron as opcións ([`WindowOptions`](#windowoptions-e-window)) e Windows deixou cambiar o marco ([`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame)). Con ela, a barra de tabs leva os botóns da xanela, e o programa dille á xanela que é cada parte dela ([`set_title_bar`](#windowset_title_bar)); sen ela, a barra vai debaixo da barra de título de Windows, co sitio deses botóns baleiro. É `const`: só le un campo, que non cambia.
- **`resize_band`**: cantos píxeles de arriba da área cliente redimensionan a xanela desde o seu bordo de arriba, a **banda** enriba das tabs: tantos coma o marco de Windows a `dpi` ([`frame`](#window_dpi-e-frame)) coa barra de título de meiga e a xanela restaurada, e ningún se non ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 2). A escala 100 % son 8 píxeles, e 11 ao 150 %. Maximizada non hai banda: a fila de arriba da pantalla é do que hai debaixo, unha tab, un botón ou unha parte libre da barra. A barra de tabs baixa as tabs o alto da banda, e píntaa coa súa cor ([Código › meiga-core › `ui/tabbar.rs`](meiga-core.md#cratesmeiga-coresrcuitabbarrs)); o que é a banda para Windows dío [`WM_NCHITTEST`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows).
- **Recibe o DPI.** Co cambio de escala, o programa fai a barra para a escala nova ao recibir `DpiChanged`, e pásalle o DPI do evento; noutro caso, o da xanela ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)).

Unha copia de meiga sen banda, na que `resize_band` dá sempre 0, falla [a proba de `window.rs`](#probas-1) e o paso 2 de `check-titlebar.ps1`; e outra que ten banda tamén coa xanela maximizada, o paso 7 da comprobación ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### `Window::set_title_bar`

```rust
pub fn set_title_bar(&self, bar: TitleBar) {
    self.title_bar.set(Some(bar));
}
```

Desde a subfase 2.9. O *handler* dille á xanela que é cada parte da súa barra: un [`TitleBar`](meiga-core.md#cratesmeiga-coresrcuititlebarrs) de `meiga-core`, co `Layout` da barra, onde están as tabs, os seus botóns, a banda e os botóns da xanela, e se hai un menú de meiga aberto. A xanela gárdao, e úsao desde a seguinte vez que Windows lle pregunte que hai debaixo do punteiro ([`WM_NCHITTEST`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows)).

- **Despois de cada evento.** O programa chámaa ao crear as tabs e despois de cada evento, porque cada un pode mover as partes da barra, ou abrir ou pechar un menú ([Código › meiga › `app.rs`](meiga.md#cratesmeigasrcapprs) e [`tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Só garda uns poucos números nun `Cell`: non chama a Windows, nin agarda.
- **Así a xanela responde sen o programa.** Windows pregunta que hai debaixo do punteiro cada vez que este se move, tamén mentres o *handler* trata outro evento, coma cunha caixa de mensaxe aberta, cando non pode responder ([`State`](#state-e-installed-o-handler-dentro-do-window-procedure)). A barra non cambia entre dous eventos, así que a que deu o *handler* despois do último segue valendo ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 12).
- **Sen a barra de título de meiga**, a xanela non a mira: `WM_NCHITTEST` vai enteira a `DefWindowProcW`. O programa só a chama se a xanela a ten ([`has_title_bar`](#windowhas_title_bar-e-windowresize_band)).

### `Window::run`

```rust
pub fn run(&self, handler: &mut dyn Handler) -> Result<(), HandlerError> {
    let state = State {
        window: self,
        handler: RefCell::new(handler),
        failure: RefCell::new(None),
        keyboard: Keyboard::default(),
    };
    let _installed = Installed::new(self.handle, &state);

    unsafe { ShowWindow(self.handle, SW_SHOWDEFAULT) };
    let result = if unsafe { UpdateWindow(self.handle) } == 0 {
        Err(Error::last("UpdateWindow"))
    } else {
        state.dispatch(Event::Shown);
        self.pump(&state)
    };
    if let Some(failure) = state.failure.take() {
        return Err(failure);
    }
    result.map_err(Into::into)
}
```

Mostra a xanela, píntaa, avisa ao *handler* con `Event::Shown` e entrégalle os seus eventos ata que se pecha.

- `&mut dyn Handler`: unha referencia a calquera valor que implemente `Handler`. `dyn` significa que o tipo concreto se coñece ao executar, non ao compilar: `meiga-win` non sabe nada de `App`.
- `State` e `Installed` (ver [máis abaixo](#state-e-installed-o-handler-dentro-do-window-procedure)) gardan na xanela o necesario para que o *window procedure* chegue ao *handler*. `_installed` vive ata o final da función; o guión baixo do nome di que non se usa, pero, ao contrario que `_` só, non se destrúe no momento.
- `SW_SHOWDEFAULT` mostra a xanela como pediu quen lanzou meiga: por exemplo, maximizada se o acceso directo di «Executar: maximizada». O valor que devolve `ShowWindow` é a visibilidade anterior, non un erro, así que non se comproba. Se o tamaño cambia, `ShowWindow` envía `WM_SIZE`, que xa chega ao *handler*.
- `UpdateWindow` envía `WM_PAINT` no momento, se hai algo que pintar, e non volta ata que a xanela está pintada. Así, cando empeza o bucle de mensaxes, o primeiro fotograma xa está feito. Por iso `measure-startup.ps1` mide ata ese punto (ver [Código › medición](perf.md#toolsperfmeasure-startupps1)).
- **`Shown`.** Desde a subfase 2.5, en canto `UpdateWindow` volta coa xanela pintada, `state.dispatch(Event::Shown)` dálle ao *handler* o evento [`Shown`](#event-e-mousebutton), unha vez, antes do bucle de mensaxes: é o primeiro momento no que o usuario ve a xanela. O programa mostra entón os erros do arquivo de configuración, se os hai, nunha caixa de mensaxe diante dela ([`alert`](#windowalert), [ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 8); se non os hai, non fai nada, e o bucle empeza coma antes. Desde a 2.5, `measure-startup.ps1` lanza meiga cun cartafol baleiro en `APPDATA`, sen `config.toml`: o arranque que mide é o dos valores por defecto, que non abre ningunha caixa.
  - `dispatch` entrega `Shown` coma calquera outro evento: se o *handler* xa fallou antes, por exemplo ao pintar, non lle chega; e se devolve un erro, a xanela destrúese, e o bucle remata no seu primeiro `WM_QUIT` (ver [`State`](#state-e-installed-o-handler-dentro-do-window-procedure)).
  - Os eventos das mensaxes que lle envía `ShowWindow` á xanela mentres a mostra, coma un `WM_SIZE` se cambia o tamaño ou o `WM_SETFOCUS` de cando a activa, chegan ao *handler* antes ca `Shown`.
  - Se `UpdateWindow` falla, non hai `Shown`: `run` devolve o erro.
- `pump` é o bucle de mensaxes. Cando remata, se o *handler* fallou nalgún momento, devólvese o seu erro, que é a causa de todo. Se non, o do bucle, convertido en `HandlerError` con `map_err(Into::into)`.

### O bucle de mensaxes: `pump`

```rust
fn pump(&self, state: &State<'_>) -> Result<(), Error> {
    let mut message = MSG::default();
    loop {
        while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            if message.message == WM_QUIT {
                return Ok(());
            }
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        let woke = unsafe {
            MsgWaitForMultipleObjectsEx(
                1,
                &self.timer.handle,
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        if woke == WAIT_OBJECT_0 {
            self.frame_timer_due(state);
        } else if woke == WAIT_FAILED {
            return Err(Error::last("MsgWaitForMultipleObjectsEx"));
        }
    }
}
```

O **bucle de mensaxes**, o corazón dun programa de Windows. Na subfase 1.1 era `GetMessageW`, que só sabe esperar mensaxes; agora ten que esperar tamén o temporizador dos fotogramas ([ADR 0008](../adr/0008-temporizador-dos-fotogramas.md)):

1. **Baleirar a cola.** `PeekMessageW` con `PM_REMOVE` colle a seguinte mensaxe, se a hai, e devolve 0 se a cola está baleira. Cada mensaxe pasa por `TranslateMessage`, que converte as pulsacións de teclas (`WM_KEYDOWN`) en caracteres (`WM_CHAR`) segundo a distribución do teclado e os publica na cola, onde os busca o [teclado da xanela](#cratesmeiga-winsrckeyboardrs), e por `DispatchMessageW`, que chama ao *window procedure* da súa xanela. Ao chegar `WM_QUIT`, o aviso de que o programa debe rematar, o bucle remata.
2. **Durmir.** `MsgWaitForMultipleObjectsEx` bloquea o fío ata que pasa unha destas cousas: chega unha mensaxe (`QS_ALLINPUT`: calquera tipo de mensaxe, tamén as que publica outro fío, como a do [`Waker`](#windowwaker-e-waker)) ou se sinala algún dos obxectos da lista, que eiquí é só o temporizador. `INFINITE`: sen tempo máximo. Mentres espera, **o fío non usa a CPU**, igual ca con `GetMessageW`: se non hai ningún fotograma pendente, o temporizador non está activo, e só esperta unha mensaxe.
3. **Que o espertou.** `WAIT_OBJECT_0` (o primeiro obxecto da lista) é o temporizador: `frame_timer_due` entrega o evento. Calquera outro valor bo, `WAIT_OBJECT_0 + 1`, significa que hai mensaxes, e o bucle volta ao paso 1. `WAIT_FAILED` é un erro.

- **`MWMO_INPUTAVAILABLE`.** Sen esta opción, `MsgWaitForMultipleObjectsEx` só esperta coas mensaxes que chegan **despois** da última vez que o fío mirou a cola. Algunhas funcións miran a cola sen sacar as mensaxes; con esta opción, esperta tamén se xa hai algunha esperando, e o bucle nunca queda durmido con mensaxes pendentes.
- `WaitForInputIdle`, que usan as ferramentas de comprobación e medición, segue funcionando: Windows considera o proceso listo cando o seu fío da interface espera sen mensaxes pendentes, tamén nesta función.

### O temporizador dos fotogramas

```rust
struct FrameTimer {
    handle: HANDLE,
    /// When it is due, while it is started.
    due: Cell<Option<Instant>>,
    /// Whether a message loop of Windows is running.
    modal: Cell<bool>,
}
```

O temporizador co que o programa pide un fotograma para dentro dun tempo ([ADR 0008](../adr/0008-temporizador-dos-fotogramas.md)). É un ***waitable timer*** de alta resolución: un obxecto de Windows que se sinala no momento pedido, e polo que o bucle de mensaxes espera. Os temporizadores das xanelas (`SetTimer`) só disparan nos tics do reloxo do sistema, cada 15,6 ms por defecto, e converterían 30 fotogramas por segundo en 21 (ver [Tecnoloxías › Temporizadores](../tecnoloxias.md#26-temporizadores-e-a-espera-do-fío-da-interface)).

- `due`: cando vence o fotograma pendente, ou `None` se non hai ningún.
- `modal`: se Windows está a executar un bucle de mensaxes propio (ver [os bucles modais](#os-bucles-modais-de-windows)).
- **`Cell`.** Os métodos de `Window` reciben `&self`, unha referencia compartida, que en Rust non permite cambiar nada. `Cell` permite cambiar o valor que garda tamén a través de `&self`, sempre copiándoo enteiro (`get`, `set`, `take`), sen referencias ao seu interior. É seguro porque `Window` non pode pasar a outro fío. `Window` necesita `&self` porque o *handler* a recibe así, e o *window procedure* tamén chega a ela.

```rust
fn new() -> Result<Self, Error> {
    let create = |flags| {
        unsafe { CreateWaitableTimerExW(ptr::null(), ptr::null(), flags, TIMER_ALL_ACCESS) }
    };
    let mut handle = create(CREATE_WAITABLE_TIMER_HIGH_RESOLUTION);
    if handle.is_null() {
        handle = create(0);
    }
    if handle.is_null() {
        return Err(Error::last("CreateWaitableTimerExW"));
    }
    Ok(Self { handle, due: Cell::new(None), modal: Cell::new(false) })
}
```

- `CreateWaitableTimerExW` crea o temporizador: sen atributos de seguridade nin nome (só é deste proceso), e con todos os permisos (`TIMER_ALL_ACCESS`).
- Sen `CREATE_WAITABLE_TIMER_MANUAL_RESET`, o temporizador **reiníciase só**: cando o bucle de mensaxes esperta por el, volta ao estado sen sinalar.
- `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` existe desde Windows 10 1803. meiga necesita a 1809, así que sempre debería funcionar; se non, créase un temporizador normal, que segue sendo mellor ca nada.
- O `Drop` de `FrameTimer` pecha o *handle* con `CloseHandle`.

```rust
pub fn start_frame_timer(&self, delay: Duration) -> Result<(), Error> {
    let due_time = due_time(delay);
    let started =
        unsafe { SetWaitableTimer(self.timer.handle, &due_time, 0, None, ptr::null(), 0) };
    if started == 0 {
        return Err(Error::last("SetWaitableTimer"));
    }
    let now = Instant::now();
    self.timer.due.set(Some(now.checked_add(delay).unwrap_or(now)));
    if self.timer.modal.get() {
        self.start_window_timer(delay)?;
    }
    Ok(())
}
```

- `SetWaitableTimer` programa o temporizador. O momento vai en `due_time`, en unidades de 100 ns e **negativo**, que para Windows significa «desde agora» en vez dunha data (ver [Conversións](#conversións)). Sen período (`0`) dispara unha soa vez, e sen función de aviso (`None`) só se sinala.
- Programalo de novo substitúe o momento anterior e borra o sinal se xa disparara sen que ninguén o esperase.
- `due` garda cando vence. `Instant` é un instante do reloxo monótono do sistema, que nunca vai cara atrás. `checked_add` devolve `None` se a suma non cabe; nese caso, case imposíbel, úsase `now`.
- Durante un bucle modal prográmase tamén o temporizador de xanela.

```rust
pub fn stop_frame_timer(&self) {
    if self.timer.due.take().is_some() {
        unsafe {
            CancelWaitableTimer(self.timer.handle);
            KillTimer(self.handle, FRAME_TIMER_ID);
        }
    }
}
```

Cancela o fotograma pendente, se o hai. `take()` devolve o valor e deixa `None`. `CancelWaitableTimer` detén o temporizador, pero **non borra o sinal** se xa disparara: o bucle espertaría unha vez máis. Por iso `frame_timer_due` mira `due` antes de facer nada.

```rust
fn frame_timer_due(&self, state: &State<'_>) {
    if self.timer.due.take().is_none() {
        return;
    }
    unsafe {
        CancelWaitableTimer(self.timer.handle);
        KillTimer(self.handle, FRAME_TIMER_ID);
    }
    state.dispatch(Event::FrameTimer);
}
```

Venceu o temporizador, ou o temporizador de xanela que o substitúe. Se `due` xa está baleiro, o fotograma xa o entregou o outro dos dous temporizadores, ou cancelouse despois de disparar, e non se fai nada. Se non, cancélanse os dous e o *handler* recibe `FrameTimer`.

### Os bucles modais de Windows

Cando o usuario move ou redimensiona a xanela, ou abre o seu menú (Alt+Espazo), Windows executa **o seu propio bucle de mensaxes** ata que remata: un **bucle modal**. Mentres tanto, `pump` está parado dentro de `DispatchMessageW`, e ninguén espera o temporizador dos fotogramas. As mensaxes seguen chegando ao *window procedure*, tamén `WM_TIMER`. Desde a subfase 2.9, coa barra de título de meiga, tamén cando o usuario arrastra a xanela polas partes libres da barra, ou a redimensiona pola banda, que para Windows son a súa barra de título e o seu bordo ([`WM_NCHITTEST`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows)); e cando abre o menú da xanela, co botón dereito nas partes libres da barra ou con Alt+Espazo, onde o bucle é o de `TrackPopupMenu` ([`system_menu`](#o-menú-da-xanela-system_menu)). Os fotogramas seguen entón co temporizador de xanela, coma coa barra de título de Windows ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 5). Desde a 3.3, coa barra de título de meiga ou sen ela, o *handler* sabe antes ca Windows do botón que baixa na barra de título ou no marco, con [`FrameMouseDown`](#event-e-mousebutton), e o bucle empeza despois.

```rust
fn enter_modal_loop(&self) {
    self.timer.modal.set(true);
    if let Some(due) = self.timer.due.get() {
        let _ = self.start_window_timer(due.saturating_duration_since(Instant::now()));
    }
}

fn leave_modal_loop(&self) {
    self.timer.modal.set(false);
    unsafe { KillTimer(self.handle, FRAME_TIMER_ID) };
}

fn start_window_timer(&self, delay: Duration) -> Result<(), Error> {
    if unsafe { SetTimer(self.handle, FRAME_TIMER_ID, timer_millis(delay), None) } == 0 {
        return Err(Error::last("SetTimer"));
    }
    Ok(())
}
```

- Ao empezar un bucle modal (`WM_ENTERSIZEMOVE` ou `WM_ENTERMENULOOP`), se hai un fotograma pendente, prográmase tamén cun **temporizador de xanela**: `SetTimer` publica `WM_TIMER` cando vence, e esa mensaxe si chega a través do bucle de Windows.
- Ao rematar (`WM_EXITSIZEMOVE` ou `WM_EXITMENULOOP`), cancélase con `KillTimer`. Se o fotograma segue pendente, o temporizador principal entrégao cando `pump` volta esperar.
- `saturating_duration_since` dá o tempo que falta, ou cero se xa pasou.
- Se `SetTimer` falla, o fotograma agarda ao final do bucle modal: non é motivo para parar meiga.
- Os temporizadores de xanela só disparan nos tics do reloxo, así que durante un bucle modal hai uns 21 fotogramas por segundo en vez de 30. Mentres se move unha xanela, non se nota.
- Desde a subfase 1.9, mentres se arrastra o bordo da xanela, a grella cambia ao ritmo dos fotogramas: o último tamaño, se chega antes de que pase un intervalo desde o cambio anterior, espera por este temporizador de xanela ([ADR 0016](../adr/0016-o-historial-o-tamano-e-o-zoom.md)).
- A caixa de [`confirm`](#windowconfirm), desde a subfase 1.8, e a de [`alert`](#windowalert), desde a 2.5, tamén teñen o seu bucle modal, pero o temporizador non se substitúe: o *handler* está esperando pola caixa e, se o substituíse un temporizador de xanela, ao vencer `frame_timer_due` daría o fotograma por entregado e `FrameTimer` perderíase (ver [`State`](#state-e-installed-o-handler-dentro-do-window-procedure)). O fotograma pendente chega cando se pecha a caixa e `pump` volta esperar.

### `WM_PAINT`: `paint`

```rust
fn paint(&self, state: &State<'_>) {
    let mut paint = PAINTSTRUCT::default();
    let dc = unsafe { BeginPaint(self.handle, &mut paint) };
    if dc.is_null() {
        unsafe { ValidateRect(self.handle, ptr::null()) };
        return;
    }
    let area = Rect::new(paint.rcPaint.left, paint.rcPaint.top, paint.rcPaint.right, paint.rcPaint.bottom);
    let result = state.deliver(|handler, window| handler.paint(window, dc, area));
    unsafe { EndPaint(self.handle, &paint) };
    state.check(result);
}
```

- `BeginPaint` prepara o pintado: devolve un **contexto de dispositivo** (*device context*, `HDC`), o obxecto de GDI no que se debuxa, xa recortado á parte da xanela que hai que pintar, e marca esa parte como válida. `rcPaint` é o rectángulo que a contén.
- O *handler* pinta, e `EndPaint` remata o pintado. O resultado do *handler* compróbase despois de `EndPaint`: se fallou, a xanela destrúese, e non se debe facer con `BeginPaint` sen pechar.
- Se `BeginPaint` falla, non hai onde pintar, pero valídase igual a xanela (`ValidateRect` con `null`: toda ela). Mentres unha xanela ten algo sen pintar, Windows segue enviando `WM_PAINT`, e o bucle non durmiría nunca.
- Que pasa en `WM_PAINT` e como o resolve o programa explícase en [Tecnoloxías › Pintar nunha xanela](../tecnoloxias.md#25-pintar-nunha-xanela-wm_paint-e-dwm).

### A captura do rato e o repintado

```rust
pub fn capture_mouse(&self) {
    unsafe { SetCapture(self.handle) };
}

pub fn release_mouse(&self) {
    unsafe {
        if GetCapture() == self.handle {
            ReleaseCapture();
        }
    }
}

pub fn invalidate(&self, area: Option<Rect>) {
    let rect = area.map(|area| RECT { left: area.left, top: area.top, right: area.right, bottom: area.bottom });
    let rect = rect.as_ref().map_or(ptr::null(), ptr::from_ref);
    unsafe { InvalidateRect(self.handle, rect, 0) };
}
```

- **Capturar o rato.** Normalmente, cada xanela recibe o rato só mentres está enriba dela. Ao arrastrar, iso fai que se perda o movemento ao saír da xanela, e mesmo o momento de soltar o botón. `SetCapture` envía todo o rato a esta xanela ata `ReleaseCapture`, tamén fóra dela, onde as coordenadas poden ser negativas ([`decode`](#decode)). Se outra xanela o colle, chega `WM_CAPTURECHANGED`, o evento `CaptureLost` ([Tecnoloxías › O rato en Windows](../tecnoloxias.md#44-o-rato-en-windows)).
- **Quen o captura.** Desde a subfase 1.8, o programa captura o rato cando baixa o botón esquerdo para seleccionar, ou un botón que vai ao programa da sesión, e sóltao cando sobe o último: así segue unha selección que se arrastra fóra da xanela ([Código › meiga › `mouse.rs`](meiga.md#cratesmeigasrcmousers)). Desde a 1.9, tamén cando o botón esquerdo baixa sobre a franxa da barra de desprazamento: así segue o polgar que se arrastra, ou as páxinas que pasa un clic na franxa, ata que se solta. Desde a 2.3, tamén a barra de tabs, mentres hai un botón premido nela, e desde a 2.4, o menú aberto ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)); e desde a 2.9, coa barra de título de meiga, tamén cando se preme un botón da xanela, que chega coma unha mensaxe do marco ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)): o resto da pulsación chega xa coma mensaxes da área cliente. Da subfase 1.2 á 1.5 só o facía a demo, para debuxar rectángulos, e na 1.6 e na 1.7, ninguén.
- `release_mouse` só o solta se o ten esta xanela, para non quitarllo a outra.
- `ReleaseCapture` envía `WM_CAPTURECHANGED` a esta mesma xanela antes de voltar. O programa chámaa desde o *handler*, e ese aviso non lle chega (ver [`State`](#state-e-installed-o-handler-dentro-do-window-procedure)), e é o correcto: o *handler* xa sabe que soltou o rato. Por iso `CaptureLost` só chega cando a captura remata fóra das chamadas ao *handler*: por exemplo, cando outra xanela colle o rato.
- **`invalidate`** pídelle a Windows un `WM_PAINT` dunha zona, ou da xanela enteira con `None`. O programa úsao cando non pode presentar un fotograma: o `WM_PAINT` repíntao máis tarde. Desde a subfase 1.8, tamén cando se pecha a caixa de [`confirm`](#windowconfirm): os `WM_PAINT` de mentres estaba aberta perdéronse. `ptr::from_ref` converte a referencia nun punteiro, e `map_or` dá o punteiro nulo se non hai rectángulo. O último argumento, `0` (`FALSE`), di que non hai que borrar o fondo antes.

### `Window::track_mouse_leave`

```rust
pub fn track_mouse_leave(&self) {
    self.leave.set(Leave::Armed);
    self.track(self.hit.get());
}

fn track(&self, hit: u32) {
    let mut flags = TME_LEAVE;
    if hit != HTCLIENT {
        flags |= TME_NONCLIENT;
    }
    let mut track = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: flags,
        hwndTrack: self.handle,
        dwHoverTime: 0,
    };
    unsafe { TrackMouseEvent(&mut track) };
}
```

Desde a subfase 1.9. Pídelle a Windows un aviso para cando o punteiro saia da área cliente: o evento [`MouseLeft`](#event-e-mousebutton), unha vez ([Tecnoloxías › O punteiro sae da xanela](../tecnoloxias.md#51-o-punteiro-sae-da-xanela-trackmouseevent)). Desde a 2.9, coa barra de título de meiga, que é da área cliente para o *handler*, as partes da barra que non o son para Windows tamén contan coma área cliente: as partes libres, a banda e os botóns da xanela. O aviso chega entón cando o punteiro sae da xanela, ou cando chega ao marco que a redimensiona ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisións 4 e 12).

- **Por que fai falta.** Windows envía `WM_MOUSEMOVE` mentres o punteiro se move por riba da área cliente, pero nada cando sae dela: salvo que teña o rato [capturado](#a-captura-do-rato-e-o-repintado), a xanela non sabe que o punteiro xa non está.
- **Dous pasos**, desde a 2.9. `track_mouse_leave` apunta que a xanela vixía a saída (`Leave::Armed`, [máis abaixo](#leave-rearm-e-mouse_left)), e `track` pídelle o aviso a Windows. A xanela tamén chama a `track` ela soa, cando o punteiro pasa dunha parte da xanela a outra sen saír dela; o *handler*, a `track_mouse_leave`.
- **`TRACKMOUSEEVENT`** di o que se pide: `cbSize`, o tamaño da estrutura, coma en [`create`](#windowcreate); `dwFlags`, `TME_LEAVE`, o aviso da saída; `hwndTrack`, a xanela; e `dwHoverTime`, o tempo do aviso de cando o punteiro se para enriba dela (`TME_HOVER`), que non se pide e vai a 0. `TrackMouseEvent` recibe un punteiro mutábel (`&mut track`) porque, con outra opción, `TME_QUERY`, escribe na estrutura o que está pedido; con `TME_LEAVE`, só a le.
- **A parte onde está o punteiro.** `TrackMouseEvent` segue unha parte da xanela: a área cliente para Windows, con `TME_LEAVE` só, ou o resto da xanela, tamén con `TME_NONCLIENT`. Se o punteiro está noutra parte, Windows avisa no momento. Por iso, desde a 2.9, `track` recibe onde estaba o punteiro na última mensaxe do rato, `hit`, que garda o [*window procedure*](#window_proc): `HTCLIENT` na área cliente, e outra resposta de `WM_NCHITTEST`, coma `HTCAPTION` ou `HTCLOSE`, nas partes da barra de título de meiga que non son área cliente para Windows ([Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)). `TME_NONCLIENT` está na mesma *feature* ca `TME_LEAVE`, `Win32_UI_Input_KeyboardAndMouse`, e `|=` engade o seu bit.
- **Unha vez.** Cando o punteiro sae, Windows envía `WM_MOUSELEAVE` ou, se se pediu con `TME_NONCLIENT`, `WM_NCMOUSELEAVE`, e o seguimento remata: para outro aviso, hai que pedilo outra vez. A captura do rato tamén o pode rematar. Ata a 2.8, [`decode`](#decode) traducía `WM_MOUSELEAVE` a `MouseLeft`; desde a 2.9, a xanela trata as dúas mensaxes, e só dá `MouseLeft` se o punteiro saíu de verdade ([`mouse_left`](#leave-rearm-e-mouse_left)).
- **Quen a chama.** O programa, cando o punteiro entra na franxa da barra de desprazamento, para estreitar o polgar cando saia, tamén se sae da xanela directamente desde a franxa, sen ningún outro `WM_MOUSEMOVE`; e outra vez ao soltar o botón sobre a franxa, porque a captura puido rematar o seguimento ([Código › meiga › `mouse.rs`](meiga.md#cratesmeigasrcmousers)). Desde a subfase 2.3, tamén a barra de tabs, cando o punteiro entra nela, para quitar o resalte cando saia, e outra vez ao soltar nela o botón; e desde a 2.4, o menú aberto, co primeiro movemento desde que se abre, e outra vez ao soltar o botón ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Desde a 2.9, coa barra de título de meiga, o punteiro segue na barra tamén sobre os botóns da xanela, os ocos e a banda, e o aviso chega cando sae da xanela ou chega ao marco de Windows: así, as tabs que se pecharon co rato quedan co seu ancho ata entón ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 12). Fóra desas partes non a chama: nin mensaxes nin temporizadores.
- **Non devolve nada.** Se `TrackMouseEvent` falla, o aviso non chega, e para o programa o punteiro só segue máis tempo sobre a xanela: o polgar queda ancho ata o seguinte movemento por riba dela. Non é motivo para parar meiga.

### `Leave`, `rearm` e `mouse_left`

```rust
/// Whether the window watches for the pointer to leave it, for
/// [`Event::MouseLeft`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leave {
    /// It does not: the handler did not ask, or the event already came.
    Off,
    /// Windows tells it when the pointer leaves the part of the window where
    /// it is: the client area, or the title bar of meiga or its buttons,
    /// which are not of the client area for Windows.
    Armed,
    /// The pointer went from one of those parts to another, which are all
    /// of the handler: the window asks Windows again when the pointer moves.
    Rearm,
}

fn rearm(&self) {
    if self.leave.get() == Leave::Rearm && unsafe { GetCapture() } != self.handle {
        self.leave.set(Leave::Armed);
        self.track(self.hit.get());
    }
}

fn mouse_left(&self, state: &State<'_>) {
    match self.leave.get() {
        Leave::Off => {}
        // It went between the client area and the title bar of meiga,
        // which are both of the handler. The move that took it there
        // comes after this message, which Windows posted: until then,
        // the window does not know where it is for Windows. It asks again
        // once, which is right if the move already came, and else waits
        // for the move: asking with the wrong part, Windows would tell
        // it at once, again and again, before the move.
        _ if self.custom && self.pointer_inside() => {
            if self.retracked.replace(true) {
                self.leave.set(Leave::Rearm);
            } else {
                self.leave.set(Leave::Armed);
                self.track(self.hit.get());
            }
        }
        _ => {
            self.leave.set(Leave::Off);
            state.dispatch(Event::MouseLeft);
        }
    }
}
```

Desde a subfase 2.9. Coa barra de título de meiga, a área cliente do *handler*, todo o que debuxa, non é a de Windows: as partes libres da barra, a banda e os botóns da xanela son para Windows outras partes da xanela (`HTCAPTION`, `HTTOP`, `HTCLOSE`…), coma na súa barra de título, para que as arrastre, redimensione ou mostre os *snap layouts* ([`WM_NCHITTEST`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows)). E `TrackMouseEvent` segue só unha parte: cando o punteiro pasa dunha tab a un botón da xanela, Windows avisa de que saíu da área cliente, aínda que segue na barra. A xanela non toma ese aviso por unha saída ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 4): pide outro, para a parte nova, e o *handler* non sabe nada ([Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)).

- **`Leave`** di se a xanela vixía a saída do punteiro: `Off`, non, porque o *handler* non o pediu ou xa recibiu o evento; `Armed`, si, e Windows avisará cando o punteiro saia da parte onde está; e `Rearm`, o punteiro pasou dunha parte a outra, e a xanela volta pedir o aviso cando se mova. Un `enum` propio, e non dous `bool`, deixa só os tres estados que poden pasar.
- **`mouse_left`** trata os avisos, `WM_MOUSELEAVE` e `WM_NCMOUSELEAVE` ([`window_proc`](#window_proc)). Con `Off`, nada: ninguén o pediu. Se non, mira se o punteiro segue na xanela ([`pointer_inside`](#pointer_inside-e-in_client_area)): se está, pasou entre a área cliente e a barra de título de meiga, que son as dúas do *handler*, e pide outro aviso; se non, ou sen a barra de título de meiga, deixa de vixiar e dá `MouseLeft`, coma ata a 2.8. `_ if …` é unha garda sen patrón, coma en `window_proc`.
- **O aviso chega antes ca o movemento.** Windows publica o aviso da saída cando o punteiro cambia de parte, e o movemento que o levou á parte nova (`WM_MOUSEMOVE` ou `WM_NCMOUSEMOVE`) chega despois. Ata entón, `hit` aínda di a parte vella, e pedir o aviso con ela faría que Windows avisase no momento, outra vez, antes do movemento. Por iso, coma di o comentario, a xanela pídeo unha vez, que acerta se o movemento xa chegou, e a segunda espera polo movemento (`Rearm`). `retracked` di se xa o pediu desde o último movemento: `replace(true)` pono a `true` e devolve o que tiña. O *window procedure* pono a `false` en cada movemento.
- **`rearm`** é o que fai o movemento: se a xanela agarda (`Rearm`), pide o aviso, agora coa parte boa. Non mentres a xanela ten o rato capturado (`GetCapture`): a captura remata o seguimento, e o *handler* pide outro aviso cando solta o rato ([`track_mouse_leave`](#windowtrack_mouse_leave)).
- **Sen a barra de título de meiga**, `custom` é `false`, a garda non se cumpre nunca, e cada aviso é un `MouseLeft`. `WM_NCMOUSELEAVE` nin chega a `mouse_left`.

Ningunha proba nin comprobación automática pasa o punteiro do sistema dunha parte da xanela a outra: as comprobacións envíanlle á xanela as mensaxes do rato, co punteiro noutro sitio, así que Windows avisa no momento, `pointer_inside` dá `false`, e o aviso é sempre unha saída ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)). Os dous camiños de cando o punteiro segue na xanela, e `TME_NONCLIENT`, compróbanse a man.

### `pointer_inside` e `in_client_area`

```rust
fn pointer_inside(&self) -> bool {
    let mut cursor = POINT::default();
    if unsafe { GetCursorPos(&mut cursor) } == 0 {
        return false;
    }
    (unsafe { WindowFromPoint(cursor) } == self.handle)
        && self.in_client_area(self.client_point(Point::new(cursor.x, cursor.y)))
}

fn in_client_area(&self, at: Point) -> bool {
    self.client_size()
        .is_ok_and(|size| Rect::from_size(size).contains_point(at))
}
```

Desde a subfase 2.9. Dúas preguntas da xanela sobre o punteiro:

- **`pointer_inside`**: se o punteiro está na área cliente da xanela, e non enriba doutra xanela que está diante dela. Coa barra de título de meiga, a área cliente chega ata o bordo de arriba: as partes libres da barra, a banda e os botóns da xanela están dentro dela, e o marco de Windows, nos outros tres lados, fóra. [`GetCursorPos`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getcursorpos) dá o punto do punteiro na pantalla, e [`WindowFromPoint`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-windowfrompoint), a xanela que está nese punto, a de diante; a de meiga non ten xanelas fillas, así que é ela se o punteiro está enriba. Se Windows non pode dicir onde está o punteiro, coma co cliente do Escritorio remoto minimizado, `GetCursorPos` falla, e o punteiro non está, coma di o comentario: o *handler* recibe `MouseLeft`.
- **`in_client_area`**: se un punto da área cliente, desde a súa esquina, está dentro dela. `client_size` dá o seu tamaño, e `is_ok_and` dá `false` se falla. Úsaa tamén [`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse), para saber se o punteiro está na barra ou no marco que redimensiona a xanela.
- O `&&` só chama a `in_client_area` se a xanela é a que está no punto: `WindowFromPoint` tamén a dá co punteiro no seu marco.

### `Window::is_foreground`

```rust
pub fn is_foreground(&self) -> bool {
    unsafe { GetForegroundWindow() == self.handle }
}
```

Desde a subfase 1.8. Se a xanela é a de primeiro plano: a que está a usar o usuario, a que Windows mostra activa ([Tecnoloxías › O foco e o título](../tecnoloxias.md#39-o-foco-e-o-título-da-xanela)).

- **Non é o mesmo ca o foco.** Unha xanela que abre un programa en segundo plano, coma unha comprobación automática, pode recibir o foco do seu fío ([`Focus`](#event-e-mousebutton)) sen estar en primeiro plano; e pode non haber ningunha en primeiro plano, por exemplo co cliente do Escritorio remoto minimizado. Atopouno a comprobación do rato, cando un programa copiou ao portapapeis desde unha xanela que tiña o foco e non estaba en primeiro plano ([Subfases › 1.8](../subfases/1.8-rato.md#resultados)).
- **Para que.** O programa mira as dúas cousas antes de poñer no portapapeis o texto que copia un programa da sesión con OSC 52: un programa non pode cambiar o portapapeis desde unha xanela que non se está a usar ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md), [Código › meiga](meiga.md#cratesmeigasrcapprs)).
- `GetForegroundWindow` dá a xanela de primeiro plano de todo o sistema, sexa do programa que sexa, ou nulo se non hai ningunha. Comparar os dous *handles* abonda: cada xanela ten o seu.

### `Window::set_title`

```rust
pub fn set_title(&self, title: &str) {
    let title = wide(title);
    unsafe { SetWindowTextW(self.handle, title.as_ptr()) };
}
```

Desde a subfase 1.6. Cambia o texto da xanela: o que mostran a barra de tarefas e Alt+Tab e, se a xanela a ten, a barra de título de Windows ([Tecnoloxías › O foco e o título](../tecnoloxias.md#39-o-foco-e-o-título-da-xanela)). Desde a 2.9, coa barra de título de meiga, ningunha parte da xanela o mostra: o título de cada tab vai na súa tab ([`WindowOptions`](#windowoptions-e-window)). O programa chámaa cando o programa da sesión cambia o seu título: co título novo ou, se non pon ningún, con «meiga» ([Código › meiga](meiga.md#cratesmeigasrcapprs)).

- `wide` converte o título ao UTF-16 rematado en 0 que espera Windows (ver [`lib.rs`](#cratesmeiga-winsrclibrs)). O vector vive ata o final da función, despois da chamada.
- **Pódese chamar desde o *handler*.** `SetWindowTextW` non cambia o texto ela mesma: envíalle `WM_SETTEXT` á xanela e agarda, coma as funcións das que advirte [`Handler`](#handler). Pero esa mensaxe non chega ao *handler*: [`window_proc`](#window_proc) pásaa a `DefWindowProcW`, que garda o texto e, se a xanela ten a barra de título de Windows, redebúxaa. Por iso non se perde ningún evento cando o programa a chama desde o *handler*, ao recibir `Wake`.
- Non devolve erro: se fallase, o título quedaría como estaba, e iso non é motivo para parar meiga.

### `Window::close`

```rust
pub fn close(&self) {
    unsafe { PostMessageW(self.handle, WM_CLOSE, 0, 0) };
}
```

Desde a subfase 2.2. Pecha a xanela coma Alt+F4 ou o botón de pechar da barra de título de Windows, pero cando volta o *handler*: publica `WM_CLOSE` na cola da xanela, e o bucle de mensaxes de [`run`](#windowrun) remata despois de tratala. Desde a 4.5, pide pechala, coma di agora o seu comentario: ao tratar `WM_CLOSE`, a xanela pregúntalle ao *handler* se se pecha ([`Handler::close_requested`](#handler)), e só entón remata o bucle ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 8). O programa chámaa cando se pecha a última tab: unha xanela de meiga nunca queda sen tabs, e pechar a última pecha a xanela ([ADR 0018](../adr/0018-o-modelo-das-tabs.md), [ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md), [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Desde a 2.9, tamén co botón de pechar da barra de título de meiga, ao soltar nel o botón esquerdo ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 4). Desde a 4.5, ese botón pregunta antes, se fai falta, coma Alt+F4, e a última tab non: o programa sabe que xa preguntou, ou que o seu programa rematou.

- **O mesmo camiño ca o usuario.** Alt+F4, o botón de pechar da barra de título de Windows e *Close* no menú da xanela acaban nun `WM_CLOSE`, que o [*window procedure*](#window_proc) pasa a `DefWindowProcW`, coma calquera mensaxe que meiga non trata; desde a 4.5, só se o *handler* di que se pecha. `DefWindowProcW` destrúe a xanela con `DestroyWindow`, `WM_DESTROY` publica `WM_QUIT`, e `run` devolve `Ok(())` cando o bucle o atopa: meiga remata co código 0. `close` entra nese camiño polo mesmo `WM_CLOSE`, e con el o botón de pechar da barra de título de meiga, coma os botóns de Windows.
- **Por que publicala, e non chamar a `DestroyWindow`.** O programa chámaa desde o *handler*, ao tratar o atallo que pecha a tab. `DestroyWindow` envíalle á xanela `WM_DESTROY` e outras mensaxes, e agarda por elas: chegarían ao *window procedure* mentres o *handler* aínda traballa, e os seus eventos perderíanse, coma advirte o *trait* [`Handler`](#handler) (ver [`State`](#state-e-installed-o-handler-dentro-do-window-procedure)); e despois o *handler* seguiría cunha xanela que xa non existe. `PostMessageW`, en cambio, deixa a mensaxe na cola e volta no momento: a xanela péchase cando o *handler* xa rematou, como di a documentación de `close`, e as mensaxes da súa destrución trátanse coma cando a pecha o usuario.
- **Sen datos.** `WM_CLOSE` non leva nada: `wParam` e `lParam` van a 0. `PostMessageW` acepta calquera *handle*, e se a xanela xa non existise, fallaría sen efectos.
- **Non devolve nada.** Se `PostMessageW` fallase, por exemplo coa cola chea, a xanela só seguiría aberta, e iso non é motivo para parar meiga.

### `Window::minimize`, `Window::toggle_maximize` e `command`

```rust
pub fn minimize(&self) {
    self.command(SC_MINIMIZE);
}

pub fn toggle_maximize(&self) {
    self.command(if self.is_maximized() {
        SC_RESTORE
    } else {
        SC_MAXIMIZE
    });
}

fn command(&self, command: u32) {
    unsafe { PostMessageW(self.handle, WM_SYSCOMMAND, command as WPARAM, 0) };
}
```

Desde a subfase 2.9. Os botóns de minimizar e de maximizar ou restaurar da barra de título de meiga: o programa chámaas cando se solta o botón esquerdo enriba deles, e co de pechar chama a [`close`](#windowclose) ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 4, [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)).

- **Coma os botóns de Windows.** `command` publica [`WM_SYSCOMMAND`](https://learn.microsoft.com/windows/win32/menurc/wm-syscommand), a mensaxe das ordes do menú da xanela, coa orde no `wParam`: `SC_MINIMIZE`, `SC_MAXIMIZE` ou `SC_RESTORE`. `DefWindowProcW` faina coma cando se preme un botón da barra de título de Windows, ou se escolle a orde no menú da xanela: coas animacións de Windows, e coa posición e o tamaño da xanela restaurada, que Windows lembra. O `lParam`, que leva o punto do punteiro cando a orde vén do rato, vai a 0.
- **Cando volta o *handler*.** `PostMessageW` deixa a mensaxe na cola, coma en `close`: minimizar ou maximizar envíalle á xanela `WM_SIZE` e outras mensaxes, e agarda por elas, e se chegasen mentres o *handler* traballa, os seus eventos perderíanse ([`State`](#state-e-installed-o-handler-dentro-do-window-procedure)). Así, o *handler* recibe despois os eventos do cambio, coma o `Resized`, coma cando o fai o usuario.
- **`toggle_maximize`** maximiza a xanela ou, se xa está maximizada, restáuraa ([`is_maximized`](#windowis_maximized)): é un só botón, que mostra o glifo de restaurar mentres a xanela está maximizada ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 3).
- **`command`** é privada: úsana estes dous métodos e o [menú da xanela](#o-menú-da-xanela-system_menu), coa orde que escolle o usuario. `command as WPARAM` converte o número da orde, un `u32`, no `usize` do `wParam`.

Unha copia de meiga na que o botón de maximizar sempre maximiza falla o paso 8 de `check-titlebar.ps1`, que restaura a xanela co mesmo botón; e outra na que o de minimizar restaura, o paso 13 ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### `Window::set_pointer` e `Pointer`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    /// The arrow: the clicks go to the program in the terminal.
    Arrow,
    /// The I-beam of text: the clicks select text.
    Text,
}

pub fn set_pointer(&self, pointer: Pointer) {
    self.pointer.set(match pointer {
        Pointer::Arrow => self.arrow,
        Pointer::Text => self.text,
    });
}
```

Desde a subfase 1.8. A forma do punteiro do rato na área cliente: a frecha (`Arrow`), cando os clics van ao programa do terminal, ou a barra de texto (`Text`), cando seleccionan texto ([Tecnoloxías › O rato en Windows](../tecnoloxias.md#44-o-rato-en-windows)). O programa pon a barra de texto ao arrancar o terminal, e en cada movemento escolle a forma segundo se o programa da sesión pediu o rato e se Maiús está premido ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md), [Código › meiga › `mouse.rs`](meiga.md#cratesmeigasrcmousers)).

- **Só garda a forma.** `set_pointer` non cambia o punteiro que se ve: garda en `pointer` o cursor que corresponde, e o [*window procedure*](#window_proc) pono cando Windows o pide con `WM_SETCURSOR`, que chega antes de cada movemento mentres o rato non está capturado. Por iso a forma nova vese desde o seguinte movemento, e o programa, que a escolle ao recibir un, pon sempre a do seguinte.
- **Só na área cliente para Windows.** Desde a subfase 2.9, coa barra de título de meiga, nas partes libres da barra, na banda e nos botóns da xanela pon o punteiro Windows: a frecha, ou a de redimensionar na banda ([`window_proc`](#window_proc)). Nas tabs e nos botóns da barra, que son área cliente, o programa pon a frecha.
- **Un tipo propio.** `Pointer` só ten as dúas formas que usa meiga, e os cursores quedan dentro da `Window`, que os cargou en [`create`](#windowcreate): o programa escolle a forma sen ver ningún *handle* de Windows.
- `Cell::set` cambia o cursor gardado a través de `&self`, coma no temporizador.

### `Window::confirm`

```rust
pub fn confirm(&self, title: &str, text: &str) -> bool {
    let title = wide(title);
    let text = wide(text);
    let chosen = unsafe {
        MessageBoxW(
            self.handle,
            text.as_ptr(),
            title.as_ptr(),
            MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2,
        )
    };
    chosen == IDOK
}
```

Desde a subfase 1.8. Pregúntalle ao usuario, nunha caixa de mensaxe de Windows, se quere seguir, e devolve se escolleu *OK*. O programa úsaa antes de pegar varias liñas nun programa que non pediu o *bracketed paste*, onde cada liña podería executarse ao chegar ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md), [Tecnoloxías › Pegar no terminal](../tecnoloxias.md#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste), [Código › meiga › `clipboard.rs`](meiga.md#cratesmeigasrcclipboardrs)).

| Opción | Que fai |
|---|---|
| `MB_OKCANCEL` | Os botóns *OK* e *Cancel*, no idioma de Windows. |
| `MB_ICONWARNING` | A icona de aviso. |
| `MB_DEFBUTTON2` | O botón escollido é o segundo, *Cancel*: Intro non pega nada. |

- **Con dona.** Ao contrario que a de [`show_error`](#is_remote_session-e-show_error), esta caixa ten dona, a xanela (`self.handle`): vai diante dela, e o usuario ten que responder antes de seguir na xanela.
- **A resposta.** `MessageBoxW` devolve o botón escollido, `IDOK` ou `IDCANCEL`; Esc e o botón de pechar da caixa tamén dan `IDCANCEL`. Se falla, devolve 0. `confirm` só devolve `true` con `IDOK`.
- **O seu bucle de mensaxes.** `MessageBoxW` non volta ata que se pecha a caixa, e mentres tanto o seu propio bucle de mensaxes reparte tamén as da xanela. Os seus eventos non chegan ao *handler*, que está esperando por esta chamada: pérdense, coma di a documentación da función. Cales son, e como o compensa o programa, explícase en [`State`](#state-e-installed-o-handler-dentro-do-window-procedure).
- Os textos van en UTF-16 rematado en 0 (ver [`lib.rs`](#cratesmeiga-winsrclibrs)), e viven ata o final da función, despois da chamada.

### `Window::alert`

```rust
pub fn alert(&self, title: &str, text: &str) {
    let title = wide(title);
    let text = wide(text);
    unsafe {
        MessageBoxW(
            self.handle,
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONWARNING,
        )
    };
}
```

Desde a subfase 2.5. Mostra un texto nunha caixa de mensaxe de Windows co botón *OK*, diante da xanela, e non volta ata que o usuario a pecha. O programa úsaa unha vez, ao recibir [`Shown`](#event-e-mousebutton), para os erros do arquivo de configuración, se os hai: co título «meiga», a ruta do arquivo, unha liña por erro, como moito 20 e despois cantos quedan, e o que fixo meiga con eles ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 8, [Código › meiga › `shells.rs`](meiga.md#cratesmeigasrcshellsrs)).

| Opción | Que fai |
|---|---|
| `MB_OK` | Un só botón, *OK*, no idioma de Windows. |
| `MB_ICONWARNING` | A icona de aviso, coma na de `confirm`: meiga segue, pero ignorou o que estaba mal. |

- **Coma `confirm`.** É a mesma chamada, con outros botóns e sen resposta. A caixa ten dona, a xanela: vai diante dela, e o usuario ten que pechala antes de seguir na xanela. O comentario `// SAFETY:` do bloque `unsafe`, que o extracto omite, é tamén o mesmo: a xanela é deste fío, e os dous textos rematan en 0 e viven ata despois da chamada.
- **O seu bucle de mensaxes.** Mentres está aberta, os eventos da xanela non chegan ao *handler*, que está esperando por esta chamada, coma di a documentación da función e coma coa caixa de `confirm`. Ao pecharse, o programa compénsao igual: a xanela pinta todo outra vez, e mostra o que escribiu mentres tanto o programa da primeira tab, que xa corre ([`State`](#state-e-installed-o-handler-dentro-do-window-procedure), [Código › meiga › `respond`](meiga.md#respond-o-que-pide-a-vista)).
- **Non devolve nada.** Só hai un botón, e o programa segue igual se a caixa se pecha con el, con Esc ou co botón de pechar da caixa, ou se `MessageBoxW` falla e devolve 0.
- **O botón é `IDCANCEL`.** Nunha caixa só con *OK*, Windows dálle ao botón o identificador 2, `IDCANCEL`, e non o 1, `IDOK`: así a pecha tamén Esc, que lle envía á caixa un `WM_COMMAND` con `IDCANCEL`, e `MessageBoxW` devolve igual `IDOK`. Un `WM_COMMAND` con `IDOK` non fai nada. Atopouno unha comprobación a man, que pechaba a caixa enviándolle `IDOK`: a caixa seguía aberta, e meiga parecía bloqueada, porque o seu fío estaba no bucle da caixa. [`tools/check-profiles.ps1`](ferramentas.md#toolscheck-profilesps1) preme o botón co identificador que ten (`GetDlgCtrlID`).
- **E `show_error`.** A caixa de [`show_error`](#is_remote_session-e-show_error) tamén ten só *OK*, pero coa icona de erro e sen dona, porque se pode mostrar sen a xanela: meiga non segue. A de `alert` é un aviso, cunha xanela que segue funcionando detrás.

### `Window::waker` e `Waker`

```rust
pub fn waker(&self) -> Waker {
    Waker(self.handle as usize)
}

#[derive(Clone, Debug)]
pub struct Waker(
    /// The handle of the window, as a number, which can go to other threads.
    usize,
);

// The number of a wake-up goes whole in the wParam of its message: meiga is
// only built for x64, where it has 64 bits.
const _: () = assert!(size_of::<WPARAM>() == size_of::<u64>());

impl Waker {
    pub fn wake(&self, number: u64) {
        let number = number as WPARAM;
        unsafe { PostMessageW(self.0 as HWND, WM_WAKE, number, 0) };
    }
}
```

Desde a subfase 1.6. O que esperta a xanela desde outro fío: `wake` deixa unha mensaxe, [`WM_WAKE`](#wm_wake), na cola da xanela, e o *handler* recibe [`Event::Wake`](#event-e-mousebutton) cando o bucle de mensaxes a colle. Desde a subfase 2.2, cada aviso leva un número, que chega co evento. O programa dálle un `Waker` ao fío lector de cada sesión, que avisa así de que o programa cambiou a pantalla ou o título ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)) e, desde a subfase 1.8, de que copiou texto ao portapapeis ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md)); desde a 2.2, cada tab ten a súa sesión, e o seu fío lector avisa co número da tab ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md)):

```mermaid
sequenceDiagram
    participant R as fío lector dunha tab
    participant S as Windows
    participant W as meiga-win
    participant M as meiga (App)
    R->>S: waker.wake(número da tab): PostMessageW(WM_WAKE) co número no wParam
    Note over R: volta no momento, e segue lendo
    S-->>W: MsgWaitForMultipleObjectsEx esperta
    W->>S: PeekMessageW: trata as mensaxes que haxa
    S-->>W: DispatchMessageW → window_proc
    W->>M: app.event(Wake(número))
    Note over M: se é a tab que se ve, leva ao portapapeis o texto do programa (write_text), e deixa a pantalla e o título (set_title) ao seguinte fotograma. Se non, aprende o que cambiou nela
```

- **Por que o *handle* é un número.** A `Window` non pode saír do seu fío (ver [`Window`](#windowoptions-e-window)), e o `HWND` tampouco, porque é un punteiro, e os punteiros non son `Send`. O `Waker` gárdao como `usize`, que si o é: pódese clonar e enviar a calquera fío. Non se perde nada, porque o `HWND` non apunta a ningunha memoria do programa: é só o número co que Windows identifica a xanela. `wake` volta convertelo en `HWND` (`self.0 as HWND`) para pasarllo a `PostMessageW`, que se pode chamar desde calquera fío.
- **O número de cada aviso.** Desde a subfase 2.2, `wake` recibe un `u64`, que vai no `wParam` da mensaxe, de onde o saca [`decode`](#decode) para o evento. O `wParam` é un `WPARAM`, que en `windows-sys` é un `usize`: o tamaño dun punteiro, 64 bits en x64. meiga só se compila para x64 (`x86_64-pc-windows-msvc`), así que `number as WPARAM` non perde ningún bit: no programa, chega enteiro o número do identificador da tab ([`TabId::get`](meiga-core.md#tabid-e-windowid)). O `lParam` segue a 0.
- **A comprobación, ao compilar.** `const _: () = assert!(…)` é unha constante sen nome, que o compilador avalía ao compilar o crate: se `WPARAM` non tivese o tamaño dun `u64`, o `assert!` fallaría alí, e o crate non se compilaría. Así, se algún día se compilase meiga para un Windows de 32 bits, onde `as` cortaría os 32 bits altos do número, o erro saería ao compilar, e non en avisos que chegan con outro número. O comentario de enriba di por que se cumpre: meiga só se compila para x64.
- **Que significa o número.** `meiga-win` non o sabe: escólleo quen avisa, por exemplo para dicir quen é. O programa usa o do identificador da tab da sesión ([`TabId::get`](meiga-core.md#tabid-e-windowid)), e o *handler* volta facer o identificador co número que chega (`TabId::from_raw`). Se é a tab que se ve, leva ao portapapeis o texto do programa, e deixa a pantalla e o título ao seguinte fotograma, desde a 2.3 ([ADR 0020](../adr/0020-a-barra-de-tabs.md), decisión 5); se é unha que non se ve, aprende o que cambiou nela: a hora da súa actualización sincronizada, se deu outro título, se rematou o seu programa e o seu indicador; e se é dunha tab que xa se pechou, cuxo fío lector avisou antes de rematar, non atopa ningunha, e non fai nada ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md), [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)). Os identificadores das tabs nunca se repiten, así que un aviso que chega tarde non se confunde con outra tab ([ADR 0018](../adr/0018-o-modelo-das-tabs.md)).
- **Por que `PostMessageW`** ([Tecnoloxías › Avisar á xanela desde outro fío](../tecnoloxias.md#36-avisar-á-xanela-desde-outro-fío-postmessage)):
  - `PostMessageW` deixa a mensaxe na cola da xanela e volta no momento: o fío lector segue lendo.
  - `SendMessageW` agardaría a que o fío da interface atendese a mensaxe. Mentres tanto, o fío lector non lería a saída, e se a interface estivese a agardar por algo que ten o fío lector, como o *lock* do terminal, ningún dos dous avanzaría.
  - `PostThreadMessageW` deixaría a mensaxe na cola do fío, sen xanela. Microsoft avisa de que esas mensaxes se perden mentres o fío está nun bucle modal, como o que fai Windows mentres se move ou se redimensiona a xanela ([os bucles modais](#os-bucles-modais-de-windows)): o bucle de Windows pásalle cada mensaxe a `DispatchMessageW`, que non sabe a onde levar unha mensaxe sen xanela. Coa xanela, a mensaxe chega a `window_proc` tamén entón.
- **Cando chega.** `MsgWaitForMultipleObjectsEx` esperta coa mensaxe, porque `QS_ALLINPUT` inclúe as mensaxes publicadas (ver [`pump`](#o-bucle-de-mensaxes-pump)), e `DispatchMessageW` lévaa a `window_proc`, que a traduce con [`decode`](#decode). Se chega antes de que empece `run`, por exemplo porque o programa escribiu moi rápido, agarda na cola ata que empeza o bucle: non se perde.
- **Poucos avisos pendentes.** Cada chamada deixa unha mensaxe máis na cola, que agarda ata que a colle o bucle, e a cola dun fío admite como moito 10 000 mensaxes publicadas. Por iso, coma di a documentación do `Waker`, quen o usa debe publicar só uns poucos avisos co mesmo número mentres agardan: por exemplo, un por cada tipo de cambio, coma o fío lector de meiga. Os de números distintos, no programa os de tabs distintas, poden agardar xuntos, e unha xanela ten decenas de tabs, non miles ([ADR 0018](../adr/0018-o-modelo-das-tabs.md)). O `Waker` non o comproba el mesmo, porque non sabe cando fai falta outro aviso. O fío lector dunha sesión avisa só dos cambios dos que a xanela aínda non sabe, e non volta avisar dun mesmo tipo de cambio ata que a xanela o atende: a pantalla, ata que a copia; o título e o texto para o portapapeis, ata que os colle; e unha actualización sincronizada, ata que sabe cando remata ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)). Mentres a xanela está minimizada, que non copia a pantalla, a saída non a volta espertar por ela, agás para que remate á súa hora unha actualización sincronizada. Desde a subfase 2.2, o mesmo pasa cunha tab que non se ve, da que a xanela tampouco colle o texto para o portapapeis: a súa saída espértaa como moito unha vez por cada unha desas cousas, e só as súas actualizacións sincronizadas a voltan espertar, para rematalas á súa hora ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md)). Desde a 2.3, a xanela colle tamén os títulos das tabs que non se ven, para a barra de tabs, nun fotograma: mentres o programa o cambia, o título esperta a xanela como moito unha vez por intervalo de fotograma ([ADR 0020](../adr/0020-a-barra-de-tabs.md)).
- **Despois de pechar a xanela.** Os fíos lectores poden seguir vivos un tempo despois de destruírse a xanela, cos seus `Waker`. `PostMessageW` acepta calquera *handle*, e falla sen efectos se xa non é dunha xanela. Por iso `wake` non devolve nada: o fío que avisa non podería facer nada cun erro.
- **Só desde os fíos lectores.** Ata a subfase 2.3, a vista do terminal gardaba outro `Waker` e avisábase a si mesma no fío da interface: cando atopaba ela un título novo ao rematar unha actualización sincronizada, e desde a 1.8, igual co texto que copiara o programa ao portapapeis. Desde a 2.3, a xanela colle os títulos no fotograma, e dálle ao portapapeis no momento o texto dunha actualización sincronizada que remata ela, así que xa non lle fai falta ([Código › meiga](meiga.md#cratesmeigasrcviewrs)).

### O marco propio: `own_title_bar` e `custom_frame`

```rust
fn own_title_bar(window: HWND) -> bool {
    unsafe { SetWindowLongPtrW(window, CUSTOM_FRAME, 1) };
    // Windows asks for the frame again, with WM_NCCALCSIZE, now with the
    // flag.
    let changed = unsafe {
        SetWindowPos(
            window,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    } != 0;
    if !changed {
        unsafe { SetWindowLongPtrW(window, CUSTOM_FRAME, 0) };
    }
    changed && custom_frame(window)
}

fn custom_frame(window: HWND) -> bool {
    unsafe { GetWindowLongPtrW(window, CUSTOM_FRAME) != 0 }
}
```

Desde a subfase 2.9. [`create`](#windowcreate) chama a `own_title_bar` cando as opcións piden a barra de título de meiga, coa xanela xa creada e aínda oculta ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 1):

- **A marca.** `SetWindowLongPtrW` escribe 1 nos bytes extra da xanela, no índice [`CUSTOM_FRAME`](#custom_frame-top_left_corner-e-autohide_taskbar), que a clase reserva e Windows pon a 0 ao crear a xanela. Devolve o valor de antes, 0, que non se usa.
- **O marco outra vez.** `SetWindowPos` con [`SWP_FRAMECHANGED`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setwindowpos) fai que Windows calcule outra vez a área cliente, con `WM_NCCALCSIZE`, que agora atopa a marca ([`WM_NCCALCSIZE`](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba)). As outras opcións din que a xanela non se move (`SWP_NOMOVE`), nin cambia de tamaño (`SWP_NOSIZE`), nin de orde entre as outras (`SWP_NOZORDER`), nin colle o foco (`SWP_NOACTIVATE`): por iso a posición, o tamaño e a xanela de despois van a 0 e nulo.
- **Se Windows non deixa.** Se `SetWindowPos` falla, a marca volta a 0, e a xanela segue co marco e a barra de título de Windows, coma ata a 2.8: a barra de tabs vai debaixo, co sitio dos botóns da xanela baleiro. `own_title_bar` devolve se a xanela ten a barra de título de meiga, e `create` gárdao en `custom`.
- **`custom_frame`** le a marca. Úsana `own_title_bar`, ao final, e o [*window procedure*](#window_proc), en `WM_NCCALCSIZE` e `WM_GETMINMAXINFO`, que só teñen o *handle* da xanela. Os bytes extra son 0 ata que `own_title_bar` os cambia: sen a barra de título de meiga, coma nos modos `--bench`, a marca nunca está, e as dúas mensaxes van a `DefWindowProcW`, coma ata a 2.8.

`check-titlebar.ps1` mira o resultado no paso 1: que a área cliente chega ata o bordo de arriba da xanela, e Windows mantén o seu marco nos outros lados ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)); e [a proba de `window.rs`](#probas-1), que unha xanela coa barra de título de meiga a ten (`has_title_bar`), e que a súa área cliente chega ata o bordo de arriba. Unha copia de meiga na que `WM_NCCALCSIZE` non volta poñer o bordo de arriba falla as dúas.

### `window_dpi` e `frame`

```rust
fn window_dpi(window: HWND) -> u32 {
    match unsafe { GetDpiForWindow(window) } {
        0 => USER_DEFAULT_SCREEN_DPI,
        dpi => dpi,
    }
}

fn frame(dpi: u32) -> u32 {
    let metric = |index| unsafe { GetSystemMetricsForDpi(index, dpi) };
    u32::try_from(metric(SM_CXPADDEDBORDER).saturating_add(metric(SM_CYSIZEFRAME))).unwrap_or(0)
}
```

Desde a subfase 2.9, dúas funcións da xanela que non necesitan a `Window`, para o *window procedure*, que só ten o *handle* da xanela, e para os métodos:

- **`window_dpi`** é o código de [`Window::dpi`](#windowdpi) ata a 2.8, co *handle* coma argumento: o DPI do monitor da xanela, ou 96 se Windows dá 0.
- **`frame`** é o grosor do marco de Windows en cada lado da xanela, o que a redimensiona: [`SM_CXPADDEDBORDER`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getsystemmetrics) máis `SM_CYSIZEFRAME`, coma no Windows Terminal. Son 8 píxeles á escala do 100 %, 9 ao 125 %, 11 ao 150 % e 13 ao 200 %, coma di o comentario; a maior parte non se ve ([Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)). É o alto da banda ([`resize_band`](#windowhas_title_bar-e-windowresize_band)), o que baixa a área cliente da xanela maximizada ([`WM_NCCALCSIZE`](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba)) e o que se lle suma á xanela máis pequena ([`WM_GETMINMAXINFO`](#wm_getminmaxinfo-a-xanela-máis-pequena)).
- [`GetSystemMetricsForDpi`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getsystemmetricsfordpi) dá as métricas de Windows para un DPI calquera, e non para o do sistema, coma `GetSystemMetrics`: a xanela pode estar noutro monitor, e o programa fai a barra para o DPI que chega con [`DpiChanged`](#event-e-mousebutton) antes de que a xanela cambie de tamaño. Está na *feature* `Win32_UI_HiDpi`, coma `GetDpiForWindow`.
- **Sen erros.** `GetSystemMetricsForDpi` dá 0 cunha métrica que non coñece. `saturating_add` suma sen desbordar, e `u32::try_from` dá un erro cun número negativo, que `unwrap_or(0)` fai 0: sen marco, a banda non mide nada, e a xanela segue funcionando.

### A barra de tarefas que se oculta: `AppBarData`, `app_bar_message` e `leave_room_for_hidden_taskbars`

```rust
/// What `SHAppBarMessage` takes: the `APPBARDATA` of shellapi.h, which
/// windows-sys has in a feature that meiga does not use.
#[repr(C)]
struct AppBarData {
    size: u32,
    window: HWND,
    callback_message: u32,
    edge: u32,
    rect: RECT,
    lparam: LPARAM,
}

// As in shellapi.h for x64, where its members have their natural alignment.
const _: () = assert!(size_of::<AppBarData>() == 48);

impl AppBarData {
    fn new(edge: u32, rect: RECT) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            window: ptr::null_mut(),
            callback_message: 0,
            edge,
            rect,
            lparam: 0,
        }
    }
}

/// `SHAppBarMessage`.
type AppBarFn = unsafe extern "system" fn(u32, *mut AppBarData) -> usize;

/// The messages of `SHAppBarMessage` that say whether the taskbar hides
/// itself, and whether it does on an edge of a monitor.
const ABM_GETSTATE: u32 = 4;
const ABM_GETAUTOHIDEBAREX: u32 = 11;

/// What `ABM_GETSTATE` gives when the taskbar hides itself.
const ABS_AUTOHIDE: usize = 1;

/// The edges of a monitor.
const ABE_LEFT: u32 = 0;
const ABE_TOP: u32 = 1;
const ABE_RIGHT: u32 = 2;
const ABE_BOTTOM: u32 = 3;

fn app_bar_message() -> Option<AppBarFn> {
    static FUNCTION: OnceLock<Option<AppBarFn>> = OnceLock::new();
    *FUNCTION.get_or_init(|| {
        let name = wide("shell32.dll");
        let module =
            unsafe { LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return None;
        }
        // The module is never freed: the function points into it.
        let function = unsafe { GetProcAddress(module, c"SHAppBarMessage".as_ptr().cast()) }?;
        Some(unsafe { mem::transmute::<unsafe extern "system" fn() -> isize, AppBarFn>(function) })
    })
}

fn leave_room_for_hidden_taskbars(client: &mut RECT) {
    let Some(app_bar_message) = app_bar_message() else {
        return;
    };
    let mut query = AppBarData::new(0, RECT::default());
    if unsafe { app_bar_message(ABM_GETSTATE, &mut query) } & ABS_AUTOHIDE == 0 {
        return;
    }
    let monitor = unsafe { MonitorFromRect(&*client, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return;
    }
    let hides_on = |edge| {
        let mut query = AppBarData::new(edge, info.rcMonitor);
        unsafe { app_bar_message(ABM_GETAUTOHIDEBAREX, &mut query) != 0 }
    };
    if hides_on(ABE_LEFT) {
        client.left += AUTOHIDE_TASKBAR;
    }
    if hides_on(ABE_TOP) {
        client.top += AUTOHIDE_TASKBAR;
    }
    if hides_on(ABE_RIGHT) {
        client.right -= AUTOHIDE_TASKBAR;
    }
    if hides_on(ABE_BOTTOM) {
        client.bottom -= AUTOHIDE_TASKBAR;
    }
}
```

Desde a subfase 2.9. Maximizada, unha xanela cobre a área de traballo do seu monitor, o monitor sen a barra de tarefas. Pero unha barra de tarefas que se oculta soa non lle quita nada á área de traballo: a xanela maximizada tapa entón ese bordo enteiro, e o punteiro xa non pode mostrar a barra de tarefas. Coa barra de título de meiga, a área cliente queda 2 píxeles máis curta nese bordo ([`AUTOHIDE_TASKBAR`](#custom_frame-top_left_corner-e-autohide_taskbar)), coma no Windows Terminal e en Chrome ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 7, [Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)).

- **`SHAppBarMessage`** pregúntalle ao Explorador pola barra de tarefas. Recibe unha mensaxe e unha estrutura, `APPBARDATA`, e devolve un número, que depende da mensaxe. meiga usa dúas: [`ABM_GETSTATE`](https://learn.microsoft.com/windows/win32/shell/abm-getstate) (4), se a barra de tarefas se oculta soa (o bit `ABS_AUTOHIDE`, 1); e [`ABM_GETAUTOHIDEBAREX`](https://learn.microsoft.com/windows/win32/shell/abm-getautohidebarex) (11), a barra que se oculta nun bordo (`uEdge`, un dos `ABE_*`) do monitor do rectángulo `rc`, ou 0.
- **`AppBarData`** é o `APPBARDATA` de `shellapi.h`. `windows-sys` téno na *feature* `Win32_UI_Shell`, que meiga non usa: traería milleiros de declaracións por unha estrutura e catro constantes, coma `WM_MOUSELEAVE` ([`event.rs`](#cratesmeiga-winsrceventrs)). `#[repr(C)]` pon os campos na orde e coa aliñación de C, e a aserción `const _` compróbao ao compilar: en x64, os 48 bytes de `sizeof(APPBARDATA)` de C. Os nomes dos campos son os de Rust; a orde e os tipos, os de C (`cbSize`, `hWnd`, `uCallbackMessage`, `uEdge`, `rc` e `lParam`). `new` enche o tamaño, como manda Windows, e deixa a cero o que non se usa.
- **`AppBarFn`** é a firma de `SHAppBarMessage`: `unsafe extern "system"`, coma as funcións de `windows-sys`, e o `UINT_PTR` que devolve, un `usize`.
- **`app_bar_message`** dá a función, cargada a primeira vez que se pide. `shell32.dll`, onde está, non a usaba meiga, e cargala leva tempo: por iso non vai na táboa de importacións de `meiga.exe`. meiga cárgaa con [`LoadLibraryExW`](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw) e `GetProcAddress`, coma `conpty.dll` ([`Conpty::load`](#conptyload-bundled-e-system)), pero só do cartafol do sistema (`LOAD_LIBRARY_SEARCH_SYSTEM32`, tamén para as DLL que necesite ela), e a primeira vez que unha xanela se maximiza. `GetProcAddress` busca a función polo seu nome, un texto de C rematado en 0 (`c"…"`), e dá `None` se non a atopa: `?` devolve entón `None`. `mem::transmute` dálle a firma de `AppBarFn` ao punteiro de función xenérico que devolve `GetProcAddress`, `unsafe extern "system" fn() -> isize`.
- **Unha vez por proceso.** [`OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html) garda o resultado nunha variábel `static`: `get_or_init` executa o *closure* a primeira vez, e as outras devolve o gardado, tamén `None`, se non se puido cargar. A DLL nunca se solta (`FreeLibrary`): a función apunta a ela. Sen `shell32.dll`, a xanela maximizada non deixa sitio, e todo o demais segue igual.
- **`leave_room_for_hidden_taskbars`** fai as preguntas, coma o Windows Terminal, no fío da xanela, desde [`WM_NCCALCSIZE`](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba), coa xanela maximizada: primeiro `ABM_GETSTATE`; e só se a barra de tarefas se oculta, `ABM_GETAUTOHIDEBAREX` en cada bordo do monitor onde vai estar a xanela. O monitor dáo [`MonitorFromRect`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-monitorfromrect) coa área cliente que vai ter a xanela, `client` (o máis próximo, se non está en ningún), e o seu rectángulo, `GetMonitorInfoW` (`rcMonitor`). `&*client` é unha referencia só para ler ao mesmo rectángulo: `*client` é o rectángulo ao que apunta a referencia mutábel, e `&` toma del unha compartida, que Rust converte no punteiro `*const RECT` que pide `MonitorFromRect`. En cada bordo cunha barra que se oculta, o lado da área cliente pásase 2 píxeles para dentro.
- **O monitor da área cliente, e non o da xanela.** Windows envía `WM_NCCALCSIZE` antes de mover a xanela, e `MonitorFromWindow`, coma no Windows Terminal, daría o monitor de onde está: cando se restaura desde a barra de tarefas unha xanela maximizada que estaba minimizada, aínda en (−32000, −32000), o máis próximo a ese punto, que pode ser outro se hai un monitor á esquerda do principal; e, cando Win+Maiús+frecha a leva a outro monitor, o que deixa. Atopouno a revisión independente da subfase 2.9 ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 7, e [Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título), *O monitor*).
- **Mentres agarda.** `SHAppBarMessage` espera a resposta do Explorador, e mentres tanto as mensaxes que lle envíen ao fío chegan ao *window procedure*, coma di o comentario. Chrome pregunta noutro fío por iso; meiga, coma o Windows Terminal, no da xanela, e só coa xanela maximizada.

Os 2 píxeles comprobáronse unha vez, na subfase 2.9, coa barra de tarefas oculta un momento no bordo de abaixo dun só monitor: [`check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1), que mira que a área cliente da xanela maximizada é a área de traballo do monitor sen eses 2 píxeles, pasou; e unha copia de meiga que non chama a `leave_room_for_hidden_taskbars` fallou no paso 4. As probas non os comproban, e `check-titlebar.ps1` só os mira onde a barra de tarefas se oculta, que na máquina da subfase non o fai. Con dous monitores non se comprobou que o monitor sexa o bo. Se `ABM_GETAUTOHIDEBAREX` non a atopase, coma di Chrome que lle pasa ás veces, a xanela maximizada taparía o seu bordo, e o punteiro non a mostraría; a tecla Win móstraa igual ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md#consecuencias)).

### `is_remote_session` e `show_error`

```rust
pub fn is_remote_session() -> bool {
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
}
```

Se o programa corre nunha sesión de Escritorio remoto. Pode cambiar mentres corre: por exemplo, se o usuario se conecta á mesma sesión desde outro ordenador. O programa pregúntao en cada fotograma, para escoller o intervalo (30 ou 60 fps, ver [Código › meiga-core](meiga-core.md#cratesmeiga-coresrcpacingrs)); `GetSystemMetrics` só le un valor que Windows ten en memoria, e custa uns nanosegundos.

```rust
pub fn show_error(title: &str, text: &str) {
    let title = wide(title);
    let text = wide(text);
    let mut quit = MSG::default();
    let pending =
        unsafe { PeekMessageW(&mut quit, ptr::null_mut(), WM_QUIT, WM_QUIT, PM_REMOVE) } != 0;
    unsafe { MessageBoxW(ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR) };
    if pending {
        unsafe { PostQuitMessage(quit.wParam as i32) };
    }
}
```

Mostra unha caixa de mensaxe co botón Aceptar (`MB_OK`) e a icona de erro (`MB_ICONERROR`). `|` combina as dúas opcións, que son bits dun mesmo número. Non ten xanela dona (`ptr::null_mut()`), porque se pode mostrar cando a xanela de meiga aínda non existe ou xa non existe. A función non volta ata que o usuario a pecha.

- **O `WM_QUIT` pendente.** A caixa ten o seu propio bucle de mensaxes, que remata en canto atopa un `WM_QUIT`. Se meiga falla ao arrancar, a xanela destrúese antes de mostrar o erro (o `Drop` de `Window`), e `WM_DESTROY` deixa un `WM_QUIT` na cola: a caixa pecharíase soa, sen que se vise. Por iso, antes de mostrala, `PeekMessageW` saca o `WM_QUIT` que haxa (o filtro de `WM_QUIT` a `WM_QUIT` só colle esa mensaxe) e, despois, `PostQuitMessage` publícao outra vez co mesmo código, que vai no seu `wParam`. Comprobouse cunha copia de meiga que falla despois de crear a xanela: sen isto, remataba co código 1 sen mostrar nada.

### `CaretSettings` e `caret_settings`

```rust
const MAX_BLINK_MS: u32 = 10_000;
const DEFAULT_CARET_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaretSettings {
    pub blink: Option<Duration>,
    pub timeout: Duration,
    pub width: u32,
}

pub fn caret_settings() -> CaretSettings {
    let (enabled, blink) = unsafe {
        (
            GetSystemMetrics(SM_CARETBLINKINGENABLED as i32),
            GetCaretBlinkTime(),
        )
    };
    let blink = (enabled != 0 && (1..=MAX_BLINK_MS).contains(&blink))
        .then(|| Duration::from_millis(u64::from(blink)));
    let timeout = system_parameter(SPI_GETCARETTIMEOUT)
        .filter(|&ms| ms > 0)
        .map_or(DEFAULT_CARET_TIMEOUT, |ms| Duration::from_millis(u64::from(ms)));
    let width = system_parameter(SPI_GETCARETWIDTH)
        .filter(|&width| width > 0)
        .unwrap_or(1);
    CaretSettings { blink, timeout, width }
}

fn system_parameter(action: u32) -> Option<u32> {
    let mut value = 0_u32;
    let read = unsafe { SystemParametersInfoW(action, 0, ptr::from_mut(&mut value).cast(), 0) };
    (read != 0).then_some(value)
}
```

Desde a subfase 1.6. Como quere o usuario o cursor do texto, que Windows chama *caret* para distinguilo do cursor do rato ([Tecnoloxías › O cursor de Windows](../tecnoloxias.md#38-o-cursor-de-windows-pestanexo-tempo-e-grosor)). meiga debuxa o seu propio cursor, pero fai caso destes axustes, coma o Windows Terminal ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)):

| Campo | De onde vén | Que é |
|---|---|---|
| `blink` | `GetSystemMetrics(SM_CARETBLINKINGENABLED)` e `GetCaretBlinkTime` | O tempo que o cursor está visíbel, e despois oculto, mentres pestanexa; `None` se non pestanexa. |
| `timeout` | `SystemParametersInfoW(SPI_GETCARETTIMEOUT)` | Canto tempo pestanexa despois da última actividade, antes de quedar fixo e visíbel. |
| `width` | `SystemParametersInfoW(SPI_GETCARETWIDTH)` | O grosor en píxeles á escala do 100 %: o «grosor do cursor de texto» da accesibilidade. |

- **Unha función, e non un método de `Window`:** os axustes son do usuario, non da xanela, coma [`is_remote_session`](#is_remote_session-e-show_error). Cada chamada le os valores dese momento, porque poden cambiar mentres meiga corre: por exemplo, cando o usuario se conecta á sesión por Escritorio remoto, que desactiva o pestanexo. Por iso o programa chámaa ao arrancar e cada vez que a xanela recupera o foco ([`Focus`](#event-e-mousebutton), [Código › meiga](meiga.md#cratesmeigasrcviewrs)).
- **O pestanexo, coma no Windows Terminal.** O cursor só pestanexa se `SM_CARETBLINKINGENABLED` non é 0 e `GetCaretBlinkTime` dá un tempo de 1 a 10 000 ms (`MAX_BLINK_MS`). Os outros valores non son tempos: `GetCaretBlinkTime` dá `INFINITE` cando o usuario quita o pestanexo, e 0 cando falla. Windows só deixa escoller entre 200 e 1 200 ms; o límite de 10 s é o do Windows Terminal, e deixa fóra eses dous casos e calquera outro valor sen sentido.
  - `SM_CARETBLINKINGENABLED` é un `u32` en `windows-sys`, e `GetSystemMetrics` recibe un `i32`: `as i32` convérteo, e o número, `0x2002`, cabe.
  - `(1..=MAX_BLINK_MS).contains(&blink)` comproba que o tempo está no rango, cos dous extremos (`..=`).
  - `condición.then(|| …)` dá `Some` co valor do *closure* se a condición é certa, e `None` se non. Ao contrario que `then_some`, só calcula o valor se fai falta.
  - `u64::from(blink)` converte o `u32` no `u64` que pide `Duration::from_millis`. `from` só existe para as conversións que non perden nada, ao contrario que `as`.
- **O tempo de espera** é o que deixa a xanela en repouso: cando pasa sen actividade, o cursor queda fixo e visíbel, e non hai máis fotogramas ata que algo cambia. É `SPI_GETCARETTIMEOUT`, que o Windows Terminal e o conhost non usan. Se Windows non o dá, por exemplo nunha versión que non o ten, úsase o seu valor por defecto, 5 s (`DEFAULT_CARET_TIMEOUT`); e un 0 tómase igual, porque o cursor deixaría de pestanexar no mesmo momento en que empeza. `map_or` dá o valor por defecto se non hai número, e se o hai, aplícalle o *closure*.
- **O grosor** úsano a barra, o subliñado e o contorno do cursor, multiplicado pola escala da xanela e redondeado ([Código › meiga](meiga.md#cratesmeigasrcviewrs)). Se Windows non o dá, ou dá 0, úsase 1, o seu valor por defecto: un cursor de grosor 0 non se vería.
- **`system_parameter`** le un axuste que Windows dá como un número de 32 bits (un `DWORD`). `SystemParametersInfoW` serve para centos de axustes, e cada un usa os argumentos á súa maneira: con estes dous, `pvParam` apunta ao `u32` onde Windows escribe o valor, e `uiParam` e `fWinIni` son 0, porque só se le. `ptr::from_mut(&mut value)` converte a referencia nun punteiro, e `cast()`, no punteiro sen tipo (`*mut c_void`) que pide a función. Devolve `None` se a chamada falla.
- `CaretSettings` deriva `Clone`, `Copy`, `Debug`, `PartialEq` e `Eq`, coma os eventos: son tres números, que se copian ao pasalos.

### `MouseSettings` e `mouse_settings`

```rust
const WHEEL_PAGE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseSettings {
    pub clicks: ClickSettings,
    pub wheel_lines: Option<u32>,
    pub wheel_chars: u32,
}

pub fn mouse_settings() -> MouseSettings {
    let defaults = ClickSettings::default();
    let (time, width, height) = unsafe {
        (
            GetDoubleClickTime(),
            GetSystemMetrics(SM_CXDOUBLECLK),
            GetSystemMetrics(SM_CYDOUBLECLK),
        )
    };
    let clicks = ClickSettings {
        time: Some(time)
            .filter(|&ms| ms > 0)
            .map_or(defaults.time, |ms| Duration::from_millis(u64::from(ms))),
        width: u32::try_from(width).unwrap_or(defaults.width),
        height: u32::try_from(height).unwrap_or(defaults.height),
    };
    let wheel_lines = match system_parameter(SPI_GETWHEELSCROLLLINES) {
        Some(WHEEL_PAGE) => None,
        Some(lines) => Some(lines),
        None => Some(3),
    };
    MouseSettings {
        clicks,
        wheel_lines,
        wheel_chars: system_parameter(SPI_GETWHEELSCROLLCHARS).unwrap_or(3),
    }
}
```

Desde a subfase 1.8. Como quere o usuario o rato: cando dous clics son un dobre clic, e canto despraza a roda ([Tecnoloxías › O rato en Windows](../tecnoloxias.md#44-o-rato-en-windows)):

| Campo | De onde vén | Que é |
|---|---|---|
| `clicks` | `GetDoubleClickTime`, e `GetSystemMetrics` con `SM_CXDOUBLECLK` e `SM_CYDOUBLECLK` | O tempo máximo entre dous clics para que sexan un dobre clic, e o ancho e o alto do rectángulo arredor do primeiro onde ten que caer o segundo, en píxeles. Un `ClickSettings` de `meiga-core`, que os conta ([Código › meiga-core › `mouse.rs`](meiga-core.md#cratesmeiga-coresrcmousers)). |
| `wheel_lines` | `SystemParametersInfoW(SPI_GETWHEELSCROLLLINES)` | As liñas que despraza cada parte da roda, ou `None` se despraza unha pantalla. |
| `wheel_chars` | `SystemParametersInfoW(SPI_GETWHEELSCROLLCHARS)` | Os caracteres que despraza cada parte da roda cara a un lado. |

- **Unha función, coma [`caret_settings`](#caretsettings-e-caret_settings):** os axustes son do usuario, e poden cambiar mentres meiga corre, por exemplo ao conectarse por Escritorio remoto. O programa chámaa ao arrancar o terminal e cada vez que a xanela recupera o foco ([Código › meiga › `mouse.rs`](meiga.md#cratesmeigasrcmousers)).
- **meiga conta os clics.** Windows só detecta os dobres clics nas xanelas dunha clase con `CS_DBLCLKS`, e nunca os triplos. A clase de meiga non o leva ([`create`](#windowcreate)): o segundo clic chega coma o primeiro, cun `WM_LBUTTONDOWN`, e o programa contao coas mesmas medidas ca Windows ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md)). No marco, Windows envía os dobres clics a todas as xanelas, e trátaos el: desde a subfase 2.9, o dobre clic nas partes libres da barra de título de meiga maximiza e restaura a xanela, coma na barra de título de Windows ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). Desde a 3.3, o *handler* recibe antes cada un dos dous clics coma un botón que baixa, `FrameMouseDown`, e o programa esquece os clics da barra de tabs: coma en Windows, un clic nunha tab, outro no marco e outro na tab non son un dobre clic ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 1).
- **Os valores por defecto** son os de Windows: 500 ms e 4 × 4 píxeles (`ClickSettings::default()`), e 3 liñas e 3 caracteres por parte da roda. Úsanse cando Windows non dá o seu:
  - `GetDoubleClickTime` dá milisegundos, e un 0 non sería un tempo. `Some(time).filter(…)` converte o número nun `Option`, que é `None` se non cumpre a condición; e `map_or`, coma no cursor, dá o valor por defecto se é `None` e, se non, aplícalle o *closure*.
  - `GetSystemMetrics` dá un `i32`. `u32::try_from` convérteo, e só falla, e dá o valor por defecto, cun número negativo.
  - `system_parameter`, a mesma ca nos axustes do cursor, dá `None` se `SystemParametersInfoW` falla.
- **Unha pantalla por parte.** Nas preferencias do rato, cada parte da roda pode desprazar unha pantalla en vez dunhas liñas: entón `SPI_GETWHEELSCROLLLINES` dá `WHEEL_PAGESCROLL`, o número máis alto dun `u32` (`0xFFFFFFFF`). `windows-sys` non trae esa constante, e o código defínea co nome `WHEEL_PAGE`. Unha constante pode ser un patrón do `match`: `Some(WHEEL_PAGE)` só encaixa con ese número, e dá `None`. O programa usa as liñas e os caracteres para as frechas que envía a roda na pantalla alternativa e, cunha pantalla por parte, as filas da grella; e, desde a subfase 1.9, as liñas para desprazar o historial na pantalla principal, ou unha pantalla por parte ([Código › meiga › `mouse.rs`](meiga.md#cratesmeigasrcmousers)).
- `MouseSettings` deriva os mesmos *traits* ca `CaretSettings`: son uns poucos números, que se copian ao pasalos.

### `State` e `Installed`: o *handler* dentro do *window procedure*

O *window procedure* é unha función que chama Windows, e só recibe a xanela e a mensaxe. Para chegar ao *handler*, `run` garda na propia xanela un punteiro ao seu estado, nun espazo que Windows reserva para cada xanela (`GWLP_USERDATA`).

```rust
struct State<'a> {
    window: &'a Window,
    handler: RefCell<&'a mut dyn Handler>,
    failure: RefCell<Option<HandlerError>>,
    keyboard: Keyboard,
}
```

- `window`: a `Window`, que o *handler* recibe en cada evento.
- `handler`: o *handler*, dentro dun `RefCell`. Como `Cell`, permite cambiar o seu contido a través dunha referencia compartida (`&State`), pero dando referencias ao interior: `borrow_mut()` dá unha referencia `&mut`, e o `RefCell` comproba **ao executar** que non hai outra á vez.
- `failure`: o primeiro erro do *handler*.
- `keyboard`: desde a subfase 1.7, o [teclado da xanela](#cratesmeiga-winsrckeyboardrs), coa tecla que espera polo seu carácter. Vive en `State`, coma o *handler*, porque o necesita o *window procedure* en cada mensaxe do teclado.

```rust
fn deliver(
    &self,
    call: impl FnOnce(&mut dyn Handler, &Window) -> Result<(), HandlerError>,
) -> Result<(), HandlerError> {
    if self.failure.borrow().is_some() {
        return Ok(());
    }
    let Ok(mut handler) = self.handler.try_borrow_mut() else {
        return Ok(());
    };
    call(&mut **handler, self.window)
}

fn check(&self, result: Result<(), HandlerError>) {
    if let Err(error) = result {
        *self.failure.borrow_mut() = Some(error);
        unsafe { DestroyWindow(self.window.handle) };
    }
}
```

- **Mensaxes dentro doutras.** Algunhas funcións de Windows envían mensaxes á xanela e esperan a resposta: `ReleaseCapture`, `SetWindowPos`, `DestroyWindow`… Se o *handler* chama a unha delas, o *window procedure* recibe a nova mensaxe **mentres o *handler* aínda está a traballar**. Darlle outra referencia `&mut` ao *handler* nese momento sería un erro de memoria que Rust prohíbe. `try_borrow_mut` detecta o caso, e esa mensaxe non se entrega. Por iso o *trait* `Handler` advirte de que non se chamen esas funcións desde o *handler*. Pódese facer cando ese evento non fai falta: desde a subfase 1.8, o programa solta o rato desde o *handler* ([`release_mouse`](#a-captura-do-rato-e-o-repintado)), e o `WM_CAPTURECHANGED` que envía `ReleaseCapture` pérdese así. Deste xeito, `CaptureLost` só chega cando a captura remata fóra das chamadas ao *handler*: por exemplo, cando outra xanela colle o rato.
- **Unha caixa de mensaxe dentro do *handler*.** Desde a subfase 1.8, o *handler* tamén abre a caixa que pregunta antes de pegar ([`confirm`](#windowconfirm)) e, desde a 2.5, a que mostra os erros da configuración ([`alert`](#windowalert)), e `MessageBoxW` non volta ata que se pecha. Mentres tanto, a xanela segue recibindo mensaxes, as que lle envía Windows e as da cola, que reparte o bucle de mensaxes da caixa: o *window procedure* recíbeas dentro da chamada ao *handler*, `try_borrow_mut` falla, e os seus eventos pérdense. Así, o *handler* non recibe:
  - as teclas nin os botóns do rato que soben coa caixa aberta, coma a tecla ou o botón que a abriu: van á caixa ou, se chegan á xanela, pérdense;
  - `WM_KILLFOCUS` nin `WM_SETFOCUS`: a caixa colle o foco e, ao pecharse, devólvello á xanela, así que os dous avisos pérdense xuntos;
  - `WM_CAPTURECHANGED`: ao abrirse a caixa, Windows envíalle á xanela `WM_CANCELMODE`, e `DefWindowProcW` solta a captura do rato;
  - os avisos do [`Waker`](#windowwaker-e-waker), desde a subfase 2.2 os de todas as tabs, nin os `WM_PAINT`, que `BeginPaint` dá por pintados igual;
  - `WM_SIZE` nin `WM_DPICHANGED`: se a xanela cambia de tamaño ou de escala, por exemplo porque outro programa a redimensiona ou porque cambia a escala do monitor. A xanela colle igual o tamaño que suxire o cambio de escala, porque o aplica o *window procedure*, pero o *handler* non o sabe. A propia xanela non se pode mover nin redimensionar co rato, porque a caixa a desactiva.

  O programa compénsao cando se pecha a caixa: esquece as teclas que collera e os botóns do rato, o programa da sesión recibe a soltura dos botóns cuxa pulsación recibira, unha selección que se estaba a arrastrar remata onde estaba e cópiase, desde a revisión do código da subfase 1.9 a vista colle a escala e o tamaño que ten entón a xanela, e a xanela redebúxase enteira e le o que cambiou mentres tanto, desde a subfase 2.2 en todas as tabs ([Código › meiga › `respond`](meiga.md#respond-o-que-pide-a-vista), [Tecnoloxías › Pegar no terminal](../tecnoloxias.md#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste)). Desde a 2.5, fai o mesmo cando se pecha a caixa de [`alert`](#windowalert), que se abre con [`Shown`](#event-e-mousebutton) mentres a primeira tab xa corre ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 8). `check-mouse.ps1` compróbao publicando mensaxes na xanela coa caixa aberta, e `check-resize.ps1` cambiando o seu tamaño ([Código › ferramentas › `check-mouse.ps1`](ferramentas.md#toolscheck-mouseps1) e [`check-resize.ps1`](ferramentas.md#toolscheck-resizeps1)).
- `let Ok(…) = … else { return … };` é un ***let-else***: se o valor non encaixa no patrón, execútase o `else`, que ten que saír da función.
- `&mut **handler`: `handler` é unha referencia que garda o `RefCell` (un `RefMut`), que apunta a outra referencia (`&mut dyn Handler`); os dous `*` chegan ao *handler*.
- `impl FnOnce(…)`: calquera función ou *closure* que se poida chamar unha vez con eses argumentos. `dispatch` pásalle `handler.event(window, event)`, e `paint`, `handler.paint(window, dc, area)`.
- **Erros.** Se o *handler* falla, `check` garda o erro e destrúe a xanela. Ao destruírse, `WM_DESTROY` publica `WM_QUIT`, o bucle remata e `run` devolve o erro. Mentres se destrúe chegan máis mensaxes, pero `deliver` xa non as entrega, porque hai un erro gardado.

```rust
fn close_requested(&self) -> bool {
    if self.failure.borrow().is_some() {
        return false;
    }
    let Ok(mut handler) = self.handler.try_borrow_mut() else {
        return false;
    };
    let result = handler.close_requested(self.window);
    drop(handler);
    result.unwrap_or_else(|error| {
        self.check(Err(error));
        false
    })
}
```

**`close_requested`**, desde a subfase 4.5: se a xanela se pecha cando recibe `WM_CLOSE`, coma di o *handler*, coma di o seu comentario ([`Handler::close_requested`](#handler), [`window_proc`](#window_proc)):

- **Despois dun erro do *handler*,** non: a xanela xa se está a destruír, e `DefWindowProcW` destruíraa outra vez. Coma en `deliver`, o *handler* xa non recibe nada.
- **Mentres corre o *handler*,** non pode dicilo, e a xanela queda: por exemplo, cunha caixa de mensaxe súa aberta, coma a que pregunta antes de pechar, e outro clic no botón da xanela na barra de tarefas; ou se o propio *handler* envía `WM_CLOSE` e agarda. Ao contrario ca un evento, que `deliver` non entrega, eiquí hai que responder, e a resposta é quedar: quen ten o *handler* xa está a decidir. A proba `the_window_closes_only_if_the_handler_says_so` compróbao (máis abaixo).
- **O *handler* decide**, e o préstamo sóltase antes de mirar a resposta (`drop(handler)`), coma en `dispatch`, que chama a `check` despois de `deliver`: as mensaxes que envía `DestroyWindow` atopan o `RefCell` libre.
- **Un erro** vai a `check`, que o garda e destrúe a xanela, coma o dun evento, e a resposta é `false`: a xanela xa se destrúe, sen `DefWindowProcW`. `run` devolve o erro. `unwrap_or_else` dá o `bool` da resposta, ou chama ao *closure* co erro. Desde `fcec988`, compróbao tamén a proba do peche (máis abaixo).

```rust
struct Installed(HWND);

impl Installed {
    fn new(window: HWND, state: &State<'_>) -> Self {
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, ptr::from_ref(state) as isize) };
        Self(window)
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        unsafe { SetWindowLongPtrW(self.0, GWLP_USERDATA, 0) };
    }
}
```

- `SetWindowLongPtrW(…, GWLP_USERDATA, …)` garda un número na xanela: eiquí, a dirección do `State`.
- **O patrón *guard*.** `Installed` borra o punteiro cando se destrúe, ao final de `run`. Rust destrúe as variábeis locais na orde inversa á que se crearon, así que `Installed` desaparece antes ca `State`: a xanela nunca garda o punteiro a un `State` que xa non existe, nin sequera se `run` remata cun erro. Se a xanela xa non existe, `SetWindowLongPtrW` falla sen efectos.

### `window_proc`

```rust
unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state = unsafe { (GetWindowLongPtrW(window, GWLP_USERDATA) as *const State<'_>).as_ref() };
    match message {
        WM_DPICHANGED => { … return 0; }
        WM_ERASEBKGND => return 1,
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            return 0;
        }
        // With the title bar of meiga, the client area goes up to the top of
        // the window, and Windows keeps its frame on the other sides.
        WM_NCCALCSIZE if custom_frame(window) => { … }
        // The smallest window has room for the narrowest title bar of meiga,
        // with the frame of Windows on its sides and below it.
        WM_GETMINMAXINFO if custom_frame(window) => { … }
        _ => {}
    }

    let Some(state) = state else {
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    };
    let this = state.window;
    match message {
        WM_PAINT => this.paint(state),
        // The window closes only if the handler says so (DefWindowProcW
        // destroys it).
        WM_CLOSE => {
            if state.close_requested() {
                return unsafe { DefWindowProcW(window, message, wparam, lparam) };
            }
        }
        WM_TIMER if wparam == FRAME_TIMER_ID => this.frame_timer_due(state),
        WM_ENTERSIZEMOVE => {
            this.enter_modal_loop();
            state.dispatch(Event::SizeMoveStarted);
        }
        WM_EXITSIZEMOVE => {
            this.leave_modal_loop();
            state.dispatch(Event::SizeMoveEnded);
        }
        WM_ENTERMENULOOP => this.enter_modal_loop(),
        WM_EXITMENULOOP => this.leave_modal_loop(),
        // Alt+Space, which the keyboard leaves to Windows, opens the menu of
        // the window: with the title bar of meiga, the window opens its own.
        WM_SYSCOMMAND if is_alt_space(wparam, lparam) => {
            if !this.keyboard_menu() {
                return unsafe { DefWindowProcW(window, message, wparam, lparam) };
            }
        }
        // Over the client area, the pointer that the handler chose.
        WM_SETCURSOR if (lparam & 0xffff) as u32 == HTCLIENT => {
            unsafe { SetCursor(this.pointer.get()) };
            return 1;
        }
        // With the title bar of meiga, what a point of the client area is for
        // Windows: the title bar drags the window, its top edge resizes it,
        // and its buttons are the ones of the window, so that the one to
        // maximize opens the snap layouts of Windows 11.
        WM_NCHITTEST if this.custom => { … }
        WM_NCMOUSEMOVE..=WM_NCMBUTTONDBLCLK if this.custom => { … }
        WM_MOUSELEAVE => this.mouse_left(state),
        // Without the title bar of meiga, the handler learns too that a
        // button went down on the title bar or the frame of Windows, before
        // Windows does what it does with it.
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCMBUTTONDOWN | WM_NCMBUTTONDBLCLK
        | WM_NCRBUTTONDOWN | WM_NCRBUTTONDBLCLK => {
            state.dispatch(Event::FrameMouseDown);
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        WM_NCMOUSELEAVE if this.custom => {
            this.mouse_left(state);
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        _ if is_keyboard_message(message) => {
            let mut send = |key| state.dispatch(Event::Key(key));
            let destination = state
                .keyboard
                .message(window, message, wparam, lparam, &mut send);
            if destination == Destination::Windows {
                return unsafe { DefWindowProcW(window, message, wparam, lparam) };
            }
        }
        _ => {
            match message {
                // The pointer is over the client area for Windows, or the
                // window has the mouse.
                WM_MOUSEMOVE => {
                    this.hit.set(HTCLIENT);
                    this.retracked.set(false);
                    this.rearm();
                }
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_RBUTTONDOWN
                | WM_RBUTTONUP => this.hit.set(HTCLIENT),
                _ => {}
            }
            // The mouse messages do not say whether Alt is down. The high
            // bit of the state of the key says it, as the thread got the
            // message.
            let alt = || unsafe { GetKeyState(i32::from(VK_MENU)) } < 0;
            match decode(message, wparam, lparam, alt) {
                Some(Event::Wheel {
                    at,
                    delta,
                    horizontal,
                    modifiers,
                }) => state.dispatch(Event::Wheel {
                    at: this.client_point(at),
                    delta,
                    horizontal,
                    modifiers,
                }),
                Some(event) => state.dispatch(event),
                None => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
            }
        }
    }
    0
}
```

O ***window procedure***: a función que trata as mensaxes das xanelas de meiga. Non a chama meiga, senón Windows (desde `DispatchMessageW` ou directamente, coas mensaxes que se *envían* en vez de *publicarse* na cola).

- `extern "system"`: a convención de chamada das APIs de Windows, a forma de pasar os argumentos que Windows espera. `unsafe` forma parte do tipo que pide Windows (`WNDPROC`). Como `unsafe_op_in_unsafe_fn` está activado, cada operación insegura leva o seu propio bloque `unsafe` e o seu comentario `// SAFETY:`.
- `message` é o número da mensaxe, e `wparam` e `lparam` os seus datos: o que significan depende de cada mensaxe. O valor que devolve (`LRESULT`) tamén.
- **Primeiro, o estado.** `GetWindowLongPtrW` le o punteiro que gardou `Installed`. `as *const State<'_>` convérteo nun punteiro, e `.as_ref()` nunha referencia, ou en `None` se é nulo, fóra de `run`. Ata a subfase 1.8 líase despois do primeiro `match`; desde a 1.9, antes, porque tamén o usa `WM_DPICHANGED`.
- **Despois, as mensaxes que se tratan aínda que non haxa *handler*.** Poden chegar antes de `run` ou despois:

| Mensaxe | Cando chega | Que fai meiga |
|---|---|---|
| `WM_DPICHANGED` | A xanela pasa a un monitor con outra escala (por exemplo, do 150 % ao 100 %), ou cambia a escala do monitor. | Desde a subfase 1.9, se hai *handler*, dálle primeiro o DPI novo (`DpiChanged`). Despois aplica o tamaño e a posición que suxire Windows, para que a xanela manteña o seu tamaño físico. |
| `WM_ERASEBKGND` | Antes de pintar, Windows pide borrar o fondo. | Devolve 1, «xa está borrado», sen facer nada: o *handler* pinta todos os píxeles. |
| `WM_DESTROY` | A xanela estase destruíndo, por exemplo porque o usuario a pechou. | `PostQuitMessage(0)` publica `WM_QUIT`, e o bucle de mensaxes remata. |
| `WM_NCCALCSIZE`, coa barra de título de meiga | Windows calcula a área cliente: ao crear a xanela, cada vez que cambia de tamaño, e cando se pide outra vez con `SWP_FRAMECHANGED`. | Desde a subfase 2.9, a área cliente chega ata o bordo de arriba da xanela ([máis abaixo](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba)). |
| `WM_GETMINMAXINFO`, coa barra de título de meiga | Antes de que a xanela cambie de tamaño, tamén mentres o usuario a redimensiona: Windows pregunta o tamaño máis pequeno e o máis grande. | Desde a 2.9, a xanela máis pequena ten sitio para a barra de título de meiga máis estreita ([máis abaixo](#wm_getminmaxinfo-a-xanela-máis-pequena)). |

- **A marca, e non o estado.** As dúas ramas da 2.9 levan a garda `if custom_frame(window)`: chegan tamén antes de `run`, mentres `CreateWindowExW` e [`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame) calculan o marco, e a marca vai nos bytes extra da xanela. Sen ela, van a `DefWindowProcW`, coma ata a 2.8.
- **Sen estado**, fóra de `run`, as demais mensaxes van a `DefWindowProcW`.
- **As mensaxes que van ao *handler*:**

| Mensaxe | Que fai meiga |
|---|---|
| `WM_PAINT` | [`paint`](#wm_paint-paint): o *handler* pinta a zona que pide Windows. |
| `WM_CLOSE` | Desde a subfase 4.5. Pídese pechar a xanela: co seu botón, Alt+F4, o menú da xanela ou o da barra de tarefas, ou desde o *handler*, con [`close`](#windowclose). A xanela pregúntalle ao *handler* ([`close_requested`](#state-e-installed-o-handler-dentro-do-window-procedure)), e só se di que si a mensaxe vai a `DefWindowProcW`, que a destrúe, coma di o comentario; se non, a rama remata, e o *window procedure* devolve 0: a xanela queda coma estaba ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 8). Ata a 4.4, `WM_CLOSE` ía a `DefWindowProcW` sen preguntar (última fila). |
| `WM_TIMER` co número `FRAME_TIMER_ID` | O temporizador de xanela dun bucle modal: [`frame_timer_due`](#o-temporizador-dos-fotogramas). `if wparam == …` é unha **garda** do `match`: a rama só se escolle se, ademais, se cumpre a condición. Os outros temporizadores irían a `DefWindowProcW`. |
| `WM_ENTERSIZEMOVE` e `WM_EXITSIZEMOVE` | Empeza ou remata un [bucle modal](#os-bucles-modais-de-windows), e o *handler* recibe `SizeMoveStarted` ou `SizeMoveEnded`. |
| `WM_ENTERMENULOOP` e `WM_EXITMENULOOP` | Empeza ou remata o bucle modal dun menú: o da xanela, que abren Alt+Espazo e, desde a subfase 2.9, o botón dereito nas partes libres da barra ([`system_menu`](#o-menú-da-xanela-system_menu)). O *handler* non recibe nada: o menú non lle quita o foco á xanela. |
| `WM_SYSCOMMAND` de Alt+Espazo (`is_alt_space`) | Desde a subfase 2.9. Windows pídelle á xanela o seu menú co teclado. Coa barra de título de meiga, ábreo a xanela ela mesma, debaixo da barra ([`keyboard_menu`](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)); sen ela, ou minimizada, a mensaxe vai a `DefWindowProcW`, que o abre coma ata a 2.8. As outras ordes do menú da xanela van a `DefWindowProcW` (última fila). |
| `WM_SETCURSOR`, na área cliente | Desde a subfase 1.8. Pon o punteiro que escolleu o *handler* ([`set_pointer`](#windowset_pointer-e-pointer)), e devolve 1, «xa está posto». No marco, na barra de título de Windows e, desde a 2.9, nas partes da barra de título de meiga que non son área cliente para Windows, a mensaxe vai a `DefWindowProcW`. |
| `WM_NCHITTEST`, coa barra de título de meiga | Desde a subfase 2.9. Dille a Windows que é cada punto da área cliente: a banda, as partes libres da barra, os botóns da xanela ou a área cliente; o marco dío `DefWindowProcW`, coma sempre ([máis abaixo](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows)). Coa barra que lle deu o *handler*, sen chamalo. |
| As do rato no marco, de `WM_NCMOUSEMOVE` a `WM_NCMBUTTONDBLCLK`, coa barra de título de meiga | Desde a 2.9. O *handler* recibe os movementos por riba da barra e os botóns que se premen e se soltan nos botóns da xanela, e o botón dereito nas partes libres da barra abre o menú da xanela ([máis abaixo](#o-rato-no-marco-nonclient_mouse)). O resto vai tamén a `DefWindowProcW`, que move, redimensiona e maximiza a xanela; desde a 3.3, un botón que baixa nas partes libres da barra, na banda ou no marco chega antes ao *handler*, coma `FrameMouseDown`. |
| `WM_MOUSELEAVE` e, coa barra de título de meiga, `WM_NCMOUSELEAVE` | Desde a 2.9. O punteiro saíu da parte da xanela que se seguía: [`mouse_left`](#leave-rearm-e-mouse_left) dá `MouseLeft` se saíu da xanela, e se non, pide outro aviso. `WM_NCMOUSELEAVE` vai despois a `DefWindowProcW`. |
| As dos botóns que baixan no marco (`WM_NCLBUTTONDOWN`, `WM_NCLBUTTONDBLCLK`…), sen a barra de título de meiga | Desde a subfase 3.3. O *handler* recibe [`FrameMouseDown`](#event-e-mousebutton), coma di o comentario, e despois a mensaxe vai a `DefWindowProcW`, que fai o seu coa súa barra de título e co seu marco: move, redimensiona, maximiza, minimiza ou pecha a xanela, ou abre o seu menú ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5). A rama non leva garda: coa barra de título de meiga, estas mensaxes cólleas antes a do rango de `WM_NCMOUSEMOVE` a `WM_NCMBUTTONDBLCLK`, que sempre volta, e nunca chegan eiquí. |
| As do teclado (`is_keyboard_message`) | Desde a subfase 1.7. O [teclado da xanela](#cratesmeiga-winsrckeyboardrs) xúntaas en eventos de tecla, e o *closure* `send` envía cada un ao *handler* coma `Event::Key`. As de Alt+F4 e Alt+Espazo van a `DefWindowProcW`, que pecha a xanela ou lle pide o seu menú (fila de `WM_SYSCOMMAND`). `_ if …` é unha garda sen patrón: a rama colle calquera mensaxe que cumpra a condición. |
| As de [`decode`](#decode) | O *handler* recibe o evento. Desde a subfase 1.6, tamén os cambios do foco e os avisos doutros fíos (`WM_WAKE`), que desde a 2.2 levan o seu número. Desde a 1.8, os eventos do rato levan tamén Alt, e o punto da roda pásase á área cliente. Desde a 1.9 ata a 2.8, tamén a saída do punteiro (`WM_MOUSELEAVE`), que desde a 2.9 trata a xanela (fila de enriba). Desde a 2.9, as mensaxes do rato da área cliente gardan antes onde está o punteiro para Windows (máis abaixo). |
| Calquera outra | `DefWindowProcW`, o comportamento por defecto de Windows: mover, redimensionar, minimizar, maximizar, pechar (ata a 4.4, `WM_CLOSE` destruía a xanela, tamén o que publica [`close`](#windowclose); desde a 4.5, pregúntalle antes ao *handler*, na súa fila), as ordes do menú da xanela (`WM_SYSCOMMAND`, tamén as que publican desde a 2.9 [`minimize`, `toggle_maximize`](#windowminimize-windowtoggle_maximize-e-command) e o [menú da xanela](#o-menú-da-xanela-system_menu), salvo a de Alt+Espazo coa barra de título de meiga; a de pechar, `SC_CLOSE`, envía `WM_CLOSE`), cambiar o título (`WM_SETTEXT`, ver [`set_title`](#windowset_title))… Sen a barra de título de meiga, tamén `WM_NCHITTEST` e as mensaxes do rato no marco, salvo, desde a 3.3, as dos botóns que baixan, que chegan antes ao *handler* (fila dos botóns que baixan no marco). |

- Devolver 0 indica que a mensaxe está tratada.
- As ramas da 2.9 que deixan facer a Windows o seu, e a da 3.3, devolven o que dá `DefWindowProcW`; desde a 4.5, tamén a de `WM_CLOSE`, cando a xanela se pecha.

```rust
// The window moved to a monitor with another scale, or the scale of
// its monitor changed. The handler learns it first, to have its font
// ready for the size that comes next. The window takes the size and
// position that Windows suggests, so it keeps its physical size.
WM_DPICHANGED => {
    if let Some(state) = state {
        // Both words of wParam have the new DPI: horizontal and
        // vertical, which are the same.
        let dpi = u32::from(wparam as u16);
        state.dispatch(Event::DpiChanged { dpi });
    }
    let suggested = unsafe { &*(lparam as *const RECT) };
    unsafe {
        SetWindowPos(
            window,
            ptr::null_mut(),
            suggested.left,
            suggested.top,
            suggested.right - suggested.left,
            suggested.bottom - suggested.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    return 0;
}
```

- **Primeiro, o *handler*.** Desde a subfase 1.9, se `run` está a correr, o *handler* recibe o DPI novo (`Event::DpiChanged`) antes de que a xanela cambie de tamaño: así a vista do terminal crea a fonte, a barra de desprazamento e o cursor para a escala nova, e cando chega o `Resized` calcula a grella coas celas novas. Ao revés, a grella cambiaría dúas veces, a primeira coas celas vellas, e o terminal e o programa repartirían o texto para un tamaño que non dura ([Tecnoloxías › A escala cambia](../tecnoloxias.md#50-a-escala-cambia-wm_dpichanged), [ADR 0016](../adr/0016-o-historial-o-tamano-e-o-zoom.md), [Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)).
- **O DPI** vai dúas veces no `wParam`: o horizontal nos 16 bits baixos e o vertical nos 16 seguintes, que son iguais. `wparam as u16` colle os 16 bits baixos, e `u32::from` convérteos no `u32` do evento.
- En `WM_DPICHANGED`, `lparam` é a dirección dun `RECT` (as coordenadas dos catro lados) co rectángulo que suxire Windows. `lparam as *const RECT` converte o número nun punteiro, e `&*` convérteo nunha referencia de Rust. É seguro porque Windows garante que o rectángulo existe mentres se trata a mensaxe.
- `SetWindowPos` move e redimensiona a xanela: `SWP_NOZORDER` non a pon diante nin detrás doutras, e `SWP_NOACTIVATE` non lle dá o foco. Envía `WM_SIZE`, que chega ao *handler* como `Resized` antes de que volte. Chámaa o *window procedure* cando o *handler* xa rematou co `DpiChanged`: por iso o `Resized` non se perde, como pasaría se a chamase o propio *handler* (ver [`State`](#state-e-installed-o-handler-dentro-do-window-procedure)).
- Coa escala por monitor (ver [Tecnoloxías › Manifesto](../tecnoloxias.md#23-manifesto-da-aplicación-e-dpi)), Windows axusta só o seu marco e, se a xanela a ten, a barra de título de Windows. O contido da xanela é cousa de meiga: desde a subfase 1.3, o tamaño das letras sae do DPI da xanela ao arrancar (ver [`Window::dpi`](#windowdpi)) e, desde a 1.9, tamén do que chega con `DpiChanged`. Desde a 2.9, tamén a barra de título de meiga, que o programa fai para a escala nova ao recibir `DpiChanged`, coa banda do marco a ese DPI ([`resize_band`](#windowhas_title_bar-e-windowresize_band)).
- **A orde compróbaa unha proba** (ver as probas de `window.rs`, máis abaixo): envíalle `WM_DPICHANGED` á xanela desde o seu propio fío, e mira que o DPI chega ao *handler* antes ca o tamaño. É a única comprobación automática da orde: `WM_DPICHANGED` leva un punteiro, e non se pode publicar desde outro programa. O resto dun cambio de escala compróbase a man.

Desde a subfase 1.8, o segundo `match` pon tamén o punteiro e completa os eventos do rato ([Tecnoloxías › O rato en Windows](../tecnoloxias.md#44-o-rato-en-windows)):

- **O punteiro.** Windows envía `WM_SETCURSOR` cada vez que o rato se move por riba da xanela, antes de `WM_MOUSEMOVE`, para que escolla o punteiro; mentres a xanela ten o rato capturado, non a envía, e o punteiro non cambia. Os 16 bits baixos do `lParam` din onde está o punteiro, a resposta de `WM_NCHITTEST`: `HTCLIENT`, na área cliente. Alí, `SetCursor` pon o cursor de `pointer`, e devolver 1 (`TRUE`) di que xa está: `DefWindowProcW` poría o da clase, a frecha. No resto, `DefWindowProcW` pon os de Windows, coma as frechas de redimensionar no marco e, desde a subfase 2.9, na banda, ou a frecha nas partes libres da barra e nos botóns da xanela ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 12).
- **Alt.** As mensaxes do rato non din se Alt está premido, e `decode` pregúntao co *closure* `alt` ([`decode`](#decode)), só nas mensaxes do rato. `GetKeyState(VK_MENU)` dá o estado de Alt segundo as mensaxes que xa colleu o fío da súa cola, e non o de agora: o de cando chegou esta. O bit alto do resultado, un `i16`, di se a tecla está abaixo, así que abaixo é negativo. `i32::from` converte o código da tecla, un `u16`, no `i32` que recibe a función.
- **A roda.** Windows envía `WM_MOUSEWHEEL` e `WM_MOUSEHWHEEL` á xanela que ten o foco ou, coa opción de Windows que despraza as xanelas inactivas ao pasar por riba delas, á que está debaixo do punteiro; e o seu punto vén en coordenadas da pantalla. O *window procedure* pásao á área cliente con `client_point` antes de entregar o evento, así que o *handler* recibe todos os puntos do rato igual, desde a esquina da área cliente. Coa xanela enfocada, o punteiro pode estar fóra dela, e o punto tamén: o programa usa a cela máis próxima ([Código › meiga-core › `mouse.rs`](meiga-core.md#cratesmeiga-coresrcmousers)).

**Onde está o punteiro para Windows.** Desde a subfase 2.9, antes de `decode`, as mensaxes do rato da área cliente gardan en `hit` que o punteiro está nela para Windows (`HTCLIENT`): `WM_MOUSEMOVE` e as dos botóns. Coa barra de título de meiga, o punteiro pode pasar da área cliente a unha parte da barra que non o é para Windows, e voltar; [`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse) garda a parte nova cando chega alí, e [`track`](#windowtrack_mouse_leave) pide con ela o aviso da saída. Mentres a xanela ten o rato capturado, todas as mensaxes do rato son da área cliente, tamén fóra da xanela.

- **`WM_MOUSEMOVE`** di ademais que o punteiro se moveu: `retracked` volta a `false`, e [`rearm`](#leave-rearm-e-mouse_left) pide outra vez o aviso da saída, se o deixou pendente `mouse_left`.
- Os dobres clics da área cliente (`WM_LBUTTONDBLCLK`…) non chegan, porque a clase non ten `CS_DBLCLKS` ([axustes do rato](#mousesettings-e-mouse_settings)).
- **A roda non cambia `hit`.** As súas mensaxes chegan á xanela enfocada, co punteiro en calquera sitio.

```rust
fn client_point(&self, on_screen: Point) -> Point {
    let mut point = POINT {
        x: on_screen.x,
        y: on_screen.y,
    };
    unsafe { ScreenToClient(self.handle, &mut point) };
    Point::new(point.x, point.y)
}
```

- `ScreenToClient` réstalle ao punto a posición na pantalla da esquina superior esquerda da área cliente: o mesmo punto, visto desde a xanela. Cambia no sitio un `POINT` de Windows; `Point` é o de `meiga-core`. Se falla, o punto queda como estaba.
- É un método privado da `Window`. Úsao o *window procedure*, co punto da roda e, desde a subfase 2.9, coas mensaxes do rato no marco ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)) e o punto de `WM_NCHITTEST` ([`hit_test`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows)), que son da pantalla; e [`pointer_inside`](#pointer_inside-e-in_client_area), co punto do punteiro.

### `WM_NCCALCSIZE`: a área cliente ata o bordo de arriba

```rust
// With the title bar of meiga, the client area goes up to the top of
// the window, and Windows keeps its frame on the other sides.
WM_NCCALCSIZE if custom_frame(window) => {
    // For WM_NCCALCSIZE, `lparam` points to the rectangle of the
    // window, alone or as the first member of a NCCALCSIZE_PARAMS,
    // and DefWindowProcW leaves the client area in it.
    let rect = lparam as *mut RECT;
    let top = unsafe { (*rect).top };
    let result = unsafe { DefWindowProcW(window, message, wparam, lparam) };
    let mut client = unsafe { *rect };
    client.top = top;
    // Maximized, the window goes beyond its monitor as far as its
    // frame on each side: its client area starts below the frame, at
    // the top of the monitor, as with the title bar of Windows.
    if unsafe { IsZoomed(window) } != 0 {
        client.top += frame(window_dpi(window)) as i32;
        leave_room_for_hidden_taskbars(&mut client);
    }
    unsafe { *rect = client };
    return result;
}
```

Desde a subfase 2.9, coa barra de título de meiga. Windows envía [`WM_NCCALCSIZE`](https://learn.microsoft.com/windows/win32/winmsg/wm-nccalcsize) para saber onde vai a área cliente dentro da xanela: ao creala, cada vez que cambia de tamaño, e cando se pide con `SWP_FRAMECHANGED` ([`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame)). O `lParam` apunta ao rectángulo da xanela, só ou coma primeiro membro dunha `NCCALCSIZE_PARAMS`, segundo o `wParam`; e a resposta é a área cliente, no mesmo rectángulo ([Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)).

- **O bordo de arriba.** meiga garda o lado de arriba do rectángulo, `top`, deixa que `DefWindowProcW` calcule a área cliente co marco de Windows, que lle quita o marco en cada lado e a barra de título de Windows arriba, e volta poñer `top`. A área cliente chega así ao bordo de arriba da xanela, e Windows mantén o seu marco nos lados e abaixo, coma o Windows Terminal e Chrome ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 1). Atende a mensaxe con calquera `wParam`, coma Chrome, e devolve o que devolveu `DefWindowProcW`.
- **Os punteiros.** `lparam as *mut RECT` converte o número nun punteiro ao rectángulo, que vale nas dúas formas, porque o `RECT` vai primeiro en `NCCALCSIZE_PARAMS`. `(*rect).top` le un campo; `*rect` copia o rectángulo enteiro, que é `Copy`; e `*rect = client` escribe o novo. É seguro porque Windows garante que o rectángulo existe mentres se trata a mensaxe.
- **Maximizada**, Windows pon a xanela máis alá do seu monitor, o grosor do marco por cada lado, para que o marco quede fóra. Co bordo de arriba no seu sitio, a área cliente empezaría ese grosor por riba do monitor: meiga báixao o grosor do marco ([`frame`](#window_dpi-e-frame)), e a área cliente empeza arriba do monitor, coma coa barra de título de Windows (decisión 2). Despois deixa sitio para a barra de tarefas que se oculta, se a hai ([`leave_room_for_hidden_taskbars`](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars)). `IsZoomed` e `window_dpi` usan o *handle*: a mensaxe chega tamén antes de `run`.
- **Coa marca.** A garda `if custom_frame(window)` mira a marca da xanela ([`CUSTOM_FRAME`](#custom_frame-top_left_corner-e-autohide_taskbar)): sen ela, a mensaxe vai a `DefWindowProcW`, que deixa a barra de título de Windows.

Unha copia de meiga que non volta poñer o bordo de arriba falla [a proba de `window.rs`](#probas-1) e o paso 1 de `check-titlebar.ps1`; e outra que non baixa a área cliente da xanela maximizada, o paso 4, que mira que esa área cliente é a área de traballo do monitor ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### `WM_GETMINMAXINFO`: a xanela máis pequena

```rust
// The smallest window has room for the narrowest title bar of meiga,
// with the frame of Windows on its sides and below it.
WM_GETMINMAXINFO if custom_frame(window) => {
    let dpi = window_dpi(window);
    let band = frame(dpi);
    let min = min_client(dpi, band);
    let pixels = |value: u32| i32::try_from(value).unwrap_or(i32::MAX);
    let info = unsafe { &mut *(lparam as *mut MINMAXINFO) };
    info.ptMinTrackSize.x = info
        .ptMinTrackSize
        .x
        .max(pixels(min.width.saturating_add(band.saturating_mul(2))));
    info.ptMinTrackSize.y = info
        .ptMinTrackSize
        .y
        .max(pixels(min.height.saturating_add(band)));
    return 0;
}
```

Desde a subfase 2.9, coa barra de título de meiga. Windows envía [`WM_GETMINMAXINFO`](https://learn.microsoft.com/windows/win32/winmsg/wm-getminmaxinfo) antes de cambiar o tamaño da xanela, tamén mentres o usuario arrastra o seu bordo, cunha `MINMAXINFO` cos tamaños que permite, que xa trae os de Windows. `ptMinTrackSize` é o tamaño máis pequeno da xanela enteira, co marco, ao que a pode levar o usuario.

- **O que necesita a barra.** [`min_client`](meiga-core.md#cratesmeiga-coresrcuititlebarrs), de `meiga-core`, dá a área cliente máis pequena a ese DPI, coa banda: o ancho da barra máis estreita, cos tres botóns da xanela, o sitio para arrastrala, o + e o ▾, os ocos, os dous botóns de desprazamento e unha tab de 100 píxeles, 395 píxeles á escala do 100 %; e o alto da barra, sen terminal ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 9). A xanela suma o marco de Windows nos dous lados e embaixo, e arriba nada, coma en `WM_NCCALCSIZE`.
- **Só sobe.** `max` deixa o tamaño de Windows se é máis grande: o mínimo de Windows segue valendo.
- **Sen desbordar.** `saturating_add` e `saturating_mul` suman e multiplican sen pasar do máximo dun `u32`, e o *closure* `pixels` converte ao `i32` dos campos, co máximo se non cabe.
- **O DPI da xanela**, o que ten cando Windows pregunta ([`window_dpi`](#window_dpi-e-frame)): o marco e a barra miden segundo a escala.
- **Tamén maximizada.** `frame` dá o grosor do marco tamén coa xanela maximizada, que non ten banda: o mínimo é sempre o da xanela restaurada. É inofensivo: o usuario só cambia o tamaño dunha xanela restaurada, e unha maximizada mide coma o monitor.
- **Coa marca**, coma `WM_NCCALCSIZE`: chega tamén antes de `run`, e sen a barra de título de meiga quedan os tamaños de Windows. Nos modos `--bench`, que non teñen barra de tabs, non importa. Cunha barra de tabs sen a barra de título de meiga, que só pasa se falla o `SetWindowPos` de [`own_title_bar`](#o-marco-propio-own_title_bar-e-custom_frame), unha xanela estreita deixaría fóra o + e o ▾: a barra garda sempre o sitio dos botóns da xanela, que entón queda baleiro.

Unha copia de meiga sen `WM_GETMINMAXINFO`, outra que non lle suma o marco ao ancho e outra que non llo suma ao alto fallan [a proba de `window.rs`](#probas-1) e o paso 11 de `check-titlebar.ps1` ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### `WM_NCHITTEST` e `hit_test`: que é cada parte para Windows

```rust
// With the title bar of meiga, what a point of the client area is for
// Windows: the title bar drags the window, its top edge resizes it,
// and its buttons are the ones of the window, so that the one to
// maximize opens the snap layouts of Windows 11.
WM_NCHITTEST if this.custom => {
    // The frame of Windows, on the sides and below. The answer stays
    // a LRESULT, because HTERROR is negative.
    let default = unsafe { DefWindowProcW(window, message, wparam, lparam) };
    if default != HTCLIENT as LRESULT {
        return default;
    }
    return this.hit_test(point(lparam)) as LRESULT;
}

fn hit_test(&self, on_screen: Point) -> u32 {
    let Some(bar) = self.title_bar.get() else {
        return HTCLIENT;
    };
    let at = self.client_point(on_screen);
    // The frame on the left of the client area: the top edge resizes the
    // window also to the left as far from the side of the window as on a
    // window with the title bar of Windows.
    let mut rect = RECT::default();
    let left = if unsafe { GetWindowRect(self.handle, &mut rect) } == 0 {
        0
    } else {
        on_screen.x - at.x - rect.left
    };
    match bar.hit(at, TOP_LEFT_CORNER - left) {
        Hit::Client => HTCLIENT,
        Hit::Caption => HTCAPTION,
        Hit::Top => HTTOP,
        Hit::TopLeft => HTTOPLEFT,
        Hit::Minimize => HTMINBUTTON,
        Hit::Maximize => HTMAXBUTTON,
        Hit::Close => HTCLOSE,
    }
}
```

Desde a subfase 2.9, coa barra de título de meiga. Windows envía [`WM_NCHITTEST`](https://learn.microsoft.com/windows/win32/inputdev/wm-nchittest) para saber que hai debaixo do punteiro, cada vez que o rato se move ou se preme un botón, co punto da pantalla no `lParam`. A resposta decide o resto: na área cliente (`HTCLIENT`), as mensaxes do rato son as da área cliente, e van ao *handler*; e no resto, son as do marco (`WM_NCMOUSEMOVE`…), e Windows fai co que hai alí o que fai coa súa barra de título e co seu marco ([Tecnoloxías › O marco da xanela e a barra de título](../tecnoloxias.md#62-o-marco-da-xanela-e-a-barra-de-título)).

- **Primeiro, `DefWindowProcW`.** Co marco propio, dá o marco dos lados e de abaixo (`HTLEFT`, `HTBOTTOM`, as esquinas…), e `HTCLIENT` en toda a área cliente, tamén onde ía a barra de título de Windows. meiga só cambia esa resposta ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 12). A resposta de `DefWindowProcW` queda nun `LRESULT`, coma di o comentario: `HTERROR` é -2.
- **Despois, a barra.** No resto, `hit_test` pásalle o punto, xa na área cliente ([`client_point`](#window_proc)), á barra que lle deu o *handler* despois do último evento ([`set_title_bar`](#windowset_title_bar)), sen chamalo: o *handler* pode estar ocupado con outro evento. Antes da primeira barra (`None`), todo é área cliente. Fóra de `run`, sen estado, responde só `DefWindowProcW`.
- **A esquina.** O bordo de arriba redimensiona en diagonal ata [`TOP_LEFT_CORNER`](#custom_frame-top_left_corner-e-autohide_taskbar) píxeles desde o lado esquerdo da xanela, e a barra conta desde a área cliente: `hit_test` réstalle o marco da esquerda, a distancia entre o lado da xanela (`GetWindowRect`) e o da área cliente, que é `on_screen.x - at.x` na pantalla. Se `GetWindowRect` falla, 0.
- **`Hit`**, de `meiga-core`, di que é o punto para a barra, sen saber de Windows ([Código › meiga-core › `ui/titlebar.rs`](meiga-core.md#cratesmeiga-coresrcuititlebarrs)); `hit_test` tradúceo á resposta de Windows:

| `Hit` | Resposta | Onde | Que fai Windows |
|---|---|---|---|
| `Client` | `HTCLIENT` | As tabs, os seus botóns, o +, o ▾, os botóns de desprazamento e o terminal; e, cun menú de meiga aberto, tamén as partes libres da barra (decisión 10). | Nada: as mensaxes van ao *handler*. |
| `Caption` | `HTCAPTION`, a barra de título | As partes libres da barra: os ocos entre as súas partes e o sitio para arrastrar a xanela (decisión 5). | Arrastra a xanela, tamén a un bordo da pantalla, e maximízaa ou restáuraa co dobre clic. O botón dereito abre o menú da xanela, que abre meiga ([`system_menu`](#o-menú-da-xanela-system_menu)). Desde a 3.3, o *handler* sabe antes dos botóns que baixan ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). |
| `Top` | `HTTOP` | A banda, coa xanela restaurada (decisión 2). | Redimensiona a xanela desde o bordo de arriba. Desde a 3.3, o *handler* sabe antes dos botóns que baixan. |
| `TopLeft` | `HTTOPLEFT` | A banda, nos seus primeiros píxeles desde o lado esquerdo da xanela. | Redimensiona a xanela en diagonal. Desde a 3.3, o *handler* sabe antes dos botóns que baixan. |
| `Minimize`, `Maximize` e `Close` | `HTMINBUTTON`, `HTMAXBUTTON` e `HTCLOSE` | Os botóns da xanela, en todo o seu alto, tamén por riba da banda (decisión 4). | Windows 11 mostra os *snap layouts* co punteiro no de maximizar. Os clics van ao *handler* ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). |

Unha copia de meiga que non lle resta o marco da esquerda á esquina, outra que non deixa as respostas do marco que dá `DefWindowProcW` e outra na que o botón de maximizar é a barra de título fallan [a proba de `window.rs`](#probas-1) e o paso 2 de `check-titlebar.ps1`, que mira o que é cada parte da xanela restaurada para Windows ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### O rato no marco: `nonclient_mouse`

```rust
WM_NCMOUSEMOVE..=WM_NCMBUTTONDBLCLK if this.custom => {
    let down = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
    let modifiers = || Modifiers {
        shift: down(VK_SHIFT),
        alt: down(VK_MENU),
        ctrl: down(VK_CONTROL),
    };
    if let Some(mouse) = decode_nonclient(message, wparam, lparam, modifiers)
        && !this.nonclient_mouse(state, mouse)
    {
        return 0;
    }
    return unsafe { DefWindowProcW(window, message, wparam, lparam) };
}

fn nonclient_mouse(&self, state: &State<'_>, mouse: NonClient) -> bool {
    self.hit.set(mouse.hit);
    let button = matches!(mouse.hit, HTMINBUTTON | HTMAXBUTTON | HTCLOSE);
    match mouse.event {
        Event::MouseMoved { at, modifiers, .. } => {
            self.retracked.set(false);
            let at = self.client_point(at);
            if self.in_client_area(at) {
                self.rearm();
                state.dispatch(Event::MouseMoved {
                    at,
                    button: None,
                    modifiers,
                });
            } else if self.leave.get() != Leave::Off {
                // The frame, which resizes the window, is not of the
                // handler.
                self.leave.set(Leave::Off);
                state.dispatch(Event::MouseLeft);
            }
            // Over its buttons, Windows would draw its own ones: the
            // handler draws them. Windows opens the snap layouts of
            // Windows 11 below the button to maximize anyway, because
            // of WM_NCHITTEST.
            !button
        }
        Event::MouseDown {
            button: pressed,
            at,
            modifiers,
        } if button => {
            state.dispatch(Event::MouseDown {
                button: pressed,
                at: self.client_point(at),
                modifiers,
            });
            false
        }
        Event::MouseUp {
            button: released,
            at,
            modifiers,
        } if button => {
            state.dispatch(Event::MouseUp {
                button: released,
                at: self.client_point(at),
                modifiers,
            });
            false
        }
        Event::MouseDown { .. } => {
            state.dispatch(Event::FrameMouseDown);
            true
        }
        // Windows does nothing with the right button on the title bar of
        // meiga: the window opens its menu.
        Event::MouseUp {
            button: Button::Right,
            at,
            ..
        } if mouse.hit == HTCAPTION => {
            self.system_menu(at);
            false
        }
        _ => true,
    }
}
```

Desde a subfase 2.9, coa barra de título de meiga. Nas partes da barra que non son área cliente para Windows, as mensaxes do rato son as do marco: de `WM_NCMOUSEMOVE` (`0x00A0`) a `WM_NCMBUTTONDBLCLK` (`0x00A9`), un rango (`..=`) que colle os movementos e os tres botóns. Levan o punto da pantalla, e no `wParam`, a resposta de `WM_NCHITTEST`. [`decode_nonclient`](#nonclient-decode_nonclient-e-point) tradúceas, e `nonclient_mouse` decide quen as trata: o *handler*, Windows, ou os dous. Desde a 3.3, os dous tamén cos botóns que baixan fóra dos botóns da xanela, coma di a documentación do método: primeiro o *handler*, que recibe `FrameMouseDown`, e despois Windows ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5).

- **As teclas modificadoras.** Estas mensaxes non din que teclas están premidas, e o *closure* `modifiers` pregúntao a Windows con `GetKeyState`, coma Alt nas da área cliente: Maiús (`VK_SHIFT`), Alt (`VK_MENU`) e Ctrl (`VK_CONTROL`). `decode_nonclient` só o chama coas mensaxes do marco.
- **`if let … && …`** é unha cadea de condicións (*let chain*): se a mensaxe é do rato no marco, e `nonclient_mouse` a trata enteira (`false`), o *window procedure* devolve 0. Se non, a mensaxe vai tamén a `DefWindowProcW`, que arrastra a xanela, redimensiona ou maximiza co dobre clic.
- **Onde está o punteiro.** `nonclient_mouse` garda en `hit` a parte da xanela onde está o punteiro para Windows, para o aviso da saída ([`track_mouse_leave`](#windowtrack_mouse_leave)).

| Mensaxe | Onde | Que fai meiga | A Windows? |
|---|---|---|---|
| Movemento | Na barra: as partes libres, a banda ou os botóns da xanela | O *handler* recibe `MouseMoved`, sen botón, na área cliente, e a xanela volta pedir o aviso da saída se fai falta ([`rearm`](#leave-rearm-e-mouse_left)): a barra resalta o que hai debaixo do punteiro. | Si, salvo nos botóns da xanela: Windows debuxaría os seus por riba dos de meiga. Os *snap layouts* ábreos igual, por `WM_NCHITTEST`. |
| Movemento | No marco, que redimensiona a xanela | Se a xanela vixía a saída, o *handler* recibe `MouseLeft`: o marco non é del (decisión 12), aínda que desde a 3.3 sabe dos botóns que baixan nel. | Si. |
| Botón que baixa ou sobe | Nos botóns da xanela | O *handler* recibe `MouseDown` ou `MouseUp` na área cliente, coma se fose da área cliente: a barra debuxa o botón premido, e actúa ao soltalo ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 4). | Non: actuaría coas métricas da barra de título de Windows, coma di o Windows Terminal. |
| Botón que baixa | Nas partes libres da barra, na banda ou no marco | Desde a subfase 3.3, o *handler* recibe `FrameMouseDown`, sen o botón nin o punto ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5). Ata a 3.2, nada. | Si, cando volta o *handler*: arrastra, redimensiona, ou maximiza e restaura co dobre clic. |
| O botón dereito que sobe | Nas partes libres da barra (`HTCAPTION`) | Abre o menú da xanela no punteiro ([`system_menu`](#o-menú-da-xanela-system_menu)): Windows non fai nada co botón dereito na barra de título de meiga, coma di o comentario. | Non. |
| Calquera outra, un botón que sobe | Nas partes libres da barra, na banda ou no marco | Nada. | Si. |

- **`!button`** é a resposta dos movementos: `true`, que vaian tamén a Windows, salvo nos botóns da xanela.
- **Sen botón.** Estas mensaxes non din que botóns están premidos, e os movementos do marco van sen botón ([`decode_nonclient`](#nonclient-decode_nonclient-e-point)). Cun botón premido nun botón da xanela, a barra captura o rato ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)), e o resto da pulsación chega coma mensaxes da área cliente, tamén fóra da xanela, que si o din.
- **Os dobres clics** chegan coma un botón que baixa ([`decode_nonclient`](#nonclient-decode_nonclient-e-point)). Nas partes libres da barra van, desde a 3.3, primeiro ao *handler*, coma `FrameMouseDown`, e despois a Windows, que maximiza ou restaura a xanela; nos botóns da xanela, só ao *handler*, coma un segundo clic.
- **As gardas** dos brazos (`if button`, `if mouse.hit == HTCAPTION`) escollen polo sitio, e os patróns, pola mensaxe. Os brazos van en orde: o botón dereito nun botón da xanela é do primeiro. Desde a 3.3, o brazo de `Event::MouseDown { .. }`, sen garda, colle os botóns que baixan fóra dos botóns da xanela, porque os outros xa os colleu o de enriba; `{ .. }` non le ningún campo, porque `FrameMouseDown` non leva ningún.
- **`FrameMouseDown`**, desde a subfase 3.3. `state.dispatch` chama ao *handler*, e non volta ata que este remata; só entón `nonclient_mouse` devolve `true`, e o *window procedure* pásalle a mensaxe a `DefWindowProcW`, que empeza a arrastrar ou a redimensionar a xanela nun [bucle modal](#os-bucles-modais-de-windows), ou a maximiza ou a restaura co dobre clic. Así, meiga pecha o seu menú, se está aberto, e garda o nome dunha tab que se está a editar antes de que Windows faga o seu, coma con calquera outro botón que baixa fóra deles, e a barra de tabs esquece os seus clics ([ADR 0021](../adr/0021-os-menus-e-o-menu-da-tab.md), decisión 9, [ADR 0031](../adr/0031-o-nome-das-tabs.md), decisións 1 e 5, [Código › meiga › `frame_mouse_down`](meiga.md#os-botóns-no-marco-da-xanela-frame_mouse_down)). Ata a 3.2, eses botóns ían só a Windows, polo último brazo (`_ => true`), e o *handler* non sabía deles: sen o evento, un clic na parte libre da barra mentres se edita un nome movería ou maximizaría a xanela, e a edición seguiría aberta. Os botóns que soben alí seguen sen chegar ao *handler*. Sen a barra de título de meiga, `nonclient_mouse` non se usa: o *window procedure* dá o mesmo evento cos botóns que baixan na barra de título e no marco de Windows ([`window_proc`](#window_proc)).

Unha copia de meiga que non abre o menú da xanela co botón dereito falla o paso 4 de `check-titlebar.ps1`; outra que lle pasa a Windows os botóns que se premen nos botóns da xanela, o paso 7, porque Windows segue a pulsación el mesmo, esperando polo botón de verdade; e outra que non lle pasa a Windows os botóns das partes libres da barra, o paso 9, porque o dobre clic xa non maximiza a xanela ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)). Desde a 3.3, unha copia sen o brazo de `FrameMouseDown` falla [a proba de `window.rs`](#probas-1), na aserción dos eventos; o paso 7 de `check-rename.ps1`, onde un dobre clic no sitio para arrastrar a xanela, mentres se edita un nome, xa non garda o nome ([Código › ferramentas › `check-rename.ps1`](ferramentas.md#toolscheck-renameps1)); e o paso 8 de `check-menu.ps1`, onde o botón dereito na banda xa non pecha o menú da tab ([Código › ferramentas › `check-menu.ps1`](ferramentas.md#toolscheck-menups1)). Unha que dá o evento, pero non lle deixa a mensaxe a Windows (`false`), pasa a proba, e falla o paso 9 de `check-titlebar.ps1` e o 7 de `check-rename.ps1`, porque o dobre clic xa non maximiza a xanela.

### O menú da xanela: `system_menu`

```rust
fn system_menu(&self, at: Point) {
    let menu = unsafe { GetSystemMenu(self.handle, 0) };
    if menu.is_null() {
        return;
    }
    let maximized = self.is_maximized();
    for (command, enabled) in [
        (SC_RESTORE, maximized),
        (SC_MOVE, !maximized),
        (SC_SIZE, !maximized),
        (SC_MINIMIZE, true),
        (SC_MAXIMIZE, !maximized),
        (SC_CLOSE, true),
    ] {
        let state = if enabled { MF_ENABLED } else { MF_GRAYED };
        unsafe { EnableMenuItem(menu, command, MF_BYCOMMAND | state) };
    }
    unsafe { SetMenuDefaultItem(menu, SC_CLOSE, 0) };
    let command = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            at.x,
            at.y,
            0,
            self.handle,
            ptr::null(),
        )
    };
    if command > 0 {
        self.command(command as u32);
    }
}
```

Desde a subfase 2.9. O botón dereito nas partes libres da barra abre o menú da xanela, o de Windows, ao soltalo, no punteiro, coma no Windows Terminal ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 6). É o mesmo menú que abre Alt+Espazo, que coa barra de título de meiga tamén abre `system_menu`, debaixo da barra ([`keyboard_menu`](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)); a tecla segue sendo de Windows, que lle pide o menú á xanela ([ADR 0014](../adr/0014-o-teclado.md), decisión 5). Os seus nomes van na lingua de Windows ([Tecnoloxías › Os menús](../tecnoloxias.md#56-os-menús-windows-winui-e-chrome)).

- **O menú.** [`GetSystemMenu`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getsystemmenu) dá o menú da xanela; co segundo argumento a 0 (`FALSE`), o da xanela, e non unha copia do de por defecto. Vive tanto coma a xanela. Se non hai, non se abre nada.
- **Os elementos activos**, coma no que abre Windows con Alt+Espazo nunha xanela coa súa barra de título: *Restore*, só maximizada; *Move*, *Size* e *Maximize*, só restaurada; e *Minimize* e *Close*, sempre. Ese menú ábreo Windows, e pon el os elementos activos; este ábreo meiga, e ponos ela, cada vez, segundo estea agora a xanela. [`EnableMenuItem`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-enablemenuitem) busca cada elemento pola súa orde (`MF_BYCOMMAND`), e `MF_ENABLED` ou `MF_GRAYED` actívao ou apágao; devolve o estado de antes, ou -1 se non está, e non se usa.
- ***Close* en negra**, coma no que abre Windows: [`SetMenuDefaultItem`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setmenudefaultitem) faino o elemento por defecto, pola orde (o último argumento, 0). Chromium pon en negra *Maximize* ou *Restore*, e o Windows Terminal ningún; meiga fai coma Windows.
- **Abrilo.** [`TrackPopupMenu`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-trackpopupmenu) ábreo no punto `at`, que xa vén da pantalla: o do punteiro co botón dereito, e o de debaixo da barra con Alt+Espazo. A xanela é a súa dona. `TPM_RIGHTBUTTON` deixa escoller tamén co botón dereito; e `TPM_RETURNCMD` fai que devolva a orde escollida, ou 0, en vez de enviala. Non volta ata que se pecha o menú: entremedias corre un bucle modal de Windows, con `WM_ENTERMENULOOP` e `WM_EXITMENULOOP` ([os bucles modais](#os-bucles-modais-de-windows)), e as mensaxes chegan ao *window procedure* e ao *handler*, que non está a traballar: `system_menu` chámao o *window procedure*, e non o *handler*. Cando se pecha, a tecla seguinte chega á xanela, coma di o comentario do método: o menú que abre Windows con Alt+Espazo deixa o fío no seu modo do menú despois de Esc, e come a tecla seguinte ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), contexto).
- **A orde.** Se o usuario escolleu algunha, `command` publica o seu `WM_SYSCOMMAND`, e `DefWindowProcW` faina cando volta o bucle de mensaxes ([`command`](#windowminimize-windowtoggle_maximize-e-command)). *Close* tamén: `DefWindowProcW` envía entón `WM_CLOSE`, coma Alt+F4.

As copias de meiga que fallan o paso 4 de `check-titlebar.ps1`, que abre o menú coa xanela restaurada: unha que activa *Restore*; unha que non pon *Close* en negra, outra que pon en negra *Maximize*, coma Chromium, e outra que non pon ningún, coma o Windows Terminal; unha que abre o menú cando o botón dereito baixa, e non cando sobe; unha que o abre na esquina da xanela, e non no punteiro; unha que non fai a orde escollida; e unha que lle di ao *handler* que a xanela perdeu o foco cando empeza o bucle do menú (`WM_ENTERMENULOOP`), porque debuxa os botóns da xanela co menú aberto. E a que deixa *Maximize* activo coa xanela maximizada falla o paso 5. A primeira versión da comprobación non miraba o elemento en negra, e a copia sen `SetMenuDefaultItem` pasábaa enteira: desde entón, os pasos 4, 5 e 6 miran que *Close* vai en negra ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### O menú co teclado: `keyboard_menu`, `screen_point` e `is_alt_space`

```rust
fn keyboard_menu(&self) -> bool {
    if !self.custom || self.is_minimized() {
        return false;
    }
    let Some(bar) = self.title_bar.get() else {
        return false;
    };
    self.system_menu(self.screen_point(bar.menu_corner()));
    true
}

fn screen_point(&self, at: Point) -> Point {
    let mut point = POINT { x: at.x, y: at.y };
    unsafe { ClientToScreen(self.handle, &mut point) };
    Point::new(point.x, point.y)
}

fn is_alt_space(wparam: WPARAM, lparam: LPARAM) -> bool {
    (wparam & 0xfff0) as u32 == SC_KEYMENU && lparam == LPARAM::from(b' ')
}
```

Desde a subfase 2.9. Alt+Espazo abre o menú da xanela debaixo da barra, desde o lado esquerdo da xanela, onde empeza o terminal, e sen nada resaltado ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 6). A tecla segue indo a Windows ([`for_windows`](#for_windows-e-control_keys)), que lle pide o menú á xanela cun `WM_SYSCOMMAND`; e a xanela ábreo ela mesma, con [`system_menu`](#o-menú-da-xanela-system_menu). O Windows Terminal tamén o abre el ([`OpenSystemMenu`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/IslandWindow.cpp#L1741-L1788)), pero cun atallo seu, `alt+space` ([`defaults.json`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/defaults.json#L733)), e a tecla non lle chega a Windows.

- **Por que non o abre Windows.** Coa barra de título de meiga, Windows abriría o seu menú debaixo de onde estaría a súa barra de título, por riba da de meiga, tapando a parte de abaixo das tabs; e despois de Esc deixaría o fío no seu modo do menú, que come a tecla seguinte ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), contexto). O Windows Terminal ábreo na esquina de arriba á esquerda da xanela; meiga, debaixo da barra, coma os seus menús co teclado, que se abren debaixo da tab ([ADR 0021](../adr/0021-os-menus-e-o-menu-da-tab.md), decisión 4).
- **`is_alt_space`.** No `WM_SYSCOMMAND`, o `wParam` é a orde, e Windows usa os seus catro bits de abaixo: por iso a máscara `0xfff0`, coma pide a documentación de [`WM_SYSCOMMAND`](https://learn.microsoft.com/windows/win32/menurc/wm-syscommand). `SC_KEYMENU` é a orde do menú co teclado, e o `lParam`, o carácter: o espazo abre o menú da xanela; 0, con Alt só ou F10, e unha letra, con Alt, buscan na barra de menús, que meiga non ten. Esas teclas nunca chegan a Windows, porque van ao programa ([`for_windows`](#for_windows-e-control_keys)), pero a garda mira o espazo igual.
- **`keyboard_menu`.** Sen a barra de título de meiga (`custom`), ou coa xanela minimizada, que non mostra a barra, devolve `false`, e o *window procedure* pásalle a mensaxe a `DefWindowProcW`: abre o menú Windows, coma ata a 2.8. Tamén se o programa aínda non lle deu a barra (`title_bar`). Se non, colle o punto da barra onde vai o menú, [`menu_corner`](meiga-core.md#onde-se-abre-o-menú-da-xanela-co-teclado-menu_corner), pásao á pantalla e abre o menú alí.
- **`screen_point`** é a inversa de `client_point`: [`ClientToScreen`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-clienttoscreen) suma ao punto a posición da área cliente na pantalla. Se falla, o punto queda coma estaba.
- **Sen nada resaltado.** `system_menu` abre o menú igual co botón dereito ca co teclado, e `TrackPopupMenu` ábreo sen ningún elemento resaltado: ↓ resalta o primeiro, tamén se está desactivado, coma *Restore* coa xanela restaurada. O menú que abre o propio Windows con Alt+Espazo ábrese co primeiro elemento resaltado, coma os menús de meiga co teclado ([ADR 0021](../adr/0021-os-menus-e-o-menu-da-tab.md), decisión 6); meiga ábreo sen resalte, coma co botón dereito e coma o Windows Terminal ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md), decisión 6).

As copias de meiga que fallan o paso 6 de `check-titlebar.ps1`, que abre o menú con Alt+Espazo: unha que deixa a mensaxe a `DefWindowProcW`, porque Windows abre o seu menú máis arriba, por riba da barra; unha que o abre e despois llo pasa igual a Windows, porque, cando Esc pecha o de meiga, Windows abre o seu; unha que manda Alt+Espazo ao programa ([`for_windows`](#for_windows-e-control_keys)), porque non se abre ningún menú; unha que o abre na esquina de arriba á esquerda da xanela, coma o Windows Terminal; unha que non pasa o punto á pantalla; unha que o abre debaixo da fila das tabs, sen contar a banda ([Código › meiga-core › `menu_corner`](meiga-core.md#onde-se-abre-o-menú-da-xanela-co-teclado-menu_corner)); e unha que resalta o primeiro elemento ao abrilo. A proba unitaria [`only_alt_and_the_space_open_the_menu_of_the_window_of_meiga`](#probas-1) mira `is_alt_space` ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)).

### Conversións

```rust
fn due_time(delay: Duration) -> i64 {
    -i64::try_from(delay.as_nanos().div_ceil(100))
        .unwrap_or(i64::MAX)
        .max(1)
}

fn timer_millis(delay: Duration) -> u32 {
    u32::try_from(delay.as_nanos().div_ceil(1_000_000))
        .unwrap_or(USER_TIMER_MAXIMUM)
        .clamp(USER_TIMER_MINIMUM, USER_TIMER_MAXIMUM)
}
```

- **`due_time`.** Os *waitable timers* reciben o momento en unidades de 100 ns. Un número positivo é unha data, e un negativo, un tempo desde agora. `div_ceil` divide redondeando cara arriba, para que o temporizador nunca dispare antes de tempo; `try_from` falla se o número non cabe nun `i64`, e entón úsase o máximo; e `.max(1)` evita o 0, que significaría «agora mesmo» como data absoluta.
- **`timer_millis`.** `SetTimer` recibe milisegundos, entre `USER_TIMER_MINIMUM` (10) e `USER_TIMER_MAXIMUM`. `clamp` deixa o número dentro dos límites.

A conversión dos textos a UTF-16, `wide`, que estaba neste arquivo ata a subfase 1.3, pasou a [`lib.rs`](#cratesmeiga-winsrclibrs) na 1.4, porque tamén a usa `conpty.rs`. A das cores para GDI (`colorref`), que estaba eiquí na subfase 1.1, pasou a [`meiga-render`](meiga-render.md#cratesmeiga-rendersrcgdirs), que é quen pinta.

### Probas

```rust
use meiga_core::ui::tabbar::{CaptionButton, Layout};
use windows_sys::Win32::Graphics::Gdi::HDC;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    HTBOTTOM, HTLEFT, SendMessageW, WM_NCLBUTTONUP,
};

use super::*;

/// Keeps the events that reach it.
#[derive(Default)]
struct Recorder(Vec<Event>);

impl Handler for Recorder {
    fn event(&mut self, _window: &Window, event: Event) -> Result<(), HandlerError> {
        self.0.push(event);
        Ok(())
    }

    fn paint(&mut self, _window: &Window, _dc: HDC, _area: Rect) -> Result<(), HandlerError> {
        Ok(())
    }
}

/// Answers whether the window closes, and counts the questions.
#[derive(Default)]
struct Closer {
    answer: bool,
    /// It fails instead of answering.
    fails: bool,
    asked: usize,
    /// Whether the window stayed after the handler asked to close it
    /// while it was answering, as from a message box.
    stayed: bool,
}

impl Handler for Closer {
    fn event(&mut self, _window: &Window, _event: Event) -> Result<(), HandlerError> {
        Ok(())
    }

    fn paint(&mut self, _window: &Window, _dc: HDC, _area: Rect) -> Result<(), HandlerError> {
        Ok(())
    }

    fn close_requested(&mut self, window: &Window) -> Result<bool, HandlerError> {
        self.asked += 1;
        unsafe { SendMessageW(window.handle(), WM_CLOSE, 0, 0) };
        self.stayed = unsafe { IsWindow(window.handle()) } != 0;
        if self.fails {
            return Err("no answer".into());
        }
        Ok(self.answer)
    }
}

/// Sends WM_CLOSE to `window`, with `handler` as its handler. Returns
/// the error of the handler, if it failed.
fn ask_to_close(window: &Window, handler: &mut dyn Handler) -> Option<HandlerError> {
    let state = State {
        window,
        handler: RefCell::new(handler),
        failure: RefCell::new(None),
        keyboard: Keyboard::default(),
    };
    let _installed = Installed::new(window.handle(), &state);
    unsafe { SendMessageW(window.handle(), WM_CLOSE, 0, 0) };
    state.failure.take()
}

/// The rectangle of the window on the screen.
fn window_rect(window: &Window) -> RECT {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(window.handle(), &mut rect) };
    rect
}

/// Gives the window `width` × `height` pixels, or as many as it can have.
fn resize(window: &Window, width: i32, height: i32) {
    unsafe {
        SetWindowPos(
            window.handle(),
            ptr::null_mut(),
            0,
            0,
            width,
            height,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
}

/// Sends a mouse message of the frame to the window, at `at`, a point of
/// its client area.
fn send(window: &Window, message: u32, hit: u32, at: Point) -> LRESULT {
    let mut point = POINT { x: at.x, y: at.y };
    unsafe { ClientToScreen(window.handle(), &mut point) };
    // The screen point in two signed words, as Windows sends it.
    let lparam = (point.x as u16 as LPARAM) | ((point.y as u16 as LPARAM) << 16);
    unsafe { SendMessageW(window.handle(), message, hit as WPARAM, lparam) }
}

fn center(rect: Rect) -> Point {
    Point::new(
        rect.left + (rect.right - rect.left) / 2,
        rect.top + (rect.bottom - rect.top) / 2,
    )
}
```

```rust
#[test]
fn the_window_closes_only_if_the_handler_says_so() {
    let create = || {
        Window::create(&WindowOptions {
            title: "meiga",
            title_bar: false,
        })
        .unwrap()
    };
    let exists = |window: &Window| unsafe { IsWindow(window.handle()) } != 0;
    let window = create();
    let mut closer = Closer::default();
    assert!(ask_to_close(&window, &mut closer).is_none());
    // Asked to close again while it answers, it is not asked: the window
    // stays.
    assert_eq!((closer.asked, closer.stayed), (1, true));
    assert!(exists(&window));

    closer.answer = true;
    assert!(ask_to_close(&window, &mut closer).is_none());
    assert_eq!((closer.asked, closer.stayed), (2, true));
    assert!(!exists(&window));
    // A handler that does not answer lets it close.
    let window = create();
    assert!(ask_to_close(&window, &mut Recorder::default()).is_none());
    assert!(!exists(&window));
    // A failure of the handler destroys it, with the error.
    let window = create();
    let mut failing = Closer {
        fails: true,
        ..Closer::default()
    };
    let failure = ask_to_close(&window, &mut failing);
    assert!(!exists(&window));
    assert_eq!(
        failure.map(|error| error.to_string()).as_deref(),
        Some("no answer")
    );
}
```

```rust
// Each test that creates a window registers the class, unless another
// one did.
#[test]
fn a_new_scale_reaches_the_handler_before_the_new_size() {
    let window = Window::create(&WindowOptions {
        title: "meiga",
        title_bar: false,
    })
    .unwrap();
    let mut recorder = Recorder::default();
    {
        let state = State {
            window: &window,
            handler: RefCell::new(&mut recorder),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(window.handle(), &state);
        let suggested = RECT {
            left: 40,
            top: 30,
            right: 817,
            bottom: 585,
        };
        unsafe {
            SendMessageW(
                window.handle(),
                WM_DPICHANGED,
                144 | (144 << 16),
                ptr::from_ref(&suggested) as LPARAM,
            )
        };
    }
    let rect = window_rect(&window);
    assert_eq!(
        (rect.left, rect.top, rect.right, rect.bottom),
        (40, 30, 817, 585)
    );
    let resized = Event::Resized {
        size: window.client_size().unwrap(),
        minimized: false,
    };
    let events = &recorder.0;
    assert_eq!(events.first(), Some(&Event::DpiChanged { dpi: 144 }));
    assert!(events.contains(&resized), "{events:?}");
}
```

```rust
#[test]
fn the_title_bar_of_meiga_tells_windows_what_each_of_its_parts_is() {
    let window = Window::create(&WindowOptions {
        title: "meiga",
        title_bar: true,
    })
    .unwrap();
    assert!(window.has_title_bar());
    resize(&window, 800, 600);
    // The test is not aware of the DPI: 96.
    let dpi = window.dpi();
    let band = frame(dpi);
    let side = i32::try_from(band).unwrap();
    assert!(side > 0);
    assert_eq!(window.resize_band(dpi), band);

    // The client area goes up to the top of the window, and the frame of
    // Windows stays on the other sides.
    let rect = window_rect(&window);
    assert_eq!(
        window.client_point(Point::new(rect.left, rect.top)),
        Point::new(-side, 0)
    );
    let size = window.client_size().unwrap();
    assert_eq!(
        (
            i32::try_from(size.width).unwrap() + 2 * side,
            i32::try_from(size.height).unwrap() + side
        ),
        (rect.right - rect.left, rect.bottom - rect.top)
    );

    let mut recorder = Recorder::default();
    let layout = Layout::new(dpi, size.width, 3, band);
    let close = center(layout.caption(CaptionButton::Close));
    let left_frame = Point::new(-side / 2, 100);
    let drag = Point::new(layout.captions().left - 1, side + 5);
    {
        let state = State {
            window: &window,
            handler: RefCell::new(&mut recorder),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(window.handle(), &state);
        window.set_title_bar(TitleBar::new(layout, false));
        let captions = layout.captions();
        let corner = TOP_LEFT_CORNER - side;
        let bottom = i32::try_from(size.height).unwrap();
        for (at, expected) in [
            (center(layout.caption(CaptionButton::Minimize)), HTMINBUTTON),
            (center(layout.caption(CaptionButton::Maximize)), HTMAXBUTTON),
            (close, HTCLOSE),
            (center(layout.tab(0)), HTCLIENT),
            (drag, HTCAPTION),
            (Point::new(captions.left - 1, 0), HTTOP),
            (Point::new(corner, 0), HTTOP),
            (Point::new(corner - 1, 0), HTTOPLEFT),
            (left_frame, HTLEFT),
            (Point::new(100, bottom + side / 2), HTBOTTOM),
        ] {
            let hit = send(&window, WM_NCHITTEST, 0, at);
            assert_eq!(hit, expected as LRESULT, "{at:?}");
        }

        // The handler draws the buttons of the window, and gets their
        // clicks.
        send(&window, WM_NCLBUTTONDOWN, HTCLOSE, close);
        send(&window, WM_NCLBUTTONUP, HTCLOSE, close);
        // The frame, which resizes the window, is not of the handler.
        window.track_mouse_leave();
        send(&window, WM_NCMOUSEMOVE, HTLEFT, left_frame);
        // But it learns first that a button went down on it, or on the
        // room to drag the window, also as a double click.
        send(&window, WM_NCRBUTTONDOWN, HTLEFT, left_frame);
        send(&window, WM_NCMBUTTONDBLCLK, HTCAPTION, drag);
    }
    let modifiers = Modifiers::default();
    assert_eq!(
        recorder.0,
        [
            Event::MouseDown {
                button: Button::Left,
                at: close,
                modifiers,
            },
            Event::MouseUp {
                button: Button::Left,
                at: close,
                modifiers,
            },
            Event::MouseLeft,
            Event::FrameMouseDown,
            Event::FrameMouseDown,
        ]
    );

    // The smallest window has room for the narrowest title bar.
    resize(&window, 100, 10);
    let rect = window_rect(&window);
    let min = min_client(dpi, band);
    assert_eq!(
        (rect.right - rect.left, rect.bottom - rect.top),
        (
            i32::try_from(min.width + 2 * band).unwrap(),
            i32::try_from(min.height + band).unwrap()
        )
    );
}
```

```rust
#[test]
fn without_the_title_bar_of_meiga_the_handler_learns_of_the_buttons_on_the_frame() {
    let window = Window::create(&WindowOptions {
        title: "meiga",
        title_bar: false,
    })
    .unwrap();
    assert!(!window.has_title_bar());
    let mut recorder = Recorder::default();
    {
        let state = State {
            window: &window,
            handler: RefCell::new(&mut recorder),
            failure: RefCell::new(None),
            keyboard: Keyboard::default(),
        };
        let _installed = Installed::new(window.handle(), &state);
        // On the title bar of Windows, above the client area, and on its
        // frame, the buttons that go down reach the handler first, also
        // as a double click; the moves and the buttons that go up do
        // not.
        let title = Point::new(50, -10);
        let left_frame = Point::new(-2, 50);
        send(&window, WM_NCMOUSEMOVE, HTCAPTION, title);
        send(&window, WM_NCMBUTTONDOWN, HTCAPTION, title);
        send(&window, WM_NCLBUTTONUP, HTCAPTION, title);
        send(&window, WM_NCRBUTTONDBLCLK, HTLEFT, left_frame);
    }
    assert_eq!(recorder.0, [Event::FrameMouseDown, Event::FrameMouseDown]);
}
```

| Proba | Que comproba |
|---|---|
| `the_window_closes_only_if_the_handler_says_so` | Desde a subfase 4.5. `WM_CLOSE` pregúntalle ao *handler*, e a xanela só se pecha se di que si; mentres responde, outro `WM_CLOSE` non lle chega, e a xanela queda. Desde `ff7fa7b`, tamén que un *handler* que non responde, co corpo por defecto, deixa que se peche; e, desde `fcec988`, que un *handler* que falla destrúe a xanela, co seu erro; e, desde `1a7d5a5`, que os que responden non deixan ningún. |
| `a_new_scale_reaches_the_handler_before_the_new_size` | Desde a subfase 1.9. Con `WM_DPICHANGED`, a xanela colle o rectángulo que suxire Windows, e o *handler* recibe o DPI novo antes ca o tamaño novo. Desde a 2.9, nunha xanela sen a barra de título de meiga. |
| `the_title_bar_of_meiga_tells_windows_what_each_of_its_parts_is` | Desde a subfase 2.9. Unha xanela coa barra de título de meiga ten a área cliente ata o bordo de arriba, a banda, o que lle di a Windows de cada parte da barra e do marco, os eventos dos botóns da xanela e do marco, e o seu tamaño máis pequeno. Desde a 3.3, tamén que o *handler* sabe dos botóns que baixan no marco e no sitio para arrastrar a xanela, tamén cun dobre clic (`FrameMouseDown`). |
| `without_the_title_bar_of_meiga_the_handler_learns_of_the_buttons_on_the_frame` | Desde a subfase 3.3. Nunha xanela sen a barra de título de meiga, os botóns que baixan na barra de título e no marco de Windows chegan ao *handler* coma `FrameMouseDown`, tamén cun dobre clic; os movementos e os botóns que soben, non. |
| `only_alt_and_the_space_open_the_menu_of_the_window_of_meiga` | Desde a subfase 2.9. `is_alt_space` recoñece `SC_KEYMENU` co espazo, tamén cos catro bits de abaixo, os de Windows, postos; e non `SC_KEYMENU` sen carácter, o de Alt só, nin cunha letra, nin outra orde co espazo ([O menú co teclado](#o-menú-co-teclado-keyboard_menu-screen_point-e-is_alt_space)). |
| `waitable_timers_count_in_hundreds_of_nanoseconds_from_now` | 33 334 µs son -333 340 unidades de 100 ns; 150 ns redondean a -2; e cero dá -1. |
| `window_timers_round_up_within_their_limits` | 33 334 µs son 34 ms; 2 ms suben ao mínimo de 10; e o máximo de `Duration` queda no máximo de `SetTimer`. |

Desde a subfase 1.9, unha das probas crea unha xanela de verdade, para comprobar a orde dos eventos dun cambio de escala ([`window_proc`](#window_proc)); e desde a 2.9, outra, para comprobar a barra de título de meiga ([ADR 0027](../adr/0027-a-barra-de-tabs-coma-barra-de-titulo.md)); e desde a 3.3, unha terceira, sen esa barra, para os botóns que baixan na barra de título e no marco de Windows ([ADR 0031](../adr/0031-o-nome-das-tabs.md), decisión 5); e desde a 4.5, unha cuarta, para `WM_CLOSE` ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 8):

- **O módulo das probas** importa `HDC`, para a firma de `paint`, e o que só usan as probas: `SendMessageW`; e, desde a 2.9, as respostas de `WM_NCHITTEST` do marco que mira a proba nova (`HTLEFT` e `HTBOTTOM`), as mensaxes do botón esquerdo no marco, e `CaptionButton` e `Layout`, de `meiga-core`, coas que fai unha barra de tabs. Desde a 3.3, das mensaxes do marco só importa `WM_NCLBUTTONUP`, o botón esquerdo que sobe: as dos botóns que baixan (`WM_NCLBUTTONDOWN`…) xa as importa o arquivo para o *window procedure*, coma `WM_NCMOUSEMOVE`. `GetWindowRect` xa non: desde a 2.9 úsao tamén `hit_test`; nin `ClientToScreen`, que usa tamén `screen_point`. `use super::*` trae o resto do arquivo, tamén o privado, coma `State`, `Installed`, `frame` e `TOP_LEFT_CORNER`, e o que importa, coma `GetWindowRect` e `ClientToScreen`, e desde a 4.5 `WM_CLOSE` e `IsWindow`, que xa usaban `close` e o `Drop` de `Window`: un módulo ve os elementos privados dos módulos que o conteñen.
- **`Recorder`** é o *handler* da proba: garda os eventos que lle chegan, na orde na que chegan, e non pinta nada. `#[derive(Default)]` dálle un vector baleiro. Desde a 4.5, **`Closer`** é o da proba do peche, coma din os comentarios: non fai nada cos eventos nin pinta, e responde se a xanela se pecha, `answer`, e conta as veces que se lle pregunta, `asked`. Mentres responde, envíalle á xanela outro `WM_CLOSE`, coma o usuario cunha caixa de mensaxe aberta, e garda se a xanela segue despois del (`IsWindow`), `stayed`. Desde `fcec988`, pode tamén fallar en vez de responder, cun erro, «no answer» (`fails`), coma di o seu comentario. **`ask_to_close`** instala o estado cun *handler*, coma fan as outras probas co `Recorder`, e envíalle `WM_CLOSE` á xanela; desde `ff7fa7b`, calquera *handler* (`&mut dyn Handler`), e non só un `Closer`, para probar tamén o `Recorder`, que non responde. Desde `fcec988`, devolve o erro do *handler*, se fallou, coma di agora o seu comentario: o que gardou o estado (`failure`), que `RefCell::take` quita e deixa `None`.
- **As funcións das probas**, desde a 2.9: `window_rect`, o rectángulo da xanela enteira, co marco, en coordenadas da pantalla; `resize`, que lle pide un tamaño á xanela, sen movela, e que Windows axusta ao máis pequeno que permite `WM_GETMINMAXINFO`; `send`, que lle envía á xanela unha mensaxe do rato no marco, coa resposta de `WM_NCHITTEST` no `wParam`, e co punto, que se dá na área cliente, pasado á pantalla (`ClientToScreen`) e metido no `lParam` en dúas palabras con signo, coma o envía Windows; e `center`, o centro dun rectángulo, para apuntar a unha parte da barra.
- **Sen `run`.** As probas que crean a xanela, que queda oculta, instalan elas mesmas o estado co `Recorder`, ou, desde a 4.5, co `Closer`, como fai [`run`](#windowrun), pero sen bucle de mensaxes. `SendMessageW`, desde o fío da xanela, chama directamente ao *window procedure*, e non volta ata que este remata; as mensaxes que publica Windows quedan na cola, e ninguén as trata. A primeira envía `WM_DPICHANGED` con 144 DPI, o 150 %, no horizontal e no vertical (`144 | (144 << 16)`), e coa dirección do rectángulo suxerido no `lParam`: o rectángulo vive ata despois da chamada.
- **O bloque entre chaves** destrúe `_installed` e `state` antes de mirar os eventos: a xanela deixa de gardar o punteiro ao estado, e `state` solta o `recorder`, que tiña prestado (`&mut`) e que Rust non deixa ler mentres tanto.
- **O que comproba a primeira:** que a xanela colleu o rectángulo suxerido (`window_rect`); que o primeiro evento é `DpiChanged { dpi: 144 }`; e que despois chega un `Resized` co tamaño da área cliente, que se le con `client_size` porque depende dos bordos que lle pon Windows á xanela, sen minimizar.
- **Falla coa orde ao revés.** Comprobouse cambiando a orde en `window_proc`, primeiro `SetWindowPos` e despois o evento: o primeiro evento é entón o `Resized`, e a proba falla.
- **Varias xanelas.** Cargo compila as probas unitarias dun crate nun só programa, que as corre en varios fíos. Ata a 2.8, só unha proba podía crear unha xanela: unha clase só se pode rexistrar unha vez por proceso, e unha segunda xanela fallaría en `RegisterClassExW`. Desde a 2.9, `create` toma a clase xa rexistrada por boa ([`create`](#windowcreate)), coma di o comentario: cada proba crea a súa xanela, no seu fío, e as que chegan despois da primeira usan a súa clase. Ata a 3.2 eran dúas, desde a 3.3, tres, e desde a 4.5, catro.
- **A única comprobación automática da orde.** As comprobacións de `tools/` publican as mensaxes das teclas e do rato na xanela de meiga desde outro programa, pero `WM_DPICHANGED` leva un punteiro, e non se pode publicar. O resto dun cambio de escala, a fonte, a barra e o cursor novos e a grella coas súas celas, compróbase a man ([Tecnoloxías › A escala cambia](../tecnoloxias.md#50-a-escala-cambia-wm_dpichanged)).

A proba da barra de título de meiga, `the_title_bar_of_meiga_tells_windows_what_each_of_its_parts_is`, crea unha xanela coa barra (`title_bar: true`), e mira:

- **Que a ten** (`has_title_bar`), e que a banda mide coma o marco de Windows (`resize_band` e `frame`). O programa das probas non declara que sabe do DPI, coma di o comentario, e a xanela ten 96: o marco son 8 píxeles.
- **A área cliente.** A esquina de arriba á esquerda da xanela está, desde a área cliente, á esquerda o grosor do marco, e á mesma altura: `WM_NCCALCSIZE` levou a área cliente ata o bordo de arriba, e deixou o marco no lado ([`WM_NCCALCSIZE`](#wm_nccalcsize-a-área-cliente-ata-o-bordo-de-arriba)). E a xanela mide o que a área cliente, máis o marco nos dous lados e embaixo, e nada arriba.
- **Que é cada parte para Windows.** Coa barra dunha barra de tabs de tres tabs, que lle dá a proba coma faría o *handler* (`set_title_bar`), envíalle `WM_NCHITTEST` en dez puntos, e mira as respostas: os tres botóns da xanela; a área cliente nunha tab; a barra de título (`HTCAPTION`) xusto á esquerda dos botóns, por debaixo da banda, no punto que se chama `drag` desde a 3.3, o sitio para arrastrar a xanela; a banda (`HTTOP`) no mesmo sitio, arriba de todo, e no primeiro píxel que xa non é a esquina, `TOP_LEFT_CORNER` píxeles á dereita do lado da xanela; a esquina (`HTTOPLEFT`) no píxel anterior; e o marco da esquerda (`HTLEFT`) e o de abaixo (`HTBOTTOM`), que dá `DefWindowProcW` ([`WM_NCHITTEST`](#wm_nchittest-e-hit_test-que-é-cada-parte-para-windows)). `{at:?}` di na mensaxe da aserción o punto que falla.
- **Os eventos do rato no marco.** Preme e solta o botón esquerdo no botón de pechar, coma o envía Windows (`WM_NCLBUTTONDOWN` e `WM_NCLBUTTONUP` con `HTCLOSE`): o *handler* recibe `MouseDown` e `MouseUp` no centro do botón, en coordenadas da área cliente ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)). Despois pide o aviso da saída (`track_mouse_leave`) e move o punteiro ao marco da esquerda: o *handler* recibe `MouseLeft`, porque o marco, que redimensiona a xanela, non é del. O aviso que Windows publica no momento, porque o punteiro do sistema está noutro sitio, queda na cola: o `MouseLeft` vén do movemento. Desde a 3.3, o botón dereito baixa nese marco, e o do medio fai un dobre clic no sitio para arrastrar a xanela (`drag`): o *handler* recibe dous `FrameMouseDown`, porque, coma di o comentario, sabe antes dos botóns que baixan alí, tamén co dobre clic. Con eses botóns, `DefWindowProcW`, que recibe despois as dúas mensaxes, non fai nada alí: co esquerdo, Windows empezaría a redimensionar a xanela nun bucle modal, ou maximizaríaa co dobre clic. Ningún dos `WM_NCHITTEST` deu un evento. Os eventos levan `Modifiers::default()`, ningunha tecla: a proba supón que ninguén ten premida Maiús, Alt nin Ctrl mentres corre, porque a xanela as pregunta a Windows.
- **A xanela máis pequena.** Pide unha xanela de 100 × 10 píxeles, e Windows dálle a máis pequena que permite `WM_GETMINMAXINFO`: a área cliente máis pequena da barra (`min_client`), máis o marco nos dous lados e embaixo ([`WM_GETMINMAXINFO`](#wm_getminmaxinfo-a-xanela-máis-pequena)). Xa sen o estado instalado: esa rama do *window procedure* non o necesita.

As copias rotas de `window.rs` que fallan esta proba: unha sen banda, na aserción de `resize_band`; unha na que `WM_NCCALCSIZE` non volta poñer o bordo de arriba, na da esquina da xanela; unha que non lle resta o marco da esquerda á esquina, outra que non deixa as respostas do marco que dá `DefWindowProcW`, e outra na que o botón de maximizar é a barra de título (`HTCAPTION`), nas de `WM_NCHITTEST`; e unha sen `WM_GETMINMAXINFO`, outra que non lle suma o marco ao ancho e outra que non llo suma ao alto, na do tamaño máis pequeno; e, desde a 3.3, unha sen o brazo de `FrameMouseDown` en `nonclient_mouse`, na dos eventos. Non comproba a xanela maximizada, o botón dereito que sobe nas partes libres da barra, que abre o menú da xanela nun bucle modal, nin o punteiro: diso encárgase `check-titlebar.ps1` ([Código › ferramentas › `check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1)). Tampouco que Windows recibe despois os botóns que baixan fóra dos botóns da xanela: unha copia que non llos deixa pasa a proba, e falla `check-titlebar.ps1` ([`nonclient_mouse`](#o-rato-no-marco-nonclient_mouse)).

A proba da xanela sen a barra de título de meiga, `without_the_title_bar_of_meiga_the_handler_learns_of_the_buttons_on_the_frame`, desde a subfase 3.3, crea unha xanela coa barra de título de Windows (`title_bar: false`), que non ten a de meiga (`has_title_bar`), e envíalle, con `send`, catro mensaxes do rato no marco: un movemento e o botón do medio que baixa na barra de título de Windows (`HTCAPTION`), en `title`, 10 píxeles por riba da área cliente; o botón esquerdo que sobe alí; e un dobre clic do botón dereito no marco da esquerda (`HTLEFT`), en `left_frame`. O *handler* recibe só dous `FrameMouseDown`, coma di o comentario: o do botón que baixa e o do dobre clic, e nada cos movementos nin cos botóns que soben ([`window_proc`](#window_proc)). Coma na proba da barra de título de meiga, con eses botóns `DefWindowProcW`, que recibe despois as mensaxes, non fai nada alí. Unha copia sen a rama nova do *window procedure*, ou na que esta colle tamén os movementos ou os botóns que soben, falla a aserción; unha que dá o evento pero non lle deixa a mensaxe a Windows pásaa, e tampouco a mira ningunha comprobación de `tools/`, porque todas usan a barra de título de meiga.

A proba do peche, `the_window_closes_only_if_the_handler_says_so`, desde a subfase 4.5, crea unha xanela sen a barra de título de meiga (`create`), e envíalle `WM_CLOSE` dúas veces, con `ask_to_close`, e despois outras dúas xanelas, unha vez cada unha ([`close_requested`](#state-e-installed-o-handler-dentro-do-window-procedure)). Na primeira, o `Closer` responde que non: só se lle preguntou unha vez, porque o `WM_CLOSE` que envía mentres responde non lle chega, coma di o comentario, e a xanela quedou despois del (`stayed`) e despois da resposta (`exists`). Na segunda, responde que si: o de dentro tampouco lle chega, e a xanela queda mentres responde, pero despois `DefWindowProcW` destrúea. E, desde `ff7fa7b`, coma di o outro comentario, unha segunda xanela recibe `WM_CLOSE` cun `Recorder`, que non implementa `close_requested`: o corpo por defecto de [`Handler`](#handler) di que si, e a xanela péchase. E, desde `fcec988`, coma di o último comentario, unha terceira xanela recibe `WM_CLOSE` cun `Closer` que falla: a xanela destrúese, e `ask_to_close` devolve o seu erro, «no answer». `..Closer::default()` pon o resto dos campos aos seus valores por defecto, e `map` e `as_deref` fan do erro un `Option<&str>`, para comparalo co texto. Chegou cando a cobertura coas comprobacións con xanela mostrou que ningunha proba corría ese camiño de `State::close_requested`, coma di a mensaxe do seu *commit*. `create` e `exists`, que recibe a xanela, son *closures*, para as tres xanelas; a segunda e a terceira, co mesmo nome, `window`, tapan a anterior, que xa se destruíu e cuxo `Drop` non fai nada. Así comproba as respostas de `close_requested` que dependen do *handler*: non con el ocupado, a súa resposta cando non, a súa resposta cando si, a do corpo por defecto e, desde `fcec988`, un erro. Desde `1a7d5a5`, mira tamén que as tres primeiras chamadas non deixan ningún erro (`is_none`): unha resposta que fose por `check`, coma un erro, destruiría igual a xanela na segunda e na terceira, e a proba non o vería. Non comproba o `WM_CLOSE` que publica `close`, que trata o bucle de mensaxes: compróbano en meiga [`check-state.ps1`](ferramentas.md#toolscheck-stateps1), que pecha a xanela de meiga con `WM_CLOSE`, e as outras comprobacións que a pechan cos seus botóns e atallos.

A de Alt+Espazo, `only_alt_and_the_space_open_the_menu_of_the_window_of_meiga`, fállana dúas copias de `is_alt_space`: unha que acepta con `SC_KEYMENU` calquera carácter, e non só o espazo, na aserción da letra; e outra que non quita os catro bits de abaixo, os de Windows, na do espazo con eles postos.

O resto deste arquivo necesita a xanela de meiga funcionando, co seu bucle de mensaxes. Compróbano `tools/check-window.ps1` e `tools/check-present.ps1` co `meiga.exe` de *release* (ver [Código › ferramentas](ferramentas.md#toolscheck-presentps1)). Desde a subfase 1.6, [`check-window.ps1`](ferramentas.md#toolscheck-windowps1) comproba tamén que o título da xanela pasa a ser o que pon `cmd` no terminal, o que proba o `Waker` e `set_title`; e `check-present.ps1` cambia a pantalla escribindo no terminal, así que eses cambios chegan á xanela cun `Wake`. `caret_settings` depende da configuración de cada Windows, e non ten probas eiquí: as decisións que se toman cos seus valores próbanse no programa, con axustes escritos a man ([Código › meiga](meiga.md#cratesmeigasrcviewrs)). Desde a 1.7, [`check-keyboard.ps1`](ferramentas.md#toolscheck-keyboardps1) publica as mensaxes das teclas na xanela, e comproba que as do teclado chegan ao *handler* e, a través del, ao programa do terminal. Desde a 1.8, [`check-mouse.ps1`](ferramentas.md#toolscheck-mouseps1) publica tamén as do rato, algunhas coa caixa de [`confirm`](#windowconfirm) aberta, e comproba o que len os programas do terminal e o que queda no portapapeis: os clics, os movementos, os arrastres e a roda, cun punto da pantalla que ten que chegar á cela debaixo del; a captura que se perde, por outra xanela ou pola caixa; as liñas por parte da roda, as das preferencias do rato; e o primeiro plano: se a xanela o está, un programa pode copiar ao portapapeis, e se non, non. `mouse_settings`, coma `caret_settings`, depende da configuración de cada Windows, e non ten probas eiquí. Desde a 1.9, [`check-resize.ps1`](ferramentas.md#toolscheck-resizeps1) cambia o tamaño da xanela e comproba que o programa do terminal recibe a grella que a enche, sen a franxa da barra de desprazamento, e que a pantalla de meiga ten as mesmas filas ca a consola do ConPTY, o que proba `Resized` e o cambio de tamaño da pseudoconsola, tamén cando o tamaño cambia coa caixa de [`confirm`](#windowconfirm) aberta; e despois, que a roda, as teclas e a barra de desprazamento moven a vista do historial, e que o zoom cambia a grella. A saída do punteiro ([`track_mouse_leave`](#windowtrack_mouse_leave)), cando o punteiro do sistema sae de verdade, compróbase a man, coma o resto do cambio de escala. Desde a 2.2, `tools/check-tabs.ps1` abre, mostra e pecha tabs cos seus atallos, e comproba que a saída dunha tab que non se ve non debuxa nada, para o que cada aviso ten que levar o número da súa tab, e que pechar a última tab pecha a xanela e meiga remata co código 0, o que proba [`close`](#windowclose). Desde a 2.5, [`check-profiles.ps1`](ferramentas.md#toolscheck-profilesps1) comproba [`Shown`](#event-e-mousebutton) e [`alert`](#windowalert): cun `config.toml` con erros, cando a xanela xa está na pantalla e pintada, aparece unha caixa de mensaxe diante dela, coa xanela como dona, co título «meiga» e un só botón, mentres o programa da primeira tab xa corre; e, ao pecharse a caixa, a xanela pinta todo outra vez. Desde a 2.9, [`check-titlebar.ps1`](ferramentas.md#toolscheck-titlebarps1) comproba a barra de título de meiga en catorce pasos: que a área cliente chega ata o bordo de arriba (paso 1); o que é cada parte da xanela para Windows, restaurada (2) e maximizada (7); que o punteiro nun botón da xanela debuxa só ese botón, cando chega e cando sae, porque, co punteiro do sistema noutro sitio, Windows avisa no momento de que saíu (3); o menú da xanela, restaurada (4), maximizada (5) e con Alt+Espazo (6); os botóns de maximizar e de restaurar (7 e 8); o dobre clic nas partes libres da barra (9); as partes libres cun menú de meiga aberto (10); a xanela máis pequena (11); o foco (12); e os botóns de minimizar (13) e de pechar (14). Con cada parte de `window.rs`, máis arriba, van as copias rotas que falla cada paso. Desde a 3.3, [`check-rename.ps1`](ferramentas.md#toolscheck-renameps1) comproba coa xanela [`FrameMouseDown`](#event-e-mousebutton), mentres se edita o nome dunha tab: un dobre clic no sitio para arrastrar a xanela garda o nome, e despois Windows maximiza a xanela, e outro restáuraa; o botón dereito na banda tamén garda o nome (paso 7); e un clic nunha tab, o botón dereito na banda e outro clic na tab non son un dobre clic (paso 8). E [`check-menu.ps1`](ferramentas.md#toolscheck-menups1) comproba que o botón dereito na banda pecha o menú da tab (paso 8). Desde a 4.5, [`check-state.ps1`](ferramentas.md#toolscheck-stateps1) comproba `close_requested` co `meiga.exe` de *release*: un `WM_CLOSE` mentres unha tab oculta ten unha orde en marcha abre a caixa de meiga, que ten a xanela coma dona; con Cancel, a xanela queda, coas súas tabs, e con OK, péchase; e o fin do programa da última tab pecha a xanela sen preguntar (pasos 6 e 7).

## `crates/meiga-win/src/clipboard.rs`

Desde a subfase 1.8. O **portapapeis** de Windows, con texto: `read_text` le o que ten, e `write_text` pon un texto novo ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md), [Tecnoloxías › O portapapeis de Windows](../tecnoloxias.md#46-o-portapapeis-de-windows)). O programa úsaas para copiar a selección, para pegar e para o texto que copia un programa da sesión con OSC 52 ([Código › meiga › `clipboard.rs`](meiga.md#cratesmeigasrcclipboardrs), [Arquitectura › O rato, a selección e o portapapeis](../arquitectura.md#o-rato-a-selección-e-o-portapapeis)). Desde a subfase 3.2, úsaas tamén o exemplo [`field`](#cratesmeiga-winexamplesfieldrs), cunha xanela que nunca mostra. As dúas reciben a [`Window`](#windowoptions-e-window), porque o portapapeis ábrese para unha xanela, e só se poden chamar desde o fío dela: unha referencia a unha `Window` non pode ir a outro fío. Os fragmentos de código levan os comentarios `// SAFETY:`, coma os do [teclado](#cratesmeiga-winsrckeyboardrs): explican de quen é a memoria en cada momento.

### `CF_UNICODETEXT` e `RETRIES`

```rust
/// The format of text in UTF-16 (`CF_UNICODETEXT`). It is in the
/// `Win32_System_Ole` feature of `windows-sys`, which would bring
/// thousands of declarations for this one constant.
const CF_UNICODETEXT: u32 = 13;

/// How long to wait before trying again to open the clipboard, while
/// another program has it open: 150 ms at most, as Windows Terminal.
const RETRIES: [Duration; 4] = [
    Duration::from_millis(10),
    Duration::from_millis(20),
    Duration::from_millis(40),
    Duration::from_millis(80),
];
```

- **`CF_UNICODETEXT`**, o formato número 13, é o texto en UTF-16. O portapapeis garda cada dato en varios formatos, e Windows converte este nos antigos (`CF_TEXT` e `CF_OEMTEXT`) para os programas que os piden. Coma os bits do rato en [`event.rs`](#decode), defínese eiquí, e non coa súa *feature*. En `windows-sys` é un `u16`, e as funcións do portapapeis reciben un `u32`: a constante xa é dese tipo.
- **`RETRIES`**: canto esperar antes de cada novo intento de abrir o portapapeis, mentres outro programa o ten aberto: 10, 20, 40 e 80 ms. Son cinco intentos e, como moito, 150 ms de espera, coma no Windows Terminal. Outros programas ábreno un intre despois de cada cambio, coma o historial do portapapeis (Win + V), e pode coincidir cun copiar ou un pegar de meiga. Se segue aberto despois do último intento, a función devolve o erro de `OpenClipboard`, e o programa non copia nin pega, sen avisar ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md), decisión 14).

### `read_text`

```rust
pub fn read_text(window: &Window) -> Result<Option<String>, Error> {
    let _open = Open::new(window)?;
    // SAFETY: the clipboard is open. The data belongs to it, and stays
    // valid while it is open.
    let data = unsafe { GetClipboardData(CF_UNICODETEXT) };
    if data.is_null() {
        return Ok(None);
    }
    // SAFETY: the data of CF_UNICODETEXT is global memory.
    let units = unsafe { GlobalLock(data) }.cast::<u16>();
    if units.is_null() {
        return Err(Error::last("GlobalLock"));
    }
    // SAFETY: the memory is locked, and has GlobalSize bytes, which are
    // read as UTF-16 code units: any value is one. Global memory is
    // aligned to 8 bytes at least.
    let all = unsafe { std::slice::from_raw_parts(units, GlobalSize(data) / 2) };
    // The text ends at the first NUL: the memory can be bigger.
    let end = all.iter().position(|&unit| unit == 0).unwrap_or(all.len());
    let text = String::from_utf16_lossy(&all[..end]);
    // SAFETY: it unlocks the lock above. `all` is not used after it.
    unsafe { GlobalUnlock(data) };
    Ok(Some(text))
}
```

Paso a paso:

1. **Abrir o portapapeis.** [`Open`](#open-e-global) ábreo, e péchao ao final da función, cando se destrúe `_open`: tamén se volta antes cun erro.
2. **O dato.** `GetClipboardData(CF_UNICODETEXT)` dá o *handle* da memoria do texto, que segue sendo do portapapeis: meiga non a libera, e só vale mentres o portapapeis está aberto. Se un programa copiou o texto noutro formato, coma `CF_TEXT`, Windows convérteo. Se non hai texto, por exemplo cunha imaxe, dá nulo, e a función devolve `Ok(None)`.
3. **Ler a memoria.** É unha memoria global móbil (`GMEM_MOVEABLE`), que non ten unha dirección fixa: `GlobalLock` dá a súa dirección, e mentres está bloqueada, Windows non a move. `cast::<u16>()` converte o punteiro sen tipo nun punteiro a unidades UTF-16.
4. **O texto.** `GlobalSize` dá o tamaño da memoria en bytes, que pode ser maior ca o texto: o texto remata no primeiro NUL, que busca `position`, ou, se non o hai, ao final da memoria. `from_raw_parts` crea un *slice* de Rust sobre esa memoria, sen copiala. O comentario `// SAFETY:` explica por que se pode: as unidades UTF-16 teñen que estar aliñadas a 2 bytes, e a memoria global estao polo menos a 8; e calquera valor é unha unidade, así que ler bytes que non son texto non é un erro de memoria. `String::from_utf16_lossy` copia as unidades nun texto de Rust, en UTF-8, e cambia as que non forman un carácter, coma a metade dun par sen a outra, por `U+FFFD` (�).
5. **Desbloquear** con `GlobalUnlock`, despois de copiar o texto e antes de que `_open` peche o portapapeis.

- **Tres resultados:** o texto; `None`, se o portapapeis non ten texto; ou un erro, por exemplo se outro programa o ten aberto. O programa trata o erro coma un portapapeis sen texto.
- O texto vén coma o garda Windows, con CR LF ao final das liñas: ao pegar, o filtro converte cada fin de liña nun CR ([Tecnoloxías › Pegar no terminal](../tecnoloxias.md#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste), [Código › meiga-core › `paste.rs`](meiga-core.md#cratesmeiga-coresrcpasters)).
- `GetClipboardData` devolve un `HANDLE`, e `GlobalLock` recibe un `HGLOBAL`: en `windows-sys` son o mesmo tipo, un punteiro sen tipo.

### `write_text` e `units`

```rust
pub fn write_text(window: &Window, text: &str) -> Result<(), Error> {
    let units = units(text);
    // SAFETY: GlobalAlloc has no preconditions. It returns null on failure.
    let memory = Global(unsafe { GlobalAlloc(GMEM_MOVEABLE, units.len() * 2) });
    if memory.0.is_null() {
        return Err(Error::last("GlobalAlloc"));
    }
    // SAFETY: the memory was just allocated.
    let data = unsafe { GlobalLock(memory.0) }.cast::<u16>();
    if data.is_null() {
        return Err(Error::last("GlobalLock"));
    }
    // SAFETY: the memory has room for all the units, and does not overlap
    // the vector. Then it unlocks the lock above.
    unsafe {
        ptr::copy_nonoverlapping(units.as_ptr(), data, units.len());
        GlobalUnlock(memory.0);
    }
    let _open = Open::new(window)?;
    // SAFETY: the clipboard is open, by the window, which owns it after
    // emptying it: SetClipboardData fails if nobody owns it.
    if unsafe { EmptyClipboard() } == 0 {
        return Err(Error::last("EmptyClipboard"));
    }
    // SAFETY: the clipboard is open and empty, and the memory is unlocked
    // global memory with the text and its NUL.
    if unsafe { SetClipboardData(CF_UNICODETEXT, memory.0) }.is_null() {
        return Err(Error::last("SetClipboardData"));
    }
    // The memory belongs to the clipboard now.
    std::mem::forget(memory);
    Ok(())
}
```

Paso a paso:

1. **O texto en UTF-16**, coma o garda o portapapeis: `units`, máis abaixo.
2. **A memoria global.** `GlobalAlloc` reserva `units.len() * 2` bytes, móbiles (`GMEM_MOVEABLE`), coma os quere o portapapeis. Vai nun [`Global`](#open-e-global), que a libera se a función volta antes cun erro.
3. **Copiar o texto.** `GlobalLock` dá a dirección da memoria; `ptr::copy_nonoverlapping`, o `memcpy` de C, copia nela as unidades; e `GlobalUnlock` desbloquéaa, porque o portapapeis recíbea desbloqueada.
4. **Abrir e baleirar o portapapeis.** A memoria prepárase antes de abrilo, para telo aberto o menos posíbel: outros programas poden estar esperando por el. `EmptyClipboard` borra o que tiña e fai a xanela a súa dona: sen dona, `SetClipboardData` fallaría.
5. **Poñer o texto.** `SetClipboardData` dálle a memoria ao portapapeis, que desde ese momento é súa: `mem::forget` esquece o `Global` sen destruílo, para que non a libere. Se `SetClipboardData` falla, a memoria segue sendo de meiga, e o `Global` libéraa ao saír.
6. **Pechar.** `_open` pecha o portapapeis ao final da función.

```rust
fn units(text: &str) -> Vec<u16> {
    let mut units = Vec::with_capacity(text.len() + 1);
    let mut after_cr = false;
    for unit in text.encode_utf16() {
        if unit == u16::from(b'\n') && !after_cr {
            units.push(u16::from(b'\r'));
        }
        after_cr = unit == u16::from(b'\r');
        units.push(unit);
    }
    units.push(0);
    units
}
```

- **CR LF.** O programa copia a selección con LF ao final das filas ([ADR 0015](../adr/0015-o-rato-a-seleccion-e-o-portapapeis.md), decisión 3), e Windows espera CR LF: `units` pon un CR antes de cada LF que non o leva xa. `after_cr` lembra se a unidade anterior era un CR, para non duplicalo nun CR LF.
- **O NUL do final** marca onde remata o texto.
- **A capacidade.** Un texto de *n* bytes en UTF-8 ten como moito *n* unidades UTF-16, así que `with_capacity(text.len() + 1)` reserva sitio para todas e para o NUL: só os CR que se engaden poden facer medrar o vector.
- `u16::from(b'\n')` é o LF, 10, coma unidade UTF-16: os caracteres ASCII teñen o mesmo número nos dous.

### `Open` e `Global`

```rust
struct Open;

impl Open {
    fn new(window: &Window) -> Result<Self, Error> {
        let mut retries = RETRIES.iter();
        loop {
            // SAFETY: the window is of this thread, and stays while the
            // clipboard is open.
            if unsafe { OpenClipboard(window.handle()) } != 0 {
                return Ok(Self);
            }
            match retries.next() {
                Some(&delay) => thread::sleep(delay),
                None => return Err(Error::last("OpenClipboard")),
            }
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: the clipboard was opened by this thread in `new`.
        unsafe { CloseClipboard() };
    }
}

struct Global(HGLOBAL);

impl Drop for Global {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the memory was allocated with GlobalAlloc, and nobody
            // else owns it.
            unsafe { GlobalFree(self.0) };
        }
    }
}
```

- **`Open`** é o portapapeis aberto: outro *guard*, coma [`Installed`](#state-e-installed-o-handler-dentro-do-window-procedure). Non ten campos, só o seu `Drop`, que pecha o portapapeis con `CloseClipboard` cando se destrúe, tamén se a función que o abriu volta antes cun erro.
- **Os intentos.** `OpenClipboard` abre o portapapeis para a xanela (`window.handle()`, o seu `HWND`), ou falla se outro programa o ten aberto. Entón o fío dorme o seguinte tempo de `RETRIES` e téntao outra vez. `retries` é un iterador sobre o *array*: `next()` dá o seguinte tempo, ou `None` cando se acaban, e entón a función devolve o erro do último intento.
- **Durmir no fío da interface.** Mentres espera, a xanela non trata as súas mensaxes; pero son como moito 150 ms, e só cando outro programa ten o portapapeis aberto.
- **`Global`** é unha memoria global, que se libera con `GlobalFree` cando se destrúe, se non é nula. Así, `write_text` non a perde en ningún dos seus erros e, cando a memoria pasa a ser do portapapeis, `mem::forget` evita liberala.
- `HGLOBAL` e `GlobalFree` están en `Win32_Foundation`, e o resto da memoria global, en `Win32_System_Memory` (ver [`Cargo.toml`](#cratesmeiga-wincargotoml)).

**Proba.** `lines_end_with_cr_lf_and_the_text_with_nul`: `units` converte `un\ndous\r\ntrés €\n😀` en `un\r\ndous\r\ntrés €\r\n😀` cun NUL ao final: os LF sós levan un CR antes, o CR LF queda igual, e o é, o € e o 😀, que ocupa dúas unidades, pasan tal cal. Un texto baleiro é só o NUL. O resto do módulo necesita o portapapeis de verdade: compróbao [`check-mouse.ps1`](ferramentas.md#toolscheck-mouseps1), que mira o que copia meiga no portapapeis, e pega o que pon nel; e, desde a 3.2, pódese probar a man co exemplo [`field`](#cratesmeiga-winexamplesfieldrs).

## `crates/meiga-win/src/conpty.rs`

Desde a subfase 1.4. As **sesións**: un programa, normalmente unha shell, que corre nunha pseudoconsola e fala con meiga por dúas tubaxes ([Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows)). meiga le da tubaxe de saída o que mostra o programa, texto UTF-8 con secuencias VT, e escribe na tubaxe de entrada as respostas ás preguntas que fai o programa e, desde a subfase 1.7, as teclas. Desde a 1.9, o tamaño da pseudoconsola cambia co da grella do terminal ([Tecnoloxías › Cambiar o tamaño do ConPTY](../tecnoloxias.md#48-cambiar-o-tamaño-do-conpty-o-seu-reflow-e-a-pregunta-polo-cursor)). Cada sesión ten dous fíos, que dormen mentres non hai nada que facer ([ADR 0005](../adr/0005-fios-e-fotogramas.md)), e pódese pechar en calquera momento sen esperar. Desde a subfase 2.2, a prioridade do fío lector pódese baixar e voltar subir mentres a sesión corre: meiga báixaa mentres non se ve a tab da sesión, agás os momentos nos que a xanela ten o *lock* do seu terminal ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md), [Tecnoloxías › A prioridade dos fíos](../tecnoloxias.md#54-a-prioridade-dos-fíos-setthreadpriority)). Desde a subfase 2.5, a sesión recibe nun [`Command`](#command), ademais da liña de comandos do programa, o cartafol onde empeza e o seu contorno, que meiga fai para os programas das súas tabs ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisións 9 e 10). O programa, e os que este arranque, corren nun *job* da sesión, para poder rematalos todos se a sesión se bloquea ao pechala ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)). Desde o mantemento M2, o fío escritor ve rematar cada un dos programas que tiña a sesión ao pechala, e unha sesión bloqueada remata 10 s despois do último deles ([`wait_for_end`](#a-espera-do-fin-wait_for_end)); e, coma di o comentario do módulo, un proceso que sae mentres pecha sesións remata con el os seus fíos escritores: [`wait_for_closed_sessions`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions) agarda por eles antes ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), [Tecnoloxías › O fin dun proceso e dos seus fíos](../tecnoloxias.md#61-o-fin-dun-proceso-e-dos-seus-fíos)). Tamén desde o M2, co ConPTY de Windows, o escritor pecha a pseudoconsola nun fío propio, curto, que ata a 4.5 non agardaba ninguén, e desde a 4.5 agarda o escritor ao final, un segundo como moito: antes de Windows 11 24H2, ese peche agarda a que remate o ConPTY, e nunha sesión bloqueada o escritor quedaría nel para sempre ([`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Desde o mantemento M3, o fío escritor crea tamén a pseudoconsola e o programa nela, coma di o comentario do módulo, para que o fío que abre unha sesión, en meiga o da xanela, nunca agarde a que Windows cree os seus procesos: `spawn` volta no momento, coa sesión, e mentres tanto a sesión garda a entrada e o tamaño, e o fío lector xa está ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), [Tecnoloxías › Crear os procesos fóra do fío da interface](../tecnoloxias.md#63-crear-os-procesos-fóra-do-fío-da-interface)). Un programa que non arranca dío o lector, cun método novo do `Output`, [`failed`](#output). E, cando se pecha unha sesión cuxo programa aínda non se conectou á pseudoconsola, o escritor agarda a que se conecte, como moito 1 s, e entón remata os seus programas, en vez de pechala: o ConPTY perde un peche que chega mentres se lle conecta o primeiro programa, tamén xusto despois de escribir a conexión ([`wait_until_connected`](#shared-state-e-pseudoconsole)). E o comentario do módulo di desde o M3 que un proceso que sae mentres abre sesións, e non só mentres as pecha, remata con el os seus escritores, e que `wait_for_closed_sessions` agarda tamén por eles. Desde a 4.5, o `Command` pode levar un cartafol preferido, onde arranca o programa se pode: o escritor téntao primeiro, e, se o programa non arranca nel, arráncao no cartafol do `Command`, e, se tampouco arranca alí, o lector dillo ao `Output` antes do fallo, cun método novo, [`fell_back`](#output) ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 1). E o escritor agarda, ao rematar, a que remate tamén o seu lector ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)) e o fío que pecha a súa pseudoconsola ([`wait_for_closer`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all); ADR 0036, decisión 9). O seu sitio na arquitectura explícase en [Arquitectura › Sesións](../arquitectura.md#sesións-a-shell-o-conpty-e-os-dous-fíos).

Así se usa:

```rust
use meiga_core::geometry::GridSize;
use meiga_win::conpty::{self, Command, Input, Output, Priority};

struct Screen;

impl Output for Screen {
    fn received(&mut self, bytes: &[u8], input: &Input) {
        // VT text to interpret, on the reader thread of the session. The
        // answers to the questions that it asks go back through `input`.
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        // The session ended.
    }

    fn failed(&mut self, error: meiga_win::Error) {
        // The program could not start: it is not there, for example.
    }
}

// In this folder, with the environment of meiga.
let command = Command {
    folder: Some(r"C:\src"),
    ..Command::new("pwsh -NoLogo")
};
// In the ConPTY next to the executable. It returns at once: the program
// starts on the writer thread of the session.
let pty = conpty::spawn(&command, GridSize::new(120, 30), Screen)?;
pty.write(b"dir\r"); // It waits for the program, if it is still starting.
pty.resize(GridSize::new(100, 40))?; // The grid changed size.
pty.set_reader_priority(Priority::BelowNormal)?; // Its tab is hidden.
let input = pty.input(); // To write from elsewhere, also from another thread.
drop(pty); // Closes the session, without waiting.
conpty::wait_for_closed_sessions(); // Before the process exits.
```

Ata a 2.10, a sesión lanzábase con `Conpty::load().spawn(…)`, coma facía meiga, e o `Output` só tiña `received` e `ended`. Cun ConPTY concreto, `Conpty::system().spawn(…)` ou `Conpty::bundled(…)?.spawn(…)` seguen valendo ([`Conpty::spawn`](#conptyspawn)).

Desde a subfase 1.6, o `Output` de meiga dálle a saída ao núcleo do terminal, respóndelle ao programa e avisa á xanela ([Código › meiga](meiga.md#cratesmeigasrcsessionrs)); desde a 1.9, a vista do terminal cambia o tamaño da pseudoconsola cando cambia a grella ([Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)); e desde a 2.2, cada tab ten a súa sesión, e o programa cambia a prioridade do seu fío lector cando a tab se oculta ou se mostra, e mentres colle o *lock* do terminal dunha tab oculta ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)); e desde a 2.5, o `Command` de cada tab leva a liña de comandos do seu perfil, o seu cartafol e o bloque do contorno que fai meiga ao arrancar ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)); e desde o M2, `main` agarda polas sesións pechadas antes de saír ([Código › meiga › `main.rs`](meiga.md#cratesmeigasrcmainrs)); e desde o M3, cada tab lanza a súa sesión con `conpty::spawn`, que volta no momento, e o seu `Output` mostra no terminal por que non arrancou o programa, coma o fin dun programa que non é limpo ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)). Tamén usan as sesións as [probas](#cratesmeiga-wintestsconptyrs) e o [exemplo](#cratesmeiga-winexamplesconptyrs).

Unha sesión, de principio a fin:

```mermaid
sequenceDiagram
    participant M as meiga
    participant W as fío escritor
    participant R as fío lector
    participant C as ConPTY
    participant P as programa
    M->>W: spawn (eventos, job e tubaxes) lanza o escritor e o lector, e volta co Pty
    Note over M: Input::write, Input::resize e Pty::set_reader_priority xa valen: a entrada e o tamaño agardan na sesión
    W->>C: crea a pseudoconsola, co último tamaño que recibiu a sesión (con conpty::spawn, o primeiro escritor carga antes o ConPTY)
    W->>P: CreateProcessW, na pseudoconsola e no job
    opt non se puido crear a pseudoconsola ou o programa
        Note over W: Shared::fail apunta o erro
        W-->>R: a saída péchase: o escritor pecha o extremo do ConPTY, ou a pseudoconsola sen programa
        R->>M: Output::failed (o erro), e a sesión remata
    end
    Note over W,R: o escritor ponlles aos dous fíos o número do programa no nome
    C->>P: o programa conéctase á consola
    C-->>R: ESC [ c, ESC [ ? 1004 h e ESC [ ? 9001 h
    R-->>W: desde o M3, o programa conectouse
    W->>C: WriteFile, a entrada que agardaba
    P->>C: mostra texto
    C-->>R: ReadFile (texto con secuencias VT)
    R->>M: Output::received(bytes, input)
    M->>W: Input::write, desde o fío lector ou outro (garda a entrada e esperta o fío)
    W->>C: WriteFile
    C->>P: eventos do teclado
    M->>C: Input::resize, desde calquera fío: ResizePseudoConsole, sen esperar
    C->>P: o tamaño novo
    M->>R: Pty::set_reader_priority, desde calquera fío: SetThreadPriority, sen que o fío o note
    alt o programa remata
        P-->>W: o proceso remata
        W->>C: ClosePseudoConsole (co ConPTY de Windows, nun fío propio)
    else meiga pecha a sesión
        M->>W: drop(Pty) apunta se o lector xa viu a conexión, esperta o fío, e o seu JoinHandle pasa a CLOSING
        opt desde o M3: o programa aínda non se conectou
            Note over W: agarda a que se conecte, a que remate ou a que remate o ConPTY, como moito 1 s
            W->>P: se se conectou, TerminateJobObject: normalmente, aínda non executou nada seu
        end
        W->>C: ClosePseudoConsole (co ConPTY de Windows, nun fío propio)
        C->>P: CTRL_CLOSE_EVENT, aos programas que queden
        P-->>W: o proceso remata
    end
    C-->>R: a tubaxe de saída rompe
    R-->>W: a saída pechouse
    Note over W: agarda á vez a saída, o programa e os programas que tiña. Se pasan 10 s sen que remate ningún dos programas, contados desde o último que rematou: TerminateJobObject
    R->>M: Output::ended (o código de saída)
    R-->>W: desde a 4.5, o lector remata, e o escritor, que o agardaba, tamén, despois do fío que pecha a pseudoconsola (1 s como moito)
    M->>W: antes de saír, wait_for_closed_sessions agarda polos escritores de CLOSING (join)
```

Os fragmentos de código desta sección son extractos: coma en [`window.rs`](#cratesmeiga-winsrcwindowrs), omiten os comentarios `// SAFETY:` e algún outro.

### Constantes e tipos

```rust
const LIBRARY: &str = "conpty.dll";
const HOST: &str = "OpenConsole.exe";
const GLYPH_WIDTH_WCSWIDTH: u32 = 0x10;
const READ_SIZE: u32 = 64 * 1024;
const CONNECTED: &[u8] = b"\x1b[?9001h";
const CONNECT_TIMEOUT_MS: u32 = 1_000;
const CONNECT_SCAN: usize = 1024;
const CLOSE_TIMEOUT_MS: u32 = 10_000;
const CLOSE_TIMEOUT: Duration = Duration::from_millis(CLOSE_TIMEOUT_MS as u64);
const OUTPUT_TIMEOUT_MS: u32 = 1_000;
const CLOSER_TIMEOUT_MS: u32 = 1_000;
const MAXIMUM_WAIT_OBJECTS: usize = 64;
const WATCHED: usize = MAXIMUM_WAIT_OBJECTS - 2;
const EXIT_TIMEOUT_MS: u32 = CLOSE_TIMEOUT_MS + 1_000;
const KILLED_EXIT_CODE: u32 = 1;

type CreateFn = unsafe extern "system" fn(COORD, HANDLE, HANDLE, u32, *mut HPCON) -> HRESULT;
type CloseFn = unsafe extern "system" fn(HPCON);
type ResizeFn = unsafe extern "system" fn(HPCON, COORD) -> HRESULT;
type AnyFn = unsafe extern "system" fn() -> isize;
```

| Nome | Que é |
|---|---|
| `LIBRARY` e `HOST` | Os dous arquivos do ConPTY empaquetado. Fan falta os dous: sen `OpenConsole.exe` ao lado, `conpty.dll` arrancaría o `conhost.exe` de Windows, sen avisar. |
| `GLYPH_WIDTH_WCSWIDTH` | O *flag* `PSEUDOCONSOLE_GLYPH_WIDTH_WCSWIDTH`: o ConPTY mide os caracteres coma o núcleo do terminal. Só o entende o empaquetado ([ADR 0004](../adr/0004-conpty-empaquetado.md)). |
| `READ_SIZE` | O tamaño de cada lectura da tubaxe de saída, e do búfer da propia tubaxe: 64 KiB ([ADR 0005](../adr/0005-fios-e-fotogramas.md)). |
| `CONNECTED` | Desde o M3. O que escribe o ConPTY cando se lle conecta o primeiro programa, e empeza a falar co terminal: `ESC [ ? 9001 h`, que activa o win32-input-mode ([Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows)). Escríbena os dous, o empaquetado e o de Windows, mentres atenden a conexión, un intre antes de responderlle ao programa; e coma di o seu comentario, é o único sinal de que o programa se conecta. Un `&[u8]`, porque o lector compáraa cos bytes da saída. |
| `CONNECT_TIMEOUT_MS` | Desde o M3. Canto agarda como moito o escritor, cando se pecha unha sesión antes de que o seu programa se conecte á pseudoconsola, a que se conecte, para rematalo despois: 1 s ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 8). Coma di o seu comentario, un programa conéctase unhas decenas de milisegundos despois de que Windows o crea, e un que nunca o fai, coma un con xanela propia, só fai agardar isto o peche da súa sesión, e segue. |
| `CONNECT_SCAN` | Desde o M3. Cantos bytes da saída mira o lector buscando `CONNECTED`: 1024. O ConPTY escríbea entre os seus primeiros bytes; e coma di o seu comentario, un ConPTY que non a escribise custaríalle ao lector só eses bytes, e a cada peche dunha sesión, `CONNECT_TIMEOUT_MS`. |
| `CLOSE_TIMEOUT_MS` | Canto agarda o fío escritor, despois de pechar a pseudoconsola, a que remate outro dos programas que tiña a sesión, desde o último que rematou ou, se aínda non rematou ningún, desde que empezou a agardar: 10 s. Windows pídelles aos programas dunha consola que rematen dun en dun, e dálle 5 s a cada un antes de rematalo el: mentres unha sesión remata, remata un programa polo menos cada 5 s. Unha sesión na que non remata ningún durante o dobre está bloqueada, e o fío escritor remata os programas do seu *job* ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md) e [ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). Ata a 2.8, o fío escritor agardaba 10 s a que rematase a sesión ou, polo menos, outro dos programas, pero só miraba os programas ao final de cada espera: os 10 s contaban desde o peche, ou desde a última vez que mirara, e non desde o último que rematou. |
| `CLOSE_TIMEOUT` | Desde o M2. O mesmo tempo, coma un `Duration`, para sumarllo a un momento (`Instant`): a hora límite de [`wait_for_end`](#a-espera-do-fin-wait_for_end). `as u64` converte o `u32` no `u64` que recibe `Duration::from_millis`, sen perder nada. |
| `OUTPUT_TIMEOUT_MS` | Desde a subfase 4.5. Canto agarda como moito o escritor, ao final, a que o ConPTY peche a saída, antes de agardar a que remate o lector: 1 s ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader), [ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9). Coma di o seu comentario, unha vez pechada a pseudoconsola, e rematados os seus programas, o ConPTY pecha a saída nun intre; un que non a pecha deixa o lector agardando en `ReadFile`, e o escritor remata sen agardar por el. |
| `CLOSER_TIMEOUT_MS` | Desde a subfase 4.5. Canto agarda como moito o escritor, ao final, a que remate o fío que pecha unha pseudoconsola que pode agardar ([`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)): 1 s ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9). Coma di o seu comentario, o ConPTY xa rematou, ou remata nun intre, e entón a función de peche de Windows só libera o que tiña; un ConPTY que non remata deixa ese fío agardando, e o escritor remata sen el. |
| `MAXIMUM_WAIT_OBJECTS` | Desde o M2. Os obxectos que agarda como moito `WaitForMultipleObjects`: 64 ([Tecnoloxías › O fin dun proceso e dos seus fíos](../tecnoloxias.md#61-o-fin-dun-proceso-e-dos-seus-fíos)). Defínese eiquí, coma os bits do rato en [`event.rs`](#cratesmeiga-winsrceventrs), porque en `windows-sys` está na *feature* `Win32_System_SystemServices`, que traería milleiros de declaracións por ela, coma di o seu comentario. Alí é un `u32`; eiquí, un `usize`, porque conta os elementos dunha lista. |
| `WATCHED` | Desde o M2. Cantos dos programas que tiña a sesión ao pechala agarda o fío escritor un a un: 62, porque dous dos 64 obxectos da espera son a saída e o programa. |
| `EXIT_TIMEOUT_MS` | Canto espera o fío lector, despois de pecharse a saída, a que remate o programa, para saber o seu código de saída: 1 s máis ca `CLOSE_TIMEOUT_MS`. Se a sesión se pechou e o programa segue vivo, o fío escritor remátao cando pasan os 10 s de `CLOSE_TIMEOUT_MS` sen que remate ningún outro. |
| `KILLED_EXIT_CODE` | O código de saída dos programas que remata o fío escritor: 1, o mesmo que usa `std::process::Child::kill`. |
| `CreateFn`, `CloseFn` e `ResizeFn` | As firmas das funcións que crean e pechan unha pseudoconsola e, desde a subfase 1.9, a da que lle cambia o tamaño, que recibe o tamaño novo nun `COORD` e devolve un `HRESULT`, coma a que a crea. As do ConPTY empaquetado (`ConptyCreatePseudoConsole`, `ConptyClosePseudoConsole` e `ConptyResizePseudoConsole`) son iguais ás de `kernel32`. `extern "system"` é a convención de chamada das APIs de Windows. |
| `AnyFn` | Unha función calquera, como a devolve `GetProcAddress`, antes de convertela na súa firma real. |

### `Source` e `Conpty`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Bundled(PathBuf),
    System,
}

#[derive(Clone, Debug)]
pub struct Conpty {
    source: Source,
    create: CreateFn,
    close: CloseFn,
    resize: ResizeFn,
    flags: u32,
}
```

- **`Source`** di de onde vén un ConPTY: o empaquetado, co cartafol dos seus dous arquivos, ou o de Windows. `PartialEq` e `Eq` permiten comparalo, por exemplo nas probas.
- **`Conpty`** garda as funcións que crean e pechan as pseudoconsolas e, desde a subfase 1.9, a que lles cambia o tamaño; os *flags* coas que se crean; e a súa orixe, que devolve `source()`. Clonalo copia tres punteiros, un número e a orixe, así que cada sesión pode ter o seu: desde o M3, [`Conpty::spawn`](#conptyspawn) dálle unha copia ao escritor da sesión, nun [`Choice`](#spawn-next_to_exe-e-choice).

### `Conpty::load`, `bundled` e `system`

```rust
pub fn load() -> Self {
    let exe = std::env::current_exe().ok();
    exe.as_deref()
        .and_then(Path::parent)
        .and_then(|folder| Self::bundled(folder).ok())
        .unwrap_or_else(Self::system)
}
```

`load` dá o ConPTY de meiga: o empaquetado, se os dous arquivos están no cartafol de `meiga.exe`, ou se non, o de Windows. Nunca falla, porque o de Windows sempre está (desde Windows 10 1809). meiga úsao desde a subfase 1.6 para as súas sesións: ata a 2.10, o fío da xanela chamábao en cada tab, antes de lanzar a súa sesión, e a primeira vez cargaba a biblioteca antes do primeiro fotograma. Desde o M3 chámao unha soa vez, no seu fío, o escritor da primeira sesión que o necesita, a través da función [`spawn`](#spawn-next_to_exe-e-choice), e as sesións seguintes usan o mesmo ConPTY ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 5).

- `current_exe` dá a ruta do executábel. `.ok()` converte o `Result` nun `Option`, e `as_deref`, o `Option<PathBuf>` nun `Option<&Path>`.
- `Path::parent` dá o cartafol. `and_then` encadea os pasos: o primeiro que dea `None` corta a cadea.
- `unwrap_or_else(Self::system)` usa o de Windows se algún paso non deu nada.

```rust
pub fn bundled(folder: &Path) -> Result<Self, Error> {
    let folder =
        std::path::absolute(folder).map_err(|error| Error::new("GetFullPathNameW", error))?;
    for file in [LIBRARY, HOST] {
        let path = folder.join(file);
        if !path.is_file() {
            let message = format!("{} does not exist", path.display());
            return Err(Error::new(
                "LoadLibraryExW",
                io::Error::new(io::ErrorKind::NotFound, message),
            ));
        }
    }
    let name: Vec<u16> = folder
        .join(LIBRARY)
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let module = unsafe {
        LoadLibraryExW(
            name.as_ptr(),
            ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if module.is_null() {
        return Err(Error::last("LoadLibraryExW"));
    }
    // The module is never freed: the functions below point into it.
    let function = |name: &CStr| {
        unsafe { GetProcAddress(module, name.as_ptr().cast()) }
            .ok_or_else(|| Error::last("GetProcAddress"))
    };
    let create = function(c"ConptyCreatePseudoConsole")?;
    let close = function(c"ConptyClosePseudoConsole")?;
    let resize = function(c"ConptyResizePseudoConsole")?;
    let (create, close, resize) = unsafe {
        (
            mem::transmute::<AnyFn, CreateFn>(create),
            mem::transmute::<AnyFn, CloseFn>(close),
            mem::transmute::<AnyFn, ResizeFn>(resize),
        )
    };
    Ok(Self {
        source: Source::Bundled(folder),
        create,
        close,
        resize,
        flags: GLYPH_WIDTH_WCSWIDTH,
    })
}
```

- `std::path::absolute` completa a ruta do cartafol, sen mirar o disco: con `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR`, `LoadLibraryExW` só acepta rutas completas. Por dentro chama a `GetFullPathNameW`, e por iso o seu erro leva ese nome.
- Comproba que están os dous arquivos antes de cargar nada. O erro, `NotFound`, di cal falta.
- `encode_wide` converte a ruta a UTF-16 tal cal. Non se usa [`wide`](#cratesmeiga-winsrclibrs), que recibe un `&str`: unha ruta de Windows pode non ser UTF-8 válido.
- `LoadLibraryExW` carga a DLL coa ruta completa, e as dúas opcións limitan onde busca Windows as DLL que ela necesite: o seu propio cartafol e System32 ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)).
- A DLL non se descarga nunca: os punteiros ás súas funcións quedan nos `Conpty`, que poden vivir ata o final do programa.
- `GetProcAddress` busca cada función polo seu nome, un texto de C rematado en 0: `c"…"` é un literal `CStr`, que xa o leva. En `windows-sys` devolve un `Option`, `None` se non a atopa, e `ok_or_else` convérteo nun erro.
- Desde a subfase 1.9 busca tres funcións: tamén `ConptyResizePseudoConsole`, a que cambia o tamaño dunha pseudoconsola ([Tecnoloxías › Cambiar o tamaño do ConPTY](../tecnoloxias.md#48-cambiar-o-tamaño-do-conpty-o-seu-reflow-e-a-pregunta-polo-cursor)). Se a DLL non tivese algunha, `bundled` fallaría, e `load` usaría o ConPTY de Windows. Desde o M3, unha [proba de integración](#cratesmeiga-wintestsconptyrs) comproba os erros de `bundled`: sen cada un dos dous arquivos, cunha `conpty.dll` que non é unha biblioteca e cunha biblioteca sen as funcións.
- `mem::transmute` converte o punteiro xenérico na firma real da función. O compilador non a pode comprobar: é a que declara o `conpty.h` do paquete NuGet, e esa é a responsabilidade do `unsafe`.
- O empaquetado mide os caracteres con `wcswidth`.

```rust
pub fn system() -> Self {
    Self {
        source: Source::System,
        create: CreatePseudoConsole,
        close: ClosePseudoConsole,
        resize: ResizePseudoConsole,
        flags: 0,
    }
}
```

As funcións de `kernel32`, desde a subfase 1.9 tamén `ResizePseudoConsole`, xa teñen a firma correcta, porque as declara `windows-sys`: convertelas en punteiros non necesita `unsafe`, só chamalas. Os *flags* son 0, porque o de Windows non coñece o de `wcswidth`.

### `Conpty::spawn`

```rust
pub fn spawn<O: Output>(
    &self,
    command: &Command<'_>,
    size: GridSize,
    output: O,
) -> Result<Pty, Error> {
    spawn_in(Choice::Given(self.clone()), command, size, output)
}
```

Lanza `command` nunha pseudoconsola deste ConPTY, coma di o seu comentario, que o extracto omite, e remite á función [`spawn`](#spawn-next_to_exe-e-choice) do módulo, que fai o mesmo co ConPTY que está ao lado do executábel. Desde o M3, meiga usa esa función; este método, as [probas](#cratesmeiga-wintestsconptyrs), cos dous ConPTY, e o [exemplo](#cratesmeiga-winexamplesconptyrs).

- **Desde o M3, só delega.** Pásalle a [`spawn_in`](#spawn_in-e-creation), que fai o traballo, unha copia do ConPTY (`self.clone()`) nun `Choice::Given`: o escritor da sesión úsaa despois, no seu fío, e o `Conpty` de quen chama pode non vivir tanto. Copialo é barato ([`Conpty`](#source-e-conpty)).
- **Ata a 2.10**, todo estaba eiquí, e corría no fío que chama, o da xanela en meiga: as comprobacións, os eventos, o *job*, as tubaxes, a pseudoconsola, o programa e os dous fíos. `spawn` non voltaba ata que Windows creaba a pseudoconsola, que lanza `OpenConsole.exe`, e o programa, e iso ás veces levaba centos de milisegundos ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), contexto). Desde o M3, `spawn_in` só fai o que non agarda por outro proceso, e a pseudoconsola e o programa créaos o escritor, en [`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all).
- **Os nomes dos fíos**, co número do proceso do programa, cos que as comprobacións con xanela atopan o fío lector de cada tab, póñense desde o M3 cando arranca o programa, e non ao lanzar os fíos: explícase en [Os nomes dos fíos](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader).

### `spawn`, `NEXT_TO_EXE` e `Choice`

```rust
/// The ConPTY that [`spawn`] uses: [`Conpty::load`] gives it to the writer
/// of the first session that needs it, which loads its library, if it is
/// the bundled one, on its own thread (ADR 0028). Then it stays for the
/// rest of the process.
static NEXT_TO_EXE: OnceLock<Conpty> = OnceLock::new();

/// The ConPTY of a session: one that the caller gave, or the one next to
/// the executable, which the writer loads the first time.
enum Choice {
    Given(Conpty),
    NextToExe,
}

impl Choice {
    /// The ConPTY, which the first call with [`Choice::NextToExe`] loads,
    /// on the thread that calls it. If two threads call it at the same
    /// time, the second one waits until the first one has loaded it.
    fn get(&self) -> &Conpty {
        match self {
            Self::Given(conpty) => conpty,
            Self::NextToExe => NEXT_TO_EXE.get_or_init(Conpty::load),
        }
    }
}

/// Runs `command` in a new pseudoconsole of `size`, and gives what it shows
/// to `output`, on a thread of the session. The pseudoconsole is the one of
/// the ConPTY next to the executable, or else the one of Windows, as
/// [`Conpty::load`] says: the writer of the first session loads it.
///
/// It returns at once, with the session that starts, and the program starts
/// on the writer thread of the session (ADR 0028): what is written to it
/// meanwhile waits for it, and the size that it is given is the one that it
/// starts with. If the program cannot start, [`Output::failed`] tells why,
/// instead of [`Output::ended`]. If the session is closed before the writer
/// starts the program, the program does not start, and `output` gets
/// [`Output::ended`], without an exit code; if it is closed while the
/// writer starts it, the program starts, and then the session closes as any
/// other.
///
/// The program runs in a job of the session, as the programs that it
/// starts, unless they ask to leave it.
///
/// It fails at once only if `command` or `size` are not valid, or if
/// Windows cannot give what the session needs before it starts: its pipes,
/// its job, its events and its threads. Then `output` is never called.
pub fn spawn<O: Output>(command: &Command<'_>, size: GridSize, output: O) -> Result<Pty, Error> {
    spawn_in(Choice::NextToExe, command, size, output)
}
```

Desde o M3. A función coa que meiga lanza as sesións das súas tabs ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)), e o ConPTY co que as lanza.

- **`spawn`** lanza `command` co ConPTY que está ao lado do executábel ou, se non está, co de Windows, coma di [`Conpty::load`](#conptyload-bundled-e-system). O seu comentario é o contrato das sesións desde o M3 ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisións 1 a 5):
  - Volta no momento, coa sesión que empeza, e o programa arranca no fío escritor da sesión: o que se lle escribe mentres tanto agarda por el, e o tamaño que recibe a sesión é co que arranca.
  - Se o programa non pode arrancar, `Output::failed` di por que, no canto de `Output::ended`. Se a sesión se pecha antes de que o escritor arranque o programa, non arranca, e `output` recibe `Output::ended`, sen código de saída; se se pecha mentres o escritor o arranca, o programa arranca, e despois a sesión péchase coma calquera outra.
  - O programa corre nun *job* da sesión, coma os programas que arranque, agás os que pidan saír del, coma antes.
  - Só falla no momento se `command` ou `size` non valen, ou se Windows non lle pode dar á sesión o que necesita antes de empezar: as tubaxes, o *job*, os eventos e os fíos. Entón `output` non se chama nunca.
- **Unha función, e non un método de `Conpty`.** Quen lanza a sesión xa non ten o ConPTY: cárgao o escritor. `spawn` dille a [`spawn_in`](#spawn_in-e-creation) que use o que está ao lado do executábel (`Choice::NextToExe`).
- **`NEXT_TO_EXE`** é ese ConPTY, nun `static` de tipo [`OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html), coma a función de `shell32.dll` en [`app_bar_message`](#a-barra-de-tarefas-que-se-oculta-appbardata-app_bar_message-e-leave_room_for_hidden_taskbars). Está baleiro cando arranca o proceso e, coma di o seu comentario, `Conpty::load` dállo ao escritor da primeira sesión que o necesita, que carga a súa biblioteca, se é o empaquetado, no seu propio fío; despois queda para o resto do proceso, e as sesións seguintes usan o mesmo ([Tecnoloxías › Crear os procesos fóra do fío da interface](../tecnoloxias.md#63-crear-os-procesos-fóra-do-fío-da-interface)). `OnceLock::new` é `const fn`, coma `Mutex::new` en [`CLOSING`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions).
- **`Choice`** é o ConPTY dunha sesión, que leva o escritor: un que deu quen chama (`Given`), a copia que fai [`Conpty::spawn`](#conptyspawn), ou o que está ao lado do executábel (`NextToExe`), que o escritor carga a primeira vez. É privado.
- **`get`** dá o ConPTY. Con `NextToExe`, `get_or_init(Conpty::load)` cárgao a primeira vez, no fío que chama, que en meiga sempre é un escritor ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)), e despois dá sempre o mesmo. Coma di o seu comentario, se dous fíos chaman á vez, o segundo agarda a que o primeiro o cargue: dúas sesións que se abren á vez non o cargan dúas veces. `Conpty::load` pásase coma función, sen *closure*, porque non recibe nada e devolve un `Conpty`. O `&Conpty` que dá vive tanto coma o `Choice` ou, o de `NEXT_TO_EXE`, tanto coma o proceso.
- **Por que no escritor.** Ata a 2.10, o fío da xanela chamaba a `Conpty::load` en cada tab, e a primeira vez, ao arrancar meiga, a carga da biblioteca ía antes do primeiro fotograma; e mirar os dous arquivos en cada tab non serve de nada ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 5 e alternativas).
- **Nas probas,** o programa das probas non ten `conpty.dll` ao lado, e `spawn` usa o ConPTY de Windows ([Probas](#probas-2) e [probas de integración](#cratesmeiga-wintestsconptyrs)).

### `spawn_in` e `Creation`

```rust
/// [`spawn`], with the ConPTY of `conpty`.
fn spawn_in<O: Output>(
    conpty: Choice,
    command: &Command<'_>,
    size: GridSize,
    output: O,
) -> Result<Pty, Error> {
    let size = coord(size, "CreatePseudoConsole")?;
    let command_line = null_terminated(command.line, "the command line")?;
    let folder = command
        .folder
        .map(|folder| null_terminated(folder, "the folder"))
        .transpose()?;
    let preferred = command
        .preferred
        .map(|preferred| null_terminated(preferred, "the folder"))
        .transpose()?;
    let environment = command
        .environment
        .map(|block| environment_block(block).map(<[u16]>::to_vec))
        .transpose()?;
    let wake = event(false)?;
    let output_closed = event(true)?;
    let connected = event(true)?;
    let job = job()?;
    let (input_read, input_write) = pipe(0)?;
    let (output_read, output_write) = pipe(READ_SIZE)?;
    let shared = Arc::new(Shared {
        event: wake,
        output_closed,
        connected,
        process: OnceLock::new(),
        reader: OnceLock::new(),
        job,
        state: Mutex::new(State {
            size,
            ..State::default()
        }),
    });
    let creation = Creation {
        conpty,
        command_line,
        folder,
        preferred,
        environment,
        input: input_read,
        output: output_write,
    };
    // Until the program starts, the threads have no number: the writer
    // gives them the one of its process then.
    let writer = {
        let shared = Arc::clone(&shared);
        thread::Builder::new()
            .name("conpty writer".to_owned())
            .spawn(move || write_input(&shared, input_write, creation))
            // Nothing has been created yet: the pipes close with the
            // closure, and `output` is never called.
            .map_err(|error| Error::new("CreateThread", error))?
    };
    let input = Input { shared };
    let reader = {
        let shared = Arc::clone(&input.shared);
        thread::Builder::new()
            .name("conpty reader".to_owned())
            .spawn(move || read_output(output_read, shared, output))
    };
    match reader {
        Ok(reader) => {
            input.shared.keep_reader(Some(reader));
            Ok(Pty {
                input,
                writer: Some(writer),
            })
        }
        Err(error) => {
            // Nobody reads the output, and `output` is never called: the
            // writer does not start the program, or the session closes as
            // when a `Pty` is dropped, without waiting for the output, and
            // its programs end now if they are already running. The writer
            // does not wait for a reader either.
            input.shared.keep_reader(None);
            input.shared.terminate();
            input.shared.close_output();
            input.close();
            keep_closing(writer);
            Err(Error::new("CreateThread", error))
        }
    }
}
```

Desde o M3. Prepara a sesión no fío que chama, o da xanela en meiga, sen agardar por ningún outro proceso, e volta co [`Pty`](#pty) ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 1). `conpty` é o ConPTY que usará o escritor ([`Choice`](#spawn-next_to_exe-e-choice)). Nesta orde:

1. Comproba o tamaño e o que vai correr antes de crear nada ([os axudantes](#os-axudantes-coord-null_terminated-environment_block-invalid_input-event-job-e-pipe)): a liña de comandos e, desde a subfase 2.5, o cartafol e o bloque do contorno, se os leva o [`Command`](#command), e, desde a 4.5, o cartafol preferido. A liña de comandos e o cartafol pasan a UTF-16 rematado en 0, coma os quere `CreateProcessW`. `command.folder` é un `Option<&str>`: `map` convérteo nun `Option<Result<…>>`, e `transpose`, nun `Result<Option<…>>`, que `?` devolve se é un erro. Así, un cartafol mal detén a función, e sen cartafol queda `None`. O cartafol preferido, desde a 4.5, igual, co mesmo erro, `the folder has a null character`: o texto rematado en 0, que o escritor lle dá primeiro a `CreateProcessW` ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Ata `5d4d481`, gardaba tamén a ruta, nun `PathBuf`, para que o escritor mirase antes se era un cartafol. O bloque fai o mesmo con `environment_block` e, desde o M3, cópiase despois de comprobalo (`<[u16]>::to_vec`): o escritor arranca o programa despois, no seu fío, cando o `Command`, que só leva referencias, xa pode non existir. Ata a 2.10, o bloque só se comprobaba: `CreateProcessW` líao de onde estaba, antes de que voltase `spawn`.
2. Crea os tres eventos, o do aviso ao escritor, o da saída pechada e, desde o M3, o da conexión do programa ([`Shared`](#shared-state-e-pseudoconsole)), e o *job* e, despois, as dúas tubaxes: a de entrada, co tamaño que escolla Windows (0), porque o que se envía, o que se teclea e as respostas ao programa, é pouco, e a de saída, con 64 KiB. Nada disto agarda por outro proceso.
3. Garda no [`Shared`](#shared-state-e-pseudoconsole) os eventos e o *job*, sen programa nin lector aínda (`OnceLock::new()`), e o estado, co tamaño da sesión. O resto do estado vén do `Default` (`..State::default()`): sen entrada, sen pseudoconsola e sen fallo.
4. Xunta nun `Creation` o que necesita o escritor para crear a pseudoconsola e o programa (máis abaixo): o ConPTY, a liña de comandos, o cartafol, desde a 4.5 o preferido, e o bloque, e os extremos das tubaxes que usa o ConPTY.
5. Lanza o fío escritor, que recibe o estado, o extremo de escritura da tubaxe de entrada e o `Creation` ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)); e despois o lector, que recibe o extremo de lectura da saída, outra referencia ao estado (`Arc::clone`), coa que fará a súa propia entrada, e `output` ([`read_output`](#o-fío-lector-read_output-e-exit_code)). Entre os dous crea a entrada da sesión ([`Input`](#input)). Coma di o comentario, ata que arranca o programa os fíos non levan número: chámanse `conpty writer` e `conpty reader`, e o escritor dálles o do proceso do programa cando o arranca ([Os nomes dos fíos](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)).
6. Garda o lector no estado ([`keep_reader`](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)), desde a 4.5 nun `Some`, antes de devolver o `Pty`: así, [`set_reader_priority`](#a-prioridade-do-fío-lector-priority-e-set_reader_priority) xa o atopa, e o escritor pode agardar por el ao final ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)). Por último, volta cun `Pty` coa entrada e co escritor (`writer: Some(writer)`), que pasa á lista das sesións pechadas cando se pecha a sesión ([`keep_closing`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions)).

O fío escritor lánzase primeiro, porque é o que pecha a sesión.

- **Se non se pode lanzar o escritor,** a función devolve o erro de `CreateThread`, con `map_err` e `?`. Coma di o comentario, aínda non se creou nada que agarde por outro proceso: as tubaxes péchanse co *closure* que non chegou a correr, e coas variábeis da función, e `output` non se chama nunca.
- **Se non se pode lanzar o lector,** xa hai escritor, que pode estar a crear a sesión. Coma di o comentario, ninguén le a saída, e `output` non se chama nunca: destrúese co *closure* do fío que non se creou. A función garda, desde a 4.5, `None` coma lector, coma di agora o comentario, para que o escritor non agarde por el; remata os programas que xa estean no *job* (`terminate`), avisa ao escritor de que non agarde pola saída (`close_output`), pecha a sesión con [`Input::close`](#input), coma o `Drop` dun `Pty`, e garda o escritor na lista das sesións pechadas ([`keep_closing`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions)), tamén coma o `Drop`: un proceso que agarde polas sesións pechadas antes de saír agarda tamén por esta. O escritor, ao ver a sesión pechada, non crea a pseudoconsola nin o programa, se aínda non o fixo; e se xa arrancou o programa, pecha a pseudoconsola coma en calquera sesión, e remata os programas do *job* se se bloquean (ADR 0028, consecuencias).
- **Ata a 2.10,** cando `spawn` lanzaba os fíos, a sesión xa tiña pseudoconsola e programa. Se non arrancaba o programa, `spawn` pechaba primeiro a tubaxe de saída, para que o ConPTY non agardase a escribir nela, e despois a pseudoconsola, e devolvía o erro de `CreateProcessW`. E se non podía crear o escritor, facía o que faría el, nunha orde que nunca bloquease: rematar os programas do *job*, pechar a tubaxe de saída e, por último, a pseudoconsola; pechala antes, mentres o programa aínda se podía estar a conectar a ela, podería deixar o ConPTY e o programa esperando ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)). Desde o M3, todo iso pasa no escritor.
- **O `Pty`, ao final.** Coma desde a 2.2, o `Pty` créase ao final, cando o lector xa existe. Ata a 2.1 creábase entre os dous fíos, e o `JoinHandle` do lector descartábase (`Ok(_)`). Ata a 2.8, `if let Err(error) = writer` só miraba o erro do escritor: o seu `JoinHandle` destruíase ao final de `spawn`, e o fío quedaba ceibe, sen que ninguén puidese agardar por el; o M2 cambiouno por `let writer = match writer { … }`, que o colle do `Ok`, e o M3, por `map_err` e `?`. Ata a 2.10, o `Pty` levaba tamén o número do proceso e o `JoinHandle` do lector, que desde o M3 están no estado.
- **En meiga,** chámaa o fío da xanela, a través de `spawn`, ao abrir, duplicar ou reiniciar unha tab, e ao arrancar: xa non agarda por Windows, e a xanela mostra a tab no momento (ADR 0028, decisións 1 e 7).

```rust
/// What the writer needs to create the pseudoconsole and to start the
/// program in it.
struct Creation {
    conpty: Choice,
    /// The command line, null-terminated and writable, as CreateProcessW
    /// takes it.
    command_line: Vec<u16>,
    /// The folder, null-terminated, if it is not the one of meiga.
    folder: Option<Vec<u16>>,
    /// The folder where the program starts instead, if it can start there,
    /// null-terminated.
    preferred: Option<Vec<u16>>,
    /// The environment block, which ends with two null characters, if it is
    /// not the one of meiga.
    environment: Option<Vec<u16>>,
    /// The ends of the pipes that ConPTY uses: it reads the input from one,
    /// and writes the output to the other.
    input: OwnedHandle,
    output: OwnedHandle,
}
```

**`Creation`**, desde o M3, é o que leva o escritor para crear a sesión, coma din os seus comentarios: o ConPTY; a liña de comandos, rematada en 0 e escribíbel, coma a quere `CreateProcessW`; o cartafol, rematado en 0, e o bloque do contorno, rematado en dous nulos, ou `None` para os de meiga; e os extremos das tubaxes que usa o ConPTY, que le a entrada dun e escribe a saída no outro. Desde a 4.5, tamén o cartafol preferido, onde arranca o programa en vez de no seu, se pode, rematado en 0, para `CreateProcessW`; ata `5d4d481`, tamén a súa ruta, para miralo antes. O escritor desfaino en [`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all). Se non chega a crear a pseudoconsola, ao destruírse o `Creation` péchase o extremo de escritura da saída, e o lector ve que se pechou a saída.

### `Output`

```rust
pub trait Output: Send + 'static {
    fn received(&mut self, bytes: &[u8], input: &Input);

    fn ended(&mut self, exit_code: Option<u32>);

    fn failed(&mut self, error: Error);

    fn fell_back(&mut self) {}
}
```

Quen usa unha sesión implementa este *trait*. O fío lector chama a `received` con cada bloque que le e, unha vez, ao final, a `ended` ou, desde o M3, a `failed`, e, desde a 4.5, antes de `failed`, ás veces, a `fell_back`.

- `Send + 'static`: o valor móvese ao fío lector, así que ten que poder pasar dun fío a outro (`Send`), e non pode levar referencias a datos que desaparezan antes ca el (`'static`).
- Un bloque pode acabar no medio dunha secuencia VT ou dun carácter UTF-8, que continúa no seguinte. O núcleo do terminal, desde a subfase 1.5, xa o ten en conta.
- Mentres `received` traballa, non se le nada e, se a tubaxe se enche, o programa espera. Por iso ten que voltar axiña.
- **`input`**, desde a subfase 1.6, é a entrada da propia sesión, para responderlle ao programa desde este fío. Os programas pregúntanlle cousas ao terminal na súa saída, por exemplo os seus atributos (`ESC [ c`) ou a cor do fondo (`ESC ] 11 ; ? ST`), e esperan a resposta na súa entrada, como se se teclease ([Tecnoloxías › As secuencias de control](../tecnoloxias.md#35-as-secuencias-de-control)). O `Output` de meiga dálle cada bloque ao terminal e envía as respostas que este prepara ([Código › meiga](meiga.md#cratesmeigasrcsessionrs)).
- **Por que desde o fío lector** ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)). É o que le as preguntas, así que pode responder no momento, xusto despois de ler o bloque, e na mesma orde ca elas. Se respondese a xanela, a resposta agardaría a que a interface atendese o seu aviso, e as respostas que enviase ela poderían cruzarse coas que xa enviase o fío lector. A orde importa: moitos programas preguntan pola cor do fondo e despois polos atributos do terminal, unha pregunta á que responden todos os terminais; se a segunda resposta chega antes, o programa conclúe que o terminal non sabe dar a cor.
- Responder non bloquea o fío lector: [`Input::write`](#input) só garda os bytes e esperta o fío escritor, que é quen espera pola tubaxe.
- `input` chega en cada chamada porque o `Output` se crea antes ca a sesión, para pasarllo a `spawn`, cando a entrada aínda non existe. É unha referencia á entrada do fío lector: quen a queira gardar pode clonala.
- `ended` chega despois do último `received`, co código de saída do programa, ou `None` se aínda segue vivo uns segundos despois de pecharse a saída: só pasaría se fallase o propio ConPTY. Desde o M3, tamén `None` se a sesión se pechou antes de que arrancase o programa, coma di o seu comentario: non hai programa. Non recibe a entrada: cando se pecha a saída, o ConPTY xa rematou, e ninguén a le.
- **`failed`**, desde o M3, chega no canto de `ended`, e tamén ao final, cando o escritor non puido crear a pseudoconsola ou o programa, por exemplo porque o programa ou o seu cartafol non están, coma di o seu comentario. Recibe o erro de Windows ([`Error`](#cratesmeiga-winsrcerrorrs)), que se move ao `Output`, porque non se pode copiar. Chámao o fío lector cando se pecha a saída, coma a `ended`: os métodos do `Output` corren nel, un detrás doutro, e así o fallo vai despois do que xa escribise o ConPTY, que pode ter escrito algo ao crear a pseudoconsola ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 4 e alternativas). Non ten implementación por defecto: cada `Output` decide que facer. O de meiga móstrao no terminal coma o fin dun programa que non é limpo ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)); o das probas envíao pola súa canle; e o do exemplo móstrao e, desde a 4.5, déixalle o código 2 ao fío principal do exemplo, que sae con el ([`examples/conpty.rs`](#cratesmeiga-winexamplesconptyrs)). Ata a 2.10, eses erros devolvíaos `spawn`, e o `Output` non os vía nunca.
- **`fell_back`**, desde a subfase 4.5: o programa non puido arrancar no cartafol preferido do [`Command`](#command), que pode non estar, e o escritor arrancouno no cartafol do `Command`, onde tampouco puido, coma di o seu comentario. Chega xusto antes de `failed`, e só entón: se o programa arranca no outro cartafol, o `Output` non sabe nada ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 8). Ten un corpo por defecto, que non fai nada: os `Output` que non usan o cartafol preferido non cambian. O de meiga esquece entón o preferido, para que o fallo diga o cartafol onde tentou arrancar ([Código › meiga › `Reader`](meiga.md#o-fío-lector-reader)); e o das probas de integración envía un evento pola súa canle ([`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs)).

### `Pty`

```rust
/// A program running in a pseudoconsole, or starting in it: the writer
/// thread of the session creates the pseudoconsole and the program (ADR
/// 0028).
///
/// Dropping it closes the session without waiting. Its writer thread closes
/// the pseudoconsole, which asks the program to end, and its reader thread
/// calls [`Output::ended`] after the last output. If the writer has not
/// started the program yet, it does not start it; if it is starting it, the
/// program starts, and the writer ends it as soon as the reader sees it
/// connect to the pseudoconsole: usually before it runs any code of its own,
/// but it may have started if the reader is late, and it ends with exit
/// code 1 all the same. If the session gets stuck, the writer ends the
/// programs of its job. Before the process exits,
/// [`wait_for_closed_sessions`] waits for the writers of the sessions that
/// were closed, also of the ones that were starting.
pub struct Pty {
    input: Input,
    /// The writer thread, until the `Pty` is dropped: then it goes to
    /// [`CLOSING`].
    writer: Option<JoinHandle<()>>,
}

impl Pty {
    pub fn write(&self, bytes: &[u8]) {
        self.input.write(bytes);
    }

    pub fn input(&self) -> Input {
        self.input.clone()
    }

    pub fn process_id(&self) -> Option<u32> {
        self.input.shared.process.get().map(|process| process.id)
    }

    pub fn resize(&self, size: GridSize) -> Result<(), Error> {
        self.input.resize(size)
    }

    pub fn set_reader_priority(&self, priority: Priority) -> Result<(), Error> { … }
}

impl Drop for Pty {
    fn drop(&mut self) {
        self.input.close();
        if let Some(writer) = self.writer.take() {
            keep_closing(writer);
        }
    }
}
```

O `Pty` é a sesión desde o lado de meiga: o que devolve `spawn`. Desde o M3 garda dúas cousas: a entrada da sesión, [`Input`](#input), que leva dentro o estado que comparte cos fíos, co programa, o fío lector e a pseudoconsola; e, desde o M2, o fío escritor (`writer`), ata que se pecha a sesión. Ata a 2.10 gardaba tamén o identificador do proceso (`process_id`) e, desde a subfase 2.2, o fío lector (`reader`): desde o M3 están no estado ([`Shared`](#shared-state-e-pseudoconsole)), porque o programa arranca despois de que exista o `Pty`, e o escritor, que só ten o estado, necesita o fío lector para poñerlle no nome o número do programa. Ata a 2.8, do fío escritor non gardaba nada. Pechar a sesión é destruílo.

O seu comentario di desde o M3 que é un programa que corre nunha pseudoconsola, ou que arranca nela, porque o fío escritor crea a pseudoconsola e o programa; e que, se o escritor aínda non arrancou o programa cando se pecha a sesión, xa non o arranca, e se o estaba a arrancar, o programa arranca, e o escritor remátao en canto o lector o ve conectarse á pseudoconsola: normalmente, antes de que execute nada seu; pero, se o lector se atrasa, pode ter empezado, e remata igual, co código 1 ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 8). E di, coma desde o M2, que antes de que saia o proceso [`wait_for_closed_sessions`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions) agarda polos escritores das sesións que se pecharon: desde o M3, tamén polos das que estaban a arrancar.

- **`write`** envía bytes ao programa, como se se teclearan: é o [`write`](#input) da súa entrada, que nunca espera. Desde o M3, tamén antes de que arranque o programa: os bytes agardan por el. Ata a subfase 1.5, o código de `write` estaba eiquí.
- **`input`**, desde a 1.6, dá unha copia da entrada, para quen ten que escribirlle ao programa sen ser o dono da sesión, neste fío ou noutro. En meiga, a vista do terminal garda unha, coa que responde as poucas preguntas que atopa ela, ao rematar unha actualización sincronizada ([ADR 0013](../adr/0013-da-saida-a-pantalla.md), [Código › meiga](meiga.md#cratesmeigasrcviewrs)), desde a subfase 1.7 envía as teclas e os eventos de foco, e desde a 1.9 cambia o tamaño da pseudoconsola.
- **`process_id`** dá o identificador do proceso do programa. Desde o M3 é un `Option<u32>`: coma di o seu comentario, `None` ata que o escritor arranca o programa, e para sempre se non arrancou ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 6). Léeo do estado, onde o pon o escritor (`shared.process`): `OnceLock::get` dá `None` mentres está baleiro, sen agardar nin coller ningún *lock*, e `map` saca o número do [`Process`](#shared-state-e-pseudoconsole). Ata a 2.10, o programa xa arrancara cando voltaba `spawn`, e o `Pty` gardaba o seu número (`process_id: u32`). meiga só o usa nas súas probas; as [probas de integración](#cratesmeiga-wintestsconptyrs) agardan con el a que arranque o programa; e ata a 2.10, o [exemplo](#cratesmeiga-winexamplesconptyrs) mostrábao ao empezar.
- **`resize`**, desde a subfase 1.9, cambia o tamaño da pseudoconsola: é o [`resize`](#input) da súa entrada, coma `write`. Desde o M3, antes de que exista a pseudoconsola, garda o tamaño para cando se cree. O programa usa o da copia da vista; as [probas de integración](#cratesmeiga-wintestsconptyrs), o do `Pty`.
- **`set_reader_priority`**, desde a subfase 2.2, cambia a prioridade do fío lector: explícase [máis abaixo](#a-prioridade-do-fío-lector-priority-e-set_reader_priority). Desde o M3, atopa o fío lector no estado.
- **`writer`**, desde o M2, é o `JoinHandle<()>` do fío escritor, nun `Option`: `Some` mentres a sesión está aberta, e `None` desde que o `Drop` o colle para pasalo á lista das sesións pechadas, [`CLOSING`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions), coma di o seu comentario. Un `Drop` só recibe `&mut self`, e non pode mover un campo fóra do valor: `Option::take` dá o `JoinHandle` e deixa `None` no seu sitio. O `Pty` non o usa para nada máis: non espera polo fío, nin usa o seu *handle*. Pero, mentres a sesión está aberta, o *handle* do fío segue aberto, e ata a 2.8 pechábase ao arrancar o fío ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 4).
- **A entrada non mantén aberta a sesión.** As copias da entrada poden estar en calquera parte, tamén no fío lector, que ten a súa ata que remata a sesión. Se a sesión se pechase ao destruírse a última copia, non se pecharía nunca: o fío lector non solta a súa ata o final. Por iso o peche está no `Drop` do `Pty`, que é un só. Despois, as copias que queden xa non envían nada, nin cambian o tamaño.
- **`Drop`** pecha a sesión coa súa entrada, [`Input::close`](#input), que a marca como pechada, apunta se o lector xa viu a conexión do programa e esperta o fío escritor, que fai o resto: desde o M3, se aínda non creou a pseudoconsola, xa non a crea, e se aínda non arrancou o programa, xa non o arranca; se o estaba a arrancar, o programa arranca, e se aínda non se conectou á pseudoconsola, o escritor agarda a que se conecte e remátao ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Desde o M2, despois pasa o `JoinHandle` do escritor á lista das sesións pechadas, con [`keep_closing`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions); `if let Some(writer)` cólleo se aínda está, e sempre está, porque só o colle o `Drop`. Non espera por nada ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)), nin polo fío escritor nin polo lector: despois do `Drop`, Rust destrúe os campos na orde na que se declaran; a entrada só solta a súa referencia ao estado, que garda desde o M3 o `JoinHandle` do lector, e o do escritor xa non está. Quen queira agardar polo escritor faino despois, con `wait_for_closed_sessions`, coma meiga antes de saír. Ata a subfase 2.1, o `Drop` marcaba e espertaba el mesmo, a través de `self.input.shared`; desde a 2.2, iso está en `Input::close`, porque tamén o necesita `spawn` (desde o M3, [`spawn_in`](#spawn_in-e-creation)) cando non pode crear o fío lector. `close` é privada, pero vese desde todo o módulo.

### As sesións pechadas: `CLOSING`, `keep_closing` e `wait_for_closed_sessions`

```rust
/// The writer threads of the sessions that were closed, which end once
/// their sessions have ended: [`wait_for_closed_sessions`] waits for them.
/// The ones that have ended leave the list each time that another one comes.
static CLOSING: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

/// Keeps the writer thread of a session that was closed.
fn keep_closing(writer: JoinHandle<()>) {
    let mut closing = CLOSING.lock().unwrap_or_else(PoisonError::into_inner);
    closing.retain(|writer| !writer.is_finished());
    closing.push(writer);
}

/// Waits until the sessions that were closed have ended: until the writer of
/// each one has seen ConPTY close the output and the program end or, if the
/// session got stuck, has ended the programs of its job, or, if it was
/// closed while its program started, has started it and closed it, or has
/// not started it; and then the reader of each one has told how the session
/// ended, and has ended too, and so has the thread that closed its
/// pseudoconsole, if it had one. If a session ended on its own, its programs
/// that are not in its console, such as a window that its shell opened, go
/// on. Call it before the process exits, once no thread closes more
/// sessions: when a process exits, its threads end with it, a session that
/// got stuck would stay so for ever, with its programs and its ConPTY, and
/// a thread of a session that ends in the middle of the heap would keep the
/// process from ending (ADR 0026).
///
/// It waits as long as the sessions take: a session ends at once, or when
/// its programs handle `CTRL_CLOSE_EVENT`, or [`CLOSE_TIMEOUT_MS`] after the
/// last of them ended, if it gets stuck; and the writer of a session that
/// starts its program in a folder of the network that does not answer goes
/// on until Windows gives up (ADR 0036).
pub fn wait_for_closed_sessions() {
    let writers = mem::take(&mut *CLOSING.lock().unwrap_or_else(PoisonError::into_inner));
    for writer in writers {
        // A writer that panicked has nothing left to wait for: the panic
        // message has already told why.
        let _ = writer.join();
    }
}
```

Desde o M2. A lista dos fíos escritores das sesións que se pecharon, e a función que agarda por eles antes de que saia o proceso ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisións 1, 2 e 4). Cando sae un proceso, Windows remata no momento os seus outros fíos, sen deixalos acabar ([Tecnoloxías › O fin dun proceso e dos seus fíos](../tecnoloxias.md#61-o-fin-dun-proceso-e-dos-seus-fíos)): o escritor dunha sesión pechada morrería no medio da súa espera, e unha sesión bloqueada quedaría así para sempre, co seu ConPTY e os seus programas. Ata a 2.8 pasaba ao pechar meiga, e ninguén podía agardar polos escritores: `spawn` soltaba os seus `JoinHandle`. Desde o M3, como o escritor é quen crea a sesión, a lista agarda tamén polas sesións que se pecharon mentres se creaban, sen nada máis ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 3). Desde a subfase 4.5, cada escritor agarda tamén polo seu lector e, co ConPTY de Windows, polo fío que pecha a súa pseudoconsola, antes de rematar, así que a función agarda tamén por eles ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader), [ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9).

- **`CLOSING`** é unha lista para todo o proceso (`static`), cos escritores das sesións de calquera `Conpty`. Vai nun `Mutex`, porque as sesións pódense pechar desde calquera fío. `Mutex::new` e `Vec::new` son `const fn`, así que o `static` ten o seu valor desde que arranca o programa, sen inicializalo despois. Cóllese aínda que estea envelenado (`PoisonError::into_inner`), coma o estado dunha sesión ([`Shared::lock`](#shared-state-e-pseudoconsole)): un *panic* noutro fío mentres a tiña non debe deixar sen agardar as sesións da lista.
- **`keep_closing`** garda o escritor dunha sesión que se pecha: chámana o `Drop` do [`Pty`](#pty) e, cando non pode crear o fío lector, `spawn` (desde o M3, [`spawn_in`](#spawn_in-e-creation)). Antes, quita da lista os escritores que xa remataron: `retain` deixa só os elementos para os que o *closure* devolve `true`, e `is_finished` di, sen agardar, se xa voltou a función do fío. Destruír o `JoinHandle` dun fío que rematou só pecha o seu *handle*. Así, a lista non medra co uso, aínda que se abran e se pechen tabs todo o día: garda os escritores que seguían traballando cando chegou o último, e o último. Un escritor que remata segue nela, co seu *handle*, ata que se pecha outra sesión ou alguén agarda polas sesións pechadas (decisión 4). Dentro do *closure*, `writer` é cada elemento da lista, e tapa o parámetro co mesmo nome, que despois vai á lista con `push`.
- **`wait_for_closed_sessions`**, pública, agarda polos escritores da lista. Un escritor remata cando remata a súa sesión, ao pecharse a saída e rematar o programa, ou cando a remata el, porque se bloqueou ([`wait_for_end`](#a-espera-do-fin-wait_for_end)); e, desde a 4.5, coma di o comentario, despois de que o lector da sesión conte como rematou, e remate tamén ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)), e de que remate o fío que pechou a súa pseudoconsola, se o tiña, un segundo como moito ([`wait_for_closer`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Desde o M3, coma di o comentario, tamén cando a sesión se pechou mentres arrancaba o seu programa: o escritor arrancouno e pechouno, coma calquera sesión, ou non o arrancou, e entón remata en canto pecha a pseudoconsola, se a creou. Coma di o comentario, se a sesión rematou soa, os seus programas que non están na súa consola, coma unha xanela que abriu a súa shell, seguen: o escritor non agarda por eles, e o *job* non remata nada ao pecharse. `mem::take` cólleos todos e deixa unha lista baleira no seu sitio, co `Mutex` collido só nesa instrución: o `MutexGuard` que devolve `lock` é temporal, e destrúese ao final dela. Despois agarda por cada un con `join`, que volta no momento se o fío xa rematou: os escritores traballan á vez, así que agarda o que tarde a sesión máis lenta, e non a suma de todas. `join` dá un erro se o fío rematou cun *panic*, e `let _ =` ignórao: coma di o comentario, a mensaxe do *panic* xa dixo por que, e xa non hai nada que agardar.
- **Cando.** Coma di o seu comentario, antes de que saia o proceso, cando xa ningún fío pecha máis sesións: unha sesión que se pecha despois de `take` queda na lista para a seguinte chamada, e esta xa non agarda por ela. meiga chámaa en [`main`](meiga.md#cratesmeigasrcmainrs), cando volta `run`, coa xanela e as tabs xa destruídas; o [exemplo](#cratesmeiga-winexamplesconptyrs), desde a 4.5 no seu fío principal, despois de pechar a súa sesión, e ata a 4.4 no seu fío lector, antes de saír co código do programa; e unha das [probas de integración](#cratesmeiga-wintestsconptyrs), no programa axudante que sae. Desde a 4.5, non se pode chamar desde o fío lector dunha sesión pechada: o seu escritor está na lista, e agarda por ese fío, que agardaría por el, para sempre. Por iso, desde a 4.5, o exemplo xa non agarda desde o seu lector ([máis abaixo](#cratesmeiga-winexamplesconptyrs)).
- **Canto agarda.** O que tarden as sesións, sen límite (decisión 2), coma di o comentario: unha sesión que se pecha normalmente remata no momento; un programa que atende `CTRL_CLOSE_EVENT` pode levar ata 5 s, e Windows pídello aos programas dun en dun; e unha sesión bloqueada remata 10 s despois do último dos seus programas que rematou. Desde o M3, unha sesión pechada mentres se creaba fai agardar tamén o que tarde Windows en rematar de crear a pseudoconsola ou o programa que xa estaba a crear. Só non acabaría se o propio escritor quedase bloqueado: en `WriteFile`, se o ConPTY deixase de ler a entrada, ou no peche do ConPTY de Windows anterior a Windows 11 24H2, se Windows non puidese crear o fío do peche ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), consecuencias). Ese peche, que agarda a que remate o ConPTY, xa non o bloquea, porque vai nun fío propio ([`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all), decisión 6). Desde a 4.5, cada escritor agarda tamén o que tarde o seu lector en contar o fin e soltar o que ten, coma o terminal dunha tab co seu historial; e, se o ConPTY non pecha a saída, como moito 1 s máis, e remata sen o lector; e, co ConPTY de Windows, o que tarde o fío que pecha a pseudoconsola, outro segundo como moito. E, coma di o comentario desde a 4.5, o escritor dunha sesión que arranca o seu programa nun cartafol de rede que non responde segue ata que Windows se rende: `CreateProcessW` agarda pola rede, e unha sesión pechada mentres tanto non se nota ata que volta. Pasaba tamén antes, cun perfil nun cartafol así; desde a 4.5, o cartafol preferido dunha copia é o último da súa shell, que pode estar nunha unidade de rede ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all), [ADR 0036](../adr/0036-o-estado-de-cada-tab.md)).
- **Os lectores, a través dos escritores.** Ata a 4.4, non agardaba polos fíos lectores: un lector remata cando se pecha a saída, e cun ConPTY que non a pechase nunca, coma o dun programa que saíu do *job* e se bloqueou ao conectarse, agardaría para sempre. Desde a 4.5, agarda por eles a través dos escritores: cada escritor agarda polo seu lector só se o ConPTY pecha a saída nun segundo ([`OUTPUT_TIMEOUT_MS`](#constantes-e-tipos)); se non, o lector segue en `ReadFile`, onde non estorba a saída do proceso. O escritor segue sendo quen asegura que a sesión remata (decisión 1). Desde a 4.5, agarda igual polos fíos `conpty close`, que pechan as pseudoconsolas do ConPTY de Windows, un segundo como moito ([`CLOSER_TIMEOUT_MS`](#constantes-e-tipos)): cada un remata cando remata o seu ConPTY, e un que segue agardando por el non estorba a saída do proceso. Ata a 4.5, tampouco agardaba por eles.
- **Unha lista ao lado das sesións.** Pechar unha sesión é soltar o seu `Pty`, e un `Drop` non pode devolver nada; ademais, cada sitio que pecha sesións tería que gardar o seu escritor. A lista vale para calquera programa que use as sesións, coma o exemplo e as probas (ADR 0026, alternativas).

### A prioridade do fío lector: `Priority` e `set_reader_priority`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    /// The one of the threads of a program, such as the one of its windows:
    /// the one with which the thread starts.
    Normal,
    /// One step below (`THREAD_PRIORITY_BELOW_NORMAL`): when the processor
    /// is busy, the threads with the normal priority run first, but Windows
    /// still lets it run from time to time, so it never stops for good.
    BelowNormal,
}

pub fn set_reader_priority(&self, priority: Priority) -> Result<(), Error> {
    let value: THREAD_PRIORITY = match priority {
        Priority::Normal => THREAD_PRIORITY_NORMAL,
        Priority::BelowNormal => THREAD_PRIORITY_BELOW_NORMAL,
    };
    // The session gives it its reader before it gives the `Pty`.
    let Some(reader) = self.input.shared.reader.get().and_then(Option::as_ref) else {
        return Ok(());
    };
    if unsafe { SetThreadPriority(reader.as_raw_handle(), value) } == FALSE {
        return Err(Error::last("SetThreadPriority"));
    }
    Ok(())
}
```

Desde a subfase 2.2. A prioridade coa que corre o fío lector dunha sesión, o que lle dá a saída do programa ao seu [`Output`](#output), e o método do [`Pty`](#pty) que a cambia. meiga baixa a do fío lector dunha tab que non se ve, e volta subila cando se mostra e, un momento, cada vez que a xanela colle o *lock* do terminal da tab oculta ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md), [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)): coa máquina ocupada, a saída das tabs ocultas non lle quita o procesador á da tab que se ve nin á interface. Non aforra CPU: o fío analiza a mesma saída, só que despois ca os outros se o procesador está ocupado. Como reparte Windows o procesador entre os fíos segundo a súa prioridade explícase en [Tecnoloxías › A prioridade dos fíos](../tecnoloxias.md#54-a-prioridade-dos-fíos-setthreadpriority).

- **Dúas prioridades.** `Normal` é a dos fíos dun programa, coma o da súa xanela, e a coa que empeza calquera fío novo, tamén o lector. `BelowNormal` está un paso por debaixo: coa máquina ocupada, os fíos coa prioridade normal corren primeiro, pero Windows segue deixándoo correr de cando en vez, así que nunca se para de todo. Con procesadores libres, corre coma antes. meiga non usa outras: cunha máis baixa, coma `THREAD_PRIORITY_LOWEST` ou `THREAD_PRIORITY_IDLE`, o fío lector dunha tab oculta podería quedar moito tempo sen correr coa máquina ocupada, e as respostas ao seu programa atrasaríanse, ou a súa tubaxe encheríase e pararía o programa ([`Output`](#output), [ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md)).
- **Un tipo propio.** `Priority` só ten as dúas prioridades que usa meiga, e os números de Windows quedan dentro do módulo, coma os cursores da xanela con [`Pointer`](#windowset_pointer-e-pointer): o programa, que non depende de `windows-sys`, escolle unha sen ver ningún, e non pode pedir outra. Deriva os mesmos *traits* ca `Pointer`: cópiase ao pasala, móstrase nas mensaxes de diagnóstico e compárase.
- **O número de Windows.** O `match` dá o número de cada prioridade, un `THREAD_PRIORITY`, que en `windows-sys` é un `i32`: `THREAD_PRIORITY_NORMAL` é 0, e `THREAD_PRIORITY_BELOW_NORMAL`, -1. Son relativos á clase de prioridade do proceso: -1 é un punto menos ca os fíos de meiga coa prioridade normal.
- **O *handle* do fío.** `SetThreadPriority` recibe o *handle* do fío. Desde o M3, o `JoinHandle` do lector está no estado da sesión, nun `OnceLock` ([`Shared`](#shared-state-e-pseudoconsole)), e `get` dáo; desde a 4.5, dentro dun `Option`, que `and_then(Option::as_ref)` converte nunha referencia ao `JoinHandle`; ata a 2.10, gardábao o propio `Pty` (`self.reader`). `reader.as_raw_handle()` dá o *handle*: un `JoinHandle` implementa `AsRawHandle`, coma os `OwnedHandle` do resto do módulo, e dá o *handle* de Windows do fío sen pechalo nin soltalo. Ese *handle* é o que devolveu `CreateThread` ao crear o fío, con todos os dereitos de acceso, entre eles `THREAD_SET_INFORMATION`, o que pide `SetThreadPriority`; e o `JoinHandle` mantéño aberto mentres vive, tamén despois de que remate o fío. É o que di o comentario `// SAFETY:` do bloque `unsafe`.
- **Desde o principio da sesión**, desde o M3. O lector lánzase coa sesión, antes de que arranque o programa, e agarda a súa saída: coma di o comentario do método, a prioridade vale tamén antes de que arranque o programa, e o primeiro bloque xa chega con ela. Unha tab que se oculta mentres se abre, ou que se reinicia oculta, recibe a prioridade baixa desde a primeira saída do seu programa ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 2). Coma di o outro comentario, `spawn_in` garda o lector no estado antes de devolver o `Pty`, así que `get` sempre o dá, e, desde a 4.5, nun `Some`: un `Pty` só existe se o lector arrancou; se algún día non o dese, o *let-else* voltaría con `Ok(())`, sen facer nada, coma cun lector que xa rematou.
- **Desde calquera fío, no momento.** Recibe `&self`, coma `write`, e pódese chamar desde calquera fío: en meiga, chámaa o da interface. O cambio vale no momento, tamén mentres o fío lector lle está a dar un bloque ao seu `Output` ou mentres dorme en `ReadFile`: o fío non ten que facer nada, nin o nota.
- **O que devolve.** `Ok(())` se Windows cambiou a prioridade, ou o erro de `SetThreadPriority` (`Error::last`) se devolve `FALSE`, o 0 dos `BOOL` de Windows. Co *handle* do propio fío e unha das dúas prioridades, non hai motivo para que falle. O programa non fai nada co erro: o fío lector quedaría coa prioridade que tiña, que só cambia canto tarda en correr coa máquina ocupada ([Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)).
- **Cando o fío lector xa rematou.** O *handle* segue aberto, porque o garda o `JoinHandle` mentres vive o estado da sesión, polo menos ata que se destrúe o `Pty`, e para Windows o fío segue existindo mentres teña algún *handle* aberto, aínda que xa non corra. `SetThreadPriority` non falla con ese *handle*: Windows apunta a prioridade nova, e `GetThreadPriority` mesmo a dá despois, pero o fío xa non vai correr, así que a chamada non fai nada que se note, e `set_reader_priority` devolve `Ok(())`. Quen a chama non ten que saber se a sesión xa rematou: o programa cambia a prioridade dunha tab cuxo programa rematou igual ca a das outras. A [proba de integración](#cratesmeiga-wintestsconptyrs) chámaa cunha sesión que xa rematou e, desde o M3, outra chámaa antes de que arranque o programa.
- **Subir antes de coller o *lock*.** A xanela nunca espera por un fío lector de menos prioridade ca ela. O fío lector colle o *lock* do terminal da súa tab con cada bloque e, antes de collelo ela, a xanela dálle a prioridade normal:
  - **Ao mostrar unha tab,** o seu lector sobe á normal antes de que a vista colla o *lock* do seu terminal, e o da tab que se oculta baixa despois.
  - **Mentres unha tab está oculta,** a xanela tamén colle un momento o *lock* do seu terminal, para rematar á súa hora a actualización sincronizada que deixase aberta o seu programa: cando o seu lector avisa, cando vence a hora límite e despois dunha caixa de mensaxe, que fai perder os avisos. Entón sobe o lector á normal mentres ten o *lock*, e volta baixalo en canto o solta. Así, unha tab oculta só ten a prioridade normal mentres a xanela ten o *lock*.

  Se o lector tivese o *lock* cunha prioridade máis baixa, a xanela esperaría por un fío que, coa máquina ocupada, Windows deixa para despois: unha **inversión de prioridades**. Windows non a pode arranxar só, porque o `Mutex` da biblioteca estándar de Rust non sabe que fío o ten; explícase en [Tecnoloxías › A prioridade dos fíos](../tecnoloxias.md#54-a-prioridade-dos-fíos-setthreadpriority). O programa faino en `Tab::learn`, e ao mostrar unha tab ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md), [Código › meiga › `tabs.rs`](meiga.md#cratesmeigasrctabsrs)).
- **Só o fío lector.** O fío escritor segue coa prioridade normal, e os procesos da sesión, o ConPTY e o programa, coa súa: o programa pode estar a facer algo que se espera aínda que non se vexa, coma unha compilación, e meiga só decide sobre os seus fíos ([ADR 0019](../adr/0019-varias-sesions-e-tabs-en-segundo-plano.md)).

### `Input`

```rust
#[derive(Clone)]
pub struct Input {
    shared: Arc<Shared>,
}

impl Input {
    pub fn write(&self, bytes: &[u8]) {
        let wake = {
            let mut state = self.shared.lock();
            if state.closing || state.finished || bytes.is_empty() {
                return;
            }
            state.input.extend_from_slice(bytes);
            // If there was input already, the writer has been woken up for
            // it and has not taken it yet.
            state.input.len() == bytes.len()
        };
        if wake {
            self.shared.wake();
        }
    }

    pub fn resize(&self, size: GridSize) -> Result<(), Error> {
        let size = coord(size, "ResizePseudoConsole")?;
        let mut state = self.shared.lock();
        if state.closing || state.finished {
            return Ok(());
        }
        state.size = size;
        let Some(console) = state.console.as_ref() else {
            return Ok(());
        };
        let result = unsafe { (console.resize)(console.handle, size) };
        if result < 0 {
            return Err(Error::hresult("ResizePseudoConsole", result));
        }
        Ok(())
    }

    fn close(&self) {
        {
            let mut state = self.shared.lock();
            state.closed_early = !state.connected;
            state.closing = true;
        }
        self.shared.wake();
    }
}
```

Desde a subfase 1.6. A entrada dunha sesión: o que lle envía bytes ao programa, desde calquera fío. Ata a 1.5 só podía escribir o dono do `Pty`; agora escriben tamén o fío lector, coas respostas ás preguntas do programa ([`Output`](#output)), e a vista do terminal de meiga, coa súa copia ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)). Desde a 1.9, tamén cambia o tamaño da pseudoconsola (`resize`), e desde a 2.2 pecha a sesión (`close`), pero esta última só para o propio módulo. Desde o M3, `write` e `resize` valen tamén mentres o escritor crea a pseudoconsola e o programa: a entrada e o tamaño agardan no estado ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 2).

- Só garda un **`Arc<Shared>`**, o estado da sesión ([`Shared`](#shared-state-e-pseudoconsole)). Un `Arc` (*atomically reference counted*) é un punteiro a un valor que se comparte entre fíos: conta cantas copias hai del, e libera o valor cando desaparece a última. Clonar a `Input` (`#[derive(Clone)]`) só copia o punteiro e suma 1 ao contador: é barato, e todas as copias escriben na mesma entrada.
- Pódese pasar a outro fío e usar desde varios á vez (é `Send` e `Sync`), porque `Shared` só ten *handles* e un `Mutex`: o compilador dedúceo só, sen ningún `unsafe`.
- Cada copia mantén vivo o `Shared`, cos seus *handles*, ata que se destrúe; pero non mantén aberta a sesión (ver [`Pty`](#pty)).
- **`write`** non escribe na tubaxe: engade os bytes á entrada pendente e esperta o fío escritor, que os envía. Así, quen chama nunca se bloquea, aínda que o programa tarde en ler. Para o fío lector, que escribe as respostas, é aínda máis importante ca para a xanela: se esperase pola tubaxe de entrada, deixaría de ler a saída mentres tanto.
- Só esperta o fío se a entrada estaba baleira. Se xa había entrada, o fío xa está avisado e aínda non a colleu: levará todo xunto. Ao pegar un texto grande ou ao teclear moi rápido, afórrase un `SetEvent` por cada anaco.
- `wake` chámase cando o `Mutex` xa está solto, ao rematar o bloque entre chaves: o fío escritor, ao espertar, colle o `Mutex`, e así non o atopa ocupado.
- Cando a sesión se está a pechar ou xa rematou, `write` non fai nada: non hai a quen enviarllo. Tampouco cando non hai bytes, que só espertarían o fío escritor para nada. Desde o M3, coma di o seu comentario, tampouco se o programa non arrancou: [`Shared::fail`](#shared-state-e-pseudoconsole) marca `finished` en canto o escritor apunta por que, antes de que o diga o lector.
- **Mentres arranca o programa**, desde o M3, `write` garda os bytes coma sempre, e esperta o escritor, que aínda non os colle: está a crear a pseudoconsola ou o programa. O evento queda sinalado, e o escritor envíaos en canto arranca o programa ([`send_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)), coma di o comentario de `write`. O seu código non cambiou: o escritor é quen agora non colle a entrada ata que hai programa. Ata a 2.10 non facía falta, porque o programa xa arrancara cando voltaba `spawn`: mentres tanto, o que se tecleaba agardaba na cola da xanela.

Desde a subfase 1.9, **`resize`** cambia o tamaño da pseudoconsola ([Tecnoloxías › Cambiar o tamaño do ConPTY](../tecnoloxias.md#48-cambiar-o-tamaño-do-conpty-o-seu-reflow-e-a-pregunta-polo-cursor)):

- **O que fai o ConPTY.** Reparte o seu búfer ao ancho novo (*reflow*) e avisa ao programa, que pode mostrarse de novo para o tamaño novo. Ao terminal non lle escribe nada; pero, a seguinte vez que o programa pregunta onde está o cursor da consola, o ConPTY pregúntalle antes ao terminal onde está o seu (`ESC [ 6 n`), e espera a resposta ata 500 ms. En meiga, respóndea o terminal desde o fío lector, coma as outras preguntas ([`Output`](#output)).
- **Non espera polo ConPTY.** A función do ConPTY só escribe o tamaño novo na súa tubaxe de sinais, e volta: o ConPTY aplícao cando le a mensaxe. Por iso se pode chamar desde o fío da interface, e mesmo co *lock* do terminal collido: meiga cambia primeiro o tamaño do terminal e despois o da pseudoconsola, sen soltar ese *lock*, para que ningunha saída do programa da sesión chegue entre os dous ([ADR 0016](../adr/0016-o-historial-o-tamano-e-o-zoom.md), [Código › meiga › `view.rs`](meiga.md#cratesmeigasrcviewrs)).
- **Co `Mutex` do estado.** A pseudoconsola está no estado da sesión desde que a crea o fío escritor, desde o M3, ata que a colle para pechala, co mesmo `Mutex` ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). `resize` chama a función mentres ten ese `Mutex`, así que a pseudoconsola segue aberta durante a chamada. Como a función non espera, o `Mutex` está collido pouco tempo, e quen escribe desde outro fío non queda esperando polo ConPTY. `as_ref` dá unha referencia á pseudoconsola, sen sacala do estado.
- **Cando non fai nada.** Se a sesión se está a pechar (`closing`), ou xa rematou (`finished`), `resize` non fai nada, coma `write`, e devolve `Ok`: xa non hai a quen avisar.
- **Antes da pseudoconsola**, desde o M3, garda o tamaño no estado (`size`) e, se aínda non hai pseudoconsola, volta con `Ok` sen chamar ao ConPTY: coma di o seu comentario, mentres o escritor crea a pseudoconsola, garda o tamaño, e a pseudoconsola recíbeo en canto existe. O escritor créaa co último tamaño que recibiu a sesión ou, se chega outro mentres a crea, dállo en canto a ten ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Despois, `resize` chama ao ConPTY coma sempre, e o tamaño que segue gardando xa non o le ninguén. Ata a 2.10, `let Some(console) = state.console.as_ref().filter(|_| !state.closing)` facía as dúas comprobacións á vez: sen pseudoconsola, ou pechándose a sesión, non facía nada; e non faltaba a pseudoconsola ata que o escritor a collía para pechala, e marcaba `finished`. Desde o M3, `closing` e `finished` míranse antes, e a falta da pseudoconsola quere dicir que aínda se está a crear. `state` é mutábel (`let mut`), porque garda o tamaño.
- **Os erros.** Primeiro, [`coord`](#os-axudantes-coord-null_terminated-environment_block-invalid_input-event-job-e-pipe) comproba que o tamaño cabe nun `COORD`, co nome `ResizePseudoConsole` para a mensaxe. Despois, un `HRESULT` negativo é un erro, coma ao crear a pseudoconsola ([`Error::hresult`](#cratesmeiga-winsrcerrorrs)). meiga non fai nada co erro: o programa da sesión queda co tamaño de antes, e o seu texto pode verse mal ata o seguinte cambio.

Desde a subfase 2.2, **`close`** pecha a sesión sen esperar: marca `closing` e esperta o fío escritor, que pecha a pseudoconsola ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)) ou, desde o M3, coma di o seu comentario, se aínda non a creou, xa non a crea, e se aínda non arrancou o programa, xa non o arranca. Era o código do `Drop` do [`Pty`](#pty), e pasou eiquí porque tamén o necesita `spawn` (desde o M3, [`spawn_in`](#spawn_in-e-creation)), cando non pode crear o fío lector e aínda non ten un `Pty` que destruír.

- **Privada.** Non leva `pub`: só a chaman o `Drop` do `Pty` e `spawn_in`. Quen ten unha copia da entrada pode escribir e cambiar o tamaño, pero non pechar a sesión, que é cousa do dono do `Pty` (ver [`Pty`](#pty)).
- **A conexión, no momento do peche.** Desde o M3, apunta tamén se o lector xa vira a conexión do programa (`closed_early`, se non a vira), baixo o mesmo *lock* co que o lector a apunta ([`note_connection`](#shared-state-e-pseudoconsole)): coma di o seu comentario, conta o que vira cando se pecha a tab, e non o que vise cando o escritor chega ao peche, que dependería de cando corre o escritor ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 8). Unha sesión pechada así remata os seus programas en canto o lector ve conectarse o programa.
- **O *lock*, só para marcar.** As dúas asignacións van nun bloque entre chaves, co `MutexGuard` dentro: o bloque solta o `Mutex` ao rematar. Así, `wake` chámase co `Mutex` xa solto, coma en `write`, e o fío escritor, ao espertar, non o atopa ocupado. Ata o M3 era unha soa instrución, `self.shared.lock().closing = true;`, co `MutexGuard` coma valor temporal.
- **Despois.** `write` e `resize` xa non fan nada, porque miran `closing`, e o fío escritor, ao espertar, atópao e sae do seu bucle, aínda que quede entrada sen enviar. Desde o M3, se aínda está a crear a sesión, mírao antes e despois de crear a pseudoconsola, e non arranca o programa ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)); se `close` chega mentres o escritor arranca o programa, `CreateProcessW` remata igual, e o escritor atopa `closing` en canto espera pola entrada, agarda a que o programa se conecte e remátao.

### `Shared`, `State` e `PseudoConsole`

```rust
struct Shared {
    event: OwnedHandle,
    output_closed: OwnedHandle,
    connected: OwnedHandle,
    process: OnceLock<Process>,
    reader: OnceLock<Option<JoinHandle<()>>>,
    job: OwnedHandle,
    state: Mutex<State>,
}

struct Process {
    handle: OwnedHandle,
    id: u32,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        // Every change to the state is a single assignment, a swap, an
        // append or a take: a panic cannot leave it half done.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wake(&self) {
        unsafe { SetEvent(self.event.as_raw_handle()) };
    }

    fn close_output(&self) {
        unsafe { SetEvent(self.output_closed.as_raw_handle()) };
    }

    fn note_connection(&self) {
        // Under the lock: a close sees it or not, as a whole.
        self.lock().connected = true;
        unsafe { SetEvent(self.connected.as_raw_handle()) };
    }

    fn wait_until_connected(&self, process: &Process) -> bool {
        let handles = [
            self.connected.as_raw_handle(),
            process.handle.as_raw_handle(),
            self.output_closed.as_raw_handle(),
        ];
        let woken =
            unsafe { WaitForMultipleObjects(3, handles.as_ptr(), FALSE, CONNECT_TIMEOUT_MS) };
        // Of the objects that are signalled, it gives the first one.
        woken == WAIT_OBJECT_0
    }

    fn fail(&self, error: Error) {
        let mut state = self.lock();
        state.failure = Some(error);
        state.finished = true;
    }

    fn programs(&self) -> Vec<OwnedHandle> {
        // The list starts with two counts, and the identifiers follow.
        let header = mem::offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList)
            / mem::size_of::<usize>();
        let mut capacity = 64;
        // The job can gain programs between two tries.
        for _ in 0..4 {
            let mut list = vec![0_usize; header + capacity];
            let listed = unsafe {
                QueryInformationJobObject(
                    self.job.as_raw_handle(),
                    JobObjectBasicProcessIdList,
                    list.as_mut_ptr().cast(),
                    u32::try_from(mem::size_of_val(list.as_slice())).unwrap_or(u32::MAX),
                    ptr::null_mut(),
                )
            } != 0;
            let (assigned, returned) = unsafe {
                let counts = list.as_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>();
                (
                    (*counts).NumberOfAssignedProcesses as usize,
                    (*counts).NumberOfProcessIdsInList as usize,
                )
            };
            if listed && returned >= assigned {
                let ids = list.get(header..header + returned).unwrap_or_default();
                return ids.iter().filter_map(|&id| open_to_wait(id)).collect();
            }
            capacity = assigned.max(capacity) * 2;
        }
        Vec::new()
    }

    fn terminate(&self) {
        unsafe { TerminateJobObject(self.job.as_raw_handle(), KILLED_EXIT_CODE) };
    }
}

#[derive(Default)]
struct State {
    input: Vec<u8>,
    closing: bool,
    connected: bool,
    closed_early: bool,
    finished: bool,
    console: Option<PseudoConsole>,
    size: COORD,
    failure: Option<Error>,
    fell_back: bool,
}

struct PseudoConsole {
    handle: HPCON,
    close: CloseFn,
    resize: ResizeFn,
    may_wait: bool,
}

impl Drop for PseudoConsole {
    fn drop(&mut self) {
        unsafe { (self.close)(self.handle) };
    }
}
```

- **`Shared`** é o que comparten o `Pty`, as copias da súa entrada e os dous fíos, nun `Arc`, que o mantén vivo ata que desaparece a última referencia, sexa cal sexa. Leva:
  - `event`, o evento que esperta o fío escritor. É de reinicio automático ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)): cada `SetEvent` espértao unha vez.
  - `output_closed`, o evento co que o fío lector avisa de que se pechou a saída. É de reinicio manual: unha vez sinalado, sígueo estando.
  - **`connected`**, desde o M3, o evento co que o fío lector avisa de que o programa se conectou á pseudoconsola: de que o ConPTY escribiu [`CONNECTED`](#constantes-e-tipos). Tamén de reinicio manual, e créao `spawn_in`, coma os outros dous.
  - **`process`**, o programa, desde o M3 nun [`OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html): coma di o seu comentario, que o extracto omite, está nel unha vez que o escritor o arranca; ata entón, o `OnceLock` está baleiro, e para sempre se o programa non arranca. O escritor pono unha vez ([`started`](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)), e calquera fío o le sen coller o `Mutex`: `get` dá `None` ata entón, e despois sempre o mesmo `&Process`, que vive tanto coma o `Shared`. Ata a 2.10 era o *handle* do proceso (`OwnedHandle`), que xa existía cando `spawn` creaba o `Shared`.
  - **`reader`**, desde o M3, o `JoinHandle<()>` do fío lector, tamén nun `OnceLock`, que enche `spawn_in` en canto o lanza ([`keep_reader`](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)); desde a 4.5, nun `Option`, `None` se non se puido lanzar, coma di o seu comentario, que o extracto omite: así o escritor, que agarda a que estea, sabe que non hai lector. É o que devolveu `thread::Builder::spawn` ao crear o fío: `()` porque a función do fío, `read_output`, non devolve nada. Ninguén fai `join` con el: só se usa o *handle* de Windows do fío, que o `JoinHandle` mantén aberto, para cambiarlle a prioridade ([`set_reader_priority`](#a-prioridade-do-fío-lector-priority-e-set_reader_priority)), desde o M3 para poñerlle o nome e, desde a 4.5, para que o escritor agarde por el ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)). Coma di o seu comentario, que o extracto omite, a súa prioridade pódese cambiar desde que empeza a sesión, e destruílo non agarda polo fío, que segue ata que se pecha a saída: só pecha o *handle*. Desde a subfase 2.2 gardábao o `Pty`; desde o M3 gárdao o estado, porque o necesita tamén o escritor, que só ten o estado, e destrúese con el, cando xa ninguén o usa. Ata a 2.1, `spawn` destruíao no momento, e o fío lector quedaba solto desde o principio, coma o escritor ata a 2.8, cuxo `JoinHandle` se destruía ao final de `spawn`.
  - `job`, o *job* da sesión.
  - `state`, o estado, nun `Mutex`.
- **`Process`**, desde o M3, é o programa dunha sesión: o *handle* do seu proceso, que se pecha só (`OwnedHandle`), e o seu número. Dáo [`start`](#start-e-attributes), e gárdao o escritor no estado. Ata a 2.10, `start` devolvía os dous nunha tupla, `(OwnedHandle, u32)`.
- `lock` colle o `Mutex` aínda que estea envelenado (`PoisonError::into_inner`): coma di o seu comentario, cada cambio do estado é unha soa asignación, un intercambio, un engadido ou un `take`, e un *panic* non o pode deixar a medias.
- `wake` e `close_output` sinalan os dous eventos, e **`note_connection`**, desde o M3, o terceiro: antes, co *lock*, marca no estado que o programa se conecta (`connected`). Coma di o seu comentario, un peche ve a conexión enteira ou non a ve: `Input::close`, co mesmo *lock*, decide por iso se a sesión se pecha antes de que o programa se conecte ([`Input`](#input)). O lector chámaa unha vez por sesión.
- **`wait_until_connected`**, desde o M3, é o que agarda o escritor cando a sesión se pechou antes de que o programa se conectase ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)): a que o programa se conecte á pseudoconsola, a que remate o programa ou a que remate o ConPTY, o primeiro dos tres (`FALSE`: non agarda polos tres), e como moito `CONNECT_TIMEOUT_MS`, 1 s. Devolve se se conectou: entre os obxectos sinalados, `WaitForMultipleObjects` dá o primeiro da lista, e o evento da conexión vai primeiro, así que un programa que se conectou e xa rematou tamén conta. Mentres tanto, coma di o seu comentario, que o extracto omite, o escritor mantén aberta a tubaxe da entrada, porque o ConPTY tamén toma coma un peche que se rompa. O programa vale na espera porque un proceso queda sinalado cando remata: un que remata sen conectarse non fai agardar nada. Na primeira versión do M3 agardaba en todos os peches, volta no momento se o programa xa se conectara, e non devolvía nada: despois o escritor pechaba coma sempre, e coa máquina ocupada o peche perdíase case sempre ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 8).
- **`fail`**, desde o M3, apunta no estado por que non arrancou o programa (`failure`), e marca a sesión como rematada (`finished`), co mesmo *lock*. Coma di o seu comentario, que o extracto omite, chámao o escritor, e o lector dío cando se pecha a saída ([`read_output`](#o-fío-lector-read_output-e-exit_code)); e desde entón a sesión xa non colle entrada nin tamaños, que non lle chegarían a ningún programa, tamén se o lector o di antes de que o escritor chegue a pechar a pseudoconsola, que é onde o escritor marca `finished` ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Na primeira versión do M3 só apuntaba o erro, e unha tecla que chegase nese intre quedaba no estado, sen ninguén que a enviase: atopouse ao documentar o código, e [unha proba](#probas-2) compróbao.
- **`keep_reader`** e **`started`**, desde o M3, gardan o lector e o programa no estado, e poñen o número do programa nos nomes dos fíos: explícanse á parte, [despois](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader). E **`wait_for_reader`**, desde a 4.5, a espera do escritor polo lector, ao final, tamén [á parte](#a-espera-do-lector-wait_for_reader).
- **`wait_for_end`**, a espera do fin da sesión, que chama o fío escritor despois de pechar a pseudoconsola, explícase á parte, [despois](#a-espera-do-fin-wait_for_end): o M2 reescribiuna.
- **`programs`** pídelle ao *job* a lista dos seus procesos (`JobObjectBasicProcessIdList`) e ábreos para esperar por eles. A lista é unha estrutura de tamaño variábel: dous contadores, os procesos que ten o *job* e os que caben na lista, e despois os identificadores. A memoria é un `Vec<usize>`, aliñado coma a estrutura, e `header` son as palabras que ocupan os dous contadores (`offset_of!` dá onde empezan os identificadores). Se non caben todos, volta probar cun búfer maior: o *job* pode ter algún programa máis entre dous intentos. Se nunca caben, ou Windows non dá a lista, devolve unha lista baleira, e `wait_for_end` remata o *job* se pasan 10 s sen que remate a sesión: sen programas apuntados, ningún lle dá máis tempo.
- **`terminate`** remata todos os procesos do *job* co código 1 (`TerminateJobObject`). O ConPTY non está no *job*: arráncao meiga, antes ca o programa.
- **`State`**: a entrada que o fío escritor aínda non colleu, desde o M3 tamén a que se escribiu mentres arrancaba o programa; `closing`, se se pechou a sesión; `finished`, se o fío escritor xa pechou a pseudoconsola ou, desde o M3, se o programa non arrancou; e a pseudoconsola, desde que a crea o fío escritor, desde o M3, ata que a colle para pechala. Mentres está eiquí, desde a subfase 1.9, [`Input::resize`](#input) pode cambiarlle o tamaño, co `Mutex` collido. Desde o M3, coma din os seus comentarios, que o extracto omite, leva ademais:
  - **`connected`**, se o lector xa viu `CONNECTED`, e **`closed_early`**, se a sesión se pechou antes: entón o escritor remata os programas en canto o lector a ve. Ponos `note_connection` e `Input::close`.
  - **`size`**, o tamaño da pseudoconsola: o último que recibiu a sesión, que é tamén co que a crea o escritor. Gárdao `Input::resize`, nun `COORD`, coma o recibe o ConPTY.
  - **`failure`**, por que non arrancou o programa, ata que o di o lector: un `Option<Error>`, que enche `fail`, e que o lector baleira con `take`.
  - **`fell_back`**, desde a 4.5: o escritor arrancou o programa no cartafol do seu `Command`, porque non puido arrancalo no preferido ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). O lector míraa só se o programa non arrancou, para dicirllo ao `Output` antes do fallo ([`read_output`](#o-fío-lector-read_output-e-exit_code), [ADR 0036](../adr/0036-o-estado-de-cada-tab.md)).

  `#[derive(Default)]` dá o estado inicial: sen entrada, os catro a `false`, sen pseudoconsola, cun tamaño de 0 × 0 e sen fallo, e, desde a 4.5, sen volta ao cartafol do `Command`. `spawn_in` pon o tamaño ao crealo, e o resto vén do `Default` (`..State::default()`). Ata a 2.10, `spawn` poñía a pseudoconsola, que xa creara, e o estado non tiña tamaño nin fallo.
- **`PseudoConsole`** garda o `HPCON` e as funcións do mesmo ConPTY que o creou: a que o pecha e, desde a subfase 1.9, a que lle cambia o tamaño. Péchase ao destruílo (`Drop`): así péchase unha vez e sempre, tamén cando algo falla.
- **`may_wait`**, desde o M2, di se pechala pode agardar a que remate o ConPTY: o seu comentario, que o extracto omite, di que o fai o peche de Windows antes de Windows 11 24H2. Pono `create`, o método privado de `Conpty` que crea as pseudoconsolas, desde o M3 para o escritor ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)), e ata a 2.10 para [`spawn`](#conptyspawn): `true` co ConPTY de Windows (`matches!(self.source, Source::System)`) e `false` co empaquetado, que volta sempre no momento. Decide en que fío se pecha: [`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all) ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 6). meiga non mira a versión de Windows: co de Windows desde 24H2 tamén é `true`, e o seu peche só leva un fío curto.

### Os nomes dos fíos: `keep_reader`, `started`, `name_thread` e `name_reader`

```rust
/// Keeps the reader thread, which the thread that started the session
/// created after the writer, or `None` if it could not create it. If the
/// program has already started, it gives the reader the number of its
/// process, as [`Shared::started`] does: under the lock, one of them
/// always sees the other.
fn keep_reader(&self, reader: Option<JoinHandle<()>>) {
    let reader = self.reader.get_or_init(|| reader);
    let _state = self.lock();
    if let (Some(reader), Some(process)) = (reader, self.process.get()) {
        name_reader(reader, process.id);
    }
}

/// Notes, on the writer thread, that the program started, and gives the
/// writer and the reader the number of its process in their names,
/// which only had the kind of the thread until now: the checks and the
/// profiles of Windows find them by it. The names come first, under the
/// lock: whoever sees the program through the session, as
/// [`Pty::process_id`] does, sees the name of the writer, and the one
/// of the reader unless the reader has not started yet: the standard
/// library gives it its own name as it starts, and then the reader
/// takes the number again ([`read_output`]). Windows shows the process
/// of the program earlier, as soon as it is created.
fn started(&self, process: Process) -> &Process {
    let _state = self.lock();
    name_thread(
        unsafe { GetCurrentThread() },
        &format!("conpty writer {}", process.id),
    );
    if let Some(reader) = self.reader.get().and_then(Option::as_ref) {
        name_reader(reader, process.id);
    }
    self.process.get_or_init(|| process)
}

/// Gives `thread` the name `name`, which debuggers, the profiles of Windows
/// and the checks of meiga show. If it fails, the thread keeps the name that
/// it had.
fn name_thread(thread: HANDLE, name: &str) {
    let name = wide(name);
    unsafe { SetThreadDescription(thread, name.as_ptr()) };
}

/// Gives `reader`, the reader thread of a session, the number of the process
/// of its program.
fn name_reader(reader: &JoinHandle<()>, id: u32) {
    name_thread(reader.as_raw_handle(), &format!("conpty reader {id}"));
}
```

Desde o M3. Os dous fíos de cada sesión levan no nome o número do proceso do seu programa, que mostran os depuradores e os perfís de Windows: as comprobacións con xanela atopan así o fío lector de cada tab, para ler a súa prioridade, desde a subfase 2.2 ([Código › Ferramentas › `check-tabs.ps1`](ferramentas.md#toolscheck-tabsps1)). Ata a 2.10, `spawn` lanzaba os fíos despois de arrancar o programa, e `thread::Builder::name` xa lles daba o nome co número (`conpty writer 1234`). Desde o M3, os fíos lánzanse antes ca o programa, chamados só `conpty writer` e `conpty reader`, e reciben o número en canto o escritor arranca o programa ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 6, [Tecnoloxías › Crear os procesos fóra do fío da interface](../tecnoloxias.md#63-crear-os-procesos-fóra-do-fío-da-interface)). Desde a 4.5, entre `keep_reader` e `started` vai [`wait_for_reader`](#a-espera-do-lector-wait_for_reader), que se explica á parte.

- **`name_thread`** dálle un nome a un fío con `SetThreadDescription`, desde el mesmo ou desde outro: recibe o *handle* do fío e o nome, que pasa a UTF-16 rematado en 0 con [`wide`](#cratesmeiga-winsrclibrs). É o mesmo que fai a biblioteca estándar co nome de `thread::Builder::name`. Coma di o seu comentario, se falla, o fío queda co nome que tiña: o `HRESULT` que devolve ignórase, porque o nome só serve para velo. **`name_reader`** dálle ao lector o nome co número do programa, co *handle* do seu `JoinHandle`, coma `set_reader_priority`.
- **`started`** chámao o escritor en canto `start` arranca o programa ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Co *lock* do estado collido, ponse el mesmo o nome co número, co pseudo-*handle* do fío que chama (`GetCurrentThread`), un valor que Windows entende sempre coma «o fío que fai a chamada», e que non hai que pechar; pon o do lector, se xa está no estado; e por último garda o programa no estado (`get_or_init`), e devolve unha referencia a el. Coma di o seu comentario, os nomes van primeiro: quen ve o programa no estado, coma `Pty::process_id`, xa ve o nome do escritor, e o do lector se o lector xa arrancou; un lector que aínda non arrancou perde o nome cando a biblioteca estándar lle pon o seu, e cólleo outra vez ao empezar (ver máis abaixo). Windows mostra o proceso do programa antes, en canto se crea, así que unha comprobación que xa o ve pode non atopar aínda o lector co seu número: por iso as comprobacións agardan por el.
- **`keep_reader`** garda o lector no estado (`get_or_init`) e despois, co *lock*, se o programa xa arrancou, dálle o nome co número. Desde a 4.5, recibe un `Option`, coma di agora o seu comentario: `None` se non se puido lanzar o lector, que garda igual, para que o escritor non o agarde ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)), e entón non nomea nada. `if let` cunha tupla de dous patróns só entra se están os dous, o lector e o programa; e `started` colle o lector con `and_then(Option::as_ref)`, coma `set_reader_priority`. Chámao `spawn_in` en canto lanza o lector, no fío que abre a sesión: coma di o seu comentario, o lector créase despois do escritor, que pode arrancar o programa antes de que `spawn_in` garde o lector.
- **Un dos dous sempre ve o outro**, coma di o comentario de `keep_reader`. `started` garda o programa co *lock* collido, e `keep_reader` garda o lector antes de collelo. Se `started` colle o *lock* primeiro, garda o programa antes de soltalo, e `keep_reader` veo despois; se o colle primeiro `keep_reader`, o lector xa está no estado cando `started` o mira. Se os dous o ven, o lector recibe o nome dúas veces, que non fai mal.
- **E o propio lector, ao empezar.** A biblioteca estándar ponlle o nome a un fío dentro del, cando arranca, antes de chamar á súa función ([Tecnoloxías › Crear os procesos fóra do fío da interface](../tecnoloxias.md#63-crear-os-procesos-fóra-do-fío-da-interface)): se o escritor lle dese ao lector o número antes, borraríao. Por iso [`read_output`](#o-fío-lector-read_output-e-exit_code) empeza por poñerse el mesmo o nome co número, se o programa xa arrancou, co *lock* collido, coma o escritor.
- **Mentres arranca o programa**, os fíos non levan número: unha ferramenta que busque o lector dunha tab que aínda se está a abrir non o atopa ata entón (ADR 0028, consecuencias). E nunca o levan se o programa non arranca.
- **O número do programa**, e non un número de sesión: as comprobacións e os perfís buscan o lector polo proceso do seu programa, e o número dunha sesión non o coñece ninguén fóra de meiga (ADR 0028, alternativas).

### A espera do fin: `wait_for_end`

```rust
fn wait_for_end(&self, process: &Process) {
    // Only these count: a program that starts later could hide that
    // others end, or, starting others, keep the session waiting.
    let programs = self.programs();
    let (watched, others) = programs.split_at(programs.len().min(WATCHED));
    // The writer waits for these at the same time as for the output and
    // the program, so it knows when each one ends (ADR 0026). The others,
    // if a session had so many, are counted when the time runs out.
    let mut watched: Vec<HANDLE> = watched.iter().map(AsRawHandle::as_raw_handle).collect();
    let mut others_ended = 0;
    let output_closed = self.output_closed.as_raw_handle();
    let process = process.handle.as_raw_handle();
    let (mut closed, mut ended) = (false, false);
    let mut deadline = Instant::now() + CLOSE_TIMEOUT;
    let mut handles = Vec::with_capacity(WATCHED + 2);
    loop {
        // The ones that are signalled leave the list: they would stay
        // so, and the wait would return them again and again.
        handles.clear();
        handles.extend((!closed).then_some(output_closed));
        handles.extend((!ended).then_some(process));
        handles.extend_from_slice(&watched);
        let left = deadline.saturating_duration_since(Instant::now());
        // Rounded up, so that the time has run out when it returns.
        let left = u32::try_from(left.as_micros().div_ceil(1000)).unwrap_or(CLOSE_TIMEOUT_MS);
        let result = unsafe {
            WaitForMultipleObjects(handles.len() as u32, handles.as_ptr(), FALSE, left)
        };
        if let Some(&handle) = handles.get(result.wrapping_sub(WAIT_OBJECT_0) as usize) {
            if handle == output_closed {
                closed = true;
            } else if handle == process {
                ended = true;
            } else {
                watched.retain(|&program| program != handle);
                deadline = Instant::now() + CLOSE_TIMEOUT;
            }
            if closed && ended {
                return;
            }
            continue;
        }
        if result != WAIT_TIMEOUT {
            // The wait failed, and nothing can be waited for any more.
            break;
        }
        let now = others.iter().filter(|program| has_ended(program)).count();
        if now <= others_ended {
            break;
        }
        others_ended = now;
        deadline = Instant::now() + CLOSE_TIMEOUT;
    }
    self.terminate();
}
```

Chámaa o fío escritor despois de pechar a pseudoconsola ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)), tanto se a pechou meiga coma se rematou o programa. Desde o M3 recibe o programa (`process`), coma di o seu comentario, que o extracto omite: xa non está no `Shared` desde o principio, e o escritor só a chama se arrancou o programa. Agarda a que remate a sesión: a que o ConPTY peche a saída e a que remate o programa. Mentres tanto, os programas que tiña a sesión ao pecharse teñen que ir rematando, porque Windows lles pide que rematen dun en dun e dálle 5 s a cada un ([Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows)). Se pasan 10 s sen que remate ningún, contados desde o último que rematou ou, se aínda non rematou ningún, desde que empezou a agardar, a sesión está bloqueada, e a función remata todos os programas do *job*. Desde o M2, agarda nunha soa chamada a `WaitForMultipleObjects` a saída, o programa e os programas que tiña a sesión, e así ve rematar cada un no momento ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 3, [Tecnoloxías › O fin dun proceso e dos seus fíos](../tecnoloxias.md#61-o-fin-dun-proceso-e-dos-seus-fíos)). Paso a paso:

1. **Os programas.** Apunta os que ten o *job* ao empezar (`programs`), e divídeos en dous con `split_at`: os primeiros 62 (`WATCHED`), ou todos se son menos, que agarda á vez ca a saída e o programa; e o resto (`others`), se a sesión tiña máis. `min` evita pedirlle a `split_at` un punto despois do final, que sería un *panic*. Dos primeiros garda só os *handles* de Windows (`as_raw_handle`), nun `Vec<HANDLE>` do que irán saíndo os que rematen, co mesmo nome, `watched`, que tapa o anterior; os `OwnedHandle` seguen en `programs`, que os pecha ao final da función.
2. **O estado da espera.** `closed` e `ended` din se xa se pechou a saída e se xa rematou o programa; `others_ended`, cantos dos outros remataran a última vez que se contaron; e `deadline`, a hora límite: 10 s despois de empezar (`CLOSE_TIMEOUT`). A lista dos obxectos da espera, `handles`, resérvase unha vez, cun sitio para cada un dos que pode ter: os 62 programas, a saída e o programa.
3. **A lista de cada volta.** Faise de novo en cada volta: a saída, se aínda non se pechou, o programa, se aínda non rematou, e os programas apuntados que aínda non remataron. `extend` cun `Option` só engade o seu valor se é `Some`, e `(!closed).then_some(output_closed)` dá `Some` mentres a saída non se pechou. Os que xa se sinalaron quedan fóra, coma di o comentario: un proceso que rematou, e o evento de reinicio manual da saída, quedan sinalados para sempre, e a espera voltaría con eles unha vez e outra. Son como moito 64, os que acepta `WaitForMultipleObjects`, coma di o comentario `// SAFETY:`, que o extracto omite; e polo menos un, porque, cando faltan a saída e o programa, a función xa voltou. `clear` baleira a lista sen liberar a súa memoria.
4. **O tempo que queda** ata a hora límite. `saturating_duration_since` dá 0 se xa pasou, e non un *panic*. `as_micros().div_ceil(1000)` pásao a milisegundos, cara arriba: coma di o comentario, así, cando a espera volta porque pasou o tempo, a hora límite xa pasou; cara abaixo, voltaría un pouco antes, e mesmo agardaría 0 ms cando faltase menos dun. `u32::try_from` non falla, porque nunca faltan máis de 10 000 ms; se fallase, agardaría 10 s (`unwrap_or`).
5. **A espera.** Con `FALSE`, `WaitForMultipleObjects` volta en canto se sinala calquera dos obxectos, coa súa posición na lista sumada a `WAIT_OBJECT_0` ou, se se sinalaron varios, coa do primeiro deles; con `WAIT_TIMEOUT`, se pasa o tempo; e con `WAIT_FAILED`, se falla ([Tecnoloxías › O fin dun proceso e dos seus fíos](../tecnoloxias.md#61-o-fin-dun-proceso-e-dos-seus-fíos)). `handles.len() as u32` di cantos son, sen perder nada, porque son como moito 64. `handles.get` dá o obxecto da posición: `WAIT_TIMEOUT` e `WAIT_FAILED` quedan fóra da lista, e dan `None`. `wrapping_sub` resta sen ningún *panic* de desbordamento, sexa cal sexa o resultado: `WAIT_OBJECT_0` é 0, pero o código non depende diso.
6. **Un obxecto sinalado.** Se é a saída, apunta `closed`; se é o programa, `ended`; e se é un dos programas apuntados, quítao da lista (`retain`) e dálle á sesión outros 10 s desde ese momento (`deadline`). Se xa se pechou a saída e rematou o programa, a sesión rematou, e a función volta. Se non, outra volta (`continue`). O programa da sesión adoita estar tamén entre os apuntados, cun *handle* propio: cando remata, a espera volta primeiro co do `Process` que recibe a función, que vai antes na lista, e na volta seguinte co outro, que lle dá á sesión outros 10 s, coma calquera dos seus programas.
7. **Se a espera falla**, cun resultado que non é un obxecto da lista nin `WAIT_TIMEOUT`, xa non se pode agardar por nada, coma di o comentario: sae do bucle e remata os programas, coma ata a 2.8.
8. **Cando pasan 10 s** sen que remate ningún dos programas que agarda, conta cantos dos outros remataron (`has_ended`), coma facía ata a 2.8 con todos. Se rematou algún máis ca a última vez, a sesión segue rematando: outros 10 s. Se non, ou se a sesión non tiña máis de 62 programas, está bloqueada: sae do bucle (`break`) e remata todos os programas do *job* (`terminate`), e o ConPTY remata con eles ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)).

- **Por que se bloquea unha sesión.** Normalmente, porque un programa se estaba a conectar á consola cando se pechou, e espera polo ConPTY, mentres o ConPTY espera por el. Pode ser o programa da sesión ou un que arrancou este, como a shell detrás de `cmd /c` ou un programa lanzado con `start /b`, ou un que arranca un programa ao pecharse a súa consola, coma unha shell que arranca o `git` do seu *prompt* ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), contexto).
- **Só contan os programas apuntados ao empezar.** Os que arrancan despois, como un programa de limpeza que lanza outro ao pecharse, poderían agochar que rematan os demais, se se contasen os programas vivos; e un programa que arranca outros sen parar, como un editor que lanza `git`, faría que sempre rematase algún, se se contasen todos os que rematan.
- **O número de voltas ten un límite:** en cada unha, ou sae da lista a saída, o programa ou un dos programas apuntados, ou, cando pasan 10 s, remata polo menos un dos outros. Se non, a función remata os programas.
- **Ata a 2.8**, agardaba os dous obxectos á vez (`WaitForMultipleObjects` con `TRUE`, que volta cando están sinalados todos) en voltas de 10 s, e despois de cada unha contaba cantos dos programas apuntados remataran: se rematara algún máis, outra volta. Os 10 s contaban desde o peche, ou desde a volta anterior, e non desde o último programa que rematou: unha sesión bloqueada remataba 10 ou 20 s despois de pecharse, segundo rematase ou non algún dos seus programas nos primeiros 10 s. Desde o M2, remata 10 s despois do último dos seus programas, tamén cando se pecha unha tab con meiga aberto ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), contexto e decisión 3).
- **Máis de 62 programas.** Os que pasan de 62 non caben na espera: só se miran cando pasan 10 s sen que remate ningún dos outros, coma ata a 2.8 (ADR 0026, consecuencias).

### A espera do lector: `wait_for_reader`

```rust
/// Waits, at the end of the writer, until the reader thread has ended,
/// once ConPTY has closed the output, which it waits for
/// [`OUTPUT_TIMEOUT_MS`] at most: the reader still tells how the session
/// ended, and drops what it has, as the terminal of a tab with its
/// history. So [`wait_for_closed_sessions`] waits for the readers too,
/// and the process never exits in the middle of one: ExitProcess would
/// end it there, and a thread that ends in the middle of the heap leaves
/// the next one that allocates, as a DLL that unloads, spinning for
/// ever (ADR 0026). If the output does not close, the reader waits for
/// it in ReadFile, where it changes nothing, and it is not waited for.
fn wait_for_reader(&self) {
    // The thread that started the session keeps it right after it
    // creates it, maybe after the writer gets here.
    let Some(reader) = self.reader.wait() else {
        return;
    };
    let closed =
        unsafe { WaitForSingleObject(self.output_closed.as_raw_handle(), OUTPUT_TIMEOUT_MS) }
            == WAIT_OBJECT_0;
    if closed {
        unsafe { WaitForSingleObject(reader.as_raw_handle(), INFINITE) };
    }
}
```

Desde a subfase 4.5 ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9). O escritor agarda ao final, por calquera camiño, a que remate o lector da súa sesión ([`write_input`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Coma di o seu comentario, o lector, despois de pecharse a saída, aínda conta como rematou a sesión e solta o que ten, coma o terminal dunha tab co seu historial. Así, [`wait_for_closed_sessions`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions) agarda tamén polos lectores, e o proceso nunca sae no medio dun: `ExitProcess` remataríao alí, e un fío que remata no medio do *heap* deixa dando voltas para sempre o seguinte que reserva memoria, coma unha DLL que se descarga ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). Paso a paso:

1. **O lector, cando estea.** `OnceLock::wait` agarda a que o fío que abriu a sesión o garde: coma di o comentario, gárdao xusto despois de crealo, quizais despois de que o escritor chegue eiquí, se a sesión remata no momento. [`spawn_in`](#spawn_in-e-creation) garda sempre algo, `Some` ou `None`, así que a espera remata. Con `None`, porque non se puido lanzar o lector, volta: non hai nada que agardar.
2. **A saída pechada**, como moito 1 s ([`OUTPUT_TIMEOUT_MS`](#constantes-e-tipos)): o lector sinala `output_closed` en canto `ReadFile` falla, antes de contar o fin ([`read_output`](#o-fío-lector-read_output-e-exit_code)). Normalmente xa se pechou, porque [`wait_for_end`](#a-espera-do-fin-wait_for_end) agarda tamén por ela; sen programa, ou despois de rematar os programas dunha sesión bloqueada, o ConPTY péchaa nun intre. `WaitForSingleObject` dá `WAIT_OBJECT_0` se se pechou.
3. **O fío lector**, se se pechou: `WaitForSingleObject` co *handle* de Windows do fío, sen límite (`INFINITE`). Coma di o comentario `// SAFETY:`, que o extracto omite, o `JoinHandle` mantén aberto o *handle* tamén despois de que remate o fío. Non usa `join`, que consume o `JoinHandle`, e este segue no estado, prestado. O lector só ten que contar o fin, que pode agardar uns segundos o código de saída do programa ([`exit_code`](#o-fío-lector-read_output-e-exit_code)), e soltar o que ten.

- **Se a saída non se pecha** nese segundo, coma di o comentario, o lector segue agardando en `ReadFile`, onde non cambia nada, e non se agarda por el: o proceso pode saír con el alí.
- **Por que.** En [`check-manytabs.ps1`](ferramentas.md#toolscheck-manytabsps1), despois de pecharse a súa xanela coas súas 30 tabs, `meiga.exe` non remataba: seguía sen xanela, cun núcleo ocupado, e nin `TerminateProcess` o remataba. A súa pila: `main` voltara, e `ExitProcess`, en `LdrShutdownProcess`, descargaba `clbcatq.dll`, que reservaba memoria, onde `RtlAllocateHeap` daba voltas sen fin. Pasa cando `ExitProcess` remata outro fío no medio do *heap*: os lectores seguían despois de pecharse a saída, que era o que agardaban os escritores, para contar o fin e soltar o terminal da tab; ninguén agardaba por eles, e con 30 tabs pechándose á vez, un podía estar no medio cando `main` voltaba. Seguramente é tamén o fallo de `check-window.ps1` na CI da 4.4, «meiga.exe was still running 5 s after its window closed», coma di a mensaxe do *commit*.
- **O que custa.** O peche de cada sesión dura tamén o que tarde o seu lector, normalmente nada; e meiga, ao saír, agarda o lector máis lento, que cun historial longo pode levar un momento en soltalo.
- **Desde o fío lector, non.** `wait_for_closed_sessions` non se pode chamar desde o lector dunha sesión pechada, coma desde o seu `Output::ended`: o seu escritor, que está na lista, agarda por ese fío, e ese fío agardaría por el, para sempre. Por iso o [exemplo](#cratesmeiga-winexamplesconptyrs) agarda desde o seu fío principal, coma meiga.

### O fío escritor: `write_input`, `create`, `send_input`, `close_console` e `write_all`

```rust
fn write_input(shared: &Shared, pipe: OwnedHandle, creation: Creation) {
    let process = create(shared, creation);
    if let Some(process) = process {
        send_input(shared, process, &pipe);
        let closed_early = shared.lock().closed_early;
        if closed_early && shared.wait_until_connected(process) {
            shared.terminate();
        }
    }
    let console = {
        let mut state = shared.lock();
        state.finished = true;
        state.console.take()
    };
    drop(pipe);
    // Without a program, the pseudoconsole closes at once, and ConPTY ends:
    // the reader reads its output until then.
    let closer = console.and_then(close_console);
    if let Some(process) = process {
        shared.wait_for_end(process);
    }
    shared.wait_for_reader();
    if let Some(closer) = closer {
        wait_for_closer(&closer);
    }
}
```

Desde o M3, o fío escritor fai cinco cousas, e desde a 4.5 seis, unha detrás doutra, coma di o comentario da función, que o extracto omite: crea a pseudoconsola e arranca nela o programa (`create`); envíalle a entrada ata que remata ou se pecha a sesión (`send_input`); se a sesión se pechou antes de que o programa se conectase á pseudoconsola, agarda a que se conecte e remata os programas (`wait_until_connected` e `terminate`); pecha a pseudoconsola; asegura que a sesión remata (`wait_for_end`); e, desde a 4.5, agarda a que remate tamén o seu lector (`wait_for_reader`) e, co ConPTY de Windows, o fío que pechou a pseudoconsola (`wait_for_closer`), coma di agora o comentario. Coma di tamén o comentario, crealos eiquí, e non no fío que abre a sesión, fai que o fío da xanela nunca agarde a que Windows cree un proceso, o que ás veces leva centos de milisegundos ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 1). Ata a 2.10, a función recibía unha sesión co programa xa arrancado, e o bucle que hoxe está en `send_input` estaba nela.

- **O programa.** Se `create` o arrancou, `send_input` envíalle a entrada. Se non, porque a sesión se pechou antes ou porque non se puido crear, o escritor pasa xa ao peche.
- **Pechada antes da conexión.** Cando `send_input` volta, porque se pechou a sesión ou porque rematou o programa, o escritor mira se a sesión se pechou antes de que o lector vise a conexión do programa (`closed_early`, que apuntou [`Input::close`](#input)). Case nunca: o programa conectouse moito antes, ou a sesión non se pechou, e pasa ao peche. Pero unha sesión pechada en canto se crea, coma a dunha tab que se pecha ao abrirse, ou a de meiga pechado en canto pinta, pode chegar mentres o programa se está a conectar, e entón o ConPTY perdería o peche ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 8): entón agarda a que o programa se conecte, como moito 1 s ([`wait_until_connected`](#shared-state-e-pseudoconsole)), e se se conecta, remata os programas da sesión (`terminate`), en vez de deixar que os peche o ConPTY. Coma di o comentario, o ConPTY escribe a conexión mentres a atende, antes de responderlle ao programa, e un peche nese intre perderíase igual; e un programa de consola conéctase mentres Windows o inicia, antes de executar código seu, así que rematalo normalmente non perde nada. Pero, coma di tamén o comentario, o ConPTY respóndelle ao programa sen agardar polo lector: se o lector ve tarde a conexión, coa máquina moi ocupada, co *lock* do terminal ocupado ou nunha tab oculta, coa súa prioridade máis baixa, o programa pode ter empezado, e remata igual, co código 1, sen recibir o peche (decidido contigo: aceptalo; ADR 0028, consecuencias). Un que non se conecta nese segundo, coma un con xanela propia, recibe o peche coma sempre, e segue. Agarda antes de pechar a tubaxe da entrada, que o ConPTY toma tamén coma un peche. Na primeira versión do M3, o escritor agardaba a conexión en todos os peches e despois pechaba coma sempre: atopouse que non abondaba cando a proba do programa auxiliar fallou unha vez de cada cinco, e cunha sonda coa máquina ocupada, que bloqueaba case todas as sesións pechadas así. E antes, non agardaba: atopouse ao medir o arranque, porque `measure-startup.ps1` pecha meiga en canto pinta.
- **O peche**, coma ata a 2.10: marca `finished`, para que `write` e `resize` non garden nada máis, e colle a pseudoconsola (`Option::take` deixa `None` no seu sitio), todo co mesmo `Mutex`. Desde a subfase 1.9, ese `Mutex` protexe tamén a pseudoconsola de [`Input::resize`](#input), que só a usa mentres o ten: unha vez collida, ninguén lle cambia o tamaño, e o fío escritor pódea pechar sen o `Mutex`. Despois pecha a tubaxe de entrada e, desde o M2, pásalle a pseudoconsola a `close_console`, que se explica debaixo: péchaa sen agardar a que remate o ConPTY. Desde a 4.5, garda o fío que a pecha, se o hai, para agardar por el ao final: `and_then` só chama a `close_console` se hai pseudoconsola, e dá o seu `Option<JoinHandle<()>>`. `if let Some(console)` só a pecha se está no estado: desde o M3 pode non estar, se a sesión se pechou antes de creala ou se non se puido crear. Coma di o comentario, sen programa, a pseudoconsola péchase no momento, e o ConPTY remata: o lector le a súa saída ata entón. Ata a 2.8, o escritor pechábaa el mesmo, con `drop(console)`, coma fai hoxe co ConPTY empaquetado: co de Windows anterior a Windows 11 24H2, nunha sesión bloqueada, quedaba nese peche para sempre, e nunca chegaba a `wait_for_end`, que é o que remata os programas.
- **O fin.** Por último, se arrancou o programa, `wait_for_end` comproba que a sesión remata, tanto se a pechou meiga coma se rematou o programa. Se rematou o programa, pero un dos que arrancou se estaba a conectar á consola, a sesión tamén pode quedar bloqueada. Co ConPTY de Windows, a espera empeza mentres o fío que pecha a pseudoconsola aínda pode estar a pechala: nunha sesión bloqueada, o escritor remata os programas do *job*, entón remata o ConPTY e, con el, o peche do outro fío. Sen programa, non hai nada que agardar. Despois, desde a 4.5, por calquera camiño, tamén sen programa, agarda polo seu lector ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)) e, se pechou a pseudoconsola noutro fío, por ese fío, un segundo como moito (`wait_for_closer`, debaixo). E a función remata, e o fío con ela: é o que agarda, desde o M2, [`wait_for_closed_sessions`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions), cando se pechou a sesión.

```rust
fn create(shared: &Shared, creation: Creation) -> Option<&Process> {
    let Creation {
        conpty,
        mut command_line,
        folder,
        preferred,
        environment,
        input,
        output,
    } = creation;
    let conpty = conpty.get();
    let size = {
        let state = shared.lock();
        if state.closing {
            return None;
        }
        state.size
    };
    let console = match conpty.create(size, &input, &output) {
        Ok(console) => console,
        Err(error) => {
            // The output closes when `output` does, right after this.
            shared.fail(error);
            return None;
        }
    };
    // ConPTY keeps copies of its ends of the pipes. Without ours, the pipes
    // break when ConPTY ends, so the reader and the writer do not wait for
    // ever.
    drop((input, output));
    let handle = console.handle;
    {
        let mut state = shared.lock();
        // The session may have been given another size meanwhile: from now
        // on, `Input::resize` gives it to the pseudoconsole itself.
        if (state.size.X, state.size.Y) != (size.X, size.Y) {
            let _ = unsafe { (console.resize)(console.handle, state.size) };
        }
        state.console = Some(console);
        // Closed while the pseudoconsole was created: the program does not
        // start, and the writer closes the pseudoconsole, which has no
        // program yet.
        if state.closing {
            return None;
        }
    }
    let environment = environment.as_deref();
    let run = |command_line: &mut [u16], folder: Option<&[u16]>| {
        let program = Program {
            command_line,
            folder,
            environment,
        };
        start(program, handle, &shared.job)
    };
    // The pseudoconsole stays open meanwhile: only this thread closes it.
    let started = match preferred {
        // CreateProcessW may write to the command line: the second try gets
        // it as it was.
        Some(preferred) => run(&mut command_line.clone(), Some(&preferred)).or_else(|_| {
            // The program cannot start in the preferred folder: it may not be
            // there, or be longer than MAX_PATH. Then in its own (ADR 0036).
            // Only this thread tries it, which a folder of the network that
            // does not answer can stop for some seconds.
            shared.lock().fell_back = true;
            run(&mut command_line, folder.as_deref())
        }),
        None => run(&mut command_line, folder.as_deref()),
    };
    match started {
        Ok(process) => Some(shared.started(process)),
        Err(error) => {
            // The output closes when the writer closes the pseudoconsole.
            shared.fail(error);
            None
        }
    }
}
```

Desde o M3. Crea a sesión no escritor, coma di o seu comentario, que o extracto omite: a pseudoconsola, co último tamaño que recibiu a sesión, e o programa nela, agás se a sesión se pecha antes. Devolve o programa, ou `None` se non arrancou: se foi porque algo fallou, o lector di por que cando se pecha a saída. A pseudoconsola, se a hai, queda no estado, e péchaa `write_input`. Paso a paso:

1. **O que leva.** Un patrón desfai o `Creation` nas súas partes, coa liña de comandos mutábel (`mut`), porque `CreateProcessW` pode escribir nela. `conpty.get()` dá o ConPTY, e con `NextToExe` cárgao a primeira vez ([`Choice`](#spawn-next_to_exe-e-choice)); o `conpty` novo tapa o `Choice`, que segue vivo ata o final da función.
2. **Pechada antes.** Co *lock*, se a sesión xa se pechou, volta con `None` sen crear nada. Se non, colle o tamaño do estado, o último que recibiu a sesión, e solta o *lock*: mentres o escritor crea a pseudoconsola, `Input::write` e `Input::resize` seguen sen agardar.
3. **A pseudoconsola**, co método privado `Conpty::create`, que le do extremo de lectura da tubaxe de entrada e escribe no de escritura da de saída. Se falla, apunta o erro (`fail`) e volta con `None`: coma di o comentario, a saída péchase cando se destrúe `output`, o extremo do ConPTY, xusto despois, ao voltar a función.
4. **Os extremos do ConPTY.** O ConPTY fai as súas propias copias deles, así que o escritor pecha os seus no momento: coma di o comentario, se non, cando rematase o ConPTY, as tubaxes non romperían, e os fíos lector e escritor esperarían para sempre. Ata a 2.10, isto facíao `spawn`.
5. **O tamaño de mentres tanto.** Co *lock* outra vez, se a sesión recibiu outro tamaño mentres se creaba a pseudoconsola, dállo; coma di o comentario, desde ese momento xa o fai `Input::resize`. Despois garda a pseudoconsola no estado, onde a ve `Input::resize`. Como as dúas cousas van co mesmo *lock*, non se perde ningún tamaño: o que chega antes recíbeo eiquí, e o que chega despois, en `Input::resize`. Se a función do ConPTY falla, a pseudoconsola queda co tamaño co que se creou, igual ca cando falla `Input::resize`: dío o comentario `// SAFETY:`, que o extracto omite, e `let _ =` ignora o resultado.
6. **Pechada mentres se creaba.** Se a sesión se pechou entre tanto, volta con `None` sen arrancar o programa: coma di o comentario, o escritor pecha a pseudoconsola, que aínda non ten programa.
7. **O programa.** Fai o `Program` coas partes do `Creation` ([`start`](#start-e-attributes)), e arráncao na pseudoconsola e no *job*. Desde a subfase 4.5, faino nun *closure*, `run`, porque pode arrancalo dúas veces: recibe a liña de comandos e o cartafol de cada intento, e colle o resto prestado, o bloque do contorno, que `as_deref` deixa nun `Option<&[u16]>`, o `HPCON` e o *job*. Coma di o comentario, a pseudoconsola segue aberta mentres tanto, porque só a pecha este fío: `start` recibe o seu `HPCON` (`handle`), que se copiou antes, porque a `PseudoConsole` xa está no estado.
8. **O cartafol preferido**, desde a 4.5, se o leva: o escritor tenta primeiro arrancar o programa nel, en vez de no `folder` do `Command`, cunha copia da liña de comandos (`clone`), porque, coma di o comentario, `CreateProcessW` pode escribir nela, e o segundo intento recíbea como era. Se non arranca (`or_else`), apúntao no estado (`fell_back`), e téntao outra vez no `folder`, coa liña de comandos de sempre, coma di o outro comentario: o cartafol pode non estar, ou ter unha ruta de máis de `MAX_PATH` caracteres, 260, que `CreateProcessW` non toma, e entón falla co erro 267, `ERROR_DIRECTORY`. Vale calquera erro, e o primeiro descártase (`|_|`): se o programa tampouco arranca no `folder`, o que conta é o segundo. `start` só falla antes de que exista o proceso, así que nunca quedan dous programas. Sen preferido, un só intento, no `folder`. Coma di tamén o comentario, só este fío o tenta, e nunca o da xanela, porque un cartafol de rede que non responde, coma unha unidade de rede coa VPN caída ou `\\wsl.localhost\…` coa máquina de WSL apagada, pode detelo uns segundos ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 1).
9. **O resultado.** Se arranca, `started` gárdao no estado e dálles aos fíos o seu número ([Os nomes dos fíos](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)), e devolve a referencia ao `Process`. Se non, apunta o erro e volta con `None`: coma di o comentario, a saída pecharase cando o escritor peche a pseudoconsola.

`create` devolve un `Option<&Process>`: unha referencia ao programa do estado, co tempo de vida de `shared`, que `write_input` lles pasa a `send_input` e a `wait_for_end`.

- **Pechar mentres arranca o programa.** Se a sesión se pecha mentres `start` arranca o programa, o programa arranca, e `send_input` atopa o evento sinalado e `closing` na súa primeira volta: o escritor pecha a pseudoconsola coma en calquera sesión ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 3). Co cartafol preferido, se o primeiro intento falla, o segundo vai igual: o escritor non mira `closing` entre os dous.
- **Os erros de `CreateProcessW`.** Windows busca o programa como fai sempre `CreateProcessW` ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)), e a liña de comandos leva os argumentos con comiñas, como os espera o programa: meiga non os toca. Se non o atopa, `CreateProcessW` falla co erro 2, `ERROR_FILE_NOT_FOUND`, de tipo `NotFound`, que [`os_error`](#cratesmeiga-winsrcerrorrs) deixa ver. Un cartafol que non existe tamén é un erro de `CreateProcessW`, que `spawn` non comproba antes: o 267, `ERROR_DIRECTORY`, que nun Windows en inglés dá `CreateProcessW failed: The directory name is invalid. (os error 267)`; desde a 4.5, nun cartafol preferido, ese erro, coma calquera outro, fai que o escritor tente o do `Command`. Desde o M3, `create` apúntaos, e chegan a `Output::failed`, coma comproban dúas das [probas de integración](#cratesmeiga-wintestsconptyrs); ata a 2.10, devolvíaos `spawn`. Ata a subfase 2.4, meiga sabía así que tiña que probar con outra shell: se non atopaba `pwsh`, lanzaba Windows PowerShell. Desde a 2.5, as shells dos perfís xa se atoparon antes, coas súas rutas completas ([`profiles.rs`](#cratesmeiga-winsrcprofilesrs)), e se un programa non arranca, a súa tab mostra no terminal que programa, en que cartafol e por que ([Código › meiga › `session.rs`](meiga.md#cratesmeigasrcsessionrs)); e desde o M3, cando o que non existe é o cartafol, mostra debaixo unha liña máis, coma o Windows Terminal ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 4).
- **Antes, mirábao.** Ao principio da 4.5, a xanela miraba o cartafol preferido, con `Path::is_dir`, antes de lanzar a sesión: atopouno a revisión independente do código, e desde `fe78e49` mirábao o escritor, antes de crear a pseudoconsola, e só lle daba a `CreateProcessW` un que estaba. Desde `1a7d5a5`, se o programa non arrancaba nun que estaba, coma un de máis de `MAX_PATH` caracteres, tentaba tamén o `folder`: ata entón, a copia fallaba, e Intro tentaba outra vez o mesmo cartafol, para sempre, como atopou a documentación do código. E desde `5d4d481` xa non o mira: a proba de mutación mostrou que, co segundo intento, mirar non cambiaba nada, porque nun cartafol que non está `CreateProcessW` falla tamén, co mesmo erro, e o escritor tenta o seu.

```rust
fn send_input(shared: &Shared, process: &Process, pipe: &OwnedHandle) {
    let handles = [shared.event.as_raw_handle(), process.handle.as_raw_handle()];
    let mut pending = Vec::new();
    loop {
        let woken = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), FALSE, INFINITE) };
        if woken != WAIT_OBJECT_0 {
            // The program ended, or the wait failed and nothing can be
            // waited for any more.
            break;
        }
        let closing = {
            let mut state = shared.lock();
            mem::swap(&mut state.input, &mut pending);
            state.closing
        };
        if closing {
            break;
        }
        if !write_all(pipe, &pending) {
            // ConPTY closed its end of the input pipe: it has ended.
            break;
        }
        pending.clear();
    }
}
```

`send_input`, desde o M3, é o bucle que ata a 2.10 estaba en `write_input`, e que non cambiou: envía a entrada ao programa, que agora recibe, ata que remata ou se pecha a sesión, coma di o seu comentario, que o extracto omite. A tubaxe recíbea prestada (`&OwnedHandle`): péchaa `write_input`.

- Dorme ata que se sinala o evento ou remata o proceso (`WaitForMultipleObjects` con `FALSE`: chega calquera dos dous). Mentres non hai entrada, non fai nada.
- `WAIT_OBJECT_0` é o primeiro da lista, o evento. Calquera outro resultado (o proceso rematou, ou a espera fallou) remata o bucle: xa non hai a quen enviar a entrada.
- Co evento, intercambia (`mem::swap`) a entrada do estado cun vector baleiro, `pending`: colle toda a entrada sen copiala, e solta o `Mutex` antes de escribir, así que `Pty::write` nunca espera polo `WriteFile`. Despois de escribir, `pending.clear()` baléirao sen liberar a súa memoria, e no seguinte intercambio volta ao estado: os dous vectores reutilízanse.
- Se a sesión se pechou, remata sen escribir o que quedase: ninguén o vai ver.
- **A entrada de mentres arrancaba**, desde o M3, xa está no estado cando empeza o bucle, e o evento xa está sinalado, porque `write` o sinalou e ninguén agardaba por el: a primeira espera volta no momento, e o escritor envíaa. O mesmo se a sesión se pechou mentres arrancaba o programa: a primeira volta atopa `closing`.

```rust
fn close_console(console: PseudoConsole) -> Option<JoinHandle<()>> {
    if !console.may_wait {
        drop(console);
        return None;
    }
    // If the thread does not start, the closure is dropped here, and the
    // pseudoconsole with it: it closes on this thread, as when it does not
    // wait, and before 24H2 a session that is stuck keeps the writer there
    // for ever.
    thread::Builder::new()
        .name("conpty close".to_owned())
        .spawn(move || drop(console))
        .ok()
}

fn wait_for_closer(closer: &JoinHandle<()>) {
    unsafe { WaitForSingleObject(closer.as_raw_handle(), CLOSER_TIMEOUT_MS) };
}
```

Desde o M2. Pecha unha pseudoconsola, o que lles pide aos seus programas que rematen, sen que o escritor agarde a que remate o ConPTY ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 6, decidido contigo). Desde a 4.5, devolve o fío que a pecha, se a pecha noutro, para que o escritor agarde por el ao final, un segundo como moito, coma di agora o seu comentario, que o extracto omite (`wait_for_closer`, [ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9).

- **Por que.** Coma di o seu comentario, que o extracto omite, o ConPTY empaquetado, e o de Windows desde Windows 11 24H2, voltan no momento; antes de 24H2, `ClosePseudoConsole` de Windows agarda a que remate o ConPTY, e por iso, ao pechar unha sesión, nunca se chama no fío da xanela ([Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows)): desde o M3, só a chama o escritor. Ata a 2.10, chamábaa tamén [`Conpty::spawn`](#conptyspawn) cando fallaba, no fío que o chamou, que en meiga era o da xanela: entón a sesión xa non tiña ningún programa, e a súa saída estaba pechada, así que nada facía agardar o ConPTY. Desde o M3, coma di o comentario, o escritor pecha tamén as pseudoconsolas cuxo programa non arrancou: non teñen programas, e a súa saída lese, así que tampouco nada fai agardar o ConPTY. E o ConPTY non remata mentres agarda por el un programa que se estaba a conectar cando se pechou: é unha sesión bloqueada, e quen remata os seus programas é o escritor, despois de pechar. Se o escritor pechase el mesmo, agardaría para sempre, nunca remataría os programas, e meiga, que agarda por el ao saír ([`wait_for_closed_sessions`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions)), nunca sairía.
- **Nun fío propio.** Cunha pseudoconsola que pode agardar ([`may_wait`](#shared-state-e-pseudoconsole), a do ConPTY de Windows), crea un fío novo, `conpty close`, que só a destrúe: o seu `Drop` chama á función que a pecha. `move` leva a pseudoconsola ao *closure* do fío, e `drop(console)`, dentro, péchaa. Desde a 4.5, devolve o `JoinHandle` que dá `spawn`, nun `Option` (`ok`), e o escritor agarda por el ao final, como moito 1 s (`wait_for_closer`, debaixo). Ata a 4.5, ninguén o agardaba: o `JoinHandle` descartábase con `let _ =`, e con el só se pechaba o *handle* do fío, que seguía. Pero o fío esperta cando remata o ConPTY, ao pecharse a saída, e despois aínda libera memoria: o `HeapFree` do `HPCON` que fai a función de peche de Windows, e o fin do propio fío. `ExitProcess` podía rematalo no medio do *heap*, coma os lectores ata `07458c5` ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)). Atopouno a revisión do exemplo, e arranxouse na propia 4.5 ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9). Remata cando volta o peche: co de Windows desde 24H2, nun intre; antes, cando remata o ConPTY, que nunha sesión bloqueada é despois de que o escritor remate os programas do seu *job*. Mentres tanto, está bloqueado, e un fío bloqueado non gasta CPU. Se un programa que saíu do *job* mantivese vivo ese ConPTY, o fío quedaría así ata que saia meiga, coma o lector (ADR 0026, consecuencias).
- **Co ConPTY empaquetado**, `may_wait` é `false`, e o escritor pecha a pseudoconsola el mesmo, coma ata a 2.8, sen ningún fío máis: o seu peche volta no momento. É o ConPTY que usa meiga sempre que está no seu cartafol.
- **Se o fío non se pode crear,** `spawn` devolve un erro, e destrúe no fío que chama o *closure* que non chegou a correr, coa pseudoconsola dentro: coma di o comentario, péchase no escritor, coma unha que non agarda. O erro ignórase, porque a pseudoconsola se pecha igual: desde a 4.5, `ok` dá `None`, e o escritor non ten fío que agardar. Pero, co ConPTY de Windows anterior a 24H2, o escritor agarda nese peche a que remate o ConPTY, coma ata a 2.8, e nunha sesión bloqueada agardaría para sempre, e meiga non sairía: só se Windows non pode crear un fío ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), consecuencias).
- **Descartado** (ADR 0026, alternativas): pechar sempre nun fío, que co ConPTY empaquetado só gastaría un fío por peche; mirar a versión de Windows, e pechar nun fío só antes de 24H2, que é máis código para aforrar un fío curto só cando falta o empaquetado; que meiga agardase polo fío do peche sen límite antes de saír, que non sairía nunca se un programa que saíu do *job* mantén vivo o ConPTY (desde a 4.5, o escritor agarda por el, pero só un segundo); e un peche con límite de tempo, que Windows non ten, nin o `conpty.dll` empaquetado.
- **`wait_for_closer`**, desde a 4.5: agarda, ao final do escritor, polo fío que pecha a pseudoconsola, como moito `CLOSER_TIMEOUT_MS`, 1 s, coma di o seu comentario, que o extracto omite: cando remata o ConPTY, ao pecharse a saída, a función de peche de Windows aínda libera o que tiña, e o fío, ao rematar, libera memoria tamén. Así, coma co lector, o proceso nunca sae no medio del. Normalmente xa rematou, porque o escritor agardou antes polo fin da sesión e polo lector. Se o ConPTY non remata, o fío segue agardando na función de peche, onde non cambia nada, e o escritor non agarda máis por el. `WaitForSingleObject` agarda co *handle* do fío, que o `JoinHandle` mantén aberto tamén despois de que remate, coma di o comentario `// SAFETY:`, que o extracto omite; o seu resultado non importa. Recibe o `JoinHandle` prestado, e o escritor destrúeo ao rematar, sen `join`: se o fío aínda non rematou, segue.

```rust
fn write_all(pipe: &OwnedHandle, mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
        let mut written = 0;
        if unsafe {
            WriteFile(
                pipe.as_raw_handle(),
                bytes.as_ptr(),
                length,
                &mut written,
                ptr::null_mut(),
            )
        } == 0
            || written == 0
        {
            return false;
        }
        bytes = bytes.get(written as usize..).unwrap_or_default();
    }
    true
}
```

- `WriteFile` recibe a lonxitude nun `u32`: un bloque de máis de 4 GiB escribiríase en varias veces. Cada chamada di cantos bytes escribiu, e o bucle segue co resto.
- Se falla, ou escribe 0 bytes, a tubaxe rompeu: o ConPTY pechou o seu extremo, porque rematou.
- `bytes.get(written as usize..)` dá o resto. Con `[]` sería igual, pero un índice fóra do vector provocaría un *panic*; `get` dá `None`, e `unwrap_or_default`, un anaco baleiro.

### O fío lector: `read_output` e `exit_code`

```rust
fn read_output<O: Output>(pipe: OwnedHandle, shared: Arc<Shared>, mut output: O) {
    // The standard library gives this thread its name as it starts, after
    // the writer may have given it the number of the program: then it goes
    // in it again. Under the lock, as the writer gives it.
    {
        let _state = shared.lock();
        if let Some(process) = shared.process.get() {
            name_thread(
                unsafe { GetCurrentThread() },
                &format!("conpty reader {}", process.id),
            );
        }
    }
    let input = Input { shared };
    let mut buffer = vec![0; READ_SIZE as usize];
    let mut connection = ConnectionWatch::default();
    loop {
        let mut read = 0;
        if unsafe {
            ReadFile(
                pipe.as_raw_handle(),
                buffer.as_mut_ptr(),
                READ_SIZE,
                &mut read,
                ptr::null_mut(),
            )
        } == 0
        {
            // ERROR_BROKEN_PIPE: ConPTY has ended. Any other error ends the
            // session too.
            break;
        }
        // Reading 0 bytes means that ConPTY wrote 0 bytes, not that it ended.
        if let Some(bytes) = buffer
            .get(..read as usize)
            .filter(|bytes| !bytes.is_empty())
        {
            output.received(bytes, &input);
            // After `output` has them: a session closed meanwhile ends its
            // programs after its output has seen the program connect.
            if connection.completed_by(bytes) {
                input.shared.note_connection();
            }
        }
    }
    drop(pipe);
    input.shared.close_output();
    // The writer notes a failure before the output can close: before it
    // closes its end of the pipe, or the pseudoconsole.
    let (failure, fell_back) = {
        let mut state = input.shared.lock();
        (state.failure.take(), state.fell_back)
    };
    match failure {
        Some(error) => {
            if fell_back {
                output.fell_back();
            }
            output.failed(error);
        }
        None => {
            let process = input.shared.process.get();
            output.ended(process.and_then(|process| exit_code(&process.handle)));
        }
    }
}
```

- **O seu nome**, desde o M3. Coma di o comentario, a biblioteca estándar dálle a este fío o seu nome, `conpty reader`, cando arranca, despois de que o escritor quizais xa lle dese o número do programa, que así se perde: por iso, se o programa xa arrancou, o lector ponse el mesmo o nome co número, co pseudo-*handle* do propio fío (`GetCurrentThread`) e co *lock* do estado, coma o escritor ([Os nomes dos fíos](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)). O *lock* sóltase ao saír do bloque entre chaves, antes de ler: `_state` só o garda mentres tanto.
- **A entrada do fío lector.** Desde a subfase 1.6, a función recibe o `Arc<Shared>`, e non unha referencia ao `Shared`, e fai con el a súa propia [`Input`](#input), a que lle pasa a `received` con cada bloque para responder ao programa. A `Input` ten que ser dona do seu `Arc`, e o fío xa tiña un, o que clonou para el `spawn` (desde o M3, `spawn_in`): móveo á función, sen clonalo outra vez. Coma antes, ese `Arc` mantén vivo o estado mentres o fío le.
- `received` recibe a entrada por referencia (`&input`): non hai que clonala nin tocar o contador do `Arc` en cada bloque.
- O búfer de 64 KiB resérvase unha vez, ao arrancar o fío, e reutilízase en cada lectura.
- `ReadFile` bloquea o fío ata que hai saída, e devolve o que haxa, ata 64 KiB. Cando falla, a sesión rematou: normalmente con `ERROR_BROKEN_PIPE`, porque o ConPTY rematou e pechou o seu extremo. Desde o M3, coma di o comentario da función, que o extracto omite, tamén cando o escritor pecha o seu extremo, o do ConPTY, se non chegou a crear a pseudoconsola.
- Unha lectura de 0 bytes non é o fin: o ConPTY escribiu 0 bytes. Non se lle pasa a `received`.
- **A conexión**, desde o M3. Con cada bloque, despois de darllo ao `Output`, o lector mira se completa [`CONNECTED`](#constantes-e-tipos), `ESC [ ? 9001 h`, que o ConPTY escribe cando se lle conecta o primeiro programa; e se o completa, apúntao e avisa o escritor (`note_connection`), que, se a sesión se pechou antes, agarda por iso para rematar os programas ([`wait_until_connected`](#shared-state-e-pseudoconsole)). Coma di o comentario, vai despois de `received`: o `Output` ve o programa conectarse antes de que o escritor remate os programas, e [unha proba](#probas-2) aproveita iso: detén o lector dentro de `received`, co bloque que ten a conexión, para pechar a sesión antes de que o lector a apunte. Quen busca a secuencia é `ConnectionWatch`, debaixo.
- **O fin.** Ao rematar, pecha a tubaxe e avisa ao fío escritor de que se pechou a saída. Despois, desde o M3, mira se o escritor apuntou por que non arrancou o programa (`failure`): se o fixo, chama a `failed` co erro; se non, a `ended` co código de saída do programa ou, se non arrancou, porque a sesión se pechou antes, con `None`, sen agardar. Coma di o comentario, o escritor apunta o fallo antes de que se poida pechar a saída: antes de pechar o seu extremo da tubaxe, ou a pseudoconsola. `take` saca o erro do estado, porque `failed` o recibe, e un `Error` non se pode copiar; e o *lock* só dura ese bloque, antes de chamar ao `Output`. `and_then` só chama a `exit_code` se hai programa. Ata a 2.10 chamaba sempre a `ended`, co código do programa, que sempre existía. Chega ao estado a través da entrada (`input.shared`). Desde a 4.5, co mesmo *lock*, le tamén se o escritor arrancou o programa no cartafol do `Command`, porque non puido arrancalo no preferido (`fell_back`): se o programa non arrancou, chama antes a [`fell_back`](#output), e despois a `failed`, para que o `Output` saiba en que cartafol tentou arrancar ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md)). Se o programa arrancou, non lle di nada: xa non importa.
- **A súa prioridade.** Desde a subfase 2.2 gárdase o `JoinHandle` deste fío, no `Pty` e, desde o M3, no estado, e [`set_reader_priority`](#a-prioridade-do-fío-lector-priority-e-set_reader_priority) cámbialle a prioridade desde fóra. O fío non fai nada para iso, nin o nota: le e chama a `received` igual, pero, coa máquina ocupada, Windows dálle o procesador despois ca aos fíos coa prioridade normal. Empeza coa normal, a de calquera fío novo, e `ended` ou `failed` é o último que fai: despois, a función remata, e o fío con ela.

```rust
#[derive(Default)]
struct ConnectionWatch {
    matched: usize,
    seen: usize,
    done: bool,
}

impl ConnectionWatch {
    fn completed_by(&mut self, bytes: &[u8]) -> bool {
        if self.done {
            return false;
        }
        for &byte in bytes {
            if self.seen == CONNECT_SCAN {
                self.done = true;
                return false;
            }
            self.seen += 1;
            if CONNECTED.get(self.matched) == Some(&byte) {
                self.matched += 1;
                if self.matched == CONNECTED.len() {
                    self.done = true;
                    return true;
                }
            } else {
                // ESC is only the first byte of CONNECTED: a byte that breaks
                // the match can only start it again.
                self.matched = usize::from(CONNECTED.first() == Some(&byte));
            }
        }
        false
    }
}
```

**`ConnectionWatch`**, desde o M3, busca `CONNECTED` nos primeiros `CONNECT_SCAN` bytes da saída, 1024, tamén cando chega partida entre dúas lecturas: o ConPTY escríbea entre os seus primeiros bytes, e despois o lector xa non mira nada, así que no camiño quente da saída non custa nada.

- **`matched`** son os bytes do final do que leu que coinciden co principio de `CONNECTED`: así continúa na lectura seguinte onde quedou. **`seen`**, os bytes que leva mirados; e **`done`**, se xa deixou de mirar, porque atopou a secuencia ou porque pasou do límite sen ela. `#[derive(Default)]` dálle o estado inicial: cero, cero e `false`.
- **`completed_by`** devolve `true` só co bloque que completa a secuencia, e unha soa vez: despois, `done`. Byte a byte, o que coincide co seguinte de `CONNECTED` (`get` dá `None` fóra da secuencia, sen *panic*) avanza; o que non, volta empezar. Coma di o comentario, ESC só é o primeiro byte da secuencia, así que un byte que rompe a coincidencia só pode empezala outra vez, se é ESC: `usize::from` dá 1 con `true` e 0 con `false`. Sen esa propiedade, habería que buscar coma o algoritmo KMP, que mira que parte do que xa coincidiu podería ser outro comezo.
- **O límite** mírase antes de cada byte: os primeiros `CONNECT_SCAN` míranse, e o seguinte xa non. Un ConPTY que non escribise a secuencia custaríalle ao lector só eses bytes, e ao escritor 1 s en cada peche, coma di o comentario de `CONNECT_SCAN`.

```rust
fn exit_code(process: &OwnedHandle) -> Option<u32> {
    if unsafe { WaitForSingleObject(process.as_raw_handle(), EXIT_TIMEOUT_MS) } != WAIT_OBJECT_0 {
        return None;
    }
    let mut code = 0;
    (unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) } != 0).then_some(code)
}
```

Cando se pecha a saída, o ConPTY xa rematou, e o programa normalmente tamén, ou remata nun momento. Pode tardar máis en dous casos: o programa dunha sesión bloqueada, que remata cando o fío escritor remata o *job*; e un programa cuxa consola se pechou mentres se conectaba a ela, que remata só pouco despois, co código `0xC0000142` ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)). Por iso `exit_code` espera ata 11 s. Desde o M3, só se chama se o programa arrancou.

### `has_ended` e `open_to_wait`

```rust
fn has_ended(process: &OwnedHandle) -> bool {
    unsafe { WaitForSingleObject(process.as_raw_handle(), 0) == WAIT_OBJECT_0 }
}

fn open_to_wait(id: usize) -> Option<OwnedHandle> {
    let id = u32::try_from(id).ok()?;
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, FALSE, id) };
    (!handle.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(handle) })
}
```

Os dous axudan a `wait_for_end` cos programas que tiña a sesión ao pechala:

- `has_ended` espera polo proceso 0 ms: só mira se xa rematou, sen bloquear o fío. Desde o M2, só o usa para os programas que pasan de 62: polos outros agarda `WaitForMultipleObjects`.
- `open_to_wait` abre un proceso polo seu identificador, pedindo só o dereito `SYNCHRONIZE`, o de esperar por el, que é o que necesitan `WaitForSingleObject` e `WaitForMultipleObjects`, e sen que o herden os procesos novos (`FALSE`). Se o proceso xa non existe, devolve `None`, e non conta. Mentres o *handle* estea aberto, Windows non reutiliza o identificador, así que o proceso polo que se espera é sempre o mesmo.
- A lista do *job* dá os identificadores como `usize`, pero os dos procesos son de 32 bits: `u32::try_from` descarta un que non caiba, que Windows nunca dá.

### `Command`

```rust
/// What a session runs: a program, and where and with what it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command<'a> {
    /// The program and its arguments, quoted as the program expects.
    /// Windows looks for the program as `CreateProcessW` does: in the folder
    /// of meiga, in its current folder, in the folders of the system and in
    /// the `PATH` of meiga, and adds `.exe` if it has no extension.
    pub line: &'a str,
    /// The folder where the program starts, or `None` for the current
    /// folder of meiga.
    pub folder: Option<&'a str>,
    /// A folder where the program starts instead, if it can start there: the
    /// writer tries it first, off the thread that spawns the session, which
    /// a folder of the network that does not answer would stop for some
    /// seconds (ADR 0036). Otherwise, it starts in `folder`, and the output
    /// learns it before it learns that the program could not start there
    /// either ([`Output::fell_back`]).
    pub preferred: Option<&'a str>,
    /// The environment of the program, or `None` for the one of meiga: an
    /// environment block, a `NAME=value` string for each variable, in the
    /// order of their names, each one ending with a null character, and
    /// another one at the end.
    pub environment: Option<&'a [u16]>,
}

impl<'a> Command<'a> {
    /// `line`, in the folder and with the environment of meiga.
    pub const fn new(line: &'a str) -> Self {
        Self {
            line,
            folder: None,
            preferred: None,
            environment: None,
        }
    }
}
```

Desde a subfase 2.5. O que corre unha sesión, que recibe [`Conpty::spawn`](#conptyspawn) e, desde o M3, tamén a función [`spawn`](#spawn-next_to_exe-e-choice): ata a 2.4, `spawn` recibía só a liña de comandos (`command_line: &str`), e o programa empezaba sempre no cartafol actual de meiga, co seu contorno. Agora as tabs dos perfís empezan no cartafol persoal do usuario, ou no do seu perfil, e todas reciben o contorno que fai meiga para os seus programas ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisións 9 e 10, [Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)).

- **`line`**, a liña de comandos, coma antes: o programa e os seus argumentos, coas comiñas que espera o programa. A súa documentación, que ata a 2.4 estaba na de `spawn`, di onde busca Windows o programa ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)). Os perfís que atopa meiga levan a ruta completa do programa ([`detect`](#detect)), e Windows non o busca.
- **`folder`**, o cartafol onde empeza o programa, ou `None` para o cartafol actual de meiga. Vai ao argumento `lpCurrentDirectory` de `CreateProcessW`.
- **`preferred`**, desde a subfase 4.5: un cartafol onde empeza o programa en vez de en `folder`, se pode empezar alí, coma di o seu comentario ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 1). Téntao primeiro o escritor ([`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)), e nunca o fío que lanza a sesión, que en meiga é o da xanela: un cartafol de rede que non responde detería ese fío uns segundos. Se o programa non arranca nel, porque non está ou por outra razón, coma unha ruta de máis de `MAX_PATH` caracteres, empeza en `folder`, e, se tampouco arranca alí, o `Output` sábeo antes de saber por que ([`Output::fell_back`](#output)). meiga dálle o último cartafol que deu a shell dunha tab, para a súa copia e para o seu programa cando empeza outra vez ([Código › meiga › `start`](meiga.md#start-lanzar-o-programa)). Os literais de `Command` das probas de integración levan desde a 4.5 `preferred: None`, salvo o da proba nova, que o usa ([`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs)).
- **`environment`**, o contorno do programa coma un **bloque**: unha cadea `NOME=valor` por variábel, ordenadas polo nome, cada unha rematada nun carácter nulo, e outro nulo ao final; ou `None` para o contorno de meiga. Vai en UTF-16 (`[u16]`), coma o dá Windows e coma o fai `Environment::block`, de `meiga-core` ([Código › meiga-core › `environment.rs`](meiga-core.md#cratesmeiga-coresrcenvironmentrs)). meiga faino unha vez, ao arrancar, e dálle o mesmo bloque a todas as tabs ([Código › meiga › `shells.rs`](meiga.md#cratesmeigasrcshellsrs)).
- **Prestado.** O `Command` só leva referencias, `&'a str` e `&'a [u16]`, que viven polo menos o tempo de vida `'a`: o texto e o bloque son de quen chama. `spawn` copia a liña de comandos e o cartafol ao convertelos a UTF-16 e, desde o M3, tamén o bloque, porque o escritor arranca o programa despois, no seu fío, cando o `Command` xa pode non existir ([`spawn_in`](#spawn_in-e-creation)); e, desde a 4.5, o cartafol preferido. Ata a 2.10 non copiaba o bloque: `CreateProcessW` líao de onde estaba, antes de que voltase `spawn`, e copiábao no proceso novo. O `Command` segue sendo `Copy`: copialo só copia as referencias.
- **`new`** é o caso de antes: só a liña de comandos, no cartafol e co contorno de meiga, e desde a 4.5 sen cartafol preferido. Úsano as probas, o [exemplo](#cratesmeiga-winexamplesconptyrs) e o `Command` da [proba](#cratesmeiga-wintestsconptyrs) dun cartafol que non existe, que nomea só o cartafol e completa o resto con `..Command::new(…)`. É `const fn`, así que tamén se pode usar nunha constante.

### `start` e `Attributes`

```rust
struct Program<'a> {
    command_line: &'a mut [u16],
    folder: Option<&'a [u16]>,
    environment: Option<&'a [u16]>,
}

fn start(program: Program<'_>, console: HPCON, job: &OwnedHandle) -> Result<Process, Error> {
    let jobs = [job.as_raw_handle()];
    let mut attributes = Attributes::new(console, &jobs)?;
    let mut startup = STARTUPINFOEXW::default();
    startup.StartupInfo.cb = mem::size_of::<STARTUPINFOEXW>() as u32;
    // Without standard handles of its own, the program takes the ones of
    // the pseudoconsole, and never the ones of meiga.
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.lpAttributeList = attributes.as_mut_ptr();
    let mut process = PROCESS_INFORMATION::default();
    let flags = if program.environment.is_some() {
        EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT
    } else {
        EXTENDED_STARTUPINFO_PRESENT
    };
    let started = unsafe {
        CreateProcessW(
            ptr::null(),
            program.command_line.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            FALSE,
            flags,
            program
                .environment
                .map_or(ptr::null(), |block| block.as_ptr().cast()),
            program.folder.map_or(ptr::null(), <[u16]>::as_ptr),
            ptr::from_ref(&startup).cast::<STARTUPINFOW>(),
            &mut process,
        )
    };
    if started == 0 {
        return Err(Error::last("CreateProcessW"));
    }
    let (handle, thread) = unsafe {
        (
            OwnedHandle::from_raw_handle(process.hProcess),
            OwnedHandle::from_raw_handle(process.hThread),
        )
    };
    drop(thread);
    Ok(Process {
        handle,
        id: process.dwProcessId,
    })
}
```

Lanza o programa na pseudoconsola e no *job* ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)):

- **`Program`**, desde a subfase 2.5, é o que recibe `start`: a liña de comandos, en UTF-16, rematada en 0 e escribíbel, e o cartafol, tamén rematado en 0, e o bloque do contorno, se non son os de meiga. Prepárao o escritor, desde o M3, en [`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all), coas partes do `Creation` que fixo [`spawn_in`](#spawn_in-e-creation) co [`Command`](#command); ata a 2.10, `spawn`. É privado: os outros crates usan `Command`. Ata a 2.4, `start` recibía só a liña de comandos (`command_line: &mut [u16]`).
- **A pseudoconsola**, desde o M3, chega coma o seu `HPCON` (`console`), e non coma a `PseudoConsole`: o escritor xa a gardou no estado, onde a ve `Input::resize`. Coma di o comentario da función, que o extracto omite, segue aberta mentres tanto: só a pecha o escritor, que é quen chama a `start`. `Attributes::new` recíbea igual. Ata a 2.10, as dúas recibían `&PseudoConsole`.
- `jobs` é a lista de *jobs* do programa: só o da sesión. Declárase antes ca `attributes`, porque a lista de atributos apunta a ela, e en Rust as variábeis destrúense na orde contraria á que se declaran: así, `jobs` dura máis ca a lista.
- `STARTUPINFOEXW::default()` énchea de ceros, e `cb` di o seu tamaño: o da estrutura ampliada.
- `STARTF_USESTDHANDLES`, cos *handles* estándar nulos: o programa usa os da pseudoconsola, e nunca os de meiga.
- `lpAttributeList`: a lista cos atributos da pseudoconsola e do *job*.
- O primeiro argumento de `CreateProcessW`, o nome do programa, vai nulo: Windows sácao da liña de comandos, e búscao. A liña de comandos ten que ser escribíbel (`&mut [u16]`), porque Windows pode modificala.
- `FALSE`: o programa non herda ningún *handle* de meiga.
- `EXTENDED_STARTUPINFO_PRESENT`: a estrutura é a ampliada. `CreateProcessW` declara un punteiro a `STARTUPINFOW`, e `cast` convérteo: a ampliada empeza por ela.
- **O contorno**, desde a 2.5: o bloque do `Command`, se o leva, coa opción `CREATE_UNICODE_ENVIRONMENT`, que lle di a Windows que o bloque está en UTF-16; sen ela, leríao coma texto ANSI, cun byte por carácter. `map_or` dá o punteiro nulo se non hai bloque, e `cast` converte o `*const u16` no punteiro sen tipo que declara `CreateProcessW`.
- **O cartafol**, desde a 2.5: o do `Command`, ou nulo. `<[u16]>::as_ptr` é o método `as_ptr` dos *slices* de `u16`, nomeado coma unha función para pasarllo a `map_or`.
- Cos dous nulos, o programa recibe o contorno e o cartafol actual de meiga: así empezaban todos ata a 2.4, e así empezan os de `Command::new`.
- **O comentario `// SAFETY:`** da chamada, que o extracto omite, di desde a 2.5 por que son seguros os tres punteiros: a liña de comandos remata en 0 e é escribíbel, e o cartafol remata en 0, coma pide `CreateProcessW`; e o bloque, en UTF-16 coma di a opción, remata en dous nulos, así que Windows, que o le ata eles, non sae del. Iso compróbao [`environment_block`](#os-axudantes-coord-null_terminated-environment_block-invalid_input-event-job-e-pipe) en `spawn` (desde o M3, en `spawn_in`), antes de crear nada.
- Devolve o programa, desde o M3 nun [`Process`](#shared-state-e-pseudoconsole): o *handle* do proceso, que se pecha só (`OwnedHandle`), e o seu identificador; ata a 2.10, nunha tupla. O do primeiro fío do programa non fai falta, e péchase no momento.

```rust
struct Attributes<'a> {
    memory: Vec<usize>,
    jobs: PhantomData<&'a [HANDLE]>,
}

impl<'a> Attributes<'a> {
    fn new(console: HPCON, jobs: &'a [HANDLE]) -> Result<Self, Error> {
        let mut size = 0;
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 2, 0, &mut size) };
        let mut memory = vec![0_usize; size.div_ceil(mem::size_of::<usize>())];
        let list: LPPROC_THREAD_ATTRIBUTE_LIST = memory.as_mut_ptr().cast();
        if unsafe { InitializeProcThreadAttributeList(list, 2, 0, &mut size) } == 0 {
            return Err(Error::last("InitializeProcThreadAttributeList"));
        }
        // From now on, dropping it deletes the list.
        let mut attributes = Self {
            memory,
            jobs: PhantomData,
        };
        // The value of this attribute is the handle of the pseudoconsole
        // itself, not a pointer to it, as Microsoft documents.
        attributes.update(
            PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
            ptr::without_provenance(console as usize),
            mem::size_of::<HPCON>(),
        )?;
        attributes.update(
            PROC_THREAD_ATTRIBUTE_JOB_LIST,
            jobs.as_ptr().cast(),
            mem::size_of_val(jobs),
        )?;
        Ok(attributes)
    }

    fn update(&mut self, attribute: u32, value: *const c_void, size: usize) -> Result<(), Error> {
        if unsafe {
            UpdateProcThreadAttribute(
                self.as_mut_ptr(),
                0,
                attribute as usize,
                value,
                size,
                ptr::null_mut(),
                ptr::null(),
            )
        } == 0
        {
            return Err(Error::last("UpdateProcThreadAttribute"));
        }
        Ok(())
    }
}

impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.as_mut_ptr()) };
    }
}
```

- A lista de atributos é opaca: na primeira chamada, Windows di cantos bytes necesita para dous atributos e, na segunda, prepáraa.
- A memoria é un `Vec<usize>`, e non de bytes, para que estea aliñada coma un `usize` (8 bytes en x64), como espera Windows. `div_ceil` redondea cara arriba o número de elementos.
- O `Attributes` créase despois de preparar a lista, porque o seu `Drop` a borra, e só se pode borrar unha lista preparada.
- `update` engade un atributo. O valor do atributo `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` é o propio `HPCON`, e non un punteiro a el, como documenta Microsoft. `ptr::without_provenance` converte o número nun punteiro que non apunta a ningunha memoria de Rust.
- O valor de `PROC_THREAD_ATTRIBUTE_JOB_LIST` si é un punteiro: á lista de *jobs*, cos seus bytes (`size_of_val`, o tamaño dun *handle* por cada *job*). Microsoft pide que o valor dure ata que se borre a lista (`DeleteProcThreadAttributeList`), é dicir, tanto coma o `Attributes`. Iso é o que di o tempo de vida `'a`: o `Attributes` toma prestada a lista de *jobs*, e o compilador non deixa que se destrúa antes. `PhantomData` é un campo sen tamaño que só serve para levar ese préstamo.
- Mover o `Vec` ao `Attributes` non move a súa memoria, así que o punteiro `list` segue valendo.

### Os axudantes: `coord`, `null_terminated`, `environment_block`, `invalid_input`, `event`, `job` e `pipe`

```rust
fn coord(size: GridSize, function: &'static str) -> Result<COORD, Error> {
    match (i16::try_from(size.columns), i16::try_from(size.rows)) {
        (Ok(columns @ 1..), Ok(rows @ 1..)) => Ok(COORD {
            X: columns,
            Y: rows,
        }),
        _ => {
            let message = format!("{} x {} cells is not a valid size", size.columns, size.rows);
            Err(Error::new(
                function,
                io::Error::new(io::ErrorKind::InvalidInput, message),
            ))
        }
    }
}
```

- Un `COORD` garda as dúas medidas en números de 16 bits con signo, e o ConPTY necesita polo menos unha cela: de 1 a 32 767 columnas e filas.
- `columns @ 1..` é un patrón: acepta o valor se é 1 ou máis, e gárdao en `columns`.
- `function`, desde a subfase 1.9, é o nome da función para a mensaxe de erro: `CreatePseudoConsole` en `spawn` (desde o M3, en [`spawn_in`](#spawn_in-e-creation)), e `ResizePseudoConsole` en [`Input::resize`](#input). Así, o erro di en que paso foi: por exemplo, `ResizePseudoConsole failed: 80 x 0 cells is not a valid size`.

```rust
fn null_terminated(text: &str, what: &str) -> Result<Vec<u16>, Error> {
    if text.contains('\0') {
        return Err(invalid_input(format!("{what} has a null character")));
    }
    Ok(wide(text))
}

fn environment_block(block: &[u16]) -> Result<&[u16], Error> {
    if block.ends_with(&[0, 0]) {
        Ok(block)
    } else {
        Err(invalid_input(
            "the environment block does not end with two null characters",
        ))
    }
}

fn invalid_input(message: impl Into<String>) -> Error {
    Error::new(
        "CreateProcessW",
        io::Error::new(io::ErrorKind::InvalidInput, message.into()),
    )
}
```

Desde a subfase 2.5, os tres preparan para `CreateProcessW` o que lle pasa `spawn` (desde o M3, [`spawn_in`](#spawn_in-e-creation), para o escritor), e rexeitan o que non lle serve, antes de crear nada:

- **`null_terminated`**, o `command_line_of` de ata a 2.4, agora tamén para o cartafol: rexeita un carácter nulo, que cortaría o texto sen avisar, porque Windows le cada texto ata o primeiro nulo, e converte o texto a UTF-16 con [`wide`](#cratesmeiga-winsrclibrs). `what` di que texto é, para a mensaxe de erro: `CreateProcessW failed: the command line has a null character`, a mensaxe de antes, ou `CreateProcessW failed: the folder has a null character`.
- **`environment_block`** comproba que o bloque do contorno remata en dous nulos: o da última variábel e o que remata o bloque, ou os dous dun bloque baleiro. Windows le un bloque ata a primeira cadea baleira e, sen eles, seguiría lendo despois do final do bloque, na memoria que vén detrás. Esta comprobación é a que fai seguro o bloque `unsafe` de [`start`](#start-e-attributes). Non mira o resto do bloque, coma a orde das variábeis, que non afecta á memoria: ordénaas `Environment::block` ([Código › meiga-core › `environment.rs`](meiga-core.md#cratesmeiga-coresrcenvironmentrs)). Devolve o mesmo *slice*, sen copialo: desde o M3, cópiao despois `spawn_in`, para o escritor.
- **`invalid_input`** fai o erro dun dato que se rexeita antes de chamar a Windows: co nome da función que fallaría, `CreateProcessW`, coma `coord` co da súa, e o tipo `InvalidInput` ([`Error::new`](#cratesmeiga-winsrcerrorrs)). `impl Into<String>` acepta un texto fixo, coma o de `environment_block`, ou un feito con `format!`, coma o de `null_terminated`.

`event` crea un evento sen sinalar e sen nome, de reinicio automático ou, se se lle pide, manual. `pipe` crea unha tubaxe co tamaño pedido e sen `SECURITY_ATTRIBUTES`, así que os seus *handles* non se herdan. Os *handles* novos van nun `OwnedHandle` desde o momento en que se crean, para que sempre se pechen.

```rust
fn job() -> Result<OwnedHandle, Error> {
    let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if handle.is_null() {
        return Err(Error::last("CreateJobObjectW"));
    }
    let job = unsafe { OwnedHandle::from_raw_handle(handle) };
    // Without it, the programs that ask to leave the job, with
    // CREATE_BREAKAWAY_FROM_JOB, would not start. It is an extended limit.
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_BREAKAWAY_OK;
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast(),
            mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        return Err(Error::last("SetInformationJobObject"));
    }
    Ok(job)
}
```

`job` crea o *job* da sesión, sen nome ([Tecnoloxías › Procesos, tubaxes e eventos](../tecnoloxias.md#32-procesos-tubaxes-e-eventos)):

- Só ten un límite, `JOB_OBJECT_LIMIT_BREAKAWAY_OK`: os programas que piden saír do *job* poden facelo. Sen el, Windows non deixaría arrancalos. É un límite estendido, así que vai na estrutura `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, dentro da básica: coa básica, `SetInformationJobObject` falla co erro 87, `ERROR_INVALID_PARAMETER`.
- Non leva `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`: cando se pecha o seu *handle*, ao destruírse o `Shared`, os programas que aínda estean no *job* seguen vivos ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)).

### Probas

| Proba | Que comproba |
|---|---|
| `sizes_must_fit_in_a_coord` | 80 × 25 dá o mesmo `COORD`; 32 767 columnas valen; 32 768 columnas, ou 0 filas, non. Desde a subfase 1.9, o erro leva o nome da función que recibe `coord`: con `ResizePseudoConsole`, a súa mensaxe empeza por `ResizePseudoConsole`. |
| `command_lines_and_folders_cannot_have_null_characters` | Ata a subfase 2.4, `command_lines_cannot_have_null_characters`. `cmd` convértese en `[99, 109, 100, 0]`, rematado en 0; e, desde a 2.5, un cartafol cun carácter nulo é un erro, coa mensaxe `CreateProcessW failed: the folder has a null character`. Ata a 2.4, o erro era o dunha liña de comandos cun carácter nulo. |
| `an_environment_block_ends_with_two_null_characters` | Desde a 2.5. Valen un bloque baleiro, `[0, 0]`, e un con `A=1` e os seus dous nulos; non valen un que remata nun só nulo, un nulo só nin un bloque sen nada. |
| `a_pseudoconsole_that_may_wait_closes_on_a_thread_of_its_own` | Desde o M2. [`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all) volta en menos de 2 s cunha pseudoconsola que pode agardar, aínda que o seu peche segue agardando, e o peche remata despois noutro fío, en canto a proba o deixa. Unha que non pode agardar péchase no fío que chama. Desde a 4.5, a proba agarda por ese fío co `JoinHandle` que devolve `close_console`, e unha que non pode agardar non dá ningún (`None`). |
| `the_writer_creates_the_session_with_what_it_was_given_meanwhile` | Desde o M3. `spawn` volta antes de que o escritor cree a pseudoconsola, que crea co tamaño co que empezou a sesión, 80 × 25; mentres tanto, non hai programa nin pseudoconsola. O que se escribe e o tamaño que recibe a sesión mentres tanto, `ola` e 101 × 31, agardan: `cmd` le a liña e móstraa dúas veces, `olaola`, e remata co código 0; o programa ten número, e a pseudoconsola recibiu o tamaño novo. |
| `a_session_closed_while_its_pseudoconsole_is_created_does_not_start_its_program` | Desde o M3. Unha sesión que se pecha mentres o escritor crea a pseudoconsola non arranca o seu programa, que escribiría un arquivo, e remata sen código de saída; e o seu escritor, aínda na porta, pasa a [`CLOSING`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions), así que meiga tamén agarda por el antes de saír ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 3). |
| `a_session_closed_before_its_writer_creates_it_creates_nothing` | Desde o M3. Cunha sesión xa pechada, `create` non chama á función que crea a pseudoconsola, e non deixa pseudoconsola, fallo nin programa. |
| `a_pseudoconsole_that_cannot_be_created_tells_why` | Desde o M3. Cun ConPTY que non crea a pseudoconsola, a sesión remata con `failed`, co erro 87 de `CreatePseudoConsole`, sen saída e sen programa. Co ConPTY empaquetado, o erro leva o nome da súa función, `ConptyCreatePseudoConsole`. |
| `what_is_not_valid_fails_before_the_session_starts` | Desde o M3. Un cartafol cun carácter nulo, desde a 4.5 tamén o preferido, co mesmo erro, un bloque do contorno sen os dous nulos do final, unha liña de comandos cun carácter nulo e un tamaño de 0 columnas: `spawn` devolve o erro no momento, e o `Output` destrúese sen que ninguén o chame. |
| `a_program_that_cannot_start_leaves_its_pseudoconsole_to_the_writer` | Desde o M3. Cun cartafol que non existe, `create` apunta o erro 267, `ERROR_DIRECTORY`, e deixa no estado a pseudoconsola, sen programa, para que a peche o escritor; e a sesión xa está rematada: unha entrada e un tamaño que chegan entón, antes de que o escritor peche a pseudoconsola, non quedan nela (`fail`). |
| `the_writer_and_the_reader_get_the_number_of_the_program_when_it_starts` | Desde o M3. Mentres o escritor crea a pseudoconsola, os fíos chámanse `conpty reader` e `conpty writer`; en canto arranca o programa, levan o seu número. |
| `the_reader_gets_the_number_of_the_program_whichever_comes_first` | Desde o M3. O lector recibe o número do programa tanto se o programa arranca antes de que se garde o lector coma despois: unha vez dállo `keep_reader`, e a outra, `started`. |
| `a_reader_that_starts_after_the_program_takes_its_number` | Desde o M3. Un lector que empeza cando o programa xa arrancou ponse el mesmo o número, que a biblioteca estándar lle borraría; e, cando se pecha a saída, di que a sesión rematou. |
| `the_input_waits_for_the_program_and_stops_with_the_session` | Desde o M3. Sen pseudoconsola, `write` garda a entrada e esperta o escritor unha soa vez, e `resize` garda o tamaño; nada que escribir non esperta a ninguén, e un tamaño que non cabe é un erro. Con `finished`, ou coa sesión pechada, ningún dos dous fai nada. |
| `a_size_that_the_pseudoconsole_does_not_take_is_an_error` | Desde o M3. Se a función do ConPTY non acepta o tamaño, `resize` devolve o erro de `ResizePseudoConsole`. |
| `the_conpty_next_to_the_executable_is_loaded_once` | Desde o M3. `Choice::NextToExe` dá sempre o mesmo ConPTY, que nas probas é o de Windows: non teñen `conpty.dll` ao lado. |
| `the_connection_is_seen_wherever_the_output_is_split` | Desde o M3. `ConnectionWatch` atopa `CONNECTED` despois do que escribe antes o ConPTY empaquetado, `ESC [ 1 t`, `ESC [ c` e `ESC [ ? 1004 h`, coa saída partida en tres lecturas por calquera par de sitios: só a lectura co último byte da secuencia a completa. |
| `a_byte_that_breaks_the_connection_can_only_start_it_again` | Desde o M3. Un ESC que rompe a coincidencia empézaa outra vez, e a secuencia enteira despois del atópase; outro byte non, e o que rompeu non conta: con `x` no medio, con `l` no canto de `h`, con `?1004h`, sen o ESC e sen o `h`, non hai conexión. |
| `the_connection_is_seen_once` | Desde o M3. Despois de atopala, nin a secuencia outra vez nin todo o principio da saída a completan. |
| `the_connection_is_looked_for_only_at_the_start_of_the_output` | Desde o M3. Atópase ao principio, e tamén se o seu último byte é o último dos `CONNECT_SCAN` primeiros, con eses bytes en dúas lecturas; un byte máis tarde, xa non. E, unha vez que deixa de mirar, non volta. |
| `a_closed_session_waits_for_its_program_to_connect_but_not_for_ever` | Desde o M3. `wait_until_connected` volta no momento, e di que o programa se conectou, se xa se conectara; e en canto se conecta, se o fai mentres agarda. Volta no momento, sen conexión, se xa rematou o programa ou o ConPTY; e, sen ningún dos tres, despois de arredor dun segundo, o que se decidiu: a proba mídeo así, e non con `CONNECT_TIMEOUT_MS`, para que cambiar o valor sexa unha decisión. O programa é un evento, coma noutras probas: sen sinalar, un programa que corre, e sinalado, un que rematou. |
| `a_close_notes_whether_the_program_had_connected_then` | Desde o M3. `Input::close` apunta que a sesión se pecha antes da conexión se o lector aínda non a vira, aínda que a vexa despois; e non o apunta se xa a vira. |
| `a_session_closed_before_its_program_connects_ends_it_once_it_has` | Desde o M3. Unha sesión de `cmd` que se pecha antes de que o lector vexa a conexión, coma unha tab que se pecha ao abrirse: o escritor non pecha a pseudoconsola mentres agarda, e en canto o lector apunta a conexión, remata `cmd` co código 1, e non `0xC000013A`, e pecha a pseudoconsola, como moito medio segundo despois; e todo sen os 10 s dunha sesión bloqueada. A proba detén o lector co bloque que ten `CONNECTED`, para que o peche chegue antes sempre; mentres tanto, `cmd` xa corre, coma cun lector que se atrasa, e o escritor remátao igual. |
| `a_session_whose_connection_is_not_seen_in_a_second_closes_as_any_other` | Desde o M3, coa terceira revisión do código. Unha sesión de `cmd` que se pecha antes de que o lector vexa a conexión, e cuxo lector non a ve ata que se pecha a pseudoconsola, coma cun programa que nunca se conecta: o escritor agarda un segundo e pecha a pseudoconsola coma en calquera outra sesión, sen rematar os programas, e `cmd`, que xa se conectara, recibe o peche, `0xC000013A`. Só se `cmd` tardase máis dese segundo en rematar de conectarse, nunha máquina moi ocupada, podería perder o peche: entón acepta o código 1, pero só 10 s ou máis despois, coma nunha sesión bloqueada. |
| `the_writer_ends_once_its_reader_has_told_the_end_and_ended` | Desde a subfase 4.5. O escritor dunha sesión de `cmd /d /c exit`, cuxo lector tarda 300 ms en contar o fin, remata despois del: cando `join` volta, o lector xa rematou, e xa contou o fin. Sen a espera, o escritor remataría antes ca el. |
| `the_writer_ends_once_the_thread_that_closes_its_pseudoconsole_has_ended` | Desde a subfase 4.5. Co ConPTY de Windows e unha función de peche que tarda 300 ms despois da de Windows, o escritor dunha sesión de `cmd /d /c exit` remata despois do fío que pecha a súa pseudoconsola: cando `join` volta, a función de peche xa voltou, e a sesión rematou co código 0. Sen a espera, o escritor remataría antes. |

```rust
#[test]
fn a_pseudoconsole_that_may_wait_closes_on_a_thread_of_its_own() {
    let console = |handle, may_wait| PseudoConsole {
        handle,
        close: slow_close,
        resize: no_resize,
        may_wait,
    };
    let started = Instant::now();
    let closer = close_console(console(1, true));
    let waited = started.elapsed();
    assert!(
        waited < Duration::from_secs(2),
        "the writer waited {waited:?}"
    );
    assert_eq!(closer_of(1), None);
    let (released, changed) = &RELEASED;
    *released.lock().unwrap_or_else(PoisonError::into_inner) = true;
    changed.notify_all();
    // The writer waits for it at its end.
    closer.expect("a thread closes it").join().unwrap();
    let this = thread::current().id();
    assert!(closer_of(1).is_some_and(|closer| closer != this));
    // The bundled ConPTY closes on the writer. The one of Windows always
    // closes on a thread of its own, which ends at once since 24H2.
    assert!(close_console(console(2, false)).is_none());
    assert_eq!(closer_of(2), Some(this));
}
```

A proba de `close_console` non usa ningún ConPTY. As súas pseudoconsolas levan os *handles* 1 e 2, que non son de ningunha, e unha función de peche falsa, `slow_close`, que fai coma o `ClosePseudoConsole` de Windows anterior a Windows 11 24H2 nunha sesión bloqueada: agarda ata que a proba a deixa voltar, ou 5 s como moito, e despois apunta que pseudoconsola pechou e en que fío. A proba déixaa voltar cun `Mutex<bool>` e un `Condvar`, `RELEASED`: `wait_timeout_while` dorme ata que o valor é `true` e o `Condvar` avisa, ou ata que pasa o tempo. O que pechou vai en `CLOSED`, e `closer_of` busca nel o fío que pechou un *handle*. `no_resize` só está para encher o campo `resize`. Despois de deixala voltar, a proba agarda polo fío do peche co `JoinHandle` que devolve `close_console` (`join`), coma o escritor ao final, e mira en que fío pechou o *handle* 1; ata a 4.5, miraba cada 10 ms, durante 5 s como moito, se xa rematara. Desde a 4.5, comproba tamén que unha que non pode agardar non dá ningún fío (`None`); e, coma di desde `04215bd` o último comentario, só o ConPTY empaquetado pecha no escritor: o de Windows pecha sempre nun fío propio, que desde 24H2 remata no momento. Os dous `static` son do módulo das probas, e só os usa esta proba. Os *handles* falsos só valen con esta función de peche: o `Drop` dunha `PseudoConsole` chama sempre á súa. Fallan esta proba unha copia de `close_console` que pecha sempre no escritor, que agarda os 5 s de `slow_close`, e outra que pecha sempre nun fío.

As doce primeiras probas do M3 crean sesións co código de verdade, con `Conpty::spawn` ou chamando elas mesmas a `create` e a `read_output`, e algunhas con `cmd`. Pero, coma di o comentario que as presenta, usan ConPTY falsos: o de Windows, coa súa función de crear cambiada por unha que agarda nunha **porta** ata que a proba a abre. Así, a proba pode facer cousas mentres o escritor crea a pseudoconsola, que doutro xeito sería un intre:

```rust
// The sessions that the writer creates (ADR 0028), with fake ConPTYs:
// ones of Windows whose create function waits at a gate until the test
// opens it, so that the test can act while the writer creates the
// pseudoconsole.

/// `E_INVALIDARG`, as a fake function fails.
const INVALID_ARGUMENT: HRESULT = 0x8007_0057_u32 as HRESULT;

/// In the flags of a fake ConPTY: its create function fails, once its
/// gate opens.
const FAILS: u32 = 0x8000_0000;

/// What the fake ConPTYs of the tests did, and the gates of their create
/// functions: by the flags of each one, which tell the tests apart, the
/// sizes that it created pseudoconsoles with, and whether its gate is
/// open; and the sizes that pseudoconsoles were given.
struct Fakes {
    created: BTreeMap<u32, Vec<(i16, i16)>>,
    open: BTreeMap<u32, bool>,
    resized: Vec<(i16, i16)>,
}

static FAKES: (Mutex<Fakes>, Condvar) = (
    Mutex::new(Fakes {
        created: BTreeMap::new(),
        open: BTreeMap::new(),
        resized: Vec::new(),
    }),
    Condvar::new(),
);

fn fakes() -> MutexGuard<'static, Fakes> {
    FAKES.0.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Notes the size, waits until the gate of `flags` opens, or 30 s at
/// most, and then creates a pseudoconsole of Windows, or fails if the
/// flags have [`FAILS`].
extern "system" fn gated_create(
    size: COORD,
    input: HANDLE,
    output: HANDLE,
    flags: u32,
    console: *mut HPCON,
) -> HRESULT {
    let (fakes, changed) = &FAKES;
    let mut noted = fakes.lock().unwrap_or_else(PoisonError::into_inner);
    noted
        .created
        .entry(flags)
        .or_default()
        .push((size.X, size.Y));
    changed.notify_all();
    let (opened, _) = changed
        .wait_timeout_while(noted, Duration::from_secs(30), |fakes| {
            !fakes.open.get(&flags).copied().unwrap_or(false)
        })
        .unwrap_or_else(PoisonError::into_inner);
    drop(opened);
    if flags & FAILS != 0 {
        return INVALID_ARGUMENT;
    }
    unsafe { CreatePseudoConsole(size, input, output, 0, console) }
}

/// Gives a pseudoconsole of Windows another size, and notes it.
extern "system" fn noted_resize(console: HPCON, size: COORD) -> HRESULT {
    fakes().resized.push((size.X, size.Y));
    unsafe { ResizePseudoConsole(console, size) }
}

extern "system" fn failing_resize(_: HPCON, _: COORD) -> HRESULT {
    INVALID_ARGUMENT
}

extern "system" fn no_close(_: HPCON) {}

/// The ConPTY of Windows, with the create function that waits at the
/// gate of `flags`.
fn gated(flags: u32) -> Conpty {
    Conpty {
        source: Source::System,
        create: gated_create,
        close: ClosePseudoConsole,
        resize: noted_resize,
        flags,
    }
}

/// Opens the gate of `flags`.
fn open(flags: u32) {
    fakes().open.insert(flags, true);
    FAKES.1.notify_all();
}

/// Waits until the create function of `flags` is called, and returns the
/// sizes that it got.
fn wait_created(flags: u32) -> Vec<(i16, i16)> {
    let (fakes, changed) = &FAKES;
    let fakes = fakes.lock().unwrap_or_else(PoisonError::into_inner);
    let (fakes, _) = changed
        .wait_timeout_while(fakes, Duration::from_secs(30), |fakes| {
            !fakes.created.contains_key(&flags)
        })
        .unwrap_or_else(PoisonError::into_inner);
    fakes.created.get(&flags).cloned().unwrap_or_default()
}
```

- **`Fakes`** garda o que fixeron as funcións falsas, nun `static` co seu `Condvar`, `FAKES`, coma di o seu comentario: por cada ConPTY falso, os tamaños cos que creou pseudoconsolas (`created`) e se a súa porta está aberta (`open`); e os tamaños que recibiron as pseudoconsolas (`resized`). Cada ConPTY falso distínguese polos seus *flags*: cada proba usa un número propio (`0x0001_0000`, `0x0002_0000`…), que o ConPTY lle pasa á súa función de crear, así que as probas, que corren á vez, non se mesturan. Os mapas son `BTreeMap`, porque `BTreeMap::new` é `const fn`, e pódese usar nun `static`. `fakes` colle o `Mutex` aínda que estea envelenado.
- **`gated_create`** ten a firma das funcións que crean pseudoconsolas (`CreateFn`). Apunta o tamaño, avisa co `Condvar` e agarda a que se abra a porta dos seus *flags*, 30 s como moito; despois crea unha pseudoconsola de verdade con `CreatePseudoConsole`, a de Windows, sen *flags*, ou falla con `E_INVALIDARG` (`INVALID_ARGUMENT`) se os *flags* levan `FAILS`. **`noted_resize`** apunta o tamaño e chama a `ResizePseudoConsole`. **`failing_resize`** sempre falla, e **`no_close`** non fai nada: son para unha pseudoconsola de mentira, co *handle* 1, que non existe.
- **`gated`** fai o ConPTY falso: o de Windows (`Source::System`), con `gated_create`, `noted_resize` e o peche de Windows. **`open`** abre a porta duns *flags*, e **`wait_created`** agarda, 30 s como moito, a que se chame a función de crear duns *flags*, e dá os tamaños que recibiu.

```rust
/// What a session of a test tells.
enum Told {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
}

struct Teller(mpsc::Sender<Told>);

impl Output for Teller {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        let _ = self.0.send(Told::Received(bytes.to_vec()));
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        let _ = self.0.send(Told::Ended(exit_code));
    }

    fn failed(&mut self, error: Error) {
        let _ = self.0.send(Told::Failed(error));
    }
}

/// Waits until a session tells how it ended, and returns it, with all
/// that the session showed.
fn end_of(told: &mpsc::Receiver<Told>) -> (Told, String) {
    let mut shown = Vec::new();
    loop {
        match told.recv_timeout(Duration::from_secs(60)) {
            Ok(Told::Received(bytes)) => shown.extend(bytes),
            Ok(end) => return (end, String::from_utf8_lossy(&shown).into_owned()),
            Err(error) => panic!("{error}: the session did not end"),
        }
    }
}

/// A session as `spawn_in` prepares it, before its writer creates it:
/// what its threads share, with a grid of 80 x 25, what its writer
/// creates it with, and the ends of the pipes that meiga uses, to write
/// the input and to read the output.
fn session(
    conpty: Conpty,
    line: &str,
    folder: Option<&str>,
) -> (Shared, Creation, OwnedHandle, OwnedHandle) {
    let (input_read, input_write) = pipe(0).unwrap();
    let (output_read, output_write) = pipe(READ_SIZE).unwrap();
    let shared = Shared {
        event: event(false).unwrap(),
        output_closed: event(true).unwrap(),
        connected: event(true).unwrap(),
        process: OnceLock::new(),
        reader: OnceLock::new(),
        job: job().unwrap(),
        state: Mutex::new(State {
            size: COORD { X: 80, Y: 25 },
            ..State::default()
        }),
    };
    let creation = Creation {
        conpty: Choice::Given(conpty),
        command_line: wide(line),
        folder: folder.map(wide),
        preferred: None,
        environment: None,
        input: input_read,
        output: output_write,
    };
    (shared, creation, input_write, output_read)
}

/// The name of `thread`, as Windows has it.
fn description(thread: HANDLE) -> String {
    let mut text: PWSTR = ptr::null_mut();
    let result = unsafe { GetThreadDescription(thread, &mut text) };
    assert!(result >= 0, "GetThreadDescription failed: {result:#x}");
    let mut length = 0;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
        let name = String::from_utf16_lossy(slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        name
    }
}
```

- **`Told`** e **`Teller`** son o `Output` destas probas, coma o `Channel` das de integración: envía por unha canle todo o que conta a sesión. **`end_of`** agarda, 60 s como moito, a que a sesión diga como rematou, e devolve iso e todo o que mostrou.
- **`session`** prepara unha sesión coma `spawn_in`, sen lanzar os fíos, coma di o seu comentario: o estado, cunha grella de 80 × 25; o `Creation`, co ConPTY, a liña de comandos e o cartafol, e desde a 4.5 sen cartafol preferido; e os extremos das tubaxes de meiga, para escribir a entrada e ler a saída. Así, unha proba pode chamar ela mesma a `create` ou a `read_output`. Devolve o `Shared` sen `Arc`: as probas que o comparten cun fío métenno nun. O cartafol preferido próbano só as de integración, co escritor de verdade ([`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs)): `Teller` non ten `fell_back`, e usa o corpo por defecto, que non fai nada.
- **`description`** le o nome dun fío con `GetThreadDescription`, que dá un texto en UTF-16 rematado en 0, na memoria de Windows: a función mide o texto ata o 0, cópiao nun `String` e libera a memoria con `LocalFree`.

A primeira, por exemplo, usa a porta para escribir e cambiar o tamaño mentres o escritor crea a pseudoconsola:

```rust
#[test]
fn the_writer_creates_the_session_with_what_it_was_given_meanwhile() {
    const FLAGS: u32 = 0x0001_0000;
    let (sender, told) = mpsc::channel();
    // cmd reads a line and shows it twice: "olaola" only comes from cmd.
    let pty = gated(FLAGS)
        .spawn(
            &Command::new("cmd /d /v:on /c \"set /p M=& echo !M!!M!\""),
            GridSize::new(80, 25),
            Teller(sender),
        )
        .unwrap();
    // spawn has returned, and the writer creates the pseudoconsole, with
    // the size that the session started with.
    assert_eq!(wait_created(FLAGS), [(80, 25)]);
    assert_eq!(pty.process_id(), None);
    assert!(pty.input.shared.lock().console.is_none());
    // What the window gives meanwhile waits for the pseudoconsole and
    // for the program, as in a tab that opens.
    pty.input().write(b"ola\r");
    pty.resize(GridSize::new(101, 31)).unwrap();
    open(FLAGS);
    let (end, shown) = end_of(&told);
    assert!(matches!(end, Told::Ended(Some(0))), "{shown:?}");
    assert!(shown.contains("olaola"), "{shown:?}");
    assert!(pty.process_id().is_some());
    // The writer gave the new size to the pseudoconsole once it had it.
    assert!(fakes().resized.contains(&(101, 31)));
}
```

- `wait_created` volta cando o escritor xa chamou á función de crear, que agarda na porta: `spawn` xa voltou, e a sesión aínda non ten programa nin pseudoconsola. Entón a proba escribe e cambia o tamaño, coma unha xanela que recibe teclas e un tamaño novo mentres se abre unha tab, e abre a porta.
- A liña de comandos é a da [proba de integración](#cratesmeiga-wintestsconptyrs) do fío lector: `cmd` le unha liña e móstraa dúas veces, e `olaola` só pode vir de `cmd`.
- A proba le campos privados da sesión (`pty.input.shared`), porque está no mesmo módulo.

As oito probas do peche antes da conexión chegaron co seu arranxo, tamén no M3 ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisión 8), a última coa terceira revisión do código. As catro de `ConnectionWatch` dánlle saídas inventadas: `PREAMBLE` é o que escribe o ConPTY empaquetado cando se lle conecta o primeiro programa, coma di o seu comentario. A da espera e a do peche preparan as sesións con `session`, e o programa da espera é un evento. E as dúas últimas usan outro ConPTY falso, o de Windows coa porta xa aberta e unha función de peche que apunta cando pecha, e un `Output` que detén o lector cando ve `CONNECTED`:

```rust
/// When [`noted_close`] closed each pseudoconsole, in the slot of each
/// test that uses it: the tests run at the same time.
static CLOSED_AT: [Mutex<Vec<Instant>>; 2] = [Mutex::new(Vec::new()), Mutex::new(Vec::new())];

/// When the pseudoconsoles of the test of `slot` closed.
fn closed_at(slot: usize) -> MutexGuard<'static, Vec<Instant>> {
    CLOSED_AT[slot]
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Notes when it closes a pseudoconsole of Windows, in the slot of its
/// test, and closes it.
extern "system" fn noted_close<const SLOT: usize>(console: HPCON) {
    closed_at(SLOT).push(Instant::now());
    unsafe { ClosePseudoConsole(console) };
}

/// Tells what a session shows and how it ends, as [`Teller`], but holds
/// the reader with the output that completes CONNECTED, before the
/// reader notes the connection, until the test lets it go: until then,
/// as far as the session knows, its program has not connected.
struct Holder {
    told: mpsc::Sender<Told>,
    shown: Vec<u8>,
    /// Tells the test that it holds the reader, and waits for the test.
    hold: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
}

impl Output for Holder {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        self.shown.extend_from_slice(bytes);
        if self
            .shown
            .windows(CONNECTED.len())
            .any(|shown| shown == CONNECTED)
            && let Some((holding, go)) = self.hold.take()
        {
            let _ = holding.send(());
            let _ = go.recv();
        }
        let _ = self.told.send(Told::Received(bytes.to_vec()));
    }

    fn ended(&mut self, exit_code: Option<u32>) { … }

    fn failed(&mut self, error: Error) { … }
}

#[test]
fn a_session_closed_before_its_program_connects_ends_it_once_it_has() {
    const FLAGS: u32 = 0x0007_0000;
    open(FLAGS);
    let conpty = Conpty {
        close: noted_close::<0>,
        ..gated(FLAGS)
    };
    closed_at(0).clear();
    let (sender, told) = mpsc::channel();
    let (holding, held) = mpsc::channel();
    let (go, waiting) = mpsc::channel();
    let pty = conpty
        .spawn(
            &Command::new("cmd /d /k"),
            GridSize::new(80, 25),
            Holder {
                told: sender,
                shown: Vec::new(),
                hold: Some((holding, waiting)),
            },
        )
        .unwrap();
    held.recv_timeout(Duration::from_secs(30))
        .expect("ConPTY did not write CONNECTED");
    drop(pty);
    thread::sleep(Duration::from_millis(200));
    assert!(closed_at(0).is_empty());
    let released = Instant::now();
    go.send(()).unwrap();
    let (end, shown) = end_of(&told);
    let ended = released.elapsed();
    assert!(
        matches!(end, Told::Ended(Some(KILLED_EXIT_CODE))),
        "{shown:?}"
    );
    assert!(ended < Duration::from_secs(5), "{ended:?}");
    let closed = closed_at(0);
    assert_eq!(closed.len(), 1);
    let after = closed
        .first()
        .and_then(|closed| closed.checked_duration_since(released));
    assert!(
        after.is_some_and(|after| after < Duration::from_millis(500)),
        "released {released:?}, closed {closed:?}"
    );
}

/// `STATUS_CONTROL_C_EXIT`: the exit code of a console program that gets
/// `CTRL_CLOSE_EVENT`, as cmd.
const CONSOLE_CLOSED: u32 = 0xC000_013A;

#[test]
fn a_session_whose_connection_is_not_seen_in_a_second_closes_as_any_other() {
    const FLAGS: u32 = 0x0008_0000;
    open(FLAGS);
    let conpty = Conpty {
        close: noted_close::<1>,
        ..gated(FLAGS)
    };
    closed_at(1).clear();
    let (sender, told) = mpsc::channel();
    let (holding, held) = mpsc::channel();
    let (go, waiting) = mpsc::channel();
    let pty = conpty
        .spawn(
            &Command::new("cmd /d /k"),
            GridSize::new(80, 25),
            Holder {
                told: sender,
                shown: Vec::new(),
                hold: Some((holding, waiting)),
            },
        )
        .unwrap();
    held.recv_timeout(Duration::from_secs(30))
        .expect("ConPTY did not write CONNECTED");
    let dropped = Instant::now();
    drop(pty);
    let deadline = dropped + Duration::from_secs(10);
    while closed_at(1).is_empty() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    let closed = closed_at(1)
        .first()
        .and_then(|closed| closed.checked_duration_since(dropped));
    go.send(()).unwrap();
    let (end, shown) = end_of(&told);
    let ended = dropped.elapsed();
    assert!(
        closed.is_some_and(|closed| {
            closed > Duration::from_millis(900) && closed < Duration::from_secs(3)
        }),
        "closed {closed:?} after the drop"
    );
    assert!(
        matches!(end, Told::Ended(Some(CONSOLE_CLOSED)))
            || matches!(end, Told::Ended(Some(KILLED_EXIT_CODE)))
                && ended >= Duration::from_secs(10),
        "{shown:?} after {ended:?}"
    );
}
```

- **`noted_close`** apunta o momento no que pecha na lista da súa proba en `CLOSED_AT`, e pecha a pseudoconsola coa función de Windows. As dúas probas que a usan corren á vez, coma todas as probas de Rust, cada unha no seu fío, e cada unha ten a súa lista: o número que lle dá á función, `noted_close::<0>` e `noted_close::<1>`, é un parámetro constante (`const SLOT`), porque a función de peche do ConPTY só recibe a pseudoconsola, e `closed_at` dá a lista dese número, co *lock* collido. Ata a terceira revisión do código había unha soa lista, para unha soa proba. Co ConPTY de Windows, o escritor pecha nun fío propio ([`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)), así que o momento é o dese fío, despois de que o escritor decida pechar.
- **`Holder`** é coma `Teller`, e os seus `ended` e `failed` fan o mesmo; pero ademais busca `CONNECTED` no que leva mostrado a sesión, coa súa propia busca, sen `ConnectionWatch`: `windows` dá cada anaco de tantos bytes coma a secuencia. A primeira vez que a atopa, dentro de `received`, no fío lector, avisa a proba e agarda por ela: o lector só apunta a conexión cando `received` volta ([`read_output`](#o-fío-lector-read_output-e-exit_code)), así que, mentres tanto, para a sesión o programa aínda non se conectou, aínda que o ConPTY xa escribise a secuencia. `Option::take` fai que deteña o lector unha soa vez.
- **A primeira** abre unha sesión de `cmd /d /k`, que nunca remata soa, agarda a que o `Holder` deteña o lector e pecha a sesión: o peche chega sempre antes da conexión, sen depender de cando corre cada fío. Na primeira versión do M3, a proba pechaba a sesión en canto existía o programa, e tentábao ata 20 veces, ata pechala antes de que o lector vise a conexión. Despois agarda 200 ms, e comproba que mentres tanto o escritor non pechou a pseudoconsola: agarda a conexión. Mentres tanto, coma di o comentario da proba, que o extracto omite, `cmd` xa corre: o ConPTY respondeulle sen agardar polo lector, coma cando o lector se atrasa ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), consecuencias). Deixa ir o lector e comproba que `cmd` remata co código 1, o de `TerminateJobObject` (`KILLED_EXIT_CODE`), e non co dun programa cuxa consola se pecha, `0xC000013A`, nin bloqueado; que remata antes de 5 s, e non os 10 s despois dos que o escritor remata unha sesión bloqueada; e que a pseudoconsola se pechou unha vez, despois de deixar ir o lector, e menos de medio segundo despois. `checked_duration_since` dá `None` se o peche foi antes. Sen a espera, o peche iría antes da conexión; sen o aviso do lector, 1 s despois do peche; e sen rematar os programas, `cmd` recibiría o peche, ou perderíao e bloquearíase.
- **A segunda**, desde a terceira revisión do código, detén o lector igual e pecha a sesión, pero non o deixa ir ata que o escritor pecha a pseudoconsola: para a sesión, o programa nunca se conecta, coma un con xanela propia. Mira cada 10 ms, 10 s como moito, se xa se pechou, e comproba que se pechou entre 0,9 e 3 s despois do peche, o segundo que agarda o escritor; e que `cmd` remata co código dun programa cuxa consola se pecha, `0xC000013A` (`CONSOLE_CLOSED`): o escritor non rematou os programas, e `cmd`, que xa se conectara, recibiu o peche. Só nunha máquina moi ocupada, se `cmd` tardase máis dese segundo en rematar de conectarse, podería perder o peche: entón a proba acepta o código 1, pero só 10 s ou máis despois do peche, coma nunha sesión bloqueada ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)). A terceira revisión atopou que ningunha proba collía este caso: unha copia que remata os programas de toda sesión pechada antes da conexión, vexa ou non a conexión, pasaba todas, e esta fállaa.

Trinta e dúas copias de `conpty.rs` estragadas a man, coma unha que crea a pseudoconsola aínda que a sesión xa se pechase, unha que non lle dá o tamaño de mentres tanto, unha cuxo lector non se pon o número, unha que pecha sen agardar a que se conecte o programa, unha que agarda e despois pecha coma sempre, unha que agarda dez veces máis, unha que esquece entre dúas lecturas o que xa coincidía de `CONNECTED`, ou unha que remata os programas aínda que non vise a conexión, fallan cada unha as probas que teñen que fallar, estas ou as de integración; a copia sen cambios pásaas todas. Só unha non a colle ningunha, e acéptase: a que mira a conexión cando o escritor chega ao peche, e non ao pechar a sesión, que só se diferencia se o lector ve a conexión entre os dous, e as probas non o poden provocar. E `cargo mutants --in-diff`, co *diff* do M3, non deixa vivo ningún mutante de `conpty.rs`: os que non compilan son os que devolverían un `Pty`, un `Conpty` ou un `Process` por defecto, que non existe ([Tecnoloxías › A cobertura e os mutantes](../tecnoloxias.md#64-a-cobertura-e-os-mutantes)). Coas probas do M3, a cobertura das liñas de `conpty.rs` pasou do 89,7 % ao 96,8 %, con todas as do código novo.

Desde a subfase 4.5, unha proba máis, a última ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9):

```rust
#[test]
fn the_writer_ends_once_its_reader_has_told_the_end_and_ended() {
    /// Takes its time to tell the end, as the reader of a tab that drops
    /// a long history.
    struct Slow(mpsc::Sender<()>);

    impl Output for Slow {
        fn received(&mut self, _bytes: &[u8], _input: &Input) {}

        fn ended(&mut self, _exit_code: Option<u32>) {
            thread::sleep(Duration::from_millis(300));
            let _ = self.0.send(());
        }

        fn failed(&mut self, _error: Error) {}
    }

    let (sender, told) = mpsc::channel();
    let mut pty = Conpty::system()
        .spawn(
            &Command::new("cmd /d /c exit"),
            GridSize::new(80, 25),
            Slow(sender),
        )
        .unwrap();
    // The program ends on its own; [`wait_for_closed_sessions`] would
    // join the writer of a closed session in the same way.
    let writer = pty.writer.take().expect("the session is open");
    writer.join().unwrap();
    let reader = pty.input.shared.reader.get().and_then(Option::as_ref);
    assert!(reader.is_some_and(JoinHandle::is_finished));
    assert!(told.try_recv().is_ok());
}
```

- **`Slow`** é un `Output` que tarda en contar o fin, coma di o seu comentario, coma o lector dunha tab que solta un historial longo: o seu `ended` dorme 300 ms e despois avisa pola canle. `received` e `failed` non fan nada.
- **A proba** abre unha sesión de `cmd /d /c exit` no ConPTY de Windows (`Conpty::system()`), que remata soa, e agarda polo seu escritor, que colle do `Pty` (`take`), con `join`, coma faría `wait_for_closed_sessions` co dunha sesión pechada, coma di o comentario. Cando volta, o lector xa rematou (`is_finished`), e o aviso de `ended` xa chegou (`try_recv`, sen agardar). Sen a espera do escritor, `join` voltaría antes de que o lector rematase de dormir, e as dúas comprobacións fallarían.
- **Ao final**, o `Pty` destrúese sen escritor, que xa colleu a proba: o seu `Drop` pecha a sesión, que xa rematou, e non garda nada en `CLOSING`.

E outra, desde a 4.5, para o fío que pecha a pseudoconsola ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9):

```rust
#[test]
fn the_writer_ends_once_the_thread_that_closes_its_pseudoconsole_has_ended() {
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Whether [`lingering_close`] has returned.
    static CLOSED_LATE: AtomicBool = AtomicBool::new(false);

    /// Closes as ClosePseudoConsole of Windows, and then takes its time,
    /// as the one of Windows before 24H2, which frees what it had once
    /// ConPTY ends.
    extern "system" fn lingering_close(console: HPCON) {
        unsafe { ClosePseudoConsole(console) };
        thread::sleep(Duration::from_millis(300));
        CLOSED_LATE.store(true, Ordering::SeqCst);
    }

    let (sender, told) = mpsc::channel();
    let conpty = Conpty {
        close: lingering_close,
        ..Conpty::system()
    };
    let mut pty = conpty
        .spawn(
            &Command::new("cmd /d /c exit"),
            GridSize::new(80, 25),
            Teller(sender),
        )
        .unwrap();
    // The program ends on its own; [`wait_for_closed_sessions`] would
    // join the writer of a closed session in the same way.
    let writer = pty.writer.take().expect("the session is open");
    writer.join().unwrap();
    assert!(CLOSED_LATE.load(Ordering::SeqCst));
    assert!(matches!(end_of(&told).0, Told::Ended(Some(0))));
}
```

- **`lingering_close`** é a función de peche da proba, coma di o seu comentario: pecha coma `ClosePseudoConsole` de Windows, porque a pseudoconsola é dun ConPTY de Windows, e despois tarda 300 ms, coma a de Windows anterior a 24H2, que libera o que tiña cando remata o ConPTY; ao final, apúntao en `CLOSED_LATE`, un `AtomicBool`, coma di o seu. É `extern "system"`, coa firma de `CloseFn`. Os atómicos impórtanse dentro da proba, que é a única que os usa.
- **A proba** fai un ConPTY de Windows con esa función de peche (`..Conpty::system()` pon o resto), así que a súa pseudoconsola pode agardar (`may_wait`), e o escritor péchaa noutro fío ([`close_console`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all)). Abre unha sesión de `cmd /d /c exit`, que remata soa, cun `Teller`, e agarda polo seu escritor, coma a anterior. Cando volta, a función de peche xa voltou (`CLOSED_LATE`), e a sesión rematou co código 0 (`end_of`). Sen `wait_for_closer`, o escritor remataría antes dos 300 ms.

O resto do módulo necesita programas de verdade: compróbano as [probas de integración](#cratesmeiga-wintestsconptyrs).

## `crates/meiga-win/src/profiles.rs`

Desde a subfase 2.5. As **shells instaladas**, das que meiga fai os seus perfís: `detect` atópaas sen lanzar ningún programa, mirando se están nos cartafoles onde as deixan os seus instaladores, e lendo no rexistro de Windows as distribucións de WSL e o cartafol de Git for Windows ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 4, [Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)). O módulo dá tamén dúas cousas que necesitan os perfís e que só sabe Windows: o contorno de meiga, `environment`, e o cartafol do sistema, `system_folder`. O programa chama ás tres ao arrancar, e a `detect` outra vez cada vez que se abre o menú dos perfís, para mostrar as shells que se instalaron mentres tanto ([Código › meiga › `shells.rs`](meiga.md#cratesmeigasrcshellsrs)). O resto, xuntar os perfís co arquivo de configuración, escoller o perfil por defecto e facer a liña de comandos de cada tab, está en `meiga-core`, sen chamar a Windows ([Código › meiga-core › `profile.rs`](meiga-core.md#cratesmeiga-coresrcprofilers)); e o camiño enteiro, do arquivo e das shells á sesión dunha tab, explícase en [Arquitectura › Os perfís e a configuración](../arquitectura.md#os-perfís-e-a-configuración). Os fragmentos de código levan os comentarios `// SAFETY:`, coma os do [portapapeis](#cratesmeiga-winsrcclipboardrs): explican que memoria le e escribe Windows en cada chamada.

### O módulo e as súas constantes

```rust
//! The shells that are installed, found without starting any program (ADR
//! 0022): in the folders where their installers put them, and in the
//! registry, where WSL keeps its distributions and Git for Windows its
//! folder. Also the environment of meiga, and the folder of the system,
//! which the profiles need.
//!
//! The profiles are, in this order, when their programs are there:
//!
//! - PowerShell: the `pwsh.exe` of the newest version that has one in
//!   `%ProgramFiles%\PowerShell`, the one of the Microsoft Store, the one of
//!   scoop, the global tool of .NET, the newest preview in
//!   `%ProgramFiles%\PowerShell`, and the preview of the Microsoft Store;
//! - Windows PowerShell and Command Prompt, in the folder of the system;
//! - each distribution of WSL, the default one first and then the others
//!   by name, if the folder of the system has `wsl.exe`;
//! - Git Bash, in the folder of Git for Windows, or in the one of scoop.
//!
//! A file is there if `GetFileAttributesW` finds it: the programs of the
//! Microsoft Store are aliases, links that only Windows can open.
```

A documentación do módulo resume o que fai: que perfís atopa, en que orde e onde. Cada parte explícase máis abaixo, coa súa función.

**Sen lanzar ningún proceso.** Un terminal pode saber que shells hai lanzando programas: VS Code, por exemplo, lanza `wsl.exe -l -q` para listar as distribucións de WSL. Pero lanzar `wsl.exe` pode arrancar o servizo de WSL e tardar segundos, e o Windows Terminal deixou de facelo en 2022 por iso, e porque enchía o rexistro de eventos de Windows ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L231-L236)). meiga fai coma el: mira se existen uns poucos arquivos e le unhas poucas chaves do rexistro, sen arrancar nada ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 4). Por iso pode buscar as shells outra vez cada vez que se abre o menú dos perfís; en repouso, non fai nada.

**Rutas completas.** Cada perfil que atopa `detect` leva a ruta enteira do seu programa, e non só o seu nome, coma `pwsh`: Windows non o busca no `PATH`, que depende de cada equipo e de cada sesión, e un programa co mesmo nome noutro cartafol non pode pasar pola shell ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), alternativas consideradas). O Windows Terminal fai o mesmo con `wsl.exe`, para que ninguén o suplante desde o `PATH` ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L62-L83)).

```rust
/// The key of the distributions of WSL, under the one of the user.
const LXSS: &str = r"Software\Microsoft\Windows\CurrentVersion\Lxss";

/// The state of a distribution that is installed, and not being installed
/// or removed.
const INSTALLED: u32 = 1;

/// The distributions of WSL that run the engines of Docker Desktop and of
/// Rancher Desktop, not shells, as Windows Terminal leaves out.
const ENGINES: [&str; 2] = ["docker-desktop", "rancher-desktop"];

/// The longest name of a key of the registry, with its null character.
const KEY_NAME: usize = 256;
```

- **`LXSS`**: a chave das distribucións de WSL, baixo a do usuario, `HKEY_CURRENT_USER`: cada usuario ten as súas. `r"…"` é un literal *raw*, no que as barras invertidas quedan tal cal.
- **`INSTALLED`**: o `State` dunha distribución instalada, 1. Mentres se instala é 3, e mentres se desinstala, 4: esas aínda non se poden abrir, ou xa non.
- **`ENGINES`**: o principio dos nomes das distribucións de Docker Desktop e de Rancher Desktop, coma `docker-desktop` ou `docker-desktop-data`. Son os motores deses programas, e non shells: o Windows Terminal tampouco as mostra ([`WslDistroGenerator.cpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/WslDistroGenerator.cpp#L92-L105)).
- **`KEY_NAME`**: o nome dunha chave do rexistro ten como moito 255 caracteres, e 256 co nulo do final. É o tamaño do búfer de [`subkeys`](#key-e-subkeys).

### `environment`

```rust
pub fn environment() -> Environment {
    // SAFETY: it has no preconditions, and returns null if it fails.
    let block = unsafe { GetEnvironmentStringsW() };
    if block.is_null() {
        return Environment::default();
    }
    // The block is a series of null-terminated strings that ends with an
    // empty one.
    let mut end = 0;
    // SAFETY: each string ends with a null character, and the block with an
    // empty string, so the reads stop at its last character.
    unsafe {
        while *block.add(end) != 0 {
            while *block.add(end) != 0 {
                end += 1;
            }
            end += 1;
        }
    }
    // SAFETY: `end` is the last character of the block, which stays valid
    // until it is freed below.
    let environment = Environment::from_block(unsafe { slice::from_raw_parts(block, end + 1) });
    // SAFETY: the block came from GetEnvironmentStringsW, and is not used
    // after this.
    unsafe { FreeEnvironmentStringsW(block) };
    environment
}
```

O contorno de meiga: o mesmo que recibiría un programa que meiga lanzase sen darlle outro ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 9). Paso a paso:

1. **O bloque.** `GetEnvironmentStringsW` dá o contorno do proceso coma un **bloque**: as variábeis, `NOME=valor`, unha detrás doutra, cada unha rematada nun nulo, e outro nulo ao final ([Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)). Non ten condicións, coma di o primeiro `// SAFETY:`, e devolve nulo se falla: entón, un contorno baleiro.
2. **O seu final.** Windows dá un punteiro ao principio do bloque, pero non o seu tamaño. Os dous `while` percórreno: o de dentro avanza ata o nulo dunha variábel, e `end += 1` sáltao; o de fóra para cando a seguinte variábel empeza nun nulo, a cadea baleira do final. Así, con `A=1␀B=2␀␀`, `end` acaba en 8, a posición do último nulo. `block.add(end)` avanza o punteiro `end` unidades UTF-16, e `*` le a unidade. O segundo `// SAFETY:` di por que as lecturas non saen do bloque: cada cadea remata nun nulo, e o bloque nunha cadea baleira, así que o bucle para no seu último carácter.
3. **As variábeis.** `slice::from_raw_parts(block, end + 1)` fai un *slice* de Rust sobre o bloque enteiro, cos seus dous nulos do final, sen copialo. Pódese, coma di o terceiro `// SAFETY:`, porque `end` é o último carácter do bloque, que segue vivo ata que se libera, despois. `Environment::from_block`, de `meiga-core`, copia del as variábeis, tal cal, en UTF-16 ([Código › meiga-core › `environment.rs`](meiga-core.md#cratesmeiga-coresrcenvironmentrs)).
4. **Liberalo.** `FreeEnvironmentStringsW` libera o bloque, que Windows reservou para esta chamada. O último `// SAFETY:` lembra que o bloque veu de `GetEnvironmentStringsW`, e que o *slice* xa non se usa: o `Environment` ten a súa copia.

- **Por que eiquí.** `meiga-core` non chama a Windows: non ten código `unsafe` (`#![forbid(unsafe_code)]`) nin APIs da plataforma. `meiga-win` le o bloque, e `meiga-core` le as variábeis del e fai o bloque dos programas das tabs, cunhas probas que non necesitan Windows.
- **Unha vez.** O programa le o contorno ao arrancar ([Código › meiga › `shells.rs`](meiga.md#cratesmeigasrcshellsrs)). As tabs reciben o que tiña meiga entón, con `TERM_PROGRAM`, `TERM_PROGRAM_VERSION` e `COLORTERM`, e sen as variábeis do Windows Terminal: un `PATH` cambiado despois non o ven ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 9). O mesmo contorno dálle a [`detect`](#detect) os cartafoles do usuario e dos programas, e ao arquivo de configuración, as variábeis `%NOME%` dos seus perfís.

### `system_folder`

```rust
pub fn system_folder() -> Option<String> {
    let mut buffer = [0_u16; 261];
    // SAFETY: the buffer has room for the number of characters that it says.
    let length = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    // 0 if it fails, and more than the buffer if it does not fit, which no
    // folder of the system needs.
    let length = usize::try_from(length).ok()?;
    (1..buffer.len())
        .contains(&length)
        .then(|| String::from_utf16_lossy(&buffer[..length]))
}
```

O cartafol do sistema, coma `C:\WINDOWS\system32`: onde están `cmd.exe`, `wsl.exe` e Windows PowerShell.

- **O búfer.** `GetSystemDirectoryW` escribe o cartafol no búfer, de 261 unidades, na pila, e recibe o seu tamaño: coma di o `// SAFETY:`, Windows non escribe máis do que lle din.
- **O que devolve**, coma di o comentario: o número de caracteres que escribiu, sen o nulo; se o cartafol non cabe, o tamaño que necesitaría, co nulo, que é maior ca o búfer; e 0 se falla. `(1..buffer.len()).contains(&length)` só acepta de 1 a 260, un cartafol que se escribiu enteiro, e o cartafol do sistema é sempre moito máis curto. Con 0 ou con máis, `None`.
- `usize::try_from(length).ok()?` pasa o `u32` ao tipo dos índices: en x64 nunca falla, pero `try_from` evita un `as`. `then` dá `Some` co texto se a condición é certa, e `None` se non; e `String::from_utf16_lossy` convérteo de UTF-16 a un texto de Rust.
- **Para que.** Os perfís de Windows PowerShell, de Command Prompt e de WSL levan os seus programas neste cartafol ([`detect`](#detect)); e `meiga-core` recoñece con el o `wsl.exe` dun perfil, ao que lle pasa o cartafol onde empeza con `--cd` ([Código › meiga-core › `profile.rs`](meiga-core.md#cratesmeiga-coresrcprofilers)). Se fallase, o programa usa `%SystemRoot%\System32` ou, sen esa variábel, `C:\Windows\System32` ([Código › meiga › `shells.rs`](meiga.md#cratesmeigasrcshellsrs)).

### `detect`

```rust
pub fn detect(environment: &Environment, system: &str) -> Vec<Profile> {
    let mut profiles: Vec<Profile> = Vec::new();
    let mut add = |name: &str, program: &str, args: &[&str]| {
        if profiles.iter().any(|profile| profile.name == name) {
            return;
        }
        // Only a program with a quote has no command line, and no file
        // has one.
        if let Some(command) = shell::command_line(program, args) {
            profiles.push(Profile {
                name: name.to_owned(),
                command,
                folder: Folder::Home,
            });
        }
    };
    if let Some(pwsh) = powershell(environment) {
        add(POWERSHELL, &pwsh, &[]);
    }
    let windows_powershell = format!(r"{system}\WindowsPowerShell\v1.0\powershell.exe");
    if is_file(&windows_powershell) {
        add(WINDOWS_POWERSHELL, &windows_powershell, &[]);
    }
    let cmd = format!(r"{system}\cmd.exe");
    if is_file(&cmd) {
        add(COMMAND_PROMPT, &cmd, &[]);
    }
    let wsl = format!(r"{system}\wsl.exe");
    if is_file(&wsl) {
        for name in distributions() {
            add(&name, &wsl, &["-d", &name]);
        }
    }
    if let Some(bash) = git_bash(environment) {
        add(GIT_BASH, &bash, &["-i", "-l"]);
    }
    profiles
}
```

Os perfís das shells instaladas, na orde do menú, cos nomes que lles dá `meiga-core` (`POWERSHELL` é «PowerShell»…), co contorno de meiga para os cartafoles do usuario e dos programas, e co cartafol do sistema:

| Perfil | Programa | Argumentos |
|---|---|---|
| PowerShell | O primeiro `pwsh.exe` que atopa [`powershell`](#powershell-newest_first-e-subfolders) | — |
| Windows PowerShell | `WindowsPowerShell\v1.0\powershell.exe`, no cartafol do sistema | — |
| Command Prompt | `cmd.exe`, no cartafol do sistema | — |
| Cada distribución de WSL, co seu nome | `wsl.exe`, no cartafol do sistema | `-d <nome>` |
| Git Bash | O primeiro `bash.exe` que atopa [`git_bash`](#git-bash-git_bash) | `-i -l` |

- **A orde** é a da decisión 4 do [ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md): primeiro PowerShell, que é tamén o perfil por defecto se está (decisión 5); despois as dúas shells que trae Windows; as distribucións de WSL, a por defecto primeiro; e Git Bash. As distribucións só se buscan se o cartafol do sistema ten `wsl.exe`: sen el non se poderían abrir, aínda que o rexistro as teña.
- **`add`** é un *closure* que engade un perfil. É `mut` porque cambia `profiles`, que ten prestado mentres vive: por iso `detect` pode devolver `profiles` só despois do último `add`. Se xa hai un perfil con ese nome, non engade nada: cada nome só unha vez, coma di a documentación de `detect`, porque o arquivo de configuración e o menú nomean os perfís polo nome. Pode pasar cunha distribución de WSL que se chame «PowerShell»: vai despois do perfil de PowerShell 7, se está, e queda fóra. Os outros nomes levan espazos, que os das distribucións non poden levar.
- **A liña de comandos** faina `shell::command_line`, de `meiga-core`: o programa, entre comiñas se ten espazos, coma `"C:\Program Files\PowerShell\7\pwsh.exe"`, e os argumentos coas comiñas que len os programas ([Código › meiga-core › `shell.rs`](meiga-core.md#cratesmeiga-coresrcshellrs), [Tecnoloxías › A liña de comandos](../tecnoloxias.md#40-a-liña-de-comandos-en-windows)). Só devolve `None` se o programa ten unha comiña, coma di o comentario, e ningún nome de arquivo a pode ter: cos programas que atopa `detect`, nunca pasa.
- **O cartafol** de todos é `Folder::Home`, o persoal. Cal é, decídeo `Profile::launch`, de `meiga-core`, ao abrir a tab: `%USERPROFILE%`, coma no Windows Terminal, e nas distribucións de WSL, o persoal de Linux, co `--cd "~"` de `wsl.exe` ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 10, [Código › meiga-core › `profile.rs`](meiga-core.md#cratesmeiga-coresrcprofilers)).
- **Os argumentos.** `-d <nome>` abre a distribución dese nome. Git Bash vai con `-i -l`, interactiva e de inicio de sesión, coma no perfil do Windows Terminal que escribe o instalador de Git for Windows. `&["-d", &name]` é un *array* de dous textos, que `add` recibe coma *slice* (`&[&str]`), e `&[]`, ningún.
- `format!(r"{system}\cmd.exe")` fai a ruta dun programa no cartafol do sistema, e [`is_file`](#is_file) mira se existe.

### `powershell`, `newest_first` e `subfolders`

```rust
fn powershell(environment: &Environment) -> Option<String> {
    let installed = environment
        .get("ProgramFiles")
        .map(|folder| format!(r"{folder}\PowerShell"));
    let versions = installed.as_deref().map(subfolders).unwrap_or_default();
    let in_versions = |preview| {
        let installed = installed.as_deref().unwrap_or_default();
        newest_first(&versions, preview)
            .into_iter()
            .map(move |version| format!(r"{installed}\{version}\pwsh.exe"))
    };
    let local = environment.get("LOCALAPPDATA");
    let store = |package: &str| {
        local
            .as_deref()
            .map(|local| format!(r"{local}\Microsoft\WindowsApps\{package}\pwsh.exe"))
    };
    let user = environment.get("USERPROFILE");
    let in_user = |path: &str| user.as_deref().map(|user| format!(r"{user}\{path}"));
    in_versions(false)
        .chain(store("Microsoft.PowerShell_8wekyb3d8bbwe"))
        .chain(in_user(r"scoop\apps\pwsh\current\pwsh.exe"))
        .chain(in_user(r".dotnet\tools\pwsh.exe"))
        .chain(in_versions(true))
        .chain(store("Microsoft.PowerShellPreview_8wekyb3d8bbwe"))
        .find(|path| is_file(path))
}
```

PowerShell 7, un só: o primeiro destes `pwsh.exe` que existe, nesta orde ([Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)):

| Ruta | Quen o deixa alí |
|---|---|
| `%ProgramFiles%\PowerShell\<versión>\pwsh.exe`, da versión máis alta á máis baixa | O MSI e o ZIP de PowerShell. |
| `%LOCALAPPDATA%\Microsoft\WindowsApps\Microsoft.PowerShell_8wekyb3d8bbwe\pwsh.exe` | A Microsoft Store: un alias de execución ([`is_file`](#is_file)), no cartafol do seu paquete. |
| `%USERPROFILE%\scoop\apps\pwsh\current\pwsh.exe` | scoop, no cartafol da versión actual. |
| `%USERPROFILE%\.dotnet\tools\pwsh.exe` | .NET, coma ferramenta global. |
| `%ProgramFiles%\PowerShell\<versión>-preview\pwsh.exe`, da máis alta á máis baixa | As versións *preview* do MSI e do ZIP. |
| `%LOCALAPPDATA%\Microsoft\WindowsApps\Microsoft.PowerShellPreview_8wekyb3d8bbwe\pwsh.exe` | A *preview* da Microsoft Store. |

- **Un só.** Un perfil para cada PowerShell instalado, coma fai o Windows Terminal, enchería o menú de versións; meiga ofrece o primeiro, e os outros pódense engadir no arquivo de configuración ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 4 e alternativas consideradas). As estábeis van antes ca as *preview*. Non se busca no rexistro, onde só escribía o MSI, que desde a 7.7 xa non existe, nin no `PATH`.
- **Os cartafoles, do contorno.** `ProgramFiles`, `LOCALAPPDATA` e `USERPROFILE` saen do contorno de meiga (`Environment::get`), e non se escriben no código: cada usuario e cada Windows pode telos noutro sitio. Nun programa de 64 bits coma meiga, `ProgramFiles` é o cartafol dos programas de 64 bits. Se falta unha variábel, os seus sitios non se miran: `map` sobre un `None` dá `None`.
- **`in_versions`** é un *closure* que dá as rutas dos `pwsh.exe` das versións, da máis alta á máis baixa: as estábeis, ou as *preview* se `preview` é certo. As versións saen de [`subfolders`](#powershell-newest_first-e-subfolders), que le o cartafol de PowerShell unha soa vez, antes, para as dúas listas. O *closure* de dentro leva `installed` consigo (`move`), porque o iterador que devolve `in_versions` o segue usando despois de que este volte.
- **`store`** e **`in_user`** fan unha ruta, ou `None` se falta a súa variábel. Un `Option` é tamén un iterador, dun elemento ou de ningún, e `chain` xúntao cos outros.
- **Unha a unha.** `chain` xunta os iteradores sen calcular nada, e `find` vai pedindo as rutas na orde e para na primeira que existe: as seguintes nin se fan nin se miran. Así, cun PowerShell en `%ProgramFiles%`, `detect` mira un só arquivo para el.
- **Unha versión sen `pwsh.exe`**, coma un cartafol que quedou ao desinstalala, non conta: `find` segue coa seguinte. Por iso o que atopa é o `pwsh.exe` da versión máis alta que o ten.

```rust
fn newest_first(folders: &[String], preview: bool) -> Vec<&str> {
    let mut versions: Vec<(u32, &str)> = folders
        .iter()
        .filter_map(|folder| {
            let number = if preview {
                folder.strip_suffix("-preview")?
            } else {
                folder
            };
            let all_digits = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
            all_digits
                .then(|| number.parse().ok())
                .flatten()
                .map(|version| (version, folder.as_str()))
        })
        .collect();
    insertion_sort_by(&mut versions, |a, b| b.cmp(a));
    versions.into_iter().map(|(_, folder)| folder).collect()
}

fn subfolders(folder: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}
```

- **`newest_first`** escolle os cartafoles das versións, coma os nomean os instaladores de PowerShell: un número, coma `7`, ou, se `preview`, un número e `-preview`, coma `7-preview`. `strip_suffix` quita o `-preview`, ou dá `None`, e o `?` deixa fóra o cartafol que non o ten. O que queda ten que ser só díxitos, polo menos un: `7.1`, `x` ou un nome baleiro quedan fóra. `parse` convérteo nun número, ou falla se non cabe nun `u32`, e `then(…).flatten()` xunta as dúas condicións nun só `Option`.
- **A orde.** `insertion_sort_by`, a ordenación por inserción de `meiga-core` ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 12, [Código › meiga-core › `sort.rs`](meiga-core.md#cratesmeiga-coresrcsortrs)), ordena os pares de número e nome do maior ao menor: `b.cmp(a)` é a orde de `a.cmp(b)` ao revés. Os pares compáranse primeiro polo número e, co mesmo número, coma `7` e `07`, polo nome. Coma números, `10` vai antes ca `7`; coma textos, iría despois, porque o `1` vai antes ca o `7`.
- **`subfolders`** dá os nomes dos cartafoles que hai dentro doutro, ou ningún se non se pode ler, por exemplo porque non existe. `fs::read_dir`, da biblioteca estándar, lista o cartafol; `filter_map(Result::ok)` salta as entradas que dan erro; `file_type()` deixa só os cartafoles; e `into_string()`, os nomes que son Unicode válido, coma os das versións. Non chama a Windows directamente, e non ten `unsafe`.

### As distribucións de WSL: `Distribution`, `distributions` e `in_order`

```rust
/// A distribution of WSL, as the registry has it.
struct Distribution {
    /// Its key, a GUID, which the default one is named by.
    key: String,
    name: String,
    state: u32,
}

fn distributions() -> Vec<String> {
    let default = string_value(HKEY_CURRENT_USER, LXSS, "DefaultDistribution");
    let found = subkeys(HKEY_CURRENT_USER, LXSS)
        .into_iter()
        .filter_map(|key| {
            let path = format!(r"{LXSS}\{key}");
            let name = string_value(HKEY_CURRENT_USER, &path, "DistributionName")?;
            let state = dword_value(HKEY_CURRENT_USER, &path, "State")?;
            Some(Distribution { key, name, state })
        })
        .collect();
    in_order(found, default.as_deref())
}
```

WSL garda as distribucións de cada usuario no seu rexistro, en `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Lxss`: unha chave por distribución, que se chama cun GUID, co seu nome en `DistributionName`, un texto, e o seu estado en `State`, un número; e na propia `Lxss`, o GUID da distribución por defecto, en `DefaultDistribution` ([Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)).

- **`distributions`** le o GUID da por defecto, se o hai, e despois, para cada subchave de `Lxss` ([`subkeys`](#key-e-subkeys)), o seu nome e o seu estado ([`string_value` e `dword_value`](#string_value-e-dword_value)). Dentro do `filter_map`, cada `?` deixa fóra unha chave sen nome ou sen estado, que non é unha distribución que se poida abrir. Sen WSL, `Lxss` non existe, e non hai ningunha.
- **`Distribution`** garda o que fai falta para ordenalas: a chave, o GUID co que a nomea `DefaultDistribution`; o nome, que é tamén o do perfil e o argumento de `wsl.exe -d`; e o estado.

```rust
fn in_order(mut distributions: Vec<Distribution>, default: Option<&str>) -> Vec<String> {
    distributions.retain(|distribution| {
        distribution.state == INSTALLED
            && !ENGINES.iter().any(|engine| {
                distribution
                    .name
                    .get(..engine.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(engine))
            })
    });
    let is_default = |distribution: &Distribution| {
        default.is_some_and(|key| key.eq_ignore_ascii_case(&distribution.key))
    };
    fn lowercase(name: &str) -> impl Iterator<Item = char> + '_ {
        name.chars().flat_map(char::to_lowercase)
    }
    insertion_sort_by(&mut distributions, |a, b| {
        is_default(b)
            .cmp(&is_default(a))
            .then_with(|| lowercase(&a.name).cmp(lowercase(&b.name)))
    });
    distributions
        .into_iter()
        .map(|distribution| distribution.name)
        .collect()
}
```

Os nomes das distribucións, na orde do menú. `in_order` está á parte de `distributions`, sen chamar a Windows, para poder probala:

1. **Só as que se poden abrir.** `retain` deixa as instaladas, co `State` 1, e quita as dos motores de Docker Desktop e de Rancher Desktop. Mirar o estado é unha diferenza co Windows Terminal, que mostra tamén as que se están instalando ou desinstalando, que non se poden abrir ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), alternativas consideradas). Para os motores, `name.get(..engine.len())` colle o principio do nome, cos bytes do nome do motor, ou dá `None` se o nome é máis curto ou se ese corte parte un carácter: ao contrario que `&name[..]`, `get` nunca para o programa. `eq_ignore_ascii_case` compara sen distinguir maiúsculas: `Docker-Desktop-Data` tamén queda fóra.
2. **A por defecto, primeiro.** `is_default` di se a chave dunha distribución é a de `DefaultDistribution`, sen distinguir maiúsculas, coma os nomes das chaves do rexistro. É a que abre `wsl.exe` sen `-d`, a que escolleu o usuario.
3. **As outras, polo nome.** As chaves son GUID, e a orde na que as dá o rexistro non lle di nada ao usuario. `lowercase` dá os caracteres dun nome en minúsculas, coas regras de Unicode (`char::to_lowercase`, que pode dar varios caracteres por un), e `Iterator::cmp` compara as dúas secuencias coma textos. Así, `kali` vai entre `Debian` e `Ubuntu`, e non despois das dúas, coma comparando os bytes, onde as maiúsculas van antes ca as minúsculas. `fn lowercase` é unha función dentro doutra, que só ve `in_order`, e devolve un iterador que ten prestado o nome (`impl Iterator<Item = char> + '_`).

- **A comparación** de `insertion_sort_by` ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 12) mira primeiro se son a por defecto: nos `bool`, `false` vai antes ca `true`, e comparar a de `b` coa de `a`, ao revés, pon a por defecto diante. Se as dúas son iguais niso, `then_with` compara os nomes. A ordenación é estábel: dous nomes iguais sen distinguir maiúsculas quedan na orde do rexistro.
- Ao final, `map` deixa só os nomes, que é o que necesita [`detect`](#detect).

### Git Bash: `git_bash`

```rust
fn git_bash(environment: &Environment) -> Option<String> {
    [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER]
        .into_iter()
        .filter_map(|root| string_value(root, r"SOFTWARE\GitForWindows", "InstallPath"))
        .map(|folder| format!(r"{}\bin\bash.exe", folder.trim_end_matches('\\')))
        .chain(
            environment
                .get("USERPROFILE")
                .map(|user| format!(r"{user}\scoop\apps\git\current\bin\bash.exe")),
        )
        .find(|path| is_file(path))
}
```

O `bash.exe` de Git for Windows: o primeiro destes que existe ([Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)):

1. o do cartafol que garda o instalador de Git for Windows no valor `InstallPath` da chave `SOFTWARE\GitForWindows` de `HKEY_LOCAL_MACHINE`, se se instalou para todos os usuarios;
2. o do mesmo valor en `HKEY_CURRENT_USER`, se se instalou só para o usuario;
3. o de scoop, en `%USERPROFILE%\scoop\apps\git\current`.

- **`bin\bash.exe`**, o mesmo que usa o perfil do Windows Terminal que escribe o instalador, con `-i -l` ([`detect`](#detect)). `trim_end_matches('\\')` quita a barra do final do cartafol, se a ten, para non poñer dúas.
- **Unha a unha**, coma en `powershell`: se o de `HKEY_LOCAL_MACHINE` existe, `find` non pide máis, e o rexistro do usuario nin se le.
- **A vista de 64 bits.** meiga é un programa de 64 bits, e Windows dálle a vista de 64 bits de `HKEY_LOCAL_MACHINE\SOFTWARE`. Un Git for Windows de 32 bits instalado para todos os usuarios garda o seu cartafol na de 32 bits (`WOW6432Node`), e meiga non o atopa; `HKEY_CURRENT_USER\Software` é o mesmo para os dous.

### `is_file`

```rust
fn is_file(path: &str) -> bool {
    let path = wide(path);
    // SAFETY: the path is null-terminated.
    let attributes = unsafe { GetFileAttributesW(path.as_ptr()) };
    attributes != INVALID_FILE_ATTRIBUTES && attributes & FILE_ATTRIBUTE_DIRECTORY == 0
}
```

Se hai un arquivo nunha ruta: o único que mira `detect` dos programas.

- **Os atributos.** `GetFileAttributesW` dá os atributos dun arquivo ou dun cartafol, uns bits que garda con el o sistema de arquivos, e lelos abonda para saber se existe. Devolve `INVALID_FILE_ATTRIBUTES` se non o atopa, e os cartafoles teñen o bit `FILE_ATTRIBUTE_DIRECTORY` (`0x10`): o resto son arquivos. A única condición da chamada, coma di o `// SAFETY:`, é que a ruta remate en 0, e `wide` pono.
- **Os alias da Microsoft Store.** Os programas da Store, coma o seu PowerShell, están en `%LOCALAPPDATA%\Microsoft\WindowsApps` coma **alias de execución**: arquivos especiais, *reparse points*, que só Windows sabe abrir, ao lanzar o programa ([Tecnoloxías › Os perfís e a configuración](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)). Os seus atributos son `0x420`, *archive* (`0x20`) e *reparse point* (`0x400`), sen o bit dos cartafoles: `is_file` cóntaos coma arquivos, e `CreateProcessW` sabe lanzalos. Abrilos coma un arquivo calquera fallaría, pero os seus atributos Windows dáos sen abrilos, coma di a documentación do módulo.

### `string_value` e `dword_value`

```rust
fn string_value(root: HKEY, path: &str, value: &str) -> Option<String> {
    let (path, value) = (wide(path), wide(value));
    let mut buffer: Vec<u16> = Vec::new();
    // The first time asks for the size, and the others read it: again if the
    // value grew meanwhile, or is longer once its variables are expanded.
    for _ in 0..4 {
        let mut size = u32::try_from(buffer.len() * 2).ok()?;
        let data = if buffer.is_empty() {
            ptr::null_mut()
        } else {
            buffer.as_mut_ptr().cast()
        };
        // SAFETY: both names are null-terminated, and `data` is null, to ask
        // for the size, or has the `size` bytes of `buffer`. RRF_RT_REG_SZ
        // also takes the values with variables, expanded.
        let result = unsafe {
            RegGetValueW(
                root,
                path.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                ptr::null_mut(),
                data,
                &mut size,
            )
        };
        match result {
            ERROR_SUCCESS if !buffer.is_empty() => {
                let text = &buffer[..(size as usize / 2).min(buffer.len())];
                let end = text
                    .iter()
                    .position(|&unit| unit == 0)
                    .unwrap_or(text.len());
                return Some(String::from_utf16_lossy(&text[..end]));
            }
            ERROR_SUCCESS | ERROR_MORE_DATA => buffer = vec![0; (size as usize).div_ceil(2).max(1)],
            _ => return None,
        }
    }
    None
}
```

O texto dun valor do rexistro: o nome dunha distribución, o GUID da por defecto ou o cartafol de Git for Windows.

- **`RegGetValueW`** abre ela mesma a chave `path` baixo a raíz `root`, le o valor `value` e pecha a chave: non quedan *handles* que pechar. As dúas rutas van en UTF-16 rematado en 0, con `wide`, coma pide o `// SAFETY:`. A opción `RRF_RT_REG_SZ` só acepta un texto: cun valor doutro tipo, falla. Coma lembra o mesmo comentario, acepta tamén os textos con variábeis, os `REG_EXPAND_SZ`, que devolve xa expandidos.
- **Primeiro, o tamaño.** Co búfer baleiro, `data` vai nulo, e `RegGetValueW` só di en `size` cantos bytes ocupa o valor, e devolve `ERROR_SUCCESS`. A segunda rama do `match` fai entón un búfer dese tamaño, en unidades UTF-16: `div_ceil(2)` divide os bytes entre dous, redondeando cara arriba, e `max(1)` evita un búfer baleiro, que na volta seguinte sería outra pregunta.
- **Despois, o texto.** Co búfer, `data` apunta a el, e `size` di os seus bytes: coma di o `// SAFETY:`, Windows non escribe máis. Se o valor cabe, devolve `ERROR_SUCCESS`, e `size` di os bytes que escribiu, co nulo do final, que `RegGetValueW` engade se o valor non o tiña. O texto remata no primeiro nulo, que busca `position`, coma no [portapapeis](#read_text); e `min(buffer.len())` non deixa ler fóra do búfer, aínda que `size` dixese máis.
- **Se non cabe.** O valor pode medrar entre a pregunta e a lectura, se outro programa o cambia, e un texto con variábeis pode ocupar máis despois de expandilas, coma di o primeiro comentario. Entón `RegGetValueW` devolve `ERROR_MORE_DATA` e o tamaño novo, e o bucle volta tentalo cun búfer maior. Son catro voltas como moito, a pregunta e tres lecturas: se o valor segue cambiando, `None`.
- **Os erros.** Calquera outro resultado dá `None`: a chave ou o valor non existen, ou o valor non é un texto. Para meiga, ese valor non está.
- `u32::try_from(buffer.len() * 2).ok()?` dá o tamaño do búfer en bytes, que `RegGetValueW` recibe nun `u32`: nunca é tan grande, pero `try_from` evita un `as` que o cortaría.

```rust
fn dword_value(root: HKEY, path: &str, value: &str) -> Option<u32> {
    let (path, value) = (wide(path), wide(value));
    let mut data = 0_u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: both names are null-terminated, and `data` has the `size`
    // bytes of a REG_DWORD.
    let result = unsafe {
        RegGetValueW(
            root,
            path.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            ptr::null_mut(),
            (&raw mut data).cast(),
            &mut size,
        )
    };
    (result == ERROR_SUCCESS).then_some(data)
}
```

- **`dword_value`** le un número, un `REG_DWORD` de 32 bits, coma o `State` dunha distribución. Abonda unha chamada: o número ocupa sempre 4 bytes, `size_of::<u32>()`, os que ten `data`, coma di o `// SAFETY:`. A opción `RRF_RT_REG_DWORD` só acepta ese tipo.
- `&raw mut data` fai un punteiro a `data` sen pasar por unha referencia, e `cast` convérteo no punteiro sen tipo que recibe `RegGetValueW`.
- Nas dúas funcións, o tipo do valor (`pdwType`) vai nulo: a opción xa di cal ten que ser.

### `Key` e `subkeys`

```rust
/// An open key of the registry, which closes when it is dropped.
struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: the key was opened by RegOpenKeyExW, and is closed only
        // here.
        unsafe { RegCloseKey(self.0) };
    }
}

fn subkeys(root: HKEY, path: &str) -> Vec<String> {
    let path = wide(path);
    let mut handle: HKEY = ptr::null_mut();
    // SAFETY: the name is null-terminated, and `handle` is valid for the
    // function to fill in.
    let opened =
        unsafe { RegOpenKeyExW(root, path.as_ptr(), 0, KEY_ENUMERATE_SUB_KEYS, &mut handle) };
    if opened != ERROR_SUCCESS {
        return Vec::new();
    }
    let key = Key(handle);
    let mut names = Vec::new();
    let mut name = [0_u16; KEY_NAME];
    for index in 0..u32::MAX {
        let mut length = KEY_NAME as u32;
        // SAFETY: the key is open, and `name` has room for the `length`
        // characters that it says, as the longest name of a key needs.
        let result = unsafe {
            RegEnumKeyExW(
                key.0,
                index,
                name.as_mut_ptr(),
                &mut length,
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        match result {
            ERROR_SUCCESS => {
                let length = (length as usize).min(KEY_NAME);
                names.push(String::from_utf16_lossy(&name[..length]));
            }
            // ERROR_NO_MORE_ITEMS, or a key that changed meanwhile: what
            // was read is enough.
            _ => break,
        }
    }
    names
}
```

Os nomes das subchaves dunha chave: os GUID das distribucións de WSL, en `Lxss`.

- **Abrir a chave.** `RegOpenKeyExW` abre a chave `path` baixo `root`, só co dereito de listar as súas subchaves, `KEY_ENUMERATE_SUB_KEYS`: o mínimo que fai falta. O `0` son as opcións, ningunha. Escribe o *handle* da chave en `handle`, unha variábel válida para iso, coma di o `// SAFETY:`. Se non a pode abrir, por exemplo porque non existe, ningún nome.
- **`Key`** é a chave aberta: outro *guard*, coma [`Open`](#open-e-global) no portapapeis. O seu `Drop` pecha a chave con `RegCloseKey` cando se destrúe, ao final da función; o seu `// SAFETY:` di que a abriu `RegOpenKeyExW`, e que só se pecha eiquí.
- **Os nomes.** `RegEnumKeyExW` dá o nome da subchave número `index`, e a función pídeas 0, 1, 2… ata que falla. `length` entra co tamaño do búfer, en caracteres co nulo, e sae co do nome, sen el; `min(KEY_NAME)` non deixa ler fóra do búfer. O búfer, `name`, está na pila e vale para todos os nomes: ten sitio para o máis longo dunha chave, coma di o `// SAFETY:`. Os catro punteiros nulos do final son un parámetro reservado, que ten que ir nulo, e a clase da chave, o seu tamaño e a data do seu último cambio, que non fan falta.
- **O final.** Cando non quedan subchaves, `RegEnumKeyExW` devolve `ERROR_NO_MORE_ITEMS`, e outro erro se a chave cambiou mentres tanto. Nos dous casos, o que leu abonda, coma di o comentario: o menú volta buscalas a próxima vez que se abra. `for index in 0..u32::MAX` só conta os números, ata que o corta o `break`.

### Probas

```rust
#[test]
fn the_newest_version_of_powershell_comes_first() {
    let folders = [
        "6",
        "7",
        "7-preview",
        "10",
        "8-preview",
        "-preview",
        "7.1",
        "x",
        "",
    ]
    .map(String::from);
    assert_eq!(newest_first(&folders, false), ["10", "7", "6"]);
    assert_eq!(newest_first(&folders, true), ["8-preview", "7-preview"]);
}

#[test]
fn the_default_distribution_comes_first_and_the_others_by_name() {
    let distribution = |key: &str, name: &str, state| Distribution {
        key: key.to_owned(),
        name: name.to_owned(),
        state,
    };
    let found = || {
        vec![
            distribution("{a}", "kali", INSTALLED),
            distribution("{b}", "Ubuntu", INSTALLED),
            distribution("{c}", "Docker-Desktop-Data", INSTALLED),
            distribution("{d}", "Debian", INSTALLED),
            distribution("{e}", "rancher-desktop", INSTALLED),
            distribution("{f}", "Arch", 3),
        ]
    };
    assert_eq!(in_order(found(), Some("{B}")), ["Ubuntu", "Debian", "kali"]);
    assert_eq!(in_order(found(), None), ["Debian", "kali", "Ubuntu"]);
    // A default one that is not installed, or not there.
    assert_eq!(in_order(found(), Some("{f}")), ["Debian", "kali", "Ubuntu"]);
}
```

| Proba | Que comproba |
|---|---|
| `the_newest_version_of_powershell_comes_first` | Entre nove cartafoles, `newest_first` dá as versións estábeis da máis alta á máis baixa, `10`, `7` e `6`, coma números e non coma textos, e as *preview*, `8-preview` e `7-preview`. `-preview`, sen número, `7.1`, `x` e o nome baleiro quedan fóra. |
| `the_default_distribution_comes_first_and_the_others_by_name` | Entre seis distribucións, `in_order` dá primeiro `Ubuntu`, a por defecto, cuxa chave é `{b}` e que `DefaultDistribution` nomea `{B}`; e despois `Debian` e `kali`, polo nome. Quedan fóra os motores, `Docker-Desktop-Data` e `rancher-desktop`, e `Arch`, que se está a instalar (`State` 3). Sen por defecto, as tres van polo nome; e cunha por defecto que non está instalada, `{f}`, tamén. |

- `.map(String::from)` converte o *array* de textos nun de `String`, coma os que dá `subfolders`.
- `distribution` e `found` son *closures* que fan os datos da proba: `found` fai a lista outra vez para cada chamada a `in_order`, que a consome.
- **Sen distinguir maiúsculas.** `kali` vai en minúsculas: comparando os bytes, a orde sería `Debian`, `Ubuntu` e `kali`, e a proba fallaría sen `lowercase`. E a por defecto nómease `{B}`, para que falle tamén sen `eq_ignore_ascii_case`.

O resto do módulo necesita o Windows de verdade, co seu rexistro e os seus arquivos: compróbano as [probas de integración](#cratesmeiga-wintestsprofilesrs) e a comprobación [`tools/check-profiles.ps1`](ferramentas.md#toolscheck-profilesps1), que atopa as shells coma meiga, nos cartafoles dos seus instaladores e no rexistro, e comproba que o menú dos perfís as mostra, e que cada unha se abre coa liña de comandos que espera, no cartafol persoal do usuario: as de WSL, con `--cd "~"`, no de Linux.

## `crates/meiga-win/src/folders.rs`

Desde a subfase 5.1: a **lectura dos cartafoles** do explorador ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md), decisións 2, 3 e 5; [Arquitectura › O explorador](../arquitectura.md#o-explorador); [Tecnoloxías › Os cartafoles noutros programas](../tecnoloxias.md#73-os-cartafoles-noutros-programas)). `read` le as entradas dun cartafol e pono na orde do Explorador de Windows, cos cartafoles primeiro; `spawn` faino nun fío propio, que remata con ela, e que se cancela ou se agarda co seu `Reading`; e `Readings` garda as lecturas dun explorador, a da última petición e as anteriores, canceladas, e ao final agarda por todas. O modelo do explorador, que pide os cartafoles e toma as respostas, está en `meiga-core`, sen Windows ([Código › meiga-core › `explorer/mod.rs`](meiga-core.md#cratesmeiga-coresrcexplorermodrs)): eiquí só vai o que necesita Windows, a lectura, coas claves de ordenación de Windows, e o fío. Na 5.1 úsano as súas probas, o exemplo [`folders`](#cratesmeiga-winexamplesfoldersrs) e o *benchmark* [`listing`](#cratesmeiga-winbencheslistingrs); `meiga.exe` aínda non: a 5.2 conéctao á xanela. Desde a 5.2 úsao tamén o panel do explorador de cada xanela ([Código › meiga › `explorer.rs`](meiga.md#cratesmeigasrcexplorerrs); [ADR 0038](../adr/0038-o-panel-do-explorador.md)), e `read` le tamén This PC, as unidades ([This PC](#this-pc-drives-e-drive_roots)). Os fragmentos de código levan os comentarios `// SAFETY:`, coma os do [portapapeis](#cratesmeiga-winsrcclipboardrs).

### O módulo e as súas importacións

```rust
//! The folders of the explorer (ADR 0037): reads the entries of a folder, on
//! a thread of its own, and puts them in the order of the Explorer of
//! Windows, the folders first.
//!
//! It reads them with `GetFileInformationByHandleEx` and
//! `FileFullDirectoryInfo`, 32 KiB at a time, the fastest of the ways that
//! subphase 5.1 measured: `FindFirstFileExW`, which `std::fs::read_dir`
//! uses, asks for them 4 KiB at a time, or 64 KiB with
//! `FIND_FIRST_EX_LARGE_FETCH`, which was slower, and copies each one; and
//! `read_dir` also makes a string of each name. Each record gives the name
//! and the attributes of an entry and, for a reparse point, its tag, in place
//! of the size of the extended attributes, which it cannot have: so the
//! listing never opens an entry, which with the files of OneDrive could
//! bring them from the network.
//!
//! The order is the one of the sort keys of `LCMapStringEx` with
//! `SORT_DIGITSASNUMBERS`, in the language of the user, which is the one of
//! the Explorer: the numbers in the names go by their values, and upper and
//! lower case and accents only count when nothing else tells two names
//! apart. Making the key of each name once, and comparing the keys byte by
//! byte, is several times faster than comparing the names with
//! `CompareStringEx`.
//!
//! Each listing runs on a thread of its own, which ends with it: while
//! nothing is read, the explorer has no thread. [`Readings`] keeps them: a
//! newer listing cancels the one before it, which stops before its next
//! block, or before it sorts; and at the end of the program, it waits for
//! all of them. A folder of the network that does not answer keeps only its
//! own thread waiting, until Windows gives up.

use std::borrow::Cow;
use std::io;
use std::mem::offset_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;
use std::slice;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use meiga_core::explorer::path::THIS_PC;
use meiga_core::explorer::{Kind, Listing, Request, Ticket};
use windows_sys::Win32::Foundation::{
    ERROR_CANCELLED, ERROR_DIRECTORY, ERROR_FILE_NOT_FOUND, ERROR_INSUFFICIENT_BUFFER,
    ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, FALSE, GetLastError, INVALID_HANDLE_VALUE,
    WAIT_OBJECT_0,
};
use windows_sys::Win32::Globalization::{LCMAP_SORTKEY, LCMapStringEx, SORT_DIGITSASNUMBERS};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FULL_DIR_INFO, FILE_LIST_DIRECTORY, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FileFullDirectoryInfo, FileFullDirectoryRestartInfo,
    GetFileInformationByHandleEx, GetLogicalDrives, OPEN_EXISTING,
};
use windows_sys::Win32::System::Threading::WaitForSingleObject;

use crate::{Error, wide};
```

O comentario do módulo resume as tres decisións: como le, en que orde e en que fío.

- **Como le**: con `GetFileInformationByHandleEx` e `FileFullDirectoryInfo`, 32 KiB cada vez, a máis rápida das maneiras que mediu a 5.1 ([o *benchmark*](#cratesmeiga-winbencheslistingrs)). `FindFirstFileExW`, a que usa `std::fs::read_dir`, pide as entradas de 4 KiB en 4 KiB, ou de 64 KiB en 64 KiB con `FIND_FIRST_EX_LARGE_FETCH`, que foi máis lento, e copia cada unha; e `read_dir` fai ademais un texto de cada nome. Cada rexistro trae o nome e os atributos dunha entrada e, se é un punto de reanálise, a súa etiqueta, no lugar do tamaño dos atributos estendidos, que un punto de reanálise non pode ter ([MS-FSCC, `FileFullDirectoryInformation`](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/e8d926d1-3a22-4654-be9c-58317a85540b)): así, a listaxe nunca abre unha entrada, o que cos arquivos de OneDrive podería traelos da rede.
- **A orde**: a das claves de ordenación de `LCMapStringEx` con `SORT_DIGITSASNUMBERS`, na lingua do usuario, que é a do Explorador: os números dos nomes van polo seu valor, e as maiúsculas e os acentos só contan cando nada máis distingue dous nomes. Facer a clave de cada nome unha vez, e comparar as claves byte a byte, é varias veces máis rápido ca comparar os nomes con `CompareStringEx`.
- **O fío**: cada lectura corre nun propio, que remata con ela; mentres non se le nada, o explorador non ten ningún. [`Readings`](#as-lecturas-dun-explorador-readings) gárdaas: unha lectura máis nova cancela a anterior, que para antes do seu bloque seguinte, ou antes de ordenar; e ao final do programa agarda por todas. Un cartafol de rede que non responde só detén o seu fío, ata que Windows desiste.
- Desde `129edac`, o comentario fala de `Readings`, e de que unha lectura cancelada para tamén antes de ordenar. Ata entón dicía só que unha lectura máis nova cancelaba a anterior, antes do seu bloque seguinte; atopouno a documentación do código.

As importacións:

- **De `meiga-core`**: o que é cada entrada, `Kind`, a listaxe, `Listing`, e a petición, `Request`, co seu `Ticket` ([Código › meiga-core › `explorer/mod.rs`](meiga-core.md#cratesmeiga-coresrcexplorermodrs)); e, desde a 5.2, `THIS_PC`, a ruta de This PC, por riba das raíces ([Código › meiga-core › `THIS_PC`](meiga-core.md#this-pc-this_pc)).
- **De `windows-sys`**: os erros de Windows, `GetLastError`, `INVALID_HANDLE_VALUE` e o resultado das esperas, en `Win32_Foundation`; `LCMapStringEx` e as súas opcións, en `Win32_Globalization`, a *feature* nova da 5.1; abrir un cartafol e ler as súas entradas, en `Win32_Storage_FileSystem`, onde está tamén, desde a 5.2, `GetLogicalDrives`, as unidades de This PC; e a espera por un fío, en `Win32_System_Threading` ([`Cargo.toml`](#cratesmeiga-wincargotoml)).
- **Do crate**: o seu `Error` ([`error.rs`](#cratesmeiga-winsrcerrorrs)) e `wide`, que pasa un texto a UTF-16 cun nulo ao final ([`lib.rs`](#cratesmeiga-winsrclibrs)).
- **Da biblioteca estándar**: `Cow`, para a ruta, que só se copia se cambia; `offset_of!`, para os campos dos rexistros; `OwnedHandle`, que pecha o *handle* do cartafol; `Arc` e `AtomicBool`, para cancelar desde outro fío; `JoinHandle`, o fío; e `Duration` e `Instant`, o tempo que se agarda polos fíos ao final. Ata `129edac`, `Instant` só o usaban as probas.

### As constantes: `BLOCK`, `HEADER` e `NAME_SURROGATE`

```rust
/// How much of a folder each call reads: in subphase 5.1, 16 and 32 KiB were
/// the fastest, and 4 and 64 KiB, the sizes of `FindFirstFileExW`, slower.
const BLOCK: usize = 32 * 1024;

/// The bytes of a record of `FileFullDirectoryInfo` before its name.
const HEADER: usize = offset_of!(FILE_FULL_DIR_INFO, FileName);

/// The bit of the tags of the reparse points that name another entry:
/// symbolic links, junctions, and the symbolic links of WSL
/// (`IsReparseTagNameSurrogate`).
const NAME_SURROGATE: u32 = 0x2000_0000;
```

- **`BLOCK`**: canto le cada chamada, 32 KiB. Coma di o comentario, na 5.1 os bloques de 16 e de 32 KiB foron os máis rápidos, e os de 4 e 64 KiB, os tamaños de `FindFirstFileExW`, máis lentos ([o *benchmark*](#cratesmeiga-winbencheslistingrs)). Con nomes curtos, nun bloque caben centos de rexistros.
- **`HEADER`**: os bytes dun rexistro antes do seu nome, coma di o comentario: a posición do campo `FileName` na estrutura `FILE_FULL_DIR_INFO` de `windows-sys`, 68 bytes, que `offset_of!` calcula ao compilar. O nome vai despois, en UTF-16 e sen nulo: a estrutura só declara o seu primeiro carácter.
- **`NAME_SURROGATE`**: o bit 29 das etiquetas dos puntos de reanálise, o das que nomean outra entrada: as ligazóns simbólicas, as *junctions* e as ligazóns de WSL, coma di o comentario. Windows dáo coa macro de C `IsReparseTagNameSurrogate`, que non está en `windows-sys`. Os arquivos de OneDrive, os da deduplicación ou os alias das aplicacións da Microsoft Store tamén son puntos de reanálise, pero sen ese bit: non son ligazóns.

### Ler un cartafol: `read`

```rust
/// Reads the entries of `folder`, a path of the explorer
/// ([`meiga_core::explorer::path::normalize`]), and puts them in the order
/// of the Explorer of Windows, the folders first. It stops with
/// `ERROR_CANCELLED` if `cancel` is true before a block of the folder, or
/// before it sorts them. A file is not a folder: `ERROR_DIRECTORY`. This
/// PC ([`THIS_PC`]) gives the drives.
pub fn read(folder: &str, cancel: &AtomicBool) -> Result<Listing, Error> {
    if folder == THIS_PC {
        return drives();
    }
    let handle = open(folder)?;
    let mut entries = Entries::default();
    // Of u64, so that it is aligned to 8 bytes, as the records are.
    let mut block = vec![0_u64; BLOCK / 8];
    let mut class = FileFullDirectoryRestartInfo;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(cancelled());
        }
        // SAFETY: the handle is open, and the block is valid to write for
        // its BLOCK bytes.
        let read = unsafe {
            GetFileInformationByHandleEx(
                handle.as_raw_handle(),
                class,
                block.as_mut_ptr().cast(),
                BLOCK as u32,
            )
        };
        if read == FALSE {
            // SAFETY: GetLastError has no preconditions.
            let code = unsafe { GetLastError() };
            ended(code, class == FileFullDirectoryRestartInfo)?;
            break;
        }
        entries.take(&block)?;
        class = FileFullDirectoryInfo;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(cancelled());
    }
    Ok(entries.sorted())
}
```

**`read`** le as entradas dun cartafol, unha ruta do explorador, e pono na orde do Explorador de Windows, cos cartafoles primeiro, coma di o seu comentario. Desde a 5.2, This PC ([`THIS_PC`](meiga-core.md#this-pc-this_pc)), a ruta baleira por riba das raíces, dá as unidades, coma di agora o comentario: [`drives`](#this-pc-drives-e-drive_roots), sen abrir nada nin mirar `cancel`. Paso a paso, para os outros cartafoles:

1. **Abrir o cartafol**, con [`open`](#abrir-o-cartafol-open), que dá o seu *handle* nun `OwnedHandle`, que o pecha cando `read` remata, tamén cun erro. Se non se pode abrir, `?` devolve o erro de `CreateFileW` (ADR 0037, decisión 2): un cartafol que non existe, 2, ou debaixo dun que non existe, 3; sen permiso, 5; ou nun servidor que non está.
2. **O bloque**, de `BLOCK` bytes, coma un `Vec<u64>`, para que estea aliñado a 8 bytes, coma os rexistros, coma di o comentario.
3. **Bloque a bloque.** Antes de cada un, se `cancel` está activado, para cun erro, `ERROR_CANCELLED`. `GetFileInformationByHandleEx` enche o bloque cos rexistros seguintes: a primeira vez, con `FileFullDirectoryRestartInfo`, desde o principio do cartafol; e as seguintes, con `FileFullDirectoryInfo`, desde onde quedou. [`take`](#as-entradas-entries-record-e-take) colle os rexistros de cada bloque.
4. **O fin, ou un erro.** Cando a chamada falla, `GetLastError` dá o seu código, e [`ended`](#o-fin-das-entradas-ended) di se é o fin das entradas, e entón o bucle remata, ou un erro, que `?` devolve: o fin é `ERROR_NO_MORE_FILES`, cando xa non quedan máis, ou, na primeira chamada, `ERROR_FILE_NOT_FOUND`, nunha raíz baleira; e un arquivo dá `ERROR_DIRECTORY`, coma di o comentario de `read`.
5. **Antes de ordenar**, outra vez `cancel`, coma di o comentario: ordenar miles de entradas leva máis ca ler un bloque, e unha lectura cancelada non o necesita. Despois, [`sorted`](#a-orde-do-explorador-sorted-e-sortkeys) fai a listaxe ordenada.

- **Cancelar non interrompe unha chamada a Windows**: un cartafol de rede que non responde detén o fío en `CreateFileW` ou en `GetFileInformationByHandleEx` ata que Windows desiste, e só despois mira `cancel`. Por iso cada lectura ten o seu fío ([`spawn`](#o-fío-reading-spawn-e-spawn_with)).
- **`Ordering::Relaxed`** chega para `cancel`: só importa que o fío o vexa, e non a orde con outros datos.
- `BLOCK as u32`: 32 768 cabe nun `u32`.
- Desde `1370194`, o código de cada fallo mírao `ended`. Ata entón, `read` mirábao ela mesma, e só `ERROR_NO_MORE_FILES` era o fin.
- Desde `26d13ee`, abrir o cartafol vai en `open`, para que unha proba o teña aberto mentres lle cambia o nome e o borra. Ata entón, `read` chamaba a `CreateFileW` ela mesma.

### This PC: `drives` e `drive_roots`

```rust
/// The drives of This PC ([`THIS_PC`]): their roots, as `C:\`, in the order
/// of their letters, also the drives of the network that the user
/// connected. It reads nothing from them, which one of the network that
/// does not answer could make wait.
fn drives() -> Result<Listing, Error> {
    // SAFETY: GetLogicalDrives has no preconditions.
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return Err(Error::last("GetLogicalDrives"));
    }
    Ok(drive_roots(mask))
}

/// The roots of the drives whose letters are the bits of `mask`, from A,
/// the lowest one, to Z, as folders.
fn drive_roots(mask: u32) -> Listing {
    let folder = Kind {
        folder: true,
        ..Kind::default()
    };
    let mut listing = Listing::new();
    for (letter, bit) in (b'A'..=b'Z').zip(0..) {
        if mask & (1 << bit) != 0 {
            listing.push(&format!("{}:\\", char::from(letter)), folder);
        }
    }
    listing
}
```

Desde a subfase 5.2: **This PC**, o cartafol por riba das raíces, que lista as unidades ([ADR 0038](../adr/0038-o-panel-do-explorador.md), decisión 6). A súa ruta é a baleira, [`THIS_PC`](meiga-core.md#this-pc-this_pc), á que sobe o explorador desde unha raíz, e `read` dálle as unidades con `drives`, no fío da lectura, coma calquera cartafol ([`spawn`](#o-fío-reading-spawn-e-spawn_with)).

- **`drives`**: as raíces das unidades, coma `C:\`, na orde das súas letras, tamén as unidades de rede que conectou o usuario, coma di o seu comentario. `GetLogicalDrives` dá unha máscara cun bit por unidade, o 0 para a A, o 1 para a B…, e non ten condicións previas, coma di o `// SAFETY:`. Se falla, dá 0, e `drives` devolve o erro co código de `GetLastError` ([`Error::last`](#cratesmeiga-winsrcerrorrs)).
- **Non le nada delas**, coma di o comentario: nin as súas etiquetas, que o Explorador de Windows si mostra, nin se teñen algo dentro. Unha unidade de rede que non responde faría agardar a lista enteira (ADR 0038, decisión 6, e as súas alternativas). Tampouco mira `cancel`: é unha soa chamada, que non agarda por ningunha unidade.
- **`drive_roots`**: as raíces das unidades da máscara, da A, o bit máis baixo, á Z, coma cartafoles, coma di o seu comentario. `(b'A'..=b'Z').zip(0..)` dá cada letra co seu bit; `1 << bit` é o bit da letra, e se está na máscara, a raíz da unidade vai á listaxe, coa letra, `:` e `\`. Os bits por riba do 25, o da Z, non son unidades, e quedan fóra: o `zip` remata coa Z.
- **Coma cartafoles**: `Kind`, con `folder` e o resto como en `Kind::default()`, sen ligazón, sen oculta e sen nome con perdas. Coma son cartafoles, o explorador entra neles coma en calquera outro ([Código › meiga-core › Ir a un cartafol](meiga-core.md#ir-a-un-cartafol-open-open_at-enter-parent-this_pc-refresh-e-request)): `join` dálle a ruta de cada un, que é o nome mesmo, a raíz da unidade.
- **Na orde das letras**: `drive_roots` non ordena coas claves de [`sorted`](#a-orde-do-explorador-sorted-e-sortkeys), porque as letras xa van en orde.
- **A proba**: `drive_roots` vai á parte de `drives` para que a proba lle dea a máscara que queira, con unidades que o equipo pode non ter, coma a A ou a Z ([`this_pc_has_the_roots_of_the_drives`](#probas-dos-cartafoles)).

### Abrir o cartafol: `open`

```rust
/// Opens `folder`, a path of the explorer, to list its entries. Meanwhile,
/// the others can still open it, also to rename or delete it: a folder of
/// the network can take long to list.
fn open(folder: &str) -> Result<OwnedHandle, Error> {
    let path = wide(&verbatim(folder));
    // SAFETY: the path ends with a null. With FILE_FLAG_BACKUP_SEMANTICS,
    // CreateFileW opens folders.
    let handle = unsafe {
        CreateFileW(
            path.as_ptr(),
            FILE_LIST_DIRECTORY,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(Error::last("CreateFileW"));
    }
    // SAFETY: CreateFileW has just opened the handle, and nothing else owns
    // it.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}
```

**`open`**, desde `26d13ee`, abre un cartafol, unha ruta do explorador, para listar as súas entradas, coma di o seu comentario:

- **`CreateFileW`** coa ruta longa ([`verbatim`](#a-ruta-longa-verbatim)), co nulo do final que lle pon `wide`, co dereito de listalo (`FILE_LIST_DIRECTORY`), e só se existe (`OPEN_EXISTING`). Con `FILE_FLAG_BACKUP_SEMANTICS` abre cartafoles, e non só arquivos, coma di o `// SAFETY:`. Unha ligazón ou unha *junction* lévao ao seu destino: entrar en `link`, unha *junction* a `src`, le `src`.
- **Os outros poden seguir abríndoo** mentres tanto, tamén para cambiarlle o nome ou borralo (`FILE_SHARE_READ`, `FILE_SHARE_WRITE` e `FILE_SHARE_DELETE`), coma di o comentario: un cartafol de rede pode tardar en listarse, e ler un cartafol non o bloquea.
- **Se non se pode abrir**, `CreateFileW` devolve `INVALID_HANDLE_VALUE`, e `open`, o erro co código de `GetLastError` ([`Error::last`](#cratesmeiga-winsrcerrorrs)).
- **O *handle***, nun `OwnedHandle`, que o pecha cando se solta, coma di o `// SAFETY:`: ninguén máis o ten.
- O que comparte non o comprobaba ningunha proba: as que len cartafoles non fan nada con eles mentres tanto. Atopárono os mutantes, e desde `26d13ee` compróbao [`a_folder_that_is_being_read_can_be_renamed_and_deleted`](#probas-dos-cartafoles).

### A ruta longa: `verbatim`

```rust
/// `folder`, a path of the explorer, with `\\?\` before it, so that Windows
/// takes it as it is, also if it is longer than 260 characters, as
/// `std::fs` does with long paths: `C:\a` becomes `\\?\C:\a`, and
/// `\\server\share\a`, `\\?\UNC\server\share\a`. One that already has
/// `\\?\` or `\\.\` stays as it is, and so does one that is not absolute,
/// as `C:` or `\a`, which the explorer never gives: Windows takes those
/// from the current folders.
fn verbatim(folder: &str) -> Cow<'_, str> {
    if folder.starts_with(r"\\?\") || folder.starts_with(r"\\.\") {
        return Cow::Borrowed(folder);
    }
    if let Some(share) = folder.strip_prefix(r"\\") {
        return Cow::Owned(format!(r"\\?\UNC\{share}"));
    }
    let bytes = folder.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return Cow::Owned(format!(r"\\?\{folder}"));
    }
    Cow::Borrowed(folder)
}
```

**`verbatim`** pon `\\?\` diante dunha ruta do explorador, para que Windows a tome tal cal, coma di o seu comentario (ADR 0037, decisión 2):

- **As rutas de máis de 260 caracteres**: sen `\\?\`, as funcións de Windows fallan con elas, salvo nos programas que o declaran no seu manifesto, e só se o sistema ten esa opción activada; con `\\?\`, chegan a uns 32 767 caracteres. `std::fs` fai o mesmo coas rutas longas, e só con elas; `verbatim` faino sempre, que é máis simple.
- **Os nomes que rematan nun punto ou nun espazo**: sen `\\?\`, Windows quítallos, e abriría outro cartafol, ou ningún.
- **Unha unidade**, `C:\a`, pasa a `\\?\C:\a`; e **unha carpeta compartida**, `\\server\share\a`, a `\\?\UNC\server\share\a`, tamén as de WSL. **As que xa teñen `\\?\` ou `\\.\`, e as que non son absolutas**, coma `C:`, sen `\`, ou `\a`, quedan coma están, coma di o comentario: o explorador nunca as dá, e Windows tómaas desde os cartafoles actuais, o da unidade ou o do proceso.
- `Cow` evita copiar a ruta cando non cambia (`Borrowed`); só a copia cando cambia (`Owned`).
- Con `\\?\`, Windows non cambia `/` por `\` nin quita `.` nin `..`: as rutas do explorador xa veñen así ([`normalize`](meiga-core.md#como-garda-as-rutas-normalize)).
- Desde `8564f40`, o comentario nomea `C:` e `\a`, que o explorador nunca dá, e di que Windows as toma desde os cartafoles actuais. Ata entón dicía só que unha relativa quedaba coma estaba; atopouno a documentación do código.

### O fin das entradas: `ended`

```rust
/// Whether `code`, what `GetFileInformationByHandleEx` failed with, is the
/// end of the entries of the folder, or an error; `first` if it was the
/// first call on the folder.
fn ended(code: u32, first: bool) -> Result<(), Error> {
    match code {
        ERROR_NO_MORE_FILES => Ok(()),
        // A root has no `.` nor `..`: on an empty one, as a new USB stick,
        // the first call finds nothing, and says so with this
        // (rust-lang/rust#120040). CreateFileW has already opened the
        // folder.
        ERROR_FILE_NOT_FOUND if first => Ok(()),
        // What a file gives, which has no entries.
        ERROR_INVALID_PARAMETER if first => Err(os_error(ERROR_DIRECTORY)),
        _ => Err(os_error(code)),
    }
}
```

**`ended`**, desde `1370194`, di se o código co que fallou `GetFileInformationByHandleEx` é o fin das entradas do cartafol, ou un erro, coma di o seu comentario; `first`, se foi a primeira chamada:

| Código | Na primeira chamada | Nas seguintes |
|---|---|---|
| `ERROR_NO_MORE_FILES`, 18 | O fin, sen ningunha entrada. | O fin: non quedan máis. |
| `ERROR_FILE_NOT_FOUND`, 2 | O fin: unha raíz baleira, coma di o comentario. | Un erro. |
| `ERROR_INVALID_PARAMETER`, 87 | `ERROR_DIRECTORY`, 267: un arquivo, que non ten entradas, coma di o outro comentario. | Un erro. |
| Calquera outro | Un erro, co seu código. | Un erro, co seu código. |

- **Unha raíz baleira**, coma a dunha memoria USB nova, non ten `.` nin `..`, así que a primeira chamada non atopa nada; e Windows non responde que se acabaron as entradas, senón que non atopou ningún arquivo: FAT dá `STATUS_NO_SUCH_FILE` na primeira consulta dun *handle* sen nada que coincida. `CreateFileW` xa abriu o cartafol, coma di o comentario, así que é un cartafol baleiro. `std::fs::read_dir` fai o mesmo desde [rust-lang/rust#120040](https://github.com/rust-lang/rust/issues/120040). Ata `1370194`, a lectura mostraba ese código coma un erro, «The system cannot find the file specified»; atopouno a revisión do código.
- **Un arquivo**: `CreateFileW` ábreo, porque o dereito de listar un cartafol é o mesmo ca o de ler un arquivo, pero a primeira chamada falla con `ERROR_INVALID_PARAMETER`. `ended` dá entón `ERROR_DIRECTORY`, «The directory name is invalid», o mesmo que dá Windows cando se usa un arquivo coma cartafol (ADR 0037, decisión 2).
- **`Result<(), Error>`**: `Ok` se é o fin, e o erro se non. `read` usa `?`, que volta co erro, e se non, sae do bucle.

### Os erros: `os_error`, `cancelled` e `broken`

```rust
fn os_error(code: u32) -> Error {
    // The codes of Windows go up to 0xFFFF.
    Error::new(
        "GetFileInformationByHandleEx",
        io::Error::from_raw_os_error(i32::try_from(code).unwrap_or(i32::MAX)),
    )
}

fn cancelled() -> Error {
    os_error(ERROR_CANCELLED)
}

fn broken() -> Error {
    Error::new(
        "GetFileInformationByHandleEx",
        io::Error::from(io::ErrorKind::InvalidData),
    )
}
```

- **`os_error`**: un erro de `GetFileInformationByHandleEx` cun código de Windows, coa súa mensaxe ([`Error::new`](#cratesmeiga-winsrcerrorrs)): `GetFileInformationByHandleEx failed: The directory name is invalid. (os error 267)`. Coma di o comentario, os códigos de Windows chegan a 0xFFFF, e `try_from` nunca falla; `unwrap_or` só evita un `as`.
- **`cancelled`**: o de `ERROR_CANCELLED`, 1223, dunha lectura cancelada. Na 5.1, o explorador non o mostra nunca: só se cancela unha lectura cando chega outra petición, ou ao saír, e a súa resposta xa non é a que agarda.
- **`broken`**, máis abaixo no arquivo: un bloque que non está coma debe, cun rexistro que sae del (`InvalidData`). Non debería pasar: é a garda de [`take`](#as-entradas-entries-record-e-take) antes de ler fóra do bloque.

### As entradas: `Entries`, `Record` e `take`

```rust
/// The entries of a folder as Windows gives them: their names in UTF-16, one
/// after the other, and the attributes and the tag of each one.
#[derive(Default)]
struct Entries {
    units: Vec<u16>,
    records: Vec<Record>,
}

struct Record {
    start: usize,
    end: usize,
    attributes: u32,
    tag: u32,
}
```

**`Entries`**: as entradas coma as dá Windows, coma di o seu comentario: os seus nomes en UTF-16, un detrás doutro, en `units`; e un `Record` para cada unha, en `records`, coa posición do seu nome, de `start` a `end`, os seus atributos e a súa etiqueta. Gárdanse en UTF-16 ata o final: as claves de ordenación fanse cos nomes tal cal os dá Windows, tamén os que non son UTF-16 válido.

```rust
/// Takes the records of a block that `GetFileInformationByHandleEx`
/// filled in, without `.` and `..`.
fn take(&mut self, block: &[u64]) -> Result<(), Error> {
    let size = size_of_val(block);
    let start = block.as_ptr().cast::<u8>();
    let mut offset = 0;
    loop {
        if offset + HEADER > size {
            return Err(broken());
        }
        // SAFETY: the record starts at `offset`, and its header is in
        // the block: each field is read without a reference, wherever
        // it is.
        let field =
            |at: usize| unsafe { ptr::read_unaligned(start.add(offset + at).cast::<u32>()) };
        let next = field(offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset)) as usize;
        let attributes = field(offset_of!(FILE_FULL_DIR_INFO, FileAttributes));
        let length = field(offset_of!(FILE_FULL_DIR_INFO, FileNameLength)) as usize;
        let tag = field(offset_of!(FILE_FULL_DIR_INFO, EaSize));
        let name_at = offset + HEADER;
        if name_at + length > size || !length.is_multiple_of(2) || !name_at.is_multiple_of(2) {
            return Err(broken());
        }
        // SAFETY: the name is in the block, as the check above says, and
        // aligned to 2 bytes, as its UTF-16 needs.
        let name =
            unsafe { slice::from_raw_parts(start.add(name_at).cast::<u16>(), length / 2) };
        if name != [u16::from(b'.')] && name != [u16::from(b'.'); 2] {
            let begin = self.units.len();
            self.units.extend_from_slice(name);
            self.records.push(Record {
                start: begin,
                end: self.units.len(),
                attributes,
                tag,
            });
        }
        if next == 0 {
            return Ok(());
        }
        offset += next;
    }
}
```

**`take`** colle os rexistros dun bloque, sen `.` nin `..`, coma di o seu comentario. Os rexistros van un detrás doutro: cada un di onde empeza o seguinte, `NextEntryOffset`, en bytes desde o seu principio, e o último di 0; e están aliñados a 8 bytes ([MS-FSCC](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/e8d926d1-3a22-4654-be9c-58317a85540b)). Paso a paso:

1. **A cabeceira** do rexistro, os seus 68 bytes, ten que estar no bloque: se non, `broken`.
2. **Os campos**, coa *closure* `field`, que le un `u32` na súa posición dentro do rexistro sen facer unha referencia a el, coma di o `// SAFETY:`: `read_unaligned` leo onde estea, aliñado ou non. Le catro: onde empeza o seguinte, os atributos, a lonxitude do nome en bytes e `EaSize`, que nun punto de reanálise é a súa etiqueta, coma di o comentario do módulo.
3. **O nome** ten que estar no bloque, e ser de unidades de UTF-16 enteiras, aliñadas a 2 bytes, coma di o outro `// SAFETY:`: se non, `broken`. `from_raw_parts` fai un *slice* de `u16` sobre o bloque, sen copialo.
4. **`.` e `..`**, que teñen os cartafoles que non son raíces, saltan; as outras entradas engaden o seu nome a `units`, e o seu `Record`.
5. **O seguinte**: con `NextEntryOffset` en 0, o bloque acabou.

- **Os `broken` gardan as lecturas**: os campos e o nome nunca se len fóra do bloque, aínda que Windows, ou un controlador do sistema de arquivos, o enchese mal. `offset` sempre medra, porque `next` non é 0: o bucle sempre remata.
- `size_of_val(block)` son os bytes do bloque, `BLOCK`: os rexistros nunca pasan del.
- Desde `26d13ee`, unha proba comproba cada `broken` con bloques feitos a man ([`the_records_of_a_block_are_checked_before_they_are_read`](#probas-dos-cartafoles)): os de Windows nunca os alcanzan. Atopárono os mutantes.

### O que é cada entrada: `kind`

```rust
/// What a record says that its entry is.
fn kind(record: &Record, lossy: bool) -> Kind {
    let reparse_point = record.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    Kind {
        folder: record.attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
        link: reparse_point && record.tag & NAME_SURROGATE != 0,
        hidden: record.attributes & FILE_ATTRIBUTE_HIDDEN != 0,
        lossy,
    }
}
```

**`kind`** di o que é unha entrada polo que trae o seu rexistro, coma di o comentario (ADR 0037, decisión 2):

| Campo | Cando |
|---|---|
| `folder` | Ten o atributo de cartafol (`FILE_ATTRIBUTE_DIRECTORY`): tamén as ligazóns simbólicas e as *junctions* a cartafoles, que o levan. |
| `link` | É un punto de reanálise (`FILE_ATTRIBUTE_REPARSE_POINT`), cunha etiqueta que nomea outra entrada (`NAME_SURROGATE`): as ligazóns simbólicas, as *junctions* e as ligazóns de WSL. |
| `hidden` | Ten o atributo oculto (`FILE_ATTRIBUTE_HIDDEN`): tamén os ocultos de sistema, coma `desktop.ini` ou `$Recycle.Bin` (ADR 0037, decisión 4). |
| `lossy` | O seu nome non é UTF-16 válido: dío `sorted`, que o descodifica. |

- **A etiqueta só se mira nos puntos de reanálise**: nas outras entradas, `EaSize` é o tamaño dos seus atributos estendidos, que pode ter calquera bit.
- **As ligazóns de WSL** non levan o atributo de cartafol, tampouco as que levan a un: o explorador móstraas coma arquivos, e a 5.6 decide que facer con elas (ADR 0037, consecuencias).
- Desde `26d13ee`, unha proba comproba `kind` con rexistros feitos a man ([`only_a_reparse_point_that_names_another_entry_is_a_link`](#probas-dos-cartafoles)): un punto de reanálise que non nomea nada, coma un arquivo de OneDrive, non é unha ligazón, nin o é unha entrada sen o atributo, aínda que `EaSize` teña o bit. O cartafol de verdade da outra proba só ten unha *junction*, e entradas sen atributos estendidos; atopárono os mutantes.

### A orde do Explorador: `sorted` e `SortKeys`

```rust
/// The listing of the entries, in the order of the Explorer.
fn sorted(self) -> Listing {
    let mut listing = Listing::with_capacity(self.records.len(), self.units.len() * 3 / 2);
    let mut name = String::new();
    for record in &self.records {
        name.clear();
        let mut lossy = false;
        for decoded in char::decode_utf16(self.units[record.start..record.end].iter().copied())
        {
            name.push(decoded.unwrap_or_else(|_| {
                lossy = true;
                char::REPLACEMENT_CHARACTER
            }));
        }
        listing.push(&name, kind(record, lossy));
    }
    let keys = SortKeys::of(&self);
    listing.sort_by(|a, b| keys.get(a).cmp(keys.get(b)));
    listing
}
```

**`sorted`** fai a listaxe, na orde do Explorador, coma di o seu comentario. Paso a paso:

1. **A listaxe**, con sitio para todas as entradas e para os seus nomes en UTF-8: unha unidade de UTF-16 ocupa de 1 a 3 bytes en UTF-8, e unha vez e media é unha boa conta.
2. **Cada nome**, descodificado de UTF-16 (`decode_utf16`) nun `String` que se reutiliza: o que non é UTF-16 válido, coma a metade dun par sen a outra, pasa a U+FFFD (`REPLACEMENT_CHARACTER`, �), e a entrada é `lossy`. Despois vai á listaxe, co seu `Kind`, na orde dos rexistros.
3. **As claves**: a clave de ordenación de cada nome, na mesma orde, cos nomes en UTF-16 tal cal (`SortKeys::of`, debaixo).
4. **Ordenar**: [`Listing::sort_by`](meiga-core.md#a-orde-da-listaxe-sort_by-entry-e-name) pon os cartafoles primeiro, e en cada grupo compara as claves de dúas entradas polas súas posicións, byte a byte, coma `[u8]::cmp`; e dúas claves iguais, polos nomes.

- **As posicións** da listaxe e das claves son as mesmas, as dos rexistros: `push` engade cada entrada ao final, na orde na que `SortKeys` fai as claves.

```rust
/// The sort key of each name, which `LCMapStringEx` makes in the language of
/// the user, one after the other.
struct SortKeys {
    bytes: Vec<u8>,
    ends: Vec<usize>,
}

impl SortKeys {
    fn of(entries: &Entries) -> Self {
        let mut keys = Self {
            // A key takes about two bytes for each character, and more with
            // accents and numbers.
            bytes: Vec::with_capacity(entries.units.len() * 3),
            ends: Vec::with_capacity(entries.records.len()),
        };
        for record in &entries.records {
            keys.push(&entries.units[record.start..record.end]);
        }
        keys
    }

    /// Adds the key of `name`: an empty one, which goes first, if Windows
    /// cannot make it.
    fn push(&mut self, name: &[u16]) {
        let start = self.bytes.len();
        let mut room = name.len() * 4 + 16;
        loop {
            self.bytes.resize(start + room, 0);
            match sort_key(name, &mut self.bytes[start..]) {
                Ok(length) => {
                    self.bytes.truncate(start + length);
                    break;
                }
                Err(Some(needed)) if needed > room => room = needed,
                Err(_) => {
                    self.bytes.truncate(start);
                    break;
                }
            }
        }
        self.ends.push(self.bytes.len());
    }

    /// The key of the entry at `index`, in the order of the records.
    fn get(&self, index: usize) -> &[u8] {
        let start = index
            .checked_sub(1)
            .and_then(|before| self.ends.get(before))
            .copied()
            .unwrap_or(0);
        let end = self.ends.get(index).copied().unwrap_or(start);
        &self.bytes[start..end]
    }
}
```

- **`SortKeys`**: as claves de ordenación de cada nome, unha detrás doutra en `bytes`, e onde remata cada unha, en `ends`, coma di o seu comentario: dúas reservas para todas, coma os nomes da `Listing`.
- **`of`** fai as claves de todos os nomes, na orde dos rexistros, cun sitio de tres bytes por unidade: unha clave ocupa uns dous bytes por carácter, e máis con acentos e números, coma di o comentario. Mentres ordena, as claves ocupan arredor do dobre ca os nomes (ADR 0037, consecuencias).
- **`push`** engade a clave dun nome: empeza cun sitio de catro bytes por unidade e 16 máis, que case sempre chega; se non chega, [`sort_key`](#a-clave-dun-nome-sort_key) di canto necesita, e téntao outra vez con ese sitio. Despois, `truncate` deixa só a clave. Se Windows non a pode facer, coma di o comentario, unha clave baleira, que vai antes ca todas: a entrada non se perde, e ordénase polo seu nome entre as que tampouco teñen clave.
- Desde `26d13ee`, unha proba fai a clave dun nome que non cabe no primeiro sitio ([`a_key_that_needs_more_room_than_it_gets_first_is_whole`](#probas-dos-cartafoles)): cen ﬃ, unha ligadura que se ordena coma as súas letras, `ffi`, e cuxa clave ocupa uns seis bytes por carácter. Os nomes das outras probas sempre cabían; atopárono os mutantes.
- **`get`** dá a clave da entrada nunha posición, na orde dos rexistros, coma di o seu comentario: desde o final da anterior, ou 0, ata o seu final.

### A clave dun nome: `sort_key`

```rust
/// Writes in `key` the sort key of `name` and returns its length, or, if
/// it does not fit, the length that it needs, if Windows says it.
fn sort_key(name: &[u16], key: &mut [u8]) -> Result<usize, Option<usize>> {
    let length = i32::try_from(name.len()).map_err(|_| None)?;
    let room = i32::try_from(key.len()).unwrap_or(i32::MAX);
    // SAFETY: the name has `length` code units, and `key` has room for
    // `room` bytes: with LCMAP_SORTKEY, the destination takes bytes. A
    // null locale is the one of the user (LOCALE_NAME_USER_DEFAULT).
    let written = unsafe {
        LCMapStringEx(
            ptr::null(),
            LCMAP_SORTKEY | SORT_DIGITSASNUMBERS,
            name.as_ptr(),
            length,
            key.as_mut_ptr().cast(),
            room,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    if let Ok(written @ 1..) = usize::try_from(written) {
        return Ok(written);
    }
    // SAFETY: GetLastError has no preconditions.
    if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
        return Err(None);
    }
    // SAFETY: as above; with no room, it only says how much it needs.
    let needed = unsafe {
        LCMapStringEx(
            ptr::null(),
            LCMAP_SORTKEY | SORT_DIGITSASNUMBERS,
            name.as_ptr(),
            length,
            ptr::null_mut(),
            0,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    Err(usize::try_from(needed).ok().filter(|&needed| needed > 0))
}
```

**`sort_key`** escribe en `key` a clave de ordenación dun nome e devolve a súa lonxitude; ou, se non cabe, a que necesita, se Windows a di, coma di o seu comentario.

- **[`LCMapStringEx`](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-lcmapstringex) con `LCMAP_SORTKEY`** fai a clave de ordenación dun texto: uns bytes que, comparados byte a byte, dan a mesma orde ca comparar os textos con `CompareStringEx` e as mesmas opcións (ADR 0037, decisión 3). Con `SORT_DIGITSASNUMBERS`, coma no Explorador, os números van polo seu valor, `file2` antes ca `file10`, e cos mesmos valores, primeiro o que ten máis ceros diante, `001`, `01` e `1`; as maiúsculas e os acentos só desempatan, `cancion`, `canción` e `cancionero`; o `-` e o `'` non contan, `file1`, `file-1` e `file2`; e os números de máis de 19 cifras ordénanse mal, coma no Explorador (ADR 0037, contexto).
- **A lingua do usuario**: o primeiro argumento, nulo, é `LOCALE_NAME_USER_DEFAULT`, coma di o `// SAFETY:`. A orde depende dela e da versión de Windows, coma no Explorador (ADR 0037, consecuencias).
- **Bytes**: con `LCMAP_SORTKEY`, o destino son bytes, e o seu tamaño cóntase en bytes, coma di tamén; a orixe son as unidades de UTF-16 do nome, sen nulo, coa súa lonxitude.
- **Se non cabe**, `LCMapStringEx` devolve 0 e deixa `ERROR_INSUFFICIENT_BUFFER`; entón, outra chamada sen destino, con 0 bytes, só di cantos necesita, coma di o último `// SAFETY:`. Calquera outro fallo, ou un nome de máis de `i32::MAX` unidades, dá `Err(None)`: sen clave.
- `written @ 1..` só acepta unha lonxitude de 1 ou máis: 0 é un fallo.

### O fío: `Reading`, `spawn` e `spawn_with`

```rust
/// A folder that is read on a thread of its own ([`spawn`]). Dropping it
/// cancels the reading.
#[derive(Debug)]
pub struct Reading {
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// Reads the folder of `request` on a thread of its own, which gives its
/// listing, or why it could not read it, to `done`, with the ticket of the
/// request, and ends. `done` runs on that thread: it should only hand the
/// answer over, as to the window, with a `Waker`.
pub fn spawn(
    request: Request,
    done: impl FnOnce(Ticket, Result<Listing, Error>) + Send + 'static,
) -> Result<Reading, Error> {
    spawn_with(request, read, done)
}

/// [`spawn`], with the function that reads.
fn spawn_with(
    request: Request,
    read: impl FnOnce(&str, &AtomicBool) -> Result<Listing, Error> + Send + 'static,
    done: impl FnOnce(Ticket, Result<Listing, Error>) + Send + 'static,
) -> Result<Reading, Error> {
    let cancel = Arc::new(AtomicBool::new(false));
    let thread = {
        let cancel = Arc::clone(&cancel);
        thread::Builder::new()
            .name("folder reader".to_owned())
            .spawn(move || done(request.ticket, read(&request.folder, &cancel)))
            .map_err(|error| Error::new("CreateThread", error))?
    };
    Ok(Reading {
        cancel,
        thread: Some(thread),
    })
}
```

- **`Reading`**: un cartafol que se le nun fío propio, coma di o seu comentario: o sinal que o cancela, compartido co fío (`Arc<AtomicBool>`), e o fío (`JoinHandle`). Soltalo cancela a lectura ([`Drop`](#cancelar-e-agardar-cancel-ended-finish-e-drop)).
- **`spawn`** le o cartafol dunha petición nun fío propio, que lle dá a `done` a súa listaxe, ou o erro, co *ticket* da petición, e remata, coma di o seu comentario. `done` corre nese fío: só debe pasar a resposta, coma á xanela, co seu [`Waker`](#windowwaker-e-waker), que a esperta. O exemplo envíaa por unha canle e activa un evento ([`Answers`](#as-respostas-dos-fíos-answer-e-answers)). Se o fío non se pode crear, un erro, e non hai lectura.
- **`spawn_with`** é `spawn` coa función que le, coma di o seu comentario: `read`, ou, nas probas, unha que agarda a que a cancelen, ou que non para ([Probas dos cartafoles](#probas-dos-cartafoles)).
- **O fío** chámase `folder reader` (ADR 0037, decisión 5), coma os lectores e os escritores das sesións teñen os seus ([os nomes dos fíos](#os-nomes-dos-fíos-keep_reader-started-name_thread-e-name_reader)): así se ve nun depurador ou nun perfilador. Leva a petición (`move`) e unha copia do sinal; chama a `read` co cartafol e o sinal, e a `done` co *ticket* e o resultado.
- **Un fío por lectura** (ADR 0037, decisión 5): crealo e agardalo custa moito menos ca ler un cartafol de 5 000 entradas, e en repouso o explorador non ten ningún. Un fío do explorador, durmido mentres non le, atrasaría as lecturas seguintes se un cartafol non respondese; e o *thread pool* de Windows deixa os seus fíos vivos un tempo despois de cada lectura (ADR 0037, alternativas consideradas).
- `Error::new("CreateThread", …)`: o erro de `thread::Builder::spawn`, co nome da función de Windows que falla.

### Cancelar e agardar: `cancel`, `ended`, `finish` e `Drop`

```rust
impl Reading {
    /// Asks the thread to stop: it does, with `ERROR_CANCELLED`, before the
    /// next block of the folder, or before it sorts the entries.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Whether its thread has ended.
    fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Cancels the reading, and waits `timeout` at most for its thread to
    /// end, as meiga does with its threads before it exits (ADR 0036): one
    /// that the end of the process stops could leave the memory of the
    /// process taken. Returns whether the thread ended: one that waits for
    /// a folder of the network that does not answer can take longer.
    pub fn finish(mut self, timeout: Duration) -> bool {
        self.cancel();
        let Some(thread) = self.thread.take() else {
            return true;
        };
        // Never INFINITE, which is u32::MAX.
        let milliseconds =
            u32::try_from(timeout.as_millis()).map_or(u32::MAX - 1, |ms| ms.min(u32::MAX - 1));
        // SAFETY: the JoinHandle keeps the handle of the thread open, also
        // after the thread ends.
        let ended =
            unsafe { WaitForSingleObject(thread.as_raw_handle(), milliseconds) } == WAIT_OBJECT_0;
        if ended {
            // The thread has ended: it does not wait.
            let _ = thread.join();
        }
        ended
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.cancel();
    }
}
```

- **`cancel`** pídelle ao fío que pare, coma di o seu comentario: activa o sinal, e o fío para con `ERROR_CANCELLED` antes do seu seguinte bloque, ou antes de ordenar ([`read`](#ler-un-cartafol-read)). Non agarda: volta no momento. Ata `129edac`, o comentario só nomeaba o bloque seguinte; atopouno a documentación do código.
- **`ended`**, desde `129edac`, di se o seu fío rematou, coma di o comentario, sen agardar (`JoinHandle::is_finished`); sen fío, `true` (`is_none_or`). Úsao [`Readings`](#as-lecturas-dun-explorador-readings), para esquecer as lecturas que xa remataron. Desde `c568866`, unha proba mira que non esquece unha que aínda corre ([`the_end_waits_for_the_older_readings_too`](#probas-dos-cartafoles)); atopárono os mutantes.
- **`finish`** cancela a lectura e agarda polo seu fío `timeout` como moito, coma meiga ten que facer cos seus fíos antes de saír ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9): un fío que remata co proceso pode deixar a memoria do proceso collida, coma di o comentario. Devolve se o fío rematou: un que agarda por un cartafol de rede que non responde pode tardar máis, e entón queda solto, e remata cando Windows desista.
  - `WaitForSingleObject` agarda polo *handle* do fío, que o `JoinHandle` mantén aberto tamén despois de que remate, coma di o `// SAFETY:`. O tempo, en milisegundos, nunca é `INFINITE`, `u32::MAX`, coma di o comentario: como moito, `u32::MAX - 1`, uns 49 días.
  - Se rematou, `join` recólleo sen agardar, coma di o comentario. Se non, soltar o `JoinHandle` deixa o fío solto.
  - Recibe `self`, e non `&self`: despois de `finish`, a lectura xa non existe. `take` saca o `JoinHandle` do `Option`.
- **`Drop`** cancela a lectura, coma di o comentario de `Reading`, sen agardar: o fío queda solto, e para pronto, antes do seu seguinte bloque ou de ordenar, pero ninguén agarda por el. Por iso, desde `129edac`, as lecturas dun explorador van en [`Readings`](#as-lecturas-dun-explorador-readings), que cancela a anterior sen soltala. Ata entón, o exemplo soltaba a anterior ao pedir outra, e ao final só agardaba pola última.

### As lecturas dun explorador: `Readings`

```rust
/// The readings of an explorer: the one of its last request, and the ones
/// before it, cancelled, until their threads end. At the end of the
/// program, [`Readings::finish`] waits for all of them, as meiga does with
/// its threads (ADR 0036): an older reading can still wait for a folder of
/// the network, or sort a big one, and a thread that the end of the process
/// stops could leave the memory of the process taken.
#[derive(Debug, Default)]
pub struct Readings {
    last: Option<Reading>,
    /// The ones before, cancelled, whose threads had not ended.
    older: Vec<Reading>,
}

impl Readings {
    /// Keeps `reading`, the one of the last request, and cancels the one
    /// before it. Forgets the older ones whose threads have ended.
    pub fn push(&mut self, reading: Reading) {
        self.older.retain(|older| !older.ended());
        if let Some(before) = self.last.replace(reading) {
            before.cancel();
            self.older.push(before);
        }
    }

    /// Cancels all the readings, and waits `timeout` at most for all their
    /// threads to end. Returns whether they all ended.
    pub fn finish(self, timeout: Duration) -> bool {
        let deadline = Instant::now().checked_add(timeout);
        let all: Vec<Reading> = self.older.into_iter().chain(self.last).collect();
        for reading in &all {
            reading.cancel();
        }
        let mut ended = true;
        for reading in all {
            let left = deadline.map_or(timeout, |deadline| {
                deadline.saturating_duration_since(Instant::now())
            });
            ended &= reading.finish(left);
        }
        ended
    }
}
```

**`Readings`**, desde `129edac`, garda as lecturas dun explorador, coma di o seu comentario: a da súa última petición, `last`, e as anteriores, canceladas, en `older`, ata que rematan os seus fíos. Ao final do programa, `finish` agarda por todas, coma meiga ten que facer cos seus fíos antes de saír ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9; [ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md), decisión 5): unha lectura anterior aínda pode agardar por un cartafol de rede, ou ordenar un enorme, e un fío que remata co proceso pode deixar a memoria do proceso collida, coma di o comentario. Na 5.1 úsaa o exemplo ([`Answers`](#as-respostas-dos-fíos-answer-e-answers)); e, desde a 5.2, tamén o lector dos cartafoles de cada xanela de meiga ([Código › meiga › O lector dos cartafoles](meiga.md#o-lector-dos-cartafoles-reader-threads-e-failure)).

- **`push`** garda unha lectura nova, a da última petición, e cancela a de antes, coma di o seu comentario: primeiro esquece as anteriores que xa remataron (`retain` con [`ended`](#cancelar-e-agardar-cancel-ended-finish-e-drop)), e despois a nova pasa a `last`, e a que estaba alí, cancelada, a `older`. Así, `older` só garda as que aínda non remataron cando chega outra petición: unhas poucas, aínda que se pidan moitas.
- **`finish`** cancela todas as lecturas, e agarda por todos os seus fíos `timeout` como moito, entre todos, coma di o seu comentario. Devolve se remataron todos.
  - **Primeiro as cancela todas**, e despois agarda por cada unha: os fíos paran á vez, e non un detrás doutro.
  - **Un só límite**: `deadline`, o momento no que acaba o tempo, e cada [`Reading::finish`](#cancelar-e-agardar-cancel-ended-finish-e-drop) agarda só o que queda ata el (`saturating_duration_since`, 0 se xa pasou). Se `Instant` non pode sumar `timeout`, porque é enorme, `checked_add` dá `None`, e cada unha agarda `timeout`.
  - **Mira todas**, tamén despois dunha que non rematou: `ended &=` non corta. Coas que xa remataron, `Reading::finish` volta no momento; e, pasado o límite, só mira se remataron, sen agardar.
  - Recibe `self`: despois de `finish`, xa non hai lecturas. `older` vai primeiro, e despois `last` (`chain`, que acepta o `Option`).
- **`Default`** fai unhas `Readings` baleiras, sen ningunha lectura; e soltalas solta cada `Reading`, que a cancela, sen agardar.

### Probas dos cartafoles

Vinte, dezanove desde a 5.1: unha desde `1370194`; catro desde `26d13ee`, polo que atoparon os mutantes; tres desde `129edac`, as de `Readings`; e, desde a 5.2, a de This PC. A maioría corren o Windows de verdade: crean cartafoles e arquivos no cartafol temporal, e len tamén `C:\` e, desde a 5.2, This PC. As outras usan rexistros e bloques feitos a man, ou fíos que non len ningún cartafol.

```rust
use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use meiga_core::explorer::Explorer;
use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;
use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_ARCHIVE, SetFileAttributesW};

use super::*;

const FILE: Kind = Kind {
    folder: false,
    link: false,
    hidden: false,
    lossy: false,
};

/// A folder of the tests, in the temporary folder, which goes away with
/// what is in it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("meiga-folders-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }

    fn file(&self, name: &str) {
        fs::write(self.0.join(name), b"").unwrap();
    }

    fn folder(&self, name: &str) {
        fs::create_dir(self.0.join(name)).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read_now(folder: &str) -> Result<Listing, Error> {
    read(folder, &AtomicBool::new(false))
}

fn os_code(error: &Error) -> Option<i32> {
    error.os_error().and_then(io::Error::raw_os_error)
}

fn names(listing: &Listing) -> Vec<&str> {
    listing.iter().map(|entry| entry.name).collect()
}

fn hide(path: &Path) {
    let path = wide(path.to_str().unwrap());
    // SAFETY: the path ends with a null.
    let hidden = unsafe { SetFileAttributesW(path.as_ptr(), FILE_ATTRIBUTE_HIDDEN) };
    assert_ne!(hidden, FALSE);
}

/// Writes in `bytes`, at `offset`, a record of `FileFullDirectoryInfo`,
/// as Windows fills a block in: the offset of the next one, the
/// attributes, the length of the name in bytes, which can say more or
/// less than `name`, and the name.
fn record(
    bytes: &mut [u8],
    offset: usize,
    next: u32,
    attributes: u32,
    length: u32,
    name: &str,
) {
    for (at, value) in [
        (offset_of!(FILE_FULL_DIR_INFO, NextEntryOffset), next),
        (offset_of!(FILE_FULL_DIR_INFO, FileAttributes), attributes),
        (offset_of!(FILE_FULL_DIR_INFO, FileNameLength), length),
    ] {
        bytes[offset + at..offset + at + 4].copy_from_slice(&value.to_ne_bytes());
    }
    for (index, unit) in name.encode_utf16().enumerate() {
        let at = offset + HEADER + 2 * index;
        bytes[at..at + 2].copy_from_slice(&unit.to_ne_bytes());
    }
}

/// The entries that `bytes` give, as a block that Windows filled in.
fn take(bytes: &[u8]) -> Result<Entries, Error> {
    let block: Vec<u64> = bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|&eight| u64::from_ne_bytes(eight))
        .collect();
    let mut entries = Entries::default();
    entries.take(&block).map(|()| entries)
}
```

- `use super::*;` trae todo o módulo, tamén o privado, coma `open`, `verbatim`, `ended`, `kind`, `sort_key` e `spawn_with`, ou os campos de `Readings`. As probas usan tamén o explorador de `meiga-core`, `ERROR_ACCESS_DENIED`, desde `1370194`, `FILE_ATTRIBUTE_ARCHIVE`, desde `26d13ee`, e `SetFileAttributesW`, que marca oculta unha entrada.
- **`FILE`**: o `Kind` dun arquivo.
- **`Folder`**: un cartafol das probas, no cartafol temporal, co nome da proba e o número do proceso, que se borra con todo o que ten cando se destrúe, coma di o comentario, tamén se a proba falla. Empeza borrando un que quedase dunha proba de antes. `file` e `folder` crean nel un arquivo baleiro ou un cartafol.
- **`read_now`** le un cartafol sen cancelar; **`os_code`** dá o código de Windows dun erro; **`names`**, os nomes dunha listaxe; e **`hide`** marca oculta unha entrada.
- **`record`**, desde `26d13ee`, escribe nuns bytes un rexistro de `FileFullDirectoryInfo`, coma enche Windows un bloque, coma di o seu comentario: onde empeza o seguinte, os atributos, a lonxitude do nome en bytes, que pode dicir máis ou menos ca o nome, e o nome, en UTF-16. Os campos van nas súas posicións de `FILE_FULL_DIR_INFO` (`offset_of!`), e o nome, despois de `HEADER`.
- **`take`**, desde `26d13ee`, dá as entradas duns bytes coma se fosen un bloque que encheu Windows, coma di o seu comentario: cópiaos nun `Vec<u64>`, de 8 en 8 (`as_chunks`), aliñado coma o bloque de `read`, e chama a [`Entries::take`](#as-entradas-entries-record-e-take).

| Proba | Que comproba |
|---|---|
| `it_reads_each_entry_with_what_it_is` | Un cartafol con `notes.txt`, `src`, `cache`, un cartafol oculto, `.secret`, un arquivo oculto, e `link`, unha *junction* a `src`, que pode facer calquera usuario con `mklink /J`, coma di o comentario: a listaxe ten `cache`, oculto, `link`, cartafol e ligazón, e `src`, os cartafoles primeiro, e despois `.secret`, oculto, e `notes.txt`. O punto do principio non fai oculta unha entrada: `.secret` éo polo seu atributo. |
| `only_a_reparse_point_that_names_another_entry_is_a_link` | Desde `26d13ee`, só [`kind`](#o-que-é-cada-entrada-kind), con rexistros feitos a man: unha *junction* a un cartafol, coa etiqueta 0xA000_0003, é un cartafol e unha ligazón, e unha ligazón simbólica, 0xA000_000C, unha ligazón; un arquivo de OneDrive, 0x9000_701A, tamén é un punto de reanálise, pero non nomea nada, coma di o comentario: é un arquivo; e, sen o atributo, o sitio da etiqueta garda o tamaño dos atributos estendidos, coma di o outro comentario: un arquivo calquera, `FILE_ATTRIBUTE_ARCHIVE`, con 0xA000_000C nese sitio, non é unha ligazón. Atopárono os mutantes. |
| `the_order_is_the_one_of_the_explorer_of_windows` | Vinte e seis arquivos e dous cartafoles, `zz` e `Aa`, creados noutra orde, coma os daría un cartafol de FAT, coma di o comentario: a listaxe ten primeiro `Aa` e `zz`, e despois os arquivos na orde do Explorador ([debaixo](#a-orde-que-espera-a-proba)). |
| `a_key_that_needs_more_room_than_it_gets_first_is_whole` | Desde `26d13ee`, só as claves: cen ﬃ, unha ligadura que se ordena coma as súas letras, coma di o comentario, teñen unha clave de máis de 416 bytes, os catro por carácter e 16 máis que recibe primeiro unha clave en [`push`](#a-orde-do-explorador-sorted-e-sortkeys). Nun sitio de 16 bytes, [`sort_key`](#a-clave-dun-nome-sort_key) di canto necesita, coma di o outro comentario; e `SortKeys` garda a clave enteira, igual ca a que cabe á primeira nun sitio de 4 096. Atopárono os mutantes. |
| `a_name_that_is_not_valid_utf16_is_shown_with_a_replacement` | Un arquivo cuxo nome ten unha metade dun par de UTF-16 sen a outra, `a`, 0xD800 e `b`, que NTFS permite: a listaxe ten `a�b`, `lossy`, e despois `c`. |
| `an_empty_folder_and_a_root_have_no_dots` | Un cartafol baleiro dá unha listaxe baleira, sen `.` nin `..`; e `C:\`, unha raíz, que non ten ningún dos dous, coma di o comentario, dá entradas, e ningunha é `.` nin `..`. |
| `this_pc_has_the_roots_of_the_drives` | Desde a 5.2, [`drive_roots`](#this-pc-drives-e-drive_roots) cunha máscara feita a man, coas unidades A, C e Z, e os bits 26 e 31, que non son unidades, coma di o comentario: as raíces `A:\`, `C:\` e `Z:\`, todas cartafoles, sen ligazón, sen oculta e sen perdas; e, sen ningún bit, ningunha. E [`read`](#ler-un-cartafol-read) de This PC, co Windows de verdade, ten a raíz da unidade de Windows, a de `SystemDrive`, en maiúsculas. |
| `an_empty_root_is_an_empty_folder` | Desde `1370194`, só [`ended`](#o-fin-das-entradas-ended), porque a CI non ten ningunha raíz baleira. Coma di o comentario, a primeira chamada nunha raíz baleira non atopa nada, e Windows di que non atopou ningún arquivo, e non que se acabaron as entradas. Na primeira chamada, `ERROR_FILE_NOT_FOUND` e `ERROR_NO_MORE_FILES` son o fin, e nas seguintes, `ERROR_NO_MORE_FILES`; despois da primeira, `ERROR_FILE_NOT_FOUND` é o erro 2; `ERROR_INVALID_PARAMETER`, na primeira, `ERROR_DIRECTORY`, e despois, o 87; e `ERROR_ACCESS_DENIED`, na primeira, o 5. |
| `the_records_of_a_block_are_checked_before_they_are_read` | Desde `26d13ee`, só [`take`](#as-entradas-entries-record-e-take), con bloques feitos a man, coma din os comentarios: `.`, `..` e `ab`, de 72 bytes cada un, o último ata o final do bloque, dan só `ab`, co seu atributo. E son `InvalidData` un nome que sae do bloque; unha lonxitude que UTF-16 non pode ter, impar; un rexistro seguinte cuxos campos sairían do bloque; e un nome sen aliñar a 2 bytes, despois dun rexistro cuxo seguinte empeza nunha posición impar. Atopárono os mutantes. |
| `a_long_path_is_read` | Un cartafol cunha ruta de máis de 300 caracteres, que `std::fs` crea poñendo `\\?\` el só, coma di o comentario: a listaxe ten `deep.txt`. |
| `a_folder_that_cannot_be_read_says_why` | Os erros, polo seu código: un cartafol que non existe, 2; un debaixo dun que non existe, 3; un arquivo, `ERROR_DIRECTORY`; e un cartafol que ninguén pode listar, coma di o comentario, 5. Para este último, `icacls` négalle a *Everyone*, `S-1-1-0`, o dereito de listalo (`RD`), e despois da lectura quita esa negación, para que se poida borrar. |
| `a_folder_that_is_being_read_can_be_renamed_and_deleted` | Desde `26d13ee`: con [`open`](#abrir-o-cartafol-open), un cartafol queda aberto, coma mentres se lista un de rede, coma di o comentario, e pódeselle cambiar o nome e borralo. Atopárono os mutantes. |
| `a_cancelled_reading_stops` | Unha lectura co sinal xa activado para antes do primeiro bloque, con `ERROR_CANCELLED`. |
| `paths_get_their_verbatim_prefix` | `verbatim` pon `\\?\` nas unidades, tamén en minúsculas, e `\\?\UNC\` nas carpetas compartidas, tamén nas de WSL; e deixa coma están as que xa o teñen, as de `\\.\`, `C:`, `\a`, as relativas e a baleira. |
| `the_thread_gives_the_listing_with_the_ticket_of_its_request` | Unha petición do explorador, a un cartafol con `b` e `a`: o fío dálle a `done` o *ticket* da petición, desde un fío chamado `folder reader`; `finish` agarda a que remate; e o explorador toma a resposta e mostra `a` e `b`, en orde. |
| `cancelling_finishing_or_dropping_a_reading_stops_it` | Cunha lectura que agarda a que a cancelen (`waiting`, como moito 10 s, coma di o seu comentario): `cancel`, `finish` e soltala fan que remate antes de 5 s, con `ERROR_CANCELLED`. |
| `finishing_waits_for_the_thread_a_while_at_most` | Cunha lectura que non para ao cancelala, coma unha que agarda por un cartafol de rede que non responde, coma di o comentario: `finish` con 100 ms devolve `false` despois de agardar entre 50 ms e 5 s. Despois, a proba deixa rematar o fío. |
| `a_newer_reading_cancels_the_one_before_it` | Desde `129edac`, dúas peticións do explorador, a `C:\a` e a `C:\b`, con lecturas que agardan a que as cancelen, nunhas [`Readings`](#as-lecturas-dun-explorador-readings): a segunda cancela a primeira, que responde co seu *ticket* e `ERROR_CANCELLED`; a segunda segue lendo, e en 50 ms non responde, ata que `finish` a cancela e agarda por ela, coma di o comentario. |
| `the_end_waits_for_the_older_readings_too` | Desde `129edac`, unha lectura anterior que non para ao cancelala, coma unha que agarda por un cartafol de rede que non responde, coma di o comentario, e despois dúas novas: ao chegar a segunda, a anterior séguese gardando, porque o seu fío aínda corre, coma di o outro comentario. `finish` con 100 ms devolve `false` despois de agardar entre 50 ms e 5 s, tamén pola anterior. Despois, a proba deixa rematar o seu fío. Ata `c568866` só chegaba unha nova, e a anterior pasaba a `older` despois da última vez que `push` esquece as que remataron: a proba non vía se as esquecía só a elas. Atopárono os mutantes, cun [`ended`](#cancelar-e-agardar-cancel-ended-finish-e-drop) que sempre dicía `true`. |
| `the_readings_forget_the_ones_that_ended` | Desde `129edac`, unha lectura que remata no momento, e despois dúas que agardan a que as cancelen: ao chegar a terceira, a primeira, que xa rematou, esquécese, e só se garda a segunda ata que remate, coma di o comentario. `finish` agarda polas dúas que quedan. |

#### A orde que espera a proba

```rust
#[test]
fn the_order_is_the_one_of_the_explorer_of_windows() {
    // In the order of CompareStringEx with SORT_DIGITSASNUMBERS, with
    // letters that are the same in the languages of Western Europe: the
    // numbers by their values, and with more zeros before them first;
    // accents and case only when nothing else counts; and `-` and `'`
    // only then too.
    let expected = [
        ".gitignore",
        "_a.txt",
        "a b.txt",
        "abeto.txt",
        "Árbore.txt",
        "arbusto.txt",
        "cancion.mp3",
        "canción.mp3",
        "cancionero.mp3",
        "can't.txt",
        "file01.txt",
        "file1.txt",
        "file'1.txt",
        "file-1.txt",
        "file2.txt",
        "file10.txt",
        "IMG_0001.jpg",
        "IMG_1.jpg",
        "IMG_2.jpg",
        "IMG_0010.jpg",
        "IMG_10.jpg",
        "README.md",
        "readme.txt",
        "v1.9",
        "v1.10",
        "Zeta.txt",
    ];
    let folder = Folder::new("order");
    // Made in another order, as a folder of FAT gives them: the odd ones
    // backwards, and then the even ones.
    for name in expected
        .iter()
        .skip(1)
        .step_by(2)
        .rev()
        .chain(expected.iter().step_by(2))
    {
        folder.file(name);
    }
    folder.folder("zz");
    folder.folder("Aa");
    let listing = read_now(folder.path()).unwrap();
    let mut all = vec!["Aa", "zz"];
    all.extend(expected);
    assert_eq!(names(&listing), all);
}
```

**`the_order_is_the_one_of_the_explorer_of_windows`** espera a orde de `CompareStringEx` con `SORT_DIGITSASNUMBERS`, con letras que son iguais nas linguas de Europa occidental, coma di o comentario:

- **Os símbolos primeiro**: `.gitignore` e `_a.txt`.
- **As letras, sen maiúsculas nin acentos**, e o espazo, antes ca unha letra: `a b.txt`, `abeto.txt`, `Árbore.txt` e `arbusto.txt`; `README.md` e `readme.txt` van polo que vén despois, e `Zeta.txt`, ao final.
- **Os acentos só desempatan**: `cancion.mp3`, `canción.mp3` e `cancionero.mp3`.
- **Os números polo seu valor**, e cos mesmos valores, primeiro o que ten máis ceros diante: `file01.txt` e `file1.txt` antes ca `file2.txt` e `file10.txt`; `IMG_0001.jpg`, `IMG_1.jpg`, `IMG_2.jpg`, `IMG_0010.jpg` e `IMG_10.jpg`; e `v1.9` antes ca `v1.10`.
- **O `'` e o `-` só desempatan**: `can't.txt` vai despois de `cancionero.mp3`, coma se fose `cant.txt`; e `file'1.txt` e `file-1.txt`, xusto despois de `file1.txt`, primeiro o do `'`.

Os arquivos créanse noutra orde, coma di o comentario: un de cada dous, desde o último cara atrás, de `Zeta.txt` a `_a.txt`, e despois os outros, desde o primeiro, de `.gitignore` a `v1.10`. NTFS dá as entradas na súa orde, con independencia de como se crearon; FAT, na que se crearon. Cos dous cartafoles, son vinte e oito entradas: máis de 20, así que a ordenación mestura.

Desde `8564f40`, a proba ten `can't.txt` e `file'1.txt`, e crea os arquivos así con calquera número de nomes: os das posicións impares, contando desde 0, cara atrás, e despois os das pares. Ata entón, ningún nome levaba `'`, aínda que o comentario o nomeaba; e os arquivos creábanse un de cada dous desde o último, e despois un de cada dous desde o primeiro: cun número par de nomes, coma os 24 de entón ou os 26 de agora, é a mesma orde, pero cun número impar crearía dúas veces a metade deles, e nunca a outra metade. Atopouno a documentación do código.

**Como se comproba.** As probas que len cartafoles corren o Windows de verdade, tamén na CI ([Código › GitHub › Comprobacións](github.md#comprobacións)), e a orde supón unha lingua de Europa occidental, coma a da CI (ADR 0037, consecuencias). Non se le un cartafol de rede que non responde, nin unha raíz baleira de verdade, nin un arquivo de OneDrive: a CI non ten ningún. No seu lugar, un fío que agarda sen ler nada fai de cartafol de rede, e os códigos de `ended` e os rexistros feitos a man, de raíz baleira e de arquivo de OneDrive; tamén os bloques rotos, que Windows nunca dá. O exemplo [`folders`](#cratesmeiga-winexamplesfoldersrs) próbao todo a man, xunto co explorador, e o [*benchmark*](#cratesmeiga-winbencheslistingrs) mide o seu tempo. A cobertura das liñas, só coas probas: `folders.rs`, o 98,76 %; das súas liñas, só non corren sete, que ningunha proba pode facer correr: a cancelación xusto antes de ordenar, tres dunha clave que Windows non pode facer por algo que non é a falta de sitio, un fío que non se pode crear, o `finish` dunha lectura que xa non ten fío, e a espera de 10 s dunha proba, se non a cancelasen. Os mutantes, con `cargo mutants --in-diff` e o *diff* da 5.1: co código de `cb16041`, 108 en `folders.rs`, 64 collidos, 8 que non compilan, 2 que non rematan e 34 que sobrevivían: dezanove tiñan proba posíbel, e téñena (`1370194` e `26d13ee`), e quince son equivalentes, que non cambian nada que se vexa; e con todo `folders.rs` e o código de `970e039`, 119: 92 collidos, 9 que non compilan, 2 que non rematan e 16 que sobreviven, os quince equivalentes e `Reading::ended`, que agora colle a súa proba (`c568866`) ([Tecnoloxías › A cobertura e os mutantes](../tecnoloxias.md#64-a-cobertura-e-os-mutantes)). Antes de `26d13ee`, os mutantes atoparon catro comprobacións que ningunha proba alcanzaba: as dos rexistros dun bloque, os puntos de reanálise que non son ligazóns, unha clave que non cabe no primeiro sitio e o que comparte un cartafol aberto; desde ese *commit*, cada unha ten a súa proba. E antes de `c568866`, que `Reading::ended` podía dicir sempre `true` sen que fallase ningunha. Na 5.2, a proba de This PC le as unidades de verdade, polo menos a de Windows, e as que a CI non ten, coma a A ou a Z, cunha máscara feita a man. A cobertura das liñas, só coas probas, co código de `94995c4`: `folders.rs`, o 98,69 %, e na 5.1 o 98,76 %; e todo o código, o 83,06 %, e na 5.1 o 82,79 %. Os mutantes da 5.2 están cos do panel ([Código › meiga › `explorer/tests.rs`](meiga.md#cratesmeigasrcexplorertestsrs)): co código de `65703bb`, dos 537 do *diff* da 5.2 (`cargo mutants --in-diff`) sobreviven 74, 67 que só corren cunha xanela e 7 equivalentes.

## `crates/meiga-win/tests/conpty.rs`

Probas de integración: Cargo compila cada arquivo de `tests/` como un programa á parte, que usa o crate como calquera outro, só pola súa API pública. Estas lanzan `cmd` nos dous ConPTY e, desde a subfase 2.5, tamén nun cartafol e cun contorno. Desde o mantemento M2, lanzan tamén o propio programa das probas, coma axudante: nunha sesión, para pechala mentres os seus programas tardan en rematar ou se bloquean, e coma outro proceso, que pecha sesións e sae. Desde o mantemento M3, comproban tamén o que pasa antes de que o escritor arranque o programa: o que se escribe, o tamaño e a prioridade de mentres tanto, os programas que non arrancan e as sesións que se pechan en canto se abren; e o ConPTY que está ao lado do executábel, e os erros do empaquetado. Desde a subfase 3.1, comproban tamén que o ConPTY empaquetado lle pasa a meiga sen cambios as secuencias do título dun programa, e o reinicio da pantalla, cun axudante novo ([ADR 0029](../adr/0029-o-titulo-da-tab-e-os-titulos-gardados.md)). E, desde a 4.1, que lle pasa tamén sen cambios o que di a shell de si mesma, o seu cartafol e as marcas arredor do seu *prompt* e das súas ordes, con outro axudante ([ADR 0032](../adr/0032-o-escaner-osc.md)).

```rust
fn bundled() -> Conpty {
    let exe = std::env::current_exe().unwrap();
    let folder = exe
        .ancestors()
        .map(|folder| folder.join("conpty"))
        .find(|folder| folder.join("conpty.dll").is_file())
        .expect("the ConPTY of meiga is not in the target folder: run tools\\fetch-conpty.ps1");
    Conpty::bundled(&folder).unwrap()
}
```

- `bundled` busca o ConPTY empaquetado nos cartafoles por riba do programa da proba, que corre en `target\debug\deps\`, e atópao en `target\conpty\`, onde o deixa [`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1). `ancestors` dá o cartafol do programa e todos os de enriba. Se non o atopa, a proba falla con esa mensaxe.
- `Channel` é o `Output` das probas: envía cada evento por unha canle (`mpsc`) ao fío da proba, desde o M3 tamén o fallo dun programa que non arranca (`Event::Failed`), e desde a 4.5, o aviso de que o escritor arrancou o programa no seu cartafol, e non no preferido (`Event::FellBack`). Non responde ao programa: desde a subfase 1.6 recibe a entrada en `received`, pero non a usa (`_input`; o guión baixo di que non se usa, e o compilador non avisa).
- `Answering`, desde a 1.6, é coma `Channel`, pero co primeiro bloque que mostra o programa escribe unha liña coa entrada que recibe, desde o fío lector, como fai un terminal ao responder unha pregunta. `Option::take` dálle a liña a primeira vez, e deixa `None` para as seguintes. O fin e, desde o M3, o fallo pásallos á súa `Channel`.
- `Priorities`, desde a subfase 2.2, é outro `Output`: con cada bloque, envíalle á proba a prioridade do fío lector e o bloque. Explícase coas súas probas, despois da táboa.
- `Transcript` garda o que mostrou a sesión. `wait_for` espera ata que a saída contén un texto, e `wait_for_end`, ata o fin da sesión, e devolve o código de saída. Desde o M3, `wait_for_failure` espera a que a sesión diga que o programa non arrancou, e `wait_for_any_end` espera calquera dos dous fins. Desde a 4.5, garda tamén se chegou `Event::FellBack` (`fell_back`). Cada espera ten un límite de 60 s: se se superase, a proba fallaría mostrando a saída que levaba, en vez de quedar colgada. Explícanse, con `wait_for_program`, despois da táboa.
- `spawn` lanza unha sesión cunha pseudoconsola de 80 × 25 e un `Channel`, e devolve o `Pty` e o seu `Transcript`. Desde a subfase 2.5, recibe a liña de comandos e pásalla a `spawn_command` cun [`Command::new`](#command), no cartafol e co contorno do programa da proba, coma antes; e `spawn_command` lanza calquera `Command`. Desde o M2, `spawn_helper` lanza con el os programas axudantes (máis abaixo). Desde a 4.5, os `Command` que as probas escriben enteiros levan `preferred: None`, sen cartafol preferido, e os `Transcript`, `fell_back: false`.
- O arquivo empeza por `#![allow(clippy::unwrap_used, clippy::expect_used)]`: [`clippy.toml`](workspace.md#clippytoml) permite `unwrap` e `expect` nas funcións de proba, pero non nas auxiliares, como `bundled`.
- **As importacións.** Desde a subfase 2.2, o arquivo importa tamén `Priority`, de `meiga_win::conpty`, e catro nomes de `windows_sys::Win32::System::Threading`, cos que `Priorities` le a prioridade do fío lector: `GetCurrentThread`, `GetThreadPriority`, `THREAD_PRIORITY_BELOW_NORMAL` e `THREAD_PRIORITY_NORMAL`. `windows-sys` é unha dependencia do propio crate, e as probas de integración poden usar as dependencias do seu paquete, tamén as normais; a *feature* que trae eses nomes, `Win32_System_Threading`, xa estaba activada ([`Cargo.toml`](#cratesmeiga-wincargotoml)). Desde a 2.5, importa ademais `Command`, de `meiga_win::conpty`; o módulo `meiga_win::profiles`, para o cartafol do sistema e o contorno da proba do cartafol; e `std::io`, para ler o código dun erro de Windows. Desde o M2, para os axudantes e o *job* dunha proba, importa tamén os módulos `env`, `mem`, `ptr` e `process` de `std`, este último con `Child` e `Stdio`; `BufRead`, `BufReader` e `Write`, de `std::io`; `AsRawHandle`, `FromRawHandle` e `OwnedHandle`; e `CommandExt`, que dá `raw_arg`. Os `Command` de `std` escríbense `process::Command`, porque `Command` xa é o de `meiga_win::conpty`. E de `windows-sys`, `TRUE`, `SetConsoleCtrlHandler` e `CTRL_CLOSE_EVENT`, as funcións, as estruturas e as constantes dos *jobs* que usa `Job`, e `BOOL`, o tipo que devolve un *handler*. As súas *features* xa estaban activadas. Desde o M3, importa ademais `fs`, `Path` e `PathBuf`, de `std`, para os arquivos dun ConPTY empaquetado que non vale; o propio módulo `conpty` (`self`), para `conpty::spawn`, e `Error`, de `meiga_win`, o que recibe `failed`; e de `windows-sys`, `OpenProcess`, `PROCESS_QUERY_LIMITED_INFORMATION`, `QueryFullProcessImageNameW` e `PROCESS_NAME_WIN32`, cos que `image_name` le o nome do programa dun proceso. Desde a 3.1, o `use` de `windows_sys::Win32::System::Console` ocupa varias liñas: xunto a `CTRL_CLOSE_EVENT` e `SetConsoleCtrlHandler`, trae `GetStdHandle` e `STD_OUTPUT_HANDLE`, a saída do proceso; `GetConsoleMode` e `SetConsoleMode`, que len e cambian o modo dunha consola; e dous bits dese modo, `ENABLE_PROCESSED_OUTPUT` e `ENABLE_VIRTUAL_TERMINAL_PROCESSING`: con eles, o axudante `titler` activa na súa consola o procesamento das secuencias de control. A súa *feature*, `Win32_System_Console`, xa estaba activada. Desde a 4.1, ese modo actívao `write_sequences`, que usan `titler` e o axudante novo, `marker`, sen ningunha importación nova.

| Proba | Que comproba |
|---|---|
| `the_bundled_conpty_runs_a_program_and_reads_what_it_shows` | `cmd /c echo ola`, no ConPTY empaquetado, mostra `ola` e un salto de liña (`\r\n`), e remata co código 0. |
| `the_conpty_of_windows_runs_a_program_and_reads_what_it_shows` | O mesmo, co ConPTY de Windows. |
| `a_program_starts_in_its_folder_with_its_environment` | Desde a subfase 2.5. `cmd` empeza no cartafol do `Command`, o do sistema, e co seu contorno: o do programa da proba cunha variábel máis, `MEIGA_CHECK`, e unha menos, `COMPUTERNAME`. Escribe o seu cartafol actual e as dúas variábeis, a que non ten tal cal, e remata co código 0. |
| `a_program_does_not_start_in_a_folder_that_is_not_there` | Desde a 2.5. Cun cartafol que non existe, o programa non arranca, co erro 267 de Windows, `ERROR_DIRECTORY`. Desde o M3, `spawn` volta no momento, e o erro, co nome de `CreateProcessW`, chega a `failed`; a sesión non ten número de programa, e o que se lle escribe e o seu tamaño non fan nada. Ata a 2.10, `spawn` devolvía o erro. |
| `a_program_starts_in_its_preferred_folder_if_it_is_there_and_otherwise_in_its_own` | Desde a subfase 4.5. `cmd /d /c cd` arranca no cartafol preferido, o de Windows, que está alí, e non no do `Command`, o do sistema. Cun preferido que non está, arranca no do `Command`, sen `fell_back`, e, desde `1a7d5a5`, tamén cun que está, pero cunha ruta de máis de `MAX_PATH` caracteres, que `CreateProcessW` non toma. E, se tampouco está o do `Command`, falla co erro 267, `ERROR_DIRECTORY`, e o `Output` recibe antes `fell_back`. |
| `a_program_that_is_not_there_does_not_start` | Desde o M3. Un programa que non existe non arranca: a sesión remata con `failed`, co erro 2, `ERROR_FILE_NOT_FOUND`, e sen número de programa. |
| `what_is_written_before_the_program_starts_reaches_it` | Desde o M3. O que se escribe xusto despois de `spawn`, antes de que arranque o programa, chégalle: `cmd` le a liña e móstraa dúas veces, `olaola`, e remata co código 0. |
| `the_size_given_before_the_program_starts_is_the_one_that_it_gets` | Desde o M3. O tamaño que recibe a sesión xusto despois de `spawn`, 123 × 37, é o que ve Windows PowerShell cando arranca: `size=123x37`, e o código 0. |
| `the_process_of_the_program_is_known_once_it_starts` | Desde o M3. Despois do *prompt* de `cmd /k`, e en canto o escritor apunta o programa, `process_id` dá o número dun proceso que é `cmd.exe`; e a sesión remata co código `0xC000013A` ao pechala. |
| `the_conpty_next_to_the_executable_runs_programs` | Desde o M3. `conpty::spawn`, co ConPTY que está ao lado do programa da proba, que é o de Windows, mostra o `ola` de `cmd /c echo ola` e remata co código 0. |
| `a_bundled_conpty_needs_its_two_files_and_its_functions` | Desde o M3. `Conpty::bundled` nun cartafol sen `conpty.dll`, e despois sen `OpenConsole.exe`, falla con `NotFound` e di cal falta; cunha `conpty.dll` que non é unha biblioteca, falla `LoadLibraryExW`, co erro 193, `ERROR_BAD_EXE_FORMAT`; e cunha biblioteca de Windows, `version.dll`, que non ten as funcións do ConPTY, falla `GetProcAddress`, co 127, `ERROR_PROC_NOT_FOUND`. Cada execución deixa o seu cartafol, porque a biblioteca cargada non se pode borrar ata que remata o proceso, e borra os das anteriores. |
| `the_session_tells_the_exit_code_of_the_program` | `cmd /c exit 7` remata co código 7. |
| `what_is_written_reaches_the_program` | Despois do *prompt* de `cmd /k`, escribe `set M=ola`, `echo %M%%M%` e `exit 5`, cada un cun `\r`. A saída contén `olaola`, que só pode vir de `cmd`, porque non está no que se escribe, e o código é 5. |
| `the_reader_thread_can_answer_the_program` | Desde a subfase 1.6. `cmd /d /v:on /c "set /p M=& echo !M!!M!"` le unha liña e móstraa dúas veces. `Answering` escribe `ola\r` desde o fío lector, co primeiro bloque que mostra a sesión. A saída contén `olaola`, e o código é 0: o que escribe o fío lector, dentro de `received`, chega ao programa, e escribir non o bloquea. |
| `the_program_gets_the_new_size` | Desde a subfase 1.9. Despois do *prompt* de `cmd /k`, cambia o tamaño da pseudoconsola de 80 × 25 a 123 × 37 e lanza Windows PowerShell, que mostra o tamaño da súa consola despois dunha marca: a saída ten que conter `size=123x37`. Despois, `exit 3` remata a sesión co código 3, e outro cambio de tamaño, coa sesión rematada, non fai nada nin dá erro. |
| `the_conpty_passes_the_titles_of_the_program_unchanged` | Desde a subfase 3.1. O axudante `titler`, coa súa consola en modo VT, escribe as secuencias do título que segue o terminal de meiga, ou que ignora, e un reinicio da pantalla: OSC 0 rematado en BEL, OSC 2 rematado en ST, `CSI 22 t`, OSC 1, OSC 21, `CSI 23 t` e `ESC c`. Na saída do ConPTY empaquetado chegan sen cambios, na mesma orde e sen nada entre elas; o reinicio vai seguido de `ESC [ ? 1004 h ESC [ ? 9001 h`, e estes, de `titler-done`, o que escribe o axudante despois. |
| `the_conpty_passes_what_the_shell_says_unchanged` | Desde a subfase 4.1. O axudante `marker`, coa súa consola en modo VT coma `titler`, escribe o que di a shell de si mesma, que le o escáner de meiga: OSC 133 D co código 0, OSC 133 A, OSC 9;9 co cartafol entre comiñas e rematado en ST, o texto do *prompt*, OSC 133 B, OSC 133 C, OSC 7 co mesmo cartafol coma URL, rematado en ST, e OSC 133 D co código 3221225477. Na saída do ConPTY empaquetado chegan sen cambios, na mesma orde e sen nada entre elas, seguidas de `marker-done`, o que escribe o axudante despois. |
| `the_priority_given_before_the_program_starts_is_the_one_of_its_output` | Desde o M3. A prioridade baixa que recibe o lector xusto despois de `spawn`, antes de que arranque o programa, é a coa que dá todos os bloques da saída de `cmd /d /c echo priority-0`, ata a marca. |
| `the_priority_of_the_reader_changes_while_the_session_runs` | Desde a subfase 2.2. En `cmd /k`, escribe `echo priority-1`, `echo priority-2` e `echo priority-3`, e mira a prioridade coa que o fío lector dá o bloque que trae cada marca: a normal ao empezar, por debaixo do normal despois de `set_reader_priority(Priority::BelowNormal)`, e a normal outra vez despois de `set_reader_priority(Priority::Normal)`. Despois, cunha sesión que xa rematou, `cmd /c exit 4`, `set_reader_priority` devolve `Ok` sen máis. |
| `dropping_a_session_closes_it_without_waiting` | Destruír o `Pty` despois do *prompt* leva menos de 100 ms, e `cmd` remata co código `0xC000013A`: porque se pechou a súa consola, non porque o rematase meiga. |
| `a_session_dropped_while_its_program_starts_ends_too` | Destruír o `Pty` xusto despois de que arranque `cmd`, mentres este se está a conectar á consola, tamén remata a sesión: co código `0xC000013A`; `1`, se o tivo que rematar o fío escritor, que desde o M3 o remata en canto o lector o ve conectarse; ou `0xC0000142`, se a consola se pechou antes de que se conectase. Ata a 2.10, a proba destruíao xusto despois de `spawn`, que xa arrancara o programa; desde o M3, agarda antes a que o arranque o escritor (`wait_for_program`). |
| `sessions_dropped_as_soon_as_they_start_end_too` | Desde o M3. 20 fíos lanzan unha sesión cada un, á vez, e destrúena 0, 1, 2 ou 3 ms despois de `spawn`: antes de que o escritor cree a pseudoconsola, mentres a crea ou mentres arranca o programa. Todas teñen que rematar, sen código de saída, se o programa non chegou a arrancar, ou cos mesmos códigos de antes. |
| `sessions_dropped_while_the_shell_of_a_launcher_starts_end_too` | O mesmo cando o que se está a conectar é o `cmd /k` que arranca `cmd /c`. Como ese momento é moi curto, 20 fíos lanzan unha sesión cada un e destrúena 10, 12, 14… ata 48 ms despois de que arranque o seu programa (desde o M3, `wait_for_program`; ata a 2.10, de `spawn`). Todas teñen que rematar, cos mesmos códigos. Rematando só o programa da sesión, como facía a primeira versión, algunhas quedan bloqueadas, e a proba falla aos 60 s. |
| `a_session_whose_programs_keep_ending_is_not_ended_by_the_writer` | Desde o M2. Unha sesión co axudante `slow`, que arranca outros dous na súa consola: os tres tardan 4 s en atender `CTRL_CLOSE_EVENT`, e Windows pídello dun en dun, así que a sesión tarda uns 12 s en rematar, máis ca os 10 s que agarda o fío escritor por un programa, pero remata un cada 4 s. Destruír o `Pty` remata a sesión polo menos 11 s despois, co código `0xC000013A`, o dunha consola pechada: non a rematou o fío escritor. |
| `the_sessions_that_were_closed_end_before_the_process_exits` | Desde o M2. O axudante `exiter`, outro proceso, nun *job* da proba, desde o M3 pecha primeiro dúas sesións que aínda se están a abrir, agarda por elas con `wait_for_closed_sessions` e comproba que o programa da que arrancara xa rematou; despois abre dúas sesións, unha que se bloquea ao pecharse e un `cmd /k`, péchaas, agarda por elas, di canto agardou e sae co código 0. No *job* xa non queda ningún programa, e agardou entre 10 e 17 s: a sesión bloqueada remata 10 s despois do seu último programa, e non aos 20 s, coma ata a 2.8. |

Desde o M3, unha sesión remata de dous xeitos, e as esperas das probas sábeno:

```rust
enum Event {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
    FellBack,
}

/// How a session ended.
#[derive(Debug)]
enum End {
    /// The program ended, with this exit code, if there is one.
    Ended(Option<u32>),
    /// The program could not start.
    Failed(Error),
}

/// What a session has shown.
struct Transcript {
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The writer started the program in its folder, because it could not
    /// start it in the preferred one, and it could not start there either.
    fell_back: bool,
}

impl Transcript {
    /// Waits for the next event and keeps its output. Returns how the
    /// session ended, when it ends.
    fn next(&mut self, deadline: Instant) -> Option<End> {
        let timeout = deadline.saturating_duration_since(Instant::now());
        match self.events.recv_timeout(timeout) {
            Ok(Event::Received(bytes)) => {
                self.output.extend(bytes);
                None
            }
            Ok(Event::FellBack) => {
                self.fell_back = true;
                None
            }
            Ok(Event::Ended(exit_code)) => Some(End::Ended(exit_code)),
            Ok(Event::Failed(error)) => Some(End::Failed(error)),
            Err(error) => panic!("{error} after {TIMEOUT:?}; it showed {:?}", self.text()),
        }
    }

    /// Waits until the output contains `text`.
    fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + TIMEOUT;
        while !self.text().contains(text) {
            if let Some(end) = self.next(deadline) {
                panic!(
                    "it ended ({end:?}) before showing {text:?}: {:?}",
                    self.text()
                );
            }
        }
    }

    /// Waits until the session ends.
    fn wait_for_any_end(&mut self) -> End {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(end) = self.next(deadline) {
                return end;
            }
        }
    }

    /// Waits until the session ends, and returns the exit code of the
    /// program.
    fn wait_for_end(&mut self) -> Option<u32> {
        match self.wait_for_any_end() {
            End::Ended(exit_code) => exit_code,
            End::Failed(error) => panic!("the program could not start: {error}"),
        }
    }

    /// Waits until the session tells that its program could not start, and
    /// returns why.
    fn wait_for_failure(&mut self) -> Error {
        match self.wait_for_any_end() {
            End::Failed(error) => error,
            End::Ended(exit_code) => panic!(
                "the program started and ended ({exit_code:?}): {:?}",
                self.text()
            ),
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.output).into_owned()
    }
}

/// Waits until the writer of the session of `pty` has started its program,
/// without sleeping, so that the test can close the session right after.
fn wait_for_program(pty: &Pty) {
    let deadline = Instant::now() + TIMEOUT;
    while pty.process_id().is_none() {
        assert!(Instant::now() < deadline, "the program did not start");
        thread::yield_now();
    }
}
```

- **`Event::Failed`** é o evento novo de `Channel`, co erro de `failed`; e **`End`**, como rematou unha sesión: co código de saída do programa, se o hai (`Ended`), ou co erro, se o programa non arrancou (`Failed`). Deriva `Debug`, para mostralo nas mensaxes dos *panics*.
- **`Event::FellBack`**, desde a subfase 4.5, é o evento de [`fell_back`](#output): o escritor arrancou o programa no cartafol do `Command`, porque non puido arrancalo no preferido, e tampouco puido arrancalo alí. `Channel` envíao, e `next` apúntao no campo novo de `Transcript`, **`fell_back`**, coma di o seu comentario, e segue agardando: non é un fin, e o fallo chega despois. `Answering` e `Priorities` non o envían: usan o corpo por defecto, que non fai nada, e as súas sesións non teñen cartafol preferido.
- **`next`** devolve un `End` cando a sesión remata, e `None` con cada bloque, que garda; ata a 2.10 devolvía `Option<Option<u32>>`, o código de saída cando remataba. `wait_for` mostra no seu *panic* como rematou a sesión, se remata antes de mostrar o texto.
- **`wait_for_any_end`** agarda calquera fin, e devólveo: é o que facía `wait_for_end` ata a 2.10. **`wait_for_end`** usa agora `wait_for_any_end`, e fai un *panic* co erro se o programa non arrancou: as probas de antes seguen igual. E **`wait_for_failure`**, o contrario, devolve o erro, e fai un *panic* se o programa arrancou.
- **`wait_for_program`** agarda a que o escritor arranque o programa dunha sesión, ata que `process_id` dá un número, sen durmir: `thread::yield_now` só lle deixa o procesador a outro fío que estea listo, e a proba ve o programa en canto arranca. Coma di o seu comentario, así a proba pode pechar a sesión xusto despois, mentres o programa aínda se conecta á consola: é o momento que buscan as probas que pechan sesións que arrancan, e que ata a 2.10 era xusto despois de `spawn`. Tamén ten o límite de 60 s.

As dúas probas do cartafol e do contorno, desde a subfase 2.5:

```rust
#[test]
fn a_program_starts_in_its_folder_with_its_environment() {
    // A short folder, which a line of the terminal holds.
    let folder = profiles::system_folder().unwrap();
    let mut environment = profiles::environment();
    environment.set("MEIGA_CHECK", "ola meiga");
    environment.remove("COMPUTERNAME");
    let block = environment.block();
    let command = Command {
        line: "cmd /d /c \"cd & echo [%MEIGA_CHECK%] [%COMPUTERNAME%]\"",
        folder: Some(&folder),
        preferred: None,
        environment: Some(&block),
    };
    let (_pty, mut transcript) = spawn_command(&bundled(), &command);
    assert_eq!(transcript.wait_for_end(), Some(0));
    let text = transcript.text();
    // cmd writes the folder as the disk has it: C:\Windows\System32 for
    // C:\WINDOWS\system32.
    let line = format!("{folder}\r\n").to_lowercase();
    assert!(text.to_lowercase().contains(&line), "{text:?}");
    // cmd leaves a variable that is not there as it is.
    assert!(text.contains("[ola meiga] [%COMPUTERNAME%]"), "{text:?}");
}

#[test]
fn a_program_does_not_start_in_a_folder_that_is_not_there() {
    let command = Command {
        folder: Some(r"C:\meiga\no such folder"),
        ..Command::new("cmd /c exit")
    };
    // The session starts at once, and its writer tells, through the reader,
    // why the program did not start.
    let (pty, mut transcript) = spawn_command(&bundled(), &command);
    let error = transcript.wait_for_failure();
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(NOT_A_FOLDER),
        "{error}"
    );
    assert!(
        error.to_string().starts_with("CreateProcessW failed: "),
        "{error}"
    );
    assert_eq!(pty.process_id(), None);
    // What is written to it, and its size, do nothing.
    pty.write(b"ola\r");
    pty.resize(GridSize::new(100, 30)).unwrap();
}
```

- **O cartafol.** A primeira lanza `cmd` no cartafol do sistema, que dá [`system_folder`](#system_folder): un cartafol que existe en calquera Windows e que, coma di o comentario, é curto, e cabe nunha liña do terminal de 80 columnas sen partirse. `cd`, sen argumentos, escribe o cartafol actual de `cmd`, que ten que ser ese. Pero `cmd` escríbeo coma o garda o disco, `C:\Windows\System32`, e `GetSystemDirectoryW` pode dalo con outras maiúsculas, `C:\WINDOWS\system32`: a proba compara os dous en minúsculas, co salto de liña do final, para que sexa a liña enteira.
- **O contorno.** O bloque é o do programa da proba, que dá [`environment`](#environment), cunha variábel máis, `MEIGA_CHECK`, e unha menos, `COMPUTERNAME`, que está en calquera Windows; `block()` faino coma o espera `CreateProcessW`, ordenado e cos dous nulos do final ([Código › meiga-core › `environment.rs`](meiga-core.md#cratesmeiga-coresrcenvironmentrs)). `echo` escribe as dúas variábeis entre corchetes: `cmd` substitúe `%MEIGA_CHECK%` polo seu valor, e deixa tal cal `%COMPUTERNAME%`, que xa non existe, coma di o último comentario. Así, `[ola meiga] [%COMPUTERNAME%]` só pode saír se o programa recibiu o bloque, e non o contorno do programa da proba, que ten `COMPUTERNAME` e non `MEIGA_CHECK`.
- **A liña de comandos.** `/d` desactiva os comandos `AutoRun` do rexistro, coma na proba do fío lector, máis abaixo; `/c` executa o resto e remata; e `&` encadea o `cd` e o `echo`. As comiñas que van dentro da liña escríbense `\"` no texto de Rust.
- **Un cartafol que non existe.** A segunda lanza `cmd /c exit` en `C:\meiga\no such folder`. O `Command` nomea só o cartafol, e `..Command::new(…)` completa o resto: a liña de comandos e, sen bloque, o contorno do programa da proba. Desde o M3, coma di o seu comentario, a sesión empeza no momento, e o escritor di, a través do lector, por que non arrancou o programa: `wait_for_failure` agarda ese erro, que ten que deixar ver o de Windows ([`os_error`](#cratesmeiga-winsrcerrorrs)), o 267, `ERROR_DIRECTORY` (`NOT_A_FOLDER`), «The directory name is invalid», e levar o nome de `CreateProcessW`. `and_then(io::Error::raw_os_error)` dá o número do código, se o hai. A sesión non ten número de programa, e o que se lle escribe e o seu tamaño non fan nada, coma di o último comentario: `write` non garda nada, e `resize` volta con `Ok`, porque o escritor xa marcou `finished` antes de pechar a pseudoconsola, e polo tanto antes de que o lector chamase a `failed`. Ata a 2.10, `spawn` tiña que fallar, e un `let … else` facía fallar a proba se lanzaba o programa; ninguén escoitaba a canle, porque cando `spawn` falla nunca chama ao `Output`.

Desde a subfase 4.5, unha terceira proba do cartafol, co preferido ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 1):

```rust
#[test]
fn a_program_starts_in_its_preferred_folder_if_it_is_there_and_otherwise_in_its_own() {
    // Short folders, which a line of the terminal holds: cmd writes them as
    // the disk has them, so they are compared in lower case.
    let system = profiles::system_folder().unwrap();
    let windows = Path::new(&system)
        .parent()
        .and_then(Path::to_str)
        .unwrap()
        .to_owned();
    let started_in = |preferred: &str, folder: Option<&str>| {
        let command = Command {
            folder,
            preferred: Some(preferred),
            ..Command::new("cmd /d /c cd")
        };
        let (_pty, mut transcript) = spawn_command(&bundled(), &command);
        let end = transcript.wait_for_any_end();
        (end, transcript.text().to_lowercase(), transcript.fell_back)
    };
    let (end, text, fell_back) = started_in(&windows, Some(&system));
    assert!(matches!(end, End::Ended(Some(0))), "{end:?}");
    assert!(
        text.contains(&format!("{windows}\r\n").to_lowercase()),
        "{text:?}"
    );
    assert!(!fell_back);
    // Not there: in its own, without telling it.
    let (end, text, fell_back) = started_in(r"C:\meiga\no such folder", Some(&system));
    assert!(matches!(end, End::Ended(Some(0))), "{end:?}");
    assert!(
        text.contains(&format!("{system}\r\n").to_lowercase()),
        "{text:?}"
    );
    assert!(!fell_back);
    // There, but longer than MAX_PATH, which CreateProcessW does not take for
    // the folder of a program: in its own too, without telling it.
    let top = std::env::temp_dir().join(format!("meiga-long-{}", std::process::id()));
    let long = top
        .join("a".repeat(100))
        .join("b".repeat(100))
        .join("c".repeat(100));
    std::fs::create_dir_all(&long).unwrap();
    let (end, text, fell_back) = started_in(long.to_str().unwrap(), Some(&system));
    let _ = std::fs::remove_dir_all(&top);
    assert!(matches!(end, End::Ended(Some(0))), "{end:?}");
    assert!(
        text.contains(&format!("{system}\r\n").to_lowercase()),
        "{text:?}"
    );
    assert!(!fell_back);
    // Nor its own: the output learns it first, and then why.
    let (end, _, fell_back) = started_in(r"C:\meiga\no such folder", Some(r"C:\meiga\nor this"));
    let End::Failed(error) = end else {
        panic!("the program started: {end:?}");
    };
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(NOT_A_FOLDER),
        "{error}"
    );
    assert!(fell_back);
}
```

- **Os cartafoles.** Coma di o seu comentario, son curtos, e caben nunha liña do terminal: o do sistema, `system`, e o que o contén, `windows`, o pai que dá `Path::parent`. `cmd` escríbeos coma os garda o disco, e a proba compáraos en minúsculas, coma a primeira.
- **`started_in`** lanza `cmd /d /c cd`, que escribe o seu cartafol e remata, co cartafol preferido e co do `Command` que recibe, e devolve como rematou a sesión, o que mostrou, en minúsculas, e se o escritor dixo `fell_back`. O resto do `Command` complétao `..Command::new(…)`.
- **Catro casos.** Co preferido, o de Windows, que está alí, `cmd` arranca nel, e non no do `Command`, o do sistema, e remata co código 0, sen `fell_back`. Cun preferido que non está, coma di o comentario, arranca no seu, o do sistema, sen dicilo: o `Output` non sabe nada. Desde `1a7d5a5`, igual cun preferido que está, pero cunha ruta de máis de `MAX_PATH` caracteres, 260, coma di o seu comentario: tres cartafoles de 100 letras, dentro dun da proba no cartafol temporal, co número do proceso no nome (`std::process::id`), para que dúas probas á vez non se pisen. `create_dir_all` créaos, porque a biblioteca estándar lle dá a Windows as rutas longas coa forma `\\?\`; pero `CreateProcessW` non arranca un programa nun cartafol así, e o escritor arráncao no do `Command`. `remove_dir_all` bórraos xusto despois, antes de comprobar nada: unha comprobación que falle non os deixa. E, se tampouco está o seu, a sesión falla co erro 267, `ERROR_DIRECTORY`, o mesmo que sen preferido, despois de `fell_back`: o `Output` sabe primeiro que o escritor tentou o seu cartafol, e despois por que non arrancou o programa, coma di o último comentario. É o que usa meiga para nomear no fallo o cartafol que tentou ([Código › meiga › `session.rs`](meiga.md#o-fío-lector-reader)).
- **O que falla sen el.** Unha copia de `create` que non tentase o preferido arrancaría sempre no do `Command`, e fallaría o primeiro caso; unha que non tentase despois o do `Command` fallaría o segundo e o terceiro; e unha que non avisase, o cuarto, coma unha que avisase despois do fallo: `wait_for_any_end` volta co fallo, e non le os eventos que veñen despois. Onde se tenta o cartafol non o ve a proba: que o tente o fío escritor, e non o que chama a `spawn`, vese en [`create`](#o-fío-escritor-write_input-create-send_input-close_console-e-write_all).

A liña de comandos de `the_reader_thread_can_answer_the_program` fai todo nun só `cmd`, sen esperar polo *prompt*:

- `/d` desactiva os comandos `AutoRun` do rexistro, que se executarían antes e poderían mostrar algo ou cambiar o contorno da proba.
- `/v:on` activa a expansión retardada das variábeis: `!M!` substitúese cando se executa o `echo`, despois de `set /p`. `%M%` substituiríase ao ler a liña enteira, cando `M` aínda non existe.
- `set /p M=` le unha liña da entrada na variábel `M`, sen ningún texto antes, e `&` encadea o `echo`. A liña pode chegar antes de que `set /p` a pida: agarda na consola ata que a le.
- `olaola` só pode vir de `cmd`: a consola mostra o que se escribe, `ola`, pero non dúas veces seguidas.

En `the_program_gets_the_new_size`, Windows PowerShell mostra o ancho e o alto da súa consola, `[Console]::WindowWidth` e `WindowHeight`, despois de `size=`: é o tamaño que ve o programa, e a proba comproba que o ConPTY aplicou o de `resize`. A liña que o lanza, que a consola tamén mostra, leva `'size=' +`, e nunca `size=123x37`: só a saída o pode dar. Na primeira versión, a proba escribía `mode con`, que mostra as liñas e as columnas da consola cos seus nomes no idioma de Windows, e buscaba `123` e `37` en calquera parte; pero `mode con` mostra tamén a páxina de códigos, que nos Windows en inglés de Estados Unidos é a 437: alí, o `37` estaría sempre, aínda que o alto fose outro. Atopouno a revisión da documentación. Unha copia de `meiga-win` que lle dá ao ConPTY unha fila menos pasaba aquela proba nun Windows coa páxina de códigos 437, e falla a nova, coma outra que non lle cambia o tamaño.

A proba dos títulos, desde a subfase 3.1 ([ADR 0029](../adr/0029-o-titulo-da-tab-e-os-titulos-gardados.md)):

```rust
/// What [`titler`] writes: the sequences of the title that the terminal of
/// meiga follows, or ignores, and a reset (ADR 0029).
const TITLES: &str =
    "\x1b]0;un\x07\x1b]2;dous\x1b\\\x1b[22t\x1b]1;icona\x07\x1b]21;dec\x1b\\\x1b[23t\x1bc";

#[test]
fn the_conpty_passes_the_titles_of_the_program_unchanged() {
    let (_pty, mut transcript) = spawn_helper(&bundled(), "titler");
    transcript.wait_for("titler-done");
    let text = transcript.text();
    // Whole, in order, and with nothing in between: a title that ConPTY gave
    // by itself would change the one of the tab. After the reset, ConPTY
    // turns on again the modes that it needs, without a title.
    let expected = format!("{TITLES}\x1b[?1004h\x1b[?9001htitler-done");
    assert!(text.contains(&expected), "{expected:?} is not in {text:?}");
}
```

- **`TITLES`** é o que escribe o axudante `titler` (máis abaixo), coma di o seu comentario: as secuencias do título que segue o terminal de meiga, ou que ignora, e un reinicio. Un título con OSC 0, `un`, rematado en BEL (`\x07`); outro con OSC 2, `dous`, rematado en ST, `ESC \` (`\x1b\\` no texto de Rust); `CSI 22 t`, que garda o título; OSC 1, o título da icona, `icona`, e OSC 21 (DECSWT), `dec`, que meiga ignora ([ADR 0029](../adr/0029-o-titulo-da-tab-e-os-titulos-gardados.md), decisión 7); `CSI 23 t`, que volta dar o título gardado; e `ESC c`, o reinicio da pantalla. O ConPTY procésaas co seu analizador, para o título da súa consola, e despois pásalle ao terminal o texto que escribiu o programa ([Tecnoloxías › Os títulos da tab](../tecnoloxias.md#65-os-títulos-da-tab)).
- **A proba** lanza `titler` nunha sesión do ConPTY empaquetado (`spawn_helper`) e agarda a que escriba `titler-done`, que vai despois das secuencias. Despois busca na saída, coma texto (`Transcript::text`), o bloque enteiro que ten que chegar: `TITLES` tal cal, os dous modos que engade o ConPTY despois do reinicio, e `titler-done`, todo seguido. Coma di o comentario, enteiro, na súa orde e sen nada entre medias: un título que o ConPTY dese pola súa conta cambiaría o da tab. Se non o atopa, a mensaxe mostra o que esperaba e toda a saída. `format!` fai o texto esperado, con `TITLES` dentro (`{TITLES}`).
- **Despois do reinicio**, coma di tamén o comentario, o ConPTY volta activar os modos que necesita, sen título: os avisos do foco (`ESC [ ? 1004 h`) e o win32-input-mode (`ESC [ ? 9001 h`). Detrás deles ten que vir `titler-done`, que o programa escribe despois das secuencias. O que chegue despois de `titler-done` non o mira.
- **Na primeira versión,** a proba buscaba cada secuencia pola súa orde, desde onde acababa a anterior, e aceptaba outra cousa entre elas: un ConPTY que dese un título seu, coma fai a consola de Windows, pasaríaa. Atopouno a revisión do código.
- **Por que.** O terminal de meiga segue o que lle chega do ConPTY, e as decisións do ADR 0029 só chegan á tab se o ConPTY lle pasa o que escribiu o programa, e nada máis: se tragase `CSI 22 t`, a tab non gardaría o título, e se dese un título seu, despois de `ESC c` ou entre as secuencias, a tab cambiaría de título. A proba compróbao só co ConPTY empaquetado, o que vai con meiga. Unha vez, a saída foi `ESC [ 1 t ESC [ c ESC [ ? 1004 h ESC [ ? 9001 h`, o que escribe o ConPTY ao empezar; as liñas do *runner* das probas; as sete secuencias, sen cambios, co reinicio seguido dos dous modos; e `titler-done`.

A proba do que di a shell, desde a subfase 4.1 ([ADR 0032](../adr/0032-o-escaner-osc.md)):

```rust
/// What [`marker`] writes: what a shell says about itself, its folder and
/// the marks around its prompt and its commands, which the scanner of meiga
/// reads (ADR 0032).
const SHELL: &str = concat!(
    "\x1b]133;D;0\x07\x1b]133;A\x07\x1b]9;9;\"C:\\x y\"\x1b\\PS C:\\x y> \x1b]133;B\x07",
    "\x1b]133;C\x07\x1b]7;file://ana-pc/C:/x%20y\x1b\\\x1b]133;D;3221225477\x07",
);

#[test]
fn the_conpty_passes_what_the_shell_says_unchanged() {
    let (_pty, mut transcript) = spawn_helper(&bundled(), "marker");
    transcript.wait_for("marker-done");
    let text = transcript.text();
    // Whole, in order, and with nothing in between.
    let expected = format!("{SHELL}marker-done");
    assert!(text.contains(&expected), "{expected:?} is not in {text:?}");
}
```

- **`SHELL`** é o que escribe o axudante `marker` (máis abaixo), coma di o seu comentario: o que di unha shell de si mesma, o seu cartafol e as marcas arredor do seu *prompt* e das súas ordes, que le o escáner de meiga ([Código › meiga-core › `scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)). Na súa orde: OSC 133 D, a orde anterior rematou, co código 0; OSC 133 A, empeza o *prompt*; OSC 9;9, o cartafol coma ruta de Windows, `C:\x y`, entre comiñas e rematado en ST, `ESC \`; o texto do *prompt*, `PS C:\x y> `; OSC 133 B, remata o *prompt*; OSC 133 C, a orde corre; OSC 7, o mesmo cartafol coma URL, `file://ana-pc/C:/x%20y`, tamén rematado en ST; e OSC 133 D, a orde rematou, co código 3221225477. As marcas de 133 rematan en BEL (`\x07`) ([Tecnoloxías › O cartafol e o prompt que di a shell](../tecnoloxias.md#68-o-cartafol-e-o-prompt-que-di-a-shell)).
- **Os casos que trata o escáner** ([ADR 0032](../adr/0032-o-escaner-osc.md), decisión 4) van no texto: unha ruta cun espazo e con comiñas arredor, que o escáner le sen elas; unha URL co nome dun equipo, `ana-pc`, e o espazo coma `%20`, que descodifica; e un código de saída maior ca o máis grande dun `i32`, coma os que dá Windows: 3221225477 é `0xC0000005`, unha violación de acceso, que o escáner garda coma o `i32` −1073741819. O ConPTY ten que pasalos tal cal.
- **`concat!`** xunta as dúas liñas nun só texto ao compilar: así cada liña do código é máis curta. No texto de Rust, as comiñas da ruta van coma `\"`, e cada `\`, coma `\\`: `\x1b\\` é ESC e `\`, o ST.
- **A proba** é coma a dos títulos: lanza `marker` nunha sesión do ConPTY empaquetado (`spawn_helper`), agarda a que escriba `marker-done`, que vai despois das secuencias, e busca na saída, coma texto, o bloque enteiro que ten que chegar: `SHELL` tal cal e `marker-done`, todo seguido. Coma di o comentario, enteiro, na súa orde e sen nada entre medias. Ao contrario ca `TITLES`, `SHELL` non leva ningún reinicio, así que o ConPTY non ten nada que engadir antes de `marker-done`. Se non o atopa, a mensaxe mostra o que esperaba e toda a saída.
- **Por que.** O escáner de meiga le o que lle chega do ConPTY: se este tragase ou cambiase unha das secuencias, meiga non sabería en que cartafol está a shell, nin se está no *prompt* ou nunha orde, nin como rematou a última ([ADR 0032](../adr/0032-o-escaner-osc.md)). Coma a dos títulos, a proba compróbao só co ConPTY empaquetado, o que vai con meiga.

As probas do M3 que lanzan programas antes de que arranquen, ou que non arrancan:

```rust
#[test]
fn a_program_that_is_not_there_does_not_start() {
    let (pty, mut transcript) = spawn(&bundled(), "meiga-there-is-no-such-program-ola");
    let error = transcript.wait_for_failure();
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(FILE_NOT_FOUND),
        "{error}"
    );
    assert_eq!(pty.process_id(), None);
}

#[test]
fn what_is_written_before_the_program_starts_reaches_it() {
    // The writer creates the program after spawn returns: the line waits for
    // it, as what the user types in a tab that opens. cmd reads it and shows
    // it twice: "olaola" only comes from cmd.
    let (pty, mut transcript) = spawn(&bundled(), "cmd /d /v:on /c \"set /p M=& echo !M!!M!\"");
    pty.write(b"ola\r");
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("olaola"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_size_given_before_the_program_starts_is_the_one_that_it_gets() {
    // As when the window changes size while a tab opens.
    let (pty, mut transcript) = spawn(
        &bundled(),
        "powershell -NoProfile -Command \"'size=' + [Console]::WindowWidth + 'x' + [Console]::WindowHeight\"",
    );
    pty.resize(GridSize::new(123, 37)).unwrap();
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("size=123x37"),
        "{:?}",
        transcript.text()
    );
}

#[test]
fn the_process_of_the_program_is_known_once_it_starts() {
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    transcript.wait_for(">");
    // The program may write before the writer notes it, right after Windows
    // creates it.
    wait_for_program(&pty);
    let id = pty.process_id().expect("the program has started");
    assert_eq!(image_name(id).as_deref(), Some("cmd.exe"));
    drop(pty);
    assert_eq!(transcript.wait_for_end(), Some(CONSOLE_CLOSED));
}

#[test]
fn the_conpty_next_to_the_executable_runs_programs() {
    // This test program has no conpty.dll next to it: the writer of the first
    // session loads the ConPTY of Windows.
    let (sender, events) = mpsc::channel();
    let _pty = conpty::spawn(
        &Command::new("cmd /c echo ola"),
        GridSize::new(80, 25),
        Channel(sender),
    )
    .unwrap();
    let mut transcript = Transcript {
        events,
        output: Vec::new(),
        fell_back: false,
    };
    assert_eq!(transcript.wait_for_end(), Some(0));
    assert!(
        transcript.text().contains("ola\r\n"),
        "{:?}",
        transcript.text()
    );
}
```

- **Un programa que non existe.** `meiga-there-is-no-such-program-ola` non está en ningún dos cartafoles onde o busca Windows: `wait_for_failure` dá o erro 2, `ERROR_FILE_NOT_FOUND` (`FILE_NOT_FOUND`), e a sesión non ten número de programa.
- **Antes de que arranque o programa.** As dúas seguintes escriben e cambian o tamaño xusto despois de `spawn`, que volta antes de que o escritor cree a pseudoconsola, coma unha tab que se abre mentres se teclea ou mentres cambia o tamaño da xanela, coma din os seus comentarios. A liña de comandos da primeira é a de `the_reader_thread_can_answer_the_program`, e a da segunda, a de Windows PowerShell de `the_program_gets_the_new_size`, que mostra o tamaño ao arrancar: a pseudoconsola ten que ter xa 123 × 37. Unha copia de `conpty.rs` que perdese a entrada ou o tamaño de mentres tanto fallaría estas probas; as unitarias comproban o mesmo co escritor parado na porta ([Probas](#probas-2)).
- **O número do programa.** Despois do *prompt*, o programa xa arrancou, pero pode escribir antes de que o escritor o apunte no estado, xusto despois de que Windows o cree: por iso agarda con `wait_for_program`, coma di o seu comentario. Na primeira versión do M3 lía `process_id` xusto despois do *prompt*, e podía fallar se o escritor aínda non o apuntara: atopouse ao documentar o código. Despois, `process_id` dá un número, e `image_name`, máis abaixo, di que ese proceso é `cmd.exe`, e non outro. Pechar a sesión remata `cmd` co código dunha consola que se pecha.
- **O ConPTY que está ao lado do executábel.** A última lanza a sesión con `conpty::spawn`, a función que usa meiga: coma di o seu comentario, o programa das probas non ten `conpty.dll` ao lado, e o escritor da primeira sesión carga o ConPTY de Windows. A proba non pode ver cal cargou: comproba que a sesión funciona. Fai o seu `Transcript` ela mesma, porque `spawn_command` usa un `Conpty`.

E a proba dos erros do ConPTY empaquetado, con `image_name`:

```rust
#[test]
fn a_bundled_conpty_needs_its_two_files_and_its_functions() {
    // In the temporary folder of the target, which cargo gives integration
    // tests: a library that this process loads stays there until it exits,
    // so each run leaves its folder, and removes the ones of earlier runs.
    let temporary = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for entry in fs::read_dir(temporary).into_iter().flatten().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("conpty-files-")
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
    let folder = temporary.join(format!("conpty-files-{}", process::id()));
    fs::create_dir_all(&folder).unwrap();
    let error_of = |folder: &Path| match Conpty::bundled(folder) {
        Ok(_) => panic!("{} has a ConPTY", folder.display()),
        Err(error) => error,
    };
    // Without conpty.dll, and then without OpenConsole.exe.
    for missing in ["conpty.dll", "OpenConsole.exe"] {
        let error = error_of(&folder);
        assert_eq!(
            error.os_error().map(io::Error::kind),
            Some(io::ErrorKind::NotFound),
            "{error}"
        );
        assert!(
            error
                .to_string()
                .contains(&format!("{missing} does not exist")),
            "{error}"
        );
        fs::write(folder.join(missing), b"not a program").unwrap();
    }
    // Both are there, but conpty.dll is not a library: ERROR_BAD_EXE_FORMAT.
    let error = error_of(&folder);
    assert!(
        error.to_string().starts_with("LoadLibraryExW failed: "),
        "{error}"
    );
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(193),
        "{error}"
    );
    // A library of Windows, without the functions of ConPTY:
    // ERROR_PROC_NOT_FOUND.
    let library = PathBuf::from(profiles::system_folder().unwrap()).join("version.dll");
    fs::copy(library, folder.join("conpty.dll")).unwrap();
    let error = error_of(&folder);
    assert!(
        error.to_string().starts_with("GetProcAddress failed: "),
        "{error}"
    );
    assert_eq!(
        error.os_error().and_then(io::Error::raw_os_error),
        Some(127),
        "{error}"
    );
}

/// The file name of the program of the process `id`, if it is still there.
fn image_name(id: u32) -> Option<String> {
    // SAFETY: it asks only for the right to read the name, and does not let
    // new processes inherit the handle. It returns null if it fails.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id) };
    if handle.is_null() {
        return None;
    }
    // SAFETY: OpenProcess has just opened it, and nothing else owns it.
    let process = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut name = vec![0_u16; 32_768];
    let mut length = name.len() as u32;
    // SAFETY: the buffer has `length` characters, and the handle has the
    // right to read the name.
    let read = unsafe {
        QueryFullProcessImageNameW(
            process.as_raw_handle(),
            PROCESS_NAME_WIN32,
            name.as_mut_ptr(),
            &mut length,
        )
    };
    if read == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(name.get(..length as usize)?);
    path.rsplit('\\').next().map(str::to_lowercase)
}
```

- **Un cartafol de proba.** Coma di o comentario, vai no cartafol temporal do *target* que Cargo lles dá ás probas de integración, `CARGO_TARGET_TMPDIR`, que `env!` le ao compilar, e leva o número do proceso no nome: unha biblioteca que carga este proceso queda alí ata que sae, e non se pode borrar. Por iso, antes de crear o seu, borra os cartafoles `conpty-files-…` das execucións anteriores, que xa remataron, e `let _ =` ignora o erro dun que non se poida borrar, coma o dunha execución que aínda corre. Na primeira versión do M3 só borraba o do seu mesmo número, e os outros quedaban: atopouse ao documentar o código. **`error_of`** fai un *panic* se `Conpty::bundled` atopa un ConPTY, e devolve o seu erro se non.
- **Os dous arquivos.** No cartafol baleiro falta `conpty.dll`, o primeiro que mira `bundled`: o erro é `NotFound`, e di `conpty.dll does not exist`. Despois, a proba escribe un `conpty.dll` falso, e o que falta é `OpenConsole.exe`; e despois escríbeo tamén.
- **Unha biblioteca que non é unha biblioteca.** Cos dous arquivos, `LoadLibraryExW` non pode cargar o texto `not a program`: o erro 193, `ERROR_BAD_EXE_FORMAT`, co nome `LoadLibraryExW`.
- **Unha biblioteca sen as funcións.** Por último, copia co nome `conpty.dll` unha biblioteca do cartafol do sistema, `version.dll`: cárgase, pero non ten `ConptyCreatePseudoConsole`, e `GetProcAddress` falla co erro 127, `ERROR_PROC_NOT_FOUND`. A biblioteca queda cargada ata que sae o proceso, coma calquera do ConPTY empaquetado ([`bundled`](#conptyload-bundled-e-system)).
- **`image_name`** dá o nome do arquivo do programa dun proceso, se aínda existe, coma di o seu comentario. `OpenProcess` ábreo pedindo só o dereito de ler o seu nome (`PROCESS_QUERY_LIMITED_INFORMATION`), sen que o herden os procesos novos (`0`); e `QueryFullProcessImageNameW` dá a ruta do seu programa, coma a escribe Windows (`PROCESS_NAME_WIN32`), nun búfer de 32 768 caracteres, o máis longo que pode ser unha ruta de Windows. `length` entra co tamaño do búfer e sae co da ruta. A función colle o que vai despois da última `\` (`rsplit`), en minúsculas, para comparalo sen distinguir maiúsculas, coma os nomes dos arquivos en Windows. Os comentarios `// SAFETY:` din por que son seguras as chamadas, coma no crate.

As dúas probas da prioridade, `the_priority_given_before_the_program_starts_is_the_one_of_its_output`, desde o M3, e `the_priority_of_the_reader_changes_while_the_session_runs`, usan o seu propio `Output`, `Priorities`:

```rust
/// Sends with each block of output the priority of the reader thread, which
/// it reads on that thread, as it gives the block.
struct Priorities(Sender<(i32, Vec<u8>)>);

impl Output for Priorities {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        // SAFETY: GetCurrentThread returns a pseudo handle of this thread,
        // which GetThreadPriority can read.
        let priority = unsafe { GetThreadPriority(GetCurrentThread()) };
        let _ = self.0.send((priority, bytes.to_vec()));
    }

    fn ended(&mut self, _exit_code: Option<u32>) {}

    fn failed(&mut self, error: Error) {
        panic!("the program could not start: {error}");
    }
}

#[test]
fn the_priority_given_before_the_program_starts_is_the_one_of_its_output() {
    // The reader starts with the session, before the writer starts the
    // program: a tab that is hidden at once, as one that restarts while it
    // is hidden, gets the lower priority from its first output.
    let (sender, blocks) = mpsc::channel();
    let pty = bundled()
        .spawn(
            &Command::new("cmd /d /c echo priority-0"),
            GridSize::new(80, 25),
            Priorities(sender),
        )
        .unwrap();
    pty.set_reader_priority(Priority::BelowNormal).unwrap();
    let mut output = Vec::new();
    let mut priorities = Vec::new();
    while !String::from_utf8_lossy(&output).contains("priority-0") {
        let (priority, block) = blocks.recv_timeout(TIMEOUT).unwrap();
        priorities.push(priority);
        output.extend(block);
    }
    assert!(
        priorities
            .iter()
            .all(|&priority| priority == THREAD_PRIORITY_BELOW_NORMAL),
        "{priorities:?}"
    );
}

#[test]
fn the_priority_of_the_reader_changes_while_the_session_runs() {
    let (sender, blocks) = mpsc::channel();
    let pty = bundled()
        .spawn(
            &Command::new("cmd /k"),
            GridSize::new(80, 25),
            Priorities(sender),
        )
        .unwrap();
    // The priority of the block that brings `text`, which the program writes
    // after the line that is typed now. The words are not in the folder
    // that the prompt shows, which comes before.
    let typed = |line: &[u8], text: &str| {
        pty.write(line);
        let mut output = Vec::new();
        loop {
            let (priority, block) = blocks.recv_timeout(TIMEOUT).unwrap();
            output.extend(block);
            if String::from_utf8_lossy(&output).contains(text) {
                return priority;
            }
        }
    };
    assert_eq!(
        typed(b"echo priority-1\r", "priority-1"),
        THREAD_PRIORITY_NORMAL
    );
    pty.set_reader_priority(Priority::BelowNormal).unwrap();
    assert_eq!(
        typed(b"echo priority-2\r", "priority-2"),
        THREAD_PRIORITY_BELOW_NORMAL
    );
    pty.set_reader_priority(Priority::Normal).unwrap();
    assert_eq!(
        typed(b"echo priority-3\r", "priority-3"),
        THREAD_PRIORITY_NORMAL
    );
    drop(pty);
    // Once the session has ended, it does nothing: the reader thread, whose
    // last step tells that the session ended, is ending or has ended, and
    // SetThreadPriority does nothing on a thread that has ended.
    let (pty, mut transcript) = spawn(&bundled(), "cmd /c exit 4");
    assert_eq!(transcript.wait_for_end(), Some(4));
    pty.set_reader_priority(Priority::BelowNormal).unwrap();
}
```

- **`Priorities` le a prioridade no propio fío lector**, dentro de `received`, mentres dá o bloque. `GetCurrentThread` devolve un pseudo-*handle*: un valor especial que Windows entende sempre coma «o fío que fai a chamada», e que non hai que pechar. `GetThreadPriority` dá a prioridade dese fío, un `i32` coma os `THREAD_PRIORITY`. A proba non ten o *handle* do fío lector, que garda a sesión, e por iso a le o propio fío; ademais, así ve a prioridade coa que corre cando lle dá a saída ao seu `Output`, que é a que conta en meiga. A chamada vai nun bloque `unsafe`, co seu comentario `// SAFETY:`, coma no crate. A canle leva parellas de prioridade e bloque, e `let _ =` ignora o erro de enviar cando a proba xa non escoita. `ended` non fai nada: a proba non espera polo fin destas sesións. Desde o M3, `failed` fai un *panic*, porque nestas probas o programa ten que arrancar: o *panic* é no fío lector, e destrúe o `Priorities` coa súa canle, así que a proba, que agarda un bloque, recibe no momento un erro, e falla.
- **Antes de que arranque o programa**, desde o M3. A primeira proba baixa a prioridade xusto despois de `spawn`, coma unha tab que se oculta en canto se abre, ou que se reinicia oculta, coma di o seu comentario: o lector xa existe, aínda que o programa non. Todos os bloques que trae a saída de `cmd /d /c echo priority-0`, ata a marca, teñen que chegar coa prioridade baixa: `all` comproba que ningún chegou coa normal, e a mensaxe mostra as de todos. Ata a 2.10, o lector arrancaba ao final de `spawn`, cando o ConPTY xa podía ter escrito algo, e podía dalo antes de que a proba baixase a prioridade.
- **`typed`** é un *closure* que escribe unha liña e recibe bloques, e xunta a súa saída, ata que esta contén o texto; entón devolve a prioridade do último bloque, o que o completou. Como di o seu comentario, o texto é o que escribe o programa despois da liña que se escribe nese momento, e non está no cartafol que mostra o *prompt* de `cmd`, que chega antes. Así, o bloque que completa o texto dáo o fío lector despois do último cambio de prioridade, e non pode ser un dos que quedaron na canle de antes, coma o *prompt*, que o fío lector deu coa prioridade de antes. Cada bloque espérase como moito 60 s (`TIMEOUT`), coma nas outras probas.
- **As tres marcas** comproban as dúas prioridades e a volta á normal: `priority-1` chega coa prioridade normal, a coa que empeza o fío lector; `priority-2`, por debaixo do normal, despois de `set_reader_priority(Priority::BelowNormal)`; e `priority-3`, coa normal outra vez. A prioridade cambia mentres a sesión corre, e o fío lector corre con ela cando lle dá a saída ao seu `Output`. Na primeira versión, as marcas eran tres palabras, `uno`, `dous` e `tres`, que podían estar no cartafol da proba: se o *prompt* trouxese unha delas, a proba lería a prioridade coa que o fío lector deu o *prompt*, a de antes do cambio. Atopouno a revisión da documentación.
- **Co fío lector rematado.** Despois, a proba destrúe a sesión e lanza outra, `cmd /c exit 4`, que remata soa co código 4. Como di o seu comentario, o último paso do fío lector é dicir que a sesión rematou (`ended`), así que, cando `wait_for_end` volta, o fío está a rematar ou xa rematou; e nun fío que xa rematou, `SetThreadPriority` non fai nada. Nos dous casos, `set_reader_priority` ten que devolver `Ok` (ver [`set_reader_priority`](#a-prioridade-do-fío-lector-priority-e-set_reader_priority)). A primeira sesión pechouse destruíndo o seu `Pty`: para chamar a `set_reader_priority` cun fío lector xa rematado, fai falta un `Pty` vivo cuxa sesión rematou soa.

As probas que pechan sesións mentres arrancan, dúas delas cambiadas no M3, e a nova:

```rust
#[test]
fn a_session_dropped_while_its_program_starts_ends_too() {
    // When the pseudoconsole closes while the program is still connecting
    // to it, the program can wait for ever, and the session ends it, or it
    // can fail by itself. The session closes as soon as the writer has
    // created the program.
    let started = Instant::now();
    let (pty, mut transcript) = spawn(&bundled(), "cmd /k");
    wait_for_program(&pty);
    drop(pty);
    let exit_code = transcript.wait_for_end();
    assert!(
        matches!(exit_code, Some(CONSOLE_CLOSED | KILLED | NOT_CONNECTED)),
        "{exit_code:?} after {:?}",
        started.elapsed()
    );
}

#[test]
fn sessions_dropped_as_soon_as_they_start_end_too() {
    // Closed before the writer creates the pseudoconsole, while it creates it,
    // or while the program starts: the session ends in each case, without a
    // program, or with the program that started and ended. As many tabs that
    // open and close at once, the sessions start at the same time.
    let conpty = bundled();
    let sessions: Vec<_> = (0..20_u64)
        .map(|index| {
            let conpty = conpty.clone();
            thread::spawn(move || {
                let (pty, mut transcript) = spawn(&conpty, "cmd /k");
                thread::sleep(Duration::from_millis(index % 4));
                drop(pty);
                transcript.wait_for_any_end()
            })
        })
        .collect();
    for session in sessions {
        let end = session.join().unwrap();
        assert!(
            matches!(
                end,
                End::Ended(None | Some(CONSOLE_CLOSED | KILLED | NOT_CONNECTED))
            ),
            "{end:?}"
        );
    }
}

#[test]
fn sessions_dropped_while_the_shell_of_a_launcher_starts_end_too() {
    // The same can happen to a program that the program of the session has
    // just started, here the cmd /k of cmd /c: the session has to end it
    // too. The moment is narrow, so many sessions close, each at a different
    // moment after its program starts. One that gets stuck ends after some
    // seconds.
    let conpty = bundled();
    let sessions: Vec<_> = (0..20)
        .map(|index| {
            let conpty = conpty.clone();
            thread::spawn(move || {
                let started = Instant::now();
                let (pty, mut transcript) = spawn(&conpty, "cmd /c cmd /k");
                wait_for_program(&pty);
                thread::sleep(Duration::from_millis(10 + 2 * index));
                drop(pty);
                (transcript.wait_for_end(), started.elapsed())
            })
        })
        .collect();
    for session in sessions {
        let (exit_code, elapsed) = session.join().unwrap();
        assert!(
            matches!(exit_code, Some(CONSOLE_CLOSED | KILLED | NOT_CONNECTED)),
            "{exit_code:?} after {elapsed:?}"
        );
    }
}
```

- **Despois de que arranque o programa.** Desde o M3, `spawn` volta antes de que o escritor arranque o programa, e pechar a sesión xusto despois xa non a pecha mentres o programa se conecta á consola, senón antes de que arranque. Por iso as dúas probas que buscan ese momento agardan antes con `wait_for_program`, coma din os seus comentarios: a primeira pecha a sesión en canto arranca o programa, e a segunda, de 10 a 48 ms despois. Os códigos que aceptan son os de antes: `0xC000013A` (`CONSOLE_CLOSED`), `1` (`KILLED`) e `0xC0000142` (`NOT_CONNECTED`).
- **En canto se abren.** A proba nova pecha as sesións antes: cando o escritor aínda non creou a pseudoconsola, cando a está a crear ou cando arranca o programa, coma di o seu comentario. 20 fíos, coma moitas tabs que se abren e se pechan á vez, lanzan cada un unha sesión e destrúena 0, 1, 2 ou 3 ms despois (`index % 4`, un `u64`, o tipo que recibe `Duration::from_millis`). Cada fío agarda calquera fin (`wait_for_any_end`) e devólvello á proba, que comproba que todas remataron: sen programa nin código de saída (`End::Ended(None)`), ou co programa, que arrancou e rematou cos códigos de antes. Un fallo, `End::Failed`, faría fallar a proba; e unha sesión que non rematase, tamén, aos 60 s.

As dúas probas do peche das sesións, desde o M2 ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)):

```rust
#[test]
fn a_session_whose_programs_keep_ending_is_not_ended_by_the_writer() {
    // Windows asks the three programs to end one at a time, and each takes
    // 4 s: the session takes 12 s to end, longer than the 10 s that the
    // writer waits for a program to end, but one ends every 4 s.
    let (pty, mut transcript) = spawn_helper(&bundled(), "slow");
    for index in 0..3 {
        transcript.wait_for(&format!("slow-ready-{index}"));
    }
    let closing = Instant::now();
    drop(pty);
    let exit_code = transcript.wait_for_end();
    let elapsed = closing.elapsed();
    // The writer did not end it: its console did, as it asked.
    assert_eq!(exit_code, Some(CONSOLE_CLOSED), "after {elapsed:?}");
    assert!(elapsed >= Duration::from_secs(11), "{elapsed:?}");
}

#[test]
fn the_sessions_that_were_closed_end_before_the_process_exits() {
    // Another process closes two sessions that are starting, waits for them,
    // and checks that the program of the one that had started has ended;
    // then it closes a session that gets stuck and another one, waits for
    // them, and exits. The job of the test counts its programs, and those of
    // its sessions, which are in it too: it ends the ones left only when it
    // is dropped, after the test has counted them.
    let job = Job::new();
    let mut exiter = process::Command::new(env::current_exe().unwrap())
        .args(HELPER_ARGUMENTS)
        .env(HELPER, "exiter")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    job.add(&exiter);
    writeln!(exiter.stdin.take().unwrap(), "go").unwrap();
    let lines = lines_of(BufReader::new(exiter.stdout.take().unwrap()));
    let deadline = Instant::now() + TIMEOUT;
    let mut output = Vec::new();
    let waited = loop {
        let line = lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|error| panic!("{error}; the helper wrote {output:?}"));
        // The test runner writes the name of the test before it, on the same
        // line.
        if let Some(ms) = line
            .rsplit_once("waited ")
            .and_then(|(_, line)| line.strip_suffix(" ms"))
        {
            break Duration::from_millis(ms.parse().unwrap());
        }
        output.push(line);
    };
    let status = loop {
        if let Some(status) = exiter.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "the helper did not exit");
        thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success(), "{status}");
    // Its consoles end a moment after their programs.
    let deadline = Instant::now() + Duration::from_secs(5);
    while job.running() > 0 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(job.running(), 0, "programs left after it waited {waited:?}");
    // The stuck session ended 10 s after its last program, once it started
    // the one that got stuck. The writer used to see that only when it
    // looked again, after 20 s.
    assert!(
        (Duration::from_secs(10)..Duration::from_secs(17)).contains(&waited),
        "{waited:?}"
    );
}
```

- **Unha sesión que segue rematando.** A primeira lanza nunha sesión do ConPTY empaquetado o axudante `slow` (máis abaixo), que arranca outros dous na súa consola, e agarda a que os tres escriban que están listos: `slow-ready-0`, `slow-ready-1` e `slow-ready-2`. Despois destrúe o `Pty`, e agarda polo fin da sesión. Coma di o seu comentario, Windows pídelles aos tres que rematen dun en dun, e cada un tarda 4 s: o último remata uns 12 s despois do peche, máis ca os 10 s que agarda o fío escritor por un programa, pero sempre remata un antes de que pasen. O código de saída, `0xC000013A`, di que ao primeiro axudante, o programa da sesión, rematouno a súa consola, coma lle pediu, e non o fío escritor, que daría 1 (`KILLED`). E a sesión durou polo menos 11 s: o fío escritor tivo que agardar máis de 10 s. Se os 10 s contasen desde o peche, e non desde o último programa que rematou, o fío escritor remataría a sesión aos 10 s, co código 1, e a proba fallaría. Coa espera de ata a 2.8, pasaría: aos 10 s xa remataran dous programas, e o fío escritor agardaba outros 10 s. A que non pasaría é a seguinte.
- **Un proceso que sae.** A segunda necesita un proceso que saia, e non pode ser o das probas: lanza outra vez o programa das probas (`env::current_exe`) coma o axudante `exiter`, coa súa entrada e a súa saída en tubaxes (`Stdio::piped`). Méteo nun *job* da proba (`Job`, máis abaixo), e despois dille `go`: o `exiter` agarda por iso antes de abrir ningunha sesión, coma di o seu comentario, para que o que arranque, os seus ConPTY e os programas das súas sesións, estea tamén no *job*. `take` saca a entrada do `Child`, e esta destrúese ao final da instrución, que a pecha. Coma di o comentario da proba, o `exiter` pecha dúas sesións que se están a abrir, agarda por elas e comproba que o programa da que arrancara xa rematou; despois pecha unha sesión que se bloquea e outra, agarda por elas e sae; e o *job* conta os programas do `exiter` e os das súas sesións, que tamén están nel, e só remata os que queden cando se destrúe, ao final da proba, despois de contalos.
- **O que agardou.** `lines_of` le as liñas da saída do `exiter` noutro fío, e o bucle recibe cada unha cun límite: o mesmo para todas, 60 s desde o principio (`TIMEOUT`). Cando unha remata en `waited` e un número de milisegundos, cólleo: coma di o comentario, o *runner* das probas escribe antes, na mesma liña, o nome da proba, e por iso busca o último `waited ` (`rsplit_once`) e quita ` ms` do final (`strip_suffix`). As outras liñas gárdaas, para mostralas se falla: se o `exiter` sae sen escribila, a súa saída péchase, e `recv_timeout` dá un erro no momento.
- **Que saia ben.** Despois agarda a que o `exiter` saia, mirando cada 10 ms (`try_wait`), co mesmo límite, e comproba que saíu co código 0: a súa proba, `helper`, pasou.
- **Que non deixe nada.** Coma di o comentario, as consolas rematan un momento despois dos seus programas: a proba agarda ata 5 s a que no *job* non quede ningún programa (`running`), e comproba que non queda ningún. Se o `exiter` saíse sen agardar polas súas sesións, o escritor da bloqueada morrería con el, e o seu ConPTY e o programa bloqueado quedarían no *job*.
- **Canto agardou.** Por último, entre 10 e 17 s. Coma di o comentario, a sesión bloqueada remata 10 s despois do seu último programa, o axudante `closer`, que remata medio segundo despois do peche, en canto arranca o programa que se bloquea. Ata a 2.8, o fío escritor só o vía cando voltaba mirar, aos 20 s, e a proba fallaría. Sen agardar pola sesión bloqueada, o `exiter` agardaría moito menos de 10 s. O que escribe o `exiter` é só a segunda espera, a das sesións de antes do M3: a primeira, a das que se estaban a abrir, compróbaa el mesmo.

Os programas axudantes son o mesmo programa das probas, que se lanza outra vez cunha variábel de contorno co seu papel:

```rust
/// The variable that makes this test program run one of the programs of
/// [`helper`], instead of the tests.
const HELPER: &str = "MEIGA_TEST_HELPER";

/// The arguments of the test runner that run only [`helper`], with what it
/// writes in sight.
const HELPER_ARGUMENTS: [&str; 5] = [
    "--exact",
    "helper",
    "--ignored",
    "--nocapture",
    "--test-threads=1",
];

/// The variable that tells a slow helper which one it is: the first one
/// starts the other two.
const SLOW: &str = "MEIGA_TEST_SLOW";

/// How long a slow helper takes to handle `CTRL_CLOSE_EVENT`: less than the
/// 5 s that Windows gives each program.
const SLOW_CLOSE: Duration = Duration::from_secs(4);

/// The programs that some tests run, from this same test program, with
/// [`HELPER`] set to their role. The test runner runs it only with
/// `--ignored`, and then, without [`HELPER`], it does nothing.
#[test]
#[ignore = "a program that other tests run"]
fn helper() {
    match env::var(HELPER).as_deref() {
        Ok("closer") => closer(),
        Ok("slow") => slow(),
        Ok("exiter") => exiter(),
        Ok("titler") => titler(),
        Ok("marker") => marker(),
        _ => {}
    }
}

/// Runs `role` of [`helper`] in a session.
fn spawn_helper(conpty: &Conpty, role: &str) -> (Pty, Transcript) {
    let mut environment = profiles::environment();
    environment.set(HELPER, role);
    let block = environment.block();
    let exe = env::current_exe().unwrap();
    let line = format!("\"{}\" {}", exe.display(), HELPER_ARGUMENTS.join(" "));
    let command = Command {
        line: &line,
        folder: None,
        preferred: None,
        environment: Some(&block),
    };
    spawn_command(conpty, &command)
}
```

- **`helper`** é unha proba (`#[test]`) ignorada (`#[ignore = …]`, co motivo que mostra Cargo): `cargo test` non a corre, e cóntaa á parte, `1 ignored`. Coma di o seu comentario, é a entrada dos axudantes: segundo o valor de `MEIGA_TEST_HELPER` (`HELPER`), corre `closer`, `slow`, `exiter`, desde a 3.1, `titler` ou, desde a 4.1, `marker`. Sen a variábel, ou con outro valor, non fai nada: así pasa se alguén corre as probas ignoradas, con `--ignored`. `env::var` dá un `Result<String, …>`, e `as_deref`, un `Result<&str, …>`, que o `match` compara cos textos.
- **`HELPER_ARGUMENTS`** son os argumentos do *runner* das probas que corren só `helper`: `--exact helper`, a proba que se chama exactamente `helper`, e non as que o levan no nome; `--ignored`, as ignoradas, porque `helper` o é; `--nocapture`, para que o que escribe chegue á súa saída no momento, «á vista», coma di o comentario: sen el, o *runner* gardaríao, e só o mostraría se a proba fallase; e `--test-threads=1`, un só fío para as probas.
- **`SLOW`**, `MEIGA_TEST_SLOW`, dille a cada axudante `slow` cal é: sen ela, é o primeiro, que arranca os outros dous, co `1` e co `2`. **`SLOW_CLOSE`** é o que tarda cada un en atender `CTRL_CLOSE_EVENT`, 4 s: coma di o comentario, menos dos 5 s que lle dá Windows a cada programa antes de rematalo el.
- **`spawn_helper`** lanza un axudante nunha sesión, co seu papel, e devolve o `Pty` e o `Transcript`, coma `spawn`. O contorno é o do programa das probas ([`environment`](#environment)) con `MEIGA_TEST_HELPER`, nun bloque; e a liña de comandos, o propio programa das probas (`env::current_exe`), entre comiñas, porque a súa ruta pode ter espazos, cos argumentos de `HELPER_ARGUMENTS` xuntos con espazos.

`closer` e `slow`, os axudantes que corren nunha sesión, atenden o peche da súa consola cun *handler*:

```rust
/// A program that, when its console closes, starts another one in it, as
/// the shell of a tab can start one when the tab closes, such as the git of
/// its prompt. The session gets stuck: the new program connects to the
/// console while ConPTY closes it (ADR 0011 and ADR 0026).
fn closer() {
    // SAFETY: the handler is a function, which lives as long as the
    // process.
    unsafe { SetConsoleCtrlHandler(Some(start_on_close), TRUE) };
    println!("closer-ready");
    loop {
        thread::park();
    }
}

unsafe extern "system" fn start_on_close(event: u32) -> BOOL {
    if event == CTRL_CLOSE_EVENT {
        let _ = process::Command::new("cmd")
            .raw_arg("/d /c ping -n 30 127.0.0.1 >nul")
            .spawn();
        // So that it starts before this program ends.
        thread::sleep(Duration::from_millis(500));
    }
    TRUE
}

/// A program that takes [`SLOW_CLOSE`] to handle `CTRL_CLOSE_EVENT`. The
/// first one starts two more in its console, and waits for them: they end
/// first, as Windows asks the newest programs first.
fn slow() {
    // SAFETY: as in `closer`.
    unsafe { SetConsoleCtrlHandler(Some(wait_on_close), TRUE) };
    let index = env::var(SLOW).unwrap_or_else(|_| "0".to_owned());
    let mut others = Vec::new();
    if index == "0" {
        for index in 1..=2 {
            let other = process::Command::new(env::current_exe().unwrap())
                .args(HELPER_ARGUMENTS)
                .env(SLOW, index.to_string())
                .spawn()
                .unwrap();
            others.push(other);
        }
    }
    println!("slow-ready-{index}");
    for mut other in others {
        let _ = other.wait();
    }
    loop {
        thread::park();
    }
}

unsafe extern "system" fn wait_on_close(event: u32) -> BOOL {
    if event == CTRL_CLOSE_EVENT {
        thread::sleep(SLOW_CLOSE);
    }
    TRUE
}
```

- **Os *handlers*.** `SetConsoleCtrlHandler(Some(start_on_close), TRUE)` engade unha función á lista das que chama Windows, nun fío novo do programa, cando a súa consola lle envía un evento de control: Ctrl+C, Ctrl+Break ou, cando se pecha, `CTRL_CLOSE_EVENT` ([Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows)). A función ten a firma que espera Windows, `unsafe extern "system" fn(u32) -> BOOL`, e o comentario `// SAFETY:` di por que a chamada é segura: a función vive tanto coma o proceso. Devolve `TRUE`, atendido: despois dun `CTRL_CLOSE_EVENT`, Windows remata o programa en canto volta a función, ou aos 5 s se non volta.
- **`closer`** instala `start_on_close`, escribe `closer-ready`, que agarda o `exiter`, e queda parado para sempre (`thread::park`, nun bucle, porque pode voltar sen motivo). Cando se pecha a súa consola, `start_on_close` arranca nela `cmd /d /c ping -n 30 127.0.0.1 >nul`, un `cmd` que faría `ping` 30 veces, sen mostrar nada; `raw_arg` pásalle os argumentos tal cal, sen as comiñas que engadiría `arg`, e `let _ =` ignora o erro se non o pode arrancar. Despois agarda medio segundo, para que o `cmd` arranque antes de que remate o `closer`. Ese `cmd` conéctase á consola mentres o ConPTY a pecha, e a sesión bloquéase, coma a dunha tab cuxa shell arranca un programa ao pecharse, coma o `git` do seu *prompt*: é o que di o comentario de `closer` ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md) e [ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md)). O fío escritor remata o `cmd` 10 s despois de que remate o `closer`.
- **`slow`** instala `wait_on_close`, que tarda `SLOW_CLOSE` en atender `CTRL_CLOSE_EVENT`. O primeiro, sen `MEIGA_TEST_SLOW`, arranca outros dous, co mesmo programa, os mesmos argumentos e `MEIGA_TEST_SLOW` a `1` e a `2`: herdan a súa consola, o seu *job* e o seu contorno, con `MEIGA_TEST_HELPER=slow`. Cada un escribe `slow-ready-` e o seu número, e queda parado, coma o `closer`. O primeiro, antes, agarda polos outros dous (`wait`): coma di o comentario, Windows pídelles que rematen primeiro aos programas máis novos, así que rematan antes ca el.

`titler`, desde a 3.1, o axudante da proba dos títulos, e `marker`, desde a 4.1, o da proba do que di a shell, corren nunha sesión e escriben `TITLES` e `SHELL` coa mesma función, `write_sequences`:

```rust
/// A program that writes [`TITLES`] as the programs that write control
/// sequences do: with the processing of virtual terminal sequences turned
/// on, which ConPTY needs to pass them to the terminal.
fn titler() {
    write_sequences(TITLES);
    println!("titler-done");
}

/// A program that writes [`SHELL`], as [`titler`].
fn marker() {
    write_sequences(SHELL);
    println!("marker-done");
}

/// Writes `text` with the processing of virtual terminal sequences turned
/// on.
fn write_sequences(text: &str) {
    // SAFETY: the handle of the output of this process, which is the
    // console of its session, and a mode that the call writes.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        assert_ne!(GetConsoleMode(output, &mut mode), 0);
        let mode = mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        assert_ne!(SetConsoleMode(output, mode), 0);
    }
    print!("{text}");
}
```

- **`titler`** e **`marker`** só cambian no texto e na marca do final. Coma di o comentario de `titler`, escribe `TITLES` coma os programas que escriben secuencias de control: co procesamento das secuencias de terminal virtual activado na súa consola, que o ConPTY necesita para pasárllelas ao terminal; e `marker`, coma di o seu, escribe `SHELL` igual ca el. Os dous chaman a `write_sequences` co seu texto. Ata a 3.3, o código desa función estaba dentro de `titler`, que escribía `TITLES` con `print!("{TITLES}")`; desde a 4.1 é unha función, para os dous.
- **O modo da consola.** Coma di o seu comentario, `write_sequences` escribe `text` con ese modo (`ENABLE_VIRTUAL_TERMINAL_PROCESSING`) activado. `GetStdHandle(STD_OUTPUT_HANDLE)` dá a saída do axudante, que é a consola da súa sesión; `GetConsoleMode` le o seu modo, e `SetConsoleMode` escríbeo con dous bits máis: `ENABLE_PROCESSED_OUTPUT`, que trata os caracteres de control, coma BEL, e o das secuencias. As dúas funcións devolven 0 se fallan, e `assert_ne!` fai entón fallar o axudante, e con el a proba, que non ve `titler-done` nin `marker-done`.
- **O bloque `unsafe`** leva as tres chamadas, co seu comentario `// SAFETY:`, coma no crate: o *handle* é o da saída deste proceso, e `mode`, unha variábel que a chamada escribe.
- **Despois**, `print!` escribe o texto (`{text}`), sen salto de liña, e, cando volta `write_sequences`, `println!` escribe a marca, `titler-done` ou `marker-done`, que agarda a proba: así, a marca vai xusto detrás das secuencias, onde a espera a proba; a de `titler`, despois dos dous modos que engade o ConPTY. Cando volta `helper`, o *runner* das probas sae co código 0, e a sesión remata; a proba non mira ese fin, e pecha a súa sesión ao destruír o `Pty`.

O `exiter`, que desde o M3 pecha primeiro dúas sesións que se están a abrir, e despois as dúas de antes, e sae; `open_to_wait`, co que mira o programa dunha delas; e `lines_of`, coa que a proba le a súa saída:

```rust
/// A process that closes two sessions that are starting, waits for them,
/// and checks that the program of the one that had started has ended:
/// without the wait for its writer, it would still be starting (ADR 0026 and
/// ADR 0028). Then it closes a session that gets stuck and one that ends at
/// once, waits for them, tells how long it waited, and exits.
fn exiter() {
    // The test says go once this process is in its job.
    let mut go = String::new();
    io::stdin().read_line(&mut go).unwrap();
    let conpty = bundled();
    // The program of one has just started, and connects to its console; the
    // writer of the other one may not even have created its pseudoconsole.
    let (starting, _) = spawn(&conpty, "cmd /k");
    wait_for_program(&starting);
    let program = open_to_wait(starting.process_id().unwrap());
    let (unborn, _) = spawn(&conpty, "cmd /k");
    let closing = Instant::now();
    drop(starting);
    drop(unborn);
    meiga_win::conpty::wait_for_closed_sessions();
    let waited = closing.elapsed();
    // The writer ends the programs of a session closed before its program
    // connected once the reader sees it connect, and then waits for them to
    // end. If this thread fell behind, the program could connect before the
    // close, which ConPTY then could lose: its writer ends its job 10 s
    // later, and TerminateJobObject does not wait for the programs to end.
    // SAFETY: the handle is valid while `program` exists; a program takes
    // much less than 5 s to end.
    let ends_within = |ms| unsafe { WaitForSingleObject(program.as_raw_handle(), ms) };
    let ended = ends_within(0) == WAIT_OBJECT_0
        || (waited >= Duration::from_secs(10) && ends_within(5_000) == WAIT_OBJECT_0);
    assert!(
        ended,
        "the program of a session closed as it started was still running once the wait ended, \
         {waited:?} after the close"
    );
    let (stuck, mut transcript) = spawn_helper(&conpty, "closer");
    transcript.wait_for("closer-ready");
    let (quick, mut transcript) = spawn(&conpty, "cmd /k");
    transcript.wait_for(">");
    let closing = Instant::now();
    // The writer of the quick one comes after the one of the stuck one,
    // which has to stay while it runs.
    drop(stuck);
    drop(quick);
    meiga_win::conpty::wait_for_closed_sessions();
    println!("waited {} ms", closing.elapsed().as_millis());
}

/// A handle to wait for the end of the process `id`.
fn open_to_wait(id: u32) -> OwnedHandle {
    // SAFETY: it asks only for the right to wait for it, and does not let
    // new processes inherit the handle. It returns null if it fails.
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, id) };
    assert!(!handle.is_null(), "{}", io::Error::last_os_error());
    // SAFETY: OpenProcess has just opened it, and nothing else owns it.
    unsafe { OwnedHandle::from_raw_handle(handle) }
}

/// The lines that `reader` reads, on another thread.
fn lines_of(reader: impl BufRead + Send + 'static) -> Receiver<String> {
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    lines
}
```

- **`exiter`** le unha liña da súa entrada, o `go` da proba, e busca o ConPTY empaquetado coma as probas (`bundled`). Desde o M3, primeiro lanza dous `cmd /k`, coma di o comentario: agarda a que o escritor do primeiro arranque o programa, que entón se conecta á súa consola (`wait_for_program`), e abre o seu proceso para mirar despois se rematou (`open_to_wait`); o segundo acaba de lanzalo, así que o seu escritor quizais aínda non creou a pseudoconsola. Destas dúas non garda o `Transcript` (`_`), que se destrúe no momento: non mira a súa saída. Destrúeas e agarda por elas con `wait_for_closed_sessions`. Entón, o programa da primeira ten que rematar xa: o seu escritor remátao en canto o lector o ve conectarse, e agarda a que remate. Sen agardar polo seu escritor, aínda estaría a conectarse; e mira o seu proceso con `WaitForSingleObject` e 0 ms, que só mira.
- **Unha sesión bloqueada, aínda así.** Coma di o comentario, se o fío do `exiter` se atrasase entre `wait_for_program` e o peche, coa máquina moi ocupada, o programa podería conectarse antes do peche, e o ConPTY podería perdelo: o escritor remata o seu *job* 10 s despois, e `TerminateJobObject` non agarda a que rematen os programas ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), consecuencias). Por iso, se a espera levou polo menos 10 s, o programa pode rematar ata 5 s despois. A primeira versión desta fase só miraba se rematara: nunha execución de cada cinco a sesión bloqueábase, e a proba fallaba, porque o escritor aínda pechaba a pseudoconsola despois da conexión, e o programa remataba uns milisegundos despois de voltar a espera. Atopouse así que o peche aínda se perdía.
- **Despois**, lanza o `closer` nunha sesión e agarda a que escriba `closer-ready`, co seu *handler* xa instalado, e `cmd /k` noutra, e agarda polo seu *prompt*. Destrúe as dúas, primeiro a que se bloquea, agarda por elas con `wait_for_closed_sessions` e escribe canto agardou, en milisegundos. Cando volta `helper`, o *runner* das probas sae co código 0.
- **A orde.** Coma di o comentario, o escritor da sesión rápida entra na lista despois do da bloqueada, que ten que quedar nela mentres traballa: cada vez que entra un, [`keep_closing`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions) quita os que xa remataron, e un `keep_closing` que quitase os que traballan deixaría fóra o da sesión bloqueada.
- **`open_to_wait`** abre o proceso dun número só co dereito de agardar por el (`PROCESS_SYNCHRONIZE`), e sen deixar que o herden os procesos novos (o `0`); e dáo coma un `OwnedHandle`, que o pecha ao destruílo. Mentres está aberto, Windows non lle dá o mesmo número a outro proceso.
- **`lines_of`** le as liñas de `reader` noutro fío, e dáas por unha canle: así, a proba pode agardar por cada unha cun límite (`recv_timeout`), en vez de quedar bloqueada lendo a tubaxe. O fío remata cando se pecha a tubaxe ou falla unha lectura (`let … else`), ou cando xa ninguén escoita a canle. `impl BufRead + Send + 'static` acepta calquera lector con búfer que se poida mover a outro fío, coma o `BufReader` da saída do `exiter`.

E `Job`, o *job* da segunda proba:

```rust
/// A job for the programs of a test, which ends those still running when it
/// is dropped, also if the test fails.
struct Job(OwnedHandle);

impl Job {
    fn new() -> Self {
        // SAFETY: no security attributes and no name. It returns null if it
        // fails.
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        assert!(!handle.is_null(), "{}", io::Error::last_os_error());
        // SAFETY: CreateJobObjectW has just created it, and nothing else owns
        // it.
        let job = Self(unsafe { OwnedHandle::from_raw_handle(handle) });
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: the job is valid, and the information is the structure of
        // its class, with its size.
        let set = unsafe {
            SetInformationJobObject(
                job.0.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                ptr::from_ref(&limits).cast(),
                mem::size_of_val(&limits) as u32,
            )
        };
        assert_ne!(set, 0, "{}", io::Error::last_os_error());
        job
    }

    fn add(&self, child: &Child) {
        // SAFETY: both handles are valid while `self` and `child` exist.
        let added =
            unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle()) };
        assert_ne!(added, 0, "{}", io::Error::last_os_error());
    }

    /// How many programs of the job are running.
    fn running(&self) -> u32 {
        let mut information = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: the job is valid, and the information is the structure of
        // its class, with its size.
        let queried = unsafe {
            QueryInformationJobObject(
                self.0.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                ptr::from_mut(&mut information).cast(),
                mem::size_of_val(&information) as u32,
                ptr::null_mut(),
            )
        };
        assert_ne!(queried, 0, "{}", io::Error::last_os_error());
        information.ActiveProcesses
    }
}
```

- **`new`** crea un *job* sen nome, coma [`job`](#os-axudantes-coord-null_terminated-environment_block-invalid_input-event-job-e-pipe) en `conpty.rs`, pero co límite `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, outro límite estendido: cando se pecha o seu último *handle*, Windows remata os procesos que queden nel. Coma di o comentario de `Job`, o `OwnedHandle` péchao cando se destrúe o `Job`, tamén se a proba falla, porque o *panic* destrúe as variábeis da proba ao saír dela: unha proba que falla non deixa programas. Os erros son *panics* (`assert!`), coa mensaxe de Windows (`io::Error::last_os_error`).
- **`add`** mete un proceso no *job* (`AssignProcessToJobObject`), co *handle* do seu `Child`, que dá `AsRawHandle`. Os procesos que arranque despois entran no *job* con el.
- **`running`** di cantos procesos do *job* están a correr: `ActiveProcesses`, da información de contabilidade básica (`JobObjectBasicAccountingInformation`). Coma di o comentario da proba, conta o `exiter` e os programas das súas sesións, que tamén están nel, ademais de no *job* da súa sesión.

Cargo corre as probas en paralelo, cada unha coa súa sesión, e os axudantes son outros procesos. `sessions_dropped_while_the_shell_of_a_launcher_starts_end_too` leva uns 10 s: con tantas sesións arrancando á vez, case sempre se bloquea algunha, e o fío escritor remata os seus programas cando pasan 10 s sen que remate ningún dos que tiña ao pechala, contados desde o último que rematou. Ata a 2.8, levaba uns 10 s ou uns 20, segundo cando mirase o fío escritor ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), contexto); o comentario de `TIMEOUT`, que dicía que unha sesión bloqueada remata aos 10 ou aos 20 s, di desde o M2 que remata 10 s despois do último dos seus programas. As dúas probas do M2 levan máis: uns 12 s a dos tres axudantes lentos, e algo máis de 10 s a do proceso que sae. Das do M3, `sessions_dropped_as_soon_as_they_start_end_too` pode levar tamén uns 10 s, se algunha das súas sesións se pecha mentres o programa se conecta á consola e se bloquea. Por iso cada espera das probas chega a 60 s.

## `crates/meiga-win/tests/profiles.rs`

Desde a subfase 2.5. Probas de integración de [`profiles.rs`](#cratesmeiga-winsrcprofilesrs), coma as de [`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs): usan o crate só pola súa API pública, co Windows de verdade, sen ConPTY. Non poden saber que shells ten o equipo onde corren, así que comproban o que ten calquera Windows e as regras que valen sempre.

```rust
//! Finds the shells of this computer, as the menu of the profiles does, and
//! reads the environment of this program, as the tabs get it.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use meiga_core::profile::{COMMAND_PROMPT, GIT_BASH, POWERSHELL, WINDOWS_POWERSHELL};
use meiga_win::profiles;

#[test]
fn the_shells_of_windows_are_in_the_folder_of_the_system() {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let found = profiles::detect(&environment, &system);
    let command = |name: &str| {
        found
            .iter()
            .find(|profile| profile.name == name)
            .map(|profile| profile.command.clone())
    };
    assert_eq!(command(COMMAND_PROMPT), Some(format!(r"{system}\cmd.exe")));
    assert_eq!(
        command(WINDOWS_POWERSHELL),
        Some(format!(r"{system}\WindowsPowerShell\v1.0\powershell.exe"))
    );
    if let Some(pwsh) = command(POWERSHELL) {
        assert!(pwsh.trim_end_matches('"').ends_with(r"\pwsh.exe"), "{pwsh}");
    }
    // In the order of the menu, and each name once.
    let places: Vec<usize> = [POWERSHELL, WINDOWS_POWERSHELL, COMMAND_PROMPT, GIT_BASH]
        .iter()
        .filter_map(|name| found.iter().position(|profile| profile.name == *name))
        .collect();
    assert!(places.is_sorted(), "{found:?}");
    let mut names: Vec<&str> = found.iter().map(|profile| profile.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), found.len(), "{found:?}");
}

#[test]
fn the_environment_is_the_one_of_this_program() {
    let environment = profiles::environment();
    for name in ["PATH", "SystemRoot", "USERPROFILE"] {
        assert_eq!(environment.get(name), std::env::var(name).ok(), "{name}");
    }
    // The names do not distinguish case, as in Windows.
    assert_eq!(environment.get("path"), std::env::var("PATH").ok());
}
```

| Proba | Que comproba |
|---|---|
| `the_shells_of_windows_are_in_the_folder_of_the_system` | `detect`, co contorno e o cartafol do sistema do programa da proba, dá Command Prompt e Windows PowerShell cos seus programas no cartafol do sistema e, se atopa PowerShell 7, un `pwsh.exe`; os perfís de nome fixo que atopa, na orde do menú; e cada nome unha vez. |
| `the_environment_is_the_one_of_this_program` | `environment` dá o mesmo `PATH`, `SystemRoot` e `USERPROFILE` ca a biblioteca estándar, e o nome `path`, en minúsculas, dá o valor de `PATH`. |

- **As importacións.** Os nomes dos perfís, de `meiga-core` (`POWERSHELL`, «PowerShell»…), e o módulo `profiles`. O `#![allow(…)]` e o seu comentario son os de `tests/conpty.rs`.
- **As shells de Windows.** Command Prompt e Windows PowerShell están en calquera Windows, e a liña de comandos de cada un ten que ser exactamente a ruta do seu programa no cartafol do sistema: sen comiñas, porque o cartafol do sistema non ten espazos, e sen argumentos. `command` é un *closure* que dá a liña de comandos do perfil dun nome, se o hai.
- **PowerShell 7**, se o atopa, remata en `\pwsh.exe`, ou en `\pwsh.exe"` se vai entre comiñas: a ruta de `%ProgramFiles%` ten un espazo. `trim_end_matches('"')` quita a comiña do final. Nun equipo sen el, a proba non o mira.
- **A orde.** `places` garda onde están os perfís de nome fixo que atopou, na orde do menú, e `is_sorted` comproba que van nesa orde. As distribucións de WSL, que van entre Command Prompt e Git Bash, teñen os nomes de cada equipo, e non se miran.
- **Cada nome unha vez.** Ordenar os nomes e quitar os repetidos ten que deixar tantos coma perfís. `dedup` só quita os repetidos que van seguidos: por iso, antes, `sort_unstable`. Se falla, a mensaxe mostra os perfís que atopou (`{found:?}`).
- **O contorno.** `environment` le o bloque enteiro con `GetEnvironmentStringsW`, e a biblioteca estándar pregunta por cada variábel (`std::env::var`): os dous camiños teñen que dar o mesmo valor para tres variábeis que ten calquera sesión de Windows. `ok()` converte o `Result` de `std::env::var` nun `Option`, coma o que dá `get`. E `get("path")` dá o valor de `PATH`: os nomes non distinguen maiúsculas, coma en Windows ([Código › meiga-core › `environment.rs`](meiga-core.md#cratesmeiga-coresrcenvironmentrs)).

O que atopa `detect` en cada equipo, as distribucións de WSL e Git Bash, e o que fai meiga con eles, compróbao [`tools/check-profiles.ps1`](ferramentas.md#toolscheck-profilesps1), que atopa as shells coma meiga e abre cada unha desde o menú dos perfís (ver [`profiles.rs`](#cratesmeiga-winsrcprofilesrs)).

## `crates/meiga-win/tests/powershell.rs`

Desde a subfase 4.2. Probas de integración coma as de [`tests/conpty.rs`](#cratesmeiga-wintestsconptyrs), que usan o crate só pola súa API pública, co Windows de verdade, para a integración de PowerShell ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), decisión 10; [Tecnoloxías › A integración de PowerShell noutros programas](../tecnoloxias.md#69-a-integración-de-powershell-noutros-programas)). Corren PowerShell 7 e Windows PowerShell co script de meiga, `shell-integration/meiga.ps1` ([Código › `shell-integration`](shell-integration.md#meigaps1)), no ConPTY empaquetado e coa liña de comandos que lles dá meiga, e miran as marcas que escribe o script arredor dos *prompts* e das ordes, co cartafol, e o que aprende delas o terminal de meiga, coma di o comentario do arquivo. Miran tamén que PowerShell queda coma sen o script: o *prompt* do usuario e o seu modo estrito, o *prompt* do depurador e o texto do *prompt* que PSReadLine pon en vermello; que PSReadLine le a primeira liña despois dun *prompt* que falla, e que a consola le as liñas ela mesma se falla PSReadLine; e, cando o script non se carga, coa directiva Restricted, ou non fai nada, coa linguaxe restrinxida, o que mostra PowerShell.

Van en `meiga-win` porque necesitan o seu ConPTY e a súa detección das shells, e tamén o que dá `meiga-core`, a liña de comandos e o terminal, que é unha dependencia de `meiga-win`: `meiga-core` non pode usar `meiga-win`, e o programa, `meiga`, é só un executábel, cuxos módulos non pode usar ningunha proba de integración. Así, o que proban é o que fai meiga: a liña de comandos de [`shell::powershell_integration`](meiga-core.md#cratesmeiga-coresrcshellrs), o script e o escáner que le as súas marcas ([Código › meiga-core › `scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)). Non pasan polas tabs nin pola xanela: iso próbao [`check-shell.ps1`](ferramentas.md#toolscheck-shellps1) ([Código › meiga › `integration.rs`](meiga.md#cratesmeigasrcintegrationrs)).

```rust
//! Runs PowerShell 7 and Windows PowerShell with the shell integration of
//! meiga (ADR 0033) in the ConPTY of meiga, with the command line that meiga
//! gives them: the marks that `shell-integration\meiga.ps1` writes around
//! the prompts and the commands, with the folder, and what the terminal of
//! meiga learns from them.
//!
//! Each session is the one of a profile `pwsh -NoLogo -NoProfile`, or the
//! same with Windows PowerShell, with a few commands before the script, as
//! a profile of the user runs them: PSReadLine keeps its history in a file
//! of the test, without reading or changing the one of the user, and shows
//! no predictions. The script is in a folder with quotes, spaces and
//! accents, as the one of a user can be, and so is the folder where
//! PowerShell starts. Without PowerShell 7, only Windows PowerShell runs.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::environment;
use meiga_core::geometry::GridSize;
use meiga_core::profile::{POWERSHELL, WINDOWS_POWERSHELL};
use meiga_core::shell;
use meiga_core::term::{Folder, Mark, Terminal};
use meiga_win::conpty::{Command, Conpty, Input, Output, Pty};
use meiga_win::{Error, profiles};
```

- **O comentario do arquivo** di que é cada sesión: a dun perfil `pwsh -NoLogo -NoProfile`, ou o mesmo con Windows PowerShell, con algunhas ordes antes do script, coma as correría un perfil do usuario, para que PSReadLine garde o seu historial nun arquivo da proba, sen ler nin cambiar o do usuario, e non mostre predicións. O script está nun cartafol con comiñas, espazos e acentos, coma pode ser o dun usuario, e tamén o cartafol onde empeza PowerShell. Sen PowerShell 7, só corre Windows PowerShell.
- **As importacións.** De `meiga_core`, o contorno das tabs (`environment`), o tamaño da grella, os nomes dos perfís das dúas PowerShell, os argumentos da integración (`shell`) e o terminal, co cartafol e a marca que aprende (`Folder`, `Mark` e `Terminal`); e de `meiga-win`, o ConPTY, coma en `tests/conpty.rs`, e a detección das shells (`profiles`). De `std`, `PathBuf`, a ruta longa de `long`. O `#![allow(…)]` e o seu comentario son os de `tests/conpty.rs`.

```rust
/// The script, as meiga writes it.
const SCRIPT: &str = include_str!("../../../shell-integration/meiga.ps1");

/// How long a test waits for PowerShell at most, at each step.
const TIMEOUT: Duration = Duration::from_secs(60);

const SIZE: GridSize = GridSize::new(120, 30);

/// The most output that a session can show: no test needs so much, and a
/// PowerShell that writes errors without end would be waited for each time
/// that it writes.
const MAX_OUTPUT: usize = 1 << 20;

/// The most characters of the output that a failure shows.
const MAX_SHOWN: usize = 20_000;

/// The marks of the prompt and of the command, as the script writes them.
const A: &str = "133;A";
const B: &str = "133;B";
const C: &str = "133;C";

/// The mark of the end of a command, with its exit code.
fn done(code: i32) -> String {
    format!("133;D;{code}")
}

/// The mark of the folder of PowerShell.
fn folder(path: &str) -> String {
    format!("9;9;\"{path}\"")
}

/// The marks of a prompt in `path`.
fn prompt(path: &str) -> Vec<String> {
    vec![A.to_owned(), folder(path), B.to_owned()]
}

/// The marks of a command that ended with `code`, and of the prompt after
/// it, in `path`.
fn command(code: i32, path: &str) -> Vec<String> {
    [vec![C.to_owned(), done(code)], prompt(path)].concat()
}
```

- **`SCRIPT`**: o script, coma o escribe meiga, como di o comentario: o mesmo `include_str!` ca en [`integration.rs`](meiga.md#cratesmeigasrcintegrationrs), coa mesma ruta, porque `crates/meiga-win/tests/` tamén está tres cartafoles por debaixo da raíz do repositorio. A proba escríbeo ela no cartafol de cada sesión (`Folders::new`).
- **`TIMEOUT`**: o que agarda unha proba por PowerShell, como moito, en cada paso, 60 s, coma as esperas de `tests/conpty.rs`: unha proba que falla non queda colgada, e mostra a saída que levaba.
- **`SIZE`**: a pseudoconsola, de 120 × 30, o tamaño dunha xanela de consola por defecto, coma no exemplo [`conpty`](#cratesmeiga-winexamplesconptyrs).
- **`MAX_OUTPUT`**: o máximo que pode mostrar unha sesión, 1 MiB (`1 << 20`). Ningunha proba necesita tanto, coma di o comentario, e un PowerShell que escribise erros sen fin faría esperar a proba con cada escritura: con este límite, a espera falla antes (`wait`, máis abaixo).
- **`MAX_SHOWN`**: os caracteres da saída que mostra unha proba que falla, como moito: 20 000.
- **As marcas**, coma as escribe o script, e coma as dá `marks` (máis abaixo): o texto de cada OSC, sen o `ESC ]` do principio nin o seu final. `A`, `B` e `C` son as do *prompt*, que empeza e remata, e a da orde, que corre; `done`, o fin dunha orde, co seu código, coma `133;D;3`; e `folder`, o cartafol de PowerShell, coma `9;9;"C:\a"`, entre comiñas, coma o escribe o script. `prompt` dá as tres dun *prompt* nun cartafol, A, o cartafol e B; e `command`, as dunha orde que rematou cun código, C e D, e as do *prompt* que vén despois. `concat` xunta as dúas listas nunha. Cada proba compara con elas a lista enteira das marcas dunha sesión.

```rust
/// The ConPTY that tools\fetch-conpty.ps1 extracts to <target>\conpty: a
/// folder above this test program, which runs from <target>\debug\deps.
fn bundled() -> Conpty {
    let exe = env::current_exe().unwrap();
    let folder = exe
        .ancestors()
        .map(|folder| folder.join("conpty"))
        .find(|folder| folder.join("conpty.dll").is_file())
        .expect("the ConPTY of meiga is not in the target folder: run tools\\fetch-conpty.ps1");
    Conpty::bundled(&folder).unwrap()
}

/// The PowerShells that meiga finds, as their profiles: the name and the
/// program.
fn powershells() -> Vec<(String, String)> {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let found: Vec<(String, String)> = profiles::detect(&environment, &system)
        .into_iter()
        .filter(|profile| [POWERSHELL, WINDOWS_POWERSHELL].contains(&profile.name.as_str()))
        .map(|profile| (profile.name, profile.command))
        .collect();
    assert!(
        found.iter().any(|(name, _)| name == WINDOWS_POWERSHELL),
        "{found:?}"
    );
    found
}

/// The environment of the tabs of meiga, without the modules of the
/// PowerShell that runs the tests, which Windows PowerShell would load
/// instead of its own, and without the telemetry and the search for updates
/// of PowerShell 7.
fn environment() -> Vec<u16> {
    let mut environment = profiles::environment();
    environment::prepare(&mut environment, env!("CARGO_PKG_VERSION"));
    environment.remove("PSModulePath");
    environment.set("POWERSHELL_TELEMETRY_OPTOUT", "1");
    environment.set("POWERSHELL_UPDATECHECK", "Off");
    environment.block()
}

/// `path` in single quotes for PowerShell: each of its single quotes twice,
/// also the typographic ones.
fn single_quoted(path: &str) -> String {
    let mut quoted = String::from("'");
    for c in path.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            quoted.push(c);
        }
        quoted.push(c);
    }
    quoted.push('\'');
    quoted
}
```

- **`bundled`** é o de `tests/conpty.rs`: o ConPTY empaquetado, o que leva meiga, en `target\conpty\`, nos cartafoles por riba do programa da proba.
- **`powershells`**: as PowerShell que atopa meiga, cos seus perfís, coma di o comentario: a súa propia detección, [`profiles::detect`](#cratesmeiga-winsrcprofilesrs), co contorno e o cartafol do sistema do programa da proba, e, dos perfís que dá, os de PowerShell 7 e Windows PowerShell, co seu nome e a súa liña de comandos, a ruta completa do programa, coma a corre unha tab. Windows PowerShell ten que estar, porque o ten calquera Windows: se a detección non o atopase, as probas poderían pasar sen correr ningunha PowerShell; o `assert!` fai que fallen, e mostra o que atopou. PowerShell 7, en cambio, pode faltar: entón, cada proba só corre Windows PowerShell.
- **`environment`**: o contorno das tabs de meiga, coma di o comentario: o do programa da proba, coas variábeis dun terminal de [`environment::prepare`](meiga-core.md#cratesmeiga-coresrcenvironmentrs), coma o fai meiga ([Código › meiga › `load`](meiga.md#ler-e-atopar-load)), con tres cambios. Sen `PSModulePath`: se as probas corren desde PowerShell 7, o contorno leva os cartafoles dos seus módulos, e Windows PowerShell, arrancado con el, cargaría os módulos de PowerShell 7 en vez dos seus; sen a variábel, cada PowerShell busca os seus. E con `POWERSHELL_TELEMETRY_OPTOUT=1` e `POWERSHELL_UPDATECHECK=Off`, PowerShell 7 nin envía a súa telemetría nin busca versións novas, que non teñen nada que ver coas probas. `block` fai o bloque do contorno, coma o que reciben as tabs.
- **`single_quoted`**: `path` entre comiñas simples para PowerShell, con cada comiña simple dúas veces, tamén as tipográficas, coma di o comentario: a mesma regra ca [`shell::powershell_integration`](meiga-core.md#cratesmeiga-coresrcshellrs), que a segue dentro de si, sen unha función á parte que poida usar a proba. Úsaa `the_script_loads_once`, que carga o script a man.

```rust
/// The folders of a session, which go away with it: the one of the test,
/// with the history of PSReadLine; the script, in a folder with quotes and
/// spaces; and the folder where PowerShell starts, with quotes and accents.
struct Folders {
    root: String,
    script: String,
    start: String,
    history: String,
}

/// `folder` with the long names of its folders, as PowerShell shows it: the
/// temporary folder can have a short one, as in CI (`RUNNER~1`).
fn long(folder: &Path) -> PathBuf {
    let canonical = fs::canonicalize(folder).unwrap();
    let text = canonical.to_str().unwrap();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
}

impl Folders {
    fn new(test: &str, name: &str) -> Self {
        let version = if name == POWERSHELL { 7 } else { 5 };
        let root = env::temp_dir().join(format!("meiga-ps-{}-{test}-{version}", process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let root = long(&root);
        let script = root.join(r"O'Brien ’local’\meiga\meiga.ps1");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, SCRIPT).unwrap();
        let start = root.join("start ‘á’ $c");
        fs::create_dir_all(&start).unwrap();
        let text = |path: &Path| path.to_str().unwrap().to_owned();
        Self {
            history: text(&root.join("history.txt")),
            script: text(&script),
            start: text(&start),
            root: text(&root),
        }
    }

    /// The command line that meiga gives to a profile `<program> -NoLogo
    /// -NoProfile`, with the script, and with `setup` before it, inside the
    /// quotes of -Command, as a profile of the user runs it. `options` go
    /// before the arguments of the shell integration.
    fn command_line(&self, program: &str, options: &str, setup: &str) -> String {
        let profile = format!("{program} -NoLogo -NoProfile");
        let integration = shell::powershell_integration(&profile, &self.script).unwrap();
        let setup = self.setup(setup);
        let arguments = integration.replacen("-Command \"", &format!("-Command \"{setup}"), 1);
        assert_ne!(arguments, integration);
        format!("{profile} {options} {arguments}")
    }

    /// The same command line without the script.
    fn plain_line(&self, program: &str, options: &str) -> String {
        self.plain_line_with(program, options, "")
    }

    /// The same command line without the script, with `setup`.
    fn plain_line_with(&self, program: &str, options: &str, setup: &str) -> String {
        let setup = self.setup(setup);
        format!("{program} -NoLogo -NoProfile {options} -NoExit -Command \"{setup}\"")
    }

    /// The commands before the script: the history of PSReadLine in the
    /// file of the test, without predictions, which PSReadLine 2.0 does not
    /// have, and then `more`. Without quotes, as they go inside the ones of
    /// -Command.
    fn setup(&self, more: &str) -> String {
        let setup = format!(
            "try {{ Set-PSReadLineOption -HistorySavePath '{}' }} catch {{}}; \
             try {{ Set-PSReadLineOption -PredictionSource None }} catch {{}}; {more}",
            self.history
        );
        assert!(!setup.contains('"'), "{setup}");
        setup
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
```

- **`Folders`**: os cartafoles dunha sesión, que se van con ela, coma di o comentario: o da proba, `root`, co historial de PSReadLine, `history.txt`; o script, `script`, en `O'Brien ’local’\meiga\meiga.ps1`, un cartafol cunha comiña simple, dúas tipográficas e un espazo; e o cartafol onde empeza PowerShell, `start`, `start ‘á’ $c`, con outras dúas tipográficas, un acento, un `$` e espazos. Gárdaos coma textos, que é como os reciben a liña de comandos e o `Command`: `text`, unha *closure*, pasa unha ruta a `String` (`to_str`).
- **`new`** fai os cartafoles dunha proba, `test`, e dunha PowerShell, `name`, no cartafol temporal do sistema, co identificador do proceso, o nome da proba e a versión, 7 ou 5, no seu nome: Cargo corre as probas á vez, no mesmo proceso, e cada proba e cada PowerShell teñen os seus. Antes, borra os que quedasen dunha execución anterior co mesmo nome; despois crea o da proba e colle o seu nome longo (`long`); e escribe o script, coma o escribiría meiga.
- **`long`**: a ruta cos nomes longos dos seus cartafoles, coma di o comentario. Windows dálle a cada cartafol un nome curto, coma `RUNNER~1` para `runneradmin`, e o cartafol temporal pode levalo: na CI, `env::temp_dir()` dá `C:\Users\RUNNER~1\AppData\Local\Temp`, pero PowerShell mostra o seu cartafol cos nomes longos, en OSC 9;9 e no *prompt*, e as probas, que comparan cos de `Folders`, fallaban. `fs::canonicalize` dá a ruta enteira cos nomes de verdade, coma `\\?\C:\Users\runneradmin\…`, e `strip_prefix` quítalle o `\\?\` do principio, que PowerShell non usa.
- **Por que eses nomes.** A ruta do script vai entre comiñas simples, dentro das comiñas dobres de `-Command`: unha comiña simple ou tipográfica que non fose dúas veces remataría o texto, e o script non se cargaría, en silencio. A ruta do cartafol onde empeza PowerShell chégalle a meiga por OSC 9;9: as comiñas, o acento e o `$` teñen que chegar tal cal, sen que PowerShell os lea coma unha variábel, e sen que os cambie a páxina de códigos da consola de Windows PowerShell.
- **`command_line`**: a liña de comandos que lle dá meiga a un perfil `<programa> -NoLogo -NoProfile`, co script, coma di o comentario. Os argumentos da integración son os de [`shell::powershell_integration`](meiga-core.md#cratesmeiga-coresrcshellrs), os mesmos que pon meiga, e as ordes de `setup` van dentro das comiñas de `-Command`, antes de cargar o script, coma as correría un perfil do usuario: `replacen` substitúe a primeira aparición de `-Command "` por ela mesma, coas ordes detrás. `assert_ne!` comproba que a substituíu: se os argumentos de meiga cambiasen de forma, a proba fallaría, en vez de correr sen as ordes. Os `options` van entre os argumentos do perfil e os da integración: así, `-ExecutionPolicy Restricted` vai nesa PowerShell, aínda que meiga non inxectaría nada nun perfil que o levase ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), decisión 3). Sen `options`, a liña leva dous espazos seguidos, que non cambian nada.
- **`plain_line`** e **`plain_line_with`**: a mesma liña sen o script, coma din os seus comentarios: só as ordes de `setup`, e, con `plain_line_with`, as que lle dá a proba, en `-NoExit -Command "…"`, para comparar coa liña co script. `plain_line` é `plain_line_with` sen ordes de máis.
- **`setup`**: as ordes de antes do script, coma di o comentario. PSReadLine garda o seu historial nos datos do usuario, nun cartafol que non toma de `APPDATA`, e propón ordes del mentres se escribe: `Set-PSReadLineOption -HistorySavePath` lévao ao arquivo da proba, e así PSReadLine nin le nin cambia o do usuario; e `-PredictionSource None` quita as predicións, que escribirían texto despois do cursor. Cada orde vai no seu `try { … } catch {}`: PSReadLine 2.0, o de Windows PowerShell, non ten `-PredictionSource`, e sen PSReadLine, coma con Restricted en PowerShell 7, ningunha das dúas existe. Despois, `more`, as ordes de cada proba. Sen comiñas dobres, coma comproba o `assert!`: rematarían as de `-Command`.
- **`Drop`** borra o cartafol da proba, con todo o de dentro, cando se destrúe `Folders`: ao final da volta de cada PowerShell, despois da súa sesión, que se declara despois, e tamén se a proba falla. `let _ =` ignora o erro.

```rust
enum Event {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
}

/// Sends what the session shows to the test.
struct Channel(Sender<Event>);

impl Output for Channel {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        let _ = self.0.send(Event::Received(bytes.to_vec()));
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        let _ = self.0.send(Event::Ended(exit_code));
    }

    fn failed(&mut self, error: Error) {
        let _ = self.0.send(Event::Failed(error));
    }
}

/// A PowerShell in the ConPTY of meiga, and what it has shown.
struct Session {
    pty: Pty,
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The exit code of PowerShell, once it ended.
    ended: Option<Option<u32>>,
}
```

```rust
impl Session {
    /// Runs `line` in `folder`, with the environment of the tabs of meiga.
    fn start(line: &str, folder: &str) -> Self {
        let block = environment();
        let command = Command {
            line,
            folder: Some(folder),
            preferred: None,
            environment: Some(&block),
        };
        let (sender, events) = mpsc::channel();
        let pty = bundled().spawn(&command, SIZE, Channel(sender)).unwrap();
        Self {
            pty,
            events,
            output: Vec::new(),
            ended: None,
        }
    }

    fn write(&self, text: &str) {
        self.pty.write(text.as_bytes());
    }

    /// Waits until `ready` says that PowerShell has shown `what`.
    fn wait(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !ready(self) {
            let failed = |session: &Self, why: &str| -> ! {
                let output = String::from_utf8_lossy(&session.output);
                let shown: String = output.chars().take(MAX_SHOWN).collect();
                panic!("{why} while waiting for {what}; PowerShell showed {shown:?}")
            };
            if self.ended.is_some() {
                failed(self, "PowerShell ended");
            }
            // Also when PowerShell does not stop writing.
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                failed(self, "time passed");
            }
            if self.output.len() > MAX_OUTPUT {
                failed(self, "PowerShell wrote too much");
            }
            match self.events.recv_timeout(left) {
                Ok(Event::Received(bytes)) => self.output.extend(bytes),
                Ok(Event::Ended(code)) => self.ended = Some(code),
                Ok(Event::Failed(error)) => failed(self, &format!("PowerShell failed: {error}")),
                Err(_) => failed(self, "time passed"),
            }
        }
    }

    /// Waits until PowerShell has shown `count` prompts in all, by their
    /// marks B.
    fn prompts(&mut self, count: usize) {
        self.wait(&format!("{count} prompts"), |session| {
            session.marks().iter().filter(|mark| *mark == B).count() >= count
        });
    }

    /// Waits until PowerShell has shown `text` after the last mark B.
    fn typed(&mut self, text: &str) {
        self.wait(text, |session| {
            let output = String::from_utf8_lossy(&session.output);
            let after = output
                .rsplit_once("\x1b]133;B")
                .map_or("", |(_, after)| after);
            visible(after.as_bytes()).contains(text)
        });
    }

    /// Waits for the end of PowerShell, and returns its exit code.
    fn end(&mut self) -> Option<u32> {
        self.wait("its end", |session| session.ended.is_some());
        self.ended.unwrap()
    }

    fn marks(&self) -> Vec<String> {
        marks(&self.output)
    }

    /// What the terminal of meiga learns from the session.
    fn terminal(&self) -> Terminal {
        let mut terminal = Terminal::new(SIZE);
        terminal.feed(&self.output);
        terminal
    }
}
```

- **`Event`** e **`Channel`** son os de `tests/conpty.rs`, sen `FellBack`, que chegou alí na 4.5: o `Output` das probas envía cada evento ao fío da proba por unha canle (`mpsc`): a saída, o fin, co código de saída, e o fallo dun programa que non arranca. `let _ =` ignora o erro de enviar, cando a proba xa non escoita.
- **`Session`**: unha PowerShell no ConPTY de meiga, e o que mostrou, coma di o comentario: a sesión (`pty`), os seus eventos, toda a súa saída e o seu fin (`ended`): `None` mentres corre, e `Some` co código de saída, se o hai, cando remata.
- **`start`** corre `line` en `folder`, co contorno das tabs de meiga, coma di o comentario: un `Command` coa liña, o cartafol e o bloque, e desde a 4.5 sen cartafol preferido (`preferred: None`), nunha sesión do ConPTY empaquetado, de `SIZE`.
- **`write`** escribe un texto na entrada da sesión, coma as teclas dunha tab: `\r` é Intro; `\x0c`, Ctrl+L; e `\x03`, Ctrl+C.
- **`wait`** agarda ata que `ready` diga que PowerShell mostrou `what`, coma di o comentario. Mentres non o di, mira antes de cada evento se PowerShell rematou, que xa non mostrará nada; se pasou o prazo; e se escribiu máis de `MAX_OUTPUT`. Calquera das tres fai fallar a proba, con `failed`, cunha mensaxe que di por que, que agardaba e o que mostrou PowerShell, como moito `MAX_SHOWN` caracteres. Se non, recibe o seguinte evento, como moito ata o prazo (`recv_timeout`), e gárdao: a saída ou o fin. O fallo dun programa que non arranca tamén fai fallar a proba, e, se non chega nada ata o prazo, tamén. `failed` é unha *closure* que nunca volta (`-> !`), coma `panic!`.
- **O prazo, antes de cada evento.** `recv_timeout` agarda o que queda ata o prazo só se non chega nada: un PowerShell que non para de escribir, coma un que escribe erros sen fin, daría sempre un evento a tempo, e a proba agardaría por el para sempre. Por iso `wait` mira o prazo antes de cada evento, coma di o comentario, e a saída, contra `MAX_OUTPUT`, que para antes unha saída que medra sen fin. Despois do prazo, `saturating_duration_since` dá cero.
- **`prompts`** agarda ata que PowerShell mostrou `count` *prompts* en total, que conta polas súas marcas B, coma di o comentario; **`typed`**, ata que mostrou `text` despois da última marca B, sen as secuencias de control (`visible`): o que se escribiu no *prompt*; e **`end`**, ata o fin de PowerShell, e devolve o seu código. `rsplit_once` parte a saída na última aparición do principio de B.
- **`marks`** dá as marcas da saída, coa función do mesmo nome (debaixo), e **`terminal`**, o que aprende da sesión o terminal de meiga, coma di o comentario: un `Terminal` de `meiga-core` do mesmo tamaño, que le toda a saída (`feed`), coma o dunha tab ([Código › meiga-core › `shell_state.rs`](meiga-core.md#cratesmeiga-coresrctermshell_staters)).

```rust
/// The marks of the shell integration in `output`, in their order: what
/// OSC 133 and OSC 9;9 say, as `133;D;3` or `9;9;"C:\a"`.
fn marks(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]")
        .skip(1)
        .map(|osc| osc.split(['\x07', '\x1b']).next().unwrap_or_default())
        .filter(|osc| osc.starts_with("133;") || osc.starts_with("9;9;"))
        .map(str::to_owned)
        .collect()
}

/// The text of each prompt in `output`, between its marks A and B.
fn prompt_texts(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]133;A")
        .skip(1)
        .filter_map(|part| part.split_once("\x1b]133;B"))
        .map(|(prompt, _)| visible(prompt.as_bytes()).trim().to_owned())
        .collect()
}

/// What each command showed in `output`, between its marks C and D.
fn command_outputs(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]133;C")
        .skip(1)
        .filter_map(|part| part.split_once("\x1b]133;D"))
        .map(|(shown, _)| visible(shown.as_bytes()).trim().to_owned())
        .collect()
}

/// The text of `output` without its control sequences: CSI, OSC and the
/// other escapes, and the control characters but the line breaks.
fn visible(output: &[u8]) -> String {
    let output = String::from_utf8_lossy(output);
    let mut text = String::new();
    let mut chars = output.chars();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                // Parameters, and a final character from @ to ~.
                Some('[') => {
                    let _ = chars.by_ref().find(|c| ('@'..='~').contains(c));
                }
                // Up to BEL or ST.
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\r' | '\n' => text.push(c),
            c if c.is_control() => {}
            c => text.push(c),
        }
    }
    text
}
```

- **`marks`**: as marcas da integración na saída, na súa orde, coma di o comentario. Parte a saída en cada `ESC ]`, o principio dun OSC, salta o que vai antes do primeiro, e colle de cada un o texto ata o BEL ou o ESC do ST que o rematan; deixa os que empezan por `133;` ou `9;9;`. `from_utf8_lossy` le a saída coma texto, cun carácter de substitución nos bytes que non son UTF-8.
- **`prompt_texts`**: o texto de cada *prompt*, entre as súas marcas A e B, sen as secuencias de control e sen os brancos dos extremos (`trim`), coma `PS C:\a>`: o que ve o usuario. **`command_outputs`**: o que mostrou cada orde, entre as súas marcas C e D. `filter_map` salta un A sen B, ou un C sen D, coma o C de `exit`.
- **`visible`**: o texto da saída sen as secuencias de control, coma di o comentario. Un CSI, `ESC [`, chega ata o seu carácter final, de `@` a `~`; un OSC, `ESC ]`, ata BEL ou ST, `ESC \`; e calquera outro ESC leva o carácter que o segue. Dos caracteres de control, quedan os saltos de liña, CR e LF. Non é un parser enteiro, coma o de `vte`, pero abonda para o que mostra PowerShell nestas probas.

| Proba | Que comproba |
|---|---|
| `the_marks_follow_the_prompts_and_the_commands` | As marcas de cada orde, co seu código e o cartafol do *prompt* seguinte: unha que vai ben, un programa que falla, un erro de PowerShell e un programa que falla despois del; unha liña baleira, Ctrl+L e Ctrl+C, que non executan nada; e `exit`. O *prompt* por defecto de PowerShell, coma era, e o que aprende o terminal de meiga. |
| `the_prompt_of_the_user_keeps_its_status_and_its_strict_mode` | Cun perfil en modo estrito e un `prompt` propio que executa un programa, coma un que lle pregunta a git a rama, o `prompt` ve o `$?` e o `$LASTEXITCODE` de verdade, o modo estrito segue, e o usuario conserva o `$LASTEXITCODE` da súa última orde. |
| `the_script_loads_once` | Cargado dúas veces, o script escribe as marcas unha soa vez. |
| `an_exit_code_that_powershell_7_turns_into_an_error_stays_the_exit_code` | Con `$PSNativeCommandUseErrorActionPreference`, o código dun programa que falla segue sendo o seu, e non −1. |
| `errors_that_stop_a_command_and_lines_that_do_not_parse_are_errors` | Un erro que para a orde, e unha liña que non se pode analizar, despois dun programa que fallou e despois dunha orde que foi ben, dan −1, e o *prompt* segue sendo o de PowerShell. |
| `a_command_that_fails_without_an_error_after_a_program_that_went_well_is_an_error` | Unha orde que falla sen deixar ningún erro en `$Error`, coma unha que ignora o seu, despois dun programa que remata con 0, dá −1, e non ese 0. |
| `a_profile_that_stops_at_each_error_keeps_its_prompt_and_its_codes` | Cun perfil que para en cada erro, os códigos e o *prompt* son os de sempre. |
| `an_execution_policy_without_scripts_leaves_powershell_as_it_was` | Coa directiva Restricted, o script non se carga, non hai marcas, e PowerShell mostra antes do seu primeiro *prompt* o mesmo ca sen el. |
| `psreadline_marks_the_errors_of_a_line_in_the_prompt_as_without_the_script` | O texto do *prompt* que PSReadLine pon en vermello mentres a liña ten un erro (`PromptText`) é o mesmo ca sen o script: `> ` co *prompt* de PowerShell, e ningún cun que executa unha orde. |
| `psreadline_reads_the_first_line_after_a_prompt_without_commands_that_fails` | Despois dun *prompt* sen ordes que falla, PSReadLine le a primeira liña, tamén cun perfil que para en cada erro. |
| `the_debugger_marks_the_prompt_of_powershell_as_without_the_script` | Parado no depurador, o *prompt* de PowerShell leva `[DBG]: ` coma sen o script, e un do usuario, non. |
| `a_constrained_language_leaves_powershell_as_it_was` | Coa linguaxe restrinxida, o script non fai nada, non hai marcas, e PowerShell mostra antes do seu primeiro *prompt* o mesmo ca sen el. |
| `without_psreadline_only_the_prompts_have_marks` | Sen PSReadLine, só os *prompts* teñen marcas, e o script non deixa ningún erro seu en `$Error`. |
| `the_console_reads_the_lines_itself_if_the_reader_of_psreadline_fails` | Se o lector de PSReadLine falla cada vez, a consola le as liñas ela mesma, coma sen o script, e só os *prompts* teñen marcas. |

Cada proba corre as PowerShell que atopa `powershells`, unha despois da outra, cada unha cos seus cartafoles; as mensaxes dos `assert` levan o nome do perfil (`{name}`), para saber cal fallou. Todas rematan con `exit 7`, e comproban que PowerShell sae con ese código.

A primeira, as marcas de cada orde:

```rust
#[test]
fn the_marks_follow_the_prompts_and_the_commands() {
    for (name, program) in powershells() {
        let folders = Folders::new("marks", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cd ..\r");
        session.prompts(2);
        session.write("cmd /c exit 3\r");
        session.prompts(3);
        // An error of PowerShell, and a program that fails after it.
        session.write("Get-Item nope\r");
        session.prompts(4);
        session.write("cmd /c exit 4\r");
        session.prompts(5);
        session.write("$x = 1\r");
        session.prompts(6);
        // An empty line, Ctrl+L, and a line that Ctrl+C cancels, run
        // nothing: their prompts come without the marks of a command.
        session.write("\r");
        session.prompts(7);
        session.write("\x0c");
        session.prompts(8);
        session.write("abc");
        session.typed("abc");
        session.write("\x03");
        session.prompts(9);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let (start, root) = (&folders.start, &folders.root);
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(0, root),
                command(3, root),
                command(-1, root),
                command(4, root),
                command(0, root),
                prompt(root),
                prompt(root),
                prompt(root),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        // The default prompt of PowerShell, as it was.
        let texts = prompt_texts(&session.output);
        assert_eq!(texts[0], format!("PS {start}>"), "{name}");
        assert_eq!(texts[1], format!("PS {root}>"), "{name}");
        let terminal = session.terminal();
        let shell = terminal.shell();
        assert_eq!(
            shell.folder(),
            Some(&Folder::Windows(root.clone())),
            "{name}"
        );
        assert_eq!(shell.mark(), Some(Mark::Output), "{name}");
        assert_eq!(shell.exit_code(), Some(0), "{name}");
    }
}
```

- **O `setup`** non leva nada máis ca o historial e as predicións.
- **As ordes**, unha cada vez, despois do seu *prompt*: `cd ..`, que vai ben e leva PowerShell ao cartafol de enriba, o da proba (`root`); `cmd /c exit 3`, un programa que remata co código 3; `Get-Item nope`, un erro de PowerShell; `cmd /c exit 4`, un programa que falla despois del, coma di o comentario: o seu código é o 4, e non −1, porque o erro xa non é novo ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), decisión 5); e `$x = 1`, que vai ben.
- **Sen orde**, coma di o outro comentario: unha liña baleira; Ctrl+L, co que PSReadLine chama outra vez a `prompt`; e unha liña, `abc`, que Ctrl+C cancela. `typed` agarda a que PowerShell mostre `abc` despois do último *prompt*, para que Ctrl+C cancele unha liña con texto. Os tres *prompts* chegan sen C nin D (decisión 6).
- **`exit 7`** leva a súa marca C, e PowerShell remata co código 7, sen D nin *prompt*.
- **As marcas**, todas e na súa orde: o primeiro *prompt*, en `start`; as cinco ordes, cos códigos 0, 3, −1, 4 e 0, e os seus *prompts*, xa en `root`; os tres *prompts* sen orde; e o C de `exit`.
- **O *prompt* por defecto de PowerShell, coma era**, coma di o comentario: `PS `, o cartafol e `>`. O script non cambia o seu texto.
- **O terminal de meiga** aprende o último cartafol, `root`, coma ruta de Windows e sen as comiñas ([`Folder::Windows`](meiga-core.md#cratesmeiga-coresrctermshell_staters)); a última marca, C (`Mark::Output`); e o código da última orde que rematou, o 0 de `$x = 1`: as liñas sen orde non o cambian.

A do *prompt* do usuario:

```rust
#[test]
fn the_prompt_of_the_user_keeps_its_status_and_its_strict_mode() {
    for (name, program) in powershells() {
        let folders = Folders::new("user", &name);
        // A prompt that runs a program, as one that asks git for the
        // branch, which changes $LASTEXITCODE.
        let setup = "Set-StrictMode -Version Latest; function prompt { $text = '[' + $? + '|' + \
                     $ExecutionContext.SessionState.PSVariable.GetValue('LASTEXITCODE', '-') + \
                     '] PS> '; cmd /c exit 5; $text };";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        session.write("Get-Item nope\r");
        session.prompts(3);
        session.write("$x = 1\r");
        session.prompts(4);
        // The strict mode of the user, which the script does not change.
        session.write("$notSet\r");
        session.prompts(5);
        session.write("$LASTEXITCODE\r");
        session.prompts(6);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        assert_eq!(
            prompt_texts(&session.output),
            [
                "[True|-] PS>",
                "[False|3] PS>",
                "[False|3] PS>",
                "[True|3] PS>",
                "[False|3] PS>",
                "[True|3] PS>",
            ],
            "{name}"
        );
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(3, start),
                command(-1, start),
                command(0, start),
                command(-1, start),
                command(0, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        // The user still has the $LASTEXITCODE of its last command, and not
        // the one of the program of its prompt.
        assert_eq!(command_outputs(&session.output)[4], "3", "{name}");
    }
}
```

- **O `setup`** é o dun perfil, coma di o comentario: `Set-StrictMode -Version Latest`, co que ler unha variábel que nunca se escribiu é un erro; e un `prompt` propio, que mostra `$?` e `$LASTEXITCODE`, ou `-` se aínda non existe, e executa un programa, `cmd /c exit 5`, coma un *prompt* que lle pregunta a git a rama, que cambia `$LASTEXITCODE`. `GetValue('LASTEXITCODE', '-')` le a variábel sen fallar en modo estrito. O texto vai en varias liñas de Rust, cunha `\` ao final de cada unha, que salta tamén os espazos do principio da seguinte; e sen comiñas dobres.
- **Os *prompts*** din `[True|-]`, antes de ningunha orde; `[False|3]`, despois de `cmd /c exit 3`; `[False|3]`, despois de `Get-Item nope`; `[True|3]`, despois de `$x = 1`; `[False|3]`, despois de `$notSet`; e `[True|3]`, despois de `$LASTEXITCODE`. O `prompt` do usuario ve o `$?` e o `$LASTEXITCODE` da súa última orde, coma sen o script, e non os do script nin os do seu propio `cmd /c exit 5`.
- **O modo estrito do usuario**, coma di o comentario: `$notSet` falla, porque o script non o apaga na sesión, e o seu D é −1.
- **As marcas**: o primeiro *prompt*, e as cinco ordes, cos códigos 3, −1, 0, −1 e 0, todas en `start`; e o C de `exit`.
- **O `$LASTEXITCODE` do usuario**, coma di o último comentario: `$LASTEXITCODE`, a quinta orde, mostra 3, o da súa última orde, e non o 5 do programa do seu *prompt*: o script devólvelle o seu despois do `prompt`.

As que cargan o script dúas veces e cambian o código dos programas:

```rust
#[test]
fn the_script_loads_once() {
    for (name, program) in powershells() {
        let folders = Folders::new("twice", &name);
        let setup = format!(". {};", single_quoted(&folders.script));
        let line = folders.command_line(&program, "", &setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [prompt(start), command(3, start), vec![C.to_owned()]].concat(),
            "{name}"
        );
    }
}

#[test]
fn an_exit_code_that_powershell_7_turns_into_an_error_stays_the_exit_code() {
    for (name, program) in powershells() {
        let folders = Folders::new("native", &name);
        // Windows PowerShell does not know it, and ignores it.
        let setup = "$PSNativeCommandUseErrorActionPreference = $true;";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [prompt(start), command(3, start), vec![C.to_owned()]].concat(),
            "{name}"
        );
    }
}
```

- **`the_script_loads_once`**: o `setup` xa carga o script, coma un perfil que o cargase el mesmo, con `.` e a ruta entre comiñas simples (`single_quoted`); despois, cárgao meiga outra vez. As marcas son as dunha soa integración: o *prompt*, a orde `cmd /c exit 3`, co código 3, e o C de `exit`, sen ningunha repetida. Sen a garda do script, a segunda carga envolvería os seus propios envoltorios, e as marcas repetiríanse ([Código › `shell-integration`](shell-integration.md#meigaps1)).
- **`an_exit_code_that_powershell_7_turns_into_an_error_stays_the_exit_code`**: o `setup` pon `$PSNativeCommandUseErrorActionPreference = $true`, co que PowerShell 7 converte o código dun programa que falla nun erro; Windows PowerShell non a coñece, e ignóraa, coma di o comentario. `cmd /c exit 3` remata igual co código 3, e non con −1 (decisión 5).

As dos erros que paran unha orde:

```rust
#[test]
fn errors_that_stop_a_command_and_lines_that_do_not_parse_are_errors() {
    for (name, program) in powershells() {
        let folders = Folders::new("stop", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        // An error that stops the command leaves an exception in $Error,
        // and not the record of an error.
        session.write("Get-Item nope -ErrorAction Stop\r");
        session.prompts(2);
        session.write("cmd /c exit 3\r");
        session.prompts(3);
        // A line that does not parse, after a program that failed and after
        // a command that went well, which leaves $? as it was.
        session.write("ls )\r");
        session.prompts(4);
        session.write("$x = 1\r");
        session.prompts(5);
        session.write("ls )\r");
        session.prompts(6);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(-1, start),
                command(3, start),
                command(-1, start),
                command(0, start),
                command(-1, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        // The default prompt of PowerShell after each of them.
        let texts = prompt_texts(&session.output);
        assert!(
            texts.iter().all(|text| *text == format!("PS {start}>")),
            "{name}: {texts:?}"
        );
    }
}

#[test]
fn a_command_that_fails_without_an_error_after_a_program_that_went_well_is_an_error() {
    for (name, program) in powershells() {
        let folders = Folders::new("ignored", &name);
        let line = folders.command_line(&program, "", "");
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 0\r");
        session.prompts(2);
        // An error that the command ignores leaves $? false, and nothing in
        // $Error; $LASTEXITCODE is still the 0 of the program before.
        session.write("Get-Item nope -ErrorAction Ignore\r");
        session.prompts(3);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(0, start),
                command(-1, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
    }
}

#[test]
fn a_profile_that_stops_at_each_error_keeps_its_prompt_and_its_codes() {
    for (name, program) in powershells() {
        let folders = Folders::new("profile", &name);
        // Windows PowerShell does not know the second one, and ignores it.
        let setup =
            "$ErrorActionPreference = 'Stop'; $PSNativeCommandUseErrorActionPreference = $true;";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("Get-Item nope\r");
        session.prompts(2);
        session.write("cmd /c exit 3\r");
        session.prompts(3);
        session.write("$x = 1\r");
        session.prompts(4);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [
                prompt(start),
                command(-1, start),
                command(3, start),
                command(0, start),
                vec![C.to_owned()],
            ]
            .concat(),
            "{name}"
        );
        let texts = prompt_texts(&session.output);
        assert!(
            texts.iter().all(|text| *text == format!("PS {start}>")),
            "{name}: {texts:?}"
        );
    }
}
```

- **`errors_that_stop_a_command_and_lines_that_do_not_parse_are_errors`**, sen nada no `setup`, proba dous casos que a primeira versión do script non trataba ben.
  - **`Get-Item nope -ErrorAction Stop`**, un erro que para a orde, deixa en `$Error` unha excepción, e non o rexistro dun erro (`ErrorRecord`), coma di o comentario. Na primeira versión, o `prompt` do script fallaba con ela, e PowerShell mostraba no seu lugar `PS>`, sen marcas; agora, o script colle o rexistro de dentro da excepción, e o seu D é −1 ([Código › `shell-integration`](shell-integration.md#meigaps1)).
  - **`ls )`**, unha liña que non se pode analizar, non executa nada, e deixa `$?` coma estaba, coma di o outro comentario: despois de `$x = 1`, verdadeiro, co que o seu D diría 0, coma o dunha orde que foi ben. O script analiza cada liña que lle devolve PSReadLine, e o D dunha que non se pode analizar é −1. A proba escríbea despois dun programa que fallou, `cmd /c exit 3`, e despois de `$x = 1`: as dúas veces, −1.
  - **As marcas**: o primeiro *prompt* e as cinco ordes, cos códigos −1, 3, −1, 0 e −1, todas en `start`; e o C de `exit`.
  - **O *prompt* por defecto de PowerShell**, despois de cada unha, coma di o último comentario: todos os textos son `PS `, o cartafol e `>`. `all` mira que o sexan todos, e, se non, a mensaxe mostra os textos.
- **`a_command_that_fails_without_an_error_after_a_program_that_went_well_is_an_error`**, da segunda revisión do código: `Get-Item nope -ErrorAction Ignore` falla, e deixa `$?` falso, pero o erro que ignora non vai a `$Error`; e `$LASTEXITCODE` aínda é o 0 de `cmd /c exit 0`, coma di o comentario. O script daba ese 0, coma se a orde fose ben; agora, un `$LASTEXITCODE` de 0 non conta, porque un programa que remata con 0 non fai fallar a orde, e o D é −1. As marcas: o primeiro *prompt*, `cmd /c exit 0` con 0, a orde que ignora o seu erro con −1, e o C de `exit`.
- **`a_profile_that_stops_at_each_error_keeps_its_prompt_and_its_codes`**: o `setup` é o dun perfil que para en cada erro, `$ErrorActionPreference = 'Stop'`, e, en PowerShell 7, tamén nos dun programa que falla, `$PSNativeCommandUseErrorActionPreference = $true`; Windows PowerShell non coñece a segunda, e ignóraa, coma di o comentario. Así, cada erro para a orde: `Get-Item nope` dá −1; `cmd /c exit 3`, 3, tamén en PowerShell 7, que converte o seu código nun erro que para a orde; e `$x = 1`, 0. E os *prompts* son todos o de PowerShell: o script funciona igual con esa preferencia na sesión.

A da directiva de execución:

```rust
#[test]
fn an_execution_policy_without_scripts_leaves_powershell_as_it_was() {
    for (name, program) in powershells() {
        let folders = Folders::new("policy", &name);
        let prompt = format!("PS {}>", folders.start);
        // What PowerShell shows before its first prompt with that policy,
        // without the script and with it: PowerShell 7, for example, cannot
        // load PSReadLine, and says so.
        let mut before = Vec::new();
        for line in [
            folders.plain_line(&program, "-ExecutionPolicy Restricted"),
            folders.command_line(&program, "-ExecutionPolicy Restricted", ""),
        ] {
            let mut session = Session::start(&line, &folders.start);
            session.wait(&prompt, |session| {
                visible(&session.output).contains(&prompt)
            });
            session.write("cmd /c exit 3\r");
            session.wait("the second prompt", |session| {
                visible(&session.output).matches(&prompt).count() >= 2
            });
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {line}");
            assert_eq!(session.marks(), Vec::<String>::new(), "{name}: {line}");
            let text = visible(&session.output);
            before.push(text[..text.find(&prompt).unwrap()].to_owned());
        }
        assert_eq!(before[0], before[1], "{name}");
    }
}
```

- **Restricted** non deixa executar ningún script, tampouco o de meiga. Vai na liña de comandos (`-ExecutionPolicy Restricted`, nos `options`), só para esa PowerShell: a proba non cambia a do equipo.
- **Dúas veces**: sen o script (`plain_line`) e con el (`command_line`), coas mesmas ordes de antes. Sen marcas, as esperas miran o texto visíbel: o *prompt* por defecto, `PS `, o cartafol onde empeza e `>`; e, despois de `cmd /c exit 3`, ese *prompt* dúas veces. `matches` dá as aparicións dun texto, e `count` cóntaas.
- **Ningunha marca**, coas dúas liñas: o script non se cargou. E PowerShell remata co código 7.
- **O mesmo antes do primeiro *prompt***: o texto visíbel ata el é o mesmo sen o script e con el, coma di o comentario. PowerShell 7, por exemplo, non pode cargar PSReadLine con esa directiva, e dío nas dúas: o `try { … } catch {}` cala o erro do script, e o usuario non ve nada máis ca sen meiga (decisión 2).

A do texto do *prompt* que PSReadLine pon en vermello:

```rust
#[test]
fn psreadline_marks_the_errors_of_a_line_in_the_prompt_as_without_the_script() {
    for (name, program) in powershells() {
        // The prompt of PowerShell, without commands, and one with them.
        for (setup, expected) in [
            ("", "> "),
            ("function prompt { (Get-Location).Path + '! ' };", ""),
        ] {
            let folders = Folders::new("prompttext", &name);
            let mut said = Vec::new();
            for line in [
                folders.plain_line_with(&program, "", setup),
                folders.command_line(&program, "", setup),
            ] {
                let mut session = Session::start(&line, &folders.start);
                session.wait("the prompt", |session| {
                    visible(&session.output).trim_end().ends_with(['>', '!'])
                });
                // The text that PSReadLine turns red while the line has an
                // error, which it takes from the prompt.
                session.write(
                    "'Prompt' + 'Text=[' + ((Get-PSReadLineOption).PromptText -join '|') + ']'\r",
                );
                session.wait("PromptText", |session| {
                    visible(&session.output).contains("PromptText=[")
                });
                session.write("exit 7\r");
                assert_eq!(session.end(), Some(7), "{name}: {line}");
                let text = visible(&session.output);
                let start = text.find("PromptText=[").unwrap() + "PromptText=[".len();
                said.push(text[start..start + text[start..].find(']').unwrap()].to_owned());
            }
            assert_eq!(said, [expected, expected], "{name}: {setup}");
        }
    }
}
```

- **`PromptText`**: o final do *prompt*, que PSReadLine pon en vermello mentres a liña ten un erro, coma di o comentario. Se ninguén llo deu, PSReadLine cólleo a primeira vez que le unha liña, dun *prompt* sen ordes, coma o de PowerShell: desde o seu último carácter que non é un espazo, `> `. Dun *prompt* que executa ordes non colle nada. Co script, o *prompt* xa é o do script, que executa ordes, así que o script cólleo el, do *prompt* dos perfís, xusto antes da primeira liña que le PSReadLine, coma o collería PSReadLine ([Código › `shell-integration`](shell-integration.md#meigaps1)).
- **Dous *prompts***, coma di o outro comentario: o de PowerShell, sen nada no `setup`, do que PSReadLine colle `> `; e un do usuario, `(Get-Location).Path + '! '`, cunha orde, `Get-Location`, do que non colle nada: un texto baleiro.
- **Sen o script e con el**, co mesmo `setup` (`plain_line_with` e `command_line`), PSReadLine ten que dicir o mesmo, o esperado, as dúas veces.
- **Como o le.** Sen o script non hai marcas: a proba agarda a que o texto visíbel remate, sen os brancos do final (`trim_end`), en `>` ou en `!`, o final dos dous *prompts*. Despois escribe unha orde que mostra `PromptText=[`, o texto e `]`: en PSReadLine, `PromptText` é unha lista de textos, que `-join '|'` xunta nun. `'Prompt' + 'Text=['` vai en dous anacos para que `PromptText=[` só apareza na saída da orde, e non no eco do que se teclea, e `wait` agarda por el. Despois de `exit 7`, a proba colle o texto entre `PromptText=[` e o `]` seguinte.
- **`Folders::new`** vai dentro do bucle dos `setup`: cada un ten cartafoles novos, co mesmo nome, porque os do anterior xa se borraron ao irse.

A dun *prompt* sen ordes que falla:

```rust
#[test]
fn psreadline_reads_the_first_line_after_a_prompt_without_commands_that_fails() {
    for (name, program) in powershells() {
        // Also in a profile that stops at each error.
        for stop in ["", "$ErrorActionPreference = 'Stop';"] {
            let folders = Folders::new("failing", &name);
            let setup = format!("{stop} function prompt {{ 'PS ' + 1 / $null + '> ' }};");
            let line = folders.command_line(&program, "", &setup);
            let mut session = Session::start(&line, &folders.start);
            // What PowerShell shows when the prompt fails.
            session.wait("PS>", |session| visible(&session.output).contains("PS>"));
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {stop}");
            // PSReadLine keeps in its history the lines that it reads.
            let history = fs::read_to_string(&folders.history).unwrap_or_default();
            assert_eq!(
                history.lines().collect::<Vec<_>>(),
                ["exit 7"],
                "{name}: {stop}"
            );
        }
    }
}
```

- **O *prompt***, `'PS ' + 1 / $null + '> '`, non ten ordes nin chamadas a métodos, así que o script o executa para coller o seu final antes da primeira liña; e falla, porque divide entre cero (`$null` vale 0). Cando o `prompt` falla, PowerShell mostra `PS>`, e a proba agarda por el no texto visíbel.
- **Os dous perfís**, coma di o comentario: un sen nada máis, e outro con `$ErrorActionPreference = 'Stop'`, co que o erro dun método detén tamén a función que o chama. O `catch` do script cala o erro nos dous ([Código › `shell-integration`](shell-integration.md#meigaps1)). Sen el, co segundo, o `PSConsoleHostReadLine` do script fallaría, e a consola lería a liña ela mesma, sen PSReadLine.
- **O historial**: PSReadLine garda cada liña que le no arquivo do historial, o da proba (`Folders`), coma di o outro comentario; a consola, non. Se PSReadLine leu `exit 7`, o arquivo ten esa liña e ningunha máis: `unwrap_or_default` le un arquivo que non existe coma baleiro.
- **Só co script**: sen el, PSReadLine fallaría nese *prompt*, cunha longa mensaxe de erro, e a consola lería a liña ela mesma.

A do depurador:

```rust
#[test]
fn the_debugger_marks_the_prompt_of_powershell_as_without_the_script() {
    for (name, program) in powershells() {
        // Only the prompt of PowerShell: not one of the user.
        for (setup, normal, stopped) in [
            ("", "PS {start}>", "[DBG]: PS {start}>>"),
            ("function prompt { 'mine> ' };", "mine>", "mine>"),
        ] {
            let folders = Folders::new("debugger", &name);
            let line = folders.command_line(&program, "", setup);
            let mut session = Session::start(&line, &folders.start);
            session.prompts(1);
            // Windows PowerShell only stops in a script block.
            session.write("& { Wait-Debugger; 1 }\r");
            session.prompts(2);
            session.write("c\r");
            session.prompts(3);
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}");
            let start = &folders.start;
            let normal = normal.replace("{start}", start);
            let stopped = stopped.replace("{start}", start);
            assert_eq!(
                prompt_texts(&session.output),
                [normal.clone(), stopped, normal],
                "{name}: {setup}"
            );
        }
    }
}
```

- **`[DBG]: `**: parado no depurador, PowerShell pon esa marca diante do seu propio *prompt*, e non diante dun do usuario; e o seu *prompt*, aniñado, leva un `>` máis. Co script, a función `prompt` xa é outra, así que o script pon el a marca, cando o *prompt* dos perfís era o de PowerShell e o depurador está parado ([Código › `shell-integration`](shell-integration.md#meigaps1)).
- **Dous *prompts***, coma di o comentario: o de PowerShell, sen nada no `setup`, que leva a marca; e un do usuario, `mine> `, que non a leva.
- **`& { Wait-Debugger; 1 }`** para no depurador dentro dun bloque de script, porque Windows PowerShell só para nun bloque, coma di o outro comentario. O *prompt* do depurador é o segundo; `c`, *continue*, fai seguir o bloque, que remata, e o terceiro *prompt* é o normal outra vez.
- **Os textos dos tres *prompts***: co de PowerShell, `PS `, o cartafol e `>`; `[DBG]: PS `, o cartafol e `>>`; e outra vez o primeiro. Co do usuario, `mine>` as tres veces. `replace` pon o cartafol nos textos esperados.

A da linguaxe restrinxida:

```rust
#[test]
fn a_constrained_language_leaves_powershell_as_it_was() {
    for (name, program) in powershells() {
        let folders = Folders::new("constrained", &name);
        let setup = "$ExecutionContext.SessionState.LanguageMode = 'ConstrainedLanguage';";
        let prompt = format!("PS {}>", folders.start);
        // What PowerShell shows before its first prompt, without the script
        // and with it.
        let mut before = Vec::new();
        for line in [
            folders.plain_line_with(&program, "", setup),
            folders.command_line(&program, "", setup),
        ] {
            let mut session = Session::start(&line, &folders.start);
            session.wait(&prompt, |session| {
                visible(&session.output).contains(&prompt)
            });
            session.write("cmd /c exit 3\r");
            session.wait("the second prompt", |session| {
                visible(&session.output).matches(&prompt).count() >= 2
            });
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {line}");
            assert_eq!(session.marks(), Vec::<String>::new(), "{name}: {line}");
            let text = visible(&session.output);
            before.push(text[..text.find(&prompt).unwrap()].to_owned());
        }
        assert_eq!(before[0], before[1], "{name}");
    }
}
```

- **A linguaxe restrinxida** (`ConstrainedLanguage`), a que pode impoñer unha directiva de control de aplicacións dunha empresa, só deixa parte da linguaxe de PowerShell, sen os métodos de .NET que chama o script: nela, o script non fai nada, coma di a súa cabeceira ([Código › `shell-integration`](shell-integration.md#meigaps1)). O `setup` ponna antes do script.
- **Coma a da directiva de execución**: sen o script (`plain_line_with`, co mesmo `setup`) e con el; as esperas miran o *prompt* por defecto no texto visíbel; non hai ningunha marca; e o que mostra PowerShell antes do seu primeiro *prompt* é o mesmo nas dúas liñas: o script non deixa ningún erro.

A de PowerShell sen PSReadLine:

```rust
#[test]
fn without_psreadline_only_the_prompts_have_marks() {
    for (name, program) in powershells() {
        let folders = Folders::new("noreadline", &name);
        // Without the errors of the commands before the script, as the one
        // of -PredictionSource in Windows PowerShell.
        let setup = "Remove-Module PSReadLine; $Error.Clear();";
        let line = folders.command_line(&program, "", setup);
        let mut session = Session::start(&line, &folders.start);
        session.prompts(1);
        session.write("cmd /c exit 3\r");
        session.prompts(2);
        // The script leaves no error of its own in $Error.
        session.write("'Errors: ' + $Error.Count\r");
        session.prompts(3);
        session.write("exit 7\r");
        assert_eq!(session.end(), Some(7), "{name}");
        let start = &folders.start;
        assert_eq!(
            session.marks(),
            [prompt(start), prompt(start), prompt(start)].concat(),
            "{name}"
        );
        assert!(visible(&session.output).contains("Errors: 0"), "{name}");
    }
}
```

- **`Remove-Module PSReadLine`** quita PSReadLine antes do script: sen el, non hai `PSConsoleHostReadLine`, e o script só envolve o `prompt`. E **`$Error.Clear()`** baleira despois a lista dos erros, coma di o comentario: as ordes de antes do script deixan nela os seus, coma o de `-PredictionSource`, que o PSReadLine de Windows PowerShell non ten, aínda que os cale o seu `try` (`setup`, máis arriba).
- **Os erros do script**, coma di o outro comentario: despois de `cmd /c exit 3`, a orde `'Errors: ' + $Error.Count` mostra cantos erros hai, e ten que mostrar `Errors: 0`: o script non deixa ningún seu en `$Error`, tampouco sen PSReadLine.
- **As marcas** son as de tres *prompts*, A, o cartafol e B, sen o C nin o D de `cmd /c exit 3` nin da orde dos erros, nin o C de `exit`: sen PSReadLine, o script non sabe cando corre unha orde (decisión 9).

A dun lector de PSReadLine que falla:

```rust
#[test]
fn the_console_reads_the_lines_itself_if_the_reader_of_psreadline_fails() {
    for (name, program) in powershells() {
        // A reader that fails each time, as PSReadLine can: with a method
        // that throws, as PSReadLine, and with an error of its own.
        for setup in [
            "function PSConsoleHostReadLine { [IO.File]::ReadAllText('') };",
            "function PSConsoleHostReadLine { throw 'meiga' };",
        ] {
            let folders = Folders::new("reader", &name);
            let line = folders.command_line(&program, "", setup);
            let mut session = Session::start(&line, &folders.start);
            session.prompts(1);
            session.write("cmd /c exit 3\r");
            session.prompts(2);
            session.write("exit 7\r");
            assert_eq!(session.end(), Some(7), "{name}: {setup}");
            // As without PSReadLine: only the prompts have marks.
            let start = &folders.start;
            assert_eq!(
                session.marks(),
                [prompt(start), prompt(start)].concat(),
                "{name}: {setup}"
            );
        }
    }
}
```

- **Un lector que falla cada vez**, coma pode fallar PSReadLine: hai un erro aberto, co *mutex* do historial, no que o seu `ReadLine` falla en cada liña. O `setup` substitúe a función `PSConsoleHostReadLine` de PSReadLine por unha que falla, antes do script, coma di o comentario: unha que chama a un método de .NET que lanza unha excepción, coma o fai PSReadLine (`ReadAllText` dunha ruta baleira), e outra que lanza o seu propio erro (`throw`).
- **Sen o script,** a consola le entón as liñas ela mesma, sen PSReadLine. Co envoltorio da primeira versión do script, a chamada a ese lector fallaba só nesa liña do script, e o envoltorio devolvía un `$null`, que a consola toma coma Ctrl+C: mostraba o *prompt* outra vez, e outra, sen ler nunca, ata que a proba paraba ao encher `MAX_OUTPUT`. Agora, o envoltorio non devolve nada se a chamada falla, e a consola le a liña ela mesma ([Código › `shell-integration`](shell-integration.md#meigaps1)).
- **As marcas** son coma en `without_psreadline_only_the_prompts_have_marks`: só as dos *prompts*, eiquí dous, porque o envoltorio non chega a saber cando corre unha orde.

Cargo corre as catorce en paralelo. Coas dúas PowerShell, a maioría arranca dúas sesións, unha despois da outra; a da directiva, a do *prompt* que falla, a do lector que falla, a do depurador e a da linguaxe restrinxida, catro; e a do texto do *prompt*, oito. Corren tamén na CI, con `cargo test`, coas dúas PowerShell (decisión 10).

## `crates/meiga-win/tests/cmd.rs`

Desde a subfase 4.3. Probas de integración coma as de [`tests/powershell.rs`](#cratesmeiga-wintestspowershellrs), que usan o crate só pola súa API pública, co Windows de verdade, para a integración de cmd ([ADR 0034](../adr/0034-a-integracion-de-cmd.md), decisión 5; [Tecnoloxías › A integración de cmd noutros programas](../tecnoloxias.md#70-a-integración-de-cmd-noutros-programas)). Corren o cmd de Windows co `PROMPT` que lle dá meiga, no ConPTY empaquetado e co contorno das tabs de meiga, e miran as marcas que escribe ese `PROMPT` arredor de cada *prompt*, co cartafol, e o que aprende delas o terminal de meiga, coma di o comentario do arquivo. Miran tamén que o *prompt* do usuario se ve igual entre as marcas, e que o de meiga, nun meiga arrancado desde unha tab de cmd, queda como está; que un `PROMPT` que xa di o cartafol, coma a receita do Windows Terminal, recibe só as marcas do *prompt*; que un script que lle engade texto ao `PROMPT`, coma o dun contorno virtual de Python, conserva as marcas; que un cmd lanzado dentro da tab di tamén o seu cartafol; e que un lote con `echo on` mostra o *prompt*, coas súas marcas, antes de cada liña, e un con `echo off`, non.

Van en `meiga-win` polo mesmo ca as de PowerShell: necesitan o seu ConPTY e a súa detección das shells, e o que dá `meiga-core`, o `PROMPT` e o terminal. O que proban é o que fai meiga: o `PROMPT` de [`shell::cmd_prompt`](meiga-core.md#cratesmeiga-coresrcshellrs), no contorno das tabs, e o escáner que le as súas marcas ([Código › meiga-core › `scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)). Non pasan polas shells nin pola sesión do programa, `meiga`, que é só un executábel: fan elas mesmas o contorno, coma o fan as shells e a sesión ([Código › meiga › `load`](meiga.md#ler-e-atopar-load) e [› `start`](meiga.md#start-lanzar-o-programa)). Que a sesión pon o `PROMPT` no contorno de cmd próbao unha proba de [`session.rs`](meiga.md#cratesmeigasrcsessionrs); e as tabs e a xanela, [`check-shell.ps1`](ferramentas.md#toolscheck-shellps1).

```rust
//! Runs cmd with the shell integration of meiga (ADR 0034) in the ConPTY of
//! meiga, with the environment that meiga gives it: the marks that its
//! `PROMPT` writes around each prompt, with the folder, and what the
//! terminal of meiga learns from them.
//!
//! Each session is the one of the profile of cmd with `/d`, which leaves out
//! the commands of the AutoRun of the registry, as a test has to, and with
//! the `PROMPT` that meiga makes from the one of the user, or from none. It
//! starts in a folder with quotes, an accent and the characters that cmd
//! reads in its own way: `;`, `$`, `%`, `^`, `(`, `)` and `!`.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::environment;
use meiga_core::geometry::GridSize;
use meiga_core::profile::COMMAND_PROMPT;
use meiga_core::shell;
use meiga_core::term::{Folder, Mark, Terminal};
use meiga_win::conpty::{Command, Conpty, Input, Output, Pty};
use meiga_win::{Error, profiles};
```

- **O comentario do arquivo** di que é cada sesión: a do perfil de cmd que atopa meiga, con `/d`, que deixa fóra as ordes do AutoRun do rexistro, coma ten que facer unha proba, que non pode depender do equipo; e co `PROMPT` que meiga fai co do usuario, ou sen ningún. Empeza nun cartafol con comiñas, un acento e os caracteres que cmd le á súa maneira: `;`, `$`, `%`, `^`, `(`, `)` e `!`.
- **As importacións** son as de `tests/powershell.rs`, co nome do perfil de cmd, `COMMAND_PROMPT`, en vez dos das PowerShell. De `shell` usan `cmd_prompt` e `PROMPT`; non hai ningún script que incluír.

```rust
/// How long a test waits for cmd at most, at each step.
const TIMEOUT: Duration = Duration::from_secs(60);

const SIZE: GridSize = GridSize::new(120, 30);

/// The most output that a session can show: no test needs so much.
const MAX_OUTPUT: usize = 1 << 20;

/// The most characters of the output that a failure shows.
const MAX_SHOWN: usize = 20_000;

/// The marks of the prompt, as the `PROMPT` of meiga writes them.
const A: &str = "133;A";
const B: &str = "133;B";

/// The marks of a prompt in each of `paths`, one after the other: A, the
/// folder and B.
fn prompts(paths: &[&str]) -> Vec<String> {
    paths
        .iter()
        .flat_map(|path| [A.to_owned(), format!("9;9;\"{path}\""), B.to_owned()])
        .collect()
}
```

- **`TIMEOUT`**, **`SIZE`**, **`MAX_OUTPUT`** e **`MAX_SHOWN`** son os de `tests/powershell.rs`: o que agarda unha proba por cmd, como moito, en cada paso, 60 s; a pseudoconsola, de 120 × 30; o máximo que pode mostrar unha sesión, 1 MiB, que ningunha proba necesita, coma di o comentario; e os caracteres da saída que mostra unha proba que falla.
- **As marcas**, coma as escribe o `PROMPT` de meiga, coma di o comentario: `A` e `B`, as do *prompt*, que empeza e remata. Non hai C nin D: cmd non os escribe.
- **`prompts`**: as marcas dun *prompt* en cada unha das rutas, unha despois da outra, coma di o comentario: A, o cartafol en OSC 9;9, entre comiñas, coma o escribe o `PROMPT` de meiga, e B. `flat_map` pon as tres de cada ruta, na súa orde, nunha soa lista. Cada proba compara con ela a lista enteira das marcas dunha sesión.

```rust
/// The ConPTY that tools\fetch-conpty.ps1 extracts to <target>\conpty: a
/// folder above this test program, which runs from <target>\debug\deps.
fn bundled() -> Conpty {
    let exe = env::current_exe().unwrap();
    let folder = exe
        .ancestors()
        .map(|folder| folder.join("conpty"))
        .find(|folder| folder.join("conpty.dll").is_file())
        .expect("the ConPTY of meiga is not in the target folder: run tools\\fetch-conpty.ps1");
    Conpty::bundled(&folder).unwrap()
}

/// The command line of the profile of cmd that meiga finds, with `/d`.
fn cmd() -> String {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let profile = profiles::detect(&environment, &system)
        .into_iter()
        .find(|profile| profile.name == COMMAND_PROMPT)
        .unwrap();
    format!("{} /d", profile.command)
}

/// The environment of the tabs of cmd: the one of the tabs of meiga, with
/// `user` as the `PROMPT` of the user, or without one, and then the `PROMPT`
/// that meiga gives cmd from it, if it gives one.
fn environment(user: Option<&str>) -> Vec<u16> {
    let mut environment = profiles::environment();
    environment::prepare(&mut environment, env!("CARGO_PKG_VERSION"));
    match user {
        Some(prompt) => environment.set(shell::PROMPT, prompt),
        None => environment.remove(shell::PROMPT),
    }
    if let Some(prompt) = shell::cmd_prompt(user) {
        environment.set(shell::PROMPT, &prompt);
    }
    environment.block()
}
```

- **`bundled`** é o de `tests/conpty.rs` e `tests/powershell.rs`: o ConPTY empaquetado, o que leva meiga, en `target\conpty\`.
- **`cmd`**: a liña de comandos do perfil de cmd que atopa meiga, con `/d`, coma di o comentario: a propia detección de meiga, [`profiles::detect`](#cratesmeiga-winsrcprofilesrs), co contorno e o cartafol do sistema do programa da proba, e, dos perfís que dá, o Command Prompt, que ten calquera Windows; `unwrap` fai fallar a proba se non o atopa. A súa liña é a ruta completa de `cmd.exe` no cartafol do sistema, coma `C:\WINDOWS\system32\cmd.exe`. `/d` deixa fóra o AutoRun, que podería cambiar o *prompt*; meiga non llo pon ao seu perfil: no equipo do usuario, o AutoRun é del.
- **`environment`**: o contorno das tabs de cmd, coma di o comentario: o do programa da proba, coas variábeis dun terminal de [`environment::prepare`](meiga-core.md#cratesmeiga-coresrcenvironmentrs), coma o das tabs de meiga; con `user` coma o `PROMPT` do usuario, ou sen ningún, aínda que o programa da proba teña un, coma cando as probas corren desde cmd; e, despois, o `PROMPT` que lle dá meiga a cmd, o de [`shell::cmd_prompt`](meiga-core.md#cratesmeiga-coresrcshellrs), se dá un, coma o pon a sesión: o do usuario coas marcas que aínda non escribe. Se non dá ningún, porque o do usuario xa as escribe todas, queda o do usuario, coma nas tabs de meiga. `block` fai o bloque do contorno.

```rust
/// `folder` with the long names of its folders, as cmd shows it: the
/// temporary folder can have a short one, as in CI (`RUNNER~1`).
fn long(folder: &Path) -> PathBuf {
    let canonical = fs::canonicalize(folder).unwrap();
    let text = canonical.to_str().unwrap();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
}

/// The folders of a session, which go away with it: the one of the test,
/// and the one where cmd starts, inside it, with its folder `sub`.
struct Folders {
    root: String,
    start: String,
    sub: String,
}

impl Folders {
    fn new(test: &str) -> Self {
        let root = env::temp_dir().join(format!("meiga-cmd-{}-{test}", process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let root = long(&root);
        let start = root.join("start ‘á’ a;b $c %d% ^e (f) !g!");
        fs::create_dir_all(start.join("sub")).unwrap();
        let text = |path: &Path| path.to_str().unwrap().to_owned();
        Self {
            sub: text(&start.join("sub")),
            start: text(&start),
            root: text(&root),
        }
    }

    /// Writes the batch file `name` in the folder where cmd starts.
    fn batch(&self, name: &str, lines: &str) {
        fs::write(Path::new(&self.start).join(name), lines).unwrap();
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
```

- **`long`** é a de `tests/powershell.rs`, coma di o comentario: a ruta cos nomes longos dos seus cartafoles, coma a mostra cmd, en OSC 9;9 e no *prompt*, porque o cartafol temporal pode ter un curto, coma na CI (`RUNNER~1`).
- **`Folders`**: os cartafoles dunha sesión, que se van con ela, coma di o comentario: o da proba, `root`, e, dentro del, o cartafol onde empeza cmd, `start`, co seu cartafol `sub`. `start` chámase `start ‘á’ a;b $c %d% ^e (f) !g!`: as comiñas tipográficas e o acento teñen que chegar tal cal por OSC 9;9; e os outros son os caracteres que cmd le á súa maneira nas ordes, coma di o comentario do arquivo: `;` separa os argumentos, `%d%` sería unha variábel, `^` escapa o carácter seguinte, `(` e `)` agrupan ordes, e `!g!` sería unha variábel coa expansión atrasada. En `$P`, cmd escribe o cartafol tal cal, e o escáner de meiga cólleo enteiro, tamén co `;`, que corta a ruta no Windows Terminal ([Tecnoloxías › A integración de cmd noutros programas](../tecnoloxias.md#70-a-integración-de-cmd-noutros-programas)).
- **`new`** fai os cartafoles dunha proba, `test`, no cartafol temporal do sistema, co identificador do proceso e o nome da proba no seu nome, coma en `tests/powershell.rs`, pero sen versión: só hai un cmd. Antes, borra os que quedasen dunha execución anterior co mesmo nome; despois, crea o da proba, colle o seu nome longo, e crea `start` e `sub` dunha vez. `text`, unha *closure*, pasa unha ruta a `String`.
- **`batch`** escribe un lote, `name`, coas súas liñas, no cartafol onde empeza cmd, coma di o seu comentario.
- **`Drop`** borra o cartafol da proba, con todo o de dentro, cando se destrúe `Folders`, ao final de cada proba, tamén se falla. `let _ =` ignora o erro.

```rust
enum Event {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
}

/// Sends what the session shows to the test.
struct Channel(Sender<Event>);

impl Output for Channel {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        let _ = self.0.send(Event::Received(bytes.to_vec()));
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        let _ = self.0.send(Event::Ended(exit_code));
    }

    fn failed(&mut self, error: Error) {
        let _ = self.0.send(Event::Failed(error));
    }
}

/// A cmd in the ConPTY of meiga, and what it has shown.
struct Session {
    pty: Pty,
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The exit code of cmd, once it ended.
    ended: Option<Option<u32>>,
}
```

```rust
impl Session {
    /// Runs cmd in `folder`, with `environment`, an environment block.
    fn start(folder: &str, environment: &[u16]) -> Self {
        let line = cmd();
        let command = Command {
            line: &line,
            folder: Some(folder),
            preferred: None,
            environment: Some(environment),
        };
        let (sender, events) = mpsc::channel();
        let pty = bundled().spawn(&command, SIZE, Channel(sender)).unwrap();
        Self {
            pty,
            events,
            output: Vec::new(),
            ended: None,
        }
    }

    fn write(&self, text: &str) {
        self.pty.write(text.as_bytes());
    }

    /// Waits until `ready` says that cmd has shown `what`.
    fn wait(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !ready(self) {
            let failed = |session: &Self, why: &str| -> ! {
                let output = String::from_utf8_lossy(&session.output);
                let shown: String = output.chars().take(MAX_SHOWN).collect();
                panic!("{why} while waiting for {what}; cmd showed {shown:?}")
            };
            if self.ended.is_some() {
                failed(self, "cmd ended");
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                failed(self, "time passed");
            }
            if self.output.len() > MAX_OUTPUT {
                failed(self, "cmd wrote too much");
            }
            match self.events.recv_timeout(left) {
                Ok(Event::Received(bytes)) => self.output.extend(bytes),
                Ok(Event::Ended(code)) => self.ended = Some(code),
                Ok(Event::Failed(error)) => failed(self, &format!("cmd failed: {error}")),
                Err(_) => failed(self, "time passed"),
            }
        }
    }

    /// Waits until cmd has shown `count` prompts in all, by their marks B.
    fn prompts(&mut self, count: usize) {
        self.wait(&format!("{count} prompts"), |session| {
            session.marks().iter().filter(|mark| *mark == B).count() >= count
        });
    }

    /// Types `line` and Enter, and waits for the prompt after it, the
    /// prompt number `count`.
    fn run(&mut self, line: &str, count: usize) {
        self.write(&format!("{line}\r"));
        self.prompts(count);
    }

    /// Waits for the end of cmd, and returns its exit code.
    fn end(&mut self) -> Option<u32> {
        self.wait("its end", |session| session.ended.is_some());
        self.ended.unwrap()
    }

    fn marks(&self) -> Vec<String> {
        marks(&self.output)
    }

    /// What the terminal of meiga learns from the session.
    fn terminal(&self) -> Terminal {
        let mut terminal = Terminal::new(SIZE);
        terminal.feed(&self.output);
        terminal
    }
}
```

- **`Event`**, **`Channel`** e **`Session`** son os de `tests/powershell.rs`, cun cmd en vez dunha PowerShell, coma din os comentarios.
- **`start`** corre cmd, coa liña de `cmd`, en `folder`, co contorno `environment`, un bloque, coma di o comentario: un `Command` coa liña, o cartafol e o bloque, e desde a 4.5 sen cartafol preferido, nunha sesión do ConPTY empaquetado, de `SIZE`. Ao contrario ca en `tests/powershell.rs`, o contorno dállo cada proba, con ou sen o `PROMPT` do usuario.
- **`write`**, **`wait`**, **`prompts`**, **`end`**, **`marks`** e **`terminal`** son os de `tests/powershell.rs`: `write` escribe na entrada da sesión, coma as teclas dunha tab, onde `\r` é Intro; `wait` agarda ata que cmd mostre algo, e fai fallar a proba se cmd remata, se pasa o prazo ou se escribe de máis, coa saída que levaba; `prompts` agarda ata o *prompt* número `count`, que conta polas súas marcas B; `end`, ata o fin de cmd, e devolve o seu código; `marks` dá as marcas da saída; e `terminal`, o que aprende dela o terminal de meiga.
- **`run`**, nova: teclea `line` e Intro, e agarda o *prompt* de despois, o número `count`, coma di o seu comentario. Cada orde dunha proba vai así.

```rust
/// The marks of the shell integration in `output`, in their order: what
/// OSC 133 and OSC 9;9 say, as `133;A` or `9;9;"C:\a"`.
fn marks(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]")
        .skip(1)
        .map(|osc| osc.split(['\x07', '\x1b']).next().unwrap_or_default())
        .filter(|osc| osc.starts_with("133;") || osc.starts_with("9;9;"))
        .map(str::to_owned)
        .collect()
}

/// The text of each prompt in `output`, between its marks A and B, with
/// `\n` between its lines.
fn prompt_texts(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]133;A")
        .skip(1)
        .filter_map(|part| part.split_once("\x1b]133;B"))
        .map(|(prompt, _)| visible(prompt.as_bytes()).replace('\r', ""))
        .collect()
}

/// The text of `output` without its control sequences: CSI, OSC and the
/// other escapes, and the control characters but the line breaks.
fn visible(output: &[u8]) -> String {
    let output = String::from_utf8_lossy(output);
    let mut text = String::new();
    let mut chars = output.chars();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                // Parameters, and a final character from @ to ~.
                Some('[') => {
                    let _ = chars.by_ref().find(|c| ('@'..='~').contains(c));
                }
                // Up to BEL or ST.
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\r' | '\n' => text.push(c),
            c if c.is_control() => {}
            c => text.push(c),
        }
    }
    text
}
```

- **`marks`** e **`visible`** son as de `tests/powershell.rs`: as marcas da integración na saída, na súa orde, coma `133;A` ou `9;9;"C:\a"`, e o texto da saída sen as súas secuencias de control.
- **`prompt_texts`**: o texto de cada *prompt*, entre as súas marcas A e B, sen as secuencias de control, coma en `tests/powershell.rs`; pero, coma di o comentario, con `\n` entre as súas liñas, sen os CR (`replace`), e sen quitar os brancos dos extremos: un *prompt* de cmd pode ter dúas liñas, con `$_`, ou rematar nun espazo.

| Proba | Que comproba |
|---|---|
| `the_folder_follows_cd_pushd_and_popd_and_the_marks_follow_the_prompts` | O cartafol de cada *prompt*, despois de `cd`, `pushd`, `popd` e `cd \`, nun cartafol cos caracteres que cmd le á súa maneira; sen C nin D, tamén despois dunha liña baleira e dun programa que falla; o *prompt* de cmd, coma era; o código co que remata cmd; e o que aprende o terminal de meiga. |
| `the_prompt_of_the_user_shows_as_it_was_between_the_marks` | Un *prompt* do usuario en dúas liñas, e outro con cores, un `$` e espazos, vense igual entre as marcas; e o de meiga, nun meiga arrancado desde unha tab de cmd, queda como está: as marcas, unha vez. |
| `a_prompt_with_the_folder_of_windows_terminal_gets_only_the_marks_of_the_prompt` | A receita do cartafol do Windows Terminal recibe só as marcas A e B, e o seu cartafol, sen comiñas, non se repite; o terminal de meiga cólleo enteiro, tamén co seu `;`. |
| `a_script_that_adds_to_the_prompt_keeps_the_marks` | Un script que lle engade texto ao `PROMPT`, coma o `activate.bat` dun contorno virtual de Python, conserva as marcas, despois do seu texto. |
| `a_cmd_inside_the_tab_tells_its_folder_with_the_same_prompt` | Un cmd lanzado dentro da tab herda o `PROMPT`, e di tamén o seu cartafol; ao saír del, o primeiro segue no seu. |
| `a_batch_with_echo_on_shows_the_prompt_before_each_line_and_one_with_echo_off_does_not` | Un lote con `echo on` mostra o *prompt*, coas súas marcas, antes de cada liña, e o cartafol segue o lote; un con `echo off`, ningún. |

Cada proba empeza no cartafol `start` dos seus `Folders`, sae con `exit`, e comproba o código co que remata cmd.

A primeira, o cartafol de cada *prompt*:

```rust
#[test]
fn the_folder_follows_cd_pushd_and_popd_and_the_marks_follow_the_prompts() {
    let folders = Folders::new("cd");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    session.run("cd sub", 2);
    session.run("cd ..", 3);
    session.run("pushd ..", 4);
    session.run("popd", 5);
    session.run(r"cd \", 6);
    // An empty line, and a program that fails: neither C nor D, which cmd
    // cannot tell.
    session.run("", 7);
    session.run("cmd /d /c exit 3", 8);
    session.write("exit\r");
    // cmd ends with the code of the last command, as without the marks.
    assert_eq!(session.end(), Some(3));
    let drive = &folders.start[..3];
    assert_eq!(drive.get(1..), Some(r":\"));
    let (start, sub, root) = (&*folders.start, &*folders.sub, &*folders.root);
    assert_eq!(
        session.marks(),
        prompts(&[start, sub, start, root, start, drive, drive, drive])
    );
    // What cmd showed: its prompt, as without the marks.
    assert_eq!(
        prompt_texts(&session.output)[..3],
        [format!("{start}>"), format!("{sub}>"), format!("{start}>")]
    );
    let terminal = session.terminal();
    let shell = terminal.shell();
    assert_eq!(shell.folder(), Some(&Folder::Windows(drive.to_owned())));
    assert_eq!(shell.mark(), Some(Mark::Command));
    assert_eq!(shell.exit_code(), None);
}
```

- **As ordes**, unha cada vez, con `run`, que agarda o *prompt* seguinte: `cd sub`; `cd ..`; `pushd ..`, que leva cmd ao cartafol da proba, `root`, e garda o de antes; `popd`, que volta a el; e `cd \`, que leva cmd á raíz da súa unidade.
- **Sen C nin D**, coma di o comentario: unha liña baleira, e `cmd /d /c exit 3`, un programa que falla. cmd non sabe dicilos, e os seus *prompts* chegan só con A, o cartafol e B.
- **`exit`**, sen código: cmd remata co código da última orde, 3, igual ca sen as marcas, coma di o outro comentario.
- **A unidade**, `drive`: os tres primeiros caracteres de `start`, coma `C:\`, onde leva `cd \`. A proba comproba que son unha unidade, cos dous puntos e a barra.
- **As marcas**, todas e na súa orde: os *prompts* en `start`, `sub`, `start`, `root` e `start`, e tres na unidade: os de `cd \`, da liña baleira e do programa que falla.
- **O *prompt* de cmd, coma era**, coma di o comentario: nos tres primeiros, o cartafol e `>`, `$P$G`, entre as marcas.
- **O terminal de meiga** aprende o último cartafol, a unidade, coma ruta de Windows e sen as comiñas ([`Folder::Windows`](meiga-core.md#cratesmeiga-coresrctermshell_staters)); a última marca, B (`Mark::Command`), porque `exit` non escribe ningunha; e ningún código de saída, porque non houbo ningún D.

A do *prompt* do usuario:

```rust
#[test]
fn the_prompt_of_the_user_shows_as_it_was_between_the_marks() {
    let folders = Folders::new("user");
    let (start, sub) = (folders.start.as_str(), folders.sub.as_str());
    let meiga = shell::cmd_prompt(None).unwrap();
    for (user, shown) in [
        // In two lines.
        ("$P$_$G", format!("{start}\n>")),
        // With colours, a $ and spaces.
        ("$E[32m$P$E[0m $$ ", format!("{start} $ ")),
        // The one of meiga, in a meiga started from a tab of cmd, which
        // meiga leaves as it is: the marks once.
        (&*meiga, format!("{start}>")),
    ] {
        let mut session = Session::start(start, &environment(Some(user)));
        session.prompts(1);
        session.run("cd sub", 2);
        session.write("exit\r");
        assert_eq!(session.end(), Some(0), "{user}");
        assert_eq!(session.marks(), prompts(&[start, sub]), "{user}");
        assert_eq!(prompt_texts(&session.output)[0], shown, "{user}");
    }
}
```

- **Tres *prompts* do usuario**, cada un nunha sesión, cun contorno que o leva coma o `PROMPT` do usuario (`environment`): `$P$_$G`, en dúas liñas, coma di o comentario, co cartafol nunha e `>` na seguinte; `$E[32m$P$E[0m $$ `, co cartafol en verde, un espazo, `$` e outro espazo; e o de meiga, o de `cmd_prompt(None)`, coma nun meiga arrancado desde unha tab de cmd, que meiga deixa como está, coma di o outro comentario.
- **As marcas** son as dos dous *prompts*, en `start` e en `sub`, tamén co de meiga: unha vez, e non dúas.
- **O texto do primeiro *prompt***, entre as marcas e sen as secuencias, é o que mostraría cmd sen elas: `visible` quita as cores, e o salto de liña de `$_` queda coma `\n`.

A dun `PROMPT` que xa di o cartafol:

```rust
#[test]
fn a_prompt_with_the_folder_of_windows_terminal_gets_only_the_marks_of_the_prompt() {
    // The recipe of Windows Terminal for the folder, which its tutorial
    // saves with setx: the folder without quotes, and only once. meiga takes
    // it whole, also with its `;`.
    let folders = Folders::new("wt");
    let (start, sub) = (&*folders.start, &*folders.sub);
    let mut session = Session::start(start, &environment(Some(r"$e]9;9;$P$e\$P$G")));
    session.prompts(1);
    session.run("cd sub", 2);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let prompt = |path: &str| [A.to_owned(), format!("9;9;{path}"), B.to_owned()];
    assert_eq!(session.marks(), [prompt(start), prompt(sub)].concat());
    assert_eq!(
        session.terminal().shell().folder(),
        Some(&Folder::Windows(folders.sub.clone()))
    );
}
```

- **A receita do cartafol do Windows Terminal**, `$e]9;9;$P$e\$P$G`, coma `PROMPT` do usuario, coma di o comentario: a que o titorial do Windows Terminal garda con `setx`, e que leva entón o contorno de meiga. Xa escribe o cartafol, en OSC 9;9 e sen comiñas, e meiga só lle engade as marcas A e B ([Código › meiga-core › `shell.rs`](meiga-core.md#cratesmeiga-coresrcshellrs)).
- **As marcas** son as dos dous *prompts*, en `start` e en `sub`, cada un con A, o cartafol e B, e o cartafol unha vez, coma di o comentario: o da receita, `9;9;` e a ruta sen comiñas. `prompt`, unha *closure*, fai as tres marcas dun *prompt* coma as escribe este `PROMPT`; a función `prompts` daríaas coas comiñas.
- **O terminal de meiga** aprende o último cartafol, `sub`, enteiro, tamén co `;` de `a;b`, que o Windows Terminal cortaría ([Tecnoloxías › A integración de cmd noutros programas](../tecnoloxias.md#70-a-integración-de-cmd-noutros-programas)).
- **Ao principio da 4.3**, un `PROMPT` que xa escribía OSC 9;9 quedaba como estaba, e esta receita non tiña as marcas do *prompt*: a proba chegou co cambio que lle dá só as que lle faltan.

A dun script que lle engade texto ao `PROMPT`:

```rust
#[test]
fn a_script_that_adds_to_the_prompt_keeps_the_marks() {
    // As activate.bat of a virtual environment of Python does, with the
    // quotes of `set "NAME=value"`, which end at the last one of the line.
    let folders = Folders::new("venv");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    session.run(r#"set "PROMPT=(venv) %PROMPT%""#, 2);
    session.run("cd sub", 3);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let (start, sub) = (&*folders.start, &*folders.sub);
    assert_eq!(session.marks(), prompts(&[start, start, sub]));
    // Its text goes before the mark A, and shows as it is.
    let shown = visible(&session.output);
    assert!(shown.contains(&format!("(venv) {sub}>")), "{shown}");
}
```

- **`set "PROMPT=(venv) %PROMPT%"`**, coma no `activate.bat` dun contorno virtual de Python, coma di o comentario: cmd expande `%PROMPT%` ao ler a orde, co `PROMPT` de meiga, e `set` garda `(venv) ` diante del. Con `set "NOME=valor"`, o valor remata nas últimas comiñas da liña, e as do `PROMPT` de meiga, as de `"$P"`, van en parellas: o valor chega enteiro, coas marcas.
- **As marcas** son as dos tres *prompts*, en `start`, `start` e `sub`: o segundo, xa co texto do script.
- **O texto do script**, coma di o outro comentario, vai antes da marca A, fóra do *prompt* para meiga, e vese tal cal: `(venv) `, o cartafol e `>`.

A dun cmd dentro da tab:

```rust
#[test]
fn a_cmd_inside_the_tab_tells_its_folder_with_the_same_prompt() {
    let folders = Folders::new("nested");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    // It gets the PROMPT in its environment.
    session.run("cmd /d", 2);
    session.run("cd sub", 3);
    // Back in the first one, which stayed in its folder.
    session.run("exit", 4);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let (start, sub) = (&*folders.start, &*folders.sub);
    assert_eq!(session.marks(), prompts(&[start, start, sub, start]));
    assert_eq!(
        session.terminal().shell().folder(),
        Some(&Folder::Windows(folders.start.clone()))
    );
}
```

- **`cmd /d`**, dentro da tab, herda o `PROMPT` no seu contorno, coma di o comentario, e escribe as marcas no seu *prompt*: un cmd lanzado desde a tab tamén di o seu cartafol ([ADR 0034](../adr/0034-a-integracion-de-cmd.md), decisión 2). `/d`, coma en `cmd`, deixa fóra o AutoRun.
- **`exit`** sae do segundo cmd, e o primeiro mostra o seu *prompt* no cartafol onde quedou, `start`, coma di o outro comentario; o segundo `exit` remata a sesión, co código 0.
- **As marcas**: os *prompts* en `start`, do primeiro cmd e do segundo; en `sub`, do segundo; e en `start`, do primeiro outra vez. O terminal de meiga aprende o último cartafol, `start`.

A dos lotes:

```rust
#[test]
fn a_batch_with_echo_on_shows_the_prompt_before_each_line_and_one_with_echo_off_does_not() {
    let folders = Folders::new("batch");
    folders.batch("on.bat", "echo ola\r\ncd sub\r\n");
    folders.batch("off.bat", "@echo off\r\necho adeus\r\ncd ..\r\n");
    let mut session = Session::start(&folders.start, &environment(None));
    session.prompts(1);
    // With echo on, cmd shows the prompt before each line, also its
    // marks; and the folder follows the batch.
    session.run(r".\on.bat", 4);
    // With echo off, no prompt until the batch ends.
    session.run(r"..\off.bat", 5);
    session.write("exit\r");
    assert_eq!(session.end(), Some(0));
    let (start, sub) = (&*folders.start, &*folders.sub);
    assert_eq!(session.marks(), prompts(&[start, start, start, sub, start]));
    let shown = visible(&session.output);
    let lines: Vec<&str> = shown.lines().map(str::trim_end).collect();
    assert!(
        lines.contains(&"ola") && lines.contains(&"adeus"),
        "{shown}"
    );
}
```

- **Dous lotes**, no cartafol onde empeza cmd: `on.bat`, sen `echo off`, con `echo ola` e `cd sub`; e `off.bat`, con `@echo off`, `echo adeus` e `cd ..`. As liñas rematan en CR LF, coma nun lote de Windows.
- **Con `echo on`**, coma di o comentario, cmd mostra o *prompt*, coas súas marcas, antes de cada liña do lote, e despois a liña: dous *prompts* en `start`, antes de `echo ola` e de `cd sub`. Despois do lote, o *prompt* da sesión, en `sub`, onde o deixou o lote.
- **Con `echo off`**, ningún *prompt* ata que remata o lote, coma di o outro comentario: o `@` de `@echo off` oculta tamén esa liña. Despois, o *prompt* da sesión, en `start`, onde o deixou o lote.
- **`.\on.bat` e `..\off.bat`**, coa súa ruta, e non só co seu nome: un proceso pode ter a variábel `NoDefaultCurrentDirectoryInExePath`, e entón cmd non busca programas no cartafol actual. `off.bat` está en `start`, un cartafol por riba de `sub`.
- **As marcas**: cinco *prompts*, en `start`, `start`, `start`, `sub` e `start`. E as saídas dos dous lotes, `ola` e `adeus`, cada unha nunha liña, sen os espazos do final.

Cargo corre as seis en paralelo, cada unha cos seus cartafoles. A do *prompt* do usuario arranca tres sesións, unha despois da outra; as outras, unha. Corren tamén na CI, con `cargo test`, co cmd do *runner* (decisión 5).

## `crates/meiga-win/tests/wsl.rs`

Desde a subfase 4.4. Probas de integración coma as de [`tests/cmd.rs`](#cratesmeiga-wintestscmdrs), que usan o crate só pola súa API pública, co Windows de verdade, para a integración de bash ([ADR 0035](../adr/0035-a-integracion-de-bash.md), decisión 8; [Tecnoloxías › A integración de bash noutros programas](../tecnoloxias.md#71-a-integración-de-bash-noutros-programas)). Corren o bash da primeira distribución de WSL que atopa meiga, coa liña de comandos do seu perfil, no ConPTY empaquetado e co contorno das tabs de meiga, que leva a ruta do script en `MEIGA_BASH`, e miran as marcas que escribe o script, que carga a liña do seu instalador, e o que aprende delas o terminal de meiga, coma di o comentario do arquivo: o cartafol de cada *prompt*, tamén cun espazo, un acento e un `%`, codificados; o código de cada orde; e nin C nin D despois de Ctrl+C. E miran que, sen `MEIGA_BASH`, coma coa integración apagada, a liña non fai nada.

Van en `meiga-win` polo mesmo ca as de cmd: necesitan o seu ConPTY e a súa detección das shells, e o que dá `meiga-core`, o contorno das tabs e o terminal. O que proban é o que fai meiga: o script, que meiga leva dentro ([Código › `shell-integration` › `meiga.bash`](shell-integration.md#meigabash)); o contorno de [`environment::share_bash_script`](meiga-core.md#a-ruta-do-script-de-bash-share_bash_script), que WSL traduce; e o escáner que le as marcas ([Código › meiga-core › `scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)). Non pasan polas shells de `meiga`, que é só un executábel: fan elas mesmas o contorno, coma o fan as shells ([Código › meiga › `terminal_environment`](meiga.md#o-contorno-e-os-scripts-local_folder-install-e-terminal_environment)). Que meiga escribe o script e lles dá a súa ruta ás tabs próbano as probas de [`integration.rs`](meiga.md#cratesmeigasrcintegrationrs) e [`shells.rs`](meiga.md#cratesmeigasrcshellsrs); as tabs, a xanela e unha tab de WSL de verdade, [`check-shell.ps1`](ferramentas.md#toolscheck-shellps1); e o resto do script, en bash interactivas de verdade, [`check-bash.ps1`](ferramentas.md#toolscheck-bashps1), que corre tamén na CI.

**Sen WSL**, coma no *runner* da CI, que non o ten, ou sen bash 5.1 ou máis novo, no que o script non fai nada, cada proba di por que non hai nada que comprobar, e pasa: o script compróbao alí `check-bash.ps1`, no bash de Linux, coma di o comentario do arquivo. Ata `e3105c5`, cun bash máis vello, coma o 5.0 de Ubuntu 20.04, a primeira proba fallaba, porque o script non escribía ningunha marca; atopouse ao documentalas.

```rust
//! Runs bash in WSL with the shell integration of meiga (ADR 0035) in the
//! ConPTY of meiga, with the environment that meiga gives it: the marks that
//! `shell-integration\meiga.bash` writes, which the line of its installer
//! loads from `MEIGA_BASH`, as WSL translates it, and what the terminal of
//! meiga learns from them.
//!
//! Each session runs the first distribution of WSL that meiga finds, with
//! the command line of its profile, in the home folder of Linux, as a tab
//! does. After `--` it runs an interactive bash that reads a file of the
//! test instead of `~/.bashrc`, with the line of the installer: the tests
//! neither read nor change the files of the user, nor their history. The
//! script is in a folder with a quote, spaces and accents, as a name of a
//! user can have. Without WSL, as in CI, or without bash 5.1 or newer, in
//! which the script does nothing, each test says so and passes:
//! `tools\check-bash.ps1` checks the script in the bash of Linux there.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::environment;
use meiga_core::geometry::GridSize;
use meiga_core::shell::{self, Integration};
use meiga_core::term::{Folder, Mark, Terminal};
use meiga_win::conpty::{Command, Conpty, Input, Output, Pty};
use meiga_win::{Error, profiles};
```

- **O comentario do arquivo** di o que fai cada sesión: corre a primeira distribución de WSL que atopa meiga, coa liña de comandos do seu perfil, no cartafol persoal de Linux, coma unha tab; e, despois de `--`, un bash interactivo que le un arquivo da proba en vez do `~/.bashrc`, coa liña do instalador. Así, as probas non len nin cambian os arquivos do usuario, nin o seu historial. O script vai nun cartafol cunha comiña, espazos e acentos, coma pode ter o nome dun usuario.
- **As importacións** son as de `tests/cmd.rs`, sen `PathBuf` nin o nome dun perfil: de `shell`, `program_name`, co que se recoñece o perfil de WSL, e `Integration`, para a súa liña de comandos.

```rust
/// The script, as meiga writes it to `%LOCALAPPDATA%\meiga`.
const SCRIPT: &str = include_str!("../../../shell-integration/meiga.bash");

/// The line that the installer of the script adds to `~/.bashrc`.
const LINE: &str = r#"if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga"#;

/// The variable with the file that the bash of a session reads, which WSL
/// translates too.
const RC: &str = "MEIGA_TEST_RC";

/// How long a test waits for WSL at most, at each step: its first session
/// can start the virtual machine.
const TIMEOUT: Duration = Duration::from_secs(90);

const SIZE: GridSize = GridSize::new(120, 30);

/// The most output that a session can show: no test needs so much.
const MAX_OUTPUT: usize = 1 << 20;

/// The most characters of the output that a failure shows.
const MAX_SHOWN: usize = 20_000;

const A: &str = "133;A";
const B: &str = "133;B";
const C: &str = "133;C";
```

- **`SCRIPT`**: o script, coma o escribe meiga, coma di o comentario: o mesmo `include_str!` ca en `integration.rs`, desde este arquivo. Cada sesión escríbeo no seu cartafol, e non no `LOCALAPPDATA` do usuario.
- **`LINE`**: a liña que o instalador engade ao `~/.bashrc`, coma di o comentario. `r#"…"#` é un texto sen escapes, que pode levar `"`.
- **`RC`**: o nome da variábel co arquivo que le o bash dunha sesión, que WSL traduce tamén, coma di o comentario.
- **`TIMEOUT`**: 90 s, e non 60 coma en `tests/cmd.rs`: coma di o comentario, a primeira sesión pode ter que arrancar a máquina virtual de WSL.
- **`SIZE`**, **`MAX_OUTPUT`** e **`MAX_SHOWN`** son os de `tests/cmd.rs`.
- **As marcas** A, B e C, coma as escribe o script. D leva o código, e o cartafol, a súa URL: as probas fanos coma texto.

```rust
/// The ConPTY that tools\fetch-conpty.ps1 extracts to <target>\conpty: a
/// folder above this test program, which runs from <target>\debug\deps.
fn bundled() -> Conpty {
    let exe = env::current_exe().unwrap();
    let folder = exe
        .ancestors()
        .map(|folder| folder.join("conpty"))
        .find(|folder| folder.join("conpty.dll").is_file())
        .expect("the ConPTY of meiga is not in the target folder: run tools\\fetch-conpty.ps1");
    Conpty::bundled(&folder).unwrap()
}

/// The command line of a tab of the first distribution of WSL that meiga
/// finds, in the home folder of Linux, and after it, the bash of the test;
/// or why there is nothing to check: no WSL, or no bash 5.1 or newer, in
/// which the script does nothing.
fn wsl() -> Result<String, String> {
    let environment = profiles::environment();
    let system = profiles::system_folder().unwrap();
    let home = environment.get("USERPROFILE");
    let profile = profiles::detect(&environment, &system)
        .into_iter()
        .find(|profile| shell::program_name(&profile.command).eq_ignore_ascii_case("wsl"))
        .ok_or("No distribution of WSL")?;
    // The name of a profile of WSL is the one of its distribution.
    let version = process::Command::new(format!(r"{system}\wsl.exe"))
        .args(["-d", &profile.name, "-e", "bash", "-c"])
        .arg("echo $((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]))")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|version| version.trim().parse::<u32>().ok());
    if version.is_none_or(|version| version < 501) {
        return Err(format!("{} has no bash 5.1 or newer", profile.name));
    }
    let launch = profile.launch(home.as_deref(), &system, Integration::default());
    Ok(format!(
        r#"{} -- exec bash --noprofile --rcfile "${RC}" -i"#,
        launch.line()
    ))
}
```

- **`bundled`** é o de `tests/cmd.rs`: o ConPTY empaquetado, en `target\conpty\`.
- **`wsl`**: a liña de comandos dunha tab da primeira distribución de WSL que atopa meiga, no cartafol persoal de Linux, e despois dela o bash da proba, coma di o comentario; ou, desde `e3105c5`, por que non hai nada que comprobar: sen WSL, ou sen bash 5.1 ou máis novo, no que o script non fai nada. Ata entón, daba un `Option`: `None` sen WSL. A propia detección de meiga, [`profiles::detect`](#detect), dá os perfís na orde do menú, coa distribución por defecto primeiro ([As distribucións de WSL](#as-distribucións-de-wsl-distribution-distributions-e-in_order)), e `find` colle o primeiro cuxo programa é `wsl` ([`shell::program_name`](meiga-core.md#cratesmeiga-coresrcshellrs)), sen distinguir maiúsculas; se non hai ningún, `ok_or` dá o erro `No distribution of WSL`, que `?` devolve coma un `String`. `profile.launch` fai o seu `Launch`, coma o dunha tab, co cartafol persoal, que vai na liña de comandos coma `--cd "~"`, e sen integración (`Integration::default`): ningún perfil de WSL leva os argumentos de PowerShell nin o `PROMPT` de cmd. `launch.line()` dá a liña, coma `"C:\WINDOWS\system32\wsl.exe" --cd "~" -d Ubuntu`.
- **A versión de bash.** Coma di o comentario, o nome dun perfil de WSL é o da súa distribución: `wsl.exe -d <distribución> -e bash -c …`, o `wsl.exe` do cartafol do sistema, corre nela un bash, sen pasar pola shell do usuario (`-e`), que escribe a súa versión coma un número, coma a garda do script: `BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]`, 502 para o 5.2. `output` agarda a que remate e garda a súa saída. Cada `ok` e cada `and_then` deixan `None` se algo falla: se `wsl.exe` non arranca, ou a súa saída non é UTF-8, ou non é un número, coma cando a distribución non ten bash. `is_none_or` é verdadeiro co `None`, e cun número menor ca 501: entón `wsl` dá o erro `<distribución> has no bash 5.1 or newer`. Ata `e3105c5`, cun bash máis vello, a primeira proba fallaba, en vez de dicilo.
- **Despois de `--`**, `wsl.exe` pásalle o resto á shell do usuario en Linux, que expande `$MEIGA_TEST_RC`, xa traducida, e `exec` cámbiaa por un bash interactivo (`-i`), sen os arquivos de *login* (`--noprofile`), que le o arquivo da proba en vez do `~/.bashrc` (`--rcfile`). No texto de `format!`, `{RC}` é a constante, e o `$` vai tal cal: `"$MEIGA_TEST_RC"`. Se a shell do usuario é outra, coma zsh, `exec bash` corre bash igual.

```rust
/// The folders of a session, which go away with it: the one of the test,
/// with the script, and the file that its bash reads.
struct Folders {
    root: String,
    script: String,
    rc: String,
}

impl Folders {
    fn new(test: &str) -> Self {
        let root = env::temp_dir().join(format!("meiga-wsl-{}-{test}", process::id()));
        let _ = fs::remove_dir_all(&root);
        let local = root.join("Local O'Brien ‘á’");
        fs::create_dir_all(local.join("meiga")).unwrap();
        let script = local.join(r"meiga\meiga.bash");
        fs::write(&script, SCRIPT).unwrap();
        // Without history, in /tmp, with a prompt without the folder.
        let rc = root.join("bashrc");
        fs::write(
            &rc,
            format!("unset HISTFILE\ncd /tmp\nPS1='\\$ '\n{LINE}\n"),
        )
        .unwrap();
        let text = |path: &Path| path.to_str().unwrap().to_owned();
        Self {
            root: text(&root),
            script: text(&script),
            rc: text(&rc),
        }
    }

    /// The environment of the tabs of meiga, with the script of bash, or
    /// without it, as when the configuration turns the shell integration
    /// off; and the file of the test.
    fn environment(&self, integration: bool) -> Vec<u16> {
        let mut environment = profiles::environment();
        environment::prepare(&mut environment, env!("CARGO_PKG_VERSION"));
        environment::share_bash_script(&mut environment, integration.then_some(&*self.script));
        environment.set(RC, &self.rc);
        let wslenv = environment.get("WSLENV").unwrap_or_default();
        environment.set("WSLENV", &format!("{wslenv}:{RC}/p"));
        environment.block()
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
```

- **`Folders`**: os cartafoles dunha sesión, que se van con ela, coma di o comentario: o da proba, `root`, no cartafol temporal do sistema, co identificador do proceso e o nome da proba no seu, coma en `tests/cmd.rs`; o script, `script`; e o arquivo que le o seu bash, `rc`.
- **`new`** borra antes o que quedase dunha execución anterior co mesmo nome. Escribe o script en `Local O'Brien ‘á’\meiga\meiga.bash`, dentro do cartafol da proba, coma o escribe meiga no `LOCALAPPDATA` dun usuario cun nome con comiñas e acentos; e o arquivo do bash, `bashrc`, con catro liñas, que rematan en LF, coma di o comentario: `unset HISTFILE`, para que bash non garde o historial; `cd /tmp`; un *prompt* sen o cartafol, `\$ `; e a liña do instalador. `text`, unha *closure*, pasa unha ruta a `String`.
- **`environment`**: o contorno das tabs de meiga, co script de bash ou sen el, coma cando a configuración apaga a integración, e o arquivo da proba, coma di o comentario. É o do programa da proba, coas variábeis dun terminal de [`environment::prepare`](meiga-core.md#o-contorno-dos-programas-prepare-e-wslenv) e o que fai [`environment::share_bash_script`](meiga-core.md#a-ruta-do-script-de-bash-share_bash_script) coa ruta do script, se `integration`, ou sen ela: `then_some` dá `Some` coa ruta só se `integration` é `true`. Coma en meiga, `share_bash_script` quita tamén o `MEIGA_BASH` que tivese o programa da proba, coma cando as probas corren nunha tab de meiga. Despois, `MEIGA_TEST_RC`, coa ruta do arquivo, e `MEIGA_TEST_RC/p` ao final do `WSLENV`, para que WSL a traduza tamén. `block` fai o bloque.
- **`Drop`** borra o cartafol da proba, con todo o de dentro, ao final de cada proba, tamén se falla.

```rust
enum Event {
    Received(Vec<u8>),
    Ended(Option<u32>),
    Failed(Error),
}

/// Sends what the session shows to the test.
struct Channel(Sender<Event>);

impl Output for Channel {
    fn received(&mut self, bytes: &[u8], _input: &Input) {
        let _ = self.0.send(Event::Received(bytes.to_vec()));
    }

    fn ended(&mut self, exit_code: Option<u32>) {
        let _ = self.0.send(Event::Ended(exit_code));
    }

    fn failed(&mut self, error: Error) {
        let _ = self.0.send(Event::Failed(error));
    }
}

/// A bash in WSL in the ConPTY of meiga, and what it has shown.
struct Session {
    pty: Pty,
    events: Receiver<Event>,
    output: Vec<u8>,
    /// The exit code of WSL, once it ended.
    ended: Option<Option<u32>>,
}
```

```rust
impl Session {
    /// Runs `line` with `environment`, an environment block.
    fn start(line: &str, environment: &[u16]) -> Self {
        let command = Command {
            line,
            folder: None,
            preferred: None,
            environment: Some(environment),
        };
        let (sender, events) = mpsc::channel();
        let pty = bundled().spawn(&command, SIZE, Channel(sender)).unwrap();
        Self {
            pty,
            events,
            output: Vec::new(),
            ended: None,
        }
    }

    fn write(&self, text: &str) {
        self.pty.write(text.as_bytes());
    }

    /// Waits until `ready` says that bash has shown `what`.
    fn wait(&mut self, what: &str, ready: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !ready(self) {
            let failed = |session: &Self, why: &str| -> ! {
                let output = String::from_utf8_lossy(&session.output);
                let shown: String = output.chars().take(MAX_SHOWN).collect();
                panic!("{why} while waiting for {what}; WSL showed {shown:?}")
            };
            if self.ended.is_some() {
                failed(self, "WSL ended");
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                failed(self, "time passed");
            }
            if self.output.len() > MAX_OUTPUT {
                failed(self, "WSL wrote too much");
            }
            match self.events.recv_timeout(left) {
                Ok(Event::Received(bytes)) => self.output.extend(bytes),
                Ok(Event::Ended(code)) => self.ended = Some(code),
                Ok(Event::Failed(error)) => failed(self, &format!("WSL failed: {error}")),
                Err(_) => failed(self, "time passed"),
            }
        }
    }

    /// Waits until bash has shown `count` prompts in all, by their marks B.
    fn prompts(&mut self, count: usize) {
        self.wait(&format!("{count} prompts"), |session| {
            session.marks().iter().filter(|mark| *mark == B).count() >= count
        });
    }

    /// Types `line` and Enter, and waits for the prompt after it, the
    /// prompt number `count`.
    fn run(&mut self, line: &str, count: usize) {
        self.write(&format!("{line}\r"));
        self.prompts(count);
    }

    /// Waits for the end of the session, and returns its exit code.
    fn end(&mut self) -> Option<u32> {
        self.wait("its end", |session| session.ended.is_some());
        self.ended.unwrap()
    }

    fn marks(&self) -> Vec<String> {
        marks(&self.output)
    }

    /// What the terminal of meiga learns from the session.
    fn terminal(&self) -> Terminal {
        let mut terminal = Terminal::new(SIZE);
        terminal.feed(&self.output);
        terminal
    }
}
```

- **`Event`**, **`Channel`** e **`Session`** son os de `tests/cmd.rs`, cun bash en WSL en vez dun cmd, coma din os comentarios: o código de saída é o de `wsl.exe`, que dá o do bash.
- **`start`** corre `line`, unha liña de comandos enteira, co contorno `environment`, sen cartafol (`folder: None`) nin, desde a 4.5, preferido (`preferred: None`): `wsl.exe` empeza no cartafol actual do programa da proba, e en Linux, no persoal, polo `--cd "~"`, ata o `cd /tmp` do arquivo do bash. Ao contrario ca en `tests/cmd.rs`, a liña dáa cada proba, a de `wsl`.
- **`write`**, **`wait`**, **`prompts`**, **`run`**, **`end`**, **`marks`** e **`terminal`** son os de `tests/cmd.rs`, con WSL nas mensaxes dos fallos: `prompts` conta os *prompts* polas súas marcas B, e `run` teclea unha liña e Intro, e agarda o *prompt* seguinte.

```rust
/// The marks of the shell integration in `output`, in their order: what
/// OSC 133 and OSC 7 say, as `133;A` or `7;file://ana-pc/tmp`.
fn marks(output: &[u8]) -> Vec<String> {
    let output = String::from_utf8_lossy(output);
    output
        .split("\x1b]")
        .skip(1)
        .map(|osc| osc.split(['\x07', '\x1b']).next().unwrap_or_default())
        .filter(|osc| osc.starts_with("133;") || osc.starts_with("7;"))
        .map(str::to_owned)
        .collect()
}
```

- **`marks`**: as marcas da integración na saída, na súa orde, coma di o comentario: o que din OSC 133 e OSC 7, coma `133;A` ou `7;file://ana-pc/tmp`. É a de `tests/cmd.rs`, coa OSC 7 en vez da 9;9. Cada OSC remata en BEL ou en ESC: o seu texto é o que vai antes.

| Proba | Que comproba |
|---|---|
| `bash_in_wsl_tells_the_terminal_its_folder_and_where_its_prompts_and_commands_are` | O cartafol de cada *prompt*, tamén cun espazo, un acento e un `%`, codificados; C e D co código de cada orde, 0 e 1; nin C nin D despois de Ctrl+C; o código co que remata a sesión; e o que aprende o terminal de meiga. |
| `without_meiga_bash_the_line_of_the_installer_does_nothing` | Sen `MEIGA_BASH`, coma coa integración apagada, a liña do instalador non fai nada: ningunha marca, e ningún cartafol para o terminal. |

As dúas empezan igual: se `wsl` dá un erro, a proba escribe na saída de erros por que non hai nada que comprobar, coma `No distribution of WSL: nothing to check.`, e pasa: `return` volta dela. Ata `e3105c5`, `wsl` daba un `Option`, e `let … else` voltaba da proba só sen WSL.

A primeira, o cartafol e as marcas:

```rust
#[test]
fn bash_in_wsl_tells_the_terminal_its_folder_and_where_its_prompts_and_commands_are() {
    let line = match wsl() {
        Ok(line) => line,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("marks");
    let mut session = Session::start(&line, &folders.environment(true));
    session.prompts(1);
    let start = session.marks();
    let Some(Folder::Url { host, path }) = session.terminal().shell().folder().cloned() else {
        panic!("bash did not tell its folder: {start:?}");
    };
    assert_eq!(path, "/tmp");
    assert!(!host.is_empty());
    let url = start[0].strip_suffix("/tmp").unwrap().to_owned();
    // A folder with a space, an accent and a percent sign.
    let folder = format!("/tmp/meiga wsl {}/á b%c", process::id());
    session.run(&format!(r#"mkdir -p "{folder}" && cd "$_""#), 2);
    let terminal = session.terminal();
    assert_eq!(
        terminal.shell().folder(),
        Some(&Folder::Url {
            host: host.clone(),
            path: folder.clone()
        })
    );
    assert_eq!(terminal.shell().exit_code(), Some(0));
    session.run("false", 3);
    let terminal = session.terminal();
    assert_eq!(terminal.shell().exit_code(), Some(1));
    assert_eq!(terminal.shell().mark(), Some(Mark::Command));
    // Ctrl+C on a line that does not run: neither C nor D.
    session.write("echo partial");
    session.write("\x03");
    session.prompts(4);
    session.run(
        &format!(r#"cd /tmp && rm -rf "/tmp/meiga wsl {}""#, process::id()),
        5,
    );
    session.write("exit 3\r");
    assert_eq!(session.end(), Some(3));
    let encoded = format!("/tmp/meiga%20wsl%20{}/%C3%A1%20b%25c", process::id());
    let at = |path: &str| [format!("{url}{path}"), A.to_owned(), B.to_owned()];
    let ran = |code: i32, path: &str| {
        [
            vec![C.to_owned(), format!("133;D;{code}")],
            at(path).to_vec(),
        ]
        .concat()
    };
    assert_eq!(
        session.marks(),
        [
            at("/tmp").to_vec(),
            ran(0, &encoded),
            ran(1, &encoded),
            at(&encoded).to_vec(),
            ran(0, "/tmp"),
            vec![C.to_owned()],
        ]
        .concat()
    );
}
```

- **O primeiro *prompt*.** O terminal de meiga aprende o cartafol coma unha URL ([`Folder::Url`](meiga-core.md#cratesmeiga-coresrctermshell_staters)): `/tmp`, onde deixa a sesión o arquivo do bash, nun equipo que non está baleiro. Se non o aprende, a proba falla coas marcas que viu. `url` é a primeira marca, a do cartafol, sen `/tmp`: `7;file://` e o equipo, coma o codifica o script, para facer as marcas que se esperan despois.
- **Un cartafol cun espazo, un acento e un `%`**, coma di o comentario: `mkdir -p "…" && cd "$_"`, onde `$_` é o último argumento da orde anterior, o cartafol. O terminal aprende o cartafol, coa ruta xa descodificada e o mesmo equipo, e o código 0.
- **`false`**: o código 1, e a última marca, B (`Mark::Command`).
- **Ctrl+C nunha liña que non corre**, coma di o comentario: `echo partial`, sen Intro, e `\x03`, Ctrl+C, que fai que bash descarte a liña e mostre outro *prompt*, o cuarto, sen C nin D.
- **`cd /tmp`, e o borrado do cartafol novo**, e **`exit 3`**: a sesión remata co 3, o código do bash, que dá `wsl.exe`.
- **As marcas**, todas e na súa orde: o primeiro *prompt*, en `/tmp`; as dúas ordes no cartafol novo, cada unha con C, D e o seu código, e o seu *prompt*; o *prompt* de despois de Ctrl+C, só co cartafol, A e B; `cd /tmp`, co 0; e o C de `exit`, que xa non ten *prompt*. `encoded` é o cartafol coma o codifica o script: o espazo, `%20`; a `á`, os seus dous bytes de UTF-8, `%C3%A1`; e o `%`, `%25`. `at` fai as marcas dun *prompt*, e `ran`, as dunha orde que correu, coas do seu *prompt*.

A segunda, sen `MEIGA_BASH`:

```rust
#[test]
fn without_meiga_bash_the_line_of_the_installer_does_nothing() {
    let line = match wsl() {
        Ok(line) => line,
        Err(why) => {
            eprintln!("{why}: nothing to check.");
            return;
        }
    };
    let folders = Folders::new("off");
    let mut session = Session::start(&line, &folders.environment(false));
    session.write("echo \"ready $((40 + 2))\"\r");
    session.wait("its answer", |session| {
        String::from_utf8_lossy(&session.output).contains("ready 42")
    });
    session.write("exit 5\r");
    assert_eq!(session.end(), Some(5));
    assert_eq!(session.marks(), Vec::<String>::new());
    assert_eq!(session.terminal().shell().folder(), None);
}
```

- **Sen o script** no contorno, coma con `shell_integration = false` (`environment(false)`): a liña do instalador non carga nada, e bash non escribe ningunha marca.
- **`echo "ready $((40 + 2))"`**: a proba agarda pola resposta de bash, `ready 42`, que só aparece cando bash executou a orde, e non polo eco do que se teclea, que leva `$((40 + 2))`. Así sabe que bash xa leu o seu arquivo, sen marcas que contar.
- **`exit 5`**: a sesión remata co 5; e, en toda ela, ningunha marca, e o terminal non aprendeu ningún cartafol.

Cargo corre as dúas en paralelo, cada unha cos seus cartafoles e a súa sesión de WSL. Corren tamén na CI, con `cargo test`, onde din que non hai WSL e pasan (decisión 8).

## `crates/meiga-win/tests/fold.rs`

Desde a subfase 5.3. Unha proba de integración coma as de [`tests/profiles.rs`](#cratesmeiga-wintestsprofilesrs), que usa o crate só pola súa API pública, co Windows de verdade, sen ConPTY: compara a táboa do filtro do explorador, en `meiga-core`, coa normalización de Windows ([ADR 0039](../adr/0039-o-filtro-do-explorador.md), decisión 11; [Código › meiga-core › `search/fold.rs`](meiga-core.md#cratesmeiga-coresrcsearchfoldrs)). A táboa é un algoritmo propio, sen Windows, e o filtro non chama a Windows para cada nome en cada tecla (ADR 0039, alternativas); esta proba comproba que dá a mesma letra ca Windows nas letras que este descompón. Vai en `meiga-win` porque necesita Windows, que `meiga-core` non pode chamar.

```rust
//! The table of the filter of the explorer (`meiga_core::search::fold`,
//! subphase 5.3), against the normalization of Windows: each Latin letter
//! that Windows decomposes (NFD) into a letter of ASCII and its marks folds to
//! that letter, in lower case, and the marks are the ones that the filter
//! leaves out.

// Clippy allows them in test functions (clippy.toml), but not in the helpers
// of an integration test, where a panic is also how a test fails.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use meiga_core::search::{fold, is_mark};
use windows_sys::Win32::Globalization::{NormalizationD, NormalizeString};

/// `c` decomposed by Windows (NFD).
fn decomposed(c: char) -> String {
    let mut buffer = [0; 2];
    let source = c.encode_utf16(&mut buffer);
    let mut out = [0_u16; 16];
    // SAFETY: the source and its length are those of `buffer`, and the
    // destination is `out`, with its length.
    let length = unsafe {
        NormalizeString(
            NormalizationD,
            source.as_ptr(),
            source.len() as i32,
            out.as_mut_ptr(),
            out.len() as i32,
        )
    };
    assert!(length > 0, "U+{:04X} could not be decomposed", c as u32);
    String::from_utf16(&out[..length as usize]).unwrap()
}

#[test]
fn the_latin_letters_that_windows_decomposes_fold_to_their_letter() {
    let mut letters = 0;
    for c in ('\u{c0}'..='\u{24f}').chain('\u{1e00}'..='\u{1eff}') {
        let nfd = decomposed(c);
        let mut parts = nfd.chars();
        let Some(base) = parts.next() else {
            continue;
        };
        let marks: Vec<char> = parts.collect();
        if marks.is_empty() || !base.is_ascii_alphabetic() {
            continue;
        }
        assert!(
            marks.iter().all(|&mark| is_mark(mark)),
            "U+{:04X}: {marks:?}",
            c as u32
        );
        assert_eq!(fold(c), base.to_ascii_lowercase(), "U+{:04X}", c as u32);
        letters += 1;
    }
    // The other 75 of the table, with a stroke, a hook or a bar, or dotless,
    // Unicode does not decompose.
    assert_eq!(letters, 488);
}
```

| Proba | Que comproba |
|---|---|
| `the_latin_letters_that_windows_decomposes_fold_to_their_letter` | Nos dous bloques da táboa, de U+00C0 a U+024F e de U+1E00 a U+1EFF, cada carácter que Windows descompón nunha letra de ASCII e marcas: as marcas son todas das que o filtro deixa fóra (`is_mark`), e o carácter dóbrase a esa letra, en minúscula. Son 488, coma di o comentario: as outras 75 da táboa, cun trazo, un gancho ou unha barra, ou sen punto, Unicode non as descompón. |

- **O comentario do arquivo** di o que comproba: cada letra latina que Windows descompón (NFD) nunha letra de ASCII e as súas marcas dóbrase a esa letra, en minúscula, e as marcas son as que o filtro deixa fóra.
- **As importacións.** `fold` e `is_mark`, de `meiga_core::search`; e `NormalizeString` e `NormalizationD`, de `windows_sys::Win32::Globalization`, a *feature* que o `Cargo.toml` xa pedía desde a 5.1 ([`Cargo.toml`](#cratesmeiga-wincargotoml)). O `#![allow(…)]` e o seu comentario son os de `tests/conpty.rs`.
- **`decomposed`**: `c` descomposto por Windows, coma di o comentario. `encode_utf16` escribe o carácter en UTF-16, nun *array* de dous, e `NormalizeString`, coa forma `NormalizationD`, escribe a súa forma descomposta en `out`, de 16 unidades, e dá cantas escribiu. O comentario `SAFETY` di por que a chamada é segura: a orixe e o seu largo son os de `buffer`, e o destino é `out`, co seu. Un largo de 0, ou un erro, que dá un número negativo, fan fallar a proba, co carácter.
- **Os caracteres que non mira**: os que Windows deixa coma están, sen marcas, coma `ø` ou os dígrafos, e os que descompón nunha letra que non é de ASCII, coma `ǣ`, que é `æ` e unha marca. O `let … else` salta unha forma baleira, que non pode chegar despois do `assert!`.
- **O número**: 488, as letras da táboa que Windows descompón. Se a táboa dobrase mal unha delas, ou Windows a descompuxese doutra maneira, a proba diría cal, co seu número. As 75 que Windows non descompón compróbaas a proba de `meiga-core`, que conta 564 caracteres dos dous bloques que se dobran a unha letra de ASCII ([Código › meiga-core › `search/tests.rs`](meiga-core.md#cratesmeiga-coresrcsearchtestsrs)): as 563 da táboa, e `Ɋ`, pola súa minúscula.

## `crates/meiga-win/benches/listing.rs`

Desde a subfase 5.1: o *benchmark* da lectura dos cartafoles ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md), decisións 1 e 2). Mide o que custa ler un cartafol de cada maneira de Windows, e coma o le meiga, desde a petición ata a listaxe ordenada, que con 5 000 entradas ten que levar menos de 50 ms: a porta da subfase. Mediu as maneiras antes de escoller a de [`folders.rs`](#cratesmeiga-winsrcfoldersrs), e queda para medilas outra vez, tamén na CI.

```text
cargo bench -p meiga-win --bench listing -- [--rounds <n>] [<folder>...]
```

- **Sen o arnés das probas** (`harness = false`, no [`Cargo.toml`](#cratesmeiga-wincargotoml)), coma o do escáner de `meiga-core` ([Código › meiga-core › `benches/scanner.rs`](meiga-core.md#cratesmeiga-corebenchesscannerrs)): é un programa co seu `main`, que mide el mesmo con `Instant`, sen dependencias. `cargo bench` compílao co perfil `bench`, que herda o de *release*.
- **O cartafol que fai**, no cartafol temporal, `meiga-listing-` co número do proceso, coma di o comentario: 5 000 entradas (`ENTRIES`), unha de cada dez un cartafol, 500, e as outras, 4 500, arquivos baleiros, con nomes coma os dun cartafol de verdade, con números, acentos, maiúsculas e minúsculas (`make`). Os cartafoles chámanse, por quendas, `Cartafol 0`, `src-10`, `Ánxeles 20` e `build_00030`; e os arquivos, contados á parte dos cartafoles, levan por quendas os modelos de `FILES`, co número da entrada, coma di o comentario: `IMG_0001.jpg`, `informe 2.docx`, `canción 3.mp3` e así ata `nota11.TXT`, e outra vez `IMG_0012.jpg`; 450 de cada modelo. Bórrao ao final, e tamén se non o puido facer enteiro. Desde `8564f40`, os arquivos levan os modelos por quendas. Ata entón, o arquivo `n` usaba o modelo `n % 10`, e o primeiro, `IMG_{n:04}.jpg`, non o usaba ningún, porque as entradas con `n % 10` en 0 son os cartafoles; atopouno a documentación do código.
- **Os cartafoles que le**: ese; o do sistema, `System32`, no cartafol de `SystemRoot`, de arredor de 5 000 entradas, coma di o comentario; e os que se lle dean.
- **As maneiras**, en `WAYS`, coa porta a última, coma di o comentario:

  | Maneira | Que fai |
  |---|---|
  | `std::fs::read_dir` | A de Rust, co nome de cada entrada, que copia nun `String`, e os seus atributos, que `metadata` dá sen abrila (`read_dir`). |
  | `FindFirstFileExW` | Con `FindExInfoBasic`, sen os nomes curtos, coma `read_dir` (`find`). |
  | `FindFirstFileExW, large fetch` | O mesmo, con `FIND_FIRST_EX_LARGE_FETCH`. |
  | `GetFileInformationByHandleEx, 4 KiB` a `64 KiB` | Con `FileFullDirectoryInfo`, en bloques de 4, 16, 32 e 64 KiB (`by_handle`). |
  | `meiga: folders::read` | A lectura de meiga, que fai tamén as claves de ordenación e pon as entradas en orde ([`read`](#ler-un-cartafol-read)). |
  | `meiga: folders::spawn (the gate)` | A mesma, no seu fío, ata a resposta e o fin do fío: a porta (`meiga_spawn`, debaixo). |

  As maneiras de Windows só gardan os nomes, en UTF-16, e os atributos, sen `.` nin `..` (`Names`), coma di o comentario. `black_box` impide que o compilador quite un traballo cuxo resultado non se usa.
- **Cada rolda** le cada cartafol unha vez de cada maneira, empezando por unha distinta en cada rolda, para que un momento ocupado da máquina caia en todas, coma di o comentario (`measure`). Antes, unha rolda que non conta, para ter o cartafol na memoria; despois, 21 roldas, salvo que `--rounds` diga outra cousa.
- **O que mostra**, para cada cartafol: a súa ruta e as súas entradas, as que contou a última maneira; e unha fila por maneira, coa mediana das roldas, en milisegundos, e o tempo máis baixo e o máis alto. Ao final, a porta: a mediana de `folders::spawn` co cartafol que fai, fronte ao orzamento, `BUDGET`, 50 ms. Mostra os números, sen xulgalos: non falla se a porta pasa do orzamento.
- **A porta, `meiga_spawn`**, fai a petición coma o explorador (`Explorer::new(true).open`), chama a `folders::spawn`, agarda a resposta nunha canle e despois agarda o fío con `finish`. O tempo vai, pois, desde a petición, coa creación do fío, ata a listaxe ordenada e o fin do fío, coma di o comentario do módulo desde `8564f40`. Ata entón, o comentario dicía só ata a resposta; atopouno a documentación do código.
- `--bench`, que `cargo bench` lle dá a todos os *benchmarks*, ignórase. Unha opción que non existe, ou `--rounds` sen un número maior ca 0, mostra o uso e remata co código 2; se non pode facer o seu cartafol, co 1. Un cartafol que non se pode ler conta 0 entradas.

Por exemplo, sen argumentos:

```text
cargo bench -p meiga-win --bench listing
```

```text
C:\Users\ana\AppData\Local\Temp\meiga-listing-… (5000 entries)
  Way                                     Median ms  Lowest–highest
  std::fs::read_dir                               …  …–…
  FindFirstFileExW                                …  …–…
  FindFirstFileExW, large fetch                   …  …–…
  GetFileInformationByHandleEx, 4 KiB             …  …–…
  GetFileInformationByHandleEx, 16 KiB            …  …–…
  GetFileInformationByHandleEx, 32 KiB            …  …–…
  GetFileInformationByHandleEx, 64 KiB            …  …–…
  meiga: folders::read                            …  …–…
  meiga: folders::spawn (the gate)                …  …–…
C:\WINDOWS\System32 (… entries)
…
The gate of subphase 5.1: 5000 entries in … ms on a thread, against a budget of 50 ms.
```

**O que mediu na 5.1**, alternando as maneiras en cada volta, nun cartafol de proba de 5 000 entradas e en dous reais, `System32` e `WinSxS` (ADR 0037, contexto):

| Que | Resultado |
|---|---|
| `GetFileInformationByHandleEx`, en bloques de 32 KiB | A máis rápida: arredor de 1,6 veces máis ca `FindFirstFileExW`, e de dúas máis ca `std::fs::read_dir`. |
| Os bloques de 16 KiB | Entre os mellores, cos de 32 KiB. |
| Os de 4 e 64 KiB, e `FIND_FIRST_EX_LARGE_FETCH` | Máis lentos. |
| `System32` | As tres maneiras van case igual: manda o sistema de arquivos, seguramente polos seus *hard links*. |
| As rutas de WSL, que van por 9P | Funcionan as tres, e manda a latencia de WSL. |
| A ordenación por mestura | Uns 1,5 KB nun binario feito coma `meiga.exe`, fronte aos 12 KB da estábel de Rust, e máis rápida ca ela con estas listas, case ordenadas. |

O resultado da porta está en [Subfases › 5.1 › Resultados](../subfases/5.1-listaxe.md#resultados).

**Na CI**, o paso *Check the listing measurement* do job `windows` execútao con `--locked`, despois da medida do escáner, e mostra os números sen xulgalos, coma as outras medidas ([Código › GitHub › Job `windows`](github.md#job-windows)).

## `crates/meiga-win/examples/conpty.rs`

Un exemplo: Cargo compila cada arquivo de `examples/` como un programa que usa o crate. Este lanza un programa nunha pseudoconsola e mostra o que escribe, bloque a bloque e cos caracteres de control á vista, e envíalle cada liña que se escribe na consola. Serve para ver o que envía de verdade o ConPTY ([Tecnoloxías › ConPTY](../tecnoloxias.md#31-conpty-a-pseudoconsola-de-windows)), antes de que meiga o interprete.

```powershell
cargo run -p meiga-win --example conpty                     # cmd, no ConPTY de meiga
cargo run -p meiga-win --example conpty -- --system         # cmd, no ConPTY de Windows
cargo run -p meiga-win --example conpty -- cmd /c echo ola  # calquera liña de comandos
cargo run -p meiga-win --example conpty -- --record ola.mrec cmd /c echo ola  # e gravalo
```

As opcións van antes da liña de comandos:

| Opción | Que fai |
|---|---|
| `--system` | Usa o ConPTY de Windows en vez do de meiga. |
| `--record <arquivo>` | Desde a subfase 1.5, grava tamén o que envía a sesión, bloque a bloque e co momento de cada un, para dárllelo despois a un terminal de meiga co exemplo `replay` ([Código › meiga-core](meiga-core.md#cratesmeiga-coreexamplesreplayrs)). O formato está en [`recording.rs`](meiga-core.md#cratesmeiga-coresrctermrecordingrs). |
| `--quiet` | Desde a 1.5, non mostra os bloques, só o final da sesión: para gravar moita saída sen esperar pola consola. |

Por exemplo, con `cmd /c echo ola`:

```text
ConPTY: C:\…\meiga\target\conpty
Running `cmd /c echo ola`. Type a line and Enter to send it; Ctrl+Z and Enter close the session.
      … ms      4 B  ␛[1t
      … ms     19 B  ␛[c␛[?1004h␛[?9001h
      … ms      5 B  ␛[?7l
      … ms      5 B  ␛[?7h
      … ms      5 B  ola␍␊
      … ms     16 B  ␛[?1004l␛[?9001l
      … ms  The session ended: exit code 0 (0x00000000).
```

Con `--record`, ao final engade unha liña coa gravación: `Recorded 6 blocks, 54 bytes: ola.mrec`.

- `SIZE` é o tamaño da pseudoconsola, 120 × 30: o dunha xanela de consola por defecto. As gravacións levan ese tamaño.
- `Printer`, o `Output` do exemplo, mostra cada bloque nunha liña: os milisegundos desde que arrancou o exemplo, os bytes e o texto. Se hai gravación, antes engade o bloque a ela. Se non pode escribir nela, avisa e deixa de gravar, pero a sesión segue. Desde a 4.5, leva tamén `main`, un extremo da canle do fío principal (`Sender<Event>`), para dicirlle que rematou a sesión, coma di agora o seu comentario.
- Desde a subfase 1.6, `Printer` recibe tamén a entrada da sesión en `received`, pero non a usa (`_input`): o exemplo mostra o que envía o ConPTY tal cal, e non é un terminal. As preguntas, como o `␛[c` do principio, móstranse e quedan sen resposta.
- `visible` mostra cada carácter de control (de 0 a 31) co seu símbolo de Unicode, que está na mesma posición a partir de `U+2400`: ␛ é ESC, ␍ é CR, ␊ é LF e ␇ é BEL. DEL móstrase como ␡. `utf8_chunks` separa os anacos de UTF-8 válido dos bytes que non o son, que se mostran como `\xNN`: así se ve un carácter partido entre dous bloques.
- `ended` mostra o código de saída, en decimal e en hexadecimal, e o exemplo remata con ese código: ata a 4.4, desde o fío lector, e desde a 4.5, desde o fío principal, ao que llo deixa (`finish`, máis abaixo). En PowerShell, `$LASTEXITCODE` móstrao como un número con signo: `0xC000013A` é `-1073741510`. Sen código de saída, di que o programa aínda corre ou, desde o mantemento M3, que nunca arrancou, porque a sesión se pechou antes (`The session ended without an exit code: the program is still running, or never started.`), e remata co código 1. Ata a 2.10 dicía só que o programa aínda corría.
- **`failed`**, desde o M3, mostra na saída de erros por que non arrancou o programa, e o exemplo remata co código 2, o mesmo que cando falla `spawn`: así o di desde o M3 o comentario do módulo. Ata a 2.10, eses erros devolvíaos `spawn`, e o exemplo mostrábaos e saía co código 2, sen sesión.
- **`EXIT_CODE`** e **`Event`**, desde a subfase 4.5: o código co que remata o exemplo, que deixa o fío lector, coma di o seu comentario, nun atómico (`AtomicI32`), porque o escribe un fío e o le outro, sen *lock*; e o que agarda o fío principal, coma di tamén o seu: unha liña que se escribiu, para envialla á sesión (`Line`, cos seus bytes), ou o fin, da entrada ou da sesión (`End`). `EXIT_CODE` ten o seu valor desde que arranca o programa, porque `AtomicI32::new` é `const fn`; con `Ordering::SeqCst`, a orde máis estrita, os dous fíos ven os cambios na mesma orde. Entre `876821f` e `2a5dab5`, había tamén `CLOSED`, un `AtomicBool` que dicía se o fío principal pechara a sesión. Desde `2903de4`, `EXIT_CODE` empeza en 1, coma di agora o seu comentario, o mesmo que cunha sesión que remata sen código de saída, ata que o lector conte outro: se o lector nunca conta o fin, coma cando a saída estándar do exemplo é unha tubaxe que se pecha, o exemplo xa non remata co 0 dun programa que foi ben.
- **`finish`**, desde o M3, é o final dos dous: remata a gravación e, ata a 4.4, agardaba polas sesións pechadas e saía co código que recibe (`process::exit`), coma facía `ended` ata a 2.10. Desde a 4.5, nunca remata o exemplo, coma di o seu comentario: deixa o código para o fío principal, en `EXIT_CODE`, e dille que rematou a sesión (`Event::End`); o fío principal remata o exemplo cando remata o escritor da sesión, que agarda por este fío, o lector, e así, coma meiga, nunca sae no medio dos fíos dunha sesión ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9). Se o fío principal pechou a sesión, xa non escoita, coma di o comentario do final: o aviso queda na canle, e `let _ =` ignora o resultado do envío. Remata a gravación eiquí, coma di o comentario do principio, para dicir o que gravou, ou por que non puido; ata `2a5dab5`, coma dicía entón o comentario, porque `process::exit` non destrúe nada, e o que quedase no búfer da gravación perderíase. Desde a 4.5 xa non devolve `!`, o tipo dunha función que nunca volta. Recibe `&mut self`, porque colle a gravación (`take`).
- Desde o mantemento M2, antes de saír, o exemplo agarda polas sesións pechadas, con [`conpty::wait_for_closed_sessions`](#as-sesións-pechadas-closing-keep_closing-e-wait_for_closed_sessions), coma meiga antes de saír, e coma di desde o M2 o comentario do módulo, que desde a 4.5 di que agarda polo escritor e polo lector da sesión: se a sesión se pechou con Ctrl+Z e Intro, o seu fío escritor pode estar aínda a rematala, e `process::exit` remataríao no medio, coma calquera saída do proceso ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 5). Ata a 4.4, facíao o fío lector, cando avisaba do fin, desde o M3 en `finish`: a saída xa se pechara, e o escritor non agardaba por el. Desde a 4.5, o escritor agarda polo seu lector ([`wait_for_reader`](#a-espera-do-lector-wait_for_reader)), e faino sempre o fío principal, coma meiga, tamén cando a sesión remata soa ou o programa non arranca (debaixo). Entre `07458c5` e `876821f`, o lector aínda agardaba polas sesións pechadas: cunha sesión pechada con Ctrl+Z e Intro, o lector agardaba polo seu escritor, e o escritor polo lector, e o exemplo non remataba. E entre `876821f` e `2a5dab5`, cando a sesión remataba soa, o lector aínda remataba o exemplo, mentres o escritor podía estar no medio do seu fin, reservando memoria: o camiño do bloqueo que `07458c5` arranxou en meiga. Atopounos os dous a documentación do código. Para nomear a función co seu módulo, `use meiga_win::conpty::{self, …}` importa tamén o módulo (`self`).
- `options` le as opcións mentres os argumentos empezan por `--` (`next_if`, dun iterador `Peekable`, que mira o seguinte sen consumilo se non cumpre a condición). O resto é a liña de comandos, cos argumentos xuntos con espazos. Unha opción que non existe mostra o uso e remata co código 2.
- Desde a subfase 2.5, o exemplo pásalle a liña de comandos ao `spawn` do seu `Conpty` nun [`Command::new`](#command), que importa de `meiga_win::conpty`: o programa empeza no cartafol e co contorno do exemplo, coma antes. Usa [`Conpty::spawn`](#conptyspawn), e non a función `spawn` coma meiga, porque escolle o ConPTY: o de `target\conpty\` ou, con `--system`, o de Windows.
- Desde o M3, a liña do principio xa non mostra o número do proceso do programa: cando volta `spawn`, aínda non o hai (`Pty::process_id` é opcional).
- **Se `spawn` falla**, o exemplo mostra o erro e remata co código 2, sen sesión. Desde `2903de4`, antes agarda polas sesións pechadas, coma di o comentario: se o que non arrancou foi o fío lector, o escritor xa arrancou, e `spawn_in` gárdao na lista, onde segue rematando a sesión ([`spawn_in`](#spawn_in-e-creation)). Desde o M3 ata `2903de4`, o exemplo saía sen agardar por el.
- **O fío principal**, desde a 4.5, agarda os eventos dunha canle (`mpsc::channel`): as liñas, que le da consola un fío propio, coma di o comentario, para que o fío principal saiba tamén do lector cando a sesión remata soa; e o fin, da entrada ou da sesión. O fío das liñas envía cada liña co `\r` de Intro (`Event::Line`), e, ao final da entrada, `Event::End`: Ctrl+Z e Intro, o fin da entrada en Windows, pechan así a sesión. Se un envío falla, porque o receptor xa non existe, volta. O fío principal percorre o que chega (`for event in &events`): envíalle á sesión cada liña (`write`), e co fin, da entrada ou do lector (`finish`, enriba), pecha a sesión (`drop(pty)`) e agarda polas sesións pechadas, coma meiga antes de saír, coma di o comentario: o escritor da sesión remátaa, se aínda non rematou, e agarda polo lector, que conta como rematou. Despois sae co código que deixou o lector en `EXIT_CODE`. O fío das liñas pode quedar agardando unha, coma di tamén o comentario, e rematalo alí non cambia nada. `sender.clone()` dálle ao `Printer` outro extremo da mesma canle. Ata a 4.4, o fío principal lía el mesmo as liñas e, despois de pechar a sesión, esperaba (`thread::park`, nun bucle, porque pode voltar sen motivo) a que o fío lector rematase o exemplo, desde o M2 despois de agardar polo fío escritor.
- Se a entrada estándar xa está pechada ao arrancar, por exemplo con `< nul`, o exemplo pecha a sesión no primeiro instante. Desde o M3, iso adoita pasar antes de que o escritor arranque o programa, que xa non arranca: a sesión remata sen código de saída, e o exemplo, co código 1. Se o escritor xa o arrancou, o programa aínda se está a conectar á consola, coma sempre ata a 2.10: é o caso no que o fío escritor remata o programa, cando pasan 10 s sen que remate ningún, ou no que o programa remata só co código `0xC0000142`.
- `bundled` busca o ConPTY coma as probas, desde `target\debug\examples\`. Se non o atopa, o exemplo remata co código 2 e unha mensaxe que pide executar `fetch-conpty.ps1` ou usar `--system`.

## `crates/meiga-win/examples/field.rs`

Desde a subfase 3.2, outro exemplo, para probar a man o campo de texto de `meiga-core` ([ADR 0030](../adr/0030-o-campo-de-texto.md), decisión 1): mostra o campo nunha liña da consola, dálle as teclas que dá a consola, que son as que recibe meiga, e copia e pega co portapapeis de Windows. Serve para probar coas teclas de verdade o que as probas do campo comproban con eventos feitos a man, coma as teclas mortas, AltGr, os códigos de Alt, o panel de emoji, os IME e as teclas que se repiten, e o portapapeis de Windows, que as probas non tocan. O campo explícase en [Código › meiga-core › `ui/field/mod.rs`](meiga-core.md#cratesmeiga-coresrcuifieldmodrs), e as súas teclas, en [`ui/field/keys.rs`](meiga-core.md#cratesmeiga-coresrcuifieldkeysrs); o seu sitio na arquitectura, en [Arquitectura › O campo de texto](../arquitectura.md#o-campo-de-texto). O exemplo vai en `meiga-win`, e non en `meiga-core` coma o das [tabs](meiga-core.md#cratesmeiga-coreexamplestabsrs), porque usa a consola e o portapapeis de Windows.

```powershell
cargo run -p meiga-win --example field                                   # 20 celas e 1000 unidades
cargo run -p meiga-win --example field -- --columns 12 --limit 30 meiga  # 12 celas, 30 unidades e un texto
```

| Opción | Que fai |
|---|---|
| `--columns N` | As celas do campo, de 1 a 500: 20 se non se di, ou menos se non caben na consola, que pode cambiar de ancho mentres corre o exemplo. |
| `--limit N` | As unidades de UTF-16 que garda o campo como moito, de 1 a 100 000: 1000 se non se di, as mesmas que porá a 3.3 nos nomes das tabs ([ADR 0030](../adr/0030-o-campo-de-texto.md), decisión 6). |
| *texto* | O texto do principio, todo seleccionado: os argumentos que non son opcións, xuntos con espazos. |

Con `--columns 12 --limit 30 meiga`, ao empezar:

```text
A field of 12 cells and at most 30 UTF-16 code units. Enter shows its text, Esc ends, and F5 pastes.
[meiga       ]
5 of 30 UTF-16 code units · Type.
```

`meiga` vai seleccionado, en inverso, e o cursor da consola está despois del, onde está o cursor do campo. Despois de escribir `ola`, que substitúe a selección, e Intro, o texto queda na liña do campo, e o campo empeza baleiro debaixo:

```text
A field of 12 cells and at most 30 UTF-16 code units. Enter shows its text, Esc ends, and F5 pastes.
Its text: «ola»
[            ]
0 of 30 UTF-16 code units · Enter: the field starts again.
```

A liña de debaixo do campo di cantas unidades ten o texto e o que fixo a última tecla:

| Despois das unidades | Cando |
|---|---|
| `«a»: the field took it.` | O campo colleu a tecla (`Reply::Taken`), que escribe `a`. Un carácter sen cela, coma un acento combinado escrito só, vai co seu punto de código: `U+0301: the field took it.` Unha tecla que non escribe vai co seu nome e as súas modificadoras: `Ctrl+Shift+←: the field took it.` Tamén cando non cambia nada, coma ← ao principio do texto. |
| `Ctrl+C: «ola» went to the clipboard.` | O campo pediu copiar a selección (`Reply::Copy`), con Ctrl+C ou Ctrl+Insert, ou cortala, con Ctrl+X ou Maiús+Supr, e o exemplo púxoa no portapapeis. |
| `F5: «un␉dous» came from the clipboard.` | O campo pediu pegar (`Reply::Paste`), con Ctrl+V ou Maiús+Insert, ou pediuno F5, e o exemplo deulle ao campo o texto do portapapeis, que eiquí leva á vista os seus caracteres de control: este, cun tabulador, pégase coma `un dous`. |
| `F5: the clipboard has no text.` | O portapapeis non ten texto: por exemplo, ten unha imaxe. |
| `Ctrl+C: the clipboard is busy: …` | Non se puido escribir ou ler o portapapeis, e despois vai o erro de Windows: por exemplo, porque outro programa o tiña aberto. |
| `↑: not a key of the field.` | Unha tecla que baixa e que o campo non colle (`Reply::Ignored`), coma ↑ e ↓ sen Maiús, Tab ou RePáx. |
| `Enter: the field starts again.` | Intro: o texto foi á liña de enriba, e o campo está baleiro. |

Esc remata o exemplo, e unha tecla que sobe e que o campo non colle deixa a liña coma estaba.

O exemplo non usa o rato da consola, cuxos eventos salta: o clic, o arrastre e os dobres e triplos clics do campo (`press` e `drag`) só os comproban as probas, ata que a vista da 3.3 lle pase o rato da xanela. Tampouco usa `take_changes`, que lle dirá á vista se ten que debuxar o campo outra vez ([Arquitectura › O campo de texto](../arquitectura.md#o-campo-de-texto)): o exemplo debúxao despois de cada evento.

Na 3.2, o exemplo probouse de principio a fin a través dun ConPTY, con eventos de tecla enteiros: escribir, Ctrl+←, Maiús+Fin, escribir enriba da selección, Ctrl+Retroceso, unha tecla morta (á), Alt+0241 (ñ, ao soltar Alt), un emoji en dúas metades, Ctrl+Z, Ctrl+Y, un texto longo que se despraza cunha cela libre para o cursor, Inicio, ↑, que o campo non colle, Intro e Esc. Tamén se comprobou que, despois de Intro cun texto que ocupa dúas liñas da consola, non queda nada da liña de abaixo de antes; que, cando a consola se fai máis estreita ca o campo, o campo colle o ancho novo coa seguinte tecla, e enriba del só pode quedar unha fila do campo de antes, que a consola partiu ao estreitarse, ata que sae da pantalla; e que un acento combinado escrito só aparece coma `U+0301: the field took it.`

### O comentario do módulo

```rust
//! Tries the text field of meiga by hand, in the console: the field of
//! `meiga_core::ui::field`, which the names of the tabs will use, drawn as a
//! line of text, with the keys that the console gives, which are the ones
//! that meiga gets, and with the clipboard of Windows.
//!
//! ```text
//! cargo run -p meiga-win --example field -- [--columns N] [--limit N] [text]
//! ```
//!
//! The field shows N cells, 20 by default, or fewer if the console is
//! narrower, and holds at most N UTF-16 code units, 1000 by default. With
//! `text`, it starts with it, all selected. Enter shows its text, and starts
//! again with an empty field; Esc ends. Under the field, a line says how many
//! code units it has, and what the last key did.
//!
//! The terminal where it runs takes some keys of the field for itself:
//! Windows Terminal pastes with Ctrl+Shift+V and Shift+Insert, and often
//! with Ctrl+V, and copies with Ctrl+C, Ctrl+Shift+C and Ctrl+Insert while
//! it has a selection of its own; meiga pastes with Ctrl+V and
//! Ctrl+Shift+V, and copies with Ctrl+C and Ctrl+Shift+C while it has a
//! selection. They type what they paste, as keys. So F5 also asks the field
//! to paste the clipboard. The field shows the characters without width,
//! such as a combining accent, as meiga draws them until subphase 8.1:
//! without a cell. The line under it names them by their code point.
```

- **O que fai.** Mostra o campo de `meiga_core::ui::field`, que usarán os nomes das tabs, coma unha liña de texto, coas teclas que dá a consola e co portapapeis de Windows. O bloque `text` é o uso, e o resto di o que se ve enriba: as celas e as unidades por defecto, o texto do principio, Intro, Esc e a liña de abaixo.
- **As teclas que colle o terminal.** O exemplo corre nun terminal, que colle para si algunhas teclas do campo antes de que cheguen á consola. O Windows Terminal pega con Ctrl+Maiús+V e Maiús+Insert, e moitas veces con Ctrl+V, e copia con Ctrl+C, Ctrl+Maiús+C e Ctrl+Insert mentres ten unha selección súa. meiga pega con Ctrl+V e Ctrl+Maiús+V, e copia con Ctrl+C e Ctrl+Maiús+C mentres ten unha selección ([Código › meiga-core › `shortcut.rs`](meiga-core.md#cratesmeiga-coresrcshortcutrs)).
- **Pegan teclas.** Os terminais envían o texto que pegan coma se se tecleara ([Tecnoloxías › Pegar no terminal](../tecnoloxias.md#47-pegar-no-terminal-o-filtro-e-o-bracketed-paste)): o campo recibiríao coma escrito, sen pasar por `paste`, que o deixa nunha liña ([ADR 0030](../adr/0030-o-campo-de-texto.md), decisión 5), e cada salto de liña sería un Intro, que no exemplo mostra o texto e empeza outra vez. Por iso F5 tamén lle pide ao campo que pegue o portapapeis: así se proba `paste` en calquera terminal.
- **Os caracteres sen ancho**, coma un acento combinado, móstraos o campo coma os debuxa meiga ata a subfase 8.1: sen cela ([Código › meiga-core › `text.rs`](meiga-core.md#cratesmeiga-coresrctextrs)). Un `é` escrito coma `e` e un acento vese coma `e`, pero o cursor do campo salta os dous á vez, porque son un grafema, e Retroceso borra só o acento ([ADR 0030](../adr/0030-o-campo-de-texto.md), decisión 2). A liña de abaixo nomea eses caracteres polo seu punto de código, que si se ve ([`quoted`](#o-nome-dunha-tecla-quoted-e-key_name)).

### As importacións e as constantes

```rust
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::iter;
use std::ops::RangeInclusive;
use std::process::ExitCode;
use std::ptr;

use meiga_core::input::{ControlKeys, KeyEvent};
use meiga_core::text::{self, CellChar};
use meiga_core::ui::field::{Field, Reply, Shown};
use meiga_win::clipboard;
use meiga_win::window::{Window, WindowOptions};
use windows_sys::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{
    CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT,
    ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    GetConsoleMode, GetConsoleScreenBufferInfo, GetStdHandle, INPUT_RECORD, KEY_EVENT,
    KEY_EVENT_RECORD, ReadConsoleInputW, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleMode,
};
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT,
};

const USAGE: &str =
    "Usage: cargo run -p meiga-win --example field -- [--columns N] [--limit N] [text]";

/// The exit code when the command line is wrong, as in meiga.
const USAGE_ERROR: u8 = 2;

/// The keys that the example takes for itself.
const VK_RETURN: u16 = 0x0d;
const VK_ESCAPE: u16 = 0x1b;
const VK_F5: u16 = 0x74;

/// The cells that a text copied or pasted takes in the line under the
/// field.
const PREVIEW: usize = 24;
```

- **De `meiga-core`:** o campo, `Field`, a súa resposta a cada tecla, `Reply`, e o que mostra, `Shown` ([`ui/field/mod.rs`](meiga-core.md#cratesmeiga-coresrcuifieldmodrs)); os eventos de tecla, [`KeyEvent`](meiga-core.md#keyevent), coas súas teclas modificadoras, [`ControlKeys`](meiga-core.md#controlkeys); e o texto en celas, `text` e `CellChar` ([`text.rs`](meiga-core.md#cratesmeiga-coresrctextrs)). **De `meiga-win`:** o [portapapeis](#cratesmeiga-winsrcclipboardrs) e a [xanela](#windowoptions-e-window), coma os usaría outro crate.
- **De `windows-sys`:** a consola, a espera e as mensaxes. Un exemplo pode usar as dependencias do seu crate, e `meiga-win` xa tiña as *features* de todo o que usa ([`Cargo.toml`](#cratesmeiga-wincargotoml)): `Win32_Foundation`, `Win32_System_Console`, `Win32_System_Threading` e `Win32_UI_WindowsAndMessaging`.
- **`USAGE` e `USAGE_ERROR`:** o uso, que se mostra cunha liña de comandos que non vale, e o código de saída de entón, 2, coma en meiga ([Código › meiga › `main.rs`](meiga.md#cratesmeigasrcmainrs)).
- **`VK_RETURN`, `VK_ESCAPE` e `VK_F5`:** os códigos de tecla virtual de Intro, Esc e F5, as teclas que colle o exemplo ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)).
- **`PREVIEW`:** as celas que ocupa na liña de abaixo un texto copiado ou pegado, 24 ([`preview`](#a-liña-de-abaixo-fitted-e-preview)).

### A liña de comandos: `main`, `Options` e `number`

```rust
fn main() -> ExitCode {
    let options = match Options::parse(env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\n\n{USAGE}");
            return ExitCode::from(USAGE_ERROR);
        }
    };
    match run(&options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// What the command line asks for.
struct Options {
    columns: usize,
    limit: usize,
    text: Option<String>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self {
            columns: 20,
            limit: 1000,
            text: None,
        };
        let mut words = Vec::new();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--columns" => options.columns = number(args.next(), "--columns", 1..=500)?,
                "--limit" => options.limit = number(args.next(), "--limit", 1..=100_000)?,
                _ => words.push(arg),
            }
        }
        if !words.is_empty() {
            options.text = Some(words.join(" "));
        }
        Ok(options)
    }
}

/// The number of an option, which has to be in `range`.
fn number(
    value: Option<String>,
    option: &str,
    range: RangeInclusive<usize>,
) -> Result<usize, String> {
    value
        .and_then(|value| value.parse().ok())
        .filter(|number| range.contains(number))
        .ok_or_else(|| {
            format!(
                "{option} needs a number from {} to {}.",
                range.start(),
                range.end()
            )
        })
}
```

- **`main`** le as opcións, corre o exemplo e devolve o código de saída: 0, se remata con Esc; 1, se `run` falla, co erro na saída de erros, por exemplo sen consola; e 2, cunha liña de comandos que non vale, co erro e o uso. O exemplo non chama a `process::exit`, que sae sen destruír nada: `run` volta, e o seu `Console` deixa a consola cos modos de antes ([`Drop`](#os-modos-de-antes-drop)).
- **`Options::parse`** recibe os argumentos sen o primeiro, o nome do programa (`skip(1)`). `--columns` e `--limit` levan o seu número no argumento seguinte, que `args.next()` colle do mesmo iterador, dentro do bucle: por iso `args` é `mut`. As opcións poden ir en calquera sitio, e os outros argumentos son o texto, xuntos con espazos: tamén os que empezan por `--` e non son unha opción.
- **`number`** dá o número dunha opción, se está no seu rango. `and_then` dá `None` se a opción vai ao final, sen valor, ou se o valor non é un número (`parse().ok()`); `filter`, se está fóra do rango; e `ok_or_else` converte o `None` na mensaxe, cos dous extremos do rango: `--limit needs a number from 1 to 100000.` `1..=500` é un `RangeInclusive`, que inclúe o 500.

### O bucle: `run` e `field_columns`

```rust
fn run(options: &Options) -> Result<(), Box<dyn Error>> {
    // The clipboard needs a window of this thread: this one, never shown.
    let window = Window::create(&WindowOptions {
        title: "meiga: the text field",
        title_bar: false,
    })?;
    let console = Console::open()?;
    let columns = field_columns(options.columns, console.width());
    let mut field = Field::new(options.limit);
    field.set_columns(columns);
    if let Some(text) = &options.text {
        field.set_text(text);
        field.select_all();
    }
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "A field of {columns} cells and at most {} UTF-16 code units. Enter shows its text, Esc \
         ends, and F5 pastes.",
        options.limit
    )?;
    let mut status = "Type.".to_owned();
    let mut high = None;
    loop {
        // The console can get narrower or wider while the example runs.
        let width = console.width();
        let columns = field_columns(options.columns, width);
        field.set_columns(columns);
        draw(&mut out, &field, columns, &status, width)?;
        let event = console.next_key()?;
        let reply = if event.down && event.key == VK_F5 {
            Reply::Paste
        } else {
            field.key(&event)
        };
        let name = key_name(&event, &mut high);
        status = match reply {
            Reply::Copy(text) => match clipboard::write_text(&window, &text) {
                Ok(()) => format!("{name}: «{}» went to the clipboard.", preview(&text)),
                Err(error) => format!("{name}: the clipboard is busy: {error}"),
            },
            Reply::Paste => match clipboard::read_text(&window) {
                Ok(Some(text)) => {
                    field.paste(&text);
                    format!("{name}: «{}» came from the clipboard.", preview(&text))
                }
                Ok(None) => format!("{name}: the clipboard has no text."),
                Err(error) => format!("{name}: the clipboard is busy: {error}"),
            },
            Reply::Taken => format!("{name}: the field took it."),
            // A key that goes up and does nothing: the line stays.
            Reply::Ignored if !event.down => status,
            Reply::Ignored => match event.key {
                VK_RETURN => {
                    // The text can take more than a line: what was drawn
                    // under the field goes away first.
                    write!(out, "\r\x1b[JIts text: «{}»\r\n", field.text())?;
                    field.set_text("");
                    format!("{name}: the field starts again.")
                }
                VK_ESCAPE => {
                    write!(out, "\r\n\r\n")?;
                    return Ok(());
                }
                _ => format!("{name}: not a key of the field."),
            },
        };
    }
}

/// The cells of a field of `wanted` cells in a console of `width` columns:
/// fewer if they do not fit with the brackets and a free column, so that
/// its line never wraps.
fn field_columns(wanted: usize, width: usize) -> usize {
    wanted.min(width.saturating_sub(3).max(1))
}
```

Paso a paso:

1. **A xanela.** O portapapeis ábrese para unha xanela do fío que o usa ([`Open`](#open-e-global)), e copiar fai dela a súa dona. O exemplo crea unha [`Window`](#windowcreate) só para iso, sen a barra de título de meiga: `create` déixaa oculta, e só a mostraría [`run`](#windowrun), que o exemplo non chama. Nunca se ve, nin na barra de tarefas. Sen `run` non ten *handler*, e o [*window procedure*](#window_proc) pásalle case todas as súas mensaxes a `DefWindowProcW`.
2. **A consola** ([`Console::open`](#a-consola-console-open-e-width)): a súa entrada dá os eventos de tecla enteiros, e a súa saída entende as secuencias VT.
3. **As celas do campo** ao empezar, con `field_columns`, máis abaixo: as de `--columns`, ou menos se non caben na consola.
4. **O campo.** `Field::new` crea un campo baleiro co límite, que non mostra nada ata que sabe cantas celas ten: `set_columns`. Cun texto, `set_text` pono, nunha liña e cortado ao límite, co cursor ao final, e `select_all` selecciónao todo.
5. **A saída estándar**, bloqueada para este fío mentres dura o exemplo (`lock`), recibe a liña do principio, coas celas de entón.
6. **O bucle.** Antes de cada debuxo, mide outra vez a consola, que pode estreitarse ou ensancharse mentres corre o exemplo, coma di o comentario, e dálle ao campo as celas que caben agora, con `set_columns`: se son as mesmas, nada cambia, e se non, a parte do texto que mostra o campo móvese o xusto para que se vexa o cursor. Despois debuxa o campo ([`draw`](#o-campo-na-consola-draw-e-push_cell)), agarda a seguinte tecla ([`next_key`](#a-espera-next_key)), dálla ao campo con `Field::key` e garda para a liña de abaixo o que fixo, co nome da tecla ([`key_name`](#o-nome-dunha-tecla-quoted-e-key_name)). Cada evento, tamén o dunha tecla que sobe, debuxa o campo outra vez. O `columns` do bucle tapa o de fóra, que só serve para empezar.

O que fai o exemplo con cada resposta do campo:

| Resposta | Que fai o exemplo |
|---|---|
| `Copy(text)` | Pon `text` no portapapeis, con [`write_text`](#write_text-e-units). Chega con Ctrl+C e Ctrl+Insert, que copian a selección, e con Ctrl+X e Maiús+Supr, que a cortan: o campo xa a quitou do texto. |
| `Paste` | Le o portapapeis con [`read_text`](#read_text) e dálle o texto a `Field::paste`, que o pega nunha liña, no canto da selección, e só o que colle (ADR 0030, decisións 5 e 6). Chega con Ctrl+V e Maiús+Insert; con F5, que baixa, dáa o propio exemplo, sen pasarlle a tecla ao campo. |
| `Taken` | Nada máis: o campo xa fixo o seu traballo. |
| `Ignored`, cunha tecla que sobe | Nada: a liña de abaixo queda coma estaba. |
| `Ignored`, con Intro | Borra desde a liña do campo ata o final da pantalla (`ESC [ J`) e escribe alí o texto, que pode ocupar máis dunha liña, coma di o comentario: así non queda nada da liña de abaixo. Despois pasa á liña seguinte, onde irá o campo, e baleira o campo con `set_text("")`, que tamén esquece o que había para desfacer. |
| `Ignored`, con Esc | Baixa dúas liñas, ata debaixo da liña de abaixo, e remata. |
| `Ignored`, con outra tecla | Di que non é unha tecla do campo: ↑ e ↓ sen Maiús, Tab, RePáx e AvPáx, as teclas F, as modificadoras soas, coma Maiús ao baixar, as letras con Alt só, que o campo deixa para os menús da xanela, e as de Ctrl que non son ordes, coma Ctrl+B. |

- **`field_columns`** dá as celas dun campo de `wanted` celas nunha consola de `width` columnas: como moito as que caben cos dous corchetes e unha columna libre (`width - 3`), e polo menos unha. Así a liña do campo nunca se parte, coma di o comentario: se se partise, `ESC [ 1 A` subiría á súa segunda fila, e o seguinte debuxo empezaría alí ([`draw`](#o-campo-na-consola-draw-e-push_cell)).
- **F5** pega con calquera tecla modificadora, e o campo non recibe esa tecla ao baixar.
- **Intro e Esc** fan o seu con ou sen modificadoras: o campo non colle ningún dos dous.
- **Os erros do portapapeis** non rematan o exemplo: van á liña de abaixo, sexa porque outro programa o ten aberto ou por outro fallo (`the clipboard is busy`). Os da consola e da saída, si: `?` devólveos a `main`.
- **`status`** é o texto da liña de abaixo, e garda o da tecla anterior: `Reply::Ignored if !event.down => status` volta deixalo igual. O `match` move o `String` á mesma variábel, sen copialo.
- **`high`** garda a primeira metade dun carácter de fóra do plano básico, para o seu nome ([`key_name`](#o-nome-dunha-tecla-quoted-e-key_name)); o campo garda a súa.

### O campo na consola: `draw` e `push_cell`

```rust
/// Draws the field, between brackets and with the selection in reverse
/// video, and the line under it, instead of what the console had from the
/// line of its cursor down; and puts that cursor where the caret is, which
/// the next drawing starts from.
fn draw(
    out: &mut impl Write,
    field: &Field,
    columns: usize,
    status: &str,
    width: usize,
) -> io::Result<()> {
    let mut cells = Vec::new();
    let Shown { caret, selection } = field.show(&mut cells);
    let mut line = String::from("[");
    for (index, &cell) in cells.iter().enumerate() {
        if index == selection.start && !selection.is_empty() {
            line.push_str("\x1b[7m");
        }
        push_cell(&mut line, cell);
        if index + 1 == selection.end && !selection.is_empty() {
            line.push_str("\x1b[27m");
        }
    }
    line.extend(iter::repeat_n(' ', columns.saturating_sub(cells.len())));
    line.push(']');
    let units: usize = field.text().chars().map(char::len_utf16).sum();
    let under = fitted(
        &format!("{units} of {} UTF-16 code units · {status}", field.limit()),
        width.saturating_sub(1),
    );
    write!(out, "\r\x1b[J{line}\r\n{under}\x1b[1A\x1b[{}G", caret + 2)?;
    out.flush()
}

/// Adds what `cell` shows to `line`: the right half of a wide character is
/// already there.
fn push_cell(line: &mut String, cell: CellChar) {
    match cell {
        CellChar::Blank => line.push(' '),
        CellChar::Narrow(c) | CellChar::WideLeft(c) => line.push(c),
        CellChar::WideRight(_) => {}
    }
}
```

- **As celas.** `Field::show` pon en `cells` as celas da parte do texto que mostra o campo, como moito tantas coma as súas, e devolve o resto do que mostra (`Shown`): a cela onde vai o cursor, sempre unha das do campo, tamén ao final dun texto que non cabe; e as celas seleccionadas, ningunha sen selección. Se o texto non cabe, mostra a parte onde está o cursor, e unha letra ancha que corta o lado dereito vai coma unha cela baleira (ADR 0030, decisión 7). `let Shown { caret, selection } = …` desestrutura o resultado nas súas dúas partes.
- **A liña do campo** vai entre corchetes, coa selección en inverso: `ESC [ 7 m` antes da súa primeira cela, e `ESC [ 27 m`, que o quita, despois da última ([Tecnoloxías › As secuencias de control](../tecnoloxias.md#35-as-secuencias-de-control)). Despois do texto, espazos ata completar as celas: `iter::repeat_n` dá un espazo tantas veces coma celas faltan.
- **`push_cell`** engade o que mostra cada cela: un espazo nunha baleira, o carácter nunha estreita ou na metade esquerda dunha ancha, e nada na metade dereita, porque o carácter ancho xa ocupa as dúas columnas na consola.
- **A liña de abaixo:** as unidades de UTF-16 do texto, que o exemplo conta coma o campo (`char::len_utf16`, 1 ou 2 por carácter), porque o campo non as publica; o límite; e o que fixo a última tecla. Córtaa [`fitted`](#a-liña-de-abaixo-fitted-e-preview) ao ancho da consola menos unha columna, que queda libre, coma despois do campo.
- **As secuencias**, nunha soa escritura: `\r` volta ao principio da liña do campo, e `ESC [ J` borra desde alí ata o final da pantalla: a liña do campo, a de abaixo e o que quedase debaixo delas, coma di o comentario. Despois van a liña do campo, `\r\n` e a liña de abaixo; `ESC [ 1 A` sobe á liña do campo; e `ESC [ n G` leva o cursor da consola á columna *n*, contada desde 1: a do cursor do campo, `caret + 2`, porque a primeira é a do corchete. Así, o cursor da consola fai de cursor do campo, e o seguinte debuxo empeza na liña do campo, no sitio do anterior.
- **`flush`.** A saída estándar garda o que se escribe ata cada salto de liña, e o debuxo remata despois do último: `flush` envía o resto á consola no momento.

### A liña de abaixo: `fitted` e `preview`

```rust
/// `text`, cut to `columns` cells with an ellipsis.
fn fitted(text: &str, columns: usize) -> String {
    let mut cells = Vec::new();
    text::fit(text, columns, &mut cells);
    let mut out = String::new();
    for cell in cells {
        push_cell(&mut out, cell);
    }
    out
}

/// The start of `text`, for the line under the field, with its control
/// characters in sight, as the symbols that Unicode has for them: a tab is
/// ␉, and a line break, ␍␊.
fn preview(text: &str) -> String {
    let visible: String = text
        .chars()
        .map(|c| match c {
            '\0'..='\x1f' => char::from_u32(0x2400 + u32::from(c)).unwrap_or(c),
            '\x7f' => '\u{2421}',
            c => c,
        })
        .collect();
    fitted(&visible, PREVIEW)
}
```

- **`fitted`** corta un texto ás celas que se lle dan, cun `…` na última se non cabe, con [`text::fit`](meiga-core.md#cratesmeiga-coresrctextrs), coma os títulos das tabs e os textos dos menús, e volta facer un texto coas celas, con `push_cell`. Os caracteres sen ancho, coma os de control ou un acento combinado, non teñen cela, así que non chegan á liña: por iso `preview` cambia os de control polos seus símbolos, e `quoted` nomea polo seu punto de código o carácter sen ancho dunha tecla.
- **`preview`** é o principio do texto que vai ao portapapeis ou vén del, en 24 celas (`PREVIEW`). Antes de cortalo, cambia cada carácter de control polo símbolo que lle dá Unicode, no bloque *Control Pictures*, coma o exemplo [`conpty`](#cratesmeiga-winexamplesconptyrs): os de U+0000 a U+001F, polo de U+2400 máis o seu número, e DEL, U+007F, por ␡, U+2421. Así se ven o tabulador, ␉, e os saltos de liña, coma CR LF, ␍␊: o que o campo converte en espazos ao pegar, ou quita (ADR 0030, decisión 5). Un portapapeis con `un`, un tabulador e `dous` móstrase `un␉dous`, e o campo pega `un dous`. O texto que se copia nunca leva caracteres de control, porque o campo non os garda.
- `char::from_u32` dá un `Option`, porque non todos os números son un carácter; os de U+2400 a U+241F si o son, e `unwrap_or(c)` só evita un `unwrap`, que Clippy non permite ([Tecnoloxías › *Lints*](../tecnoloxias.md#7-lints-rustc-e-clippy)).
- Os caracteres de control de U+0080 a U+009F, coma NEL (U+0085), que o campo tamén converte nun espazo, non cambian: seguen sen cela, e non se ven.

### O nome dunha tecla: `quoted` e `key_name`

```rust
/// `c` between quotes or, if it takes no cell, such as a combining accent,
/// its code point, which shows something.
fn quoted(c: char) -> String {
    let mut utf8 = [0; 4];
    if text::width(c.encode_utf8(&mut utf8)) == 0 {
        format!("U+{:04X}", u32::from(c))
    } else {
        format!("«{c}»")
    }
}

/// The name of the key of `event`, with its modifier keys, or the character
/// that it writes. A character outside the Basic Multilingual Plane comes
/// in two keys: `high` keeps its first half until the second one.
fn key_name(event: &KeyEvent, high: &mut Option<u16>) -> String {
    let controls = event.controls;
    // Windows writes characters without Ctrl and Alt, or with both, which
    // it takes as AltGr.
    let writes = controls.ctrl() == controls.alt();
    match event.character {
        unit @ 0xd800..=0xdbff if writes => {
            *high = Some(unit);
            return "The first half of a character".to_owned();
        }
        unit @ 0xdc00..=0xdfff if writes => {
            let pair = high
                .take()
                .map(|high| char::decode_utf16([high, unit]).next());
            return match pair {
                Some(Some(Ok(c))) => quoted(c),
                _ => "The second half of a character".to_owned(),
            };
        }
        unit if writes => {
            if let Some(c) =
                char::from_u32(u32::from(unit)).filter(|c| *c != ' ' && !c.is_control())
            {
                return quoted(c);
            }
        }
        _ => {}
    }
    let mut name = String::new();
    let modifier = matches!(event.key, 0x10..=0x12);
    if !modifier {
        if controls.alt_gr() {
            name.push_str("AltGr+");
        } else {
            if controls.ctrl() {
                name.push_str("Ctrl+");
            }
            if controls.alt() {
                name.push_str("Alt+");
            }
        }
        if controls.shift() {
            name.push_str("Shift+");
        }
    }
    let key = match event.key {
        0x08 => "Backspace".to_owned(),
        0x09 => "Tab".to_owned(),
        0x0d => "Enter".to_owned(),
        0x10 => "Shift".to_owned(),
        0x11 => "Ctrl".to_owned(),
        0x12 => "Alt".to_owned(),
        0x1b => "Esc".to_owned(),
        0x20 => "Space".to_owned(),
        0x21 => "Page Up".to_owned(),
        0x22 => "Page Down".to_owned(),
        0x23 => "End".to_owned(),
        0x24 => "Home".to_owned(),
        0x25 => "←".to_owned(),
        0x26 => "↑".to_owned(),
        0x27 => "→".to_owned(),
        0x28 => "↓".to_owned(),
        0x2d => "Insert".to_owned(),
        0x2e => "Delete".to_owned(),
        key @ 0x70..=0x87 => format!("F{}", key - 0x6f),
        key @ (0x30..=0x39 | 0x41..=0x5a) => char::from(key as u8).to_string(),
        key => format!("the key {key:#04x}"),
    };
    name + &key
}
```

- **`quoted`** pon un carácter entre comiñas, `«a»`, ou, se non ocupa ningunha cela, coma un acento combinado, un selector de variante ou o ZWJ dun emoji, o seu punto de código, `U+0301`, que si se ve na liña de abaixo. `encode_utf8` escribe o carácter en UTF-8 nun *array* de catro bytes, sen reservar memoria, para medilo con [`text::width`](meiga-core.md#cratesmeiga-coresrctextrs); e `{:04X}` escribe o número en hexadecimal, en maiúsculas e con polo menos catro cifras, coma se escriben os puntos de código.
- **Se a tecla escribe un carácter,** o nome é o carácter, con `quoted`. Para o nome, escribe sen Ctrl nin Alt, ou cos dous, coma di o comentario: Windows toma calquera Ctrl con calquera Alt coma AltGr, e o Ctrl esquerdo e o Alt esquerdo con E escriben € no teclado español ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)). O campo tamén escribe eses caracteres ([`ui/field/keys.rs`](meiga-core.md#cratesmeiga-coresrcuifieldkeysrs)). Con Ctrl só ou con Alt só, o nome é o da tecla, coas súas modificadoras: `Ctrl+B`, `Alt+F`. O espazo e os caracteres de control, coma o de Intro ou o de Tab, van co nome da tecla: `char::from_u32` converte a unidade nun carácter, e `filter` quítaos.
- **As dúas metades** dun carácter de fóra do plano básico, coma a maioría dos emoji, chegan en dúas teclas ([`KeyEvent`](meiga-core.md#keyevent)). A primeira chámase `The first half of a character`, e queda en `high`; coa segunda, `char::decode_utf16` xúntaas, e o nome é o carácter enteiro, tamén con `quoted`: `«😀»`. Unha segunda metade sen a primeira é `The second half of a character`. `take` saca a primeira metade e deixa `high` baleiro. Ao contrario ca o campo, `key_name` non esquece a primeira metade se chega outra tecla antes da segunda: unha segunda metade solta que chegase despois levaría o nome do carácter das dúas, que o campo non escribiu.
- **As outras teclas** van co seu nome, coas modificadoras diante: `AltGr+`, se son o Ctrl esquerdo e o Alt dereito, coma os dá AltGr ([`alt_gr`](meiga-core.md#controlkeys)), ou `Ctrl+` e `Alt+`; e despois `Shift+`. As modificadoras soas, os códigos `0x10` a `0x12` (Maiús, Ctrl e Alt), van sen elas: `Shift`, e non `Shift+Shift`.
- **Os nomes** van en inglés, coma as outras mensaxes de meiga: Retroceso é `Backspace`, Supr é `Delete`, e as frechas, `←`, `↑`, `→` e `↓`. As teclas F, de F1 a F24 (`0x70` a `0x87`), levan o seu número; os números e as letras, o seu carácter, porque o seu código é o do carácter en ASCII; e as demais, o código: `the key 0xdb`. `{key:#04x}` escribe o número en hexadecimal, con `0x` e polo menos dúas cifras.

### A consola: `Console`, `open` e `width`

```rust
/// The console of the example: its input gives whole key events, and its
/// output understands VT sequences, until it is dropped, which gives them
/// back the modes that they had.
struct Console {
    input: HANDLE,
    output: HANDLE,
    modes: Option<(CONSOLE_MODE, CONSOLE_MODE)>,
}

impl Console {
    fn open() -> io::Result<Self> {
        // SAFETY: GetStdHandle has no preconditions.
        let (input, output) = unsafe {
            (
                GetStdHandle(STD_INPUT_HANDLE),
                GetStdHandle(STD_OUTPUT_HANDLE),
            )
        };
        let mut console = Self {
            input,
            output,
            modes: None,
        };
        let (mut input_mode, mut output_mode) = (0, 0);
        // SAFETY: GetConsoleMode fails for a handle that is not of a
        // console, and the modes are valid to write.
        let console_handles = unsafe {
            GetConsoleMode(input, &mut input_mode) != 0
                && GetConsoleMode(output, &mut output_mode) != 0
        };
        if !console_handles {
            return Err(io::Error::other(
                "The example needs a console: run it in one, without redirecting its input or its \
                 output.",
            ));
        }
        console.modes = Some((input_mode, output_mode));
        let keys = input_mode
            & !(ENABLE_PROCESSED_INPUT
                | ENABLE_LINE_INPUT
                | ENABLE_ECHO_INPUT
                | ENABLE_VIRTUAL_TERMINAL_INPUT);
        // SAFETY: both handles are of the console, as GetConsoleMode said.
        let set = unsafe {
            SetConsoleMode(input, keys) != 0
                && SetConsoleMode(output, output_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
        };
        if !set {
            return Err(io::Error::last_os_error());
        }
        Ok(console)
    }
```

- **`Console`** garda os *handles* da entrada e da saída da consola, e os modos que tiñan ao abrila, para devolvérllelos ao final.
- **Os *handles*.** `GetStdHandle` dá os da entrada e da saída estándar do proceso. Se van redirixidos a un arquivo ou a unha tubaxe, non son dunha consola, e `GetConsoleMode`, que le o modo dunha consola, falla: o exemplo remata cun erro que pide unha consola.
- **Os modos de antes** gárdanse en `modes` antes de cambialos: se `SetConsoleMode` falla, o `return` destrúe o `Console`, e o seu [`Drop`](#os-modos-de-antes-drop) volta pór os dous. O erro lese antes, con `last_os_error`, porque o valor do `return` calcúlase antes de destruír nada; e, se o primeiro `SetConsoleMode` falla, `&&` non chama ao segundo.

[`SetConsoleMode`](https://learn.microsoft.com/windows/console/setconsolemode) cambia o que fai a consola coa entrada e coa saída. O exemplo quita catro modos da entrada, pon un na saída, e deixa o resto coma estaba:

| Modo | Que fai | No exemplo |
|---|---|---|
| `ENABLE_PROCESSED_INPUT` | Ctrl+C non chega coma tecla: é un sinal, que por defecto remata o programa. | Fóra: Ctrl+C chega coma tecla, e copia no campo. |
| `ENABLE_LINE_INPUT` e `ENABLE_ECHO_INPUT` | `ReadFile` e `ReadConsole` dan liñas enteiras, e a consola mostra o que se escribe. | Fóra. `ReadConsoleInputW`, coa que le o exemplo, non os usa. |
| `ENABLE_VIRTUAL_TERMINAL_INPUT` | A consola converte as teclas nas secuencias VT dun terminal de Unix ([Tecnoloxías › As teclas no terminal](../tecnoloxias.md#42-as-teclas-no-terminal-win32-input-mode-e-vt)). | Fóra: as teclas chegan coma eventos enteiros. |
| `ENABLE_VIRTUAL_TERMINAL_PROCESSING`, da saída | A consola interpreta as secuencias VT que escribe o programa. | Dentro: o exemplo debuxa con elas. |

```rust
    /// The number of columns of the window of the console, or 80 if it does
    /// not say.
    fn width(&self) -> usize {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        // SAFETY: the handle is the output of the console, and `info` is
        // valid to write.
        if unsafe { GetConsoleScreenBufferInfo(self.output, &mut info) } == 0 {
            return 80;
        }
        let window = info.srWindow;
        usize::try_from(i32::from(window.Right) - i32::from(window.Left) + 1).unwrap_or(80)
    }
```

- **`width`** dá as columnas da xanela da consola, a parte do seu búfer que se ve (`srWindow`), con [`GetConsoleScreenBufferInfo`](https://learn.microsoft.com/windows/console/getconsolescreenbufferinfo): o búfer pode ser máis ancho ca a xanela. Os dous bordos cóntanse, de aí o `+ 1`. Se a función falla, 80; e tamén se a resta non dese un número que `usize::try_from` acepte.
- `CONSOLE_SCREEN_BUFFER_INFO::default()` dá a estrutura chea de ceros, coma `INPUT_RECORD::default()` e `MSG::default()` en [`next_key`](#a-espera-next_key): só a chamada a Windows vai nun bloque `unsafe`.
- O exemplo pregúntao antes de cada debuxo, para as celas do campo e para a liña de abaixo ([`run`](#o-bucle-run-e-field_columns)).

### A espera: `next_key`

```rust
    /// The next key that goes down or up, as meiga gets it. Meanwhile, the
    /// window of the thread gets its messages: after a copy, it owns the
    /// clipboard, and another program that takes it waits for the window
    /// to get a message.
    fn next_key(&self) -> io::Result<KeyEvent> {
        loop {
            // SAFETY: the handle is the input of the console, which stays
            // while the example runs.
            let woken =
                unsafe { MsgWaitForMultipleObjects(1, &self.input, 0, INFINITE, QS_ALLINPUT) };
            if woken == WAIT_OBJECT_0 {
                let mut record = INPUT_RECORD::default();
                let mut read = 0;
                // SAFETY: the record has room for one event, and `read` is
                // valid to write.
                if unsafe { ReadConsoleInputW(self.input, &mut record, 1, &mut read) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                if read == 1 && u32::from(record.EventType) == KEY_EVENT {
                    // SAFETY: the record is of a key, so its union holds a
                    // KEY_EVENT_RECORD.
                    return Ok(key_event(unsafe { &record.Event.KeyEvent }));
                }
            } else if woken == WAIT_OBJECT_0 + 1 {
                let mut message = MSG::default();
                // SAFETY: `message` is valid for PeekMessageW to fill in.
                while unsafe { PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                    // SAFETY: `message` holds the message that PeekMessageW
                    // took.
                    unsafe { DispatchMessageW(&message) };
                }
            } else {
                return Err(io::Error::last_os_error());
            }
        }
    }
}
```

- **Dúas cousas á vez.** Mentres agarda unha tecla, o fío trata tamén as mensaxes da súa xanela. Despois dun copiar, a xanela é a dona do portapapeis, e cando outro programa o baleira con `EmptyClipboard`, para copiar el, Windows envíalle [`WM_DESTROYCLIPBOARD`](https://learn.microsoft.com/windows/win32/dataxchg/wm-destroyclipboard): coma di o comentario, ese programa agarda a que a xanela reciba a mensaxe ([Tecnoloxías › O portapapeis de Windows](../tecnoloxias.md#46-o-portapapeis-de-windows)).
- **A espera.** [`MsgWaitForMultipleObjects`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-msgwaitformultipleobjects) agarda polas dúas, coma a xanela agarda polo temporizador e polas mensaxes ([Tecnoloxías › A espera do fío da interface](../tecnoloxias.md#26-temporizadores-e-a-espera-do-fío-da-interface)): o *handle* da entrada da consola, que está sinalado mentres ten eventos sen ler, e calquera mensaxe da cola do fío (`QS_ALLINPUT`), sen límite de tempo (`INFINITE`). Mentres tanto, o fío dorme. Devolve `WAIT_OBJECT_0` se é a consola, e `WAIT_OBJECT_0 + 1`, o número seguinte ao do último obxecto, se é unha mensaxe ([Tecnoloxías › O fin dun proceso e dos seus fíos](../tecnoloxias.md#61-o-fin-dun-proceso-e-dos-seus-fíos), *Agardar por varios obxectos á vez*).
- **Un evento da consola.** [`ReadConsoleInputW`](https://learn.microsoft.com/windows/console/readconsoleinput) le un, nun [`INPUT_RECORD`](https://learn.microsoft.com/windows/console/input-record-str): unha tecla, o rato, un cambio de tamaño, o foco ou un menú. O tipo, `EventType`, di que campo da unión `Event` vale. O exemplo só quere as teclas (`KEY_EVENT`), e salta o resto.
- **As mensaxes.** `PeekMessageW` con `PM_REMOVE` saca da cola cada mensaxe do fío, de calquera das súas xanelas ou do propio fío (o `HWND` nulo), e `DispatchMessageW` lévaa ao seu *window procedure*, ata que a cola queda baleira: a espera só esperta coas mensaxes que chegan despois da última vez que o fío mirou a cola, e unha que quedase nela non a espertaría. As que envía outro programa, coma `WM_DESTROYCLIPBOARD`, non van na cola: `PeekMessageW` trátaas antes de mirala, chamando con elas ao *window procedure*. Non hai `TranslateMessage`, porque a xanela nunca ten o teclado.
- **Os erros** da espera ou da lectura rematan o exemplo.

### Os modos de antes: `Drop`

```rust
impl Drop for Console {
    fn drop(&mut self) {
        if let Some((input, output)) = self.modes {
            // SAFETY: both handles are of the console, as GetConsoleMode
            // said when it gave these modes.
            unsafe {
                SetConsoleMode(self.input, input);
                SetConsoleMode(self.output, output);
            }
        }
    }
}
```

- Ao destruírse o `Console`, ao final de `run`, tamén cun erro, a consola volta ter os modos que tiña, e a shell que lanzou o exemplo atópaa coma a deixou. Se `open` non chegou a gardalos, porque os *handles* non eran dunha consola, non toca nada.
- Non pasa se o proceso remata sen destruír nada: con Ctrl+Break, que sempre é un sinal, tamén sen `ENABLE_PROCESSED_INPUT` ([*CTRL+C and CTRL+BREAK Signals*](https://learn.microsoft.com/windows/console/ctrl-c-and-ctrl-break-signals)), Windows remata o proceso no medio da espera, e a consola queda cos modos do exemplo.

### O evento de tecla: `key_event`

```rust
/// A key event of the console, as meiga gets it: the console gives the
/// same members, and the same bits of the modifier keys.
fn key_event(record: &KEY_EVENT_RECORD) -> KeyEvent {
    let controls = [
        ControlKeys::RIGHT_ALT,
        ControlKeys::LEFT_ALT,
        ControlKeys::RIGHT_CTRL,
        ControlKeys::LEFT_CTRL,
        ControlKeys::SHIFT,
        ControlKeys::NUM_LOCK,
        ControlKeys::SCROLL_LOCK,
        ControlKeys::CAPS_LOCK,
        ControlKeys::ENHANCED,
    ]
    .into_iter()
    .filter(|keys| record.dwControlKeyState & u32::from(keys.bits()) != 0)
    .fold(ControlKeys::empty(), |all, keys| all | keys);
    KeyEvent {
        key: record.wVirtualKeyCode,
        scan: record.wVirtualScanCode,
        // SAFETY: ReadConsoleInputW gives the character in UTF-16; any
        // value is a code unit.
        character: unsafe { record.uChar.UnicodeChar },
        down: record.bKeyDown != 0,
        controls,
        repeat: record.wRepeatCount,
    }
}
```

- **Os mesmos datos.** Un evento de tecla da consola, [`KEY_EVENT_RECORD`](https://learn.microsoft.com/windows/console/key-event-record-str), leva o mesmo ca un [`KeyEvent`](meiga-core.md#keyevent), con outros nomes: a tecla virtual, o código de exploración, o carácter en UTF-16, se baixa, as teclas modificadoras e as repeticións ([Tecnoloxías › As teclas no terminal](../tecnoloxias.md#42-as-teclas-no-terminal-win32-input-mode-e-vt)). O [teclado da xanela](#cratesmeiga-winsrckeyboardrs) fai os eventos de meiga coma estes, e meiga envíaos tal cal ao ConPTY co win32-input-mode, que os volta converter en eventos da consola: por iso o campo recibe no exemplo, dentro de meiga, as mesmas teclas que recibirá na xanela.
- **As modificadoras.** `ControlKeys` usa os bits de `dwControlKeyState` ([`ControlKeys`](meiga-core.md#controlkeys)), pero fóra de `meiga-core` non se pode crear cun número: o exemplo mira no evento da consola cada unha das nove constantes, deixa as que están (`filter`) e xúntaas con `|` (`fold`). Só esas nove, as mesmas que dá o teclado da xanela ([`control_keys`](#for_windows-e-control_keys)).
- **O carácter** vai nunha unión, `uChar`, coma unidade UTF-16 (`UnicodeChar`) ou coma carácter ANSI (`AsciiChar`): `ReadConsoleInputW`, a versión `W`, enche a de UTF-16, e calquera valor é unha unidade, coma di o `// SAFETY:`.
- **`bKeyDown`** é un `BOOL` de Windows, un número: calquera valor que non sexa 0, se a tecla baixa. E **`wRepeatCount`** son as repeticións, e o campo fai o traballo da tecla tantas veces (ADR 0030, decisión 7).

## `crates/meiga-win/examples/folders.rs`

Desde a subfase 5.1, un exemplo para probar a man o explorador ([ADR 0037](../adr/0037-a-listaxe-dos-cartafoles.md), decisións 1 e 8): o modelo de `meiga-core`, que desde a 5.2 debuxa tamén o panel do explorador de meiga ([Código › meiga › `explorer.rs`](meiga.md#cratesmeigasrcexplorerrs)), cos cartafoles que le [`folders.rs`](#cratesmeiga-winsrcfoldersrs), cada un no seu fío, na orde do Explorador de Windows, os cartafoles primeiro. Debúxao na consola, na pantalla enteira, coas teclas que dá a consola. Serve para probar coas teclas e cos cartafoles de verdade o que as probas comproban con listaxes feitas a man: entrar e subir, tamén por unha ligazón e, desde a 5.2, desde unha raíz a This PC, que lista as unidades, as ocultas, os erros, ler outra vez, e o tempo de cada lectura. O modelo explícase en [Código › meiga-core › `explorer/mod.rs`](meiga-core.md#cratesmeiga-coresrcexplorermodrs), e o seu sitio na arquitectura, en [Arquitectura › O explorador](../arquitectura.md#o-explorador). Vai en `meiga-win`, coma o do [campo de texto](#cratesmeiga-winexamplesfieldrs), porque usa a consola de Windows e a lectura deste crate.

```powershell
cargo run -p meiga-win --release --example folders                # o cartafol actual
cargo run -p meiga-win --release --example folders -- C:\Windows  # outro
```

Con `--release`, coma di o uso: o tempo de cada lectura, na segunda liña, é o dunha compilación optimizada, coma `meiga.exe`.

Cun cartafol coma o que prepara a [subfase](../subfases/5.1-listaxe.md#na-túa-máquina), con cinco cartafoles, un deles oculto, unha *junction* e seis arquivos, nunha consola de 16 filas:

```text
C:\Users\ana\AppData\Local\Temp\meiga-5.1-proba
12 entries (1 hidden, not shown), read and sorted in … ms
 atallo\ ->
 Canción 2\
 canción 10\
 pechado\
 src\
 Árbore.md
 file1.txt
 file-1.txt
 informe 2.txt
 informe 10.txt
 zeta.md


↑↓ PgUp PgDn Home End  →/Enter: open  ←/Backspace: up  Ctrl+H: hidden  F5  Esc
```

A primeira liña, en negra, é o cartafol; a segunda, cantas entradas ten, cantas son ocultas e se se mostran, e o que levou a última lectura; e debaixo, as entradas, coa seleccionada, `atallo\ ->`, en vídeo inverso. Os cartafoles levan `\` despois, as ligazóns ` ->`, e as ocultas vense apagadas. A última liña, apagada tamén, son as teclas:

| Tecla | Que fai |
|---|---|
| ↑ e ↓ | Moven a selección unha entrada ([`select_by`](meiga-core.md#a-selección-select-select_by-select_first-e-select_last)). |
| RePáx e AvPáx | Móvena unha páxina: as filas das entradas, menos unha. |
| Inicio e Fin | Seleccionan a primeira e a última. |
| → e Intro | Entran no cartafol seleccionado, se se pode abrir ([`enter`](meiga-core.md#ir-a-un-cartafol-open-open_at-enter-parent-this_pc-refresh-e-request)). |
| ← e Retroceso | Soben ao cartafol de enriba, e seleccionan nel o de onde veñen (`parent`). Desde a 5.2, desde unha raíz soben a This PC, que lista as unidades, e seleccionan nel a de onde veñen; e en This PC non fan nada. |
| Ctrl+H | Mostra ou agocha as ocultas ([`set_show_hidden`](meiga-core.md#os-ocultos-set_show_hidden-e-show_hidden)). |
| F5 | Le outra vez o cartafol (`refresh`). |
| Esc e Ctrl+C | Rematan o exemplo. Coa entrada sen `ENABLE_PROCESSED_INPUT`, Ctrl+C chega coma unha tecla, e o exemplo remata con ela. Desde `8564f40`, dio o comentario do módulo, pero non a liña das teclas; ata entón, ningún dos dous; atopouno a documentación do código. |

A segunda liña di:

| Cando | Que di |
|---|---|
| Mentres le un cartafol | `Reading` e o cartafol, con `…` ao final. |
| Se non puido ler o que mostra | `It could not be read: ` e o erro, coma `CreateFileW failed: Access is denied. (os error 5)`. |
| Se non | Cantas entradas ten, tamén as ocultas, `entry` ou `entries`; cantas son ocultas, e se se mostran, `shown`, ou non, `not shown`; e o tempo da última lectura que tomou o explorador, desde a petición ata a listaxe ordenada: `, read and sorted in … ms`. |

Desde a 5.2, ← e Retroceso nunha raíz soben a This PC, que lista as unidades, coa de onde veñen seleccionada. Nun equipo coas unidades C e D, desde `C:\`, nunha consola de 8 filas:

```text
This PC
2 entries (0 hidden, not shown), read and sorted in … ms
 C:\
 D:\



↑↓ PgUp PgDn Home End  →/Enter: open  ←/Backspace: up  Ctrl+H: hidden  F5  Esc
```

A primeira liña di `This PC`, e non a súa ruta, que é baleira ([`place`](#o-nome-de-this-pc-place)); e as raíces das unidades, que xa rematan en `\`, non levan outro despois. → ou Intro entran na seleccionada, coma en calquera cartafol.
Na 5.1, o exemplo probouse de principio a fin cunha proba temporal, fóra do repositorio, que lle daba teclas enteiras a través dun ConPTY, coma os pasos 8 a 12 da [subfase](../subfases/5.1-listaxe.md#na-túa-máquina): as ocultas, entrar nun cartafol e nunha *junction* e subir, un cartafol sen permiso, Fin, → nun arquivo, F5 e Esc. Todo foi coma di o modelo.

### O comentario do módulo de `folders`

```rust
//! Tries the explorer of meiga by hand, in the console: the model of
//! `meiga_core::explorer`, which the panel of the window draws too (subphase
//! 5.2), with the folders that `meiga_win::folders` reads, each one on a
//! thread of its own, in the order of the Explorer of Windows, the folders
//! first.
//!
//! ```text
//! cargo run -p meiga-win --release --example folders -- [folder]
//! ```
//!
//! It starts in `folder`, or in the current folder. The arrows, Page Up,
//! Page Down, Home and End move the selection; → and Enter open the folder
//! that is selected; ← and Backspace go up, to the folder that it is in, or
//! from a root to This PC, which lists the drives; Ctrl+H shows or hides
//! the hidden entries; F5 reads the folder again; and Esc, or Ctrl+C, ends.
//! The first line says the folder, and the second, how many entries it has,
//! and how long it took from the request to the sorted listing; or what it
//! reads, or why it could not. A folder ends with `\`, a link has `->` after
//! it, and a hidden entry is dim.
//!
//! It is not called `explorer`: an antivirus may watch a program called
//! `explorer.exe`, the name of the Explorer of Windows, more closely, and
//! where it did, in subphase 5.1, the first listing of the example took
//! hundreds of times longer with that name than with this one.
```

- **O que fai.** Proba a man o explorador de meiga, na consola: o modelo de `meiga_core::explorer`, que desde a 5.2 debuxa tamén o panel da xanela, cos cartafoles que le `meiga_win::folders`, cada un no seu fío, na orde do Explorador de Windows, os cartafoles primeiro. O bloque `text` é o uso, e o resto di o que se ve: onde empeza, as teclas, as dúas primeiras liñas e como vai cada entrada. «As frechas» son ↑ e ↓: → e ← fan outra cousa. Desde a 5.2, di tamén que ← e Retroceso soben desde unha raíz a This PC, que lista as unidades. Ata `5e139f6`, o comentario falaba en futuro do panel da 5.2, que xa debuxaba o modelo.
- **O nome.** Non se chama `explorer`, coma o módulo de `meiga-core`, senón `folders`, coma o de `meiga-win` (ADR 0037, decisión 8): un antivirus pode vixiar máis un programa chamado `explorer.exe`, o nome do Explorador de Windows, e onde o fixo, na 5.1, a primeira lectura do exemplo tardou centos de veces máis con ese nome ca con este, coma di o comentario.

### As importacións e as teclas

```rust
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::mem;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path;
use std::process::ExitCode;
use std::ptr;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use meiga_core::explorer::path::THIS_PC;
use meiga_core::explorer::{Explorer, Listing, Request, Ticket};
use meiga_core::text::{self, CellChar};
use meiga_win::folders::{self, Readings};
use windows_sys::Win32::Foundation::{FALSE, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{
    CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT,
    ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    ENABLE_WINDOW_INPUT, GetConsoleMode, GetConsoleScreenBufferInfo, GetStdHandle, INPUT_RECORD,
    KEY_EVENT, LEFT_CTRL_PRESSED, RIGHT_CTRL_PRESSED, ReadConsoleInputW, STD_INPUT_HANDLE,
    STD_OUTPUT_HANDLE, SetConsoleMode, WINDOW_BUFFER_SIZE_EVENT,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects,
};

const USAGE: &str = "Usage: cargo run -p meiga-win --release --example folders -- [folder]";

/// The exit code when the command line is wrong, as in meiga.
const USAGE_ERROR: u8 = 2;

/// The keys of the example.
const VK_BACK: u16 = 0x08;
const VK_RETURN: u16 = 0x0d;
const VK_ESCAPE: u16 = 0x1b;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_C: u16 = 0x43;
const VK_H: u16 = 0x48;
const VK_F5: u16 = 0x74;

/// How long the example waits, when it ends, for the threads that still
/// read: a folder of the network that does not answer may keep one longer.
const FINISH: Duration = Duration::from_secs(1);
```

- **De `meiga-core`**: o explorador, `Explorer`, a listaxe, `Listing`, a petición, `Request`, e o seu `Ticket` ([`explorer/mod.rs`](meiga-core.md#cratesmeiga-coresrcexplorermodrs)); desde a 5.2, a ruta de This PC, [`THIS_PC`](meiga-core.md#this-pc-this_pc); e o texto en celas, `text` e `CellChar` ([`text.rs`](meiga-core.md#cratesmeiga-coresrctextrs)). **De `meiga-win`**: [`folders`](#cratesmeiga-winsrcfoldersrs), coas súas `Readings`, coma os usaría outro crate.
- **De `windows-sys`**: a consola, o evento e a espera. Un exemplo pode usar as dependencias do seu crate, e `meiga-win` xa ten as *features* de todo o que usa ([`Cargo.toml`](#cratesmeiga-wincargotoml)).
- **De `std`**: `mem`, para `mem::take`; `path`, para `path::absolute`; `mpsc`, a canle das respostas; e `Instant` e `Duration`, o tempo de cada lectura.
- **`USAGE` e `USAGE_ERROR`**: o uso, e o código de saída cunha liña de comandos que non vale, 2, coma en meiga.
- **As teclas**, coma di o comentario: os códigos de tecla virtual das que colle o exemplo ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)), definidos eiquí, coma no `field`.
- **`FINISH`**: canto agarda o exemplo, ao rematar, polos fíos que aínda len, 1 s entre todos, coma di o comentario: un cartafol de rede que non responde pode deter un máis. Ata `129edac`, era o que agardaba polo fío da última lectura, o único que agardaba.

### A liña de comandos: `main`

```rust
fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let folder = args.next();
    if args.next().is_some() {
        eprintln!("{USAGE}");
        return ExitCode::from(USAGE_ERROR);
    }
    match run(folder.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
```

- **Un argumento como moito**, o cartafol: con máis, o uso e o código 2. Sen ningún, o cartafol actual.
- **O código de saída**: 0, con Esc ou Ctrl+C; 1, se `run` falla, co erro na saída de erros, por exemplo sen consola; e 2, cunha liña de comandos que non vale. Coma no `field`, non chama a `process::exit`: `run` volta, e o seu `Console` deixa a consola cos modos de antes.

### O bucle: `run`

```rust
fn run(folder: Option<&str>) -> Result<(), Box<dyn Error>> {
    let start = match folder {
        Some(folder) => path::absolute(folder)?,
        None => env::current_dir()?,
    };
    let start = start
        .to_str()
        .ok_or("The explorer only goes to folders whose path is valid Unicode.")?
        .to_owned();
    let console = Console::open()?;
    let mut answers = Answers::new()?;
    let mut explorer = Explorer::new(false);
    let mut took = None;
    let mut top = 0;
    let request = explorer.open(&start);
    answers.read(request)?;
    let mut out = io::stdout().lock();
    // The alternate screen, as a program of a whole screen, and no cursor.
    write!(out, "\x1b[?1049h\x1b[?25l")?;
    let result = (|| -> Result<(), Box<dyn Error>> {
        loop {
            let (width, height) = console.size();
            let rows = height.saturating_sub(3).max(1);
            let page = isize::try_from(rows.saturating_sub(1).max(1)).unwrap_or(1);
            top = scrolled(top, explorer.selected(), rows, explorer.len());
            draw(&mut out, &explorer, took, top, width, rows)?;
            match console.next(answers.event())? {
                Input::Answers => answers.take(&mut explorer, &mut took),
                Input::Resized => {}
                Input::Key { key, control } => {
                    let request = match key {
                        VK_UP => {
                            explorer.select_by(-1);
                            None
                        }
                        VK_DOWN => {
                            explorer.select_by(1);
                            None
                        }
                        VK_PRIOR => {
                            explorer.select_by(-page);
                            None
                        }
                        VK_NEXT => {
                            explorer.select_by(page);
                            None
                        }
                        VK_HOME => {
                            explorer.select_first();
                            None
                        }
                        VK_END => {
                            explorer.select_last();
                            None
                        }
                        VK_RIGHT | VK_RETURN => explorer.enter(),
                        VK_LEFT | VK_BACK => explorer.parent(),
                        VK_F5 => explorer.refresh(),
                        VK_H if control => {
                            explorer.set_show_hidden(!explorer.show_hidden());
                            None
                        }
                        VK_ESCAPE => return Ok(()),
                        VK_C if control => return Ok(()),
                        _ => None,
                    };
                    if let Some(request) = request {
                        answers.read(request)?;
                    }
                }
            }
        }
    })();
    write!(out, "\x1b[?25h\x1b[?1049l")?;
    out.flush()?;
    if !answers.finish() {
        eprintln!("A folder was still being read.");
    }
    result
}
```

Paso a paso:

1. **O cartafol do principio**: o do argumento, coa ruta enteira (`path::absolute`, que completa unha relativa co cartafol actual), ou o actual. Ten que ser Unicode válido, porque o explorador garda as rutas en `String`: se non, o erro que o di.
2. **A consola** ([`Console::open`](#a-consola-input-e-console)), as respostas ([`Answers`](#as-respostas-dos-fíos-answer-e-answers)) e o explorador, sen mostrar as ocultas. `took` é o tempo da última lectura que tomou o explorador, e `top`, a primeira entrada que se ve.
3. **A primeira petición**: `open`, co cartafol, e `answers.read`, que o le no seu fío, antes de entrar na pantalla alternativa: se non se pode crear o fío, o erro sae na consola de sempre.
4. **A pantalla alternativa**, coma un programa de pantalla enteira, e sen cursor, coma di o comentario: `ESC [ ? 1049 h` e `ESC [ ? 25 l` ([Tecnoloxías › As secuencias de control](../tecnoloxias.md#35-as-secuencias-de-control)).
5. **O bucle**, nunha *closure* que se chama no momento (`(|| …)()`): un erro dentro dela, cun `?`, sae da *closure*, e non de `run`, que aínda volta á pantalla de antes. En cada volta:
   - mide a consola, que pode cambiar de tamaño: as filas das entradas son o alto menos tres, as dúas de enriba e a das teclas, e polo menos unha; e unha páxina, esas filas menos unha, e polo menos unha;
   - move `top` para que se vexa a seleccionada, sen filas baleiras ao final mentres haxa entradas enriba ([`scrolled`](#que-filas-se-ven-scrolled)), e debuxa ([`draw`](#o-debuxo-draw-line-e-write_cell));
   - agarda unha tecla, unha resposta ou un cambio de tamaño da consola ([`Console::next`](#a-espera-consolenext)). Cunha resposta, `answers.take` dálle ao explorador as que chegaron. Cun cambio de tamaño, nada máis: a volta seguinte mide a consola outra vez, e debuxa co tamaño novo. Cunha tecla, fai o seu, e se a tecla pide un cartafol, `answers.read` léo.
6. **Ao final**, cun erro ou sen el: `ESC [ ? 25 h` e `ESC [ ? 1049 l` devolven o cursor e a pantalla de antes, coa liña de comandos coma estaba; e `answers.finish` cancela as lecturas que non remataron, e agarda polos seus fíos como moito `FINISH` entre todos: se algún non remata, avísao na saída de erros. Despois, o resultado do bucle.

- **As teclas** van polo seu código de tecla virtual. Ctrl+H e Ctrl+C miran tamén se Ctrl estaba abaixo (`control`); as outras, non: Ctrl+↓ move coma ↓.
- **`request`**: a petición dunha tecla, ou `None` se a tecla non pide ningún cartafol. As que moven a selección ou mostran as ocultas cambian o explorador, e o cambio vese no debuxo seguinte.

### As respostas dos fíos: `Answer` e `Answers`

```rust
/// An answer of a thread that reads a folder, with the time from the request
/// to the sorted listing.
type Answer = (Ticket, Result<Listing, meiga_win::Error>, Duration);

/// The answers of the threads that read the folders.
struct Answers {
    sender: Sender<Answer>,
    receiver: Receiver<Answer>,
    /// Set when an answer comes, to wake the example up.
    event: Arc<OwnedHandle>,
    /// The reading of the last request, and the ones before it, cancelled,
    /// until their threads end.
    readings: Readings,
}

impl Answers {
    fn new() -> io::Result<Self> {
        // SAFETY: an event that resets itself, not set, without a name.
        let event = unsafe { CreateEventW(ptr::null(), FALSE, FALSE, ptr::null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        let (sender, receiver) = mpsc::channel();
        Ok(Self {
            sender,
            receiver,
            // SAFETY: CreateEventW has just made it, and nothing else owns
            // it.
            event: Arc::new(unsafe { OwnedHandle::from_raw_handle(event) }),
            readings: Readings::default(),
        })
    }

    fn event(&self) -> HANDLE {
        self.event.as_raw_handle()
    }

    /// Reads the folder of `request` on a thread of its own, and cancels the
    /// reading before it.
    fn read(&mut self, request: Request) -> Result<(), meiga_win::Error> {
        let sender = self.sender.clone();
        let event = Arc::clone(&self.event);
        let asked = Instant::now();
        let reading = folders::spawn(request, move |ticket, answer| {
            let _ = sender.send((ticket, answer, asked.elapsed()));
            // SAFETY: the event stays open while the Arc holds it.
            unsafe { SetEvent(event.as_raw_handle()) };
        })?;
        self.readings.push(reading);
        Ok(())
    }

    /// Gives the explorer the answers that came: only the one that it
    /// waits for counts.
    fn take(&self, explorer: &mut Explorer, took: &mut Option<Duration>) {
        for (ticket, answer, time) in self.receiver.try_iter() {
            if explorer.listed(ticket, answer.map_err(|error| error.to_string())) {
                *took = Some(time);
            }
        }
    }

    /// Cancels the readings that are not over, and waits a while for all
    /// their threads. Returns whether they ended.
    fn finish(&mut self) -> bool {
        mem::take(&mut self.readings).finish(FINISH)
    }
}
```

- **`Answer`**: o que envía o fío dunha lectura, coma di o seu comentario: o *ticket*, a listaxe ou o erro, e o tempo desde a petición ata a listaxe ordenada.
- **`Answers`**: as respostas dos fíos, coma din os comentarios: os dous extremos dunha canle (`mpsc::channel`), un evento de Windows, que esperta o exemplo cando chega unha, e as lecturas, a da última petición e as anteriores, canceladas, ata que rematan os seus fíos ([`Readings`](#as-lecturas-dun-explorador-readings)).
- **`new`** crea o evento, coma di o `// SAFETY:`: que se repón só, sen activar e sen nome. Co primeiro `FALSE`, o evento é automático: despois de espertar unha espera, deixa de estar activado. Vai nun `OwnedHandle`, que o pecha, dentro dun `Arc`, porque os fíos o comparten.
- **`event`** dá o seu *handle*, para a espera.
- **`read`** le o cartafol dunha petición no seu fío ([`folders::spawn`](#o-fío-reading-spawn-e-spawn_with)), e cancela a lectura de antes, coma di o seu comentario. O `done` do fío envía pola canle o *ticket*, a resposta e o tempo desde `asked`, xusto antes de `spawn`; e activa o evento, que esperta o fío principal, coma di o `// SAFETY:`: o `Arc` mantén aberto o evento. Se a canle xa non ten receptor, porque o exemplo rematou, `let _ =` ignora o erro do envío. A lectura nova vai a `readings`, que cancela a anterior e gárdaa ata que remata o seu fío ([`push`](#as-lecturas-dun-explorador-readings)).
- **`take`** dálle ao explorador as respostas que chegaron, sen agardar (`try_iter`): só a que agarda conta, coma di o comentario. O erro vai coma texto, o do seu `Display`. Se o explorador toma a resposta, o seu tempo pasa a `took`.
- **`finish`** cancela as lecturas que non remataron e agarda por todos os seus fíos como moito `FINISH`, coma di o comentario ([`Readings::finish`](#as-lecturas-dun-explorador-readings)); sen ningunha, `true`. `Readings::finish` recibe as `Readings`, e `finish` só ten `&mut self`: `mem::take` sácaas de `Answers`, e deixa no seu sitio unhas baleiras (`Default`).
- Desde `129edac`, `Answers` garda as `Readings`. Ata entón, gardaba só a lectura da última petición, nun `Option<Reading>`: a anterior, ao soltala, cancelábase, pero ninguén agardaba polo seu fío, e ao final aínda podía agardar por un cartafol de rede, ou ordenar un enorme, e o fin do proceso podía detela no medio do montón ([ADR 0036](../adr/0036-o-estado-de-cada-tab.md), decisión 9); atopouno a documentación do código.

- **Un evento, e non só a canle**: o fío principal agarda á vez as teclas da consola e as respostas, nunha soa espera de Windows, e unha canle de Rust non é un obxecto de Windows. Un `SetEvent` esperta a espera unha vez, e `take` colle todas as respostas que haxa: non se perde ningunha.

### Que filas se ven: `scrolled`

```rust
/// The first row of the entries to show: the one that shows the selection,
/// without empty rows at the end while there are entries above.
fn scrolled(top: usize, selected: Option<usize>, rows: usize, entries: usize) -> usize {
    let Some(selected) = selected else {
        return 0;
    };
    let top = top.min(entries.saturating_sub(rows));
    if selected < top {
        selected
    } else if selected >= top + rows {
        selected + 1 - rows
    } else {
        top
    }
}
```

**`scrolled`** dá a primeira entrada que se ve, a que deixa ver a seleccionada, sen filas baleiras ao final mentres haxa entradas enriba, coma di o comentario. Primeiro, `top` non pasa da que deixa a última entrada na última fila, `entries - rows`, nin da primeira se caben todas (`saturating_sub`): así, cando a lista encolle, ao agochar as ocultas ou ao ler outra vez o cartafol, ou cando a consola medra, as entradas de enriba baixan ata encher as filas. Despois, se a seleccionada está enriba das que se ven, ela; se está debaixo, a que a deixa na última fila; e se se ve, `top`. Sen seleccionada, a primeira.

- Desde `8564f40`, recibe cantas entradas hai (`entries`). Ata entón, `top` non se achegaba ao final cando a lista encollía: se a seleccionada quedaba enriba de `top`, pasaba a ser a primeira fila, e debaixo dela podían quedar filas baleiras, aínda que houbese entradas enriba; atopouno a documentación do código.

### O nome de This PC: `place`

```rust
/// How the example names `folder`, a path of the explorer: This PC, which
/// lists the drives, by that name.
fn place(folder: &str) -> &str {
    if folder == THIS_PC { "This PC" } else { folder }
}
```

Desde a 5.2, **`place`** dá o nome co que o exemplo mostra un cartafol, unha ruta do explorador, coma di o seu comentario: This PC, cuxa ruta é a baleira ([`THIS_PC`](meiga-core.md#this-pc-this_pc)), co nome `This PC`; e calquera outro, coa súa ruta. Úsana a primeira liña e a segunda mentres le ([`draw`](#o-debuxo-draw-line-e-write_cell)): sen el, This PC mostraríase cunha primeira liña baleira, e con `Reading …` mentres le.

### O debuxo: `draw`, `line` e `write_cell`

```rust
fn draw(
    out: &mut impl Write,
    explorer: &Explorer,
    took: Option<Duration>,
    top: usize,
    width: usize,
    rows: usize,
) -> io::Result<()> {
    let mut cells = Vec::new();
    write!(out, "\x1b[H\x1b[1m")?;
    line(out, explorer.target().map_or("", place), width, &mut cells)?;
    write!(out, "\x1b[0m")?;
    let second = if let Some(reading) = explorer.reading() {
        format!("Reading {}…", place(&reading.folder))
    } else if let Some(failure) = explorer.failure() {
        format!("It could not be read: {failure}")
    } else {
        let all = explorer.listing().map_or(0, Listing::len);
        let hidden = explorer.listing().map_or(0, |listing| {
            listing.iter().filter(|entry| entry.kind.hidden).count()
        });
        let entries = if all == 1 { "entry" } else { "entries" };
        let shown = if explorer.show_hidden() {
            "shown"
        } else {
            "not shown"
        };
        let took = took.map_or_else(String::new, |took| {
            format!(", read and sorted in {:.2} ms", took.as_secs_f64() * 1000.0)
        });
        format!("{all} {entries} ({hidden} hidden, {shown}){took}")
    };
    line(out, &second, width, &mut cells)?;
    for row in 0..rows {
        let index = top + row;
        match explorer.get(index) {
            Some(entry) => {
                let mut name = entry.name.to_owned();
                // The roots of the drives of This PC already end with it.
                if entry.kind.folder && !name.ends_with('\\') {
                    name.push('\\');
                }
                if entry.kind.link {
                    name.push_str(" ->");
                }
                let selected = explorer.selected() == Some(index);
                let style = match (selected, entry.kind.hidden) {
                    (true, _) => "\x1b[7m",
                    (false, true) => "\x1b[2m",
                    (false, false) => "",
                };
                write!(out, "{style}")?;
                line(out, &format!(" {name}"), width, &mut cells)?;
                write!(out, "\x1b[0m")?;
            }
            None => line(out, "", width, &mut cells)?,
        }
    }
    write!(out, "\x1b[2m")?;
    // 78 columns, which fit in the 80 of a console: the header of the
    // example says what each key does.
    let keys = "↑↓ PgUp PgDn Home End  →/Enter: open  ←/Backspace: up  Ctrl+H: hidden  F5  Esc";
    text::fit(keys, width.saturating_sub(1), &mut cells);
    for cell in &cells {
        write_cell(out, *cell)?;
    }
    write!(out, "\x1b[0m\x1b[K\x1b[J")?;
    out.flush()
}

/// Writes `text`, cut to fit in `width` columns, and clears the rest of the
/// line.
fn line(
    out: &mut impl Write,
    text: &str,
    width: usize,
    cells: &mut Vec<CellChar>,
) -> io::Result<()> {
    // The last column stays empty: the console goes to the next line if the
    // text reaches it.
    text::fit(text, width.saturating_sub(1), cells);
    for cell in cells.iter() {
        write_cell(out, *cell)?;
    }
    write!(out, "\x1b[K\r\n")
}

fn write_cell(out: &mut impl Write, cell: CellChar) -> io::Result<()> {
    match cell {
        CellChar::Blank => write!(out, " "),
        CellChar::Narrow(c) | CellChar::WideLeft(c) => write!(out, "{c}"),
        CellChar::WideRight(_) => Ok(()),
    }
}
```

**`draw`** debuxa toda a pantalla, desde arriba:

1. **`ESC [ H`** leva o cursor ao principio da pantalla, e **`ESC [ 1 m`** pon a negra: a primeira liña é o cartafol ao que vai o explorador ([`target`](meiga-core.md#o-que-mostra-para-quen-o-debuxa)), desde a 5.2 co nome que lle dá [`place`](#o-nome-de-this-pc-place), e `ESC [ 0 m` quita a negra.
2. **A segunda liña**: mentres le, `Reading` e o cartafol, tamén co nome de `place`; se non puido ler o que mostra, `It could not be read:` e o erro; e se non, as entradas da listaxe, tamén as ocultas, en singular ou en plural, as ocultas, se se mostran, e o tempo da última lectura, en milisegundos, con dous decimais.
3. **As entradas**, unha por fila, desde `top`, despois dun espazo: o nome, con `\` se é un cartafol, e con ` ->` se é unha ligazón. Desde a 5.2, un cartafol cuxo nome xa remata en `\` non leva outro: as raíces das unidades de This PC, coma `C:\`, coma di o comentario. A seleccionada vai en vídeo inverso (`ESC [ 7 m`), tamén se é oculta, e as outras ocultas, apagadas (`ESC [ 2 m`); despois, `ESC [ 0 m`. As filas sen entrada quedan baleiras.
4. **A liña das teclas**, apagada, sen salto de liña ao final: é a última da pantalla. Coma di o comentario, ocupa 78 columnas, que caben nas 80 dunha consola, e o comentario do módulo di o que fai cada tecla. Despois, `ESC [ K` e `ESC [ J` borran o que quede á súa dereita e debaixo.
5. **`flush`**: a saída estándar garda o que se escribe ata cada salto de liña, e a última liña non o leva.

- **`line`** escribe un texto, cortado ás columnas da consola, e borra o resto da liña (`ESC [ K`), coma di o seu comentario. A última columna queda baleira, coma di o outro: a consola pasa á liña seguinte se o texto chega a ela. Corta o texto con [`text::fit`](meiga-core.md#cratesmeiga-coresrctextrs), cun `…` na última cela se non cabe, coma os títulos das tabs; e reutiliza o vector das celas, `cells`, en todas as liñas.
- **`write_cell`** escribe o que mostra unha cela: un espazo nunha baleira, o carácter nunha estreita ou na metade esquerda dunha ancha, e nada na metade dereita, coma o [`push_cell`](#o-campo-na-consola-draw-e-push_cell) do `field`.
- **Todo en cada debuxo**: o exemplo non mira o que cambiou, nin o que devolven os métodos do explorador, que din se cambiou a selección. Desde `8564f40`, un cambio de tamaño da consola tamén o esperta ([`Console::next`](#a-espera-consolenext)), e debuxa outra vez co tamaño novo; ata entón, víase no debuxo seguinte, coa seguinte tecla ou resposta; atopouno a documentación do código.

### A consola: `Input` e `Console`

```rust
/// What woke the example up.
enum Input {
    /// An answer of a thread that reads a folder.
    Answers,
    /// A key that went down, and whether Ctrl was down.
    Key { key: u16, control: bool },
    /// The console changed its size.
    Resized,
}

/// The console of the example, with its keys as events, and its modes as
/// they were when it ends.
struct Console {
    input: HANDLE,
    output: HANDLE,
    modes: Option<(CONSOLE_MODE, CONSOLE_MODE)>,
}
```

- **`Input`**: o que espertou o exemplo, coma di o seu comentario: as respostas dos fíos, unha tecla que baixou, co seu código e se Ctrl estaba abaixo, ou, desde `8564f40`, un cambio de tamaño da consola.
- **`Console`**: a consola do exemplo, coas súas teclas coma eventos, e os seus modos de antes, para o final, coma di o seu comentario: coma a do [`field`](#a-consola-console-open-e-width).

```rust
fn open() -> io::Result<Self> {
    // SAFETY: GetStdHandle has no preconditions.
    let (input, output) = unsafe {
        (
            GetStdHandle(STD_INPUT_HANDLE),
            GetStdHandle(STD_OUTPUT_HANDLE),
        )
    };
    let mut console = Self {
        input,
        output,
        modes: None,
    };
    let (mut input_mode, mut output_mode) = (0, 0);
    // SAFETY: GetConsoleMode fails for a handle that is not of a
    // console, and the modes are valid to write.
    let console_handles = unsafe {
        GetConsoleMode(input, &mut input_mode) != 0
            && GetConsoleMode(output, &mut output_mode) != 0
    };
    if !console_handles {
        return Err(io::Error::other(
            "The example needs a console: run it in one, without redirecting its input or its \
             output.",
        ));
    }
    console.modes = Some((input_mode, output_mode));
    // The keys one by one, as events, and the changes of size.
    let keys = (input_mode
        & !(ENABLE_PROCESSED_INPUT
            | ENABLE_LINE_INPUT
            | ENABLE_ECHO_INPUT
            | ENABLE_VIRTUAL_TERMINAL_INPUT))
        | ENABLE_WINDOW_INPUT;
    // SAFETY: both handles are of the console, as GetConsoleMode said.
    let set = unsafe {
        SetConsoleMode(input, keys) != 0
            && SetConsoleMode(output, output_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    };
    if !set {
        return Err(io::Error::last_os_error());
    }
    Ok(console)
}

/// The columns and the rows of the window of the console, or 80 by 25
/// if it does not say.
fn size(&self) -> (usize, usize) {
    let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
    // SAFETY: the handle is the output of the console, and `info` is
    // valid to write.
    if unsafe { GetConsoleScreenBufferInfo(self.output, &mut info) } == 0 {
        return (80, 25);
    }
    let window = info.srWindow;
    let columns = i32::from(window.Right) - i32::from(window.Left) + 1;
    let rows = i32::from(window.Bottom) - i32::from(window.Top) + 1;
    (
        usize::try_from(columns).unwrap_or(80),
        usize::try_from(rows).unwrap_or(25),
    )
}
```

- **`open`** é a do `field`: abre a entrada e a saída da consola, garda os seus modos, quítalle á entrada `ENABLE_PROCESSED_INPUT`, `ENABLE_LINE_INPUT`, `ENABLE_ECHO_INPUT` e `ENABLE_VIRTUAL_TERMINAL_INPUT`, e ponlle á saída `ENABLE_VIRTUAL_TERMINAL_PROCESSING` ([os modos](#a-consola-console-open-e-width)). Sen `ENABLE_PROCESSED_INPUT`, Ctrl+C chega coma unha tecla. Desde `8564f40`, ponlle tamén á entrada `ENABLE_WINDOW_INPUT`, para os cambios de tamaño, coma di o comentario: con el, a consola pon un evento na entrada cando cambia o tamaño do seu búfer (`WINDOW_BUFFER_SIZE_EVENT`).
- **`size`** dá as columnas e as filas da xanela da consola, ou 80 por 25 se non o di, coma di o seu comentario: coma o `width` do `field`, tamén co alto. Os dous bordos cóntanse, de aí os `+ 1`.

### A espera: `Console::next`

```rust
/// The next key that goes down, the next answer, or the next change of
/// size, whichever comes first.
fn next(&self, answers: HANDLE) -> io::Result<Input> {
    let handles = [self.input, answers];
    loop {
        // SAFETY: both handles stay open while the example runs.
        let woken = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), FALSE, INFINITE) };
        if woken == WAIT_OBJECT_0 + 1 {
            return Ok(Input::Answers);
        }
        if woken != WAIT_OBJECT_0 {
            return Err(io::Error::last_os_error());
        }
        let mut record = INPUT_RECORD::default();
        let mut read = 0;
        // SAFETY: the record has room for one event, and `read` is valid
        // to write.
        if unsafe { ReadConsoleInputW(self.input, &mut record, 1, &mut read) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if read == 1 && u32::from(record.EventType) == WINDOW_BUFFER_SIZE_EVENT {
            return Ok(Input::Resized);
        }
        if read == 1 && u32::from(record.EventType) == KEY_EVENT {
            // SAFETY: the record is of a key, so its union holds a
            // KEY_EVENT_RECORD.
            let key = unsafe { record.Event.KeyEvent };
            if key.bKeyDown != 0 {
                return Ok(Input::Key {
                    key: key.wVirtualKeyCode,
                    control: key.dwControlKeyState & (LEFT_CTRL_PRESSED | RIGHT_CTRL_PRESSED)
                        != 0,
                });
            }
        }
    }
}
```

**`next`** agarda a seguinte tecla que baixa, a seguinte resposta, ou o seguinte cambio de tamaño, o que chegue antes, coma di o seu comentario:

- **Dúas cousas á vez.** [`WaitForMultipleObjects`](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects) agarda polos dous *handles*, a entrada da consola, activada mentres ten eventos sen ler, e o evento das respostas, sen límite de tempo (`INFINITE`); `FALSE` di que chega cun deles. Devolve `WAIT_OBJECT_0` máis a posición do que espertou: 0, a consola, e 1, as respostas; se están os dous, o primeiro. Mentres tanto, o fío dorme. Ao contrario ca o `field`, non trata as mensaxes dunha xanela, porque non usa o portapapeis.
- **Un evento da consola**: `ReadConsoleInputW` le un, coma no `field`. Un cambio de tamaño (`WINDOW_BUFFER_SIZE_EVENT`) dá `Resized`, desde `8564f40`; e unha tecla que baixa (`bKeyDown`), o seu código de tecla virtual e se algún dos dous Ctrl está abaixo (`LEFT_CTRL_PRESSED` ou `RIGHT_CTRL_PRESSED`). Os outros, as teclas que soben, o rato ou o foco, saltan.
- **Os erros** da espera ou da lectura rematan o exemplo.

### A consola ao final: `Drop`

```rust
impl Drop for Console {
    fn drop(&mut self) {
        if let Some((input, output)) = self.modes {
            // SAFETY: both handles are of the console, as GetConsoleMode
            // said when it gave these modes.
            unsafe {
                SetConsoleMode(self.input, input);
                SetConsoleMode(self.output, output);
            }
        }
    }
}
```

Coma no `field` ([os modos de antes](#os-modos-de-antes-drop)): ao destruírse o `Console`, ao final de `run`, tamén cun erro, a consola volta ter os modos que tiña. Para entón, `run` xa saíu da pantalla alternativa.

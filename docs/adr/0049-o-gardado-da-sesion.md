# ADR 0049 · O gardado da sesión

- **Estado:** Aceptado; concretado polos [ADR 0050](0050-a-restauracion-preguiceira.md) e [ADR 0051](0051-a-recuperacion-ante-erros.md)
- **Data:** 2026-12-13
- **Relacionados:** [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0008](0008-temporizador-dos-fotogramas.md), [ADR 0018](0018-o-modelo-das-tabs.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0024](0024-o-fin-do-programa-e-o-reinicio.md), [ADR 0026](0026-o-peche-das-sesions-ao-sair.md), [ADR 0031](0031-o-nome-das-tabs.md), [ADR 0036](0036-o-estado-de-cada-tab.md), [ADR 0042](0042-as-rutas-de-wsl.md), [ADR 0044](0044-o-modelo-dos-grupos.md), [ADR 0045](0045-a-visualizacion-dos-grupos.md)

## Contexto

- **O que pide o plan.** A 7.1 abre a fase 7, restaurar a sesión: gardar o estado sen custo apreciábel, nun `session.toml` v1 coa xanela, a orde das tabs, o perfil, o nome, o cartafol, os grupos e a tab activa; cunha escritura atómica, un *debounce* de 2 s e ao saír; e con probas de ida e volta. Feito cando gardar e ler o arquivo dá exactamente o mesmo estado. Restaurar é a 7.2, e o arquivo estragado, a versión e as migracións, a 7.3.
- **O que sabe meiga de cada tab.** O que corre: un perfil ou o programa da liña de ordes de meiga ([ADR 0022](0022-os-perfis-e-a-configuracion.md)); o nome que lle deu o usuario ([ADR 0031](0031-o-nome-das-tabs.md)), que ata agora se perdía ao pechar meiga; e o último cartafol que deu a súa shell ([ADR 0036](0036-o-estado-de-cada-tab.md)), tamén de Linux, coa súa distribución de WSL ([ADR 0042](0042-as-rutas-de-wsl.md)). Os grupos teñen nome, cor e se están pregados ([ADR 0044](0044-o-modelo-dos-grupos.md), [ADR 0045](0045-a-visualizacion-dos-grupos.md)). meiga le `%APPDATA%\meiga\config.toml` co crate `toml`, e escribe os scripts da integración en `%LOCALAPPDATA%\meiga`. O fío da xanela non pode agardar polo disco ([ADR 0005](0005-fios-e-fotogramas.md)), e no repouso ningún fío de meiga esperta.
- **O fin da sesión de Windows.** meiga non trataba `WM_QUERYENDSESSION` nin `WM_ENDSESSION`: ao pechar a sesión, ou ao apagar, `DefWindowProcW` respondía por ela, e o proceso remataba sen pasar polo peche da xanela. Windows pide responder axiña a `WM_QUERYENDSESSION`, mirar o `wParam` de `WM_ENDSESSION` (`TRUE`, a sesión remata; `FALSE`, cancelouse), e gardar sen preguntar, mellor a miúdo e antes.
- **O Windows Terminal** (v1.25.3131.0) garda o seu estado en `state.json`, un segundo despois do último cambio, e as disposicións das xanelas cada cinco minutos e ao saír; escribe un `.tmp` ao lado e renoméao no seu sitio, sen `FlushFileBuffers`. Pechar a última xanela garda as súas tabs; pechar as tabs unha a unha ata a última non deixa nada que restaurar. O seu `WM_ENDSESSION` remata sen mirar o `wParam`.
- **Chrome** (Chromium 159.0.8154.59) apunta cada cambio coma unha orde, e garda 2,5 s despois da primeira que agarda: as seguintes non adían ese prazo. Pechar a última xanela garda as súas tabs; pechar a súa última tab, non.
- **Firefox** 161 garda como moito cada 15 s, nun arquivo temporal que renomea no seu sitio, sen levalo ao disco.
- **Windows e Rust.** Renomear un arquivo enriba doutro (`MoveFileExW` con `MOVEFILE_REPLACE_EXISTING`) non garante que o contido novo chegase ao disco, e a súa documentación non di que sexa atómico: `FlushFileBuffers` leva o contido ao disco. En Rust 1.100.1, `fs::rename` é `MoveFileExW(MOVEFILE_REPLACE_EXISTING)` e, se Windows nega o acceso, `SetFileInformationByHandle` con `FileRenameInfoEx` e a semántica POSIX; e `File::sync_all` é `FlushFileBuffers`.

## Decisión

1. **O programa de cada tab** (decidido contigo): o nome do seu perfil e, nas tabs sen perfil (o programa da liña de ordes de meiga), a súa orde, coma a deu o usuario. Ao restaurar, se o perfil cambiou en `config.toml`, a tab correrá o de entón.
2. **O título do programa non se garda** (decidido contigo): a tab restaurada mostrará o seu nome, ou o do seu cartafol, ata que o seu programa dea un título.
3. **A xanela** (decidido contigo): o seu rectángulo sen maximizar, coma o dá Windows (`GetWindowPlacement`, en coordenadas da área de traballo, as que toma `SetWindowPlacement`), e se está maximizada; minimizada, coma estaba antes: maximizada, se se minimizou maximizada. Iso dio a marca `WPF_RESTORETOMAXIMIZED`, que Windows dá aínda que Microsoft escribe que o `flags` que dá `GetWindowPlacement` «is always zero»; o paso 6 de `check-session.ps1` compróbao (decidido contigo, no sexto formulario).
4. **O arquivo** (decidido contigo): `%LOCALAPPDATA%\meiga\session.toml`, coma este exemplo:

   ```toml
   version = 1

   [window]
   x = 104
   y = 64
   width = 1280
   height = 800
   maximized = false
   active = 2

   [[group]]
   name = "web"
   color = "blue"
   collapsed = false

   [[tab]]
   profile = "PowerShell"
   folder = 'C:\Users\ana\src\meiga'

   [[tab]]
   profile = "PowerShell"
   name = "build"
   folder = 'C:\Users\ana\src\web'
   group = 1

   [[tab]]
   profile = "Ubuntu"
   folder = "/home/ana/web"
   distribution = "Ubuntu"
   group = 1

   [[tab]]
   command = "vim notas.txt"
   ```

   As tabs van na orde da barra, e os grupos, na orde das súas primeiras tabs, cada un con tabs; a tab activa e o grupo de cada tab cóntanse desde 1. O cartafol é o último que deu a shell, ou, sen el, onde se pediu que empezase a tab (unha copia, ou unha tab do explorador), ou ningún: un de Windows baleiro, ou que empeza por `/`, que o arquivo tomaría por un de Linux, é ningún, e tamén un de Linux que non empeza por `/`. Ao lelo, compróbase todo: un arquivo con algo mal non vale enteiro, e o problema di a súa liña e a súa columna.
5. **Cando se garda** (decidido contigo): 2 s despois do primeiro cambio sen gardar, coma Chrome; os cambios de despois van no mesmo gardado, e un texto igual ao último non se escribe. Así, os cambios seguidos, coma unha xanela que se move sen parar, non adían o gardado, e escríbese como moito unha vez cada 2 s. meiga non apunta os cambios onde ocorren (decidido contigo, no segundo formulario): calquera evento da xanela, menos o temporizador dos fotogramas ([ADR 0008](0008-temporizador-dos-fotogramas.md)), arma o prazo se non o está, e ao chegar, a xanela fai o texto e compárao co último. Sen eventos, nada esperta. O evento que arma o prazo non pide un fotograma: só adianta o temporizador dos fotogramas a ese momento, coma o pestanexo do cursor, e o fotograma do propio evento chega de seguido, coma despois de calquera pausa (decidido contigo, no sexto formulario). Ao documentar o código atopouse que, cun fotograma baleiro, que contaba para o ritmo, o do evento agardaba ata un intervalo.
6. **Como se escribe** (decidido contigo): nun fío propio, `meiga session`, que nace co primeiro gardado e agarda os textos bloqueado, sen espertar; dos que chegan mentres escribe, escribe só o último. Escribe `session.toml.<proceso>.tmp` ao lado, lévao ao disco (`FlushFileBuffers`) e pono no sitio de `session.toml` (`fs::rename`): quen le o arquivo atopa sempre o vello ou o novo, enteiro, e o novo xa está no disco cando ocupa o sitio do vello, cousa que un renomeado só non fai. Ao saír, meiga agarda por el, coma polas sesións ([ADR 0026](0026-o-peche-das-sesions-ao-sair.md)).
7. **Ao pechar, coma o Windows Terminal e Chrome** (decidido contigo): pechar a xanela garda todas as súas tabs; pechar a última tab, ou que remate o seu programa ([ADR 0024](0024-o-fin-do-programa-e-o-reinicio.md)), garda só a xanela, sen tabs. Despois, xa non garda nada: os programas das tabs poden rematar mentres, e pechalas.
8. **O fin da sesión de Windows** (decidido contigo, no segundo formulario): `WM_QUERYENDSESSION` toma o estado nese momento, con todas as tabs, dállo ao fío e deixa de gardar, porque os programas das tabs, de consola, poden rematar antes de `WM_ENDSESSION`; a xanela responde sempre 1, para non parar o fin da sesión. `WM_ENDSESSION`, se a sesión remata, agarda a que o fío o escriba, porque Windows pode rematar meiga en calquera momento despois; se se cancelou, volta gardar coma sempre, 2 s despois. Se a pregunta chega cunha caixa de mensaxe de meiga aberta, a xanela non a recibe, e queda o último gardado dos 2 s.
9. **Se non pode escribir** (decidido contigo, no segundo formulario): nada que se vexa; o arquivo vello queda enteiro, o temporal bórrase, e tenta outra vez co seguinte cambio.
10. **Varias xanelas de meiga** (decidido contigo): cada unha garda a súa no mesmo `session.toml`, e queda a última que garda; o temporal leva o número do proceso, para que non se pisen.
11. **Os cartafoles das tabs ocultas, tamén coa xanela minimizada** (decidido contigo, no cuarto formulario): antes de facer o texto, no gardado dos 2 s e no último, a xanela colle o cartafol da tab activa, co seu título, coma un fotograma, e só os cartafoles das ocultas, cuxos títulos seguen agardando polo seguinte fotograma. Coa xanela minimizada, os fotogramas non os collen, e así unha tab oculta que cambia o título sen parar segue espertando a xanela minimizada unha soa vez. `check-session.ps1` atopou que, sen isto, o cartafol que dá unha tab oculta coa xanela minimizada non chegaba ao arquivo. E colle tamén o cartafol dunha oculta cuxo aviso a xanela aínda non tomou: `WM_QUERYENDSESSION` é unha mensaxe que Windows envía, e chega antes ca as que agardan na cola; atopouse ao documentar o código.
12. **O TOML, escrito por meiga** (decidido contigo): sen dependencias novas. Cada texto vai entre comiñas dobres se non precisa escape, coma un nome; entre simples se non ten comiñas simples nin caracteres de control, coma unha ruta de Windows, sen barras dobradas; e se non, entre dobres, cos seus escapes. Lese co `toml` que meiga xa usa para `config.toml`. Probas de ida e volta, tamén ao chou.
13. **As comprobacións e as medidas con xanela** (decidido contigo, no primeiro e no terceiro formulario): os 21 scripts que lle daban a meiga un `APPDATA` propio, pero non un `LOCALAPPDATA`, 19 comprobacións con xanela, `measure-startup.ps1` e `run-scenario.ps1`, danlle tamén un, para que ningún toque o `session.toml` de verdade; `measure-startup.ps1` usa o mesmo en todos os arranques, e `check-explorer.ps1` e `check-profiles.ps1` calculan co seu o que esperan de meiga.
14. **O resto** (decidido contigo): o estado gardado, o seu texto, a súa lectura e o reloxo dos 2 s, en `meiga-core`; a posición da xanela e as mensaxes do fin da sesión, en `meiga-win`; o que recolle as tabs, o fío e o prazo, en `meiga`. `check-session.ps1`, a comprobación con xanela número 22, tamén na CI. O custo no fío da xanela, con 1 tab e con 30, nun banco que a CI corre sen xulgar o tempo, coma o do escáner (decidido contigo, no quinto formulario); e o repouso. Fóra: restaurar (7.2); o arquivo estragado, a versión e as migracións (7.3); e unha opción para non gardar nin restaurar (coa 7.2).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Gardar sempre a orde de cada tab, tamén co nome do perfil; ou só a orde | Decidido contigo: un perfil que cambia en `config.toml` vale tamén para as tabs restauradas. |
| Gardar o título do programa, para mostralo ao restaurar | Decidido contigo: é do programa, que aínda non corre. |
| Gardar só o tamaño da xanela, ou nada dela | Decidido contigo: coma no Windows Terminal e en Chrome, a xanela volta onde estaba. |
| Levar en `meiga-win` a conta da xanela maximizada cos `WM_SIZE`, que si están documentados | Decidido contigo, no sexto formulario: `WPF_RESTORETOMAXIMIZED` vale, e o paso 6 de `check-session.ps1` avisa se Windows deixa de dala. |
| Marcar a tab activa na súa `[[tab]]` | Decidido contigo: en `[window]`, nunca pode haber dúas. |
| O *debounce* puro, 2 s despois do último cambio, tamén cun máximo de 10 s | Decidido contigo: os cambios seguidos adían o gardado; coma Chrome, 2 s despois do primeiro. |
| Que o evento que arma o prazo pida un fotograma, ou un temporizador propio para o gardado | Decidido contigo, no sexto formulario: o fotograma contaba para o ritmo, e o do evento agardaba ata un intervalo; e o temporizador propio é máis código, cando o pestanexo do cursor xa usa o dos fotogramas. |
| Que avisen só os sitios que cambian o estado | Decidido contigo, no segundo formulario: cada sitio novo que o cambiase tería que lembralo. |
| Escribir sen `FlushFileBuffers`, coma o Windows Terminal | Decidido contigo: despois dun corte da luz, o arquivo podería quedar baleiro. |
| Escribir no fío da xanela | Decidido contigo: o disco faría agardar a xanela. |
| Gardar sempre o último estado, tamén despois de pechar a última tab; ou non gardar ao pechar | Decidido contigo: coma o Windows Terminal e Chrome. |
| Gardar só en `WM_ENDSESSION` | Decidido contigo, no segundo formulario: os programas das tabs poden rematar antes, e pechalas. |
| Gardar en `WM_ENDSESSION`, se `WM_QUERYENDSESSION` non chegou á xanela | Decidido contigo, no sexto formulario: para entón, os programas de consola das tabs poden ter pechado as súas tabs, que ese gardado perdería; o dos 2 s aínda as ten. |
| Unha mensaxe a primeira vez que non pode escribir | Decidido contigo, no segundo formulario: o arquivo vello segue valendo, e o seguinte cambio tenta outra vez. |
| Que só garde a primeira xanela, cun mutex; ou un arquivo por xanela | Decidido contigo: ao pechar as xanelas unha a unha, queda a última que se pecha, coma no Windows Terminal e en Chrome. |
| Coller tamén os títulos das tabs ocultas coa xanela minimizada | Decidido contigo, no cuarto formulario: unha tab oculta que cambia o título sen parar espertaría a xanela minimizada cada 2 s. |
| Deixar os cartafoles das tabs ocultas da xanela minimizada para cando se restaure | Decidido contigo, no cuarto formulario: o último gardado, ao pechar ou co fin da sesión de Windows, perdíaos. |
| `toml_writer`, ou as *features* `display` e `serde` do `toml` | Decidido contigo: dependencias novas para un arquivo pequeno e fixo. |
| Unha opción `--session <arquivo>` para as comprobacións | Decidido contigo: un `LOCALAPPDATA` propio abonda, sen nada novo no programa. |
| Unha porta no banco do gardado, de 1 ms con 30 tabs; ou o banco só en local | Decidido contigo, no quinto formulario: ningún formulario fixou un orzamento, e o custo é unha parte moi pequena dun fotograma. |

## Consecuencias

**Positivas:**

- meiga garda a súa sesión sen que se note: no fío da xanela, facer o texto e comparalo custa unha parte moi pequena dun fotograma, como moito unha vez cada 2 s, e só despois dun evento; o disco, no seu fío. No repouso, ningún fío de meiga esperta.
- Quen le o arquivo atopa sempre un enteiro, o vello ou o novo, e o novo xa está no disco cando ocupa o sitio do vello; e un ser humano pode lelo.
- O nome das tabs, que se perdía ao pechar meiga, queda no arquivo.
- O fin da sesión de Windows garda a sesión antes de que rematen os programas das tabs, e meiga xa non deixa que `DefWindowProcW` responda por ela.

**Negativas e riscos:**

- Se a xanela se pega a un lado da pantalla (*Aero Snap*), garda o rectángulo de antes, que é o que dá `GetWindowPlacement`.
- meiga confía en que `GetWindowPlacement` dea `WPF_RESTORETOMAXIMIZED`, contra o que di a súa documentación: se Windows deixase de dala, unha xanela minimizada desde maximizada gardaríase sen maximizar, e o paso 6 de `check-session.ps1` avisaría.
- Con varias xanelas de meiga, só queda a última que garda.
- Un erro ao escribir non se ve, e o mesmo texto non se volta tentar ata que algo cambia.
- Se meiga remata de golpe entre escribir o temporal e renomealo, o temporal queda ao lado; limpalo é da 7.3. Tampouco hai un límite ao tamaño do arquivo que se le, nin se le aínda: a 7.2.
- Se `WM_QUERYENDSESSION` chega cunha caixa de mensaxe de meiga aberta, queda o último gardado dos 2 s.
- meiga ten un fío máis desde o primeiro gardado, bloqueado; e `meiga.exe` medra 30 720 bytes.
- Co seu `LOCALAPPDATA`, meiga non atopa nas comprobacións o PowerShell 7 da Microsoft Store, que vai en `%LOCALAPPDATA%\Microsoft\WindowsApps`, nin `check-profiles.ps1` o espera: hoxe non o hai nin no equipo de desenvolvemento nin na CI (decidido contigo, no terceiro formulario).

## Referencias

- Windows Terminal v1.25.3131.0: [o *debounce* de `state.json`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalSettingsModel/ApplicationState.cpp#L96-L109), en `ApplicationState.cpp`; [as disposicións cada cinco minutos e ao saír](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/WindowEmperor.cpp#L1066-L1099), [o peche da última xanela](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/WindowEmperor.cpp#L897-L952) e [`WM_ENDSESSION`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/WindowsTerminal/WindowEmperor.cpp#L1033-L1044), en `WindowEmperor.cpp`; [o `.tmp` e o `rename`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/inc/til/io.h#L204-L263), en `til/io.h`; e [o peche da última tab](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalApp/TabManagement.cpp#L465-L477), en `TabManagement.cpp`.
- Chromium 159.0.8154.59: [os 2,5 s](https://github.com/chromium/chromium/blob/159.0.8154.59/components/sessions/core/command_storage_manager.cc#L37-L39) e [que só os arma a primeira orde que agarda](https://github.com/chromium/chromium/blob/159.0.8154.59/components/sessions/core/command_storage_manager.cc#L353-L363), en `command_storage_manager.cc`; [as ordes que agardan](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/sessions/session_service_base.cc#L235-L273), en `session_service_base.cc`; e [o peche da última tab](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/sessions/session_service.cc#L387-L417) e [o da última xanela](https://github.com/chromium/chromium/blob/159.0.8154.59/chrome/browser/sessions/session_service.cc#L441-L488), en `session_service.cc`.
- Firefox 161 (`FIREFOX_161_0_RELEASE`): [os 15 s](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/app/profile/firefox.js#L1587-L1592), en `firefox.js`; [o gardado que agarda](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/sessionstore/SessionSaver.sys.mjs#L140-L181), en `SessionSaver.sys.mjs`; [o temporal](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/browser/components/sessionstore/SessionWriter.sys.mjs#L256-L301), en `SessionWriter.sys.mjs`; e [`flush`, que vale `false` por defecto](https://github.com/mozilla-firefox/firefox/blob/FIREFOX_161_0_RELEASE/dom/chrome-webidl/IOUtils.webidl#L549-L581), en `IOUtils.webidl`.
- Microsoft: [`WM_QUERYENDSESSION`](https://learn.microsoft.com/en-us/windows/win32/shutdown/wm-queryendsession), [`WM_ENDSESSION`](https://learn.microsoft.com/en-us/windows/win32/shutdown/wm-endsession), [`GetWindowPlacement`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowplacement), [`MoveFileExW`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw), [`FlushFileBuffers`](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers) e [a caché dos arquivos](https://learn.microsoft.com/en-us/windows/win32/fileio/file-caching).
- Rust 1.100.1: [`fs::rename`](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/windows.rs#L1305-L1374) e [`fsync`](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/windows.rs#L384-L391), en `library/std/src/sys/fs/windows.rs`; e [`File::sync_all`](https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/fs.rs#L783-L785), en `library/std/src/fs.rs`.
- [Tecnoloxías › Gardar a sesión no Windows Terminal, en Chrome e en Firefox](../tecnoloxias.md#85-gardar-a-sesión-no-windows-terminal-en-chrome-e-en-firefox).
- [Código › meiga-core › `saved.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcsavedrs), [Código › meiga › `saver.rs`](../codigo/meiga.md#cratesmeigasrcsaverrs) e [› `tabs.rs`](../codigo/meiga.md#cratesmeigasrctabsrs), e [Código › meiga-win › `window.rs`](../codigo/meiga-win.md#cratesmeiga-winsrcwindowrs).

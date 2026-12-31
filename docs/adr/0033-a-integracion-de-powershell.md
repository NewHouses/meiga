# ADR 0033 · A integración de PowerShell

- **Estado:** Aceptado; concretado polos [ADR 0041](0041-as-accions-do-explorador.md) e [ADR 0065](0065-o-protocolo-de-teclado-de-kitty.md)
- **Data:** 2026-11-28
- **Relacionados:** [ADR 0007](0007-integracion-coa-shell.md), [ADR 0014](0014-o-teclado.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0024](0024-o-fin-do-programa-e-o-reinicio.md), [ADR 0032](0032-o-escaner-osc.md)

## Contexto

- **O que pide o plan.** A subfase 4.2 fai a parte de PowerShell do [ADR 0007](0007-integracion-coa-shell.md): `meiga.ps1`, que envolve o `prompt` que xa ten o usuario e escribe OSC 133 (A, B, C e D) e 9;9, e a inxección automática con `-NoExit -Command`; feito cando funciona co perfil real de PowerShell do usuario. O [ADR 0007](0007-integracion-coa-shell.md) xa pedía envolver o `prompt` despois dos perfís, e probalo con oh-my-posh.
- **O que había.** Os perfís de PowerShell 7 e de Windows PowerShell que atopa meiga ([ADR 0022](0022-os-perfis-e-a-configuracion.md)) lanzan o programa só, sen argumentos. O escáner da 4.1 ([ADR 0032](0032-o-escaner-osc.md)) xa le o cartafol e as marcas, pero ningunha shell as escribía.
- **O que se atopou,** con PowerShell 7.6 e Windows PowerShell 5.1, cos seus PSReadLine 2.4.5 e 2.0.0, no ConPTY de meiga:
  - os perfís corren antes do `-Command` do principio, e PSReadLine xa está cargado nese momento; `-NoExit -Command` agocha a cabeceira das dúas PowerShell, e o aviso de versión nova de PowerShell 7;
  - PSReadLine le cada orde a través da función `PSConsoleHostReadLine`, que a consola busca polo seu nome: envolvela di cando corre unha orde, e cando non, coa liña baleira ou con Ctrl+C. E volta chamar a `prompt` sen ningunha orde, con Ctrl+L, e despois de debuxar de novo: A e B repítense, e D só pode ir despois dun C;
  - un perfil con `Set-StrictMode -Version Latest` fai fallar a lectura dunha variábel que nunca se escribiu, tamén nun script cargado con `.`, que ademais cambiaría o modo estrito da sesión;
  - para que o `prompt` do usuario vexa o `$?` de verdade, hai que escribir un erro que ninguén ve: `Write-Error` carga un módulo, e unha función avanzada, non;
  - os cmdlets que cargan un módulo a primeira vez que se usan, coma `Write-Host` e `Write-Error`, de `Microsoft.PowerShell.Utility`, ou `Test-Path`, de `Microsoft.PowerShell.Management`, atrasan o primeiro *prompt*: medido no estudo, un prototipo con `Write-Host` chegaba un 16–17 % máis tarde en PowerShell 7, e un 48–55 % en Windows PowerShell, e un script sen eles, un 6–14 % e un 12–13 %;
  - as directivas de execución Restricted, a de Windows PowerShell nun Windows de escritorio que ninguén cambiou, e AllSigned non deixan cargar un `.ps1` sen sinatura, e RemoteSigned non deixa cargar un descargado, coa marca da web (*Mark of the Web*); `-EncodedCommand` é un sinal que buscan os antivirus de empresa (EDR);
  - PowerShell le as comiñas tipográficas `‘ ’ ‚ ‛` coma `'`: unha ruta que as leve rompe unha cadea entre comiñas simples, e o script non se carga, en silencio, se non se dobran;
  - PSReadLine garda o seu historial nos datos do usuario, nun cartafol que non toma de `APPDATA`, e propón ordes del mentres se escribe: as probas teñen que fixar o seu propio arquivo, para non lelo nin cambialo.
- **O que se atopou despois,** con dúas revisións do código, coa comprobación con xanela nova e coa medición do script final:
  - `$Error` garda un erro que detén a orde, coma un con `-ErrorAction Stop`, coma a excepción que a detén, e non coma o rexistro dun erro; e unha liña que non se analiza, coma `ls )`, deixa `$?` coma estaba. Co primeiro, o `prompt` do script fallaba, e PowerShell mostraba `PS>`, sen o *prompt* do usuario nin as marcas;
  - PSReadLine pon en vermello o final do *prompt* mentres a liña ten un erro, pero só o colle dun `prompt` sen ordes nin chamadas a métodos, a primeira vez que le unha liña, que vén despois do script; e o depurador só pon `[DBG]:` diante do *prompt* de PowerShell, que recoñece polo seu texto. Co envoltorio, ningún dos dous os vía;
  - na linguaxe restrinxida (*ConstrainedLanguage*), a de algúns equipos con políticas de control de aplicacións, o script non pode chamar aos métodos que usa;
  - meiga mandaba un carácter sen tecla, coma os dun IME, só coa pulsación que baixa, e PSReadLine, nas dúas versións, convertía dous caracteres iguais seguidos en tres: `'abba'` saía `'abbba'`. Atopouno `check-shell.ps1`, que escribe así a súa orde, e cunha pulsación que baixa e outra que sobe sae ben. O Windows Terminal tamén manda só a que baixa, pero cunha tecla, se a atopa;
  - co script final, o primeiro *prompt* chegaba un 15 % máis tarde en PowerShell 7, e un 18–20 % en Windows PowerShell: unha parte era coller o `PromptText` e ler por reflexión o texto do *prompt* de PowerShell, que só fan falta despois;
  - se PSReadLine falla ao ler, coma cun erro del, aínda aberto, que falla en cada liña, a consola le a liña ela mesma. Co envoltorio, a chamada a PSReadLine fallaba só nesa liña do script, e o envoltorio devolvía un `$null`, que a consola toma coma Ctrl+C: mostraba o *prompt* unha e outra vez, sen deixar escribir;
  - unha orde que falla sen deixar ningún erro en `$Error`, coma unha que ignora o seu (`-ErrorAction Ignore`), levaba en D o `$LASTEXITCODE` dun programa de antes: despois dun que foi ben, 0.
- **As referencias** ([Tecnoloxías › A integración de PowerShell noutros programas](../tecnoloxias.md#69-a-integración-de-powershell-noutros-programas)): VS Code inxecta o seu script con `-noexit -command 'try { . "…" } catch {}'` só se o perfil non ten argumentos, ou ten `-NoLogo` ou `-Login`, e o seu D leva 0 ou 1; o Windows Terminal non inxecta nada, e as súas receitas para o perfil escriben D (0, −1 ou `$LASTEXITCODE`), A, 9;9 e B, sen C; oh-my-posh pode escribir as súas propias marcas; starship non escribe ningunha; e Warp arranca PowerShell sen perfís, e cárgaos el.

## Decisión

1. **Onde está o script** (decidido contigo): `shell-integration/meiga.ps1` vai dentro de `meiga.exe`, que o escribe en `%LOCALAPPDATA%\meiga\meiga.ps1` ao arrancar, se non está alí ou é outro: o doutra versión de meiga, ou un que cambiou o usuario. Escríbeo nun arquivo propio ao lado, que despois ocupa o seu lugar: un PowerShell que arranca mentres tanto le o vello ou o novo, nunca a metade. Se non pode escribilo, PowerShell carga o que había; se non hai ningún, ou `LOCALAPPDATA` non é unha ruta enteira, meiga non inxecta nada. Así o script nunca leva a marca da web, e funciona tamén con `cargo run`.
2. **Como se carga** (decidido contigo): coma en VS Code, `-NoExit -Command "try { . '<script>' } catch {}"`, que respecta a directiva de execución: con Restricted ou AllSigned non se carga, sen ningún erro. A ruta vai entre comiñas simples, con cada comiña simple dúas veces, tamén as tipográficas; e o argumento, coas comiñas da liña de ordes de Windows.
3. **Cando se inxecta** (decidido contigo): a `pwsh` e a `powershell`, con `.exe` ou sen el, en calquera cartafol, sen argumentos ou só con `-NoLogo` e `-NoProfile` (e `-nol` e `-nop`), en maiúsculas ou en minúsculas; tamén ao programa da liña de ordes de meiga, coma `meiga pwsh`. Con calquera outro argumento, coma `-Command`, `-File` ou `-NoExit`, non: xa podería executar algo. Tampouco se a comiña de apertura do programa non se pecha: Windows lería os argumentos coma parte do seu nome. Os argumentos van á parte da orde do perfil, que é a que mostra a tab se o programa non pode arrancar ([ADR 0024](0024-o-fin-do-programa-e-o-reinicio.md)).
4. **Como se apaga** (decidido contigo): `shell_integration = false` en `config.toml`, para todos os perfís: meiga nin escribe o script nin o inxecta. Un valor que non sexa `true` nin `false` é un erro do arquivo, e a integración queda acendida.
5. **O código de D** (decidido contigo), coma na receita do Windows Terminal: 0 se a orde foi ben (`$?`); −1 se rematou cun erro de PowerShell novo desde o seu C, tamén se a detivo, ou se a súa liña non se puido analizar; e se non, `$LASTEXITCODE`, coma o 3 de `cmd /c exit 3`, se non é 0: un programa que remata con 0 non fai fallar a orde, e entón, coma sen ningún programa antes, −1. O código dun programa que PowerShell 7 converte nun erro, con `$PSNativeCommandUseErrorActionPreference`, segue sendo o seu código.
6. **Unha liña baleira, ou Ctrl+C** (decidido contigo): nin C nin D, e o código da última orde queda.
7. **A cabeceira de PowerShell** (decidido contigo): sen ela, coma en VS Code.
8. **As probas con oh-my-posh e starship** (decidido contigo): cos seus programas portátiles, descargados en `%TEMP%`, sen instalalos, e borrados despois.
9. **O script** (presentado contigo): cárgase unha soa vez (`$Global:__meiga`); o seu corpo corre nun ámbito propio sen modo estrito, e tamén o seu `prompt` e o seu `PSConsoleHostReadLine`; non usa ningún cmdlet que cargue un módulo; o `prompt` do usuario e PSReadLine ven o `$?` e o `$LASTEXITCODE` de verdade, e `$LASTEXITCODE` volta ao da última orde do usuario despois do seu `prompt`, aínda que este execute un programa, coma un que lle pregunta a git a rama. Escribe as marcas con `$Host.UI.Write`, en Unicode, antes do `prompt` do usuario (D, A e 9;9) e ao final do seu texto (B), e C cando PSReadLine devolve unha orde; todas rematan en ST. 9;9 só se di no sistema de arquivos, coa ruta de Windows entre comiñas. Sen PSReadLine, só A, B e 9;9. E despois, da revisión do código: o `PromptText` de PSReadLine sae do *prompt* dos perfís, coma sen o script; o depurador marca co seu `[DBG]:` o *prompt* de PowerShell, coma sen el; e na linguaxe restrinxida o script non fai nada, coma o de VS Code. Da segunda revisión: se PSReadLine falla ao ler unha liña, o envoltorio non devolve nada, e a consola léa ela mesma, coma sen o script. E da medición do script final: o que só fai falta despois vai despois, o `PromptText` antes da primeira liña que le PSReadLine, e o texto do *prompt* de PowerShell a primeira vez que para o depurador; así, o primeiro *prompt* chega un 9–12 % máis tarde en PowerShell 7, e un 13–15 % en Windows PowerShell.
10. **As probas** (presentado contigo): as unitarias, da liña de ordes, da configuración e da escritura do script; catorce de integración, coas dúas PowerShell de verdade no ConPTY de meiga e a liña de ordes que lles dá meiga, tamén na CI; e unha comprobación con xanela nova, `check-shell.ps1`, que escribe nunha tab de PowerShell unha orde que garda nun arquivo se a integración está cargada. A orde leva «secret» no nome do arquivo, e PSReadLine non a garda no historial.
11. **Os caracteres sen tecla** (decidido contigo, atopado na 4.2): os dun IME, do panel de emoji ou do ditado, e os que publica outro programa, baixan e soben no momento, coma unha tecla, porque ningunha tecla subirá despois deles. O segundo carácter dunha tecla morta que non se xunta segue igual: a súa tecla sobe despois.

Isto concreta o [ADR 0007](0007-integracion-coa-shell.md) (o script de PowerShell e a súa inxección), o [ADR 0014](0014-o-teclado.md) (os caracteres sen tecla, decisión 11) e o [ADR 0022](0022-os-perfis-e-a-configuracion.md) (a clave `shell_integration`, e os argumentos que se engaden á orde dun perfil).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| O script nun arquivo ao lado de `meiga.exe`, no paquete | Decidido contigo: un zip que se descomprime co Explorador márcao coa marca da web, e RemoteSigned non o deixa cargar. |
| Cargar o texto do script coma un *scriptblock* (`[scriptblock]::Create`) | Decidido contigo: carga con calquera directiva, saltándoa; AMSI segue analizándoo. |
| `-EncodedCommand` | Un sinal que buscan os antivirus de empresa, e ilexíbel na lista de procesos. |
| Inxectar coma VS Code: sen argumentos, ou con `-NoLogo` ou `-Login` | Decidido contigo: un perfil con `-NoProfile`, que meiga pode deixar igual, quedaría sen integración. |
| Inxectar sempre, agás con `-Command`, `-File`, `-EncodedCommand`, `-NoExit` ou `-NonInteractive` | Decidido contigo: argumentos coma `-ExecutionPolicy` ou `-WorkingDirectory` cambian o que fai PowerShell, e a lista de exclusións nunca estaría completa. |
| Un interruptor en cada perfil, ou os dous, ou ningún | Decidido contigo: un só, para todos os perfís, chega mentres só hai unha shell con integración. |
| D con 0 ou 1, coma VS Code | Decidido contigo: perde o código dos programas, que é o que se quere ver. |
| D sempre con `$LASTEXITCODE` | Decidido contigo: un erro de PowerShell despois dun programa que foi ben diría 0. |
| C e D sen código para unha liña baleira, coma o Windows Terminal e VS Code | Decidido contigo: esquece o código da última orde. |
| Unha cabeceira propia, coma a de cada PowerShell, se o perfil non ten `-NoLogo` | Decidido contigo: máis texto que ninguén pediu. |
| Probar só cun perfil que imite oh-my-posh e starship, ou instalalos con `winget` | Decidido contigo: imitalos non proba os seus `prompt`, e instalalos cambia o equipo. |
| Usar `Write-Host`, `Write-Error` ou `Test-Path` no script | Cargan módulos: cun prototipo con `Write-Host`, o primeiro *prompt* chegaba un 16–17 % máis tarde en PowerShell 7, e un 48–55 % en Windows PowerShell, medido no estudo. |
| Coller o `PromptText` e o texto do *prompt* de PowerShell ao cargar o script | O primeiro *prompt* chegaba un 15 % e un 18–20 % máis tarde, fronte ao 9–12 % e ao 13–15 % adiándoos, e só fan falta despois. |
| Arrancar PowerShell sen perfís e cargalos o script, coma Warp | O script tería que repetir o que fai PowerShell cos perfís, e o usuario non vería o seu PowerShell tal cal. |
| Saber co historial (`Get-History`) se correu unha orde sen PSReadLine, coma VS Code | Sen PSReadLine non hai onde dicir C; e, coma no Windows Terminal, D sen C non di onde empezou a orde. |
| Saber dunha liña que non se analiza polo tipo do erro (`ParseException`) | Tamén o deixa unha orde que vai ben e captura un erro así; o script analiza a liña co mesmo analizador. |
| Dar unha tecla aos caracteres sen tecla, coma o Windows Terminal (`VkKeyScanW`) | Os dun IME non teñen tecla, e PSReadLine seguiría vendo tres. |

## Consecuencias

**Positivas:**

- PowerShell 7 e Windows PowerShell din o cartafol, as marcas e o código de saída das ordes sen que o usuario toque o seu perfil, tamén con oh-my-posh e starship: medido, a pantalla é a mesma con integración e sen ela.
- O usuario non nota nada: o seu `prompt`, `$?`, `$LASTEXITCODE` e o modo estrito seguen coma antes.
- A 4.5 xa ten de PowerShell o cartafol, o estado do *prompt* e o último código de saída de cada tab.
- Quen escribe cun IME en PowerShell xa non ve un carácter repetido tres veces.

**Negativas e riscos:**

- O primeiro *prompt* chega un 9–12 % máis tarde en PowerShell 7, e un 13–15 % en Windows PowerShell, medido na 4.2.
- Sen a cabeceira de PowerShell.
- Unha orde que falla sen deixar erro, coma unha que ignora o seu, despois dun programa que fallou, leva en D o código vello dese programa: o script non sabe se a orde executou outro.
- Con Restricted ou AllSigned non hai integración, sen ningún aviso: Restricted é a directiva de Windows PowerShell nun Windows de escritorio que ninguén cambiou. Mitigación: o documento da subfase explica como cambiala só para o usuario. Na linguaxe restrinxida, tampouco.
- O `[DBG]:` depende dun texto interno de PowerShell, `InitialSessionState.DefaultPromptFunctionText`, que o script le por reflexión: se outra versión o quitase, o depurador quedaría sen `[DBG]:` nas tabs de meiga. Mitigación: unha proba compróbao nas dúas PowerShell, tamén na CI.
- Un `prompt` novo despois do script, coma o dunha orde que inicia oh-my-posh outra vez, substitúe o seu envoltorio: nesa sesión pérdense A, B, D e 9;9, e C segue.
- Coa integración propia de oh-my-posh acendida, as marcas repítense, e as súas chegan despois e mandan: un erro de PowerShell dá 1, e unha liña baleira, C e D sen código. O cartafol e as marcas seguen ben.
- meiga escribe un arquivo en `%LOCALAPPDATA%\meiga`; dúas versións de meiga abertas a un tempo reescríbeno por quendas, e cada PowerShell carga o que atopa ao arrancar.
- `meiga.exe` medra 19 968 bytes, ata 984 064: o script, de 8 191 bytes, e o código que o escribe.

## Referencias

- VS Code 1.148.0: [o script de PowerShell](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/scripts/shellIntegration.ps1#L106-L165), [o seu `PSConsoleHostReadLine`](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/scripts/shellIntegration.ps1#L207-L245) e [a inxección](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/platform/terminal/node/terminalEnvironment.ts#L338-L359).
- Windows Terminal: [a receita das marcas para PowerShell](https://github.com/MicrosoftDocs/terminal/blob/d70676da9338424cb266b85dff37289373eb04a1/TerminalDocs/tutorials/shell-integration.md#L101-L150) e [a do cartafol](https://github.com/MicrosoftDocs/terminal/blob/0cf143a8fbcfa2739f9b5e93fab64d711594fab1/TerminalDocs/tutorials/new-tab-same-directory.md#L51-L67).
- PowerShell 7.7: [os perfís, antes do `-Command`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/Microsoft.PowerShell.ConsoleHost/host/msh/ConsoleHost.cs#L1950-L1993) e [a función `PSConsoleHostReadLine`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/Microsoft.PowerShell.ConsoleHost/host/msh/ConsoleHostUserInterface.cs#L2187-L2218); [as directivas de execución](https://github.com/MicrosoftDocs/PowerShell-Docs/blob/9a8a7830dbbb55ab46555c79e800ca0b0bd0552e/reference/5.1/Microsoft.PowerShell.Core/About/about_Execution_Policies.md#L61-L94).
- PSReadLine 2.4.5: [`PSConsoleHostReadLine`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/PSReadLine.psm1#L1-L10), [`InvokePrompt`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/ReadLine.cs#L1061-L1108) e [o seu `PromptText`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/ReadLine.cs#L861-L886).
- PowerShell 7.7: [o `[DBG]:` do depurador](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/engine/debugger/debugger.cs#L1805-L1845).
- Windows Terminal v1.25.3131.0: [os caracteres sen tecla](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/cascadia/TerminalCore/Terminal.cpp#L727-L780).
- [Tecnoloxías › A integración de PowerShell noutros programas](../tecnoloxias.md#69-a-integración-de-powershell-noutros-programas).
- [Código › `shell-integration/meiga.ps1`](../codigo/shell-integration.md#meigaps1), [meiga › `integration.rs`](../codigo/meiga.md#cratesmeigasrcintegrationrs) e [meiga-core › `shell.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcshellrs).
- [Subfases › 4.2 · PowerShell](../subfases/4.2-powershell.md).

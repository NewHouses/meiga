# Código › `shell-integration` (os scripts das shells)

> Estado: mantemento M10, despois da subfase 9.5. No M10 ([Subfases › M10](../subfases/m10-teclado-de-kitty.md)), cada *prompt* dos dous scripts empeza por `ESC [ = 0 u`, que apaga o protocolo de teclado de kitty se un programa o deixou acendido, coma o de cmd ([ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md), decisión 7). Na 5.6, para as rutas de WSL ([ADR 0042](../adr/0042-as-rutas-de-wsl.md)), a marca B de `meiga.bash` di tamén, en WSL, a distribución, de `WSL_DISTRO_NAME`, e onde monta as unidades de Windows, que `__meiga_find_drives` le ao cargar en `/proc/self/mounts`, codificadas coma unha URL: `133;B;meiga=bash;wsl=Ubuntu;mnt=/mnt/`, un B que fai unha vez, en `__meiga_b`; e o cartafol de OSC 7 vai sen as ligazóns de Linux, coma o dá `pwd -P`, con `__meiga_physical`, que mira cada parte ata a montaxe dunha unidade, unha das letras de `__meiga_letters` no cartafol das unidades, e só lanza un proceso nun cartafol debaixo dunha ligazón. Na 5.5, para as accións do explorador ([ADR 0041](../adr/0041-as-accions-do-explorador.md)), a marca B dos dous scripts di a súa shell, `133;B;meiga=powershell` e `133;B;meiga=bash`, coma o `PROMPT` de cmd di `meiga=cmd`; e `meiga.bash` escribe D, sen código, cando bash remata despois de mostrar un *prompt*, tamén con Ctrl+D, cunha *trap* de EXIT que corre despois a que tivese o usuario. Da 4.5 á 5.4 non cambiaron os scripts. Na 4.4 chegou `meiga.bash`, a integración de bash en WSL, que meiga escribe ao lado de `meiga.ps1`, e cuxa ruta lles dá ás tabs en `MEIGA_BASH`: executado, é o instalador da liña do `~/.bashrc` que o carga; e cargado, escribe en cada *prompt* D, co código da última orde, e o cartafol, con OSC 7, e pon A e B arredor do `PS1` e C ao final de `PS0`. A introdución di agora que o cartafol ten dous scripts. Na 4.3, cmd non trouxo ningún script: meiga fai o seu `PROMPT` en `meiga-core`, e a introdución dío. Na 4.2 chegou `meiga.ps1`, a integración de PowerShell 7 e de Windows PowerShell.

O cartafol `shell-integration/` ten os scripts que fan que unha shell lle diga a meiga o seu cartafol e en que punto está, entre o seu *prompt* e a saída dunha orde, coas secuencias OSC que le o escáner da 4.1 ([Tecnoloxías › O cartafol e o prompt que di a shell](../tecnoloxias.md#68-o-cartafol-e-o-prompt-que-di-a-shell), [ADR 0007](../adr/0007-integracion-coa-shell.md)). Desde a 4.2 ten `meiga.ps1`, o de PowerShell, e desde a 4.4, `meiga.bash`, o de bash en WSL. Desde a 5.5, a marca B que remata cada *prompt* di tamén que shell a escribiu, coa opción `meiga=`: o explorador só escribe no *prompt* dunha shell que di quen é, e coas súas comiñas ([ADR 0041](../adr/0041-as-accions-do-explorador.md), decisión 1; [Código › meiga-core › `prompt.rs`](meiga-core.md#cratesmeiga-coresrcpromptrs)). Desde a 5.6, a de bash en WSL di tamén a súa distribución e onde monta as unidades de Windows, coas opcións `wsl=` e `mnt=`: con elas, o explorador traduce as rutas entre Linux e Windows ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisións 1, 2 e 3; [Código › meiga-core › `wsl.rs`](meiga-core.md#cratesmeiga-coresrcwslrs)).

cmd non ten ningún script eiquí, nin o necesita: non carga scripts ao arrancar, ao contrario ca PowerShell, e escribe cada *prompt* co texto da variábel `PROMPT`. Desde a 4.3, meiga fai en `meiga-core` un `PROMPT` co do usuario e as marcas que este aínda non escribe, A e o cartafol antes do *prompt* e B despois, e desde a 5.5 un B que di `meiga=cmd`, e pono no contorno das tabs de cmd ([Código › meiga-core › `shell.rs`](meiga-core.md#cratesmeiga-coresrcshellrs), [ADR 0034](../adr/0034-a-integracion-de-cmd.md)). Desde o mantemento M10, ese `PROMPT` apaga tamén, diante de todo, o protocolo de teclado de kitty ([ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md), decisión 7).

Os scripts non son código de Rust, pero meiga lévaos dentro: `meiga.ps1` e, desde a 4.4, `meiga.bash` van en `meiga.exe` con `include_str!`, que os escribe en `%LOCALAPPDATA%\meiga` ao arrancar ([Código › meiga › `integration.rs`](meiga.md#cratesmeigasrcintegrationrs)). Por iso cada cambio nun script fai un `meiga.exe` novo, e o `.gitattributes` da raíz garda os arquivos con LF, coma todos os de texto: os scripts que leva `meiga.exe` son sempre os mesmos, se o repositorio se descarga en Windows ou noutro sistema ([Código › configuración do workspace](workspace.md#gitattributes-e-gitignore)). bash, ademais, necesita o LF: lería un CR ao final de cada liña coma parte da orde.

## `meiga.ps1`

Desde a subfase 4.2: a integración de PowerShell 7 e de Windows PowerShell 5.1 ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), [Tecnoloxías › A integración de PowerShell noutros programas](../tecnoloxias.md#69-a-integración-de-powershell-noutros-programas)). Envolve o `prompt` que deixaron os perfís do usuario, e `PSConsoleHostReadLine`, a función coa que PSReadLine le cada orde, e escribe as marcas de OSC 133 e o cartafol con OSC 9;9. Desde a 5.5, a súa marca B di que a escribiu PowerShell, `meiga=powershell` ([ADR 0041](../adr/0041-as-accions-do-explorador.md), decisión 1). Desde o mantemento M10, antes das marcas, cada *prompt* apaga o protocolo de teclado de kitty ([ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md)).

meiga cárgao nos PowerShell sen argumentos, ou só con `-NoLogo` e `-NoProfile`, cos argumentos `-NoExit -Command "try { . '<o script>' } catch {}"` despois da orde do perfil ([Código › meiga-core › `shell.rs`](meiga-core.md#cratesmeiga-coresrcshellrs)): PowerShell executa primeiro os perfís, despois o `-Command`, que carga o script, e queda aberto. O `try` cala o erro se a directiva de execución non deixa cargar o script. Tamén se pode cargar a man, desde un perfil, coa mesma orde: o script só se carga unha vez.

O arquivo é só ASCII, para que as dúas PowerShell o lean igual sen marca de orde dos bytes (BOM): Windows PowerShell le un `.ps1` sen BOM coa páxina de códigos do sistema.

```powershell
# The shell integration of meiga for PowerShell 7 and Windows PowerShell 5.1
# (ADR 0033). meiga writes this file to %LOCALAPPDATA%\meiga, and a tab of
# PowerShell loads it after the profiles:
#
#   pwsh -NoExit -Command "try { . '<this file>' } catch {}"
#
# It wraps the prompt that the profiles left, and PSConsoleHostReadLine, the
# function through which PSReadLine reads each command, to tell the terminal
# what the shell does:
#
#   ESC [ = 0 u                    the keys go as PowerShell reads them, if a
#                                  program left the kitty keyboard protocol on
#                                  (ADR 0065)
#   ESC ] 133 ; D ; <code> ESC \   the last command ended, with this exit code
#   ESC ] 133 ; A ESC \            the prompt starts
#   ESC ] 9 ; 9 ; "<folder>" ESC \ the folder, as Windows Terminal reads it
#   ESC ] 133 ; B ; meiga=powershell ESC \
#                                  the prompt ends, and the command is typed:
#                                  PowerShell reads it, as the explorer of
#                                  meiga writes to it (ADR 0041)
#   ESC ] 133 ; C ESC \            the command runs, and its output starts
#
# The prompt of the profiles and PSReadLine still see the real $? and
# $LASTEXITCODE. It uses no cmdlet that loads a module, which would make the
# first prompt come later. It needs the full language of PowerShell, for the
# methods that it calls: in constrained language, it does nothing.
```

**A cabeceira** di para quen le o arquivo, que tamén queda no disco do usuario, que é, quen o carga e como, e que marcas escribe, na súa orde: D, A e 9;9 antes do *prompt*, B ao final, e C cando corre unha orde. Desde a 5.5, di tamén que B leva `meiga=powershell`: PowerShell le o que se teclea despois del, e así lle escribe o explorador de meiga. E desde o mantemento M10, que todo iso vai despois do que apaga o protocolo de teclado de kitty. A última frase é unha regra para quen cambie o script: ningún cmdlet que cargue un módulo. Agás os do núcleo, coma `Set-StrictMode` ou `Get-History`, os cmdlets de PowerShell viven en módulos que se cargan a primeira vez que se usan: `Write-Host` e `Write-Error` cargan `Microsoft.PowerShell.Utility`, e `Test-Path`, `Microsoft.PowerShell.Management`. No estudo, un prototipo con `Write-Host` facía chegar o primeiro *prompt* un 16–17 % máis tarde en PowerShell 7, e un 48–55 % en Windows PowerShell; o script, un 9–12 % e un 13–15 %, medido na 4.2. Por iso tamén deixa para despois o que só se precisa despois: o texto do *prompt* de PowerShell, para o `[DBG]:` do depurador, e o `PromptText` de PSReadLine, que na carga facían chegar o primeiro *prompt* un 15 % e un 18–20 % máis tarde. A outra regra: o script chama a métodos de .NET, que a linguaxe restrinxida de PowerShell (*ConstrainedLanguage*) non deixa chamar, a que impoñen nalgúns equipos as políticas de control de aplicacións (AppLocker ou WDAC); alí, o script non fai nada, coma o de VS Code.

### O corpo, nun ámbito propio

```powershell
& {
    # Its own scope, without the strict mode that a profile can set, in which
    # reading a variable that was never set fails. Dot-sourced, this would
    # change the strict mode of the session.
    Set-StrictMode -Off
    if ($Global:__meiga -or $ExecutionContext.SessionState.LanguageMode -ne 'FullLanguage') {
        return
    }
    $Global:__meiga = @{
        # What the profiles left.
        Prompt = $function:prompt
        ReadLine = $function:PSConsoleHostReadLine
        # Whether that prompt is the one of PowerShell, which the debugger
        # marks with [DBG]:, once the debugger stops; and whether PSReadLine
        # is about to read its first line.
        Default = $null
        First = $true
        # A command runs, since its mark C; whether its line parsed; and the
        # last error before it.
        Running = $false
        Parsed = $true
        Error = $null
    }
```

Todo o script vai dentro de `& { … }`, un bloque que se executa no momento nun ámbito novo:

- **O modo estrito.** Un perfil pode ter `Set-StrictMode -Version Latest`, co que ler unha variábel que nunca se escribiu é un erro: a primeira carga lería `$Global:__meiga` antes de que exista, e fallaría. `Set-StrictMode -Off` apágao, pero só no ámbito no que se executa: dentro do bloque, e non na sesión. Por iso o script non pode ir solto: cargado con `.`, coma o carga meiga, o seu `Set-StrictMode -Off` apagaría o modo estrito do usuario para toda a sesión.
- **Unha soa vez.** `$Global:__meiga` di que o script xa está cargado: se un perfil o carga a man e despois meiga outra vez, a segunda carga sae co `return`, sen envolver os envoltorios, o que repetiría as marcas e faría que cada `prompt` se chamase a si mesmo.
- **Só coa linguaxe completa** (`FullLanguage`). Na restrinxida, o script non pode chamar aos métodos de .NET que usa, e non fai nada, coma o de VS Code. A comprobación fai falta: a carga non chama a ningún método, para que o primeiro *prompt* chegue antes, e sen ela o script definiría os seus envoltorios, que fallarían en cada *prompt*.
- **O estado**, nunha táboa global, `$Global:__meiga`, porque as funcións globais do script a len cada vez que se chaman: o `prompt` e o `PSConsoleHostReadLine` que había, para chamalos despois; `Default`, se ese `prompt` é o de PowerShell, que o script só mira a primeira vez que para o depurador, e ata entón vale `$null`; `First`, que vale `$true` ata que PSReadLine vai ler a súa primeira liña; `Running`, que vale `$true` desde que unha orde corre (a súa marca C) ata o seguinte *prompt*; `Parsed`, se a liña desa orde se puido analizar; e `Error`, o último erro de PowerShell antes da orde. `$function:prompt` é o bloque de código da función `prompt`, ou `$null` se non hai ningunha; o mesmo con `PSConsoleHostReadLine`, que define PSReadLine. O nome leva dous guións baixos para non chocar con ningunha variábel dun usuario.

### Devolver o `$?`: `__meiga-Fail`

```powershell
    # Writes an error that nobody sees: afterwards, $? is false, as it was.
    function Global:__meiga-Fail {
        [CmdletBinding()]
        param()
        $PSCmdlet.WriteError([System.Management.Automation.ErrorRecord]::new(
                [Exception]::new('meiga'), 'meiga', 'NotSpecified', $null))
    }
```

`$?` di se a última orde foi ben, e cambia con cada liña que se executa: cando o envoltorio chama ao `prompt` do usuario, `$?` xa sería o das súas propias liñas, e un *prompt* que mostra se a última orde fallou, coma os de oh-my-posh e starship, mostraría sempre que foi ben. Non hai xeito de poñer `$?` a man: só se pon a `$false` cando unha orde escribe un erro. `__meiga-Fail` é unha función avanzada (`[CmdletBinding()]`), e `$PSCmdlet.WriteError` escribe un erro coma o dun cmdlet; chamada con `-ErrorAction Ignore`, o erro non se mostra nin vai a `$Error`, pero `$?` queda falso. `Write-Error -ErrorAction Ignore` faría o mesmo, coma en VS Code, pero cargaría un módulo.

### `prompt`: D, A, 9;9, o *prompt* do usuario e B

```powershell
    function Global:prompt {
        $success = $?
        Set-StrictMode -Off
        $state = $Global:__meiga
        $exitCode = $ExecutionContext.SessionState.PSVariable.Get('LASTEXITCODE')
        $exit = if ($exitCode) { $exitCode.Value } else { $null }
        $esc = [char]0x1b
        $marks = "$esc[=0u"
```

O `prompt` novo substitúe o do usuario, que queda en `$state.Prompt`. A primeira liña garda `$?`, antes de que cambie: é o resultado da orde que acaba de correr. `Set-StrictMode -Off` vale tamén eiquí, porque cada función toma o modo estrito do ámbito onde se chama, e o *prompt* chámase desde a sesión: entre outras, le `$PSDebugContext`, que fóra do depurador non existe, e en modo estrito fallaría.

`$LASTEXITCODE`, o código do último programa, non existe ata que corre o primeiro: ler `$LASTEXITCODE` sen máis fallaría en modo estrito, aínda que agora estea apagado, e non distinguiría entre unha variábel que vale `$null` e unha que non existe. `PSVariable.Get` devolve a variábel, ou `$null` se non existe; `$exit`, o seu valor. `[char]0x1b` é ESC: o `` `e `` de PowerShell 7 non existe en Windows PowerShell.

**As marcas empezan por `ESC [ = 0 u`**, desde o mantemento M10 ([ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md), decisión 7); ata entón, `$marks` empezaba baleira. É a orde do protocolo de teclado de kitty que o apaga. Un programa que o pide, coma Copilot CLI, apágao ao saír; pero se morre antes, ou se se pecha a conexión de `ssh` pola que corría, queda acendido, e PSReadLine, que le os eventos da consola, recibiría as teclas coma `CSI … u` escritas letra a letra ([Tecnoloxías › As teclas no terminal](../tecnoloxias.md#42-as-teclas-no-terminal-win32-input-mode-e-vt)). Se xa está apagado, non cambia nada. Vai sempre, tamén nun *prompt* sen orde, coma o de Ctrl+L: así, basta un *prompt* novo para que o teclado volte ir ben. Dentro das comiñas dobres, `$esc[=0u` é o valor de `$esc` e despois `[=0u`: PowerShell só le un corchete coma un índice dentro de `$(…)`.

```powershell
        if ($state.Running) {
            $state.Running = $false
            $last = if ($Error.Count -gt 0) { $Error[0] } else { $null }
            $new = $null -ne $last -and -not [object]::ReferenceEquals($last, $state.Error)
            # An error that stops a command is in $Error as an exception, with
            # the record of the error.
            $record = if ($last -is [System.Management.Automation.ErrorRecord]) {
                $last
            } elseif ($last -is [System.Management.Automation.IContainsErrorRecord]) {
                $last.ErrorRecord
            }
            $exception = if ($record) { $record.Exception } else { $last }
            $code = if (-not $state.Parsed) {
                # The line did not parse, and nothing ran: $? is as it was.
                -1
            } elseif ($success) {
                0
            } elseif ($new -and $exception -and
                $exception.GetType().Name -ne 'NativeCommandExitException') {
                # An error of PowerShell, and not the exit code of a program
                # that PowerShell turns into an error.
                -1
            } elseif ($exitCode -and $exit -ne 0) {
                # The exit code of the last program. One that ends with 0
                # does not make $? false: then it was something else, as an
                # error that the command ignores.
                $exit
            } else {
                -1
            }
            $marks += "$esc]133;D;$code$esc\"
        }
```

**D, o fin da orde,** só vai se correu unha orde desde o último *prompt* (`Running`, que pon `PSConsoleHostReadLine` co seu C): PSReadLine volta chamar a `prompt` sen ningunha orde, con Ctrl+L ou cando o *prompt* sae da pantalla, e unha liña baleira tampouco executa nada. O código é o da receita do Windows Terminal ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), decisión 5):

- **−1** se a liña non se puido analizar, coma `ls )`: PowerShell non executa nada, e `$?` queda coma estaba, tamén verdadeiro despois dunha orde que foi ben. Sábeo `PSConsoleHostReadLine`, que analiza a liña (`Parsed`);
- **0** se a orde foi ben;
- **−1** se rematou cun erro de PowerShell: o primeiro de `$Error`, a lista dos erros, do máis novo ao máis vello, se é un erro novo, distinto do que había cando a orde empezou (`ReferenceEquals` compara os obxectos, non o seu texto). Sen esa comparación, un programa que falla despois dun erro calquera, aínda que fose de moito antes, diría −1 e non o seu código. `$Error` garda os erros coma rexistros (`ErrorRecord`), pero garda un erro que detén a orde, coma un con `-ErrorAction Stop` ou cun perfil que ten `$ErrorActionPreference = 'Stop'`, coma a excepción que a detén, `ActionPreferenceStopException`, co rexistro do erro dentro (`IContainsErrorRecord`): a excepción que conta é a do rexistro, se hai un, ou a de `$Error`. Sen isto, o *prompt* fallaba ao pedirlle a excepción a outra excepción, e PowerShell mostraba `PS>`, sen o *prompt* do usuario nin as marcas, e con este erro en `$Error`;
- **o código do programa** (`$LASTEXITCODE`) se non, se non é 0: o 3 de `cmd /c exit 3`. Con `$PSNativeCommandUseErrorActionPreference`, PowerShell 7 converte o código dun programa que falla nun erro, `NativeCommandExitException`, que non é un erro de PowerShell: o código segue sendo o do programa. Un programa que remata con 0 non fai fallar a orde, así que, se `$?` é falso, foi outra cousa, coma unha orde que ignora o seu erro (`Get-Item nope -ErrorAction Ignore`), que non deixa nada en `$Error`, e `$LASTEXITCODE` é o 0 dun programa de antes. Un código distinto de 0 pode ser tamén vello, dun programa de antes, e o script non o sabe distinguir;
- **−1** se a orde fallou sen erro novo, e sen ningún programa antes ou despois dun que rematou con 0.

`$state.Running = $false` vai primeiro: o seguinte *prompt* sen orde xa non leva D.

```powershell
        $marks += "$esc]133;A$esc\"
        $location = $ExecutionContext.SessionState.Path.CurrentLocation
        if ($location.Provider.Name -eq 'FileSystem') {
            $marks += "$esc]9;9;`"$($location.ProviderPath)`"$esc\"
        }
        # Before the prompt of the profiles, which can write with Write-Host.
        $Host.UI.Write($marks)
```

**A, o *prompt* empeza, e o cartafol.** PowerShell pode estar nun lugar que non é un cartafol, coma o rexistro (`HKCU:\`): 9;9 só se di no sistema de arquivos, e entón meiga segue co último cartafol. `ProviderPath` é a ruta de Windows, sen o nome dunha unidade de PowerShell, que pode ser calquera (`New-PSDrive`): `src:\meiga` dá `C:\src\meiga`. A ruta vai entre comiñas, coma nas receitas do Windows Terminal, que tamén le meiga ([Código › meiga-core › `scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)).

As marcas escríbense con `$Host.UI.Write`, antes de chamar ao *prompt* do usuario: un *prompt* pode escribir el mesmo con `Write-Host`, coma os vellos de posh-git, e as marcas teñen que ir antes. `$Host.UI.Write` escribe en Unicode, coa consola; `[Console]::Write` usaría en Windows PowerShell a páxina de códigos da consola, e unha ruta con letras doutras linguas chegaría mal. Todas as marcas rematan en ST (`ESC \`), o final das secuencias OSC que pide o estándar.

```powershell
        if (-not $success) {
            __meiga-Fail -ErrorAction Ignore
        }
        $text = $state.Prompt.Invoke()
        if ($PSDebugContext) {
            # The prompt of PowerShell, as PowerShell knows it. Only now, as
            # it would make the first prompt come later.
            if ($null -eq $state.Default) {
                $default = [System.Management.Automation.Runspaces.InitialSessionState].GetField(
                    'DefaultPromptFunctionText', [System.Reflection.BindingFlags]'NonPublic, Static')
                $state.Default = $default -and
                    $state.Prompt.ToString() -eq $default.GetValue($null)
            }
            if ($state.Default) {
                $text = "[DBG]: $text"
            }
        }
        if ($exitCode) {
            $Global:LASTEXITCODE = $exit
        }
        "$text$esc]133;B;meiga=powershell$esc\"
    }
```

**O *prompt* do usuario.** Antes de chamalo, `__meiga-Fail` pon `$?` falso se a orde fallou, e `$LASTEXITCODE` aínda é o da orde: o *prompt* do usuario ve os dous coma sen o script. `Invoke()` devolve o seu texto. Despois, `$LASTEXITCODE` volta ao da última orde do usuario: un *prompt* que executa un programa, coma un que lle pregunta a git a rama, cambiaríao, e o usuario vería o código de git e non o da súa orde. Se `$LASTEXITCODE` non existía, non se crea.

**O `[DBG]:` do depurador.** Cando o depurador para nun punto de interrupción (`$PSDebugContext`), PowerShell pon `[DBG]: ` diante do seu *prompt*, só se a función `prompt` é a súa, e sábeo comparando o texto da función co de `InitialSessionState.DefaultPromptFunctionText` ([`debugger.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/engine/debugger/debugger.cs#L1805-L1845)). Co envoltorio, a función xa non é a súa: o script compara o *prompt* dos perfís coma PowerShell, co mesmo texto, que é interno e se le por reflexión (`GetField` con `NonPublic, Static`), e se é el pon `[DBG]: ` diante, coma sen o script. Ese texto está tamén en Windows PowerShell 5.1. A comparación faise a primeira vez que para o depurador, e queda en `Default`: na carga, atrasaría o primeiro *prompt* de todas as tabs, e só fai falta no depurador.

**B, o *prompt* remata,** vai ao final do texto que devolve a función: PowerShell escríbeo despois do *prompt*, e PSReadLine colle a posición do cursor despois de escribilo, así que a marca non lle cambia a medida do texto. Desde a 5.5, leva a opción `meiga=powershell`, que di que a escribiu a integración de meiga en PowerShell ([ADR 0041](../adr/0041-as-accions-do-explorador.md), decisión 1): o terminal de meiga le nela a shell ([Código › meiga-core › `IntegratedShell`](meiga-core.md#a-shell-da-marca-b-integratedshell)), e o explorador escribe despois dela o `cd` e as rutas coas comiñas de PowerShell, tamén nunha PowerShell lanzada dentro doutra shell. O B vai sempre, tamén cun *prompt* do usuario que xa escribe as súas marcas, coma o dun tema: o de meiga é o último, e é o que conta. Despois del, PowerShell non escribe nada ata que se teclea, e o terminal sabe así se a liña de ordes segue sen tocar, coma comproba a proba do explorador.

### `PSConsoleHostReadLine`: o `PromptText` de PSReadLine e C

```powershell
    if ($Global:__meiga.ReadLine) {
        function Global:PSConsoleHostReadLine {
            $success = $?
            Set-StrictMode -Off
            $state = $Global:__meiga
            # PSReadLine turns red the end of a prompt without commands, as
            # the one of PowerShell, while the line has an error. It takes it
            # the first time that it reads a line, from the prompt, which is
            # the one of the script: take it before, from the prompt of the
            # profiles, as it would. Not when the script loads, as it would
            # make the first prompt come later.
            if ($state.First) {
                $state.First = $false
                $readLine = 'Microsoft.PowerShell.PSConsoleReadLine' -as [type]
                if ($readLine -and $state.Prompt) {
                    $options = $readLine::GetOptions()
                    $pure = $null -eq $state.Prompt.Ast.Find({
                            param($ast)
                            $ast -is [System.Management.Automation.Language.CommandAst] -or
                            $ast -is [System.Management.Automation.Language.InvokeMemberExpressionAst]
                        }, $true)
                    if ($null -eq $options.PromptText -and $pure) {
                        try {
                            $text = $state.Prompt.InvokeReturnAsIs()
                            if ($text -is [string] -and $text.TrimEnd()) {
                                $options.PromptText = $text.Substring($text.TrimEnd().Length - 1)
                            }
                        } catch {
                            # A prompt that fails has no end to take.
                        }
                    }
                }
            }
```

A consola de PowerShell busca unha función `PSConsoleHostReadLine` antes de ler unha orde ela mesma; PSReadLine define unha, que chama ao seu editor de liñas. O envoltorio só existe se había unha: sen PSReadLine, coma cun lector de pantalla, a consola le as ordes ela mesma, e o script só escribe A, B e 9;9. Coma o `prompt`, garda primeiro `$?`, e apaga o modo estrito.

**O texto que PSReadLine pon en vermello, `PromptText`.** Mentres a liña que se escribe ten un erro, coma unhas comiñas sen pechar, PSReadLine pon en vermello o final do *prompt*: co de PowerShell, o `> `. Se o perfil non o dá, PSReadLine colle ese final a primeira vez que le unha liña, só se a función `prompt` non ten ordes nin chamadas a métodos, para non executar nada que cambie algo ([`ReadLine.cs`](https://github.com/PowerShell/PSReadLine/blob/v2.4.5/PSReadLine/ReadLine.cs#L861-L886)): o último carácter que non é un espazo, cos espazos de despois. Pero entón a función `prompt` é a do script, que ten chamadas a métodos: sen isto, co *prompt* de PowerShell, PSReadLine non poñería nada en vermello.

O script fai o mesmo ca PSReadLine, xusto antes, a primeira vez que se chama (`First`): se PSReadLine está cargado (o seu tipo existe), se o perfil non deu `PromptText`, e se o *prompt* dos perfís non ten ordes nin chamadas a métodos (`Ast.Find` busca nel, tamén nos seus bloques), execútao unha vez, coma PSReadLine, e garda o seu final. `GetOptions` devolve as opcións de PSReadLine, as mesmas que cambia `Set-PSReadLineOption`, sen cargar ningún módulo; `PromptText` é unha lista de textos, e PowerShell converte nela o texto. Igual en PSReadLine 2.0.0 e 2.4.5. Na carga do script, isto atrasaba o primeiro *prompt*; eiquí, vai despois del, e a primeira tecla que se escribe nel non aparece máis tarde ca antes, medido na 4.2.

Un *prompt* sen ordes que falla, coma un que divide entre `$null`, non ten final que coller, e o `catch` cala o seu erro. Sen o script, PSReadLine fallaría nel, cunha longa mensaxe de erro, e a consola lería a liña ela mesma; co script, PSReadLine le a liña coma sempre. Sen o `catch`, o erro dun método só detén esa instrución do script, e daría igual; pero cun perfil que detén cada erro (`$ErrorActionPreference = 'Stop'`), a función fallaría, e a consola lería a primeira orde ela mesma, sen PSReadLine.

```powershell
            # PSReadLine reads $? too.
            if (-not $success) {
                __meiga-Fail -ErrorAction Ignore
            }
            $line = $state.ReadLine.Invoke()
            # If PSReadLine fails, the console reads the line itself when
            # this gives nothing, as without the script: Invoke gives a list,
            # also an empty one, unless it fails.
            if ($null -eq $line) {
                return
            }
            # An empty line, or Ctrl+C, runs nothing.
            if (-not [string]::IsNullOrWhiteSpace("$line")) {
                $tokens = $null
                $errors = $null
                $null = [System.Management.Automation.Language.Parser]::ParseInput(
                    "$line", [ref]$tokens, [ref]$errors)
                $state.Running = $true
                $state.Parsed = $errors.Count -eq 0
                $state.Error = if ($Error.Count -gt 0) { $Error[0] } else { $null }
                $Host.UI.Write("$([char]0x1b)]133;C$([char]0x1b)\")
            }
            $line
        }
    }
}
```

- **`$?` outra vez:** PSReadLine 2.4.5 pásalle `$?` ao seu editor, que o usa para as súas suxestións; o envoltorio devólveo coma antes.
- **Se PSReadLine falla:** hai un erro aberto, co *mutex* do historial, no que o seu `ReadLine` falla en cada liña. Sen o script, a súa función `PSConsoleHostReadLine` non devolve nada, e a consola le a liña ela mesma. Co envoltorio, o erro da chamada só detén esa instrución do script, e `$line` queda en `$null`: devolvelo sería unha liña `$null`, que a consola toma coma Ctrl+C, e mostraría o *prompt* unha e outra vez, sen deixar escribir. `Invoke` devolve sempre unha lista, tamén baleira, se non falla: se `$line` é `$null`, o envoltorio non devolve nada, coma PSReadLine.
- **C, a orde corre,** cando PSReadLine devolve unha orde que non está baleira: unha liña baleira, só con espazos, ou cancelada con Ctrl+C, non executa nada, e non leva nin C nin D, así que o código da última orde queda ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), decisión 6). `"$line"` converte un `$null` nun texto baleiro.
- **Se a liña se analiza:** `Parser.ParseInput`, o analizador de PowerShell, o mesmo co que a consola vai executala, di os seus erros. Unha liña cun erro, coma `ls )`, non executa nada, e deixa en `$Error` a excepción do analizador; pero tamén pode deixala unha orde que vai ben, se analiza un texto e captura o erro, e por iso o script analiza a liña el mesmo, e non mira o tipo do erro. A liña sempre está completa: PSReadLine non a devolve mentres lle falta algo, coma unha chave sen pechar.
- **O último erro** antes da orde queda en `$state.Error`, para que o seguinte *prompt* saiba se a orde escribiu un novo.
- A función devolve a liña, que a consola executa: C vai xusto antes da saída da orde.

### As probas

As dezaseis probas de integración de `meiga-win`, quince ata o mantemento M10, executan o script coas dúas PowerShell de verdade, no ConPTY de meiga e coa liña de ordes que lles dá meiga: as marcas de cada orde, o *prompt* do usuario e o seu modo estrito, unha carga dobre, un programa que PowerShell 7 converte nun erro, os erros que deteñen unha orde e as liñas que non se analizan, unha orde que falla sen erro, un perfil con `$ErrorActionPreference = 'Stop'`, o `PromptText` de PSReadLine, un *prompt* sen ordes que falla, o `[DBG]:` do depurador, a directiva Restricted, a linguaxe restrinxida, PowerShell sen PSReadLine e un lector de PSReadLine que falla; e, desde a 5.5, o `cd` e as rutas que escribe o explorador despois do B, coas súas comiñas, e a liña do *prompt*, que segue sen tocar ata que se teclea; e, desde o mantemento M10, unha orde que deixa acendido o protocolo de teclado de kitty, que o *prompt* seguinte apaga ([Código › meiga-win › `tests/powershell.rs`](meiga-win.md#cratesmeiga-wintestspowershellrs)). Todas esperan o B con `meiga=powershell`. `check-shell.ps1` compróbao nas tabs de `meiga.exe` ([Código › ferramentas › `check-shell.ps1`](ferramentas.md#toolscheck-shellps1)). E na 4.2, vinte e sete copias do script, cada unha cun erro feito a propósito, contra esas probas: fallaron vinte e seis. Sobreviviu unha, sen efecto que se poida ver: o `$?` que se lle devolve a PSReadLine, que só o usa para as súas suxestións.

## `meiga.bash`

Desde a subfase 4.4: a integración de bash en WSL ([ADR 0035](../adr/0035-a-integracion-de-bash.md), [Tecnoloxías › A integración de bash noutros programas](../tecnoloxias.md#71-a-integración-de-bash-noutros-programas)). Cargado nun bash interactivo de Linux, 5.1 ou máis novo, engade un elemento ao final do `PROMPT_COMMAND`, que en cada *prompt* escribe D co código da última orde, se bash executou unha, e o cartafol con OSC 7, e pon A e B arredor do `PS1` e C ao final de `PS0`. Executado, é o instalador da liña que o carga. Desde a 5.5, o seu B di que o escribiu bash, `meiga=bash`; e, cando bash remata despois de mostrar un *prompt*, tamén con Ctrl+D, escribe D, sen código, cunha *trap* de EXIT, e corre despois a que tivese o usuario ([ADR 0041](../adr/0041-as-accions-do-explorador.md), decisión 1). Desde a 5.6, en WSL, o seu B di tamén a distribución, de `WSL_DISTRO_NAME`, e onde monta as unidades de Windows, que le ao cargar en `/proc/self/mounts`, coma `133;B;meiga=bash;wsl=Ubuntu;mnt=/mnt/`; e o cartafol de OSC 7 vai sen as ligazóns de Linux, coma o dá `pwd -P`, porque Windows non as segue polo 9P ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisións 1, 2 e 5). Desde o mantemento M10, o primeiro que escribe en cada *prompt* é o que apaga o protocolo de teclado de kitty ([ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md), decisión 7).

**Como chega a bash** (decisión 1). meiga escríbeo ao arrancar en `%LOCALAPPDATA%\meiga\meiga.bash`, ao lado de `meiga.ps1`, salvo se `shell_integration = false` apaga a integración, e dálles aos programas de todas as súas tabs, no contorno común, `MEIGA_BASH`, coa ruta de Windows do script, e `MEIGA_BASH/p` no `WSLENV`, para que WSL lla pase a Linux coma unha ruta de Linux: `C:\Users\ana\AppData\Local\meiga\meiga.bash` é `/mnt/c/Users/ana/AppData/Local/meiga/meiga.bash` ([Código › meiga › `integration.rs`](meiga.md#cratesmeigasrcintegrationrs) e [› `shells.rs`](meiga.md#cratesmeigasrcshellsrs); [Código › meiga-core › `environment.rs`](meiga-core.md#cratesmeiga-coresrcenvironmentrs)). Unha tab de WSL corre `wsl.exe --cd "~" -d <distribución>`, que arranca a shell do usuario coma shell de *login* (`-bash`): esta le o `~/.profile`, e o de Ubuntu le o `~/.bashrc`, onde a liña que engade o instalador, ao final, carga o script:

```bash
if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga
```

- **Fóra de meiga non fai nada:** sen `MEIGA_BASH`, con ela baleira ou cunha ruta que non se pode ler, `[ -r … ]` é falso, en silencio. Tampouco coa integración apagada: meiga quita entón o `MEIGA_BASH` que herdase doutro meiga, tamén do `WSLENV` (decisión 7).
- **`${MEIGA_BASH-}`** vale un texto baleiro se a variábel non existe, tamén cun `set -u` no `~/.bashrc`; e `. "$MEIGA_BASH"` carga o script na propia shell, coma `source`. `# meiga` é un comentario, para que se saiba de quen é a liña.
- **Carga sempre o script da versión de meiga que corre,** sen copias dentro de Linux, que quedarían vellas cando meiga o cambie ([ADR 0035 › Alternativas consideradas](../adr/0035-a-integracion-de-bash.md#alternativas-consideradas)).
- **Todas as tabs** levan `MEIGA_BASH`, e non só as de WSL (decisión 6): un `wsl` aberto desde unha tab de PowerShell ou de cmd tamén se integra.
- **Unha liña por distribución:** o instalador corre dentro de cada unha, e só cambia o seu `~/.bashrc`.

**O custo.** No estudo, ler o script desde o disco de Windows (`/mnt/c`, por 9p) facía que bash arrancase un 11 % máis tarde, e unha tab de WSL enteira, un 3 %. Cada *prompt* non lanza ningún proceso: o elemento de meiga só usa ordes da propia bash, sen `$(…)`, que crearía outra. Desde a 5.6, salvo nun cartafol debaixo dunha ligazón de Linux, onde lle pregunta a `pwd -P` o cartafol sen ela, nunha *subshell* ([`__meiga_physical`](#o-cartafol-sen-as-ligazóns-__meiga_physical)); e ao cargar, le `/proc/self/mounts` sen ningún proceso tampouco ([`__meiga_find_drives`](#onde-monta-wsl-as-unidades-__meiga_find_drives)).

O arquivo é só ASCII, e remata as súas liñas con LF: bash lería un CR ao final de cada liña coma parte da orde. Compróbao unha proba de `integration.rs`.

```bash
# The shell integration of meiga for bash in WSL (ADR 0035). meiga writes
# this file to %LOCALAPPDATA%\meiga, and gives the programs of its tabs its
# path in MEIGA_BASH, which WSL translates to a path of Linux. This line at
# the end of ~/.bashrc loads it in the tabs of meiga, and does nothing
# elsewhere, nor when the configuration of meiga turns the shell integration
# off:
#
#   if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga
#
# Run instead, as `bash "$MEIGA_BASH"`, it shows that line, and adds it if
# the user accepts.
#
# Loaded, it tells the terminal what the shell does, at each prompt:
#
#   ESC [ = 0 u                      the keys go as bash reads them, if a
#                                    program left the kitty keyboard protocol on
#                                    (ADR 0065)
#   ESC ] 133 ; D ; <code> ESC \     the last command ended, with this exit code
#   ESC ] 7 ; file://<host><path> ESC \  the folder, percent-encoded, without
#                                    the links of Linux in it (ADR 0042)
#   ESC ] 133 ; A BEL                the prompt starts
#   ESC ] 133 ; B ; meiga=bash BEL   the prompt ends, and the command is typed:
#                                    bash reads it, as the explorer of meiga
#                                    writes to it (ADR 0041); in WSL, with
#                                    ;wsl=<distribution>;mnt=<folder> after
#                                    it, percent-encoded: the distribution,
#                                    and where it mounts the drives of
#                                    Windows, if it mounts them (ADR 0042)
#   ESC ] 133 ; C BEL                the command runs, and its output starts
#   ESC ] 133 ; D ESC \              bash ended, also with Ctrl+D
#
# It needs bash 5.1, whose PROMPT_COMMAND can be an array: bash gives each of
# its elements the real $?, PIPESTATUS and $_, so the one of meiga goes last,
# after the ones of the user and of the themes, and wraps PS1 even if they
# rewrite it at each prompt. It starts no process at a prompt, but one in a
# folder below a link of Linux, for its folder without the link. In Git
# Bash, which gives folders of its own, it does nothing yet.
```

**A cabeceira** di para quen le o arquivo, que tamén queda no disco do usuario, que é, como o carga a liña do `~/.bashrc`, que fai executado, e que marcas escribe, na súa orde en cada *prompt*: D e o cartafol, antes do *prompt*; A, ao principio del, e B, ao final; e C cando corre unha orde. Desde a 5.5, di tamén que B leva `meiga=bash`, porque bash le o que se teclea despois del, e así lle escribe o explorador de meiga; e que, cando bash remata, tamén con Ctrl+D, escribe D, sen código e rematado en ST. Desde a 5.6, di que o cartafol vai sen as ligazóns de Linux que haxa nel; e que, en WSL, B leva despois `;wsl=<distribución>;mnt=<cartafol>`, codificadas coma o cartafol: a distribución, e onde monta as unidades de Windows, se as monta ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisións 1, 2 e 5). Desde o mantemento M10, que o primeiro é o que apaga o protocolo de teclado de kitty, para que as teclas lle cheguen a bash coma as le. D e o cartafol rematan en ST (`ESC \`), o final das secuencias OSC que pide o estándar; A, B e C, en BEL, por unha razón que explica o comentario de [`__meiga_prompt`](#en-cada-prompt-__meiga_prompt). A última parte di por que necesita bash 5.1, e as dúas regras para quen cambie o script: o elemento de meiga vai ao final do `PROMPT_COMMAND`, e non lanza ningún proceso nun *prompt*, desde a 5.6 salvo un nun cartafol debaixo dunha ligazón de Linux, para o seu cartafol sen ela. En Git Bash, que dá os cartafoles á súa maneira, coma `/c/Users/ana`, aínda non fai nada (decisión 4).

### Só bash: a garda das outras shells

```bash
# Only bash reads the rest. Loaded by another shell, it does nothing; run by
# one, as sh, it says to run it with bash. But zsh, which has the name of the
# file in $0 also when it loads it, does nothing either way.
if [ -z "${BASH_VERSION-}" ]; then
    if [ -z "${ZSH_VERSION-}" ]; then
        case $0 in
        *meiga.bash)
            # shellcheck disable=SC2016 # The variable, as the user types it.
            echo 'Run it with bash: bash "$MEIGA_BASH"' >&2
            exit 1
            ;;
        esac
    fi
    # shellcheck disable=SC2317 # Run under another name, return can fail.
    return 0 2>/dev/null || exit 0
fi
```

Coma di o comentario, o resto só o le bash: cargado por outra shell, non fai nada, e executado por unha, coma `sh`, di que se execute con bash; pero zsh non fai nada nin nun caso nin no outro. `${BASH_VERSION-}` só ten valor en bash, e `${ZSH_VERSION-}`, en zsh. Esta parte só usa a sintaxe de `sh` (`[ ]` e `case`), que entende calquera shell de POSIX, coma dash, o `sh` de Ubuntu:

- **Executado por outra shell,** coma `sh "$MEIGA_BASH"`, `$0` é a ruta do script, que remata en `meiga.bash`: di na saída de erros como executalo, con bash, e remata co 1. O comentario de ShellCheck (SC2016) di que `$MEIGA_BASH` vai tal cal, entre comiñas simples, porque é o que ten que teclear o usuario. Ao principio da 4.4, dash saía en silencio co 0, no `return` de fóra dunha función, que nel volta do arquivo coma se rematase ben; atopouse ao probalo (`018cd77`). Onde `sh` é o propio bash, coma en Fedora ou Arch, `BASH_VERSION` ten valor, e `sh "$MEIGA_BASH"` corre o instalador.
- **Cargado por outra shell,** con `.`, `$0` é o nome da shell, coma `sh` ou `-sh`, e `return 0` volta do arquivo sen facer nada.
- **Executado por outra shell co nome doutro arquivo,** o `case` non o recoñece, e vai tamén ao `return`, que pode fallar fóra dunha función, coma di o comentario para ShellCheck (SC2317, que cre que o resto da liña non se alcanza nunca): `2>/dev/null` cala o erro, e `exit 0` remata.
- **zsh**, coma di o comentario, ten en `$0` o nome do arquivo tamén cando o carga, e o `case` tomaría a carga por unha execución: o `exit 1` pecharía a shell do usuario. Por iso zsh vai sempre ao `return`, e o script nunca a remata. Executado por zsh, tampouco di nada: remata co 0. Ata `e3105c5`, o comentario dicía que outra shell que o executa o di, sen a excepción de zsh; atopouse ao documentalo.

### Executado: o instalador

```bash
# Run, not loaded: the installer.
if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
    # shellcheck disable=SC2016 # The line expands it when bash reads ~/.bashrc.
    line='if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga'
    bashrc=~/.bashrc
    if [[ $OSTYPE == msys* || $OSTYPE == cygwin* ]]; then
        echo 'meiga does not integrate Git Bash yet: nothing changed.'
        exit 1
    fi
    if [[ -f $bashrc ]] && grep -qxF -- "$line" "$bashrc"; then
        echo 'Your ~/.bashrc already loads the shell integration of meiga.'
        exit 0
    fi
```

Desde eiquí, o script é de bash, e usa a súa sintaxe, coma `[[ ]]`. **Executado, e non cargado** (decisión 2), coma di o comentario: nunha tab de WSL de meiga, `bash "$MEIGA_BASH"`. `BASH_SOURCE[0]` é o arquivo que le bash, e `$0`, o programa: executado, os dous son a ruta do script; cargado con `.`, `$0` é a shell, coma `-bash`.

- **`line`**, a liña do `~/.bashrc`, entre comiñas simples: `${MEIGA_BASH-}` e `$MEIGA_BASH` van tal cal, e expándeos bash cando le o `~/.bashrc`, coma di o comentario, para ShellCheck (SC2016), que avisaría de que non se expanden.
- **`bashrc`**: bash expande `~` nunha asignación: o cartafol persoal do usuario.
- **En Git Bash**, ou en Cygwin, onde `OSTYPE` empeza por `msys` ou por `cygwin`, dío, e remata co 1 sen cambiar nada (decisión 4).
- **Se a liña xa está**, dío, e remata co 0. `grep -qxF` busca a liña enteira (`-x`), coma un texto e non coma unha expresión regular (`-F`), porque leva `[`, `$` e `.`, e en silencio (`-q`); `--` remata as opcións. Só conta a liña exacta: cos espazos cambiados, ou cun CR ao final, coma a deixaría un editor de Windows, o instalador engadiríaa outra vez.

```bash
    echo 'With this line at the end of ~/.bashrc, bash tells meiga its folder, and'
    echo 'where its prompt and its commands are. Outside meiga, it does nothing.'
    echo
    echo "  $line"
    echo
    if ((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] < 501)); then
        echo "This bash is $BASH_VERSION: the line does nothing until bash 5.1."
        echo
    fi
    # A login shell, as the one of a tab of WSL, reads only the first of
    # ~/.bash_profile, ~/.bash_login and ~/.profile; the ~/.profile of Ubuntu
    # reads ~/.bashrc. Any mention of bashrc counts, also in a comment.
    for login in .bash_profile .bash_login; do
        if [[ -f ~/$login ]]; then
            if ! grep -q bashrc ~/"$login"; then
                echo "The tabs of WSL start with ~/$login, which does not read ~/.bashrc:"
                echo 'the line does nothing there until it does.'
                echo
            fi
            break
        fi
    done
```

**O que mostra.** Di o que fai a liña, e móstraa, con dous espazos diante. Despois, dous avisos, se fan falta:

- **bash máis vello ca o 5.1:** `BASH_VERSINFO` ten os números da versión, e `5.2` dá 502. Nel, a liña non fai nada, porque o script volta sen cargar (decisión 5).
- **Un arquivo de *login* que non le o `~/.bashrc`.** Coma di o comentario, unha shell de *login*, coma a dunha tab de WSL, le só o primeiro que exista de `~/.bash_profile`, `~/.bash_login` e `~/.profile`, e o `~/.profile` de Ubuntu le o `~/.bashrc`. O bucle mira os dous primeiros, nesa orde, e para no primeiro que existe (`break`): se non nomea `bashrc` (`grep -q`), as tabs de WSL non len o `~/.bashrc`, e a liña non fará nada nelas ata que o lea. Calquera mención conta, tamén nun comentario, coma di tamén o comentario: é unha suposición sinxela. O aviso nomea o arquivo desde o cartafol persoal (`~/`), desde `018cd77`. Se non existe ningún dos dous, bash le o `~/.profile`, e o instalador non di nada. Ata `e3105c5`, o comentario dicía que bash le o primeiro deses dous e o `~/.profile`, coma se lese os dous.

```bash
    printf 'Add it? [y/N] '
    read -r answer || answer=
    if [[ $answer != [yY]* ]]; then
        echo 'Nothing changed.'
        exit 1
    fi
    # On a line of its own, also after a last line without its end.
    if [[ -s $bashrc && -n $(tail -c 1 -- "$bashrc") ]]; then
        echo >>"$bashrc" || exit 1
    fi
    echo "$line" >>"$bashrc" || exit 1
    echo 'Added: the new tabs of meiga load it. To undo it, delete that line.'
    exit 0
fi
```

**A pregunta e a liña.** `printf` pregunta sen saltar de liña, para que a resposta vaia ao lado, e `[y/N]`, co `N` en maiúscula, di que, sen resposta, non. `read -r` le unha liña, sen tratar as barras invertidas; se a entrada remata sen ningunha, coma con Ctrl+D ou `</dev/null`, `read` falla, e a resposta queda baleira. Só unha resposta que empeza por `y` ou por `Y` (o patrón `[yY]*`), coma `y` ou `yes`, engade a liña; calquera outra, tamén a baleira, di que nada cambiou, e remata co 1.

- **Nunha liña propia**, coma di o comentario: se o `~/.bashrc` non está baleiro (`-s`), e o seu último byte non é un salto de liña, `echo` engade un antes. `tail -c 1` dá o último byte, e `$(…)` quítalle os saltos de liña do final: un arquivo que remata en LF dá un texto baleiro.
- **Ao final do arquivo** (`>>`), co seu salto de liña, e unha vez: se non existe, `>>` créao. Se non pode escribir, bash di por que, e o instalador remata co 1 (`|| exit 1`).
- **Ao rematar,** di que a cargan as tabs novas de meiga, e como desfacelo: borrando a liña. As tabs xa abertas non a cargan: só as novas, coma di a mensaxe. A xanela de meiga non cambia (decisión 2).

### Cargado: a garda e o estado

```bash
# Loaded: only in an interactive bash 5.1 or newer, of Linux, and once.
if [[ $- != *i* || -n ${__meiga_loaded-} || $OSTYPE == msys* || $OSTYPE == cygwin* ]] ||
    ((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] < 501)); then
    return 0
fi
__meiga_loaded=1
# The number of the command that bash would run next, at the last prompt: it
# only goes up when bash runs a command, right after it shows PS0.
__meiga_number=
# PS1 as meiga left it.
__meiga_wrapped=
```

**Cargado**, coma di o comentario, o script só fai algo nun bash interactivo de Linux, 5.1 ou máis novo, e unha vez; se non, `return 0` volta do arquivo, sen nada:

- **Interactivo:** `$-`, as opcións da shell, ten `i`. Un script de bash que lea o `~/.bashrc` non escribe *prompts*.
- **Unha vez:** `__meiga_loaded`, se a liña está dúas veces, ou se o usuario o carga a man despois. A variábel non se exporta: un bash lanzado dentro da tab cárgao outra vez, cos seus propios *prompts* e marcas.
- **De Linux:** en Git Bash e en Cygwin, nada (decisión 4).
- **bash 5.1**, co `PROMPT_COMMAND` en lista (decisión 5). `(( … ))` é unha expresión aritmética, e o `||` do final da liña segue na seguinte.

**O estado**, en variábeis globais da shell, que non se exportan, co nome de meiga e dous guións baixos diante, coma en `meiga.ps1`, para non chocar coas dun usuario: `__meiga_loaded`, que xa se cargou; `__meiga_number`, coma di o seu comentario, o número da orde que executaría bash despois, no último *prompt*, que só sobe cando bash executa unha, xusto despois de mostrar `PS0`, e baleiro ata o primeiro *prompt*: desde a 5.5, así sabe tamén [`__meiga_exit`](#ao-saír-__meiga_exit-e-a-trap-de-exit) se bash mostrou algún; e `__meiga_wrapped`, o `PS1` coma o deixou meiga. Con `set -u`, ler unha variábel que nunca se escribiu é un erro: por iso nacen baleiras eiquí, e o resto le as do usuario con `${…-}`.

### O cartafol nunha URL: `__meiga_encode`

```bash
# Percent-encodes $1, byte by byte, into __meiga_url: all but the letters
# and the digits of ASCII and / . _ ~ -, which a path of a URL can have as
# they are.
__meiga_encode() {
    local LC_ALL=C text=$1 safe encoded=
    while [[ -n $text ]]; do
        safe=${text%%[!a-zA-Z0-9/._~-]*}
        encoded+=$safe
        text=${text:${#safe}}
        if [[ -n $text ]]; then
            # The value of its first byte. musl gives the ones from 0x80 in
            # its C locale as 0xDF80 to 0xDFFF.
            printf -v safe %d "'$text"
            printf -v safe %%%02X "$((safe & 255))"
            encoded+=$safe
            text=${text:1}
        fi
    done
    __meiga_url=$encoded
}

__meiga_encode "$HOSTNAME"
__meiga_host=$__meiga_url
```

**`__meiga_encode`** codifica `$1` byte a byte, coma di o seu comentario, e deixa o resultado en `__meiga_url`: todo menos as letras e os díxitos de ASCII e `/ . _ ~ -`, que pode levar tal cal o camiño dunha URL, vai coma `%` e o valor do byte en hexadecimal, en maiúsculas. Así, un espazo é `%20`; un `%`, `%25`; `á`, os seus dous bytes de UTF-8, `%C3%A1`; e un ESC ou un BEL no nome dun cartafol, `%1B` e `%07`, que xa non poden cortar a secuencia OSC 7. O escáner de meiga descodifícao ([Código › meiga-core › `scanner.rs`](meiga-core.md#ler-o-texto-read-url_folder-decode-e-hex)).

- **`local LC_ALL=C`**, a localización C, mentres corre a función: bash trata o texto coma bytes, e o patrón, `${#safe}` e `${text:1}` contan bytes, e non caracteres. Ao rematar, `local` volta a deixar a localización do usuario.
- **O bucle:** `${text%%[!a-zA-Z0-9/._~-]*}` quita o sufixo máis longo que empeza por un byte que hai que codificar, e queda o principio que vai tal cal; `${text:${#safe}}`, o resto, que empeza por un byte que hai que codificar, se non está baleiro.
- **O valor do byte:** `printf %d "'…"`, cunha comiña diante, dá o valor do primeiro carácter do texto: na localización C de glibc, o do byte. Coma di o comentario, musl, a biblioteca de C de Alpine, dá os bytes desde 0x80 coma 0xDF80–0xDFFF, e un cartafol cun acento saía coma `%DFC3`, que non é UTF-8, e meiga non o lía: `& 255` colle só o byte. Atopouno a primeira revisión do código (`4b1291c`).
- **Sen procesos:** `printf -v` escribe nunha variábel, e o resultado vai noutra, `__meiga_url`, e non nun `$(…)`, que crearía unha subshell en cada *prompt*.

**O equipo** codifícase unha vez, ao cargar, desde `$HOSTNAME`, que pon bash, e queda en `__meiga_host`. Desde a 5.6, meiga xa non o compara co nome do seu equipo para saber se é un bash de WSL deste: abonda con que o B diga a distribución ([`__meiga_b`](#o-que-di-o-b-__meiga_b)).

### As letras das unidades: `__meiga_letters`

```bash
# The letters of the drives, as WSL names the folders where it mounts them,
# and as meiga takes them: to go between brackets in a pattern, one by one,
# without ranges, which bash could read with other letters, as the
# collation of the locale orders them, without globasciiranges.
__meiga_letters=abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ
```

Desde `020f9c7`, na subfase 5.6 ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisións 2 e 5). **As letras das unidades**, coma di o comentario: as 52 de ASCII, en minúscula e en maiúscula. As montaxes levan a letra en maiúscula no dispositivo, coma `C:`, e WSL nomea en minúscula os cartafoles onde as monta, coma `/mnt/c`; e meiga toma unha ruta debaixo da raíz das unidades e de calquera letra, maiúscula ou minúscula, coma unha ruta desa unidade ([Código › meiga-core › `wsl.rs`](meiga-core.md#cratesmeiga-coresrcwslrs)). Van entre corchetes nos patróns de [`__meiga_find_drives`](#onde-monta-wsl-as-unidades-__meiga_find_drives) e de [`__meiga_physical`](#o-cartafol-sen-as-ligazóns-__meiga_physical), `[$__meiga_letters]`: unha calquera delas.

- **Unha a unha, sen rangos**, coma di tamén o comentario: un rango coma `[A-Za-z]` vai na orde na que a localización do usuario ordena as letras, salvo coa opción `globasciiranges`, que bash 5 acende por defecto; sen ela, nalgunhas localizacións collería tamén outras letras, coma as que levan acento. Cada letra escrita vale só por ela mesma.
- **Sen comiñas no patrón**: dentro de `[[ … == … ]]`, a variábel sen comiñas fai parte do patrón, e os corchetes de arredor collen un dos seus caracteres. Non leva ningún carácter que signifique algo dentro deles, coma `]`, `!`, `^` ou `-`.

### Onde monta WSL as unidades: `__meiga_find_drives`

```bash
# Where WSL mounts the drives of Windows, as /mnt/, the root of [automount]
# in /etc/wsl.conf, into __meiga_drives: the folder of the first mount of
# DrvFs in the mounts of the file $1, as /proc/self/mounts, that is in a
# folder named as its letter, as WSL mounts them: `C:\134 /mnt/c 9p
# rw,...,aname=drvfs;...` in WSL 2, or `C: /mnt/c drvfs ...` in WSL 1. Empty if
# there is none, as when wsl.conf turns automount off. It starts no
# process, and splits the lines as the mounts do, also if the user changed
# IFS.
__meiga_find_drives() {
    local device folder type options rest letter IFS=$' \t\n'
    __meiga_drives=
    if [[ ! -r $1 ]]; then
        return 0
    fi
    while read -r device folder type options rest; do
        if [[ $device != [$__meiga_letters]:* ]] ||
            [[ $type != drvfs && ($type != 9p || $options != *aname=drvfs*) ]]; then
            continue
        fi
        # The mounts write a space, a tab, a new line and a backslash in
        # octal.
        folder=${folder//\\040/ }
        folder=${folder//\\011/$'\t'}
        folder=${folder//\\012/$'\n'}
        folder=${folder//\\134/\\}
        letter=${device:0:1}
        if [[ ${folder##*/} == "${letter,,}" ]]; then
            __meiga_drives=${folder%/*}/
            return 0
        fi
    done <"$1"
}
__meiga_find_drives /proc/self/mounts
```

Desde a subfase 5.6 ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisión 2). **Onde monta WSL as unidades de Windows**, coma di o comentario: a primeira montaxe de DrvFs, o sistema de arquivos co que WSL monta as unidades, nun cartafol co nome da súa letra, coma `/mnt/c`, e o cartafol de enriba del, `/mnt/`. É a raíz de `[automount]` en `/etc/wsl.conf`, `/mnt/` se non di outra; pero o script non le ese arquivo, senón as montaxes de verdade, que dá `/proc/self/mounts` (ADR 0042, alternativas consideradas). Queda en `__meiga_drives`: baleira se non hai ningunha, coma cando `wsl.conf` apaga as unidades (`automount`), e entón o B non leva `mnt=`, e as rutas das unidades non teñen ruta en Linux.

- **Unha liña por montaxe**, cos seus campos separados por espazos: o dispositivo, o cartafol, o tipo, as opcións e dous números, que van en `rest`. `read -r` le cada liña e reparte os campos nas variábeis, todas `local`; `-r` deixa as barras invertidas tal cal, coma a de `C:\134`. Desde `020f9c7`, `IFS` tamén é `local`, co espazo, o tabulador e o salto de liña, os separadores que usa bash se non se lle din outros: `read` parte as liñas coma as escriben as montaxes, tamén se o usuario cambiou o `IFS`, coma di agora o comentario. Ata entón, cun `IFS=$'\n'` no `~/.bashrc`, a liña enteira ía ao dispositivo, e non atopaba ningunha unidade; atopouno a documentación do código. O arquivo é `$1`, e non sempre `/proc/self/mounts`: así o proba `check-bash.ps1` con outras montaxes. Un arquivo que non se pode ler (`-r`), coma un que non existe, deixa `__meiga_drives` baleira, sen ningún erro.
- **Só DrvFs**, coma di o comentario: o dispositivo empeza por unha letra e `:` (`[$__meiga_letters]:*`, con [`__meiga_letters`](#as-letras-das-unidades-__meiga_letters), desde `020f9c7`; ata entón, o rango `[A-Za-z]`), e o tipo é `drvfs`, en WSL 1, ou `9p` con `aname=drvfs` nas opcións, en WSL 2, que serve as unidades por 9P. As outras montaxes de 9P de WSL, coma `/usr/lib/wsl/drivers` (`aname=drivers`), e as carpetas compartidas montadas a man, cuxo dispositivo empeza por `\\`, saltan (`continue`).
- **Os escapes**, coma di o outro comentario: as montaxes escriben un espazo, un tabulador, un salto de liña e unha barra invertida en octal, `\040`, `\011`, `\012` e `\134`, para que ningún campo leve espazos. `${folder//…/…}` cambia cada un polo seu carácter; `$'\t'` e `$'\n'` son o tabulador e o salto de liña. A barra vai a última: un nome con `\040` de verdade, catro caracteres, chega coma `\134040`; cambiando primeiro a barra, quedaría `\040`, que despois sería un espazo.
- **Nun cartafol co nome da súa letra**, coma as monta WSL: a última parte do cartafol (`${folder##*/}`) ten que ser a letra do dispositivo en minúscula (`${letter,,}`), coma `/mnt/c` para `C:\134`. Unha montaxe de DrvFs feita a man noutro sitio, coma `/data`, non conta. A raíz é o cartafol de enriba, cunha `/` ao final (`${folder%/*}/`): `/mnt/` para `/mnt/c`, e `/` para `/c`. A primeira que casa remata a función (`return 0`).
- **Sen ningún proceso**, e coas liñas partidas coma as escriben as montaxes, coma di o comentario: `read` e as expansións son da propia bash. Chámase unha vez, ao cargar, co `/proc/self/mounts` do propio bash.
- **O que non distingue** (ADR 0042, consecuencias): unha montaxe de DrvFs feita a man nun cartafol co nome dunha letra, antes das de WSL en `/proc/self/mounts`, daría outra raíz. E co `.wslconfig` en `virtio9p` ou en `virtiofs`, WSL 2 monta as unidades cunha etiqueta, e non coa letra, coma dispositivo, e en `virtiofs` co tipo `virtiofs`: non atopa ningunha, e as unidades non teñen ruta en Linux. É un límite.
- `check-bash.ps1` compróbaa coas montaxes de WSL 2 e de WSL 1, nunha raíz `/`, cun espazo, cunha feita a man noutro sitio, sen ningunha e sen o arquivo; e, desde `020f9c7`, cun tabulador, un salto de liña e unha barra invertida no cartafol, e co `IFS=$'\n'` dun usuario ([As probas](#as-probas-de-meigabash)).

### O que di o B: `__meiga_b`

```bash
# What the mark B says after its letter: the shell (ADR 0041) and, in WSL,
# its distribution and where it mounts the drives of Windows,
# percent-encoded, with which the explorer of meiga turns the paths of
# Linux into the ones of Windows, and back (ADR 0042).
__meiga_b='133;B;meiga=bash'
if [[ -n ${WSL_DISTRO_NAME-} ]]; then
    __meiga_encode "$WSL_DISTRO_NAME"
    __meiga_b+=";wsl=$__meiga_url"
    if [[ -n $__meiga_drives ]]; then
        __meiga_encode "$__meiga_drives"
        __meiga_b+=";mnt=$__meiga_url"
    fi
fi
```

Desde a 5.6 ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisións 1 e 2). **O que di a marca B despois da súa letra**, coma di o comentario: a shell, `meiga=bash` ([ADR 0041](../adr/0041-as-accions-do-explorador.md)), e, en WSL, a súa distribución e onde monta as unidades de Windows, codificadas, coas que o explorador de meiga traduce as rutas de Linux ás de Windows, e ao revés. Faise unha vez, ao cargar, coma o equipo, e [`__meiga_prompt`](#en-cada-prompt-__meiga_prompt) pono no `PS1`.

- **En WSL**, `WSL_DISTRO_NAME` é o nome da distribución, coma `Ubuntu`, que WSL pon no contorno dos seus programas: con el, `;wsl=` e o nome; e, se [`__meiga_find_drives`](#onde-monta-wsl-as-unidades-__meiga_find_drives) atopou onde monta as unidades, `;mnt=` e ese cartafol. `${WSL_DISTRO_NAME-}` non falla con `set -u`. `+=` engade ao final do texto.
- **Sen `WSL_DISTRO_NAME`**, o B é o da 5.5, `133;B;meiga=bash`: un bash de Linux fóra de WSL, ou un despois de `su -`, que baleira o contorno. Entón o explorador non lle escribe, e o panel abre no cartafol persoal de Windows, coma antes da 5.6 (ADR 0042, decisión 1).
- **Codificadas** con [`__meiga_encode`](#o-cartafol-nunha-url-__meiga_encode), coma o cartafol: `/mnt/` vai tal cal, e un nome cun espazo, coma o `Ubuntu x` de `check-bash.ps1`, vai coma `Ubuntu%20x`. Así, ningunha leva un `;`, que cortaría a opción, nin nada que bash expanda no `PS1`, coma `$`. O escáner de meiga le `wsl=` e `mnt=`, a primeira de cada unha, descodificadas ([Código › meiga-core › `scanner.rs`](meiga-core.md#cratesmeiga-coresrctermscannerrs)).
- **Un B cunha distribución** é un bash de WSL deste equipo, en calquera tab, tamén dentro dunha PowerShell, dunha cmd ou doutra distribución: meiga xa non compara o equipo do OSC 7 co seu, o `COMPUTERNAME`, de 15 caracteres, cando WSL dá o nome de DNS, de ata 64, ou o de `wsl.conf` (ADR 0042, decisión 1).

### O cartafol sen as ligazóns: `__meiga_physical`

```bash
# The folder of the shell for OSC 7, into __meiga_folder: $PWD without the
# links of Linux in it, as pwd -P gives it, which Windows cannot follow
# through the share of WSL, as ~/code to /mnt/c/Users/ana/code (ADR 0042).
# It looks at each folder of $PWD, without a process, down to where WSL
# mounts a drive, a letter in the folder of the drives, below which Windows
# follows its own links; and only below a link, it asks pwd -P, in a
# subshell.
__meiga_physical() {
    local rest=${PWD#/} folder=
    __meiga_folder=$PWD
    while [[ -n $rest ]]; do
        folder+=/${rest%%/*}
        if [[ -n $__meiga_drives && $folder == "$__meiga_drives"[$__meiga_letters] ]]; then
            return 0
        fi
        if [[ -L $folder ]]; then
            __meiga_folder=$(builtin pwd -P 2>/dev/null) || __meiga_folder=
            if [[ -z $__meiga_folder ]]; then
                __meiga_folder=$PWD
            fi
            return 0
        fi
        if [[ $rest != */* ]]; then
            return 0
        fi
        rest=${rest#*/}
    done
}
```

Desde a 5.6 ([ADR 0042](../adr/0042-as-rutas-de-wsl.md), decisión 5). **O cartafol da shell para OSC 7**, coma di o comentario: `$PWD` sen as ligazóns de Linux que haxa nel, coma o dá `pwd -P`, porque Windows non as pode seguir polo recurso de WSL: `~/code`, unha ligazón a `/mnt/c/Users/ana/code`, é `C:\Users\ana\code`, e `\\wsl.localhost\Ubuntu\home\ana\code` non se abriría. Queda en `__meiga_folder`. O panel abre no cartafol de verdade, e o nome da tab e as súas copias van tamén con el; `$PWD`, o que mostra o *prompt* do usuario, segue coa ligazón.

- **Parte a parte**, sen ningún proceso: `rest` é `$PWD` sen a primeira `/`, e `folder`, o camiño ata agora. Cada volta engade a `folder` a parte seguinte, ata a primeira `/` de `rest` (`${rest%%/*}`), e quítaa de `rest` (`${rest#*/}`). Despois da última, a que non ten `/` detrás, remata, e o cartafol é `$PWD` tal cal; en `/`, `rest` está baleira, e tamén.
- **Ata a montaxe dunha unidade**, unha letra no cartafol das unidades, coma di o comentario: un `folder` que é a raíz das unidades e unha letra, coma `/mnt/c`, remata, co cartafol tal cal. Na comparación, a raíz vai entre comiñas, tal cal, e `[$__meiga_letters]` é unha das letras de [`__meiga_letters`](#as-letras-das-unidades-__meiga_letters), coma as toma meiga, que só traduce á súa unidade unha ruta debaixo da raíz e dunha letra ([Código › meiga-core › `wsl.rs`](meiga-core.md#cratesmeiga-coresrcwslrs)). Debaixo, o cartafol está nunha unidade de Windows, e Windows segue as súas propias ligazóns, as *junctions* e as ligazóns simbólicas de Windows. Sen raíz, mira todas as partes. Ata `020f9c7`, abondaba un carácter calquera (`?`): debaixo doutro, coma `/mnt/1`, que meiga non toma por unha unidade, non miraba as ligazóns, e o panel ía polo 9P a un cartafol debaixo dunha ligazón, que o 9P non segue; atopouno a documentación do código. `check-bash.ps1` compróbao desde entón: debaixo de `c`, no cartafol das unidades, o cartafol vai tal cal, coa ligazón, e debaixo de `1`, sen ela.
- **Unha ligazón**: `[[ -L … ]]` mira se esa parte é unha ligazón simbólica, sen ningún proceso. Só mira a última parte dun camiño, e segue as ligazóns das de antes: por iso mira parte a parte, e a primeira ligazón que atopa remata. Só entón lle pregunta a `pwd -P` o cartafol sen ligazóns, nunha *subshell* (`$(…)`): un proceso, coma di o comentario. `builtin` corre o `pwd` da propia bash, e non unha función ou un alias do usuario con ese nome. Se falla, coma nun cartafol que xa non existe, `2>/dev/null` cala o erro, e o cartafol é `$PWD` tal cal.
- **O custo**: unha comprobación por parte do cartafol, ata a montaxe dunha unidade; e un proceso en cada *prompt*, só nun cartafol debaixo dunha ligazón. `pwd -P` en todos os *prompts* lanzaría un proceso en cada un (ADR 0042, alternativas consideradas).

### En cada *prompt*: `__meiga_prompt`

```bash
# The last element of PROMPT_COMMAND.
__meiga_prompt() {
    local code=$? number='\#'
    number=${number@P}
    printf '\e[=0u'
    # Only after a command, which made the number go up: not after an empty
    # line, a comment, Ctrl+C or a line with a syntax error.
    if [[ -n $__meiga_number && $number != "$__meiga_number" ]]; then
        # shellcheck disable=SC1003 # \e\\ is ESC \, which ends the sequence.
        printf '\e]133;D;%s\e\\' "$code"
    fi
    __meiga_number=$number
    if [[ -n ${PWD-} ]]; then
        __meiga_physical
        __meiga_encode "$__meiga_folder"
        # shellcheck disable=SC1003
        printf '\e]7;file://%s%s\e\\' "$__meiga_host" "$__meiga_url"
    fi
```

O elemento de meiga do `PROMPT_COMMAND`, coma di o comentario, que bash executa antes de cada *prompt*:

- **`code`**, o código da última orde, primeiro, antes de que cambie. Desde bash 5.1, cada elemento do `PROMPT_COMMAND` recibe o `$?` de verdade, aínda que un anterior falle.
- **`number`**, o número de orde: `\#` dun *prompt*, que `${number@P}` expande coma se fose un *prompt* (desde bash 4.4). Ese número só sobe cando bash executa unha orde, despois de `PS0`.
- **`printf '\e[=0u'`**, desde o mantemento M10 ([ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md), decisión 7): a orde que apaga o protocolo de teclado de kitty, se un programa que o pediu morreu sen apagalo. readline, o editor de liñas de bash, non entende o protocolo: Ctrl+C, por exemplo, chegaríalle coma `ESC [ 99 ; 5 u`, e non coma 0x03. Vai despois de gardar `$?` en `code`, e sempre, tamén no primeiro *prompt* e sen ningunha orde. Coma D e o cartafol, escríbeo `printf`, fóra do `PS1`: non ocupa sitio nel, e non necesita `\[ \]`.
- **D, a orde rematou** (decisión 3), co código, só despois dunha orde, coma di o comentario: se o número subiu desde o *prompt* anterior. Nin despois dunha liña baleira, nin dun comentario, nin de Ctrl+C, nin dunha liña cun erro de sintaxe, que non executan nada; nin no primeiro *prompt*, sen número anterior. Coma en `meiga.ps1`, onde leva a conta `Running`. `printf` escribe a marca, con `\e]` diante e `\e\\`, ESC `\`, detrás; o comentario para ShellCheck (SC1003) di que `\e\\` é ESC `\`, e non un intento de escapar unha comiña simple.
- **O cartafol**, en OSC 7 (decisión 3), en cada *prompt*, tamén se non cambiou: `file://`, o equipo e o cartafol, codificados. Desde a 5.6, o cartafol é o de [`__meiga_physical`](#o-cartafol-sen-as-ligazóns-__meiga_physical), `$PWD` sen as ligazóns de Linux; ata entón, `$PWD` tal cal. `${PWD-}` non falla con `set -u`, e sen cartafol non se di nada.

```bash
    # The prompt between A and B, unless it already writes them, again if a
    # theme rewrote it: then its B says no shell, and the explorer of meiga
    # does not write to it. \[ and \] tell readline that they take no room.
    # The marks that go in PS1 and PS0 end with BEL: bash expands these
    # strings after it decodes them, and the backslash of ESC \ would quote
    # what follows. In PS1, without line editing, where \[ and \] give
    # nothing, the start of the prompt of the user: with \W, the $ that bash
    # quoted in the name of a folder, which would run as a command.
    if [[ ${PS1-} != "$__meiga_wrapped" ]]; then
        local start='\[\e]133;A\a\]' end='\[\e]'"$__meiga_b"'\a\]'
        if [[ ${PS1-} == *']133;A'* ]]; then
            start=
        fi
        if [[ ${PS1-} == *']133;B'* ]]; then
            end=
        fi
        PS1=$start${PS1-}$end
        __meiga_wrapped=$PS1
    fi
```

**A e B arredor do `PS1`** (decisión 3), coma di o comentario: se o `PS1` non é o que deixou meiga no *prompt* anterior (`__meiga_wrapped`), porque é o primeiro, ou porque un tema, coma starship ou oh-my-posh, o reescribiu, envólveo outra vez, con A diante e B detrás. Se xa as escribe, coma un *prompt* coa receita do Windows Terminal, ou o dunha bash de fóra que exporta o `PS1`, non as repite: cada marca, unha vez por *prompt*. `__meiga_wrapped` garda o resultado, e un *prompt* co mesmo `PS1` non fai nada. Desde a 5.5, o B de meiga leva a opción `meiga=bash`, que di que o escribiu a integración de meiga en bash ([ADR 0041](../adr/0041-as-accions-do-explorador.md), decisión 1): o explorador escribe despois del o `cd` coas comiñas de bash. Desde a 5.6, o texto do B é o de [`__meiga_b`](#o-que-di-o-b-__meiga_b), que en WSL leva tamén a distribución e a raíz das unidades: `end` xunta as comiñas simples do principio e do final, que deixan os códigos tal cal, e a variábel no medio, entre comiñas dobres, que se expande ao envolver o `PS1`; codificado, o seu texto non ten nada que bash expanda despois, ao mostrar o *prompt*. Un `PS1` que xa escribe o seu propio B queda con el, coma di agora o comentario: ese B non di ningunha shell, e o explorador non lle escribe. Basta `]133;B` para que conte coma un B, tamén con outras opcións.

- **`\[` e `\]`**, coma di o comentario, dinlle a readline, o editor de liñas de bash, que o que vai entre eles non ocupa sitio: sen eles, contaría os bytes das marcas no ancho do *prompt*, e o cursor e as liñas longas irían mal.
- **Rematadas en BEL** (`\a`), e non en ST, coma explica o comentario. bash decodifica primeiro os códigos do `PS1` e de `PS0`, coma `\e`, `\\` ou `\W`, e despois expande o resultado coma un texto entre comiñas dobres, cos seus `$` e as súas ordes, `$(…)`: por iso, `\w` e `\W` escapan cunha barra invertida o `$` do nome dun cartafol ([Tecnoloxías › A integración de bash noutros programas](../tecnoloxias.md#71-a-integración-de-bash-noutros-programas)). A barra invertida de ST escaparía o que vai detrás. Coa edición de liña, detrás vai o 0x02 de `\]`, e non escapa nada. Pero sen ela, con `bash --noediting`, con `set +o emacs` ou na shell de Emacs, `\[` e `\]` non dan nada, e detrás de A vai o principio do *prompt* do usuario: cun `\W`, a barra de A escapaba a barra coa que bash escapa o `$` do cartafol, e un cartafol chamado `$(orde)`, coma o dun repositorio clonado, executaba esa orde en cada *prompt*. Igual co que o usuario engade despois de B. Atopouno a segunda revisión do código: ata entón, A e B remataban en ST.
- **D e o cartafol** seguen en ST: escríbeos `printf`, e bash non os expande.
- **`PS1=$start${PS1-}$end`**: as marcas e o *prompt* do usuario, xuntos. As comiñas simples de `start` e `end` deixan os códigos tal cal, e bash decodifícaos ao mostrar o *prompt*.

```bash
    # C after PS0, which bash writes before it runs a command, also when a
    # theme set it. Not with \[ and \], which bash would write. With ESC \,
    # the backslash at the end of PS0 would quote the $ of what another tool
    # adds after it, as the hook of bash-preexec.
    if [[ ${PS0-} != *']133;C'* ]]; then
        PS0=${PS0-}'\e]133;C\a'
    fi
}
```

**C ao final de `PS0`** (decisión 3), coma di o comentario. bash mostra `PS0`, desde a 4.4, despois de ler unha orde e antes de executala, na saída de erros: non para unha liña baleira, un comentario, Ctrl+C ou un erro de sintaxe. C vai ao final, despois do que escriba o `PS0` do usuario, se ten un, e ponse outra vez no seguinte *prompt* se un tema o cambiou, salvo que xa a teña.

- **Sen `\[ \]`**, coma di o comentario: `PS0` non pasa por readline, e bash escribiría os bytes 0x01 e 0x02, coma pasa coa receita do Windows Terminal ([ADR 0035 › Alternativas consideradas](../adr/0035-a-integracion-de-bash.md#alternativas-consideradas)).
- **Rematada en BEL**, coma di o comentario: con ST, a barra invertida do final de `PS0` escaparía o `$` do que outra ferramenta lle engade despois, coma o gancho de bash-preexec, que usa atuin, e que entón non se executaba e saía escrito antes de cada orde. Atopouno a primeira revisión do código (`4b1291c`).
- **`PS0=${PS0-}'\e]133;C\a'`**: o `PS0` que había, ou ningún, e a marca, cos seus códigos tal cal, que bash decodifica ao mostralo.

### O elemento de meiga no `PROMPT_COMMAND`

```bash
PROMPT_COMMAND+=(__meiga_prompt)
```

**O elemento de meiga**, ao final do `PROMPT_COMMAND` (decisión 5): se non había ningún, o `PROMPT_COMMAND` pasa a ser unha lista cun elemento; se era un texto, coma `PROMPT_COMMAND='history -a'`, bash convérteo nunha lista, co texto de primeiro elemento, que segue correndo antes; e, se xa era unha lista, vai ao final. Coa liña ao final do `~/.bashrc`, vai despois dos do usuario e dos temas, e envolve o `PS1` que acaban de escribir: un tema que se cargue despois e se poña tamén ao final, en cambio, iría detrás de meiga, e o seu `PS1` quedaría sen marcas. Nun bash máis vello ca o 5.1, o `PROMPT_COMMAND` só é un texto, e meiga tería que ir primeiro e repoñer o `$?` e o `$_`, e o `PIPESTATUS` perderíase: por iso o script non fai nada nel ([ADR 0035 › Alternativas consideradas](../adr/0035-a-integracion-de-bash.md#alternativas-consideradas)). Ata a 5.4, era a última liña do script, e a sección chamábase «A última liña»; desde a 5.5, despois dela van a función e a *trap* do fin.

### Ao saír: `__meiga_exit` e a *trap* de EXIT

```bash
# D when bash ends, without a code, as a command that ended: the B of its
# last prompt no longer says that bash reads what is typed, also when it
# leaves with Ctrl+D, which runs no command, nor PS0 (ADR 0041). Only once
# it showed a prompt: not a bash that runs a command and ends, as bash -ic,
# whose output may be captured. Then the trap of EXIT that bash already
# had, which still gets the real $?: as the condition of an if, where
# neither errexit nor a trap of ERR acts on the code that it gives back.
__meiga_exit() {
    local code=$?
    if [[ -n $__meiga_number ]]; then
        # shellcheck disable=SC1003 # \e\\ is ESC \, which ends the sequence.
        printf '\e]133;D\e\\'
    fi
    return "$code"
}
__meiga_trap=$(trap -p EXIT)
if [[ -n $__meiga_trap ]]; then
    # As trap -p quotes it: trap -- '<the command>' EXIT.
    __meiga_trap=${__meiga_trap#'trap -- '}
    eval "__meiga_trap=${__meiga_trap%' EXIT'}"
fi
trap 'if __meiga_exit; then eval "$__meiga_trap"; else eval "$__meiga_trap"; fi' EXIT
```

Desde a subfase 5.5 ([ADR 0041](../adr/0041-as-accions-do-explorador.md), decisión 1). **D cando bash remata**, sen código, coma unha orde que rematou, coma di o comentario: o B do seu último *prompt* xa non di que bash le o que se teclea. Sen el, ao saír con Ctrl+D, que non corre ningunha orde nin `PS0`, e polo tanto non escribe C, o B quedaba coma a última marca da tab: un bash lanzado desde unha cmd que despois seguía cun programa parecía o bash no seu *prompt*, e o explorador escribiríalle a ese programa un `cd` de bash. Atopouno a terceira revisión do código, en `61da4ed`. Con `exit`, que si corre coma unha orde, o C xa dicía que corría algo; o D di agora tamén que rematou.

- **`__meiga_exit`** garda primeiro o código co que remata bash, `$?`, antes de que cambie, e devólveo ao final (`return "$code"`), para a *trap* do usuario. Escribe D, rematado en ST, coma o D de cada orde, pero sen código, coma di o comentario. O comentario para ShellCheck (SC1003) é o de `__meiga_prompt`.
- **Só despois dun *prompt***, coma di o comentario, desde `fd196d7`: `__meiga_number` só ten valor desde o primeiro *prompt* ([A garda e o estado](#cargado-a-garda-e-o-estado)). Un bash interactivo que corre unha orde e remata, coma `bash -ic '…'`, carga o script, pero non mostra ningún *prompt*: un D ao final iría na súa saída, que pode recoller quen o chama, coma en `out=$(bash -ic …)`, ou no terminal mentres segue a orde que o lanzou. Atopouno a cuarta revisión do código: ata entón, escribíao sempre.
- **A *trap* que tiña o usuario**, coma di o comentario: `trap -p EXIT` dá a que había ao cargar o script, coma o texto da orde que a poñería outra vez, `trap -- '<a orde>' EXIT`, coma di o outro comentario, coa orde entre comiñas simples, e cada apóstrofo dela coma `'\''`. O script quítalle `trap -- ` do principio e ` EXIT` do final, e `eval` asigna o que queda, entre as súas comiñas: `__meiga_trap` garda a orde tal cal. Sen *trap*, `trap -p` non dá nada, e a variábel queda baleira. `$(…)` crea unha subshell, pero só unha vez, ao cargar o script; e nela, que só leva `trap`, bash dá as *traps* da shell de fóra, coma permite POSIX.
- **A *trap* de meiga**: `__meiga_exit` coma a condición dun `if`, e nas dúas ramas a *trap* do usuario, con `eval`. Na condición dun `if`, nin `set -e` (*errexit*) nin unha *trap* de ERR actúan sobre o código que devolve a función, coma di o comentario: un `set -e` do usuario remataría a *trap* antes da súa, e a súa *trap* de ERR correría outra vez, xa ao final. Nas dúas ramas, `$?` é o código da condición, o de `__meiga_exit`, o co que remata bash: a *trap* do usuario ve o `$?` de verdade. Atopouno tamén a cuarta revisión, en `fd196d7`: ata entón, `__meiga_exit; eval "$__meiga_trap"`, cun código que non era 0, remataba a *trap* con `set -e` antes da do usuario, e facía correr outra vez a de ERR.
- **Antes da do usuario**, que corre despois do D. A *trap* do usuario ten que estar posta antes de cargar o script, coma no `~/.bashrc`, onde a liña vai ao final: unha que se poña despois substitúe a de meiga, e bash xa non escribe o D ao saír. Queda así: encadeala outra vez en cada *prompt* custaría un subproceso, o de `$(trap -p EXIT)`, nun *prompt* no que meiga non lanza ningún, por un caso raro ([ADR 0041 › Alternativas consideradas](../adr/0041-as-accions-do-explorador.md#alternativas-consideradas)). Atopouse ao documentalo.

### As probas de `meiga.bash`

As seis probas de integración de `meiga-win`, cinco ata o mantemento M10, corren o bash de WSL de verdade, coa liña de comandos dunha tab de meiga, no ConPTY de meiga e co contorno que lle dá meiga, coa liña do instalador: o cartafol, tamén cun espazo, un acento e un `%`, e as marcas de cada orde, co seu código, sen C nin D despois de Ctrl+C; sen `MEIGA_BASH`, nada; desde a 5.5, o D do fin, tamén con Ctrl+D, e o `cd` do explorador a cartafoles de Windows, coa liña do *prompt* sen tocar ata que se teclea, e, desde `1ac6a30`, as rutas dos seus arquivos entre as comiñas do explorador; e, desde a 5.6, o `cd` do explorador aos cartafoles de Linux da súa distribución polas súas rutas de Windows, cos nomes que Windows non deixa, tamén por `\\wsl$`, e debaixo dunha ligazón de Linux, onde o cartafol que di vai sen ela; e, desde o mantemento M10, unha orde que deixa acendido o protocolo de teclado de kitty, que o *prompt* seguinte apaga. Esperan o B con `meiga=bash`, e, desde a 5.6, coa distribución e a raíz onde WSL monta as unidades por defecto, `mnt=/mnt/`: nunha distribución cuxo `/etc/wsl.conf` as monte noutro cartafol, ou non as monte, fallan, coma di o comentario do seu arquivo. É un límite das probas (ADR 0042, consecuencias). Sen WSL, coma na CI, ou sen bash 5.1 ou máis novo, no que o script non fai nada, din por que non hai nada que comprobar, e pasan ([Código › meiga-win › `tests/wsl.rs`](meiga-win.md#cratesmeiga-wintestswslrs)). [`check-bash.ps1`](ferramentas.md#toolscheck-bashps1) corre bash interactivas de verdade co script, en WSL en local, e no bash de Linux na CI, despois de ShellCheck, en oito casos: o cartafol e as marcas, desde o mantemento M10 despois do que apaga o protocolo de teclado de kitty, tamén cun `printf` coma o de musl; os `PROMPT_COMMAND` do usuario, e, desde a 5.5, unha *trap* de EXIT do usuario, cun apóstrofo, que corre despois do D co `$?` de verdade, tamén cando `set -e` remata a shell, e unha de ERR, que corre unha vez por cada orde que falla, e non outra vez ao final; os temas, os `PS0` e un *prompt* sen edición de liña, e, desde a 5.5, un *prompt* co seu propio B, que non di ningunha shell; `set -u`, `promptvars` apagado, dúas cargas e un bash dentro doutro; onde non fai nada, tamén en `sh`, salvo onde `sh` é o propio bash, e, desde a 5.5, que un `bash -ic`, que non mostra ningún *prompt*, non escribe D ao final; o instalador; a liña; e, desde a 5.6, WSL: onde monta as unidades, coas montaxes de WSL 2 e de WSL 1, nunha raíz `/`, cun espazo, cunha feita a man noutro sitio, que non conta, sen ningunha e sen o arquivo, e, desde `020f9c7`, cun tabulador, un salto de liña e unha barra invertida no cartafol, e co `IFS=$'\n'` dun usuario; o B coa distribución de `WSL_DISTRO_NAME`, `Ubuntu x`, codificada, en calquera bash; e, debaixo dunha ligazón, o cartafol sen ela en OSC 7, mentres `$PWD` a garda; e, desde `020f9c7`, que debaixo do cartafol dunha unidade, unha letra no cartafol das unidades, onde Windows segue as ligazóns, o cartafol vai tal cal, e debaixo doutro, coma un díxito, sen elas. Desde a 5.5, as súas marcas esperan o B con `meiga=bash`, e, ao final de cada sesión, o C da última orde, coma `exit`, e o D do fin; e, desde a 5.6, en WSL, o B coa distribución e `mnt=/mnt/`: nunha distribución que monte as unidades noutro cartafol, falla, coma di o seu comentario desde `020f9c7`. [`check-shell.ps1`](ferramentas.md#toolscheck-shellps1) comproba que `meiga.exe` escribe o script tal cal, e a súa ruta no contorno das tabs, e, con WSL, se a shell do usuario é bash 5.1 ou máis novo, que o bash dunha tab de WSL o carga desde `MEIGA_BASH`. Desde a 5.6, [`check-explorer.ps1`](ferramentas.md#toolscheck-explorerps1), con WSL, e desde `d84cf23` só se a primeira distribución ten bash 5.1 ou máis novo, abre o panel dunha xanela de `meiga.exe` nun bash de WSL de verdade co script, no cartafol do bash, navega polos cartafoles de Linux ata unha unidade de Windows, e leva o bash a eles; supón tamén `/mnt/`. E unha proba de `integration.rs` comproba que o script remata as liñas con LF ([Código › meiga › `integration.rs`](meiga.md#cratesmeigasrcintegrationrs)). Na 4.4, vinte e seis copias do script, cada unha cun erro feito a propósito, fallaron cada unha na comprobación de `check-bash.ps1 -Script` que se esperaba, e a copia sen erros pasou. Entre elas, dúas desfán os arranxos da primeira revisión; dúas voltan poñer ST só en A ou só en B, coma antes da segunda revisión, e fallan no caso 3, coma o script de antes dela; e unha, desde `e3105c5`, só acepta unha letra coma resposta, `[[ $answer != [yY] ]]`, e falla co `Yes` do caso 6.

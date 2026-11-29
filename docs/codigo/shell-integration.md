# Código › `shell-integration` (os scripts das shells)

> Estado: subfase 4.3. Na 4.3, cmd non trouxo ningún script: meiga fai o seu `PROMPT` en `meiga-core`, e a introdución dío. Na 4.2 chegou `meiga.ps1`, a integración de PowerShell 7 e de Windows PowerShell.

O cartafol `shell-integration/` ten os scripts que fan que unha shell lle diga a meiga o seu cartafol e en que punto está, entre o seu *prompt* e a saída dunha orde, coas secuencias OSC que le o escáner da 4.1 ([Tecnoloxías › O cartafol e o prompt que di a shell](../tecnoloxias.md#68-o-cartafol-e-o-prompt-que-di-a-shell), [ADR 0007](../adr/0007-integracion-coa-shell.md)). Desde a 4.2 ten `meiga.ps1`, o de PowerShell; na 4.4 chegará o de bash.

cmd non ten ningún script eiquí, nin o necesita: non carga scripts ao arrancar, ao contrario ca PowerShell, e escribe cada *prompt* co texto da variábel `PROMPT`. Desde a 4.3, meiga fai en `meiga-core` un `PROMPT` co do usuario e as marcas que este aínda non escribe, A e o cartafol antes do *prompt* e B despois, e pono no contorno das tabs de cmd ([Código › meiga-core › `shell.rs`](meiga-core.md#cratesmeiga-coresrcshellrs), [ADR 0034](../adr/0034-a-integracion-de-cmd.md)).

Os scripts non son código de Rust, pero meiga lévaos dentro: `meiga.ps1` vai en `meiga.exe` con `include_str!`, que o escribe en `%LOCALAPPDATA%\meiga\meiga.ps1` ao arrancar ([Código › meiga › `integration.rs`](meiga.md#cratesmeigasrcintegrationrs)). Por iso cada cambio no script fai un `meiga.exe` novo, e o `.gitattributes` da raíz garda o arquivo con LF, coma todos os de texto: o script que leva `meiga.exe` é sempre o mesmo, se o repositorio se descarga en Windows ou noutro sistema ([Código › configuración do workspace](workspace.md#gitattributes-e-gitignore)).

## `meiga.ps1`

Desde a subfase 4.2: a integración de PowerShell 7 e de Windows PowerShell 5.1 ([ADR 0033](../adr/0033-a-integracion-de-powershell.md), [Tecnoloxías › A integración de PowerShell noutros programas](../tecnoloxias.md#69-a-integración-de-powershell-noutros-programas)). Envolve o `prompt` que deixaron os perfís do usuario, e `PSConsoleHostReadLine`, a función coa que PSReadLine le cada orde, e escribe as marcas de OSC 133 e o cartafol con OSC 9;9.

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
#   ESC ] 133 ; D ; <code> ESC \   the last command ended, with this exit code
#   ESC ] 133 ; A ESC \            the prompt starts
#   ESC ] 9 ; 9 ; "<folder>" ESC \ the folder, as Windows Terminal reads it
#   ESC ] 133 ; B ESC \            the prompt ends, and the command is typed
#   ESC ] 133 ; C ESC \            the command runs, and its output starts
#
# The prompt of the profiles and PSReadLine still see the real $? and
# $LASTEXITCODE. It uses no cmdlet that loads a module, which would make the
# first prompt come later. It needs the full language of PowerShell, for the
# methods that it calls: in constrained language, it does nothing.
```

**A cabeceira** di para quen le o arquivo, que tamén queda no disco do usuario, que é, quen o carga e como, e que marcas escribe, na súa orde: D, A e 9;9 antes do *prompt*, B ao final, e C cando corre unha orde. A última frase é unha regra para quen cambie o script: ningún cmdlet que cargue un módulo. Agás os do núcleo, coma `Set-StrictMode` ou `Get-History`, os cmdlets de PowerShell viven en módulos que se cargan a primeira vez que se usan: `Write-Host` e `Write-Error` cargan `Microsoft.PowerShell.Utility`, e `Test-Path`, `Microsoft.PowerShell.Management`. No estudo, un prototipo con `Write-Host` facía chegar o primeiro *prompt* un 16–17 % máis tarde en PowerShell 7, e un 48–55 % en Windows PowerShell; o script, un 9–12 % e un 13–15 %, medido na 4.2. Por iso tamén deixa para despois o que só se precisa despois: o texto do *prompt* de PowerShell, para o `[DBG]:` do depurador, e o `PromptText` de PSReadLine, que na carga facían chegar o primeiro *prompt* un 15 % e un 18–20 % máis tarde. A outra regra: o script chama a métodos de .NET, que a linguaxe restrinxida de PowerShell (*ConstrainedLanguage*) non deixa chamar, a que impoñen nalgúns equipos as políticas de control de aplicacións (AppLocker ou WDAC); alí, o script non fai nada, coma o de VS Code.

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
        $marks = ''
```

O `prompt` novo substitúe o do usuario, que queda en `$state.Prompt`. A primeira liña garda `$?`, antes de que cambie: é o resultado da orde que acaba de correr. `Set-StrictMode -Off` vale tamén eiquí, porque cada función toma o modo estrito do ámbito onde se chama, e o *prompt* chámase desde a sesión: entre outras, le `$PSDebugContext`, que fóra do depurador non existe, e en modo estrito fallaría.

`$LASTEXITCODE`, o código do último programa, non existe ata que corre o primeiro: ler `$LASTEXITCODE` sen máis fallaría en modo estrito, aínda que agora estea apagado, e non distinguiría entre unha variábel que vale `$null` e unha que non existe. `PSVariable.Get` devolve a variábel, ou `$null` se non existe; `$exit`, o seu valor. `[char]0x1b` é ESC: o `` `e `` de PowerShell 7 non existe en Windows PowerShell.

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
        "$text$esc]133;B$esc\"
    }
```

**O *prompt* do usuario.** Antes de chamalo, `__meiga-Fail` pon `$?` falso se a orde fallou, e `$LASTEXITCODE` aínda é o da orde: o *prompt* do usuario ve os dous coma sen o script. `Invoke()` devolve o seu texto. Despois, `$LASTEXITCODE` volta ao da última orde do usuario: un *prompt* que executa un programa, coma un que lle pregunta a git a rama, cambiaríao, e o usuario vería o código de git e non o da súa orde. Se `$LASTEXITCODE` non existía, non se crea.

**O `[DBG]:` do depurador.** Cando o depurador para nun punto de interrupción (`$PSDebugContext`), PowerShell pon `[DBG]: ` diante do seu *prompt*, só se a función `prompt` é a súa, e sábeo comparando o texto da función co de `InitialSessionState.DefaultPromptFunctionText` ([`debugger.cs`](https://github.com/PowerShell/PowerShell/blob/v7.7.0/src/System.Management.Automation/engine/debugger/debugger.cs#L1805-L1845)). Co envoltorio, a función xa non é a súa: o script compara o *prompt* dos perfís coma PowerShell, co mesmo texto, que é interno e se le por reflexión (`GetField` con `NonPublic, Static`), e se é el pon `[DBG]: ` diante, coma sen o script. Ese texto está tamén en Windows PowerShell 5.1. A comparación faise a primeira vez que para o depurador, e queda en `Default`: na carga, atrasaría o primeiro *prompt* de todas as tabs, e só fai falta no depurador.

**B, o *prompt* remata,** vai ao final do texto que devolve a función: PowerShell escríbeo despois do *prompt*, e PSReadLine colle a posición do cursor despois de escribilo, así que a marca non lle cambia a medida do texto.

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

As catorce probas de integración de `meiga-win` executan o script coas dúas PowerShell de verdade, no ConPTY de meiga e coa liña de ordes que lles dá meiga: as marcas de cada orde, o *prompt* do usuario e o seu modo estrito, unha carga dobre, un programa que PowerShell 7 converte nun erro, os erros que deteñen unha orde e as liñas que non se analizan, unha orde que falla sen erro, un perfil con `$ErrorActionPreference = 'Stop'`, o `PromptText` de PSReadLine, un *prompt* sen ordes que falla, o `[DBG]:` do depurador, a directiva Restricted, a linguaxe restrinxida, PowerShell sen PSReadLine e un lector de PSReadLine que falla ([Código › meiga-win › `tests/powershell.rs`](meiga-win.md#cratesmeiga-wintestspowershellrs)). `check-shell.ps1` compróbao nas tabs de `meiga.exe` ([Código › ferramentas › `check-shell.ps1`](ferramentas.md#toolscheck-shellps1)). E na 4.2, vinte e sete copias do script, cada unha cun erro feito a propósito, contra esas probas: fallaron vinte e seis. Sobreviviu unha, sen efecto que se poida ver: o `$?` que se lle devolve a PSReadLine, que só o usa para as súas suxestións.

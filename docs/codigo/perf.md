# Código › medición (`tools/perf/`)

> Estado: subfase 9.5. Na 9.5 chegaron os tres scripts da comparación co Windows Terminal ([ADR 0063](../adr/0063-que-se-publica.md)): [`compare.ps1`](#toolsperfcompareps1), que mide os dous terminais cos escenarios de carga; [`compare-report.ps1`](#toolsperfcompare-reportps1), que fai a táboa; e [`compare-rdp.ps1`](#toolsperfcompare-rdpps1), que o corre nunha sesión do Escritorio remoto dun *runner*. Na 9.3, [`measure.ps1`](#toolsperfmeasureps1) con `-Id` remata a medición en canto remataron todos os procesos que mide, en vez de agardar ata o final de `-Duration`: así, [`run-scenario.ps1 -Start`](escenarios.md#con--start) sabe axiña que o seu terminal rematou no medio. Os outros scripts non cambiaron. Na 9.2, o rexistro dos fotogramas de meiga ten dúas columnas máis, `composed` e `scrolled`, diante dos tempos e das zonas ([Código › meiga › `trace.rs`](meiga.md#cratesmeigasrctracers); [ADR 0060](../adr/0060-o-desprazamento-eficiente.md)): [`measure-explorer.ps1`](#toolsperfmeasure-explorerps1), que colle os campos pola súa posición, le agora os tempos e as zonas desde o final da liña, así que entende tamén o rexistro dun meiga de antes. Os outros scripts non cambiaron: [`measure-frames.ps1`](#toolsperfmeasure-framesps1) busca as columnas polo seu nome. Na 9.1 chegaron os tres arquivos dos perfís con WPR ([ADR 0059](../adr/0059-os-perfis.md)): [`profile.ps1`](#toolsperfprofileps1), que grava, nunha PowerShell 7.4 ou máis nova, elevada, e co perfil de WPR [`meiga.wprp`](#toolsperfmeigawprp), as mostras da CPU, os cambios de contexto e os fíos listos, coas súas pilas, mentres meiga, compilado co perfil `profiling` de Cargo, corre un escenario de carga da liña base nas súas tabs, ou arranca varias veces; e [`profile-report.ps1`](#toolsperfprofile-reportps1), que resume cada traza con xperf, sen elevación: a CPU do meiga gravado, a dos procesos de debaixo del, a do DWM e a da máquina enteira, a de meiga en modo usuario e en modo núcleo, por módulo e por función, exclusiva e inclusiva, as chamadas ao sistema que custan CPU e o que custa gravar as pilas. Os outros scripts non cambiaron. Na 8.7 os scripts non cambiaron. Na 8.6, [`measure-explorer.ps1`](#toolsperfmeasure-explorerps1) arranca meiga tamén con [`--draw-unseen`](meiga.md#cratesmeigasrcoptionsrs): desde entón, meiga non debuxa nada noutro escritorio virtual nin coa sesión bloqueada ou desconectada, que é cando mide con `-Away` ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 2); os outros scripts non cambiaron. Na 8.4 e na 8.5 os scripts non cambiaron. Na 8.3, [`measure-frames.ps1`](#toolsperfmeasure-framesps1) ten un modo novo, `gradient`, tamén en `all`: o texto de `text` sobre o degradado de lousa, que abre meiga con `--bench gradient`, para medir o que custa mesturar o texto cunha cor distinta en cada fila de píxeles ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4); fronte a `text`, un fotograma enteiro de texto custa un 31 % máis co degradado. Os outros scripts non cambiaron. Na 7.3, as dúas sesións de [`tools/perf/sessions/`](#toolsperfsessions) pasan á versión 2 de `session.toml` ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md), decisión 4), sen os puntos por polgada da xanela, `dpi`, así que meiga non a escala, e abre a mesma xanela ca na 7.2 (decisión 6); e as do *benchmark* do gardado da sesión, que vai co seu crate, gardan tamén os puntos por polgada da xanela e o persoal de Linux das tabs de Ubuntu. Os scripts non cambiaron. Na 7.2, meiga restaura ao arrancar a sesión do seu `LOCALAPPDATA` ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md)): `measure-startup.ps1` borra antes de cada arranque a sesión que gardou o anterior, para que todos empecen coma o primeiro, e, coa opción nova `-Session`, copia no seu sitio un `session.toml`, que meiga restaura en cada arranque, coma as dúas sesións novas de [`tools/perf/sessions/`](#toolsperfsessions), dunha tab e de trinta (decisión 10); `measure-explorer.ps1` borra tamén antes de cada arranque a sesión que gardou o anterior (decisión 11); e o comentario do `LOCALAPPDATA` propio de `measure-startup.ps1`, coma o de `run-scenario.ps1` ([Código › escenarios de carga](escenarios.md#run-scenariops1)), di que tamén evita que meiga restaure a sesión de quen mide. Os outros scripts non cambiaron. Na 7.1, `measure-startup.ps1` dálle a meiga tamén un `LOCALAPPDATA` propio, o mesmo en todos os arranques, para que garde alí a súa sesión, e non no `session.toml` de quen mide, e escriba alí os scripts da súa integración da shell, só no primeiro ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 13), e crea os dous cartafoles dentro do `try` que os borra; os outros scripts non cambiaron. Debaixo da táboa nómease tamén o *benchmark* novo do gardado da sesión, que vai co seu crate, coma o do escáner, e que non xulga o tempo. Da 6.1 á 6.5 os scripts non cambiaron. Na 5.7 chegou un script novo, `measure-explorer.ps1`, o kit da porta do explorador, que mide o panel do explorador de meiga da tecla ao fotograma, tamén polo 9P, e o que gasta meiga co panel quedo e despois de pechalo, coa sesión desconectada ou bloqueada; os outros scripts non cambiaron. Debaixo da táboa nómeanse tamén os *benchmarks* do filtro, da 5.3, e da busca, da 5.4, que faltaban, e os tres do explorador fallan desde a 5.7 cando pasan o seu orzamento, e os da listaxe e da busca tamén cando non atopan as súas entradas. Do M3 á 5.6 os scripts non cambiaron. Na 5.1 chegou un *benchmark* novo, o da lectura dos cartafoles, que mide código de `meiga-win`, e non un terminal: coma o do escáner, da 4.1, vai co seu crate, e nómease debaixo da táboa. No M3 os scripts non cambiaron, pero o que mide `measure-startup.ps1` xa non inclúe cargar o ConPTY nin crear a pseudoconsola e a shell, que fai o fío escritor da sesión ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md)). Na 2.9 e na 2.10 os scripts non cambiaron. No M2, `measure-startup.ps1` agarda 10 s máis a que remate meiga despois de pechar a súa xanela, porque meiga agarda antes de saír a que rematen as sesións das súas tabs; os outros scripts non cambiaron. Na 2.6, na 2.7 e na 2.8 os scripts non cambiaron. Na 2.5, `measure-startup.ps1` arranca meiga cun `APPDATA` baleiro, para que o `config.toml` de quen mide non cambie o resultado; os outros scripts non cambiaron. Na 1.10 os scripts non cambiaron: só chegou a ligazón ao ADR 0017.

Ferramentas para medir canto consome un terminal, sempre da mesma maneira. Non forman parte do programa: serven para comparar meiga co Warp e co Windows Terminal e para comprobar en cada fase que cumpre os orzamentos de rendemento; e, desde a subfase 9.1, os perfís, para ver en que gasta meiga a CPU. Os conceptos que se miden (tempo de CPU, ciclos, cambios de contexto, memoria privada…) explícanse en [Tecnoloxías › Medición do rendemento](../tecnoloxias.md#19-medición-do-rendemento), e os dos perfís, en [Tecnoloxías › Os perfís con WPR](../tecnoloxias.md#95-os-perfís-con-wpr).

| Arquivo | Para que |
|---|---|
| [`measure.ps1`](#toolsperfmeasureps1) | Medir un terminal e as partes de Windows que o poñen na pantalla, e gardar o resultado en CSV. |
| [`ProcessSnapshot.cs`](#toolsperfprocesssnapshotcs) | Ler dunha vez todos os procesos e fíos do sistema e facer as contas de cada grupo. Cárgao `measure.ps1`. |
| [`test-measure.ps1`](#toolsperftest-measureps1) | Comprobar que `measure.ps1` mide ben, con procesos que consomen unha cantidade coñecida. |
| [`measure-startup.ps1`](#toolsperfmeasure-startupps1) | Medir canto tarda meiga en abrir a súa xanela, tamén sobre unha sesión restaurada. |
| [`sessions/`](#toolsperfsessions) | As dúas sesións que restaura meiga en `measure-startup.ps1 -Session`: unha tab e trinta. |
| [`measure-frames.ps1`](#toolsperfmeasure-framesps1) | Medir canto custan a meiga e ao sistema os fotogramas parciais, os completos, os completos de texto e os de texto sobre un degradado. |
| [`measure-explorer.ps1`](#toolsperfmeasure-explorerps1) | Medir o panel do explorador de meiga da tecla ao fotograma, tamén polo 9P, e o que gasta meiga co panel quedo e despois de pechalo, fronte aos orzamentos do explorador, sen ninguén diante. |
| [`profile.ps1`](#toolsperfprofileps1) | Gravar con WPR un perfil de meiga mentres corre un escenario de carga nas súas tabs, ou mentres arranca. |
| [`profile-report.ps1`](#toolsperfprofile-reportps1) | Resumir os perfís con xperf: a CPU do meiga gravado, a dos procesos de debaixo del e a da máquina, e a de meiga, en modo usuario e en modo núcleo, por módulo e por función. |
| [`meiga.wprp`](#toolsperfmeigawprp) | O perfil de WPR que usa `profile.ps1`: as mostras da CPU, os cambios de contexto e os fíos listos, coas súas pilas. |
| [`compare.ps1`](#toolsperfcompareps1) | Comparar o que gastan meiga e o Windows Terminal cos escenarios de carga. |
| [`compare-report.ps1`](#toolsperfcompare-reportps1) | Facer unha táboa coas medicións de `compare.ps1`. |
| [`compare-rdp.ps1`](#toolsperfcompare-rdpps1) | Correr `compare.ps1` nunha sesión do Escritorio remoto, só nun *runner*. |

Os escenarios de carga (`scenarios/`) e os scripts que os usan (`run-scenario.ps1`, `gen-bigfile.ps1` e `test-scenarios.ps1`) explícanse en [Código › escenarios de carga](escenarios.md). Desde a 9.1, [`profile.ps1`](#toolsperfprofileps1) córreos tamén, nas tabs de meiga, mentres grava un perfil.

Os *benchmarks* de Rust, que miden partes do código de meiga e non un terminal, van cos seus crates: o do escáner, desde a 4.1, en [Código › meiga-core › `benches/scanner.rs`](meiga-core.md#cratesmeiga-corebenchesscannerrs); o da lectura dos cartafoles, desde a 5.1, en [Código › meiga-win › `benches/listing.rs`](meiga-win.md#cratesmeiga-winbencheslistingrs); o do filtro do explorador, desde a 5.3, en [Código › meiga-core › `benches/filter.rs`](meiga-core.md#cratesmeiga-corebenchesfilterrs); o da súa busca, desde a 5.4, en [Código › meiga-win › `benches/search.rs`](meiga-win.md#cratesmeiga-winbenchessearchrs); e o do gardado da sesión, desde a 7.1, en [Código › meiga-core › `benches/saved.rs`](meiga-core.md#cratesmeiga-corebenchessavedrs). Desde a 5.7, os tres do explorador saen co código 1, tamén na CI, cando pasan o orzamento da súa subfase; e os da listaxe e da busca, tamén cando non atopan as súas entradas, e xulgan tamén o 9P nunha máquina con WSL ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 7). O da sesión, coma o do escáner, non xulga o tempo, sen orzamento ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 14), pero sae co código 1 se o texto dunha sesión non se le coma esa sesión. [`measure-explorer.ps1`](#toolsperfmeasure-explorerps1) mide eses orzamentos no `meiga.exe` de verdade, da tecla ao fotograma.

## Como se reparte o traballo

```mermaid
sequenceDiagram
    participant M as measure.ps1
    participant W as Windows
    participant T as Tracker (C#)
    M->>M: busca o terminal e compila ProcessSnapshot.cs
    loop cada SampleInterval segundos
        M->>W: Take(): NtQuerySystemInformation
        W-->>M: todos os procesos e fíos (unha "fotografía")
        M->>T: Add(fotografía)
        T->>T: clasifica os procesos novos e suma o que usa cada grupo
    end
    M->>M: CPU, ciclos e espertares de cada grupo e proceso
    M->>M: táboa na consola e CSV en .perf\
```

- `measure.ps1`, en PowerShell, organiza a medición e escribe os resultados.
- `ProcessSnapshot.cs`, en C#, fai o traballo que se repite en cada fotografía: ler os procesos e os fíos, clasificalos nos grupos e sumar. Cada fotografía ten centos de procesos e miles de fíos. Unha primeira versión facía estas contas en PowerShell, e a propia medición gastaba unha boa parte dun núcleo; en C# custan uns milisegundos por fotografía. Unha ferramenta que mide o consumo debe consumir o mínimo, para non mesturar o seu custo co que mide.

## `tools/perf/measure.ps1`

Mide un terminal durante un tempo e informa, por grupos, da CPU, os ciclos, os espertares, a memoria e os fíos:

```powershell
.\tools\perf\measure.ps1 warp                                                # o Warp durante 60 s
.\tools\perf\measure.ps1 WindowsTerminal -Duration 120 -Label repouso-5-tabs
.\tools\perf\measure.ps1 -Id 1234 -Duration 30                               # un proceso concreto, polo seu PID
```

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-Name` | — | Nome do executábel do terminal, con ou sen `.exe`: `warp`, `WindowsTerminal`, `meiga`… Non distingue maiúsculas. É o primeiro parámetro, así que se pode escribir sen o nome. |
| `-Id` | — | Os PID dos procesos que medir, separados por comas, en vez de `-Name`. Desde a 9.3, a medición remata antes de tempo se remataron todos. |
| `-Duration` | 60 | Duración da medición, en segundos. |
| `-SampleInterval` | 5 | Segundos entre fotografías. |
| `-Delay` | 0 | Segundos de espera antes de empezar, por exemplo para preparar o escenario. |
| `-Label` | `manual` | Nome do escenario. Vai no CSV e no nome do arquivo, así que só admite letras, números, `_`, `.` e `-`. |
| `-OutDir` | `.perf\` | Cartafol do CSV. Git ignórao (`.gitignore`), porque os resultados describen a túa máquina. |
| `-StartedFile` | — | Arquivo que se crea cando empeza a medición, para que outro script (un escenario) empece ao mesmo tempo. |
| `-StopFile` | — | Arquivo que remata a medición antes de tempo cando aparece. O script búscao cada 0,1 s, e `-Duration` pasa a ser a duración máxima. |
| `-Quiet` | — | Non escribe as mensaxes nin a táboa, para os scripts que mostran o seu propio resumo. Os avisos si se escriben. |
| `-PassThru` | — | Devolve tamén as filas como obxectos, para usalas desde outro script. |

### Os grupos

| Grupo | Que contén | Como se atopa |
|---|---|---|
| `terminal` | O terminal. | Os procesos de `-Id`, ou os de `-Name` que non son fillos doutro co mesmo nome, e os seus fillos co mesmo executábel. O Warp, por exemplo, ten dous `warp.exe`, un fillo do outro. |
| `console` | Os anfitrións de consola (`OpenConsole.exe` ou `conhost.exe`) que lanzou o terminal, normalmente un por tab. | Fillos directos do terminal con eses nomes. |
| `shells` | Todo o demais que lanzou o terminal: as shells e os programas que corren nelas. | Os outros descendentes do terminal. É a carga de traballo, non o custo do terminal: infórmase para ter o contexto. |
| `dwm` | O *Desktop Window Manager* da túa sesión, que compón as xanelas na pantalla. | `dwm.exe` na mesma sesión de Windows que o script. |
| `termservice` | O servizo de Escritorio remoto. | O PID do servizo `TermService`. |
| `wudfhost` | Os procesos que aloxan *drivers* en modo usuario, entre eles o adaptador de pantalla do Escritorio remoto. | Todos os `WUDFHost.exe`. Algúns aloxan outros *drivers* que non teñen que ver coa pantalla, pero en repouso non gastan nada. |
| `harness` | O propio script (o arnés de medición). | O seu PID. Móstrase para saber canto custa medir. |
| `system` | Toda a máquina, sen o script. | CPU: o tempo no que os procesadores non estiveron desocupados. Memoria, fíos e espertares: a suma de todos os procesos. |

Por que se miden `dwm`, `termservice` e `wudfhost`: cando un terminal debuxa, o traballo non acaba no seu proceso. O DWM ten que compoñer a pantalla e, no Escritorio remoto, Windows ten que comprimir os cambios e envialos pola rede (ver [Tecnoloxías › O camiño ata a pantalla](../tecnoloxias.md#o-camiño-ata-a-pantalla-no-escritorio-remoto)).

### O resultado

Ao rematar, o script mostra unha táboa cos grupos e garda todas as filas nun CSV, `.perf\measure-<data>-<hora>-<label>.csv`:

```text
group       processes cpu_pct mcycles_per_s ctx_per_s private_mb_avg private_mb_max threads_max
-----       --------- ------- ------------- --------- -------------- -------------- -----------
terminal    …
…
CPU in % of one core over 60 s; Task Manager shows it divided by N.
Saved …\.perf\measure-20261107-120937-repouso.csv
```

`N` é o número de procesadores lóxicos da máquina.

| Columna do CSV | Que é |
|---|---|
| `run` | Data e hora do comezo (formato ISO 8601). |
| `label` | O `-Label`. |
| `remote` | `True` se a sesión é de Escritorio remoto. |
| `cpus` | Procesadores lóxicos da máquina. |
| `kind` | `group` (unha fila por grupo) ou `process` (unha fila por proceso de cada grupo, salvo `system`). |
| `group` | O grupo. |
| `pid`, `name` | O proceso. Baleiros nas filas `group`. |
| `processes` | Procesos do grupo que se viron durante a medición. |
| `exited` | Cantos remataron antes do final. |
| `seconds` | Duración real da medición. |
| `cpu_s` | Segundos de CPU. |
| `cpu_pct` | CPU en **% dun núcleo**: 100 é un núcleo ocupado todo o tempo. |
| `user_pct`, `kernel_pct` | A parte en modo usuario e en modo núcleo. |
| `mcycles_per_s` | Millóns de ciclos de procesador por segundo. |
| `ctx_switches` | Cambios de contexto: as veces que os fíos entraron nun procesador. |
| `ctx_per_s` | Cambios de contexto por segundo. En repouso, son os **espertares por segundo**. |
| `private_mb_avg`, `private_mb_max` | Memoria privada en MB: media e máximo das fotografías. |
| `working_set_mb_avg` | *Working set* en MB, media. |
| `threads_avg`, `threads_max` | Fíos: media e máximo. |
| `samples` | Fotografías nas que se viu o grupo ou o proceso. |

Na fila `system` quedan baleiras `user_pct`, `kernel_pct`, `mcycles_per_s` e `exited`, porque para toda a máquina só se calcula o tempo ocupado.

### Explicación por partes

O script empeza cun comentario de axuda (`<# … #>`) coas seccións `.SYNOPSIS`, `.DESCRIPTION`, `.PARAMETER` e `.EXAMPLE`, que mostra `Get-Help .\tools\perf\measure.ps1 -Detailed`. Despois dos parámetros vai a comprobación da versión de PowerShell que levan todos os scripts de `tools\`: en Windows PowerShell 5.1, o script non se executa e mostra o comando exacto para executalo con `pwsh` (ver [Tecnoloxías › PowerShell 7](../tecnoloxias.md#11-powershell-7)).

```powershell
[CmdletBinding(DefaultParameterSetName = 'Name')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Name', Position = 0)]
    [string]$Name,

    [Parameter(Mandatory, ParameterSetName = 'Id')]
    [int[]]$Id,

    [ValidateRange(1, 86400)]
    [int]$Duration = 60,
```

- `ParameterSetName`: `-Name` e `-Id` son conxuntos de parámetros distintos, así que PowerShell non deixa usar os dous á vez, e esixe un deles.
- `Position = 0`: `measure.ps1 warp` é o mesmo que `measure.ps1 -Name warp`.
- `[int[]]`: unha lista de números, como `-Id 1234, 5678`.
- `ValidateRange` e `ValidatePattern` rexeitan os valores incorrectos antes de empezar. O de `-Label` (`^[\w.-]+$`) existe porque a etiqueta vai no nome do arquivo.

```powershell
if (-not [Environment]::Is64BitProcess) {
    throw 'Run this script in 64-bit PowerShell: it reads 64-bit Windows structures.'
}
if (-not ('Meiga.Perf.Tracker' -as [type])) {
    Add-Type -Path (Join-Path $PSScriptRoot 'ProcessSnapshot.cs')
}
```

- O código C# le estruturas de Windows nas posicións que teñen nun proceso de 64 bits; nun PowerShell de 32 bits serían outras.
- `Add-Type -Path` compila o arquivo C# en memoria e carga as súas clases. Unha clase non se pode cargar dúas veces na mesma sesión de PowerShell, así que só se compila se aínda non existe: `-as [type]` devolve `$null` cando o tipo non existe. Por iso, despois de cambiar `ProcessSnapshot.cs`, hai que abrir unha sesión de PowerShell nova.

```powershell
if (-not $OutDir) {
    $OutDir = Join-Path $PSScriptRoot '..\..\.perf'
}
$OutDir = [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir))
```

- O valor por defecto ponse eiquí e non en `param()`, onde Windows PowerShell 5.1 deixa `$PSScriptRoot` baleiro: o script fallaría antes de chegar á comprobación da versión.
- Primeiro resólvese a ruta contra o cartafol actual de PowerShell, como nos outros scripts (ver [Tecnoloxías › PowerShell 7](../tecnoloxias.md#11-powershell-7)). Despois, `GetFullPath` recibe unha ruta xa completa e só elimina os `..` (o valor por defecto é `tools\perf\..\..\.perf`), para que a mensaxe final mostre unha ruta limpa. `-StartedFile` e `-StopFile` resólvense igual.

```powershell
$cpuCount = [Meiga.Perf.ProcessSnapshot]::ProcessorCount
$termService = Get-CimInstance Win32_Service -Filter "Name = 'TermService'"
$termServiceId = if ($termService) { [int]$termService.ProcessId } else { 0 }
```

- `ProcessorCount`: os procesadores lóxicos de toda a máquina (ver [`ProcessSnapshot`](#processsnapshot)).
- CIM (a interface moderna de WMI) dá o PID do proceso onde corre o servizo de Escritorio remoto. Se o servizo non existe, o PID é 0 e o grupo `termservice` queda baleiro. A comprobación `if ($termService)` fai falta porque, con `Set-StrictMode`, ler unha propiedade de `$null` é un erro.

```powershell
$snapshot = [Meiga.Perf.ProcessSnapshot]::Take()
$self = $snapshot.Processes[$PID]
if ($PSCmdlet.ParameterSetName -eq 'Name') {
    $exe = if ($Name -match '\.exe$') { $Name } else { "$Name.exe" }
    $named = @($snapshot.Processes.Values | Where-Object { $_.Name -eq $exe -and $_.Id -ne $PID })
    # The roots are the processes with that name whose parent is not one of them.
    $roots = @($named | Where-Object {
            $child = $_
            -not ($named | Where-Object { $_.Id -eq $child.ParentId -and $_.CreateTime -le $child.CreateTime })
        })
    $target = $exe
}
```

- Unha primeira fotografía serve para atopar o terminal. `$PID` é o identificador do propio proceso de PowerShell, que nunca se mide como terminal.
- `-eq` non distingue maiúsculas en PowerShell: valen `warp`, `Warp` e `WARP.EXE`.
- As **raíces** son os procesos co nome indicado que non son fillos doutro co mesmo nome. O resto entra despois como descendente. Se tes dúas xanelas do mesmo terminal en procesos separados, as dúas son raíces.
- A comparación de `CreateTime` evita un erro sutil: Windows reutiliza os PID, así que o `ParentId` dun proceso cuxo pai xa rematou pode coincidir cun proceso novo que non ten nada que ver. Un pai de verdade sempre se creou antes ca o fillo.

```powershell
else {
    foreach ($missing in @($Id | Where-Object { -not $snapshot.Processes.ContainsKey($_) })) {
        Write-Warning "There is no process with id $missing."
    }
    $roots = @($Id | Where-Object { $_ -ne $PID -and $snapshot.Processes.ContainsKey($_) } |
            ForEach-Object { $snapshot.Processes[$_] })
    $target = "process $($Id -join ', ')"
}
if ($roots.Count -eq 0) {
    throw "No running process matches $target."
}
```

Con `-Id`, avisa dos PID que non existen e mide os demais. Se non queda ningún proceso, para cun erro.

```powershell
$tracker = [Meiga.Perf.Tracker]::new($self.SessionId, $termServiceId)
$tracker.AddHarness($self)
foreach ($root in $roots) {
    $tracker.AddTerminal($root)
}
```

O `Tracker` (en C#, ver [máis abaixo](#tracker)) leva a conta dos grupos. Recibe a sesión de Windows do script, para escoller o seu `dwm.exe`, e o PID do servizo de Escritorio remoto.

```powershell
if (-not $Quiet) {
    Write-Host "Measuring $target for $Duration s. Leave this window alone until it finishes."
}

# Start-up work goes on in the background for a moment after it ends: .NET
# optimizes the code that has just run, and that can cost this script more than
# 10 % of a core. Run the code of the window once and wait, so that it does not
# count. The wait also lets the terminal draw the line above.
[Meiga.Perf.Tracker]::new($self.SessionId, $termServiceId).Add($snapshot)
Start-Sleep -Seconds 2
```

- A mensaxe escríbese antes da medición, salvo con `-Quiet`. Durante a medición non se escribe nada, para que a consola onde corre o script non teña nada que debuxar.
- **Quecemento.** .NET compila cada método a código máquina a primeira vez que se usa e, un pouco despois, recompila en segundo plano os máis usados (ver [Tecnoloxías › C# dentro de PowerShell](../tecnoloxias.md#c-dentro-de-powershell)). Sen este paso, ese traballo caía dentro da medición, e nas medicións curtas podía custarlle ao script máis do 10 % dun núcleo. Para evitalo, o código da medición execútase unha vez cun `Tracker` que despois se descarta, e espérase 2 s. A espera tamén lle dá tempo ao terminal para debuxar a mensaxe.

```powershell
$first = [Meiga.Perf.ProcessSnapshot]::Take()
$run = [datetime]::Now
$tracker.Add($first)
if ($StartedFile) {
    New-Item -ItemType File -Force -Path $StartedFile | Out-Null
}
```

A medición empeza coa primeira fotografía. Xusto despois créase `-StartedFile`, se se indicou: así, un escenario que agarda por ese arquivo empeza dentro da medición, nunca antes.

```powershell
function Wait-Snapshot([double]$seconds) {
    $deadline = [Diagnostics.Stopwatch]::GetTimestamp() + $seconds * [Diagnostics.Stopwatch]::Frequency
    while ($true) {
        if ($StopFile -and (Test-Path -LiteralPath $StopFile)) {
            return $true
        }
        $left = ($deadline - [Diagnostics.Stopwatch]::GetTimestamp()) / [Diagnostics.Stopwatch]::Frequency
        if ($left -le 0) {
            return $false
        }
        $step = if ($StopFile) { [math]::Min($left, 0.1) } else { $left }
        Start-Sleep -Milliseconds ([int][math]::Ceiling($step * 1000))
    }
}

do {
    $elapsed = ([Diagnostics.Stopwatch]::GetTimestamp() - $first.Timestamp) / [Diagnostics.Stopwatch]::Frequency
    $stopped = Wait-Snapshot ([math]::Min($SampleInterval, $Duration - $elapsed))
    $current = [Meiga.Perf.ProcessSnapshot]::Take()
    $tracker.Add($current)
    # With -Id, there is nothing else to measure once the terminal ended.
    $gone = $Id -and -not (Get-Process -Id $Id -ErrorAction Ignore)
} while (-not $stopped -and -not $gone -and $current.SecondsSince($first) -lt $Duration)
$seconds = $current.SecondsSince($first)
```

- A medición vai da primeira fotografía á última.
- Os tempos mídense co `Stopwatch` de .NET, un contador de alta resolución que nunca se axusta, desde o momento de cada fotografía. A hora do reloxo non serve, porque Windows pode corrixila durante a medición.
- A espera calcúlase desde o comezo, así que os atrasos non se acumulan: a última fotografía tómase ao cumprirse `-Duration`, aínda que non sexa un múltiplo de `-SampleInterval`.
- Mentres espera, o script dorme (`Start-Sleep`) sen gastar CPU. Con `-StopFile`, esperta cada 0,1 s para mirar se apareceu o arquivo; se apareceu, toma a última fotografía e a medición remata, aínda que non pasase `-Duration`. Así, a medición dun escenario que remata (imprimir un arquivo grande) dura o mesmo ca el, cunha décima de segundo de marxe como moito.
- **Con `-Id`**, desde a 9.3, a medición remata tamén cando xa non queda ningún deses procesos, coma di o comentario. Despois de cada fotografía, `Get-Process` dá os que seguen vivos, e nada se non hai ningún, porque `-ErrorAction Ignore` cala o erro. Con `-Name`, `$Id` está baleiro, e `$gone` non é nunca verdade. Ata a 9.2, a medición dun terminal que remataba no medio duraba igual ata o final de `-Duration`: na saída masiva, ata 600 s.

```powershell
foreach ($entry in $tracker.Processes.GetEnumerator()) {
    $start = $entry.Value.Start
    $end = $entry.Value.Last
    $user = $end.UserTime - $(if ($start) { $start.UserTime } else { 0 })
    $kernel = $end.KernelTime - $(if ($start) { $start.KernelTime } else { 0 })
    $one = @{
        Cpu       = [double]($user + $kernel)
        …
        Exited    = [int]($entry.Value.LastIndex -lt $tracker.Index)
    }
```

- O consumo de cada proceso é a diferenza entre a súa primeira mostra dentro da medición (`Start`) e a última (`Last`). Se o proceso naceu durante a medición, `Start` é `$null` e cóntase todo desde cero, porque todo pasou dentro da medición.
- Se a súa última mostra non é da última fotografía, o proceso rematou antes: cóntase en `exited` e pérdese o que gastou despois da súa última fotografía (como moito, `-SampleInterval` segundos).
- Despois súmase cada proceso ao seu grupo.

```powershell
$idle = $current.Processes[0].KernelTime - $first.Processes[0].KernelTime
$usage.system = @{
    Cpu       = [math]::Max(0.0, $cpuCount * $seconds * 1e7 - $idle - $usage.harness.Cpu)
    …
    Switches  = [double]($tracker.SystemSwitches - $usage.harness.Switches)
    Processes = $current.Processes.Count - 2
```

- O proceso de PID 0 (*Idle*) ten un fío por procesador, que corre cando non hai nada máis que facer: o seu tempo é o tempo libre da máquina. O tempo dispoñíbel é procesadores × segundos, e o ocupado, o dispoñíbel menos o libre. `1e7` pasa de segundos ás unidades de Windows, de 100 ns.
- Réstase o arnés, igual que na memoria e nos espertares, para que `system` non dependa do custo de medir. Por iso tamén se descontan dous procesos: *Idle* e o script.
- `[math]::Max(0.0, …)` evita valores negativos minúsculos por redondeo.

```powershell
function Get-Percent($time) {
    if ($null -eq $time) { return $null }
    [math]::Round($time / 1e5 / $seconds, 2)
}
```

Os tempos de CPU veñen en unidades de 100 ns: dividir entre `1e7` dá segundos, e multiplicar por 100 dá a porcentaxe; xuntos, dividir entre `1e5`. Ao dividir entre a duración da medición sae a **porcentaxe dun núcleo**.

```powershell
# The CSV uses the invariant culture: with the Galician or Spanish culture,
# Export-Csv would write 1,5 instead of 1.5.
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$file = Join-Path $OutDir ('measure-{0}-{1}.csv' -f $run.ToString('yyyyMMdd-HHmmss', $invariant), $Label)
$rows | ForEach-Object {
    $text = [ordered]@{}
    foreach ($property in $_.PSObject.Properties) {
        $value = $property.Value
        $text[$property.Name] = if ($value -is [IFormattable]) { $value.ToString($null, $invariant) } else { $value }
    }
    [pscustomobject]$text
} | Export-Csv -LiteralPath $file -NoTypeInformation -Encoding utf8NoBOM
```

- `Export-Csv` escribe os números co formato do idioma de Windows: en galego, `1,5`. Outros programas lerían mal ese CSV. Por iso cada número (todos implementan `IFormattable`) pásase a texto coa **cultura invariante**, que sempre usa o punto: `1.5`. Comprobouse cunha configuración rexional galega (`gl-ES`).
- A táboa da consola, en cambio, usa o formato do teu idioma (`1,5`), porque é para lela ti. Con `-Quiet` non se escribe, nin tampouco as dúas liñas finais (o divisor do Xestor de tarefas e onde se gardou o CSV).
- `utf8NoBOM`: UTF-8 sen a marca de bytes ao comezo, que algúns programas mostran como caracteres estraños.

```powershell
foreach ($group in 'terminal', 'console') {
    if ($usage[$group].Exited -gt 0) {
        Write-Warning "$($usage[$group].Exited) $group processes exited during the window: the CPU that they used after the last snapshot is not counted."
    }
}
```

Se un proceso do terminal ou dunha consola remata durante a medición, o resultado está incompleto e o script avisa. Nas shells é normal: cada comando é un proceso que nace e remata, así que só se indica na columna `exited`.

## `tools/perf/ProcessSnapshot.cs`

Código C# que `measure.ps1` compila con `Add-Type`. Ten seis clases:

| Clase | Que é |
|---|---|
| [`ProcessSample`](#processsample) | Os datos dun proceso nunha fotografía. |
| [`Snapshot`](#snapshot) | Unha fotografía: todos os procesos nun instante. |
| [`ProcessSnapshot`](#processsnapshot) | Pide as fotografías a Windows. |
| [`MemoryStat`](#memorystat-e-trackedprocess) | A memoria e os fíos dun proceso ou dun grupo ao longo das fotografías. |
| [`TrackedProcess`](#memorystat-e-trackedprocess) | Un proceso dun grupo, seguido de fotografía en fotografía. |
| [`Tracker`](#tracker) | Clasifica os procesos nos grupos e suma o que usan. |

### `ProcessSample`

Os campos dun proceso e onde ver o mesmo dato no Xestor de tarefas (lapela *Details*) ou no [Process Explorer](https://learn.microsoft.com/sysinternals/downloads/process-explorer):

| Campo | Que é | Xestor de tarefas / Process Explorer |
|---|---|---|
| `Id`, `ParentId` | PID do proceso e do proceso que o creou. | *PID* |
| `Name` | Nome do executábel. | *Name* / *Process* |
| `SessionId` | Sesión de Windows. Cada usuario conectado ten a súa, e a 0 é a dos servizos. | *Session ID* |
| `CreateTime` | Cando se creou, en formato FILETIME (unidades de 100 ns desde 1601, en UTC). | — |
| `Key` | `PID:CreateTime`. Identifica o proceso aínda que Windows reutilice o PID. | — |
| `UserTime`, `KernelTime` | Tempo de CPU en modo usuario e en modo núcleo, en unidades de 100 ns. | *CPU time* |
| `CycleTime` | Ciclos de procesador de todos os seus fíos. | — / *Cycles* |
| `PrivateBytes` | Memoria privada. | *Commit size* / *Private Bytes* |
| `WorkingSet` | *Working set*. | *Working set (memory)* / *Working Set* |
| `PrivateWorkingSet` | A parte privada do *working set*. | *Memory (private working set)* / *WS Private* |
| `ThreadCount` | Fíos. | *Threads* |
| `HandleCount` | *Handles* abertos (arquivos, eventos, chaves do rexistro…). | *Handles* |
| `ContextSwitches` | Os cambios de contexto de cada fío, polo seu identificador. | — / *Context Switches* |

```csharp
public long SwitchesSince(ProcessSample earlier)
{
    long total = 0;
    foreach (KeyValuePair<long, uint> thread in ContextSwitches)
    {
        uint start;
        // A smaller count means that a new thread got the id of an exited one.
        if (earlier != null && earlier.ContextSwitches.TryGetValue(thread.Key, out start) && thread.Value >= start)
        {
            total += thread.Value - start;
        }
        else
        {
            total += thread.Value;
        }
    }
    return total;
}
```

Os cambios de contexto desde unha mostra anterior do mesmo proceso: para cada fío, o contador actual menos o anterior. Un fío novo conta desde cero. Se o contador é menor que antes, o identificador é dun fío novo que reutilizou o dun fío xa rematado, e tamén se conta desde cero. Os cambios dos fíos que remataron entre as dúas mostras pérdense.

### `Snapshot`

```csharp
/// <summary>Stopwatch timestamp of the moment of the snapshot.</summary>
public long Timestamp;

public double SecondsSince(Snapshot earlier)
{
    return (Timestamp - earlier.Timestamp) / (double)Stopwatch.Frequency;
}
```

Cada fotografía garda o instante no que se tomou, para calcular o tempo exacto entre dúas.

```csharp
public long SwitchesSince(Snapshot earlier)
{
    long total = 0;
    foreach (ProcessSample process in Processes.Values)
    {
        if (process.Id == 0)
        {
            continue;
        }
        ProcessSample before;
        if (!earlier.Processes.TryGetValue(process.Id, out before) || before.CreateTime != process.CreateTime)
        {
            before = null;
        }
        total += process.SwitchesSince(before);
    }
    return total;
}
```

Os cambios de contexto de toda a máquina, para o grupo `system`. Déixase fóra o proceso *Idle*: os seus fíos entran no procesador cada vez que este queda libre, e iso non é que esperte nada.

### `ProcessSnapshot`

Le as fotografías con `NtQuerySystemInformation`, unha función de `ntdll.dll`, coa clase `SystemProcessInformation` (5). O porqué desta función, e non outra, explícase en [Tecnoloxías › Como se le](../tecnoloxias.md#como-se-le-ntquerysysteminformation).

A función enche un búfer con todos os procesos seguidos. Cada proceso é unha estrutura `SYSTEM_PROCESS_INFORMATION` de 0x100 bytes, seguida dunha estrutura `SYSTEM_THREAD_INFORMATION` de 0x50 bytes por cada un dos seus fíos. Os campos que se len, coa súa posición (en hexadecimal) nun Windows de 64 bits:

| Posición | Campo de Windows | Campo de `ProcessSample` |
|---|---|---|
| 0x00 | `NextEntryOffset`: bytes ata o proceso seguinte (0 no último) | — |
| 0x04 | `NumberOfThreads` | `ThreadCount` |
| 0x08 | `WorkingSetPrivateSize` | `PrivateWorkingSet` |
| 0x18 | `CycleTime` | `CycleTime` |
| 0x20 | `CreateTime` | `CreateTime` |
| 0x28 | `UserTime` | `UserTime` |
| 0x30 | `KernelTime` | `KernelTime` |
| 0x38 | `ImageName.Length`: lonxitude do nome, en bytes | — |
| 0x40 | `ImageName.Buffer`: o nome, en UTF-16 | `Name` |
| 0x50 | `UniqueProcessId` | `Id` |
| 0x58 | `InheritedFromUniqueProcessId` | `ParentId` |
| 0x60 | `HandleCount` | `HandleCount` |
| 0x64 | `SessionId` | `SessionId` |
| 0x90 | `WorkingSetSize` | `WorkingSet` |
| 0xC8 | `PrivatePageCount`: a memoria privada, en bytes | `PrivateBytes` |
| fío + 0x30 | `ClientId.UniqueThread`: identificador do fío | clave de `ContextSwitches` |
| fío + 0x40 | `ContextSwitches` | valor de `ContextSwitches` |

As posicións son as das definicións públicas destas estruturas, que non cambiaron desde Windows 7 (cando se engadiu `CycleTime`). Comprobáronse comparando os valores con outras fontes (ver a [subfase 0.6](../subfases/0.6-medicion.md#resultados)).

```csharp
public static Snapshot Take()
{
    int length = 4 * 1024 * 1024;
    while (true)
    {
        IntPtr buffer = Marshal.AllocHGlobal(length);
        try
        {
            int needed;
            long before = Stopwatch.GetTimestamp();
            int status = NtQuerySystemInformation(SystemProcessInformation, buffer, length, out needed);
            long after = Stopwatch.GetTimestamp();
            if (status == StatusInfoLengthMismatch)
            {
                // Processes can start before the next call: leave some margin.
                length = Math.Max(length * 2, needed + 1024 * 1024);
                continue;
            }
```

- Reserva un búfer de 4 MB fóra da memoria de .NET (`AllocHGlobal`), que se libera sempre no `finally`.
- Se non chega, Windows devolve `STATUS_INFO_LENGTH_MISMATCH` (0xC0000004) e o tamaño necesario. Tamén pode ocorrer que entre unha chamada e a seguinte nazan procesos novos, así que se pide algo máis.
- `NtQuerySystemInformation` devolve un código `NTSTATUS`: 0 é éxito, e calquera outro valor detén a medición cun erro.
- O instante da fotografía é o punto medio da chamada (`before` e `after`).

```csharp
int threads = Marshal.ReadInt32(entry, NumberOfThreads);
int nameBytes = (ushort)Marshal.ReadInt16(entry, ImageNameLength);
IntPtr name = Marshal.ReadIntPtr(entry, ImageNameBuffer);
```

`Parse` percorre o búfer cos métodos `Marshal.Read…`, que len un número dunha posición de memoria. O nome é un `UNICODE_STRING`: a lonxitude en bytes e un punteiro ao texto en UTF-16, onde cada carácter ocupa 2 bytes (por iso `nameBytes / 2`). O proceso *Idle* non ten nome.

```csharp
for (int i = 0; i < threads; i++)
{
    IntPtr thread = IntPtr.Add(entry, ProcessInfoSize + i * ThreadInfoSize);
    long threadId = Marshal.ReadInt64(thread, UniqueThread);
    sample.ContextSwitches[threadId] = unchecked((uint)Marshal.ReadInt32(thread, ContextSwitchesOffset));
}
```

Os fíos están xusto despois da parte fixa do proceso. O contador de cambios de contexto é un enteiro sen signo de 32 bits; `unchecked` reinterpreta os bits sen comprobar o rango.

```csharp
/// <summary>Logical processors of the whole machine, in every processor group.</summary>
public static int ProcessorCount
{
    get { return GetActiveProcessorCount(AllProcessorGroups); }
}

/// <summary>Whether this session is a Remote Desktop session.</summary>
public static bool IsRemoteSession
{
    get { return GetSystemMetrics(SmRemoteSession) != 0; }
}
```

- `GetActiveProcessorCount(ALL_PROCESSOR_GROUPS)`: os procesadores lóxicos de toda a máquina. Non se usa `Environment.ProcessorCount` porque devolve só os que pode usar o proceso, que poden ser menos se ten unha afinidade limitada. Nas máquinas con máis de 64 procesadores lóxicos, Windows repárteos en grupos.
- `GetSystemMetrics(SM_REMOTESESSION)`: se a sesión é de Escritorio remoto.

### `MemoryStat` e `TrackedProcess`

- `MemoryStat` suma a memoria privada, o *working set* e os fíos de cada fotografía, e garda os máximos, para calcular as medias e os máximos do CSV.
- `TrackedProcess` é un proceso dun grupo: o grupo, a súa mostra ao comezo da medición (`Start`, nula se naceu despois), a última mostra (`Last`) e o número da súa fotografía, os cambios de contexto acumulados e a súa memoria.

### `Tracker`

```csharp
public static readonly string[] GroupNames =
{
    "terminal", "console", "shells", "dwm", "termservice", "wudfhost", "harness", "system"
};
```

Os grupos, na orde das filas do resultado.

```csharp
public void AddTerminal(ProcessSample process)
{
    groups[process.Key] = "terminal";
    terminalNames.Add(process.Name);
}
```

Marca un proceso como terminal e lembra o seu executábel, para recoñecer os fillos co mesmo nome. `groups` garda o grupo de cada proceso visto, pola súa clave: cando un proceso entra nun grupo, xa non sae aínda que o seu pai remate.

```csharp
private void Classify(Snapshot snapshot)
{
    // The descendants of the terminal: from the processes already in the
    // terminal groups down to their new children.
    var children = new Dictionary<int, List<ProcessSample>>();
    var queue = new Queue<ProcessSample>();
    foreach (ProcessSample p in snapshot.Processes.Values)
    {
        …
        children[p.ParentId] = list;
        …
        if (groups.TryGetValue(p.Key, out group) && IsTerminalGroup(group))
        {
            queue.Enqueue(p);
        }
    }
```

`Classify` busca os procesos novos de cada fotografía:

1. Fai unha táboa cos fillos de cada PID e mete nunha cola os procesos que xa están nos grupos do terminal (`terminal`, `console` ou `shells`).
2. Percorre a cola. Cada fillo que aínda non ten grupo e que se creou despois do pai entra nun grupo e tamén vai á cola, para buscar os seus fillos (un percorrido en anchura). Os fillos directos do terminal van a `terminal` se teñen o seu mesmo executábel, a `console` se son `OpenConsole.exe` ou `conhost.exe`, e a `shells` no resto dos casos. Os demais descendentes van a `shells`.
3. Ao final, os procesos que seguen sen grupo e que debuxan a pantalla: o `dwm.exe` da sesión do script, o proceso do servizo de Escritorio remoto e os `WUDFHost.exe`.

Os nomes compáranse sen distinguir maiúsculas (`StringComparer.OrdinalIgnoreCase`), como fai Windows.

```csharp
string group;
int g = groups.TryGetValue(p.Key, out group) ? Array.IndexOf(GroupNames, group) : -1;
// "system" is the whole machine without this script.
int[] targets = g < 0 ? new[] { system } : g == harness ? new[] { g } : new[] { system, g };
```

En `Add`, cada proceso (salvo *Idle*) súmase á memoria e aos fíos do seu grupo e de `system`; o arnés só ao seu.

```csharp
TrackedProcess tracked;
if (!Processes.TryGetValue(p.Key, out tracked))
{
    // What it uses counts from the start of the window, or from zero if
    // it started later.
    ProcessSample start;
    if (!First.Processes.TryGetValue(p.Id, out start) || start.CreateTime != p.CreateTime)
    {
        start = null;
    }
    tracked = new TrackedProcess { Group = group, Start = start, Last = start };
    Processes[p.Key] = tracked;
}
tracked.Switches += p.SwitchesSince(tracked.Last);
tracked.Last = p;
tracked.LastIndex = Index;
tracked.Memory.Add(p.PrivateBytes, p.WorkingSet, p.ThreadCount);
```

- A primeira vez que aparece un proceso dun grupo, búscase na primeira fotografía. Se estaba alí, o seu consumo conta desde ese momento; se non, naceu durante a medición e conta desde cero.
- Os cambios de contexto acumúlanse de fotografía en fotografía, non entre a primeira e a última: así tamén se contan os dos fíos que remataron durante a medición, ata a súa última fotografía.

## `tools/perf/test-measure.ps1`

Comproba que `measure.ps1` mide ben:

```powershell
.\tools\perf\test-measure.ps1               # medición de 10 s
.\tools\perf\test-measure.ps1 -Duration 5   # como na CI
```

Lanza dous procesos de PowerShell que consomen unha cantidade coñecida e mídeos con `measure.ps1 -Id … -SampleInterval 1`:

```powershell
$busy = Start-Loop 'while ($true) {}'
$sleep = Start-Loop 'while ($true) { Start-Sleep -Milliseconds 100 }'
```

- **busy**, un bucle baleiro sen fin: ocupa un núcleo enteiro, o 100 %.
- **sleep**, un bucle que dorme 100 ms: esperta unhas 10 veces por segundo e case non gasta CPU.

`Start-Loop` lánzaos con `-NoNewWindow`, na mesma consola, para non abrir xanelas. Antes de medir agárdase 3 s, para que rematen de arrancar.

Despois compara o resultado co esperado e con `Get-Process`, que le os mesmos contadores a través doutras funcións de Windows:

| Comprobación | Esperado | Por que |
|---|---|---|
| `busy: CPU` | 80–110 | Un bucle baleiro ocupa un núcleo. A marxe cobre o traballo de fondo de PowerShell e unha máquina cargada. |
| `busy: CPU, Get-Process` | o de `Get-Process` ± 5 | `Get-Process` calcula o tempo de CPU con `GetProcessTimes`, nun intervalo algo máis longo que o da medición. |
| `busy: private MB, Get-Process` | ± 20 % | A memoria privada, desde outra fonte. |
| `busy: threads, Get-Process` | ± 5 | Os fíos, desde outra fonte. PowerShell crea e remata fíos de fondo, así que pode variar algo. |
| `sleep: wakeups per second` | 8–200 | O fío do bucle esperta unhas 10 veces por segundo, e os fíos de fondo de .NET algunhas máis. Un contador mal lido daría valores moi distintos: 0 ou millóns. |
| `sleep: CPU` | menos de 20 | Durmir non gasta CPU. |
| `terminal: processes` | 2 | Os dous procesos medidos. |
| `system: CPU` | polo menos o de busy | O total da máquina inclúe o bucle. |
| `groups in order` | 8 | Hai unha fila por grupo, na orde de `GroupNames`. |
| `CSV: rows` | as filas que devolveu o script | O CSV contén todas as filas. |
| `CSV: numbers with a dot` | todos | Os números do CSV lense coa cultura invariante, sexa cal sexa o idioma de Windows. |
| `stop file: window, s` | 2–4 | Unha medición de ata 60 s que remata cando outro proceso crea `-StopFile`, 2 s despois de ver `-StartedFile`. |

```powershell
$reference = ((Get-Process -Id $busy.Id).TotalProcessorTime - $cpuBefore).TotalSeconds / $clock.Elapsed.TotalSeconds * 100
```

A referencia: o tempo de CPU que suma o bucle segundo `Get-Process`, dividido entre o tempo real que pasou, desde antes de chamar a `measure.ps1` ata despois.

```powershell
$helper = Start-Loop ("while (-not (Test-Path -LiteralPath '$quotedStarted')) { Start-Sleep -Milliseconds 50 }; " +
    "Start-Sleep -Seconds 2; New-Item -ItemType File -Path '$quotedStop' | Out-Null")
$stopRows = & (Join-Path $PSScriptRoot 'measure.ps1') -Id $sleep.Id -Duration 60 -SampleInterval 1 -Label self-test-stop `
    -OutDir $outDir -StartedFile $started -StopFile $stop -Quiet -PassThru
```

A última comprobación usa `-StartedFile` e `-StopFile` como `run-scenario.ps1` con bigfile: un terceiro proceso agarda a que apareza o arquivo de inicio e, 2 s despois, crea o de fin. A medición, de 60 s como moito, debe durar uns 2 s. As comiñas simples das rutas dóbranse (`''`), porque van dentro dunha cadea entre comiñas simples.

```powershell
finally {
    Stop-Process -Id $busy.Id, $sleep.Id -ErrorAction SilentlyContinue
    if ($helper) {
        Stop-Process -Id $helper.Id -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $outDir -Recurse -Force -ErrorAction SilentlyContinue
}
```

Pase o que pase, os procesos de proba detéñense e bórrase o cartafol temporal dos CSV. Se falla algunha comprobación, o script remata cun erro e código de saída 1, e a CI márcase en vermello.

**Comprobación da proba.** Cunha copia de `ProcessSnapshot.cs` con dúas posicións cambiadas a propósito (os cambios de contexto lidos en 0x44 e o tempo de usuario en 0x20), a proba falla en tres comprobacións: `busy: CPU`, `busy: CPU, Get-Process` e `sleep: wakeups per second`.

A CI executa esta proba en cada PR (ver [Código › .github](github.md#comprobar-o-arnés-de-medición)).

## `tools/perf/measure-startup.ps1`

Mide canto tarda meiga en abrir a súa xanela: desde que se crea o proceso ata que a xanela está pintada e meiga agarda mensaxes. É o **tempo ata o primeiro fotograma** (ver [Tecnoloxías › Tempo ata o primeiro fotograma](../tecnoloxias.md#tempo-ata-o-primeiro-fotograma)). Desde a subfase 1.6, meiga lanza a súa shell por defecto antes do primeiro fotograma ([ADR 0013](../adr/0013-da-saida-a-pantalla.md)), así que o tempo inclúe tamén lanzar a sesión: non se pode comparar directamente co das subfases anteriores. Desde o mantemento M3, a sesión segue empezando antes do primeiro fotograma, pero o fotograma xa non agarda por ela: o seu fío escritor carga o ConPTY e crea a pseudoconsola e a shell ao mesmo tempo ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md), decisións 1, 5 e 7). Desde a 2.5, a sesión corre o perfil por defecto, e antes de lanzala meiga busca o seu `config.toml` e atopa os perfís, sen lanzar ningún proceso ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisións 1, 4 e 5): o tempo inclúe tamén iso. Para que o `config.toml` de quen mide non o cambie, o script arranca meiga cun `APPDATA` baleiro. Desde a subfase 7.1, dálle tamén un `LOCALAPPDATA` propio, o mesmo en todos os arranques ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 13): alí garda meiga a súa sesión, cando se pecha cada xanela, e non no `session.toml` de quen mide; e alí escribe os scripts da súa integración da shell, só no primeiro arranque, coma nun equipo onde xa correu. Desde a subfase 7.2, meiga restaura ao arrancar a sesión que garda alí ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md)): o script borra antes de cada arranque a que gardou o anterior, para que todos empecen coma o primeiro, sen sesión; e, con `-Session`, copia no seu sitio un `session.toml`, que meiga restaura en cada arranque, coma nun equipo onde xa correu: a xanela onde di o arquivo, e as súas tabs, que agardan a mostrarse para arrancar, menos a activa (decisión 10). Así mide o arranque sobre unha sesión restaurada, coas de [`tools/perf/sessions/`](#toolsperfsessions).

```powershell
.\tools\perf\measure-startup.ps1                            # 2 + 20 arranques de target\release\meiga.exe
.\tools\perf\measure-startup.ps1 -Runs 50 -Label meiga-1.1
.\tools\perf\measure-startup.ps1 -Runs 3 -Warmup 1          # como na CI
.\tools\perf\measure-startup.ps1 -Session .\tools\perf\sessions\30-tabs.toml -Label restore-30   # sobre unha sesión de 30 tabs
```

Saída:

```text
Starting meiga.exe 2 + 20 times...

runs min_ms median_ms p95_ms max_ms
---- ------ --------- ------ ------
  20      …         …      …      …

Time from starting meiga.exe until its window is painted and waits for input.
Saved …\.perf\startup-20261107-192244-meiga.csv
```

O CSV ten unha fila por arranque, co seu número (`run`) e os milisegundos (`ms`), co punto como separador decimal, como en [`measure.ps1`](#o-resultado). Gárdase en `.perf\`, fóra de Git, porque os tempos dependen da máquina.

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-Path` | `target\release\meiga.exe` | O executábel que se mide. |
| `-Runs` | 20 | Os arranques que contan. |
| `-Session` | ningún | Desde a 7.2, un `session.toml` que meiga restaura en cada arranque. O script cópiao no `LOCALAPPDATA` de meiga antes de cada un, porque meiga garda enriba ao pecharse; se non existe, para antes de arrancar ningún. |
| `-Warmup` | 2 | Os arranques de antes, que non contan. |
| `-Label` | o nome do executábel | O nome da medición, para o CSV. |
| `-OutDir` | `.perf\` | O cartafol do CSV. |
| `-TimeoutSeconds` | 10 | O tempo máximo que agarda pola xanela en cada arranque e, con 10 s máis, a que remate meiga despois de pechala. |

Explicación por partes:

```powershell
function Measure-Start {
    # Each run starts as the first: without the session that the last one
    # saved, which meiga would restore (ADR 0050), or with the one of
    # -Session, which the last one saved over.
    $saved = Join-Path $localappdata 'meiga\session.toml'
    if ($Session) {
        Copy-Item -LiteralPath $Session -Destination $saved -Force
    }
    else {
        Remove-Item -LiteralPath $saved -ErrorAction SilentlyContinue
    }
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $process = [Diagnostics.Process]::Start($info)
    try {
        $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
        $clock.Stop()
```

- **A sesión de cada arranque**, desde a 7.2, coma di o comentario: cada arranque empeza coma o primeiro. Sen `-Session`, o script borra o `session.toml` que gardou o anterior ao pecharse, que meiga restauraría, coa súa xanela e a súa tab; con `-Session`, copia enriba o arquivo de `-Session`, porque o anterior gardou enriba del a súa sesión ao pecharse. `$Session` é a ruta enteira, que o script resolveu ao principio contra o cartafol actual, e mirou que existe. Todo isto vai antes do cronómetro, e non conta no tempo.
- `Environment` é o contorno do proceso novo: unha copia do de PowerShell, na que o script só cambia `APPDATA` e, desde a 7.1, `LOCALAPPDATA`, sen tocar os seus. Desde a 2.5, meiga busca a súa configuración en `%APPDATA%\meiga\config.toml` ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 1), e no cartafol baleiro de `$appdata` non a atopa: arranca cos seus valores por defecto, teña o que teña quen mide no seu. Así o `config.toml` non cambia o que se mide: nin o perfil por defecto, que é o programa que se lanza, nin unha caixa de mensaxe cos seus erros. E, co `LOCALAPPDATA` de `$localappdata`, meiga busca alí o PowerShell 7 da Microsoft Store, en `Microsoft\WindowsApps`, e non o atopa: nun equipo co PowerShell 7 só da Store, a primeira tab corre desde a 7.1 Windows PowerShell, se meiga non atopa outro.
- `Stopwatch` é o cronómetro de alta resolución de .NET. Ponse en marcha xusto antes de crear o proceso, así que o tempo inclúe todo o arranque: que Windows cree o proceso e cargue `meiga.exe` e as súas DLL, e que meiga rexistre a clase, cree a xanela, busque a configuración e atope os perfís, lance a súa sesión e pinte a xanela. Desde o mantemento M3, lanzar a sesión só é preparala, cos seus eventos, o seu *job* e as súas tubaxes, e lanzar os seus dous fíos; o escritor crea a pseudoconsola e a shell mentres a xanela se pinta ([ADR 0028](../adr/0028-as-sesions-fora-do-fio-da-xanela.md)). Ata a 2.10, desde a subfase 1.6, era crear a pseudoconsola e arrancar nela a shell por defecto: ata a 2.4, PowerShell 7 ou, se non está, Windows PowerShell; desde a 2.5, o perfil por defecto, que sen `config.toml` é o mesmo ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 5). Atopar os perfís só mira uns poucos cartafoles e arquivos e le unhas claves do rexistro ([ADR 0022](../adr/0022-os-perfis-e-a-configuracion.md), decisión 4). Desde a 7.2, inclúe tamén coller o mutex do arquivo da sesión e lela, antes de crear a xanela, e, cunha sesión, poñer a xanela onde di e facer as súas tabs, que non lanzan a súa sesión ata que se mostran, menos a activa ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md), decisións 6 e 9).
- `WaitForInputIdle` volta cando meiga quedou esperando mensaxes coa xanela xa pintada, como en [`check-window.ps1`](ferramentas.md#toolscheck-windowps1), e o cronómetro párase.
- O que non se conta: despois, o DWM compón a pantalla co fotograma novo e, por Escritorio remoto, envíao. Iso pasa fóra de meiga e mídeo `measure.ps1` cos grupos `dwm` e `termservice`. Tampouco se conta o que tarda a shell en arrancar e escribir o seu *prompt*: lanzala é rápido, pero ela tarda moito máis en escribir, e o que escribe chega a meiga despois do primeiro fotograma, coma calquera outra saída.

```powershell
        if (-not $process.CloseMainWindow()) {
            throw "Could not ask the window of $exe to close."
        }
        # The window closes as the shell of the first tab starts: meiga waits
        # for its session to end, which gets stuck if the shell still
        # connects to its console (ADR 0011 and ADR 0026).
        $exitSeconds = $TimeoutSeconds + 10
        if (-not $process.WaitForExit($exitSeconds * 1000)) {
            throw "$exe was still running $exitSeconds s after its window was asked to close."
        }
        if ($process.ExitCode -ne 0) {
            throw "$exe ended with exit code $($process.ExitCode) instead of 0."
        }
    }
    finally {
        if (-not $process.HasExited) {
            $process.Kill()
        }
        $process.Dispose()
    }
    # Let the closed window disappear before the next start.
    Start-Sleep -Milliseconds 500
    $clock.Elapsed.TotalMilliseconds
}
```

- Cada arranque pecha a xanela e comproba que meiga remata co código 0, como `check-window.ps1`: o tempo dun programa que non funciona non vale de nada. Se falla, o script detense co erro.
- **A espera a que remate meiga**, desde o mantemento M2, dura `$TimeoutSeconds` + 10 s: 20 s por defecto. Antes de saír, meiga agarda a que rematen as sesións das súas tabs ([ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 1), e eiquí a xanela péchase mentres arranca a shell da primeira tab. Normalmente a sesión remata en milisegundos. Pero, se a shell aínda se está a conectar á súa consola cando esta se pecha, como pode pasar nunha máquina cargada, a sesión queda bloqueada, e o seu fío escritor remata os seus programas cando pasan 10 s sen que remate ningún ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md), decisión 6, e [ADR 0026](../adr/0026-o-peche-das-sesions-ao-sair.md), decisión 3): entón meiga sae uns 10 s despois de pecharse a xanela. Ata a 2.8, meiga saía sen agardar, e esa sesión quedaba bloqueada para sempre; o script agardaba só `$TimeoutSeconds`. A espera non conta no tempo do arranque: o cronómetro xa parou despois de `WaitForInputIdle`.
- `Start-Sleep -Milliseconds 500`: deixa que a xanela pechada desapareza antes do seguinte arranque, para que a súa animación non se mesture coa medición.
- A última liña devolve os milisegundos: en PowerShell, o valor dunha expresión solta é o resultado da función.

```powershell
# meiga reads its configuration from %APPDATA%\meiga\config.toml: an empty
# folder instead gives it its default values, whatever the user has there.
# And it saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR
# 0049), and restores it (ADR 0050): a folder of its own keeps the one of
# the user as it is, and does not restore it.
$appdata = Join-Path ([IO.Path]::GetTempPath()) "meiga-measure-startup-$PID-appdata"
$localappdata = Join-Path ([IO.Path]::GetTempPath()) "meiga-measure-startup-$PID-local"
try {
    $null = New-Item -ItemType Directory -Force -Path $appdata, (Join-Path $localappdata 'meiga')
    Write-Host "Starting $exe $Warmup + $Runs times..."
    for ($run = 1; $run -le $Warmup; $run++) {
        $null = Measure-Start
    }
    $start = Get-Date
    $times = for ($run = 1; $run -le $Runs; $run++) {
        [pscustomobject]@{ run = $run; ms = Measure-Start }
    }
}
finally {
    Remove-Item -LiteralPath $appdata -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $localappdata -Recurse -Force -ErrorAction SilentlyContinue
}
```

- **O `APPDATA` baleiro**, desde a 2.5: un cartafol novo no cartafol temporal de Windows, co número do proceso de PowerShell (`$PID`) no nome, para que dúas medicións á vez non compartan cartafol. Créase unha vez, antes dos arranques, e úsano todos. `$appdata` defínese despois da función, pero antes de chamala: `Measure-Start` le a variábel cando se executa, e atópaa entón no script.
- **O `LOCALAPPDATA` propio**, desde a 7.1, coma di o comentario: outro cartafol novo, `-local`, que se crea e se usa coma o do `APPDATA`. meiga garda nel a súa sesión ([ADR 0049](../adr/0049-o-gardado-da-sesion.md), decisión 4) cando o script pecha a xanela de cada arranque, despois de que o cronómetro parase, e non no `session.toml` de quen mide. E escribe nel os scripts da súa integración da shell, `meiga.ps1` e `meiga.bash`, só no primeiro arranque, que é de quecemento se `-Warmup` non é 0: nos outros xa están, coma nun equipo onde meiga xa correu, e o tempo dos que contan non inclúe escribilos. Ata a 7.1, meiga escribíaos no `LOCALAPPDATA` de quen mide, se non estaban ou eran outros. Desde a 7.2, coma di o comentario, o cartafol propio fai tamén que meiga non restaure a sesión de quen mide, que cambiaría o que se mide: a xanela, onde estaba, e as súas tabs; e cada arranque empeza sen a sesión do anterior, ou coa de `-Session` (ver `Measure-Start`).
- O `finally` borra os dous cartafoles ao rematar os arranques, e tamén se un falla ou se se cancela o script con Ctrl+C. Desde a 7.1, créanse ao principio do `try`, cun só `New-Item`, que recibe as dúas rutas: se non se pode crear o segundo, o `finally` borra o primeiro, que non queda no cartafol temporal. Ata a 6.5, o do `APPDATA`, o único, creábase antes do `try`. Desde a 7.2, a segunda ruta é o cartafol `meiga` do `LOCALAPPDATA`, que `New-Item` fai co seu pai: alí copia `Measure-Start` o arquivo de `-Session` antes do primeiro arranque, cando meiga aínda non o fixo. `-Recurse` borra tamén o que haxa dentro. `-ErrorAction SilentlyContinue` fai que, se non se pode borrar, ou non existe, o script siga: co `$ErrorActionPreference = 'Stop'` do principio, un erro ao borralo pararía o script antes de mostrar o resultado.
- O **quecemento**: o primeiro arranque despois de compilar ou de reiniciar le o executábel do disco, e o antivirus analiza o arquivo novo. Os seguintes atópano xa na memoria (a caché de arquivos de Windows). Os arranques de quecemento fanse pero non contan.
- `$times` recolle un obxecto por arranque.

```powershell
# Nearest-rank percentile of the sorted times.
$sorted = @($times.ms | Sort-Object)
function Get-Percentile([double]$Percent) {
    $sorted[[int][math]::Max(0, [math]::Ceiling($Percent / 100 * $sorted.Count) - 1)]
}
$middle = [int][math]::Floor($sorted.Count / 2)
$median = if ($sorted.Count % 2) { $sorted[$middle] } else { ($sorted[$middle - 1] + $sorted[$middle]) / 2 }
```

- `$times.ms` colle a propiedade `ms` de todos os obxectos, e `Sort-Object` ordénaos de menor a maior. `@(…)` garante un array aínda que só haxa un arranque.
- A **mediana** é o valor do medio: a metade dos arranques foi máis rápida e a outra metade máis lenta. Cun número par de arranques, a media dos dous do medio.
- O **percentil 95** (`p95`) é o tempo que non superou o 95 % dos arranques. Calcúlase polo método do rango máis próximo: na lista ordenada, o elemento da posición ⌈0,95 · n⌉, contando desde 1 (de aí o `- 1`, porque os arrays empezan en 0).
- Por que a mediana e o p95, e non a media: un só arranque lento, porque o antivirus ou outro programa colleron a CPU nese momento, moveríaa moito. A mediana di como é un arranque normal, e o p95, como son os lentos.

```powershell
$times | ForEach-Object {
    [pscustomobject]@{ run = $_.run; ms = $_.ms.ToString('0.000', $invariant) }
} | Export-Csv -LiteralPath $file -NoTypeInformation -Encoding utf8NoBOM
```

Os milisegundos escríbense con tres decimais e coa cultura invariante, para que o CSV leve sempre un punto decimal.

A CI executa o script con `-Runs 3 -Warmup 1` (ver [Código › .github](github.md#empaquetar-e-comprobar-o-executábel)), só para comprobar que segue funcionando: os tempos dunha máquina compartida non se comparan con nada. Desde a 7.2, nun paso propio, execútao tamén dúas veces con `-Session`, sobre as dúas sesións de [`tools/perf/sessions/`](#toolsperfsessions), con `-Runs 5 -Warmup 1` e as etiquetas `restore-1` e `restore-30`: mostra as dúas medianas, e non xulga nada ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md), decisión 10). Na execución manual da rama da 7.2 (49471881457), as medianas foron de 37,3 ms con 1 tab e de 38,4 ms con 30, en cinco arranques de cada; e, no paso de antes, sen sesión, coa xanela que escolle Windows, de 34,1 ms en tres. Na primeira execución do PR (49475792588), nun *runner* máis lento, 50,7 ms con 1 tab, 46,9 ms con 30 e 47,6 ms sen sesión: a diferenza entre 1 e 30 tabs cambia de signo dunha execución a outra. Na 7.3, coas dúas sesións na versión 2, na terceira execución manual da rama (49884732054): 36,1 ms con 1 tab, 34,3 ms con 30 e 31,5 ms sen sesión; e na primeira do PR (50001948761), 33,3 ms con 1 tab, 36,1 ms con 30 e 33,9 ms sen sesión.

## `tools/perf/sessions/`

Desde a subfase 7.2. As dúas sesións que restaura meiga cando [`measure-startup.ps1`](#toolsperfmeasure-startupps1) as recibe en `-Session` ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md), decisión 10): `1-tab.toml`, cunha tab, e `30-tabs.toml`, con trinta, coma nun equipo onde meiga xa correu. Son arquivos `session.toml` da versión 2, desde a 7.3, coma os escribe meiga ([Código › meiga-core › `saved.rs`](meiga-core.md#cratesmeiga-coresrcsavedrs)), pero sen os puntos por polgada da xanela, `dpi`, que meiga escribe despois de `height`: sen eles, meiga non escala a xanela, e a medición abre sempre a mesma, en calquera monitor ([ADR 0051](../adr/0051-a-recuperacion-ante-erros.md), decisión 6). Na 7.2 eran da versión 1, que meiga segue lendo, e garda coma 2 (decisión 4). As dúas teñen a mesma xanela, en 40, 40, de 960 × 640 píxeles, sen maximizar, e tabs do perfil `PowerShell`, o PowerShell 7 que atopa meiga, en cartafoles que ten calquera Windows, tamén o *runner* da CI. Sen PowerShell 7, as tabs corren o perfil por defecto, Windows PowerShell (ADR 0050, decisión 7).

```toml
version = 2

[window]
x = 40
y = 40
width = 960
height = 640
maximized = false
active = 1

[[tab]]
profile = "PowerShell"
folder = 'C:\Windows'
```

**`1-tab.toml`**: unha tab, a activa, en `C:\Windows`, coma a ruta a escribe meiga, entre comiñas simples. meiga arráncaa ao abrirse, coma a primeira tab dun arranque sen sesión, pero no seu cartafol, coa xanela onde di o arquivo.

```toml
version = 2

[window]
x = 40
y = 40
width = 960
height = 640
maximized = false
active = 30

[[group]]
name = "web"
color = "blue"
collapsed = false

[[group]]
name = "build"
color = "green"
collapsed = true

[[group]]
name = "docs"
color = "red"
collapsed = false

[[tab]]
profile = "PowerShell"
folder = 'C:\Windows'

[[tab]]
profile = "PowerShell"
folder = 'C:\Windows\System32'
…
```

**`30-tabs.toml`**: trinta tabs, a última activa, e tres grupos, `build` pregado. As tabs van de cinco en cinco, cada cinco nos mesmos cartafoles, por esta orde: `C:\Windows`, `C:\Windows\System32`, `C:\Users`, `C:\ProgramData` e `C:\Program Files`.

| Tabs | Grupo | Con nome |
|---|---|---|
| 1 a 5 | ningún | a 3.ª, `tab 3` |
| 6 a 10 | `web`, azul | a 10.ª, `tab 10` |
| 11 a 15 | `build`, verde, pregado | ningunha |
| 16 a 20 | ningún | a 17.ª, `tab 17` |
| 21 a 25 | `docs`, vermello | a 24.ª, `tab 24` |
| 26 a 30 | ningún | ningunha |

meiga arranca só a trixésima, a activa; as outras 29 agardan, sen terminal nin sesión, ata que se mostren (ADR 0050, decisións 6 e 9). O arranque fai a xanela do modelo coas trinta tabs e os seus grupos ([Código › meiga-core › `model/window.rs`](meiga-core.md#cratesmeiga-coresrcmodelwindowrs)) e as tabs que agardan, e debuxa a barra, coa franxa que despraza as que non caben. Na 7.2, en roldas alternadas, a mediana do arranque foi a mesma sen sesión, cunha tab e con trinta, dentro dun 2 %, e o p95 das trinta, algo maior ([Subfases › 7.2](../subfases/7.2-restauracion.md)).

## `tools/perf/measure-frames.ps1`

Mide canto custan os fotogramas de meiga: un **parcial**, que presenta unha parte pequena da xanela; un **completo**, que a presenta enteira; un **completo de texto**, que ademais debuxa en cada cela a tinta do seu glifo; e, desde a subfase 8.3, un **completo de texto sobre o degradado**, o mesmo sobre o degradado do fondo de lousa, que mestura a tinta de cada glifo coa cor de cada fila de píxeles ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4). Abre meiga maximizado nun modo de medición ([`--bench`](meiga.md#cratesmeigasrcbenchrs)), que debuxa fotogramas sen parar, e co rexistro dos fotogramas ([`--trace-frames`](meiga.md#cratesmeigasrctracers)). Mentres tanto, [`measure.ps1`](#toolsperfmeasureps1) mide meiga, `dwm.exe` e o servizo de Escritorio remoto.

```powershell
.\tools\perf\measure-frames.ps1                             # os catro modos, 3 + 20 s cada un
.\tools\perf\measure-frames.ps1 -Mode text -Duration 60
.\tools\perf\measure-frames.ps1 -Duration 3 -Warmup 1       # como na CI
```

Mentres mide, non uses o equipo: as outras xanelas e o rato cambian o traballo de `dwm.exe` e do Escritorio remoto.

Saída:

```text
Measuring partial frames: 3 s of warm-up and 20 s of measurement...
Measuring full frames: 3 s of warm-up and 20 s of measurement...
Measuring text frames: 3 s of warm-up and 20 s of measurement...
Measuring gradient frames: 3 s of warm-up and 20 s of measurement...

mode     width height fps kpixels compose_us compose_p95_us present_us present_p95_us
----     ----- ------ --- ------- ---------- -------------- ---------- --------------
partial      …      …   …       …          …              …          …              …
full         …      …   …       …          …              …          …              …
text         …      …   …       …          …              …          …              …
gradient     …      …   …       …          …              …          …              …

mode     meiga_cpu_pct meiga_ctx_per_s meiga_mb dwm_cpu_pct rdp_cpu_pct
----     ------------- --------------- -------- ----------- -----------
partial              …               …        …           …           …
full                 …               …        …           …           …
text                 …               …        …           …           …
gradient             …               …        …           …           …

kpixels: thousands of pixels presented by a frame. Times in microseconds: median and 95th percentile.
CPU in % of one core: meiga, dwm.exe and the Remote Desktop service (rdp).
Saved …\.perf\frames-20261108-005924-meiga.csv
```

Unha fila por modo:

| Columna | Que é |
|---|---|
| `width` e `height` | O tamaño da xanela, maximizada. |
| `fps` | Os fotogramas por segundo: como moito 30 por Escritorio remoto e 60 en local, o intervalo de `max_fps = "auto"` ([ADR 0017](../adr/0017-os-fotogramas-por-escritorio-remoto.md)). |
| `kpixels` | Os miles de píxeles que presenta un fotograma (a mediana). Nos parciais, uns 5: o cadrado e o sitio onde estaba son un rectángulo de 80 × 64. Nos completos, nos de texto e nos do degradado, os da xanela enteira. |
| `compose_us` e `compose_p95_us` | O tempo de compoñer un fotograma, en microsegundos: a mediana e o percentil 95. |
| `present_us` e `present_p95_us` | O tempo de presentalo. |
| `meiga_cpu_pct`, `meiga_ctx_per_s` e `meiga_mb` | A CPU de meiga, en % dun núcleo, os seus espertares por segundo e a súa memoria privada máxima, en MB. |
| `dwm_cpu_pct` e `rdp_cpu_pct` | A CPU de `dwm.exe`, que compón as xanelas na pantalla, e a do servizo de Escritorio remoto, que envía a pantalla ao outro equipo. |

Comparar `partial` e `full` di canto custan os píxeles: a meiga, que os compón e os presenta, e ao resto do sistema, que os compón na pantalla e, por Escritorio remoto, os codifica e os envía. Comparar `full` e `text` di canto custa o texto: os dous presentan a xanela enteira, pero en `text` cada cela busca o seu glifo na caché e debuxa a súa tinta. E comparar `text` e `gradient`, desde a 8.3, di canto custa o degradado: os dous debuxan o mesmo texto, pero en `gradient` cada fila de píxeles ten a súa cor, e a tinta de cada glifo mestúrase coa cor da súa fila, sen a caché dos pares de cores do texto liso (ver [Código › meiga-render › `text.rs`](meiga-render.md#cratesmeiga-rendersrctextrs)). Na 8.3, un fotograma enteiro de texto custaba un 31 % máis co degradado ca liso ([ADR 0054](../adr/0054-os-temas-e-a-aparencia.md), decisión 4).

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-Mode` | `all` | `partial`, `full`, `text`, `gradient` ou `all`: os catro, un despois do outro; ata a 8.2, sen `gradient`, os tres. |
| `-Duration` | 20 | Os segundos de cada medición. |
| `-Warmup` | 3 | Os segundos entre que se abre meiga e empeza a medición. |
| `-Path` | `target\release\meiga.exe` | O executábel que se mide. |
| `-Label` | `meiga` | O nome da medición, para os arquivos. |
| `-OutDir` | `.perf\` | O cartafol dos arquivos. |

Garda, en `.perf\` e fóra de Git porque os números dependen da máquina:

- `frames-<data>-<nome>.csv`: a táboa, cunha fila por modo e co punto como separador decimal;
- `frames-<data>-<nome>-partial.trace.csv`, `…-full.trace.csv`, `…-text.trace.csv` e `…-gradient.trace.csv`: o rexistro dos fotogramas de cada modo;
- `measure-<data>-<nome>-frames-partial.csv`, `…-full.csv`, `…-text.csv` e `…-gradient.csv`: o resultado completo de `measure.ps1`, con todos os grupos e procesos.

Explicación por partes:

```powershell
function Measure-Mode([string]$Bench) {
    $log = Join-Path $OutDir "frames-$stamp-$Label-$Bench.trace.csv"
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $true
    $info.WindowStyle = [Diagnostics.ProcessWindowStyle]::Maximized
    $info.Arguments = "--bench $Bench --trace-frames `"$log`""
    $process = [Diagnostics.Process]::Start($info)
```

- **Maximizada**, para medir sempre co tamaño da pantalla, que é o peor caso dos fotogramas completos.
- `UseShellExecute = $true`: Windows abre o programa como desde o Explorador ou un acceso directo, co modo de xanela de `WindowStyle`. meiga úsao ao mostrar a xanela (`SW_SHOWDEFAULT`, ver [Código › meiga-win](meiga-win.md#windowrun)).
- Os argumentos van nun só texto, e a ruta do rexistro entre comiñas, por se ten espazos.
- Ao contrario ca [`measure-startup.ps1`](#toolsperfmeasure-startupps1), non lle cambia o `APPDATA`: nos modos de medición, meiga non le o `config.toml` nin lanza ningún programa. Tampouco en `gradient`, que usa sempre o degradado de lousa: desde a 8.3, os modos de medición debuxan coas cores de lousa, as de meiga ata a 8.2, para que as medicións se poidan comparar coas de antes.

```powershell
        $idle = try { $process.WaitForInputIdle(10000) } catch { $false }
        if (-not $idle) {
            throw "$exe did not open its window."
        }
        Start-Sleep -Seconds $Warmup
        $rows = @(& $measure -Id $process.Id -Duration $Duration -Label "$Label-frames-$Bench" -OutDir $OutDir -Quiet -PassThru)
        if (-not $process.CloseMainWindow() -or -not $process.WaitForExit(10000)) {
            throw "$exe did not close its window."
        }
```

- Espera a que se abra a xanela e, despois, o **quecemento**: os primeiros fotogramas, mentres Windows e meiga rematan de arrancar, non contan. En `text` e en `gradient`, os glifos rasterízanse nos primeiros fotogramas, antes da medición, así que os que se miden só os buscan na caché; e en `gradient`, calcúlanse tamén neles as cores das filas do degradado, que se gardan mentres a xanela non cambia de alto.
- `measure.ps1` mide meiga polo seu número de proceso (`-Id`), sen mostrar nada (`-Quiet`), e devolve as filas como obxectos (`-PassThru`).
- Despois pecha a xanela e, como os outros scripts, comproba que meiga remata co código 0.

```powershell
    $frames = @(Import-Csv -LiteralPath $log | Where-Object {
            $_.kind -eq 'frame' -and [double]::Parse($_.time_ms, $invariant) -ge $Warmup * 1000
        })
    …
    $first = [double]::Parse($frames[0].time_ms, $invariant)
    $last = [double]::Parse($frames[-1].time_ms, $invariant)
```

- Só contan as liñas `frame` de despois do quecemento: non o `compose` nin os `paint` do arranque. `time_ms` conta desde que meiga abriu o rexistro, xusto antes de crear a xanela.
- `[double]::Parse(…, $invariant)` le os milisegundos co punto decimal do rexistro, sexa cal sexa o idioma de Windows.
- `fps`: os fotogramas que hai despois do primeiro, divididos polo tempo entre o primeiro e o último.
- As medianas e os percentís 95 calcúlanse como en [`measure-startup.ps1`](#toolsperfmeasure-startupps1).

```powershell
    $group = @{}
    foreach ($row in $rows | Where-Object kind -EQ 'group') {
        $group[$row.group] = $row
    }
```

Das filas de `measure.ps1` só se usan as dos grupos: `terminal`, que é o proceso medido, meiga; `dwm`; e `termservice`, o servizo de Escritorio remoto (ver [Os grupos](#os-grupos)).

A CI executa o script con `-Duration 3 -Warmup 1` (ver [Código › .github](github.md#empaquetar-e-comprobar-o-executábel)), só para comprobar que funciona: os números dunha máquina compartida non se comparan con nada.

## `tools/perf/measure-explorer.ps1`

Desde a subfase 5.7. Mide o panel do explorador de `meiga.exe` da tecla ao fotograma que mostra o seu resultado, e o que gasta meiga co panel quedo e despois de pechalo: o kit da porta de rendemento do explorador ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md); [Subfases › 5.7](../subfases/5.7-porta.md)). Os *benchmarks* do explorador, que se nomean ao principio deste documento, miden as mesmas partes dentro do proceso, sen a xanela; este script mide o `meiga.exe` *release* de verdade, co seu rexistro dos fotogramas ([`--trace-frames`](meiga.md#cratesmeigasrctracers)), e, desde a 8.6, debuxando tamén coa sesión desconectada ou bloqueada ([`--draw-unseen`](meiga.md#cratesmeigasrcoptionsrs)): a tecla chega á xanela, meiga fai o seu traballo, e o resultado sae no seu fotograma, ao ritmo dos fotogramas, que é o que nota quen usa o panel ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 1). Coma a porta da 2.10, que o facía con scripts da sesión, fóra do repositorio ([Subfases › 2.10](../subfases/2.10-porta.md)), publica as teclas na xanela coma mensaxes, e non as simula co teclado: así mide tamén coa sesión do Escritorio remoto desconectada ou bloqueada, sen ninguén diante ([Tecnoloxías › Medir unha xanela sen ninguén diante](../tecnoloxias.md#79-medir-unha-xanela-sen-ninguén-diante)).

```powershell
.\tools\perf\measure-explorer.ps1 -Away                          # todas as partes, sen ninguén na sesión
.\tools\perf\measure-explorer.ps1 -Rounds 1 -Unit Open, Filter   # unha proba curta, sen tocar nada
.\tools\perf\measure-explorer.ps1 -Unit Idle -Rounds 3           # só o repouso e a memoria
```

Con `-Away`, arráncao e desconecta o Escritorio remoto, ou bloquea a sesión: cada parte da medición (*unit*, no script) agarda a que a sesión leve 60 s así e, se alguén a conecta ou a desbloquea mentres corre, para no momento, e corre outra vez despois; `measure.log` di en que vai. Sen `-Away`, as partes corren no momento, para probar o script: entón non toques nada mentres corre, e os números só valen o tranquila que estea a máquina. Se non se lle dá `-Path` e non hai `target\release\meiga.exe`, compílao antes con `cargo build --release -p meiga`. Coma `measure.ps1`, necesita un PowerShell de 64 bits.

**O que toca.** meiga corre cun `APPDATA` e un `LOCALAPPDATA` propios, no cartafol temporal, e o programa da súa tab é unha PowerShell que non le nada e só lle di o seu cartafol: os axustes de quen mide, os historiais das súas shells e o seu meiga instalado non se tocan. Desde a 7.2, antes de cada arranque, borra a sesión que gardou alí o meiga de antes, que meiga restauraría ([ADR 0050](../adr/0050-a-restauracion-preguiceira.md), decisión 11). As partes que pegan usan o portapapeis: cada unha garda o seu texto ao empezar, cando xa non hai ninguén na sesión, e devólveo ao rematar, ou baléirao se estaba baleiro, tamén se a interrompen ou falla; pero, se alguén copiou outra cousa mentres tanto, déixaa. Se ten outra cousa ca un texto simple, coma unha imaxe, arquivos ou un texto con formato (HTML, RTF), que non podería devolver, ou un texto que o seu programa deixa fóra do historial do portapapeis, coma un contrasinal, que borrará despois, ou se outro programa o ten aberto, a parte non pega, e o portapapeis queda coma estaba. Os textos que pon, e o que devolve, van co formato que os deixa fóra do historial do portapapeis de Windows e do portapapeis na nube, e cunha marca propia, que os distingue dos doutros programas ([Tecnoloxías › O portapapeis de Windows](../tecnoloxias.md#46-o-portapapeis-de-windows)). Ao rematar, tamén despois dun erro, pecha meiga e borra os cartafoles que fixo, tamén o do 9P. A xanela de meiga vai detrás das outras.

Saída, cos números e as rutas que dependen da máquina coma `…`, e sen a hora coa que empeza cada liña:

```text
measure-explorer: Open, Filter, Search, Wsl, Idle; 11 counted rounds, after one that is not, but in idle; each unit runs once the session has been disconnected or locked for 60 s (-Away).
  meiga: …\target\release\meiga.exe
  results: …\.perf\explorer\20261205-120000
  made 5 000 entries in …\meiga-measure-explorer-1234\entries in … s
  made 5 000 entries in \\wsl.localhost\Ubuntu\var\tmp\meiga-measure-explorer-1234, through 9P, in … s
Waiting: somebody is at the session, which is active and unlocked; with -Away, the units run only while it is disconnected or locked.
Waiting: the session is disconnected and locked, for less than 60 s.
[open] try 1: the session is disconnected and locked, … busy cores
  meiga 01-open (…): client …x… at … DPI, panel …x… with … rows, a frame every … ms at most
[open] round 0: open … ms, F5 … ms, open again … ms
…
[open] done in … s
…

Unit   Metric                                                                N Median P95 Max Of          Budget Result
----   ------                                                                - ------ --- --- --          ------ ------
open   Ctrl+Shift+E from another folder: key to its entries                 11 …      …   …   ms          50     …
open   F5: key to the entries read again                                    11 …      …   …   ms          50     …
open   Ctrl+Shift+E again: key to the entries that it kept                  11 …      …   …   ms          16     …
filter cancion: slowest key of each round                                   11 …      …   …   ms          16     …
…
filter every key                                                           220 …      …   …   ms          16     …
search readme, pasted: key to the first entries found below                 11 …      …   …   ms          100    …
search readme, typed: slowest key to entries found below                    11 …      …   …   ms          100    …
…
search zqzq, typed: no entry has it                                          0 -      -   -   ms                 no samples
…
idle   panel open, caret stopped: processor                                 11 …      …   …   % of a core 0.05   …
…
idle   private memory over the one before, the panel open on 5 000 entries  11 …      …   …   MB          1      …
…

Notes:
  filter, every key: the slowest: …, key …, round …
…
Times from the key to the moment that the script read the line of its frame: an upper bound. Budgets: 50 ms (5.1), 16 ms (5.3) and 100 ms (5.4), also through 9P, and the ones of opening the panel again, of idle and of memory (5.7, ADR 0043).
Results: …\.perf\explorer\20261205-120000
```

- **As primeiras liñas** din o que vai medir, onde está o `meiga.exe` e onde quedan os resultados, e canto levou facer os cartafoles inventados, o de Windows e o do 9P. Con `-Away`, `Waiting:` di por que agarda, unha vez por cada motivo.
- **Cada parte** empeza cun intento (`try`), co estado da sesión e os procesadores ocupados nese segundo; despois, cada meiga que arranca, co tamaño da súa área cliente, a escala, o tamaño do panel, as filas que caben nel e o intervalo dos fotogramas; e unha liña por rolda. Unha parte interrompida di `DISTURBED`, e unha que falla, `FAILED`.
- **A táboa** ten unha fila por medida: a parte (`Unit`), a medida (`Metric`), cantas mostras (`N`), a mediana, o percentil 95 e a máis alta, a unidade (`Of`), o orzamento (`Budget`) e o resultado. As notas, debaixo, din o que non cabe nela.

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-Path` | `target\release\meiga.exe` | O `meiga.exe` que se mide. Sen el, se non existe, compílao. |
| `-Rounds` | 11 | As roldas que conta cada parte, despois dunha que non conta; no repouso, sen esa, os meigas que arranca. |
| `-Repos` | `source\repos` no cartafol persoal | O cartafol debaixo do que se busca. Se non existe, a busca non se mide, e o repouso filtra no cartafol inventado. |
| `-Names` | `readme`, `mod.rs` e `zqzq` | Os nomes que busca, pegados e tecleados: un que teñen unhas poucas entradas preto do cartafol, un que teñen moitas fondo, e un que non ten ningunha. Sen caracteres de control. |
| `-Unit` | `All` | As partes: `All`, ou algunhas de `Open`, `Filter`, `Search`, `Wsl` e `Idle`. |
| `-Away` | — | Corre cada parte só coa sesión desconectada ou bloqueada. |
| `-IdleSeconds` | 20 | Canto dura cada medición do repouso, de 5 a 600 s. |

### As partes e os seus orzamentos

| Parte | Que mide | Orzamento ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md)) |
|---|---|---|
| `open` | Nun cartafol inventado de 5 000 entradas, Ctrl+Maiús+E mentres o explorador mostra outro cartafol, que abre o panel sen entradas, ata o fotograma que as debuxa; F5, que le outra vez o cartafol, ata o fotograma das súas entradas; e, despois de pechar o panel con Esc, Ctrl+Maiús+E outra vez, ata o seu primeiro fotograma, coas entradas que gardou. | 50 ms ata as entradas, o da 5.1, e 16 ms para voltar abrilo (decisións 2 e 3) |
| `filter` | Nese cartafol, as teclas dunhas escrituras do *benchmark* do filtro, cada unha ata o seu fotograma, cunha pausa despois de cada unha: unha palabra letra a letra, sen o acento, que escriben as teclas de calquera distribución do teclado (`cancion`), Retroceso ata baleirar o filtro, unha letra que teñen case todos os nomes (`e`), letras que non ten ningún (`zqzq`) e unha pegada (Ctrl+V). De cada escritura, a súa tecla máis lenta de cada rolda; e todas as teclas xuntas. | 16 ms por tecla, o da 5.3 (decisión 2) |
| `search` | Debaixo de `-Repos`, cada un de `-Names`, pegado, despois dun F5 que empeza un percorrido novo, e tecleado, unha tecla cada 100 ms, ata o primeiro fotograma que mostra entradas atopadas debaixo do cartafol. Dun nome tecleado, a súa tecla máis lenta. Un nome que non ten ningunha entrada dá o fin da súa busca, pegado. | 100 ms, o da 5.4 (decisión 2); o fin dunha busca sen entradas, ningún |
| `wsl-open`, `wsl-filter` e `wsl-search` | O mesmo polo 9P, na primeira distribución de WSL que lista meiga, a por defecto primeiro: o cartafol inventado faise no seu `/var/tmp` polo seu recurso, `\\wsl.localhost`, e bórrase ao final; e a busca, debaixo de `/usr`. | Os mesmos, coa distribución arrancada; na busca, só o primeiro de `-Names`, preto do cartafol (decisión 4) |
| `idle` | En `-Rounds` meigas novos: a memoria privada antes de abrir o panel, con el aberto nas 5 000 entradas, despois dunha busca debaixo de `-Repos`, e 5 s despois de pechalo; e, durante `-IdleSeconds`, co panel aberto despois desa busca, xa sen pestanexar o cursor do filtro, e despois de pechalo: os espertares de meiga, os do fío da súa xanela e os dos fíos do explorador, a CPU, os fotogramas e os fíos. | Ningún espertar da xanela nin dos fíos do explorador, ningún fotograma e 0,0 % dun núcleo, menos de 0,05; ningún fío do explorador despois de pechar o panel; e, sobre a memoria de antes, menos de 1 MB co panel aberto, 20 MB despois da busca e 3 MB despois de pechalo (decisións 5 e 6) |

- **As roldas.** Cada parte, salvo `idle`, fai unha rolda de quecemento, que non conta, coma os arranques de quecemento de `measure-startup.ps1`, e despois `-Rounds` roldas. De cada medida, a mediana, o percentil 95 e a máis alta van fronte ao orzamento da súa subfase: `within` se a mediana e o percentil 95 quedan dentro, `p95 over` se só a mediana, `over` se a mediana pasa, e nada se a medida non ten orzamento. O percentil 95 é o do rango máis próximo, coma en [`measure-startup.ps1`](#toolsperfmeasure-startupps1): con 11 roldas, é a máis alta.
- **Unha cota alta.** Cada tempo vai desde que o script publica a tecla ata que le no rexistro a liña do fotograma que mostra o resultado: inclúe ler o rexistro, coma na porta da 2.10. Cada mostra garda tamén a parte de meiga, ata que presentou o fotograma (`meiga_ms`).
- **O ritmo dos fotogramas.** meiga debuxa como moito un fotograma por intervalo, 33 ms nunha sesión do Escritorio remoto e 17 ms nunha local ([ADR 0017](../adr/0017-os-fotogramas-por-escritorio-remoto.md)), e un cambio que non debuxa nada, coma F5 ata que chegan as entradas, conta tamén coma fotograma: o que chega menos dun intervalo despois doutro fotograma agarda polo seguinte.

### Como atopa o fotograma de cada paso

O rexistro di que zonas presentou cada fotograma, e o script calcula onde van as partes do panel coma as dispón meiga ([ADR 0038](../adr/0038-o-panel-do-explorador.md); [Código › meiga-core › `ui/explorer.rs`](meiga-core.md#cratesmeiga-coresrcuiexplorerrs)), coma [`check-explorer.ps1`](ferramentas.md#toolscheck-explorerps1):

- **As entradas dun cartafol** chegan nun fotograma que debuxa todo o panel. A tecla que abre o panel debúxao no momento, así que as súas entradas van no último fotograma sobre todo el; F5 non debuxa nada ata que chegan. Un cartafol que leva máis de 0,3 s di antes «Reading…», tamén sobre todo o panel, e entón o script agarda o fotograma das entradas.
- **O fotograma dunha tecla** é o primeiro que meiga empezou despois dela, no seu reloxo, que o script relaciona co seu polas liñas que leu en canto meiga as escribiu.
- **A busca.** Cada cambio do filtro borra o que atopara a busca, e o seu fotograma debuxa o filtro e a lista. Despois, a busca só debuxa a lista cando trae entradas atopadas debaixo do cartafol; cando só as conta, debuxa a fila do filtro, coma o cursor. Así, o primeiro fotograma despois do da tecla que debuxa na lista mostra entradas atopadas debaixo ou, para un nome que non ten ningunha, o fin da busca, «No matching entries.»: o script distíngueos movendo entón o punteiro por riba da primeira fila, que só resalta unha entrada.
- **O temporizador.** Mentres a busca debuxa, meiga fai como moito un fotograma por intervalo, así que o fotograma dunha tecla pode chegar co seu temporizador, un intervalo despois, xa coas primeiras entradas. O script teclea cada tecla cando pasou un intervalo desde o último fotograma, se pode; e, dunha tecla cuxo fotograma chegou igual co temporizador, conta o seguinte que debuxa na lista, unha cota alta, e di nas notas cales serían as teclas máis lentas se ese fotograma xa tivese as súas entradas.

### O resumo e os arquivos

Os resultados van a `.perf\explorer\<data>-<hora>\`, no repositorio, fóra de Git, porque describen a máquina:

- `summary.csv` e `summary.json`: as filas da táboa, coas súas notas. O JSON leva tamén os parámetros; o contorno: o `meiga.exe`, o seu tamaño e a súa data, o *commit*, a versión de Windows, os procesadores, se a sesión é remota e o seu estado, a pantalla, os tempos do cursor, a versión de PowerShell, o programa da tab, `-Repos` e se existe, e a distribución; e, de cada parte, como foi: o estado, os intentos, os fallos, as interrupcións, os segundos, os procesadores ocupados, a sesión, se puido pegar (`pastes`, nas que pegan), a disposición da xanela e o erro, se o houbo.
- As mostras de cada parte: `open.csv`, `filter.csv`, `search.csv` e `search-keys.csv`, e o mesmo con `wsl-` diante, cunha fila por medida, tamén as da rolda que non conta (`counted`), e `search-keys.csv` unha por tecla; e `idle-points.csv`, a memoria e os fíos en cada punto, e `idle-windows.csv`, cada medición do repouso.
- `frames-<NN>-<parte>.csv`: o rexistro dos fotogramas de cada meiga, co seu número de orde.
- `measure.log`: as liñas da consola, coa hora, e a táboa.

| Columna de `summary.csv` | Que é |
|---|---|
| `unit` e `metric` | A parte e a medida. |
| `of` | A unidade: `ms`, `/s`, `% of a core`, `frames`, `threads` ou `MB`. |
| `n` | As mostras. |
| `median`, `p95` e `max` | A mediana, o percentil 95 e a máis alta. |
| `budget` | O orzamento, ou nada. |
| `result` | `within`, `p95 over`, `over`, nada sen orzamento, ou `no samples`. |
| `note` | O que non cabe nas columnas: cantas medidas dixeron «Reading…», a tecla máis lenta, as roldas sen entradas e as teclas co fotograma tardío. |

Os números levan o punto decimal, sexa cal sexa o idioma de Windows. O código de saída é 0 tamén se algunha medida pasa o seu orzamento, que xulga quen mide, e 1 só se algunha parte non se puido medir.

### Os límites do kit

O que o kit non comproba, e hai que ter en conta ao ler os seus números:

- **Que chegaron as entradas.** O fotograma que debuxa todo o panel despois da tecla conta coma o das entradas, sen mirar que as mostra: se meiga non puidese ler o cartafol, contaría o fotograma que debuxa o seu erro. Na busca, un nome que non atopa ningunha entrada en ningunha rolda só dá filas sen orzamento, coma `zqzq`: pegado, o fin da súa busca, e tecleado, `no samples`. O código de saída segue sendo 0, así que hai que mirar que os nomes que teñen entradas, coma `readme` e `mod.rs`, as atoparon. Os *benchmarks*, en cambio, fallan cando non atopan as súas ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 7).
- **Os fíos do explorador que rematan no medio.** Os espertares dos fíos do explorador son os dos fíos que hai ao final de cada medición do repouso, e os dun fío que remata entre as dúas fotografías pérdense, tamén no total de meiga: un `folder reader` que espertase e rematase dentro dunha medición non contaría en ningún espertar, nin nos fíos do final. Só se vería se espertase tamén o fío da xanela, ou se debuxase un fotograma.
- **O tamaño da busca.** O orzamento da memoria despois dunha busca, 20 MB, é o dunha busca que chega ao seu límite de 100 000 nomes ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 6), pero o kit non mira, nin garda, cantos nomes percorreu: debaixo dun `-Repos` con menos, a medida é a dunha busca máis pequena.
- **O servizo de Escritorio remoto.** `WTSQuerySessionInformationW` falla se o servizo de Escritorio remoto non corre ([Tecnoloxías › Medir unha xanela sen ninguén diante](../tecnoloxias.md#79-medir-unha-xanela-sen-ninguén-diante)): entón os dous estados da sesión son -1, a sesión nunca parece soa e, con `-Away`, as partes agardan para sempre, mentres `measure.log` di que hai alguén na sesión, co estado da conexión -1.
- **A distribución arrancada.** Os orzamentos do 9P son coa distribución arrancada ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 4). O kit arráncaa ao facer nela o cartafol inventado, ao principio, pero despois non mira que siga arrancada: se parase entre dúas partes, a primeira lectura da seguinte arrancaríaa, antes das roldas que contan; e, no medio dunha parte, nunha delas.
- **As pegadas.** Unha parte que non pode pegar, porque o portapapeis ten algo máis ca un texto simple ou un segredo, ou porque outro programa o ten aberto, mide igual, sen as pegadas: o filtro, sen a súa pegada, e a busca, só cos nomes tecleados. O código de saída segue sendo 0: dino `measure.log` e `pastes`, no rexistro da parte en `summary.json`. Para medilas, hai que deixar no portapapeis un texto simple, ou nada, antes de marchar. Os xestores de contrasinais copian os seus segredos cos formatos que os deixan fóra do historial, e bórranos despois dun tempo: o kit nunca os colle, nin os devolve. E unha pegada que falla despois doutra xa non perde o texto de quen mide: a parte deixa de pegar, e ao rematar devólveo igual.
- **O Escritorio remoto, conectado.** Con `-Away` e a sesión bloqueada pero aínda conectada polo Escritorio remoto, a redirección do portapapeis podería levar os textos que pega o kit ao portapapeis do equipo cliente; non se comprobou eiquí. Desconectar a sesión evítao.

### O comezo do script

O script empeza coma [`measure.ps1`](#toolsperfmeasureps1): a axuda, os parámetros, coa súa validación, e a comprobación da versión de PowerShell; e, coma el, para nun PowerShell de 32 bits. Os nomes de `-Names` non poden ter caracteres de control: tecléanse e péganse.

```powershell
if (-not [Environment]::Is64BitProcess) {
    throw 'This script reads structures of 64-bit Windows: run it in a 64-bit PowerShell.'
}
foreach ($name in $Names) {
    if ($name -notmatch '^[^\x00-\x1f\x7f]+$') {
        throw "The name '$name' is empty or has a control character."
    }
}
```

Os valores por defecto de `-Path` e `-Repos` póñense despois da comprobación, coma en `measure.ps1`, e resólvense contra o cartafol actual de PowerShell. Se o `meiga.exe` de por defecto non existe, compílao no repositorio; un `-Path` que non existe é un erro.

```powershell
# Not in param(): there, Windows PowerShell 5.1 leaves $PSScriptRoot empty and
# fails before the check above.
$repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$build = -not $Path
if (-not $Path) {
    $Path = Join-Path $repository 'target\release\meiga.exe'
}
$Path = [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path))
if (-not $Repos) {
    $Repos = Join-Path $HOME 'source\repos'
}
$Repos = [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Repos))
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    if (-not $build) {
        throw "$Path does not exist."
    }
    Write-Host "$Path does not exist: building it with cargo build --release -p meiga."
    Push-Location -LiteralPath $repository
    try {
        & cargo build --release -p meiga
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release -p meiga failed with exit code $LASTEXITCODE."
        }
    }
    finally {
        Pop-Location
    }
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "cargo build --release -p meiga did not make $Path."
    }
}
```

### O C# do kit

```powershell
# The Win32 calls, the clock, the reader of the frame log and the snapshots
# of the processes, in C#: they run while meiga draws, so they spin or wait
# without the overhead of PowerShell.
if (-not ('MeigaExplorerKit.Native' -as [type])) {
    Add-Type -TypeDefinition @'
```

O traballo que vai mentres meiga debuxa está en C#, coma en `measure.ps1` ([Tecnoloxías › C# dentro de PowerShell](../tecnoloxias.md#c-dentro-de-powershell)): as chamadas a Windows, o reloxo, o lector do rexistro e as fotografías dos procesos. Un bucle de PowerShell que agardase unha liña do rexistro tardaría máis en vela, e o tempo medido sería maior. O código vai no propio script, nun texto (`@' … '@`), e non nun arquivo á parte coma `ProcessSnapshot.cs`; pero, coma alí, só se compila se o tipo aínda non existe na sesión de PowerShell: despois de cambialo, hai que abrir outra.

| Clase | Que é |
|---|---|
| `Box` | Un rectángulo da área cliente da xanela, desde a esquerda e o alto, incluídos, ata a dereita e o baixo, excluídos, coma as zonas do rexistro. `Contains` di se contén outro enteiro, e `Intersects`, se se tocan. |
| `Clock` | O reloxo do script. |
| `DisturbedException` e `Guard` | Con `-Away`, o estado da sesión ao empezar unha parte, que ten que seguir igual. |
| `Native` | As funcións de Windows. |
| `ThreadInfo`, `ProcessInfo` e `Procs` | As fotografías dos procesos e dos seus fíos. |
| `Frame` e `TraceReader` | Unha liña do rexistro dos fotogramas, e o lector do rexistro mentres meiga o escribe. |
| `KeyResult` e `Typing` | Un nome tecleado, e o que trouxo cada tecla. |

```csharp
// The clock of the script, in milliseconds: the times of the posts and
// of the lines read from the frame log.
public static class Clock
{
    static readonly long origin = Stopwatch.GetTimestamp();
    public static double Ms { get { return (Stopwatch.GetTimestamp() - origin) * 1000.0 / Stopwatch.Frequency; } }
}
```

`Clock` conta en milisegundos desde que se carga a clase, co `Stopwatch` de .NET, o contador de alta resolución que nunca se axusta, coma en `measure.ps1`. Nel van os instantes nos que se publican as teclas e nos que se len as liñas do rexistro.

```csharp
// Somebody came back to the session while a unit ran with -Away.
public sealed class DisturbedException : Exception
{
    public DisturbedException(string message) : base(message) { }
}

// With -Away: the state of the session when a unit started, which has to
// stay until it ends. Check throws a DisturbedException once it changed,
// looking at most every 250 ms.
public static class Guard
{
    static bool armed;
    static int connect, locked;
    static double last;

    public static void Arm(int connectState, int lockState)
    {
        connect = connectState; locked = lockState; last = Clock.Ms; armed = true;
    }

    public static void Disarm() { armed = false; }

    public static void Check()
    {
        if (!armed) return;
        double now = Clock.Ms;
        if (now - last < 250) return;
        last = now;
        int connectNow = Native.ConnectState(), lockNow = Native.LockState();
        if (connectNow == connect && lockNow == locked) return;
        armed = false;
        throw new DisturbedException(string.Format(CultureInfo.InvariantCulture,
            "the session changed: connect state {0} -> {1}, lock state {2} -> {3}", connect, connectNow, locked, lockNow));
    }
}
```

- `Arm` garda o estado da conexión e o do bloqueo da sesión ao empezar unha parte con `-Away`, e `Disarm` deixa de miralos.
- `Check` mira outra vez, como moito unha vez cada 250 ms, e lanza `DisturbedException` se algún cambiou: alguén conectou ou desbloqueou a sesión. Chámana as esperas do script, en C# e en PowerShell (`Wait-Ms`), así que unha parte para no medio dunha espera, sen agardar a que remate. Antes de lanzala, desármase: o que fai despois a parte, coma pechar meiga, non a lanza outra vez.

`Native` declara as funcións de Windows que usa o script, e ten algunhas propias, en C#:

| Funcións | Para que |
|---|---|
| `EnumWindows`, `GetClassNameW`, `GetWindowTextW`, `IsWindowVisible` e `GetWindowThreadProcessId` | Atopan a xanela de meiga, da clase `meiga`, e unha caixa de mensaxe súa, da clase `#32770` (`WindowsOf` e `DialogOf`), e len o seu título (`TitleOf`). |
| `GetCurrentThreadId`, `PeekMessageW`, `AttachThreadInput` e `SetKeyboardState` | Comparten a entrada co fío da xanela e poñen o estado das teclas. |
| `OpenThread`, `SuspendThread`, `GetThreadContext`, `ResumeThread` e `CloseHandle` | Paran o fío da xanela mentres se publican as mensaxes dunha tecla. |
| `PostMessageW` | Publica as teclas, o punteiro e `WM_CLOSE` (`Close`). |
| `GetKeyboardLayout`, `MapVirtualKeyExW` e `VkKeyScanExW` | A distribución do teclado do fío da xanela, o código de exploración de cada tecla, e a tecla que escribe cada carácter. |
| `SetThreadDpiAwarenessContext`, `GetClientRect`, `GetWindowRect`, `ClientToScreen`, `IsZoomed`, `IsIconic`, `GetDpiForWindow`, `GetSystemMetricsForDpi` e `GetSystemMetrics` | A escala do fío do script, o tamaño, a escala e o estado da xanela, a banda de enriba das tabs (`Band`), e a pantalla. |
| `SetWindowPos` | Leva a xanela detrás das outras. |
| `GetCaretBlinkTime` e `SystemParametersInfoW` | O tempo do pestanexo do cursor, e despois de canto deixa de pestanexar (`CaretTimeout`). |
| `CountClipboardFormats`, `OpenClipboard`, `EmptyClipboard`, `EnumClipboardFormats`, `GetClipboardFormatNameW`, `GetClipboardData`, `SetClipboardData`, `RegisterClipboardFormatW` e `CloseClipboard` | Miran o que ten o portapapeis (`Peek`), len e poñen o seu texto (`GetText` e `SetText`), e baléirano (`ClearClipboard`). |
| `GlobalAlloc`, `GlobalLock`, `GlobalUnlock`, `GlobalSize` e `GlobalFree` | A memoria dos datos do portapapeis: a dos textos que pon (`Put`), e a dos que le, co seu tamaño (`Allows`). |
| `GetSystemTimes` | Os procesadores ocupados antes de cada parte (`BusyCores`). |
| `WTSQuerySessionInformationW` e `WTSFreeMemory` | O estado da conexión e do bloqueo da sesión. |
| `GetThreadDescription` e `LocalFree` | O nome dun fío. |

```csharp
// Gives this thread a message queue and shares its input with the
// thread of the window, whose key state Post sets. Returns that
// thread, or 0.
public static uint AttachTo(IntPtr window)
{
    MSG message;
    PeekMessageW(out message, IntPtr.Zero, 0, 0, 0);
    uint process;
    uint thread = GetWindowThreadProcessId(window, out process);
    return AttachThreadInput(GetCurrentThreadId(), thread, true) ? thread : 0;
}

public static void Detach(uint thread)
{
    SetKeyboardState(new byte[256]);
    AttachThreadInput(GetCurrentThreadId(), thread, false);
}
```

`AttachTo` dálle ao fío do script unha cola de mensaxes, con `PeekMessageW`, que non saca nada (`0` nas opcións), porque `AttachThreadInput` só une fíos que a teñen; e une a súa entrada coa do fío da xanela, que devolve, ou 0 se non pode. Desde entón, `SetKeyboardState` neste fío cambia tamén o estado das teclas do fío da xanela. `Detach`, ao pechar meiga, pon todas as teclas arriba e sepáraos: non queda ningunha modificadora abaixo.

```csharp
// Posts messages to a window, each one three numbers: the message,
// its wParam and its lParam. The thread of the window is suspended
// meanwhile, so that it reads them all with the key state `state`,
// if it is not null, which this thread shares with it: Windows keeps
// no key state for posted keys, and TranslateMessage writes their
// characters with that one. Returns when it posted them, in
// Clock.Ms: the thread could not take them before.
public static double Post(IntPtr window, uint thread, long[] messages, byte[] state)
{
    // THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT
    IntPtr handle = OpenThread(0x0002 | 0x0008, false, thread);
    if (handle == IntPtr.Zero) throw new InvalidOperationException("OpenThread failed: error " + Marshal.GetLastWin32Error());
    // A CONTEXT of x64: 1232 bytes, aligned to 16.
    IntPtr memory = Marshal.AllocHGlobal(1232 + 16);
    try
    {
        if (SuspendThread(handle) == uint.MaxValue) throw new InvalidOperationException("SuspendThread failed: error " + Marshal.GetLastWin32Error());
        try
        {
            // SuspendThread does not wait until the thread stops;
            // reading its context does. CONTEXT_CONTROL of x64.
            IntPtr context = new IntPtr((memory.ToInt64() + 15) & ~15L);
            Marshal.WriteInt32(context, 0x30, 0x00100001);
            if (!GetThreadContext(handle, context)) throw new InvalidOperationException("GetThreadContext failed: error " + Marshal.GetLastWin32Error());
            if (state != null && !SetKeyboardState(state)) throw new InvalidOperationException("SetKeyboardState failed: error " + Marshal.GetLastWin32Error());
            double at = Clock.Ms;
            for (int i = 0; i + 2 < messages.Length; i += 3)
            {
                if (!PostMessageW(window, (uint)messages[i], new IntPtr(messages[i + 1]), new IntPtr(messages[i + 2])))
                    throw new InvalidOperationException("PostMessageW failed: error " + Marshal.GetLastWin32Error());
            }
            return at;
        }
        finally { ResumeThread(handle); }
    }
    finally
    {
        Marshal.FreeHGlobal(memory);
        CloseHandle(handle);
    }
}
```

**Publicar unha tecla: `Post`**, coma `PostAll` de [`check-explorer.ps1`](ferramentas.md#toolscheck-explorerps1). Windows non garda o estado das teclas publicadas, e `TranslateMessage` escribe o seu carácter co estado que ten o fío ([Tecnoloxías › Medir unha xanela sen ninguén diante](../tecnoloxias.md#79-medir-unha-xanela-sen-ninguén-diante)):

- Abre o fío da xanela cos permisos de suspendelo e de ler o seu contexto, e suspéndeo. `SuspendThread` volta sen agardar a que pare; `GetThreadContext` si agarda, porque le os rexistros que garda o fío parado. Só pide os de control (`CONTEXT_CONTROL` de x64, `0x00100001`, en `ContextFlags`, na posición 0x30), nun `CONTEXT` de x64, de 1 232 bytes, aliñado a 16.
- Co fío parado, pon o estado das teclas, se lle deron un, e publica todas as mensaxes, de tres en tres números: a mensaxe, o seu `wParam` e o seu `lParam`. Cando o fío segue, le primeiro as mensaxes publicadas, e trata todas co mesmo estado, antes ca a entrada que faga Windows.
- Devolve o instante de despois de parar o fío e de poñer o estado, e de antes de publicar: o fío non pode coller ningunha mensaxe antes. Os tempos medidos empezan nel.
- Os `finally` continúan o fío e liberan a memoria e o *handle* aínda que algo falle: meiga non queda parado. Os erros levan o código de Windows (`GetLastError`), que .NET garda porque as funcións están declaradas con `SetLastError = true`.

```csharp
// WTSConnectState of this session: 0 active, 1 connected, 4
// disconnected...
public static int ConnectState()
{
    IntPtr buffer; int bytes;
    if (!WTSQuerySessionInformationW(IntPtr.Zero, -1, 8, out buffer, out bytes)) return -1;
    try { return Marshal.ReadInt32(buffer); } finally { WTSFreeMemory(buffer); }
}

// The lock state of this session (WTSSessionInfoEx): 0 locked, 1
// unlocked, -1 unknown.
public static int LockState()
{
    IntPtr buffer; int bytes;
    if (!WTSQuerySessionInformationW(IntPtr.Zero, -1, 25, out buffer, out bytes)) return -1;
    try { return Marshal.ReadInt32(buffer) == 1 ? Marshal.ReadInt32(buffer, 16) : -1; }
    finally { WTSFreeMemory(buffer); }
}
```

- `ConnectState` pide `WTSConnectState` (8) da sesión de quen chama (`-1`, `WTS_CURRENT_SESSION`) no servidor local (`IntPtr.Zero`): 0 é activa, 1 conectada e 4 desconectada; -1, se falla.
- `LockState` pide `WTSSessionInfoEx` (25): un `WTSINFOEXW`, co seu nivel, que ten que ser 1, nos primeiros 4 bytes, e despois, aliñado a 8, un `WTSINFOEX_LEVEL1_W`, cuxo `SessionFlags` vai no byte 16: 0 é bloqueada, e 1, desbloqueada.
- A memoria que dá Windows libérase sempre con `WTSFreeMemory`.

```csharp
// The description of a thread (SetThreadDescription), or null.
public static string ThreadName(long thread)
{
    // THREAD_QUERY_LIMITED_INFORMATION
    IntPtr handle = OpenThread(0x0800, false, (uint)thread);
    if (handle == IntPtr.Zero) return null;
    try
    {
        IntPtr text;
        if (GetThreadDescription(handle, out text) < 0) return null;
        try { return Marshal.PtrToStringUni(text); }
        finally { LocalFree(text); }
    }
    finally { CloseHandle(handle); }
}
```

`ThreadName` abre o fío co permiso que pide `GetThreadDescription`, `THREAD_QUERY_LIMITED_INFORMATION`, e le o seu nome; un `HRESULT` negativo é un erro, e entón, coma se o fío xa rematou, devolve `null`. O texto libérase con `LocalFree`.

```csharp
public sealed class ThreadInfo
{
    public long Id;
    public uint Switches;
    // KTHREAD_STATE: 5 is waiting.
    public int State;
    public int WaitReason;
}
```

`Procs.All` le os procesos coma [`ProcessSnapshot`](#processsnapshot), con `NtQuerySystemInformation` e as mesmas posicións, pero sen os grupos de `measure.ps1`: só o que usa o kit, e `Procs.Of`, un proceso. De cada proceso, o identificador, o pai, os fíos, os *handles*, a memoria privada e a parte privada do *working set*, os ciclos, cando se creou, e a CPU, en modo usuario e núcleo xuntos; e o instante, en `Clock`, de despois da chamada (`At`). E de cada fío, ademais do identificador e dos cambios de contexto, o seu estado e o motivo da súa espera:

```csharp
for (int i = 0; i < threads; i++)
{
    IntPtr thread = IntPtr.Add(entry, 0x100 + i * 0x50);
    process.Threads.Add(new ThreadInfo
    {
        Id = Marshal.ReadInt64(thread, 0x30),
        Switches = unchecked((uint)Marshal.ReadInt32(thread, 0x40)),
        State = Marshal.ReadInt32(thread, 0x44),
        WaitReason = Marshal.ReadInt32(thread, 0x48),
    });
}
```

O estado (`ThreadState`, na posición 0x44) é un `KTHREAD_STATE`, e 5 é que o fío agarda; o motivo (`WaitReason`, en 0x48), un `KWAIT_REASON`, que di por que: `Executive` (0) ou `WrAlertByThreadId` (37), por exemplo ([Tecnoloxías › Medir unha xanela sen ninguén diante](../tecnoloxias.md#79-medir-unha-xanela-sen-ninguén-diante)).

```csharp
// The threads of a process named `name`.
public static List<ThreadInfo> Named(ProcessInfo process, string name)
{
    var found = new List<ThreadInfo>();
    if (process == null) return found;
    foreach (ThreadInfo thread in process.Threads)
        if (Native.ThreadName(thread.Id) == name) found.Add(thread);
    return found;
}

// The context switches of the threads of `after` since `before`, or
// since they started, of all of them or of the thread `thread`. The
// ones of a thread that ended in between are lost.
public static long Switches(ProcessInfo before, ProcessInfo after, long thread)
{
    long total = 0;
    if (after == null) return 0;
    foreach (ThreadInfo now in after.Threads)
    {
        if (thread != 0 && now.Id != thread) continue;
        ThreadInfo then = before == null ? null : before.Thread(now.Id);
        total += then != null && now.Switches >= then.Switches ? now.Switches - then.Switches : now.Switches;
    }
    return total;
}
```

- `Named` busca os fíos dun proceso polo seu nome, que le con `ThreadName`: os do explorador son `folder reader`, un por lectura, e `folder search`, o da busca.
- `Switches` suma os cambios de contexto dos fíos de `after` desde `before`, coma `SwitchesSince` de [`ProcessSample`](#processsample): un fío que non estaba en `before`, ou cun contador menor, conta desde cero; e os dun fío que rematou entre as dúas fotografías pérdense. Con `thread`, só os dese fío.

```csharp
// A line of the frame log of meiga (crates/meiga/src/trace.rs).
public sealed class Frame
{
    public long Number;
    // When it started, in the clock of meiga.
    public double Time;
    public string Kind = "";
    public string Cause = "";
    public double Interval;
    public int Width, Height, Rects;
    public long Pixels, ComposeUs, PresentUs;
    public string Areas = "";
    public Box[] Boxes = new Box[0];
    // When the reader read the line, in Clock.Ms.
    public double Seen;

    public bool IsFrame { get { return Kind == "frame"; } }

    // When meiga wrote the line, in its clock: once it presented it.
    public double End { get { return Time + (ComposeUs + PresentUs) / 1000.0; } }

    public bool Covers(Box box)
    {
        foreach (Box area in Boxes) if (area.Contains(box)) return true;
        return false;
    }

    public bool Hits(Box box)
    {
        foreach (Box area in Boxes) if (area.Intersects(box)) return true;
        return false;
    }
}
```

Unha liña do rexistro ([Código › meiga › `trace.rs`](meiga.md#cratesmeigasrctracers)): o seu número; cando empezou o fotograma, no reloxo de meiga (`time_ms`); o tipo, `frame`, `paint` ou `compose`; a causa, `now` ou `timer`; o intervalo; o tamaño; os rectángulos, os píxeles e as zonas; e os tempos de compoñer e de presentar. O script engade cando a leu (`Seen`). `End` é cando a escribiu meiga, no seu reloxo, despois de presentar o fotograma; `Covers`, se unha das súas zonas contén enteiro un rectángulo; e `Hits`, se algunha o toca.

```csharp
// Reads the frame log while meiga writes it. Offset relates the clock of
// meiga to Clock: meiga writes each line once it presented its frame, so
// Seen - End is at least the difference of the two clocks, and the
// smallest one, of a line read as soon as it was written, while the
// reader spins, is that difference.
public sealed class TraceReader : IDisposable
{
    readonly FileStream stream;
    readonly byte[] buffer = new byte[1 << 16];
    readonly StringBuilder partial = new StringBuilder();
    public readonly List<Frame> All = new List<Frame>();
    public double Offset = double.PositiveInfinity;
    public Frame LastFrame;

    public TraceReader(string path)
    {
        stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete, 1);
    }

    // When a line started, in Clock.Ms.
    public double StartOf(Frame frame) { return frame.Time + Offset; }

    // Reads the lines written since the last time. Returns how many bytes
    // came.
    public int Poll()
    {
        if (stream.Length <= stream.Position) return 0;
        int total = 0, read;
        while ((read = stream.Read(buffer, 0, buffer.Length)) > 0)
        {
            partial.Append(Encoding.UTF8.GetString(buffer, 0, read));
            total += read;
        }
        double seen = Clock.Ms;
        string text = partial.ToString();
        int last = text.LastIndexOf('\n');
        if (last < 0) return total;
        partial.Clear();
        partial.Append(text, last + 1, text.Length - last - 1);
        foreach (string raw in text.Substring(0, last).Split('\n'))
        {
            string line = raw.TrimEnd('\r');
            if (line.Length == 0 || line.StartsWith("frame,", StringComparison.Ordinal)) continue;
            Frame frame = Parse(line);
            if (frame == null) continue;
            frame.Seen = seen;
            All.Add(frame);
            if (seen - frame.End < Offset) Offset = seen - frame.End;
            if (frame.IsFrame) LastFrame = frame;
        }
        return total;
    }
```

- **O rexistro, mentres meiga o escribe.** Ábreo para ler, deixando que meiga escriba nel, e sen o búfer de .NET (de 1 byte). `Poll` le o que chegou desde a última vez e garda as liñas enteiras; o anaco dunha liña a medio escribir agarda á seguinte lectura. Salta a cabeceira e as liñas que non entende, e todas as que le dunha vez levan o mesmo `Seen`.
- **Os dous reloxos.** meiga escribe cada liña en canto presenta o seu fotograma, así que `Seen - End` é, para cada liña, polo menos a diferenza entre os dous reloxos, máis o que tardou o script en lela. A máis pequena, dunha liña lida en canto se escribiu, mentres o lector xira, é esa diferenza: `Offset`. Con ela, `StartOf` pasa o comezo dun fotograma ao reloxo do script. `Offset` só baixa, coa liña lida máis axiña ata entón, e a rolda que non conta axústao antes das que contan.
- `LastFrame` é o último fotograma que leu, para `Typing.Run`.

```csharp
static Frame Parse(string line)
{
    string[] parts = line.Split(',');
    if (parts.Length < 12) return null;
    …
    long.TryParse(parts[8], NumberStyles.Integer, c, out frame.Pixels);
    // From the end: before the subphase 9.2, a line has neither what
    // was composed nor what scrolled.
    int last = parts.Length - 1;
    long.TryParse(parts[last - 2], NumberStyles.Integer, c, out frame.ComposeUs);
    long.TryParse(parts[last - 1], NumberStyles.Integer, c, out frame.PresentUs);
    frame.Areas = parts[last];
    …
}
```

`Parse` fai un `Frame` dunha liña do rexistro, campo a campo, pola súa posición: do número do fotograma aos píxeles que presentou, desde o principio, e os tempos e as zonas, desde o final. Unha liña de meiga ten 14 campos desde a 9.2, e 12 ata a 9.1, sen os píxeles que compuxo o fotograma nin os que desprazou, que van diante dos tempos e que o script non usa: contando desde o final, valen as dúas, e pódese medir tamén, con `-Path`, un `meiga.exe` da 8.6 á 9.1; os de antes non teñen `--draw-unseen`, que lles pasa sempre o script. Ata a 9.1, `Parse` partía a liña en 12 anacos como moito e collía os tempos nas posicións 9 e 10, que agora son eses dous campos novos. Unha liña con menos de 12 campos está incompleta: dá `null`, e `Poll` sáltaa. As zonas pasan ademais a rectángulos, `Boxes`, cos que miran `Covers` e `Hits`.

```csharp
bool Matches(Frame frame, double posted, long after, Box cover, Box hit)
{
    if (!frame.IsFrame || frame.Number <= after) return false;
    if (!double.IsNaN(posted) && StartOf(frame) < posted) return false;
    if (!cover.IsEmpty && !frame.Covers(cover)) return false;
    return hit.IsEmpty || frame.Hits(hit);
}

// Spins until a frame comes, from the line `from` on, that started
// after `posted`, unless it is NaN, whose number is greater than
// `after`, and that draws all of `cover` and in `hit`, unless they
// are empty; returns it, or null after timeoutMs.
public Frame SpinUntil(int from, double posted, long after, Box cover, Box hit, double timeoutMs)
{
    double end = Clock.Ms + timeoutMs;
    int index = from;
    while (true)
    {
        Poll();
        for (; index < All.Count; index++)
            if (Matches(All[index], posted, after, cover, hit)) return All[index];
        Guard.Check();
        if (Clock.Ms >= end) return null;
        Thread.Yield();
    }
}
```

`SpinUntil` xira, lendo o rexistro, ata que chega un fotograma que cumpre todo: que empezou despois de `posted`, salvo que sexa `NaN`; cun número maior ca `after`; e que debuxa enteiro `cover` e toca `hit`, salvo que estean baleiros. Devólveo, ou `null` despois de `timeoutMs`. Entre dúas lecturas, `Thread.Yield` cédelle o procesador a outro fío que estea listo, sen durmir: o lector ve cada liña en canto meiga a escribe. `SpinQuiet` xira do mesmo xeito ata que meiga leva `quietMs` sen escribir ningunha liña; e `WaitQuiet` fai o mesmo durmindo 5 ms entre dúas lecturas, para as pausas, que non se miden. As tres miran a sesión con `Guard.Check`.

```csharp
// What a key of a typed name brought: its own frame, the first one that
// meiga started after it, and the first frame after that one, which is
// not the frame of a later key, that drew in the list: the first entries
// found below the folder for it, or for a later key, which are also its.
public sealed class KeyResult
{
    public int Key;
    public double Posted;
    public long Own = -1;
    public string OwnCause = "";
    public double OwnMs = double.NaN;
    public long Target = -1;
    public double WaitMs = double.NaN;
    public double MeigaWaitMs = double.NaN;
}
```

```csharp
// Types the keys, each one `cadenceMs` after the first, reading the
// frame log meanwhile, and then spins until a frame after the one of
// the last key draws in `list`, or tailMs. A key waits, if it has
// to, until an interval went by since meiga started its last frame:
// otherwise the pacer of meiga would put its frame off to its timer,
// and the entries that the search finds meanwhile could go in the
// same frame. Returns when it posted each key, in Clock.Ms.
public static double[] Run(TraceReader reader, IntPtr window, uint thread, long[][] keys, byte[][] states,
    double cadenceMs, Box list, double tailMs)
{
    int count = keys.Length;
    var posted = new double[count];
    int from = reader.All.Count;
    double start = Clock.Ms;
    for (int i = 0; i < count; i++)
    {
        double due = start + i * cadenceMs;
        while (Clock.Ms < due)
        {
            reader.Poll();
            Guard.Check();
            Thread.Yield();
        }
        double limit = Clock.Ms + (reader.LastFrame == null ? 0 : reader.LastFrame.Interval + 5);
        while (Clock.Ms < limit)
        {
            reader.Poll();
            Frame last = reader.LastFrame;
            if (last == null || double.IsInfinity(reader.Offset) || Clock.Ms - reader.StartOf(last) >= last.Interval + 1.0) break;
            Thread.Yield();
        }
        posted[i] = Native.Post(window, thread, keys[i], states[i]);
    }
    Frame own = reader.SpinUntil(from, posted[count - 1], 0, Box.Empty, Box.Empty, tailMs);
    if (own != null) reader.SpinUntil(from, double.NaN, own.Number, Box.Empty, list, tailMs);
    return posted;
}
```

**Teclear un nome: `Typing.Run`.** Teclea unha tecla cada `cadenceMs` desde a primeira, lendo o rexistro mentres tanto:

- Cada tecla agarda o seu momento e, se o último fotograma empezou hai menos dun intervalo, agarda tamén a que pase, como moito un intervalo e 5 ms: senón, o ritmo de meiga deixaría o fotograma da tecla para o seu temporizador, e as entradas que atopase a busca mentres tanto irían no mesmo fotograma. Se meiga non para de debuxar, teclea igual.
- Despois da última tecla, xira ata o seu fotograma, e despois ata un fotograma que debuxe na lista, como moito `tailMs` cada vez.
- Devolve cando publicou cada tecla.

```csharp
public static KeyResult[] Waits(TraceReader reader, int from, double[] posted, Box list)
{
    List<Frame> frames = reader.All;
    var results = new KeyResult[posted.Length];
    var owns = new HashSet<long>();
    long after = 0;
    for (int i = 0; i < posted.Length; i++)
    {
        var result = new KeyResult { Key = i, Posted = posted[i] };
        for (int j = from; j < frames.Count; j++)
        {
            Frame frame = frames[j];
            if (!frame.IsFrame || frame.Number <= after || reader.StartOf(frame) < posted[i]) continue;
            result.Own = frame.Number;
            result.OwnCause = frame.Cause;
            result.OwnMs = frame.Seen - posted[i];
            owns.Add(frame.Number);
            after = frame.Number;
            break;
        }
        results[i] = result;
    }
    foreach (KeyResult result in results)
    {
        if (result.Own < 0) continue;
        for (int j = from; j < frames.Count; j++)
        {
            Frame frame = frames[j];
            if (!frame.IsFrame || frame.Number <= result.Own || owns.Contains(frame.Number) || !frame.Hits(list)) continue;
            result.Target = frame.Number;
            result.WaitMs = frame.Seen - result.Posted;
            result.MeigaWaitMs = reader.StartOf(frame) + (frame.ComposeUs + frame.PresentUs) / 1000.0 - result.Posted;
            break;
        }
    }
    return results;
}
```

**O que trouxo cada tecla: `Typing.Waits`.** Despois, busca no rexistro, para cada tecla (`KeyResult`):

1. O seu fotograma (`Own`): o primeiro que empezou despois dela, e despois do da tecla anterior. A súa causa (`OwnCause`) di se meiga o debuxou no momento (`now`) ou co temporizador (`timer`), e `OwnMs`, canto tardou.
2. O fotograma das súas entradas (`Target`): o primeiro despois do seu que debuxa na lista e non é o dunha tecla: as primeiras entradas atopadas para ela ou, se a tecla seguinte chegou antes, para unha tecla posterior, que tamén son súas. `WaitMs` vai ata que o script leu a súa liña, e `MeigaWaitMs`, ata que meiga o presentou.

### As teclas, a sesión e o portapapeis

```powershell
$native = [MeigaExplorerKit.Native]
$procs = [MeigaExplorerKit.Procs]
$kitClock = [MeigaExplorerKit.Clock]
$guard = [MeigaExplorerKit.Guard]
$typer = [MeigaExplorerKit.Typing]
$noBox = [MeigaExplorerKit.Box]::Empty
$invariant = [Globalization.CultureInfo]::InvariantCulture
$utf8 = [Text.UTF8Encoding]::new($false)

# As per monitor (v2), the same as meiga: the sizes of the window are in
# pixels.
$null = $native::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
```

Os tipos do C# gárdanse en variábeis, para chamalos con `::`. `SetThreadDpiAwarenessContext(-4)` pon o fío do script na escala *per monitor* v2, coma meiga ([Tecnoloxías › Manifesto da aplicación e DPI](../tecnoloxias.md#23-manifesto-da-aplicación-e-dpi)): os tamaños da xanela, e os sitios das súas partes, van en píxeles de verdade.

```powershell
# A key of a typed name every 100 ms, faster than most people type, as the
# benchmark of the search; how long the search may take to find its first
# entries, or to end: it walks 5 s at most (crates/meiga-win/src/walk.rs);
# how long the session has to be disconnected or locked before a unit, with
# -Away; and how long meiga waits before the idle unit measures it.
$typingCadenceMs = 100
$searchTimeoutMs = 8000
$awaySettleSeconds = 60
$settleSeconds = 5
```

- `$typingCadenceMs`: unha tecla cada 100 ms, máis rápido ca a maioría da xente, coma no *benchmark* da busca.
- `$searchTimeoutMs`: canto pode levar a busca en dar as súas primeiras entradas, ou en rematar: percorre como moito 5 s ([Código › meiga-win › `walk.rs`](meiga-win.md#cratesmeiga-winsrcwalkrs)).
- `$awaySettleSeconds`: os 60 s que ten que levar a sesión desconectada ou bloqueada antes de cada parte, con `-Away`.
- `$settleSeconds`: os 5 s que agarda o repouso despois de arrancar meiga e de pechar o panel.

```powershell
# Sleeps, and with -Away stops the unit if somebody came back meanwhile.
function Wait-Ms([int]$Milliseconds) {
    $end = $kitClock::Ms + $Milliseconds
    while ($true) {
        $guard::Check()
        $left = $end - $kitClock::Ms
        if ($left -le 0) { return }
        Start-Sleep -Milliseconds ([int][Math]::Ceiling([Math]::Min(250, $left)))
    }
}

function Get-Session {
    [pscustomobject]@{ Connect = $native::ConnectState(); Lock = $native::LockState() }
}

# Whether nobody is at the session: it is disconnected, or locked.
function Test-Gone($Session) {
    $Session.Connect -eq 4 -or $Session.Lock -eq 0
}
```

`Wait-Ms` dorme en anacos de 250 ms como moito, e mira a sesión entre eles: con `-Away`, unha pausa longa, coma as do repouso, tamén para no momento. `Get-Session` le os dous estados da sesión, e `Test-Gone` di se non hai ninguén nela: está desconectada (4) ou bloqueada (0). `Format-Session`, xusto despois no script, dios en palabras para o rexistro: `active`, `connected` ou `disconnected`, e `locked` ou `unlocked`.

```powershell
# With -Away: waits until the session has been disconnected or locked, in
# the same state, for $awaySettleSeconds, which a disturbed unit starts
# again; returns its state, which has to stay while the unit runs.
function Wait-Away {
    $said = $null
    while ($true) {
        $session = Get-Session
        $state = Format-Session $session
        if ($state -ne $script:AwayState -or $null -eq $script:AwaySince) {
            $script:AwayState = $state
            $script:AwaySince = [Diagnostics.Stopwatch]::StartNew()
        }
        if (Test-Gone $session) {
            if ($script:AwaySince.Elapsed.TotalSeconds -ge $awaySettleSeconds) { return $session }
            $reason = "the session is $state, for less than $awaySettleSeconds s"
        }
        else {
            $reason = "somebody is at the session, which is $state; with -Away, the units run only while it is disconnected or locked"
        }
        if ($reason -ne $said) {
            Write-Log "Waiting: $reason."
            $said = $reason
        }
        Start-Sleep -Seconds 1
    }
}
```

`Wait-Away` agarda a que a sesión leve `$awaySettleSeconds` sen ninguén, no mesmo estado: un cambio, coma de desconectada a bloqueada, volta empezar a conta. Mentres agarda, di por que en `measure.log`, unha vez por cada motivo. Devolve o estado, que `Guard.Arm` garda para a parte. A conta segue dunha parte á seguinte: se a sesión segue soa, a seguinte parte empeza no momento; e unha parte interrompida bórraa, así que despois agarda outros 60 s.

```powershell
# The message of a key going down, or up, as a keyboard sends it: the
# message, its wParam and its lParam, with the scan code of the key in the
# layout of meiga, and the bit of the extended keys for the ones that a
# keyboard sends so.
function Get-KeyMessage($Meiga, [int]$Code, [bool]$Down) {
    $scan = [long]$native::MapVirtualKeyExW([uint32]$Code, 0, $Meiga.Layout)
    $bits = 1L -bor ($scan -shl 16)
    if (($Code -ge 0x21 -and $Code -le 0x28) -or $Code -eq 0x2D -or $Code -eq 0x2E) {
        $bits = $bits -bor 0x01000000L
    }
    if ($Down) {
        return [long]$WM_KEYDOWN, [long]$Code, $bits
    }
    # The key was down (bit 30), and goes up (bit 31).
    [long]$WM_KEYUP, [long]$Code, ($bits -bor 0xC0000000L)
}

# A key with modifiers, typed in one go: they go down, the key goes down and
# up, and they go up, all with the modifiers down in the key state.
function New-Key($Meiga, [int]$Code, [int[]]$Modifiers, [string]$Text) {
    if ($null -eq $Modifiers) { $Modifiers = @() }
    $messages = [Collections.Generic.List[long]]::new()
    $state = [byte[]]::new(256)
    foreach ($modifier in $Modifiers) {
        $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $modifier $true))
        $state[$modifier] = 0x80
        if ($modifier -eq $VK_CONTROL) { $state[$VK_LCONTROL] = 0x80 }
        if ($modifier -eq $VK_SHIFT) { $state[$VK_LSHIFT] = 0x80 }
    }
    $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $Code $true))
    $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $Code $false))
    for ($index = $Modifiers.Count - 1; $index -ge 0; $index--) {
        $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $Modifiers[$index] $false))
    }
    [pscustomobject]@{ Text = $Text; Messages = $messages.ToArray(); State = $state }
}

# A character as a keyboard types it in the layout of meiga: its key, with
# Shift if it needs it, whose character TranslateMessage writes in the loop
# of meiga (crates/meiga-win/src/keyboard.rs). One that no key writes alone
# or with Shift goes as an IME gives it: the character without a key.
function New-CharacterKey($Meiga, [char]$Character) {
    $scan = [int]$native::VkKeyScanExW($Character, $Meiga.Layout)
    $shifts = ($scan -shr 8) -band 0xFF
    if ($scan -ne -1 -and ($shifts -band 0xFE) -eq 0) {
        $modifiers = [int[]]@()
        if ($shifts -band 1) { $modifiers = [int[]]@($VK_SHIFT) }
        return New-Key $Meiga ($scan -band 0xFF) $modifiers "$Character"
    }
    [pscustomobject]@{ Text = "$Character"; Messages = [long[]]@($WM_CHAR, [long][int]$Character, 1L); State = [byte[]]::new(256) }
}
```

**As teclas**, coma as envía un teclado ([Tecnoloxías › O teclado en Windows](../tecnoloxias.md#41-o-teclado-en-windows)):

- `Get-KeyMessage` fai a mensaxe dunha tecla que baixa ou sobe: no `lParam`, unha repetición, o código de exploración da tecla na distribución do teclado de meiga, que dá `MapVirtualKeyExW` (`MAPVK_VK_TO_VSC`, 0), e o bit 24 das teclas estendidas, para RePáx, AvPáx, Fin, Inicio, as frechas, Insert e Supr; e, ao subir, os bits 30, a tecla estaba abaixo, e 31, sobe.
- `New-Key` fai unha tecla con modificadoras, dunha vez: as modificadoras baixan, a tecla baixa e sobe, e as modificadoras soben, na orde contraria; e o estado das teclas, coas modificadoras abaixo, a xeral e a esquerda, coma as pon Windows. `Post` publica todas co fío da xanela parado, así que meiga as trata con ese estado.
- `New-CharacterKey` fai un carácter coma o teclea un teclado na distribución de meiga: `VkKeyScanExW` di a tecla que o escribe e se necesita Maiús (o bit 0 do byte alto) ou outras modificadoras. Se o escribe a tecla soa ou con Maiús, vai coma esa tecla, e `TranslateMessage` escribe o carácter no bucle de meiga ([Código › meiga-win › `keyboard.rs`](meiga-win.md#cratesmeiga-winsrckeyboardrs)); se non, coma un que pide AltGr ou unha tecla morta, vai coma o daría un IME: só o `WM_CHAR`, sen tecla.

`Get-Keys` fai unha vez, para cada meiga, as teclas que usa: Ctrl+Maiús+E, Ctrl+V, Esc, Retroceso e F5. `Send-Key` publica unha co seu estado, e `Send-Pointer` move o punteiro a un punto da área cliente cun `WM_MOUSEMOVE`, coas coordenadas no `lParam`, sen cambiar o estado das teclas.

```csharp
public static bool ClearClipboard()
{
    if (!OpenClipboard(IntPtr.Zero)) return false;
    try { return EmptyClipboard(); }
    finally { CloseClipboard(); }
}

// The formats that come with a text without being part of it, which
// SetText can leave out: the ones of OLE and of .NET, and the one of
// Remote Desktop.
static readonly string[] Plumbing = { "DataObject", "Ole Private Data", "System.String", "Terminal Services Private Data" };

// The formats with which a program keeps a text out of the clipboard
// history and of the cloud clipboard, as password managers do with
// the passwords that they copy, which they clear later: the first two
// by being there, and the other two with a DWORD of 0, as 1 asks for
// it to go there; and the mark of the texts that the tools of meiga
// put in the clipboard with the first one, to tell them apart.
static readonly string[] Exclude = { "ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore" };
static readonly string[] Allow = { "CanIncludeInClipboardHistory", "CanUploadToCloudClipboard" };
const string Mark = "MeigaToolsText";

// What the clipboard has, opened once: "empty"; "text", a plain text,
// which SetText can put back, in `text`: the formats of a text, and
// the ones that only come with it, also the ones of the history with
// the mark of the tools of meiga; "secret", a text that another
// program keeps out of the history, as a password, whatever else it
// has, which this script does not take; "other", anything else, as an
// image, files or the formats of a rich text, as HTML, which come
// with their text; or "busy", while another program keeps the
// clipboard open.
public static string Peek(out string text)
{
    text = null;
    if (CountClipboardFormats() == 0) return "empty";
    if (!OpenClipboard(IntPtr.Zero)) return "busy";
    try
    {
        bool plain = false, unknown = false, history = false, marked = false;
        uint format = 0;
        while ((format = EnumClipboardFormats(format)) != 0)
        {
            // CF_TEXT, CF_OEMTEXT and CF_UNICODETEXT; and CF_LOCALE
            if (format == 1 || format == 7 || format == 13) { plain = true; continue; }
            if (format == 16) continue;
            var name = new StringBuilder(256);
            string named = GetClipboardFormatNameW(format, name, name.Capacity) > 0 ? name.ToString() : null;
            if (named == Mark) marked = true;
            else if (Array.IndexOf(Exclude, named) >= 0) history = true;
            else if (Array.IndexOf(Allow, named) >= 0) { if (!Allows(format)) history = true; }
            else if (Array.IndexOf(Plumbing, named) < 0) unknown = true;
        }
        if (plain && history && !marked) return "secret";
        if (unknown || !plain) return "other";
        // CF_UNICODETEXT
        IntPtr data = GetClipboardData(13);
        if (data == IntPtr.Zero) return "other";
        IntPtr locked = GlobalLock(data);
        if (locked == IntPtr.Zero) return "other";
        try { text = Marshal.PtrToStringUni(locked); }
        finally { GlobalUnlock(data); }
        return "text";
    }
    finally { CloseClipboard(); }
}

// Whether a format that says with a DWORD if a text may go to the
// clipboard history, or to the cloud clipboard, lets it: not with 0,
// nor without its DWORD. The clipboard is open.
static bool Allows(uint format)
{
    IntPtr data = GetClipboardData(format);
    if (data == IntPtr.Zero || GlobalSize(data).ToUInt64() < 4) return false;
    IntPtr locked = GlobalLock(data);
    if (locked == IntPtr.Zero) return false;
    try { return Marshal.ReadInt32(locked) != 0; }
    finally { GlobalUnlock(data); }
}

// The text of the clipboard, or null while another program keeps it
// open, or if it has no text. Get-Clipboard of PowerShell 7 gives an
// empty text then, as if the clipboard had it.
public static string GetText()
{
    if (!OpenClipboard(IntPtr.Zero)) return null;
    try
    {
        // CF_UNICODETEXT
        IntPtr data = GetClipboardData(13);
        if (data == IntPtr.Zero) return null;
        IntPtr text = GlobalLock(data);
        if (text == IntPtr.Zero) return null;
        try { return Marshal.PtrToStringUni(text); }
        finally { GlobalUnlock(data); }
    }
    finally { CloseClipboard(); }
}

// Puts a text in the clipboard, with the format that keeps it out of
// the clipboard history of Windows and of the cloud clipboard,
// ExcludeClipboardContentFromMonitorProcessing, and the mark of the
// tools of meiga. Returns whether it could: another program can keep
// the clipboard open.
public static bool SetText(string text)
{
    if (!OpenClipboard(IntPtr.Zero)) return false;
    try
    {
        return EmptyClipboard() && Put(13, Encoding.Unicode.GetBytes(text + "\0"))
            && Put(RegisterClipboardFormatW("ExcludeClipboardContentFromMonitorProcessing"), new byte[4])
            && Put(RegisterClipboardFormatW(Mark), new byte[4]);
    }
    finally { CloseClipboard(); }
}

// Gives the clipboard, open, a copy of bytes in a format; the
// clipboard owns the memory once it takes it.
static bool Put(uint format, byte[] bytes)
{
    if (format == 0) return false;
    // GMEM_MOVEABLE
    IntPtr memory = GlobalAlloc(0x0002, new UIntPtr((uint)bytes.Length));
    if (memory == IntPtr.Zero) return false;
    IntPtr target = GlobalLock(memory);
    if (target == IntPtr.Zero)
    {
        GlobalFree(memory);
        return false;
    }
    Marshal.Copy(bytes, 0, target, bytes.Length);
    GlobalUnlock(memory);
    if (SetClipboardData(format, memory) != IntPtr.Zero) return true;
    GlobalFree(memory);
    return false;
}
```

**O portapapeis, con Windows.** `Native` le e pon o texto do portapapeis coas funcións de Windows, coma meiga ([Tecnoloxías › O portapapeis de Windows](../tecnoloxias.md#46-o-portapapeis-de-windows)), pero sen xanela (`IntPtr.Zero`), igual ca `Get-Clipboard` e `Set-Clipboard` de PowerShell 7: así, só o atopa ocupado cando outro programa o abriu cunha xanela.

- `ClearClipboard` baleira o portapapeis.
- `Plumbing` son os formatos que veñen cun texto sen ser parte del, e que `SetText` pode deixar fóra: os de OLE, `DataObject` e `Ole Private Data`, e o de .NET, `System.String`, que traen os textos copiados con eles; e o do Escritorio remoto, `Terminal Services Private Data`.
- `Exclude` e `Allow` son os formatos cos que un programa deixa un texto fóra do historial do portapapeis e do portapapeis na nube, coma fan os xestores de contrasinais cos seus segredos, que borran despois dun tempo. Os de `Exclude`, `ExcludeClipboardContentFromMonitorProcessing` e `Clipboard Viewer Ignore`, o dos xestores do portapapeis doutros programas, déixano fóra só con estar alí; os de `Allow`, `CanIncludeInClipboardHistory` e `CanUploadToCloudClipboard`, levan un `DWORD`: 0 déixao fóra, e 1 pide que vaia alí ([Tecnoloxías › O portapapeis de Windows](../tecnoloxias.md#46-o-portapapeis-de-windows)). `Mark`, `MeigaToolsText`, é a marca que poñen as ferramentas de meiga cos seus textos, para distinguilos deses.
- `Peek` mira o que ten o portapapeis, nunha soa apertura: `empty`, se non ten ningún formato; `busy`, se outro programa o ten aberto; e, se non, percorre todos os seus formatos con `EnumClipboardFormats`. Coñece os do texto, `CF_TEXT` (1), `CF_OEMTEXT` (7) e `CF_UNICODETEXT` (13), e `CF_LOCALE` (16), que di o idioma do texto; e os de `Plumbing`, `Exclude` e `Allow`, e a marca, polos nomes que dá `GetClipboardFormatNameW`. Un texto que un de `Exclude`, ou un de `Allow` sen o seu permiso (`Allows`), deixa fóra do historial, sen a marca, é `secret`: un texto que outro programa garda fóra do historial, coma un contrasinal, que o script non colle, teña o que teña ademais. Se non, con calquera outro formato, coma unha imaxe, arquivos ou os formatos dun texto con formato, coma HTML ou RTF, que veñen co seu texto simple, ou sen ningún formato de texto, dá `other`; e, se non, `text`, co texto en `text`, lido de `CF_UNICODETEXT` na mesma apertura.
- `Allows` le, co portapapeis aberto, o `DWORD` dun formato de `Allow`: deixa ir o texto ao historial, ou á nube, se non é 0. Cun 0, sen dato, ou cun de menos de catro bytes, que mide `GlobalSize`, non.
- `GetText` dá o seu texto, en `CF_UNICODETEXT` (13), que copia entre `GlobalLock` e `GlobalUnlock`; ou `null` se outro programa o ten aberto, e `OpenClipboard` falla, ou se non ten texto. Mentres outro programa o ten aberto, `Get-Clipboard` dá un texto baleiro, coma se o portapapeis o tivese, sen fallar.
- `SetText` baleira o portapapeis e pon o texto, cun NUL ao final; e catro bytes a cero no formato `ExcludeClipboardContentFromMonitorProcessing`, e outros catro na marca, cuxos números dá `RegisterClipboardFormatW` polos seus nomes. Con calquera dato no primeiro, nada do que hai no portapapeis vai ao seu historial nin á sincronización entre dispositivos, o portapapeis na nube. Devolve se puido: outro programa pode ter o portapapeis aberto.
- `Put` dálle ao portapapeis aberto unha copia dos bytes nun formato, nunha memoria de `GlobalAlloc` con `GMEM_MOVEABLE`, que é do portapapeis desde que a colle `SetClipboardData`; se non a colle, libérase.

```powershell
# Reads the clipboard with Peek, trying again while another program keeps
# it open; "busy" if it keeps it open all the time. Gives its text in
# $Text.
function Read-Clipboard([ref]$Text) {
    for ($try = 0; $try -lt 40; $try++) {
        $read = $null
        $kind = $native::Peek([ref]$read)
        if ($kind -ne 'busy') {
            $Text.Value = $read
            return $kind
        }
        Start-Sleep -Milliseconds 50
    }
    'busy'
}

# The text of the clipboard, to put it back after a unit that pastes.
# Another program can keep the clipboard open for a moment: then it tries
# again. If it cannot read it, or if it has something else than a plain
# text, as an image, files or the formats of a rich text, which it could
# not put back, or a text that its program keeps out of the clipboard
# history, as a password, which it clears later, the unit does not paste,
# and the clipboard stays as it is.
function Save-Clipboard {
    $text = $null
    $kind = Read-Clipboard ([ref]$text)
    if ($kind -eq 'empty') { return [pscustomobject]@{ CanPaste = $true; Empty = $true; Text = $null } }
    if ($kind -eq 'text') { return [pscustomobject]@{ CanPaste = $true; Empty = $false; Text = $text } }
    $why = switch ($kind) {
        'secret' { 'has a text that its program keeps out of the clipboard history, as a password, which this script does not take' }
        'other' { 'has something else than a plain text, as an image, files or the formats of a rich text, which this script could not put back' }
        default { 'is busy: another program keeps it open' }
    }
    Write-Log "  the clipboard $why`: the unit does not paste."
    [pscustomobject]@{ CanPaste = $false; Empty = $false; Text = $null }
}

# Puts $Text in the clipboard, out of the clipboard history of Windows and of
# the cloud clipboard. Another program can keep it open for a moment, such
# as the clipboard history: then it tries again. If it cannot, the unit does
# not paste any more. Returns whether it could.
function Set-ClipboardText([string]$Text) {
    # From here on, the clipboard is the one of the unit, which puts back
    # what it had when it ends, if it has a text that it put there.
    $null = $script:Pasted.Add($Text)
    for ($try = 0; $try -lt 100; $try++) {
        if ($native::SetText($Text) -and $native::GetText() -ceq $Text) { return $true }
        Wait-Ms 50
    }
    if ($script:CanPaste) { Write-Log "  could not put '$Text' in the clipboard: the unit does not paste any more." }
    $script:CanPaste = $false
    $false
}

# Puts back the text that the clipboard had before the unit, or empties it,
# if it had nothing; but only if it still has a text that the unit put
# there, or nothing: what somebody copied meanwhile, while the unit was
# disturbed or after its last paste, stays.
function Restore-Clipboard {
    $script:CanPaste = $false
    $saved = $script:Clipboard
    $pasted = $script:Pasted
    $script:Clipboard = $null
    $script:Pasted = $null
    if ($null -eq $saved -or $null -eq $pasted -or $pasted.Count -eq 0) { return }
    try {
        $now = $null
        $kind = Read-Clipboard ([ref]$now)
        if ($kind -eq 'busy') {
            Write-Log '  another program keeps the clipboard open: it stays as it is.'
            return
        }
        if ($kind -ne 'empty' -and -not ($kind -eq 'text' -and $pasted.Contains($now))) {
            Write-Log '  the clipboard does not have a text of the unit, as somebody copied something else: it stays as it is.'
            return
        }
        if ($null -ne $saved.Text) {
            $restored = $false
            for ($try = 0; $try -lt 100 -and -not $restored; $try++) {
                $restored = $native::SetText($saved.Text) -and $native::GetText() -ceq $saved.Text
                if (-not $restored) { Start-Sleep -Milliseconds 50 }
            }
            if (-not $restored) { Write-Log '  could not put the text of the clipboard back.' }
        }
        elseif ($saved.Empty -and -not $native::ClearClipboard()) {
            Write-Log '  could not empty the clipboard, as it was before.'
        }
    }
    catch {
        Write-Log "  could not put the text of the clipboard back: $($_.Exception.Message)"
    }
}
```

**O portapapeis.** Cada parte que pega gárdao ao empezar e devólveo ao rematar, coma fai [`check-explorer.ps1`](ferramentas.md#toolscheck-explorerps1) con toda a comprobación:

- `Read-Clipboard` le o portapapeis con `Peek` e, mentres outro programa o ten aberto, téntao outra vez, ata 40 veces, cada 50 ms; despois, dá `busy`.
- `Save-Clipboard`, ao empezar cada intento dunha parte que pega, en `Invoke-Unit`: se o portapapeis está baleiro (`Empty`), ao rematar baléirao outra vez; e, se ten un texto simple, gárdao. Se ten un segredo, outra cousa que o script non podería devolver, coma unha imaxe, arquivos ou un texto con formato, ou se segue ocupado, a parte non pega, o portapapeis queda coma estaba, e `measure.log` di por que.
- `Set-ClipboardText` engade o texto aos da parte (`Pasted`) antes de poñelo con `SetText`, e mira con `GetText` que quedou, ata 100 veces, cada 50 ms: outro programa, coma o historial do portapapeis de Windows, pode telo aberto un intre. Se non pode, a parte deixa de pegar, tamén o filtro, que desde entón salta a súa pegada.
- `Restore-Clipboard`, ao rematar a parte, tamén se a interrompen ou falla, se tentou pegar algo. Se o portapapeis está baleiro, ou ten un dos textos da parte, sexa o último ou un anterior, volta poñer o texto de antes, tamén un texto baleiro, e tamén fóra do historial e coa marca, ou, se estaba baleiro, baléirao. Se ten outra cousa, que alguén copiou mentres a parte estaba interrompida ou despois da súa última pegada, ou se segue ocupado, déixao coma está, e dío. Antes, a parte deixa de pegar.

Ata `a5b6dca`, o kit lía e poñía o texto con `Get-Clipboard` e `Set-Clipboard`, e tentábao outra vez cando fallaban; pero `Get-Clipboard` non falla mentres outro programa ten aberto o portapapeis: dá un texto baleiro. Así, o kit podía gardar ese texto e baleirar o portapapeis ao final; e os textos que pegaba, e o que devolvía, ían ao historial do portapapeis.

Ata `f3b8ccf`, o kit gardaba o portapapeis unha vez, ao principio, antes de que `-Away` agardase a sesión soa, e devolvíao só ao final do script: o que copiase quen mide antes de marchar, mentres unha parte estaba interrompida ou despois da última pegada, perdíase. E un texto cos formatos dun texto con formato, coma HTML ou RTF, contaba coma un texto, e o kit devolvíao só coma texto simple.

Ata `dce3b9f`, a parte só tomaba por seu o último texto que tentara pegar: se unha pegada fallaba despois doutra, o portapapeis quedaba co texto da anterior, e a parte deixábao coma se o copiase alguén, sen devolver o de quen mide. O kit collía e devolvía tamén os segredos dos xestores de contrasinais, e así deixábaos no portapapeis despois de que o seu programa os borrase. E o filtro tentaba pegar outra vez en cada rolda despois dunha pegada fallida.

Ata `02b82aa`, un texto que pedía ir ao historial, cun 1 nun formato de `Allow`, contaba coma un segredo; e un segredo cun formato propio do seu programa contaba coma outra cousa, coa mensaxe dun texto con formato, porque `Peek` paraba no primeiro formato que non coñecía.

### meiga, a súa xanela e o seu panel

```powershell
# Waits until meiga has written nothing in its frame log for $Milliseconds.
function Wait-Quiet($Meiga, [int]$Milliseconds) {
    $quiet = $Meiga.Reader.WaitQuiet($Milliseconds, 30000)
    Assert-Running $Meiga
    if (-not $quiet) {
        throw 'meiga kept drawing for 30 s.'
    }
}

# Waits until the window shows the title that the program of the tab gave
# after the folder, which meiga has read too then.
function Wait-Title($Meiga, [string]$Title) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (($now = $native::TitleOf($Meiga.Window)) -cne $Title) {
        Assert-Running $Meiga
        if ($clock.Elapsed.TotalSeconds -ge 30) {
            throw "The program of the tab did not tell meiga its folder in 30 s: the window says '$now'."
        }
        $null = $Meiga.Reader.Poll()
        Wait-Ms 20
    }
}
```

- `Wait-Quiet` agarda, durmindo, a que meiga leve un tempo sen escribir ningunha liña no rexistro, como moito 30 s, e comproba que segue vivo.
- `Wait-Title` agarda a que a xanela mostre o título que lle deu o programa da tab despois do cartafol: entón meiga leu tamén o cartafol, porque o programa escribe os dous dunha vez, e meiga leos en orde.

```csharp
// The band above the row of tabs where the pointer resizes the
// window, as meiga computes it: while the window has the title bar
// of meiga, whose client area goes up to its top, and is not
// maximized.
public static int Band(IntPtr window, uint dpi)
{
    if (IsZoomed(window)) return 0;
    RECT bounds;
    var corner = new POINT();
    if (!GetWindowRect(window, out bounds) || !ClientToScreen(window, ref corner) || corner.Y != bounds.Top) return 0;
    // SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    return GetSystemMetricsForDpi(92, dpi) + GetSystemMetricsForDpi(33, dpi);
}
```

```powershell
# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga scales
# them: rounded, and at least one.
function Get-Scaled([int]$Pixels, [int]$Dpi) {
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $Dpi + 48) / 96))
}

# Where the parts of the panel go, as meiga lays them out (see
# crates/meiga-core/src/ui/explorer.rs, and Get-Panel in
# tools/check-explorer.ps1): below the bar, a third of the window wide, from
# 240 to 480 pixels at 100 %, down to its bottom; the header, 28 high, and a
# line of 1; while the filter has letters, its row, 28 high, and another
# line; and then the list, without the strip of the scroll bar, 12 wide, in
# rows of 24.
function Get-Geometry($Meiga) {
    $window = $Meiga.Window
    $dpi = [int]$native::GetDpiForWindow($window)
    $client = $native::Client($window)
    $top = $native::Band($window, [uint32]$dpi) + (Get-Scaled 32 $dpi)
    $width = [int][Math]::Min([Math]::Min([Math]::Max([Math]::Floor($client.Right / 3), (Get-Scaled 240 $dpi)), (Get-Scaled 480 $dpi)), $client.Right)
    $inside = [Math]::Max(0, $width - (Get-Scaled 1 $dpi))
    $listTop = $top + (Get-Scaled 28 $dpi) + (Get-Scaled 1 $dpi)
    $filterBottom = $listTop + (Get-Scaled 28 $dpi)
    $filteredTop = $filterBottom + (Get-Scaled 1 $dpi)
    $stripLeft = [Math]::Max(0, $inside - (Get-Scaled 12 $dpi))
    $row = Get-Scaled 24 $dpi
    [pscustomobject]@{
        Dpi = $dpi
        Client = $client
        Panel = [MeigaExplorerKit.Box]::new(0, $top, $width, $client.Bottom)
        List = [MeigaExplorerKit.Box]::new(0, $filteredTop, $stripLeft, $client.Bottom)
        Row = [MeigaExplorerKit.Box]::new(0, $filteredTop, $stripLeft, [Math]::Min($filteredTop + $row, $client.Bottom))
        Rows = [int][Math]::Floor(($client.Bottom - $listTop) / $row)
        # In the middle of the first row of the list, with the filter; and
        # over the terminal, out of the panel.
        Probe = [pscustomobject]@{ X = [int][Math]::Floor($stripLeft / 2); Y = $filteredTop + [int][Math]::Floor($row / 2) }
        Away = [pscustomobject]@{ X = [int][Math]::Min($client.Right - 1, $width + (Get-Scaled 40 $dpi)); Y = [int][Math]::Floor(($top + $client.Bottom) / 2) }
    }
}
```

**Onde van as partes do panel**, coma as dispón meiga, e coma `Get-Panel` en `check-explorer.ps1`:

| Parte | Onde vai |
|---|---|
| A barra de tabs | Arriba, 32 píxeles a escala 100 %, máis a banda que cambia o tamaño da xanela mentres ten a barra de título de meiga, cuxa área cliente chega ata arriba, e non está maximizada: o marco de Windows, coma o calcula meiga (`Band`). |
| O panel (`Panel`) | Debaixo da barra, desde a esquerda, un terzo do ancho, entre 240 e 480 píxeles a escala 100 %, ou a xanela enteira se é máis estreita; ata abaixo, co seu bordo dereito, de 1. |
| A cabeceira e a súa liña | 28 e 1. |
| A fila do filtro e a súa liña | 28 e 1, mentres o filtro ten letras. |
| A lista (`List`) | Debaixo da fila do filtro, sen a franxa da barra de desprazamento, de 12, ata abaixo. |
| A primeira fila (`Row`) | 24 de alto. |

- `Get-Scaled` escala coma meiga: redondeado, e como mínimo 1.
- `List` e `Row` supoñen a fila do filtro, que está mentres se busca; `Rows`, as filas enteiras sen ela, só para o rexistro.
- `Probe` é o medio da primeira fila, para `Test-Entries`; e `Away`, un punto do terminal, 40 píxeles á dereita do panel, onde o punteiro non resalta nada.

```powershell
# Starts meiga with the APPDATA and the LOCALAPPDATA of the measurement and
# its frame log, with the program of its tab telling it $Folder, where the
# explorer opens; and waits for its window, whose input this thread shares
# from then on, and until it stops drawing.
function Start-Meiga([string]$Unit, [string]$Folder) {
    $script:Sequence++
    $label = '{0:00}-{1}' -f $script:Sequence, $Unit
    $instance = "meiga-measure-explorer-$PID-$($script:Sequence)"
    $request = Join-Path $root "$instance.txt"
    $title = "$instance.1"
    [IO.File]::WriteAllLines($request, [string[]]@($Folder, $title), $utf8)
    $meiga = [pscustomobject]@{
        Label = $label; Instance = $instance; Request = $request; Tells = 1
        Go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$instance-go")
        Process = $null; Id = 0; CreateTime = 0L; Window = [IntPtr]::Zero; Thread = [uint32]0; Attached = $false
        Layout = [IntPtr]::Zero; Reader = $null; Trace = (Join-Path $OutDir "frames-$label.csv"); Geometry = $null
    }
    $script:Meigas.Add($meiga)
    # Without the session that the last start saved, which meiga would
    # restore (ADR 0050).
    Remove-Item -LiteralPath (Join-Path $localAppData 'meiga\session.toml') -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $root
    $info.Environment['APPDATA'] = $appData
    $info.Environment['LOCALAPPDATA'] = $localAppData
    $info.Environment['MEIGA_MEASURE_EXPLORER'] = $instance
    $info.Environment['MEIGA_MEASURE_EXPLORER_FOLDER'] = $request
    $info.Environment['POWERSHELL_TELEMETRY_OPTOUT'] = '1'
    $info.Environment['POWERSHELL_UPDATECHECK'] = 'Off'
    $null = $info.Environment.Remove('PROMPT')
    $info.ArgumentList.Add('--trace-frames')
    $info.ArgumentList.Add($meiga.Trace)
    # Since subphase 8.6, meiga draws nothing while the session is locked or
    # disconnected, which is when -Away measures.
    $info.ArgumentList.Add('--draw-unseen')
    $meiga.Process = [Diagnostics.Process]::Start($info)
    $meiga.Id = $meiga.Process.Id
    $sample = $procs::Of($meiga.Id)
    if ($sample) { $meiga.CreateTime = $sample.CreateTime }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($meiga.Window -eq [IntPtr]::Zero) {
        Assert-Running $meiga
        $box = $native::DialogOf($meiga.Id)
        if ($box) { throw "meiga shows a message box: $box." }
        $windows = @($native::WindowsOf($meiga.Id, 'meiga'))
        if ($windows.Count -gt 0) { $meiga.Window = $windows[0] }
        elseif ($clock.Elapsed.TotalSeconds -ge 30) { throw 'The window of meiga did not appear in 30 s.' }
        else { Wait-Ms 50 }
    }
    while (-not (Test-Path -LiteralPath $meiga.Trace)) {
        Assert-Running $meiga
        if ($clock.Elapsed.TotalSeconds -ge 30) { throw 'meiga wrote no frame log in 30 s.' }
        Wait-Ms 50
    }
    $meiga.Reader = [MeigaExplorerKit.TraceReader]::new($meiga.Trace)
    if ($native::IsIconic($meiga.Window)) {
        throw 'The window of meiga is minimized: it would draw nothing.'
    }
    # Behind the other windows, without the focus, which nothing here needs:
    # out of the way of somebody who uses the computer meanwhile.
    $null = $native::SetWindowPos($meiga.Window, [IntPtr]::new(1), 0, 0, 0, 0, 0x13)
    Wait-Title $meiga $title
    Wait-Quiet $meiga 500
    $box = $native::DialogOf($meiga.Id)
    if ($box) { throw "meiga shows a message box: $box." }
    $meiga.Thread = $native::AttachTo($meiga.Window)
    if ($meiga.Thread -eq 0) { throw 'AttachThreadInput failed: the keys could not go with their key state.' }
    $meiga.Attached = $true
    $meiga.Layout = $native::GetKeyboardLayout($meiga.Thread)
    $meiga.Geometry = Get-Geometry $meiga
    $g = $meiga.Geometry
    $lines = $meiga.Reader.All
    $interval = if ($lines.Count) { $lines[$lines.Count - 1].Interval } else { $null }
    $layout = 'client {0}x{1} at {2} DPI, panel {3}x{4} with {5} rows, a frame every {6} ms at most' -f $g.Client.Right, $g.Client.Bottom,
        $g.Dpi, $g.Panel.Right, ($g.Panel.Bottom - $g.Panel.Top), $g.Rows, (Format-Number $interval 1)
    if ($script:Current) { $script:Current['layout'] = $layout }
    Write-Log "  meiga $label ($($meiga.Id)): $layout"
    $meiga
}
```

**Arrancar meiga: `Start-Meiga`.**

- **O programa da tab.** Escribe nun arquivo do cartafol da medición dúas liñas, o cartafol e un título, e crea un evento co nome da instancia e `-go`. O programa da tab atópaos polo contorno que herda de meiga: `MEIGA_MEASURE_EXPLORER` e `MEIGA_MEASURE_EXPLORER_FOLDER` (ver *O programa da tab*, máis abaixo).
- **O contorno de meiga**: o `APPDATA` e o `LOCALAPPDATA` da medición, onde meiga le o seu `config.toml` e escribe os scripts da integración; sen a telemetría nin a busca de versións novas de PowerShell; e sen o `PROMPT` de quen mide. O cartafol actual é o da medición.
- **Sen a sesión do meiga de antes**, desde a 7.2, coma di o comentario: cada parte arranca o seu meiga no mesmo `LOCALAPPDATA`, onde o de antes gardou a súa sesión ao pecharse; meiga restauraríaa, coa xanela e a tab do anterior, e as partes non empezarían todas igual.
- `--trace-frames` co rexistro en `.perf\explorer\<data>-<hora>\frames-<NN>-<parte>.csv`.
- `--draw-unseen`, desde a 8.6, coma di o comentario: desde entón, meiga non debuxa nada coa sesión bloqueada ou desconectada, que é cando mide `-Away`, salvo con esta opción, coa que debuxa coma antes ([ADR 0057](../adr/0057-a-robustez-do-contorno.md), decisión 2).
- Agarda a xanela, como moito 30 s, mirando se meiga mostra unha caixa de mensaxe, coma a dun erro do `config.toml`; e despois o rexistro, que abre co lector. Unha xanela minimizada non debuxaría nada.
- **Detrás das outras.** `SetWindowPos` con `HWND_BOTTOM` (1) e `SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE` (0x13) leva a xanela detrás das outras, sen activala: o script non necesita o foco, e non estorba a quen use o equipo. meiga debuxa igual unha xanela tapada ([ADR 0009](../adr/0009-xanela-que-non-se-ve.md)) e, con `--draw-unseen`, coa sesión desconectada ou bloqueada ([ADR 0057](../adr/0057-a-robustez-do-contorno.md)).
- Agarda o título, e 500 ms sen fotogramas, e une a súa entrada coa do fío da xanela. Despois calcula a disposición do panel, e escribe no rexistro o tamaño da área cliente, a escala, o panel, as súas filas e o intervalo dos fotogramas, o da última liña.

```powershell
# Asks the program of the tab to tell meiga another folder, where the
# explorer opens from then on.
function Set-TabFolder($Meiga, [string]$Folder) {
    $Meiga.Tells++
    $title = "$($Meiga.Instance).$($Meiga.Tells)"
    [IO.File]::WriteAllLines($Meiga.Request, [string[]]@($Folder, $title), $utf8)
    $null = $Meiga.Go.Set()
    Wait-Title $Meiga $title
    Wait-Quiet $Meiga 300
}

# Closes meiga as the button of its window does, and ends it, with what it
# started, if it does not end.
function Stop-Meiga($Meiga) {
    if ($Meiga.Attached) {
        $native::Detach($Meiga.Thread)
        $Meiga.Attached = $false
    }
    $process = $Meiga.Process
    if ($process) {
        $tree = @(if ($Meiga.CreateTime) { $procs::Descendants($Meiga.Id, $Meiga.CreateTime) })
        if (-not $process.HasExited) {
            if ($Meiga.Window -ne [IntPtr]::Zero) { $native::Close($Meiga.Window) }
            # meiga waits for the session of its tab, which can take 10 s
            # on a busy machine (ADR 0011).
            if (-not $process.WaitForExit(20000)) {
                Write-Log "  meiga $($Meiga.Label) did not end 20 s after WM_CLOSE: ending it"
                try { $process.Kill($true) } catch { }
                $null = $process.WaitForExit(5000)
            }
        }
        if ($process.HasExited -and $process.ExitCode -ne 0) {
            Write-Log "  meiga $($Meiga.Label) ended with exit code $($process.ExitCode)"
        }
        foreach ($child in $tree) { $null = $procs::Kill($child.Id, $child.CreateTime) }
        $process.Dispose()
        $Meiga.Process = $null
    }
    if ($Meiga.Reader) {
        $Meiga.Reader.Dispose()
        $Meiga.Reader = $null
    }
    if ($Meiga.Go) {
        $Meiga.Go.Dispose()
        $Meiga.Go = $null
    }
    $null = $script:Meigas.Remove($Meiga)
}
```

- `Set-TabFolder` leva o explorador a outro cartafol: escribe o cartafol e un título novo no arquivo e sinala o evento; o programa da tab dillos a meiga, e o script agarda o título.
- `Stop-Meiga` separa a entrada dos dous fíos; garda os procesos que lanzou meiga, e os seus, creados despois do seu pai, que un PID reutilizado non é (`Procs.Descendants`); e pecha a xanela con `WM_CLOSE`, coma o seu botón. meiga agarda pola sesión da súa tab, que nunha máquina ocupada pode levar 10 s ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)): se en 20 s non rematou, remátao, coa súa árbore. Despois remata os procesos que gardou, se aínda viven e seguen sendo os mesmos: `Procs.Kill` compara cando se crearon, con `GetProcessTimes`, antes de `TerminateProcess`. Un código de saída distinto de 0 só vai ao rexistro.

```powershell
# The frames that meiga started after $Posted, from the line $From of its
# log on.
function Get-Frames($Meiga, [int]$From, [double]$Posted) {
    $reader = $Meiga.Reader
    for ($index = $From; $index -lt $reader.All.Count; $index++) {
        $frame = $reader.All[$index]
        if ($frame.IsFrame -and $reader.StartOf($frame) -ge $Posted) { $frame }
    }
}

# From a key to the frame that shows its result: to the moment that the
# script read its line, and to the moment that meiga presented it, in the
# clock of meiga.
function Get-Timing($Meiga, $Frame, [double]$Posted) {
    if ($null -eq $Frame) { return @{ latency = $null; meiga = $null } }
    @{
        latency = [Math]::Round($Frame.Seen - $Posted, 3)
        meiga = [Math]::Round($Meiga.Reader.StartOf($Frame) + ($Frame.ComposeUs + $Frame.PresentUs) / 1000.0 - $Posted, 3)
    }
}
```

`Get-Frames` dá os fotogramas que empezaron despois dunha tecla. `Get-Timing` dá os dous tempos de cada medida desde a tecla: `latency`, ata que o script leu a liña do fotograma, o que vai fronte ao orzamento; e `meiga`, ata que meiga o presentou, no reloxo do script. A diferenza é o que tardou a liña en chegar ao script.

```powershell
# Types a key that shows the entries of a folder in the panel, as
# Ctrl+Shift+E, F5 or Backspace, and returns its frames over all of the
# panel: the first one, and the last one, with the entries. With -Draws, the
# key draws the panel at once, with no entries if the folder is another
# one. A folder that takes more than 0.3 s to read says "Reading..." first,
# once, over all of the panel too: when the last of those frames came that
# late, and could be that one, it waits for another one.
function Measure-Panel($Meiga, $Key, [switch]$Draws) {
    Wait-Quiet $Meiga 300
    $reader = $Meiga.Reader
    $panel = $Meiga.Geometry.Panel
    $from = $reader.All.Count
    $posted = Send-Key $Meiga $Key
    if (-not $reader.SpinUntil($from, $posted, 0, $panel, $noBox, 20000)) {
        Assert-Running $Meiga
        throw "$($Key.Text): the window did not draw the panel, $panel, in 20 s."
    }
    $null = $reader.SpinQuiet(400, 20000)
    $covers = @(Get-Frames $Meiga $from $posted | Where-Object { $_.Covers($panel) })
    if ($covers.Count -eq 0) {
        throw "$($Key.Text): the frame that drew the panel started before the key."
    }
    $own = if ($Draws) { 1 } else { 0 }
    if ($reader.StartOf($covers[-1]) - $posted -ge 295 -and $covers.Count - $own -le 1) {
        if ($reader.SpinUntil($from, $posted, $covers[-1].Number, $panel, $noBox, 20000)) {
            $null = $reader.SpinQuiet(400, 20000)
            $covers = @(Get-Frames $Meiga $from $posted | Where-Object { $_.Covers($panel) })
        }
    }
    [pscustomobject]@{
        Posted = $posted
        First = $covers[0]
        Last = $covers[-1]
        Covers = $covers.Count
        Frames = @(Get-Frames $Meiga $from $posted).Count
        # Two frames over all of the panel after the one of the key: the
        # first one said "Reading...".
        Reading = $covers.Count - $own -ge 2
    }
}
```

**Da tecla ás entradas: `Measure-Panel`.** `Send-PanelKey`, xusto antes no script, fai o mesmo sen medir, para Esc, que borra o filtro ou pecha o panel.

- Agarda 300 ms sen fotogramas, publica a tecla, e xira ata o primeiro fotograma que debuxa todo o panel; despois, ata que meiga leva 400 ms sen escribir. Entón colle todos os fotogramas sobre o panel desde a tecla. Con `-Draws`, o primeiro é o da propia tecla, que abre o panel.
- **«Reading…».** Se o último fotograma sobre o panel empezou 295 ms ou máis despois da tecla e, sen contar o da tecla, é o único, pode ser o de «Reading…», que meiga debuxa aos 300 ms: agarda outro, como moito 20 s. Se non chega, as entradas viñeron nese.
- Devolve a tecla, o primeiro e o último fotograma sobre o panel, cantos houbo, cantos fotogramas en total, e se un dixo «Reading…»: dous ou máis sobre o panel despois do da tecla.

```powershell
# Whether the panel shows an entry in the first row of its list: the pointer
# over it highlights it, which draws the row, and without one draws nothing.
# Entries that the search draws there meanwhile also say yes. Then the
# pointer goes out of the panel, over the terminal.
function Test-Entries($Meiga) {
    $reader = $Meiga.Reader
    $row = $Meiga.Geometry.Row
    $from = $reader.All.Count
    Send-Pointer $Meiga $Meiga.Geometry.Probe
    Wait-Ms 300
    $null = $reader.Poll()
    $hit = $false
    for ($index = $from; $index -lt $reader.All.Count; $index++) {
        $frame = $reader.All[$index]
        if ($frame.IsFrame -and $frame.Hits($row)) {
            $hit = $true
            break
        }
    }
    Send-Pointer $Meiga $Meiga.Geometry.Away
    $hit
}
```

**Hai entradas? `Test-Entries`.** Move o punteiro ao medio da primeira fila da lista, agarda 300 ms, e mira se algún fotograma debuxou nela: unha entrada resáltase co punteiro, e «No matching entries.» non. As entradas que debuxe nese intre a busca tamén din que si. Despois leva o punteiro ao terminal, fóra do panel.

### As partes, no código

```powershell
# Opens the panel in $Folder from another folder, F5, and opens it again
# after Esc, each round; then goes up, so that the explorer shows another
# folder at the start of the next round.
function Invoke-OpenUnit([string]$Name, [string]$Folder) {
    $meiga = Start-Meiga $Name $Folder
    $keys = Get-Keys $meiga
    $samples = $script:Samples[$Name]
    for ($round = 0; $round -le $Rounds; $round++) {
        $open = Measure-Panel $meiga $keys.Explorer -Draws
        $samples.Add((New-PanelSample $meiga $Name $round 'open' $open $open.Last))
        $read = Measure-Panel $meiga $keys.F5
        $samples.Add((New-PanelSample $meiga $Name $round 'F5' $read $read.Last))
        Send-PanelKey $meiga $keys.Escape
        $again = Measure-Panel $meiga $keys.Explorer -Draws
        $samples.Add((New-PanelSample $meiga $Name $round 'reopen' $again $again.First))
        $null = Measure-Panel $meiga $keys.Back
        Send-PanelKey $meiga $keys.Escape
        Write-Log ('[{0}] round {1}: open {2} ms, F5 {3} ms, open again {4} ms' -f $Name, $round,
            (Format-Number $samples[$samples.Count - 3].latency_ms), (Format-Number $samples[$samples.Count - 2].latency_ms),
            (Format-Number $samples[$samples.Count - 1].latency_ms))
    }
}
```

- **`open` e `wsl-open`.** En cada rolda: Ctrl+Maiús+E ata as entradas, o último fotograma sobre o panel; F5, tamén ata as súas entradas; Esc, que pecha o panel; e Ctrl+Maiús+E outra vez, ata o primeiro fotograma, que xa mostra as entradas que gardou o panel. Abrilo no mesmo cartafol tamén o le outra vez ([Código › meiga › `explorer.rs`](meiga.md#cratesmeigasrcexplorerrs)), pero iso xa non conta.
- Despois, Retroceso, co filtro baleiro, sobe ao cartafol de enriba, e Esc pecha o panel: na rolda seguinte, Ctrl+Maiús+E ábreo no cartafol da tab, que non é o que gardou.

```powershell
# A few typings of the benchmark of the filter
# (crates/meiga-core/benches/filter.rs), each one from an empty filter, but
# Backspace, from the word that the first one leaves: its word without the
# accent, which the keys of any layout write, a letter that most names
# have, letters that no name has, and a paste.
function Get-Typings($Meiga, $Keys) {
    $word = 'cancion'
    $typings = [Collections.Generic.List[object]]::new()
    $typings.Add([pscustomobject]@{ Name = $word; Keys = @(foreach ($c in $word.ToCharArray()) { New-CharacterKey $Meiga $c }); Paste = $null; Clear = $false })
    $typings.Add([pscustomobject]@{ Name = 'Backspace'; Keys = @(foreach ($c in $word.ToCharArray()) { $Keys.Back }); Paste = $null; Clear = $false })
    foreach ($text in 'e', 'zqzq') {
        $typings.Add([pscustomobject]@{ Name = $text; Keys = @(foreach ($c in $text.ToCharArray()) { New-CharacterKey $Meiga $c }); Paste = $null; Clear = $true })
    }
    if ($script:CanPaste) {
        $typings.Add([pscustomobject]@{ Name = 'paste'; Keys = @($Keys.Paste); Paste = 'foto 12 (copia)'; Clear = $true })
    }
    $typings
}
```

**As escrituras do filtro**, unhas das do *benchmark* do filtro ([Código › meiga-core › `benches/filter.rs`](meiga-core.md#cratesmeiga-corebenchesfilterrs)): `cancion`, letra a letra, sen o acento, que escriben as teclas de calquera distribución do teclado; sete Retrocesos, desde a palabra que deixa a primeira ata baleirar o filtro; `e`; `zqzq`; e, se se pode pegar, Ctrl+V, con `foto 12 (copia)` no portapapeis. Despois das tres últimas, Esc borra o filtro (`Clear`). O *benchmark* teclea a palabra co seu acento, `canción`, e tamén `src`, `img_12` e `notepad`. Ata `a5b6dca`, este comentario e a axuda do script dicían que as tecleaba coma o *benchmark*.

```powershell
# Types the typings in the panel open in $Folder, each key once meiga
# stopped drawing, up to its frame.
function Invoke-FilterUnit([string]$Name, [string]$Folder) {
    $meiga = Start-Meiga $Name $Folder
    $keys = Get-Keys $meiga
    $reader = $meiga.Reader
    $samples = $script:Samples[$Name]
    $null = Measure-Panel $meiga $keys.Explorer -Draws
    $typings = @(Get-Typings $meiga $keys)
    for ($round = 0; $round -le $Rounds; $round++) {
        $slowest = $null
        foreach ($typing in $typings) {
            if ($typing.Paste -and -not ($script:CanPaste -and (Set-ClipboardText $typing.Paste))) { continue }
            for ($index = 0; $index -lt $typing.Keys.Count; $index++) {
                $key = $typing.Keys[$index]
                Wait-Quiet $meiga 150
                $from = $reader.All.Count
                $posted = Send-Key $meiga $key
                $frame = $reader.SpinUntil($from, $posted, 0, $noBox, $noBox, 5000)
                if (-not $frame) {
                    Assert-Running $meiga
                    throw "$($typing.Name), key $($index + 1) ($($key.Text)): the window drew nothing in 5 s."
                }
                …
                $samples.Add($sample)
                if ($null -eq $slowest -or $sample.latency_ms -gt $slowest.latency_ms) { $slowest = $sample }
            }
            if ($typing.Clear) { Send-PanelKey $meiga $keys.Escape }
        }
        Write-Log ('[{0}] round {1}: slowest key {2} ms ({3}, key {4})' -f $Name, $round, (Format-Number $slowest.latency_ms), $slowest.typing, $slowest.key)
    }
}
```

- **`filter` e `wsl-filter`.** Abre o panel unha vez, e teclea as escrituras en cada rolda; a pegada, só mentres a parte pode pegar.
- Antes de cada tecla, agarda 150 ms sen fotogramas: así a tecla non agarda polo ritmo de meiga, e o seu fotograma é o primeiro que empeza despois dela. O cursor do filtro pestanexa, pero cada tecla móstrao outra vez e empeza de novo o seu pestanexo, así que, antes da tecla seguinte, non debuxa nada.
- Cada mostra garda o tempo, a causa do fotograma e o que presentou: os píxeles e os rectángulos.

```powershell
# Pastes $Text in the filter after F5, whose new reading of the folder ends
# the walk of the last search: the paste starts another one.
function Measure-Pasted($Meiga, $Keys, [string]$Unit, [int]$Round, [string]$Text) {
    $reader = $Meiga.Reader
    $null = Measure-Panel $Meiga $Keys.F5
    if (-not (Set-ClipboardText $Text)) { return $null }
    Wait-Quiet $Meiga 300
    $from = $reader.All.Count
    $posted = Send-Key $Meiga $Keys.Paste
    $own = $reader.SpinUntil($from, $posted, 0, $noBox, $noBox, 5000)
    if (-not $own) {
        Assert-Running $Meiga
        throw "Ctrl+V, with $Text in the clipboard: the window drew nothing in 5 s."
    }
    $found = $reader.SpinUntil($from, [double]::NaN, $own.Number, $noBox, $Meiga.Geometry.List, $searchTimeoutMs)
    $entries = Test-Entries $Meiga
    Send-PanelKey $Meiga $Keys.Escape
    $timing = Get-Timing $Meiga $found $posted
    $cause = if ($found) { $found.Cause } else { $null }
```

**Unha pegada: `Measure-Pasted`.** F5 le outra vez o cartafol, e remata así o percorrido da busca anterior: a pegada empeza outro. Despois de Ctrl+V, xira ata o seu fotograma, e despois ata o primeiro que debuxa na lista, como moito `$searchTimeoutMs`: as primeiras entradas atopadas debaixo, ou o fin da busca. `Test-Entries` di cal dos dous, e Esc borra o filtro. A súa cota baixa, `low_ms`, é o mesmo tempo: antes da pegada, meiga leva 300 ms sen debuxar, así que o fotograma da tecla sae no momento, e non co temporizador.

```powershell
# Types $Text in the filter after F5, a key every $typingCadenceMs.
function Measure-Typed($Meiga, $Keys, [string]$Unit, [int]$Round, [string]$Text, $Typed) {
    $reader = $Meiga.Reader
    $null = Measure-Panel $Meiga $Keys.F5
    Wait-Quiet $Meiga 300
    $count = $Typed.Count
    $messages = [long[][]]::new($count)
    $states = [byte[][]]::new($count)
    for ($index = 0; $index -lt $count; $index++) {
        $messages[$index] = $Typed[$index].Messages
        $states[$index] = $Typed[$index].State
    }
    $from = $reader.All.Count
    $posted = $typer::Run($reader, $Meiga.Window, $Meiga.Thread, $messages, $states, $typingCadenceMs, $Meiga.Geometry.List, $searchTimeoutMs)
    $results = @($typer::Waits($reader, $from, $posted, $Meiga.Geometry.List))
    $entries = Test-Entries $Meiga
    Send-PanelKey $Meiga $Keys.Escape
    $lows = [Collections.Generic.List[object]]::new()
    foreach ($result in $results) {
        $wait = if ([double]::IsNaN($result.WaitMs)) { $null } else { [Math]::Round($result.WaitMs, 3) }
        $meigaWait = if ([double]::IsNaN($result.MeigaWaitMs)) { $null } else { [Math]::Round($result.MeigaWaitMs, 3) }
        $ownMs = if ([double]::IsNaN($result.OwnMs)) { $null } else { [Math]::Round($result.OwnMs, 3) }
        $gap = if ($result.Key -gt 0) { [Math]::Round($posted[$result.Key] - $posted[$result.Key - 1], 3) } else { $null }
        # The frame of a key that the timer of meiga drew, an interval later,
        # may already have the first entries that the search found for it.
        $low = if ($result.OwnCause -eq 'timer' -and $null -ne $wait) { $ownMs } else { $wait }
    …
    $waits = @($results | Where-Object { -not [double]::IsNaN($_.WaitMs) })
    $slowest = $null
    $meigaSlowest = $null
    $slowestLow = $null
    if ($entries -and $waits.Count) {
        $worst = $waits | Sort-Object WaitMs -Descending | Select-Object -First 1
        $slowest = [Math]::Round($worst.WaitMs, 3)
        $meigaSlowest = [Math]::Round($worst.MeigaWaitMs, 3)
        $slowestLow = ($lows | Where-Object { $null -ne $_ } | Measure-Object -Maximum).Maximum
    }
    $last = $results[$results.Count - 1]
    $lastMs = if ($entries -and -not [double]::IsNaN($last.WaitMs)) { [Math]::Round($last.WaitMs, 3) } else { $null }
    $firstOwn = if ([double]::IsNaN($results[0].OwnMs)) { $null } else { [Math]::Round($results[0].OwnMs, 3) }
    $deferred = @($results | Where-Object { $_.OwnCause -eq 'timer' }).Count
```

**Un nome tecleado: `Measure-Typed`.**

- Teclea o nome con `Typing.Run`, e `Typing.Waits` di o que trouxo cada tecla; e `Test-Entries`, se o nome ten entradas.
- **A tecla máis lenta**, das que trouxeron entradas, é o tempo da rolda. Unha tecla cuxo fotograma debuxou o temporizador de meiga, un intervalo despois, pode ter xa nel as súas primeiras entradas, e o script contou o seguinte: o seu `low_ms` é o do seu propio fotograma, e a máis lenta dos `low_ms` é a cota baixa da rolda.
- `last_ms` é o tempo da última tecla; `deferred`, cantas teclas tiveron o seu fotograma co temporizador; e `own_ms`, o da primeira tecla ata o seu fotograma.
- Cada tecla vai tamén en `search-keys.csv`, co tempo desde a anterior (`gap_ms`).

```powershell
# Searches each of -Names below $Folder, pasted and typed, each round.
function Invoke-SearchUnit([string]$Name, [string]$Folder) {
    $meiga = Start-Meiga $Name $Folder
    $keys = Get-Keys $meiga
    $null = Measure-Panel $meiga $keys.Explorer -Draws
    $typed = @{}
    foreach ($text in $Names) {
        $typed[$text] = @(foreach ($c in $text.ToCharArray()) { New-CharacterKey $meiga $c })
    }
    for ($round = 0; $round -le $Rounds; $round++) {
        $parts = [Collections.Generic.List[string]]::new()
        foreach ($text in $Names) {
            if ($script:CanPaste) {
                $pasted = Measure-Pasted $meiga $keys $Name $round $text
                if ($pasted) { $parts.Add("$text pasted $(Format-Search $pasted)") }
            }
            $sample = Measure-Typed $meiga $keys $Name $round $text $typed[$text]
            $parts.Add("$text typed $(Format-Search $sample)")
        }
        Write-Log "[$Name] round $round`: $($parts -join ', ')"
    }
}
```

**`search` e `wsl-search`.** Abre o panel debaixo de `-Repos`, ou de `/usr` no 9P, e en cada rolda busca cada nome, pegado, se se pode pegar, e tecleado.

### O repouso e a memoria

```powershell
# The memory and the threads of meiga at a point of the idle unit.
function Get-Point($Meiga, [int]$Round, [string]$Point) {
    $sample = $procs::Of($Meiga.Id)
    if (-not $sample) { throw 'meiga ended.' }
    [pscustomobject][ordered]@{
        round = $Round
        point = $Point
        private_mb = [Math]::Round($sample.PrivateBytes / 1MB, 2)
        private_ws_mb = [Math]::Round($sample.PrivateWs / 1MB, 2)
        threads = $sample.ThreadCount
        folder_reader = $procs::Named($sample, 'folder reader').Count
        folder_search = $procs::Named($sample, 'folder search').Count
        handles = $sample.Handles
    }
}

# What meiga uses over -IdleSeconds, doing nothing: its context switches,
# which are its wake-ups, of all its threads, of the one of its window and
# of the ones of the explorer; its processor; the lines of its frame log;
# and its threads at the end.
function Measure-Idle($Meiga, [int]$Round, [string]$State) {
    $reader = $Meiga.Reader
    $null = $reader.Poll()
    $from = $reader.All.Count
    $before = $procs::Of($Meiga.Id)
    Wait-Ms ($IdleSeconds * 1000)
    $after = $procs::Of($Meiga.Id)
    if (-not $before -or -not $after) { throw 'meiga ended.' }
    $null = $reader.Poll()
    $seconds = ($after.At - $before.At) / 1000
    $frames = 0
    for ($index = $from; $index -lt $reader.All.Count; $index++) {
        if ($reader.All[$index].IsFrame) { $frames++ }
    }
    $readers = @($procs::Named($after, 'folder reader'))
    $searches = @($procs::Named($after, 'folder search'))
    $explorer = 0L
    foreach ($thread in $readers + $searches) { $explorer += $procs::Switches($before, $after, [long]$thread.Id) }
    [pscustomobject][ordered]@{
        round = $Round
        state = $State
        seconds = [Math]::Round($seconds, 2)
        wakeups_per_s = [Math]::Round($procs::Switches($before, $after, 0) / $seconds, 2)
        window_wakeups_per_s = [Math]::Round($procs::Switches($before, $after, [long]$Meiga.Thread) / $seconds, 2)
        explorer_wakeups_per_s = [Math]::Round($explorer / $seconds, 2)
        cpu_pct = [Math]::Round(($after.Cpu - $before.Cpu) / 10000.0 / ($seconds * 1000) * 100, 3)
        mcycles_per_s = [Math]::Round(($after.Cycles - $before.Cycles) / 1e6 / $seconds, 3)
        frames = $frames
        lines = $reader.All.Count - $from
        threads = $after.ThreadCount
        folder_reader = $readers.Count
        folder_search = $searches.Count
        private_mb = [Math]::Round($after.PrivateBytes / 1MB, 2)
    }
}
```

- `Get-Point` dá a memoria privada de meiga, a parte privada do seu *working set*, os seus fíos, os do explorador, polos seus nomes, e os seus *handles*, nun punto do repouso.
- `Measure-Idle` toma unha fotografía, dorme `-IdleSeconds` e toma outra: os espertares por segundo de todos os fíos de meiga, os do fío da súa xanela e, desde `e02ac3b`, os dos fíos do explorador que hai ao final; a CPU, en % dun núcleo, e os ciclos; os fotogramas e as liñas do rexistro; e, ao final, os fíos, os do explorador e a memoria privada. Os espertares son os cambios de contexto ([Tecnoloxías › Medición do rendemento](../tecnoloxias.md#19-medición-do-rendemento)), e os dun fío que remata no medio pérdense.

```powershell
# Waits until the search below the folder walked and filtered all: its
# thread, folder search, then waits for another filter, on its condition
# variable, with the wait reason WrAlertByThreadId (37), for 200 ms in a
# row. While it walks, it also waits for the disk, with others, as
# Executive (0), at times for longer than that; and so, if a version of
# Windows waited otherwise, a wait of 2 s without a context switch says it
# too.
function Wait-SearchEnd($Meiga, [int]$TimeoutMs) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $since = $null
    $switches = -1L
    while ($true) {
        $threads = $procs::Named($procs::Of($Meiga.Id), 'folder search')
        if ($threads.Count -eq 0) { return }
        $thread = $threads[0]
        if ($thread.State -eq 5 -and [long]$thread.Switches -eq $switches) {
            $condition = $thread.WaitReason -eq 37
            if (($condition -and $since.ElapsedMilliseconds -ge 200) -or $since.ElapsedMilliseconds -ge 2000) { return }
        }
        else {
            $since = [Diagnostics.Stopwatch]::StartNew()
            $switches = if ($thread.State -eq 5) { [long]$thread.Switches } else { -1L }
        }
        if ($clock.ElapsedMilliseconds -ge $TimeoutMs) {
            throw "The search below the folder did not end its walk in $($TimeoutMs / 1000) s."
        }
        $null = $Meiga.Reader.Poll()
        Wait-Ms 20
    }
}
```

**O fin da busca: `Wait-SearchEnd`.** Cando percorreu e filtrou todo, o fío da busca, `folder search`, agarda outro filtro na súa variábel de condición, co motivo `WrAlertByThreadId` (37) ([Código › meiga-win › `walk.rs`](meiga-win.md#cratesmeiga-winsrcwalkrs)). O script dá a busca por rematada cando o fío leva 200 ms agardando así sen ningún cambio de contexto, ou 2 s sen ningún, agarde polo que agarde, por se unha versión de Windows agarda doutra maneira; ou cando xa non hai ese fío. Se en 30 s non rematou, a parte falla. Mentres percorre, o fío tamén agarda polo disco, co motivo `Executive` (0), entre outros, ás veces máis de 200 ms. Ata `e02ac3b`, calquera espera de 200 ms valía, tamén a dun disco lento, e a memoria despois dunha busca tomábase no medio do percorrido.

```csharp
// How long the caret blinks after the last key: SPI_GETCARETTIMEOUT,
// 5 s by default.
public static uint CaretTimeout()
{
    uint value = 0;
    return SystemParametersInfoW(0x2022, 0, ref value, 0) && value > 0 ? value : 5000;
}
```

```powershell
# Each round, in a new meiga: the memory before the panel opens, and with it
# open on the made-up folder; a search below -Repos, or without it, a filter
# in the made-up folder; then the panel open once the caret stopped, and
# closed, for -IdleSeconds each.
function Invoke-IdleUnit([string]$Name) {
    $caret = [int]$native::CaretTimeout()
    $points = $script:Samples['idle-points']
    $windows = $script:Samples['idle-windows']
    for ($round = 1; $round -le $Rounds; $round++) {
        $meiga = Start-Meiga $Name $madeUp
        $keys = Get-Keys $meiga
        Wait-Ms ($settleSeconds * 1000)
        Wait-Quiet $meiga 500
        $points.Add((Get-Point $meiga $round 'before'))
        $null = Measure-Panel $meiga $keys.Explorer -Draws
        Wait-Ms 2000
        Wait-Quiet $meiga 500
        $points.Add((Get-Point $meiga $round 'open'))
        $text = 'cancion'
        if ($hasRepos) {
            Send-PanelKey $meiga $keys.Escape
            Set-TabFolder $meiga $Repos
            $null = Measure-Panel $meiga $keys.Explorer -Draws
            $text = $Names[0]
        }
        foreach ($character in $text.ToCharArray()) {
            Wait-Ms $typingCadenceMs
            $null = Send-Key $meiga (New-CharacterKey $meiga $character)
        }
        $typed = $kitClock::Ms
        Wait-SearchEnd $meiga 30000
        Wait-Quiet $meiga 300
        if ($hasRepos) { $points.Add((Get-Point $meiga $round 'search')) }
        # The caret of the filter blinks until the caret timeout after the
        # last key, if Windows lets it blink.
        $left = $caret + 1000 - ($kitClock::Ms - $typed)
        if ($left -gt 0) { Wait-Ms ([int]$left) }
        Wait-Quiet $meiga 1000
        $open = Measure-Idle $meiga $round 'open'
        $windows.Add($open)
        Send-PanelKey $meiga $keys.Explorer
        Wait-Ms ($settleSeconds * 1000)
        Wait-Quiet $meiga 500
        $points.Add((Get-Point $meiga $round 'closed'))
        $closed = Measure-Idle $meiga $round 'closed'
        $windows.Add($closed)
        Stop-Meiga $meiga
        $memory = @($points | Where-Object { $_.round -eq $round } | ForEach-Object { '{0} {1} MB' -f $_.point, (Format-Number $_.private_mb 1) })
        Write-Log ('[{0}] round {1}: open {2} wake-ups/s, {3} frames; closed {4} wake-ups/s, {5} frames, {6} threads searching; {7}' -f $Name, $round,
            (Format-Number $open.wakeups_per_s), $open.frames, (Format-Number $closed.wakeups_per_s), $closed.frames, $closed.folder_search, ($memory -join ', '))
    }
}
```

**`idle`.** Cada rolda, nun meiga novo:

1. Agarda 5 s e que meiga deixe de debuxar, e toma a memoria de antes (`before`).
2. Abre o panel no cartafol inventado, agarda 2 s e que deixe de debuxar, e tómaa outra vez (`open`).
3. Con `-Repos`, pecha o panel, leva a tab a `-Repos` e ábreo alí; e teclea o primeiro de `-Names`, unha tecla cada 100 ms. Sen el, teclea `cancion` no cartafol inventado.
4. Agarda o fin da busca, e toma a memoria (`search`), se buscou en `-Repos`.
5. Agarda a que o cursor do filtro deixe de pestanexar: o tempo de espera do cursor de Windows despois da última tecla, que le `CaretTimeout` (5 s se Windows non o dá; ver [Tecnoloxías › O cursor de Windows](../tecnoloxias.md#38-o-cursor-de-windows-pestanexo-tempo-e-grosor)), máis 1 s, e 1 s sen fotogramas.
6. Mide o repouso co panel aberto (`open`).
7. Pecha o panel con Ctrl+Maiús+E, agarda 5 s e que meiga deixe de debuxar, toma a memoria (`closed`), e mide o repouso co panel pechado (`closed`).

O cursor do terminal non pestanexa: o programa da tab ocúltao.

### O resumo, no código

```powershell
# The median, the 95th percentile (nearest rank) and the highest of numbers.
function Get-Stats([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    $n = $sorted.Count
    if ($n -eq 0) { return [pscustomobject]@{ n = 0; median = $null; p95 = $null; max = $null } }
    $median = if ($n % 2) { $sorted[($n - 1) / 2] } else { ($sorted[$n / 2 - 1] + $sorted[$n / 2]) / 2 }
    $rank = [Math]::Min($n - 1, [int][Math]::Ceiling(0.95 * $n) - 1)
    [pscustomobject]@{ n = $n; median = $median; p95 = $sorted[$rank]; max = $sorted[$n - 1] }
}

# Export-Csv writes the numbers with the culture of the thread: with the
# Galician or Spanish one, 1,5 instead of 1.5.
function Save-Csv([string]$Name, $Rows) {
    $list = @($Rows)
    if ($list.Count -eq 0) { return }
    $culture = [Globalization.CultureInfo]::CurrentCulture
    [Globalization.CultureInfo]::CurrentCulture = $invariant
    try { $list | Export-Csv -LiteralPath (Join-Path $OutDir "$Name.csv") -NoTypeInformation -Encoding utf8NoBOM }
    finally { [Globalization.CultureInfo]::CurrentCulture = $culture }
}
```

- `Get-Stats` calcula a mediana e o percentil 95 coma [`measure-startup.ps1`](#toolsperfmeasure-startupps1), polo rango máis próximo, e a máis alta. Con 11 roldas, ⌈0,95 · 11⌉ = 11: o percentil 95 é a máis alta, e `p95 over` quere dicir que algunha rolda pasou o orzamento.
- `Save-Csv` escribe os CSV co punto decimal, coma `measure.ps1`, pero doutra maneira: en vez de pasar cada número a texto, pon a cultura invariante no fío mentres `Export-Csv` escribe, e despois volta á de antes. Unha lista baleira non escribe ningún arquivo.

```powershell
function Add-Row([string]$Unit, [string]$Metric, [string]$Of, $Values, $Budget, [string]$Note = '') {
    $numbers = [double[]]@(@($Values) | Where-Object { $null -ne $_ } | ForEach-Object { [double]$_ })
    $stats = Get-Stats $numbers
    $result = if ($stats.n -eq 0) { 'no samples' }
    elseif ($null -eq $Budget) { '' }
    elseif ($stats.median -gt $Budget) { 'over' }
    elseif ($stats.p95 -gt $Budget) { 'p95 over' }
    else { 'within' }
    $rounded = { param($Value) if ($null -eq $Value) { $null } else { [Math]::Round([double]$Value, 3) } }
    $script:Rows.Add([pscustomobject][ordered]@{
            unit = $Unit
            metric = $Metric
            of = $Of
            n = $stats.n
            median = & $rounded $stats.median
            p95 = & $rounded $stats.p95
            max = & $rounded $stats.max
            budget = $Budget
            result = $result
            note = $Note
        })
}
```

`Add-Row` fai unha fila do resumo con `Get-Stats` e o resultado, desde a mediana e o percentil 95 fronte ao orzamento. As mostras da rolda que non conta quedan fóra antes, nas funcións de cada parte.

```powershell
# The rows of a unit of the panel, open or wsl-open, with the same budgets:
# 50 ms up to the entries of a folder (subphase 5.1), and 16 ms to open the
# panel again with the ones that it kept (subphase 5.7).
function Add-OpenRows([string]$Name) {
    $samples = @($script:Samples[$Name] | Where-Object { $_.counted })
    $labels = [ordered]@{
        open = 'Ctrl+Shift+E from another folder: key to its entries'
        F5 = 'F5: key to the entries read again'
        reopen = 'Ctrl+Shift+E again: key to the entries that it kept'
    }
    $budgets = @{ open = 50; F5 = 50; reopen = 16 }
    foreach ($what in $labels.Keys) {
        $these = @($samples | Where-Object { $_.what -eq $what })
        $reading = @($these | Where-Object { $_.reading }).Count
        $note = if ($reading) { "$reading said Reading... first" } else { '' }
        Add-Row $Name $labels[$what] 'ms' @($these | ForEach-Object { $_.latency_ms }) $budgets[$what] $note
    }
}
```

```powershell
# The rows of a unit of the search. With -Near, through 9P, only the first
# of -Names, near the folder, has the budget (ADR 0043).
function Add-SearchRows([string]$Name, $Budget, [switch]$Near) {
    $samples = @($script:Samples[$Name] | Where-Object { $_.counted })
    foreach ($text in $Names) {
        foreach ($mode in 'pasted', 'typed') {
            $these = @($samples | Where-Object { $_.name -eq $text -and $_.mode -eq $mode })
            if ($these.Count -eq 0) { continue }
            $found = @($these | Where-Object { $_.entries })
            …
            $judged = if (-not $Near -or $text -ceq $Names[0]) { $Budget } else { $null }
            Add-Row $Name $metric 'ms' @($found | ForEach-Object { $_.latency_ms }) $judged ($notes -join '; ')
        }
    }
}
```

- **Os orzamentos de `open` e `wsl-open`**: 50 ms ata as entradas, ao abrir e con F5, e 16 ms para voltar abrir o panel. `filter` e `wsl-filter` teñen 16 ms, e `search` e `wsl-search`, 100 ms.
- **O 9P.** Con `-Near`, na busca polo 9P, só o primeiro de `-Names`, o nome preto do cartafol, ten orzamento ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisión 4).
- **Os nomes sen entradas.** Pegado, a fila di canto levou o fin da busca, sen orzamento; tecleado, só que ningunha entrada o ten, sen mostras.

```powershell
# The rows of the idle unit, with the budgets of subphase 5.7 (ADR 0043):
# nothing of meiga wakes, but the threads of Windows, which count only in
# the wake-ups of meiga; 0.0 % of a core, below 0.05; no thread of the
# explorer once the panel is closed; and the memory over the one before
# the panel opens.
function Add-IdleRows {
    $windows = @($script:Samples['idle-windows'])
    $states = [ordered]@{ open = 'panel open, caret stopped'; closed = 'panel closed' }
    foreach ($state in $states.Keys) {
        $these = @($windows | Where-Object { $_.state -eq $state })
        $label = $states[$state]
        Add-Row 'idle' "$label`: wake-ups of meiga" '/s' @($these | ForEach-Object { $_.wakeups_per_s }) $null
        Add-Row 'idle' "$label`: wake-ups of the thread of its window" '/s' @($these | ForEach-Object { $_.window_wakeups_per_s }) 0
        Add-Row 'idle' "$label`: wake-ups of the threads of the explorer" '/s' @($these | ForEach-Object { $_.explorer_wakeups_per_s }) 0
        Add-Row 'idle' "$label`: processor" '% of a core' @($these | ForEach-Object { $_.cpu_pct }) 0.05
        Add-Row 'idle' "$label`: frames in $IdleSeconds s" 'frames' @($these | ForEach-Object { $_.frames }) 0
        Add-Row 'idle' "$label`: threads named folder reader" 'threads' @($these | ForEach-Object { $_.folder_reader }) 0
        $searching = if ($state -eq 'closed') { 0 } else { $null }
        Add-Row 'idle' "$label`: threads named folder search" 'threads' @($these | ForEach-Object { $_.folder_search }) $searching
    }
    $points = @($script:Samples['idle-points'])
    $labels = [ordered]@{
        before = 'before the panel opens'
        open = 'the panel open on 5 000 entries'
        search = 'after a search below -Repos'
        closed = "$settleSeconds s after closing the panel"
    }
    $budgets = @{ open = 1; search = 20; closed = 3 }
    foreach ($point in $labels.Keys) {
        $these = @($points | Where-Object { $_.point -eq $point })
        if ($these.Count -eq 0) { continue }
        Add-Row 'idle' "private memory, $($labels[$point])" 'MB' @($these | ForEach-Object { $_.private_mb }) $null
        if ($point -ne 'before') {
            $over = foreach ($sample in $these) {
                $first = $points | Where-Object { $_.round -eq $sample.round -and $_.point -eq 'before' } | Select-Object -First 1
                if ($first) { $sample.private_mb - $first.private_mb }
            }
            Add-Row 'idle' "private memory over the one before, $($labels[$point])" 'MB' @($over) $budgets[$point]
        }
        Add-Row 'idle' "threads, $($labels[$point])" 'threads' @($these | ForEach-Object { $_.threads }) $null
        if ($point -eq 'closed') {
            Add-Row 'idle' "threads of the explorer, $($labels[$point])" 'threads' @($these | ForEach-Object { $_.folder_reader + $_.folder_search }) 0
        }
    }
}
```

**Os orzamentos do repouso** ([ADR 0043](../adr/0043-os-orzamentos-do-explorador.md), decisións 5 e 6):

- Os espertares de todo meiga non teñen orzamento: os fíos de Windows, coma os traballadores do seu *thread pool*, contan só neles. Os do fío da xanela e os dos fíos do explorador, 0; a CPU, menos de 0,05 % dun núcleo; e os fotogramas, 0.
- Ningún fío `folder reader`, nin co panel aberto nin co pechado; e ningún `folder search` co panel pechado. Co panel aberto, o da busca agarda outro filtro.
- A memoria privada, sobre a de antes de abrir o panel na mesma rolda: como moito 1 MB co panel aberto, 20 MB despois da busca, e 3 MB 5 s despois de pechalo, cando tampouco ten que quedar ningún fío do explorador.

`Save-Summary` garda `summary.csv` e `summary.json` despois de cada parte, e ao final; e `Show-Summary` mostra a táboa, coas notas, e escríbea tamén en `measure.log`.

```powershell
# Runs a unit: with -Away, once nobody has been at the session for
# $awaySettleSeconds, and again if somebody comes back meanwhile; and once
# more if it fails. A unit that pastes keeps the text of the clipboard when
# it starts, then, and puts it back when it ends, also when it is disturbed
# or fails. Saves its samples and adds its rows.
function Invoke-Unit($Item) {
    $name = $Item.Name
    $record = [ordered]@{ unit = $name; status = 'running'; tries = 0; failures = 0; disturbed = 0; seconds = $null; busy_cores = $null; session = $null; pastes = $null; layout = $null; error = $null }
    $script:Units[$name] = $record
    $script:Current = $record
    $clock = $null
    while ($true) {
        if ($Away) {
            $session = Wait-Away
            $guard::Arm($session.Connect, $session.Lock)
        }
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $record.tries++
        foreach ($list in $Item.Lists) { $script:Samples[$list] = [Collections.Generic.List[object]]::new() }
        $record.busy_cores = [Math]::Round($native::BusyCores(1000), 2)
        $record.session = Format-Session (Get-Session)
        Write-Log "[$name] try $($record.tries): the session is $($record.session), $(Format-Number $record.busy_cores) busy cores"
        $failure = $null
        $disturbance = $null
        if ($Item.Pastes) {
            $script:Clipboard = Save-Clipboard
            $script:Pasted = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
            $script:CanPaste = $script:Clipboard.CanPaste
            $record.pastes = $script:CanPaste
        }
        try {
            & $Item.Body
        }
        catch {
            $disturbance = Get-Disturbance $_.Exception
            if (-not $disturbance) {
                $failure = '{0} (line {1})' -f $_.Exception.Message, $_.InvocationInfo.ScriptLineNumber
            }
        }
        finally {
            $guard::Disarm()
            Stop-AllMeigas
            if ($Item.Pastes) { Restore-Clipboard }
        }
        if ($disturbance) {
            $record.disturbed++
            $script:AwaySince = $null
            Write-Log "[$name] DISTURBED: $disturbance. It runs again once nobody is at the session."
            if ($record.disturbed -lt 20) { continue }
            $record.status = 'gave up'
            $record.error = "disturbed $($record.disturbed) times"
            break
        }
        if (-not $failure) {
            $record.status = 'done'
            break
        }
        $record.failures++
        Write-Log "[$name] FAILED: $failure"
        if ($record.failures -lt 2) {
            Write-Log "[$name] it runs once more."
            continue
        }
        $record.status = 'failed'
        $record.error = $failure
        break
    }
    $record.seconds = [Math]::Round($clock.Elapsed.TotalSeconds, 1)
    $script:Current = $null
    if ($record.status -eq 'done') {
        foreach ($list in $Item.Lists) { Save-Csv $list $script:Samples[$list] }
        & $Item.Rows
        Write-Log "[$name] done in $(Format-Number $record.seconds 1) s"
    }
    else {
        $script:Errors++
        Write-Log "[$name] gave up: $($record.error)"
    }
    Save-Summary
}
```

**Unha parte: `Invoke-Unit`.**

- Con `-Away`, agarda a sesión soa, e arma `Guard` co seu estado.
- Cada intento empeza coas listas das mostras baleiras, e apunta os procesadores ocupados durante un segundo (`BusyCores`, con `GetSystemTimes`) e o estado da sesión. Nunha parte que pega (`Pastes`: `filter`, `search`, `wsl-filter` e `wsl-search`), garda despois o portapapeis, con `Save-Clipboard`, empeza baleira a lista dos textos que pega (`Pasted`), e apunta se pode pegar (`pastes`).
- Pase o que pase, desarma `Guard`, pecha os meigas e, nunha parte que pega, devolve o portapapeis, con `Restore-Clipboard`: tamén cando a interrompen ou falla, antes de que corra outra vez.
- **Interrompida**, só con `-Away`, se a excepción, ou unha das que a envolven, é `DisturbedException` (`Get-Disturbance`): corre outra vez, despois doutros 60 s coa sesión soa, ata 20 veces. **Fallida**, con outro erro: corre unha vez máis, e despois déixase.
- Se rematou, garda as mostras e engade as súas filas; se non, conta un erro, e o script sae co código 1.

### O corpo do script

```powershell
# A folder of 5 000 entries, 500 folders and 4 500 files, with the names of
# the benchmark of the listing (crates/meiga-win/benches/listing.rs).
function New-MadeUp([string]$Folder) {
    $o = [char]0x00F3
    $capitalA = [char]0x00C1
    $eAcute = [char]0x00E9
    $files = 'IMG_{n:04}.jpg', 'informe {n}.docx', "canci${o}n {n}.mp3", "${capitalA}rbore_{n}.txt", 'README{n}.md',
    'data-{n}.json', 'Foto {n} (copia).png', 'z{n}.log', "${eAcute}poca {n}.ods", 'nota{n}.TXT'
    $null = [IO.Directory]::CreateDirectory($Folder)
    $empty = [byte[]]::new(0)
    for ($n = 0; $n -lt 5000; $n++) {
        if ($n % 10 -eq 0) {
            $name = switch ([int]($n / 10) % 4) {
                0 { "Cartafol $n" }
                1 { "src-$n" }
                2 { "${capitalA}nxeles $n" }
                default { 'build_{0:00000}' -f $n }
            }
            $null = [IO.Directory]::CreateDirectory([IO.Path]::Combine($Folder, $name))
        }
        else {
            # The files, counted apart from the folders, take each name in
            # turn.
            $file = $n - [int][Math]::Floor($n / 10) - 1
            $name = $files[$file % $files.Count].Replace('{n:04}', $n.ToString('0000', $invariant)).Replace('{n}', $n.ToString($invariant))
            [IO.File]::WriteAllBytes([IO.Path]::Combine($Folder, $name), $empty)
        }
    }
}
```

**O cartafol inventado**, coma o do *benchmark* da listaxe ([Código › meiga-win › `benches/listing.rs`](meiga-win.md#cratesmeiga-winbencheslistingrs)): 5 000 entradas, unha de cada dez un cartafol, 500, con catro nomes por turnos, e 4 500 arquivos baleiros, con dez nomes por turnos, con números, acentos e maiúsculas. As letras con acento van cos seus códigos, para que o script siga sendo ASCII, coma os outros (ver [`check-powershell.ps1`](ferramentas.md#toolscheck-powershellps1)).

```powershell
# The distribution of WSL that meiga lists first, as tools/check-explorer.ps1
# finds it: installed (State 1), and not an engine of Docker Desktop or
# Rancher Desktop, if the system has wsl.exe; the default one first, and then
# the others by name.
function Get-Distribution {
    if (-not (Test-Path -LiteralPath (Join-Path ([Environment]::SystemDirectory) 'wsl.exe'))) { return $null }
    $lxss = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Lxss'
    $key = Get-Item -LiteralPath $lxss -ErrorAction Ignore
    if (-not $key) { return $null }
    $default = $key.GetValue('DefaultDistribution')
    @(Get-ChildItem -LiteralPath $lxss -ErrorAction Ignore |
            ForEach-Object { Get-ItemProperty -LiteralPath $_.PSPath } |
            Where-Object {
                $_.PSObject.Properties['DistributionName'] -and $_.PSObject.Properties['State'] -and
                $_.State -eq 1 -and $_.DistributionName -notmatch '^(docker|rancher)-desktop'
            } |
            Sort-Object { $_.PSChildName -ne $default }, DistributionName |
            ForEach-Object DistributionName) | Select-Object -First 1
}
```

**A distribución**, coma a atopa `check-explorer.ps1`: se o cartafol do sistema ten `wsl.exe`, a primeira das instaladas (`State` 1) no rexistro de WSL, sen as de Docker Desktop e Rancher Desktop, a por defecto primeiro e despois as outras polo nome ([Tecnoloxías › As rutas de WSL noutros programas](../tecnoloxias.md#78-as-rutas-de-wsl-noutros-programas)). `Remove-Folder`, despois, borra un cartafol, ata 10 veces, cada 500 ms, mentres algo que rematou aínda ten un arquivo aberto.

```powershell
$started = Get-Date
$stamp = $started.ToString('yyyyMMdd-HHmmss', $invariant)
$OutDir = Join-Path $repository ".perf\explorer\$stamp"
$null = New-Item -ItemType Directory -Force -Path $OutDir
$logFile = Join-Path $OutDir 'measure.log'
$selected = @(if ($Unit -contains 'All') { 'Open', 'Filter', 'Search', 'Wsl', 'Idle' } else { $Unit })

# What the measurement makes in the temporary folder: the made-up folder, the
# APPDATA and the LOCALAPPDATA of meiga, the program of its tab and the files
# where it reads its folders.
$root = Join-Path ([IO.Path]::GetTempPath()) "meiga-measure-explorer-$PID"
$appData = Join-Path $root 'appdata'
$localAppData = Join-Path $root 'localappdata'
$madeUp = Join-Path $root 'entries'
$quietScript = Join-Path $root 'quiet.ps1'
```

Os resultados van a `.perf\explorer\<data>-<hora>\`, e o que fai a medición, ao cartafol temporal, cun cartafol co número do proceso de PowerShell: o cartafol inventado, o `APPDATA` e o `LOCALAPPDATA` de meiga, o programa da tab e os arquivos dos seus cartafoles.

```powershell
# The program of the tab: the PowerShell that runs this script, or Windows
# PowerShell. It reads nothing, and runs with -NoProfile and -NonInteractive,
# with which PSReadLine does not load; if it ever did, its history would go
# to a file of the measurement: APPDATA does not move it, as PSReadLine finds
# the folder of the user with Windows.
$quietText = @'
# The program of the tab of meiga.exe in tools/perf/measure-explorer.ps1. It
# hides the cursor, which so never blinks, and tells meiga the folder of its
# shell (OSC 9;9), where the explorer opens, and a title (OSC 0), which the
# window shows once meiga has read both, from the two lines of a file; then
# it waits until the measurement sets its event, to tell it another folder.
$ErrorActionPreference = 'Stop'
if (Get-Module -Name PSReadLine) {
    Set-PSReadLineOption -HistorySaveStyle SaveNothing -HistorySavePath ([System.IO.Path]::ChangeExtension($env:MEIGA_MEASURE_EXPLORER_FOLDER, '.history.txt'))
}
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
$go = [System.Threading.EventWaitHandle]::OpenExisting("$($env:MEIGA_MEASURE_EXPLORER)-go")
$e = [char]27
while ($true) {
    $lines = [System.IO.File]::ReadAllLines($env:MEIGA_MEASURE_EXPLORER_FOLDER)
    [Console]::Out.Write("$e[?25l$e]9;9;`"$($lines[0])`"$e\$e]0;$($lines[1])$e\")
    [Console]::Out.Flush()
    $null = $go.WaitOne()
}
'@
$quietProgram = Join-Path $PSHOME 'pwsh.exe'
if (-not (Test-Path -LiteralPath $quietProgram -PathType Leaf)) {
    $quietProgram = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
}
$profileName = 'Measure explorer'
$quietCommand = '"{0}" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{1}"' -f $quietProgram, $quietScript
# Without the shell integration, which would tell meiga other folders.
$config = @(
    '# Written by tools/perf/measure-explorer.ps1.'
    "default_profile = $(ConvertTo-TomlString $profileName)"
    'shell_integration = false'
    ''
    '[[profiles]]'
    "name = $(ConvertTo-TomlString $profileName)"
    "command = $(ConvertTo-TomlString $quietCommand)"
    "directory = $(ConvertTo-TomlString $madeUp)"
)
```

**O programa da tab.** O `config.toml` da medición fai do perfil por defecto unha PowerShell, a que corre o script ou, se non a atopa, Windows PowerShell, que corre `quiet.ps1`:

- Sen os perfís de PowerShell (`-NoProfile`), e non interactiva (`-NonInteractive`), así que non carga PSReadLine; se o cargase, o seu historial iría a un arquivo da medición, porque PSReadLine atopa o cartafol do usuario con Windows, e un `APPDATA` distinto non o move.
- Oculta o cursor, que así nunca pestanexa, e dille a meiga o cartafol da súa shell (OSC 9;9), onde se abre o explorador, e un título (OSC 0), que a xanela mostra cando meiga leu os dous, das dúas liñas do arquivo. Despois agarda o seu evento, para dicir outro.
- Sen a integración coa shell (`shell_integration = false`), que lle diría a meiga outros cartafoles. `ConvertTo-TomlString` escribe un texto básico de TOML, coas `\` e as `"` escapadas.

```powershell
try {
    $sessionText = if ($Away) { "each unit runs once the session has been disconnected or locked for $awaySettleSeconds s (-Away)" } else { 'the units run at once' }
    Write-Log "measure-explorer: $($selected -join ', '); $Rounds counted rounds, after one that is not, but in idle; $sessionText."
    Write-Log "  meiga: $Path"
    Write-Log "  results: $OutDir"
    $null = New-Item -ItemType Directory -Force -Path $root, (Join-Path $appData 'meiga'), $localAppData
    [IO.File]::WriteAllText($quietScript, $quietText, $utf8)
    [IO.File]::WriteAllText((Join-Path $appData 'meiga\config.toml'), ($config -join "`n") + "`n", $utf8)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    New-MadeUp $madeUp
    Write-Log "  made 5 000 entries in $madeUp in $(Format-Number $clock.Elapsed.TotalSeconds 1) s"
    $hasRepos = Test-Path -LiteralPath $Repos -PathType Container
    if (-not $hasRepos -and ('Search' -in $selected -or 'Idle' -in $selected)) {
        Write-Log "  $Repos does not exist: the search below it is left out."
    }
    …
    $plan = [Collections.Generic.List[object]]::new()
    if ('Open' -in $selected) {
        $plan.Add([pscustomobject]@{ Name = 'open'; Pastes = $false; Lists = @('open'); Body = { Invoke-OpenUnit 'open' $madeUp }; Rows = { Add-OpenRows 'open' } })
    }
    if ('Filter' -in $selected) {
        $plan.Add([pscustomobject]@{ Name = 'filter'; Pastes = $true; Lists = @('filter'); Body = { Invoke-FilterUnit 'filter' $madeUp }; Rows = { Add-FilterRows 'filter' 16 } })
    }
    if ('Search' -in $selected -and $hasRepos) {
        $plan.Add([pscustomobject]@{ Name = 'search'; Pastes = $true; Lists = @('search', 'search-keys'); Body = { Invoke-SearchUnit 'search' $Repos }; Rows = { Add-SearchRows 'search' 100 } })
    }
    if ($wslMadeUp) {
        $plan.Add([pscustomobject]@{ Name = 'wsl-open'; Pastes = $false; Lists = @('wsl-open'); Body = { Invoke-OpenUnit 'wsl-open' $wslMadeUp }; Rows = { Add-OpenRows 'wsl-open' } })
        $plan.Add([pscustomobject]@{ Name = 'wsl-filter'; Pastes = $true; Lists = @('wsl-filter'); Body = { Invoke-FilterUnit 'wsl-filter' $wslMadeUp }; Rows = { Add-FilterRows 'wsl-filter' 16 } })
        $plan.Add([pscustomobject]@{
                Name = 'wsl-search'; Pastes = $true; Lists = @('wsl-search', 'wsl-search-keys'); Body = { Invoke-SearchUnit 'wsl-search' "\\wsl.localhost\$distribution\usr" }
                Rows = { Add-SearchRows 'wsl-search' 100 -Near }
            })
    }
    if ('Idle' -in $selected) {
        $plan.Add([pscustomobject]@{ Name = 'idle'; Pastes = $false; Lists = @('idle-points', 'idle-windows'); Body = { Invoke-IdleUnit 'idle' }; Rows = { Add-IdleRows } })
    }
    foreach ($entry in $plan) {
        Invoke-Unit $entry
    }
    Show-Summary
}
```

- Antes das partes, escribe o programa da tab e o `config.toml`, fai o cartafol inventado e mira se existe `-Repos`. Con `Wsl`, atopa a distribución e fai alí o cartafol inventado, en `/var/tmp`, e non en `/tmp`, que systemd baleira cando arranca a distribución ([Tecnoloxías › As rutas de WSL noutros programas](../tecnoloxias.md#78-as-rutas-de-wsl-noutros-programas)). Sen distribución, ou sen chegar ao seu `/var/tmp`, as partes do 9P quedan fóra, e dío.
- Cada parte do plan leva o seu nome, se pega (`Pastes`), as súas listas de mostras, o que mide e as súas filas. As do 9P van despois das de Windows, e o repouso ao final.

```powershell
finally {
    $guard::Disarm()
    Stop-AllMeigas
    if (-not (Remove-Folder $root)) {
        Write-Log "Could not remove $root."
    }
    if ($wslMadeUp -and -not (Remove-Folder $wslMadeUp)) {
        & (Join-Path ([Environment]::SystemDirectory) 'wsl.exe') -d $distribution -e rm -rf -- "/var/tmp/meiga-measure-explorer-$PID" 2>$null
        if (Test-Path -LiteralPath $wslMadeUp) { Write-Log "Could not remove $wslMadeUp." }
    }
    Save-Summary
    Write-Log "Results: $OutDir"
}
if ($script:Errors -gt 0) {
    Write-Log "$($script:Errors) units could not be measured."
    exit 1
}
exit 0
```

Ao final, tamén despois dun erro: desarma `Guard`, pecha os meigas e borra o cartafol temporal e o do 9P; se non pode borrar este, téntao con `rm -rf` dentro da distribución. Despois garda o resumo. O código de saída é 1 se algunha parte non se mediu. O portapapeis xa o devolveu cada parte que pega.

A CI non executa o script: necesita unha sesión sen ninguén diante, e os números dunha máquina compartida non dirían nada. Os *benchmarks* do explorador xulgan os mesmos orzamentos na CI, dentro do proceso; e [`check-powershell.ps1`](ferramentas.md#toolscheck-powershellps1) comproba que o script pide PowerShell 7.

## `tools/perf/profile.ps1`

Desde a subfase 9.1. Grava cun perfil de WPR, o *Windows Performance Recorder*, o que fai a CPU mentres meiga corre un escenario de carga nas súas tabs, ou mentres arranca: as mostras da CPU, os cambios de contexto e os fíos listos, coas súas pilas, e os procesos, os fíos e as imaxes, que lles dan nome ([ADR 0059](../adr/0059-os-perfis.md); [Tecnoloxías › Os perfís con WPR](../tecnoloxias.md#95-os-perfís-con-wpr)). Os outros scripts deste documento din canto gasta un terminal; un perfil di en que o gasta meiga, función a función. Grava co perfil de WPR de meiga, [`meiga.wprp`](#toolsperfmeigawprp), que vai ao lado do script, e deixa a traza para [`profile-report.ps1`](#toolsperfprofile-reportps1), que a resume, ou para WPA, que a abre enteira.

Os escenarios son os da liña base da subfase 0.8, cos scripts de [`scenarios/`](escenarios.md), e o arranque ([ADR 0059](../adr/0059-os-perfis.md), decisión 3): meiga maximizado, con 5 tabs de PowerShell 7 sen os seus perfís, ou 6 co *spinner* de fondo, a primeira diante, e o escenario nelas.

| Escenario | A primeira tab | As tabs de detrás | O que grava |
|---|---|---|---|
| `idle` | Nada. | 4, que non fan nada. | `-Seconds`, despois de `-Warmup`. |
| `spinner` | O *spinner*, 10 veces por segundo ([`spinner.ps1`](escenarios.md#spinnerps1-e-spinnersh)). | 4, que non fan nada. | `-Seconds`, despois de `-Warmup`. |
| `spinner-background` | Nada. | 5, cada unha co seu *spinner*. | `-Seconds`, despois de `-Warmup`. |
| `ai-stream` | A IA que responde palabra a palabra ([`ai-stream.ps1`](escenarios.md#ai-streamps1-ai-streamsh-e-ai-streamtxt)). | 4, que non fan nada. | `-Seconds`, despois de `-Warmup`. |
| `bigfile` | Imprime unha vez `.perf\bigfile.txt` ([`bigfile.ps1`](escenarios.md#bigfileps1-e-bigfilesh)). | 4, que non fan nada. | Desde que empeza a imprimir ata 1 s despois de rematar, `-Seconds` como moito. |
| `startup` | Nada. | Ningunha. | `-Runs` arranques de meiga, cada un ata a súa xanela, e o seu peche. |

Desde unha PowerShell 7.4 ou máis nova, elevada:

```powershell
.\tools\perf\profile.ps1 ai-stream                        # 5 s de quecemento e 20 s de perfil
.\tools\perf\profile.ps1 startup -Runs 10                 # 10 arranques
.\tools\perf\profile.ps1 spinner -Seconds 60 -Runs 10     # como na CI
.\tools\perf\profile.ps1 idle -Label idle-antes           # outro nome, para comparalo despois
```

**O que necesita.** Unha PowerShell 7.4 ou máis nova, que arranca meiga maximizado, e elevada, aberta con «Executar como administrador»: WPR só grava así, porque a sesión do rexistrador do núcleo ve todos os procesos, e os *runners* de Windows de GitHub Actions corren así. Só pode haber unha gravación de cada vez: se WPR xa está a gravar, o script falla. Necesita tamén o `meiga.exe` con símbolos, que fai `cargo build --profile profiling`, e, para `bigfile`, `.perf\bigfile.txt`, que crea [`gen-bigfile.ps1`](escenarios.md#gen-bigfileps1): se falta algo, para antes de arrancar nada, e di como facelo. Co ConPTY de meiga ao lado do `meiga.exe`, coma na CI, que o copia alí con [`fetch-conpty.ps1`](ferramentas.md#toolsfetch-conptyps1), as consolas das tabs son `OpenConsole.exe`, coma no zip; sen el, meiga usa o de Windows, e son `conhost.exe`.

**O que toca.** meiga corre cun `APPDATA` e un `LOCALAPPDATA` propios, no cartafol temporal, cun `config.toml` que escribe o script: a configuración, a sesión e os scripts da integración de quen grava non se tocan. Ao rematar, tamén despois dun erro ou de Ctrl+C, para a gravación se non rematou, pecha meiga coas súas tabs e borra eses cartafoles. A traza e o seu `.json` quedan en `.perf\profiles\`, fóra de Git, coma os resultados das medicións.

Saída:

```text
meiga.exe (process …) runs ai-stream; recording in 5 s.
Recorded ai-stream in … s: …\.perf\profiles\ai-stream.etl, … bytes.
```

En `startup` só sae a segunda liña, que di tamén cantos arranques gravou (`10 starts`, con `-Runs 10`); e en `bigfile`, en canto imprimiu o arquivo (`printed in … s`). Se WPR di ao parar que a traza perdeu eventos, o script avisa con esa liña: entón o perfil queda curto.

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-Scenario` | — | `idle`, `spinner`, `spinner-background`, `ai-stream`, `bigfile` ou `startup`. É o primeiro parámetro, e o único obrigatorio. |
| `-Path` | `target\profiling\meiga.exe` | O `meiga.exe` que grava. |
| `-Seconds` | 20 | Canto dura a gravación despois do quecemento, de 1 a 600 s. En `bigfile`, o máximo; en `startup`, nada: grava os arranques. |
| `-Warmup` | 5 | Os segundos entre que empeza o escenario e a gravación, de 0 a 600. En `startup`, ningún. |
| `-Runs` | 5 | En `startup`, os arranques, de 1 a 50. |
| `-Label` | o escenario | O nome dos arquivos. Só letras, números, `_`, `.` e `-`, coma en [`measure.ps1`](#toolsperfmeasureps1). |
| `-OutDir` | `.perf\profiles\` | O cartafol dos arquivos. |
| `-DrawUnseen` | — | Arranca meiga con [`--draw-unseen`](meiga.md#cratesmeigasrcoptionsrs), que debuxa tamén coa sesión bloqueada ou desconectada, desde a 8.6. |
| `-TimeoutSeconds` | 60 | Canto agarda, de 1 a 600 s, pola xanela de meiga, polo escenario nas súas tabs e, en `startup`, polo fin de cada arranque. |

Garda en `-OutDir` dous arquivos: `<label>.etl`, a traza, e `<label>.json`, o que gravou, que le `profile-report.ps1`:

| Campo do `.json` | Que é |
|---|---|
| `scenario` e `label` | O escenario e o nome dos arquivos. |
| `meiga` | A ruta do `meiga.exe` que gravou: `profile-report.ps1` busca no seu cartafol `meiga.pdb`. |
| `pids` | Os procesos de meiga, cos que `profile-report.ps1` o atopa na traza: un, ou en `startup`, un por arranque. |
| `below` | Os procesos de debaixo de meiga, co seu PID (`pid`) e o seu nome (`name`), que o script lista ao parar a gravación, mentres meiga aínda corre: as consolas das súas tabs, os seus programas e o que lanzasen. En `startup`, nada: `profile-report.ps1` atópaos na traza. |
| `tabs` | As tabs: 5; en `spinner-background`, 6, a primeira e as cinco do *spinner*; e en `startup`, 1. |
| `warmup_s` | O quecemento, `-Warmup`; en `startup`, 0, porque grava desde o primeiro arranque. |
| `seconds` | Os segundos gravados, desde que WPR empezou a gravar ata que o script lle pediu que parase, con tres decimais. |
| `started` | Cando empezou a gravación, en UTC, no formato ISO 8601. |
| `note` | En `bigfile`, en canto imprimiu o arquivo, ou que non o imprimiu en `-Seconds`; en `startup`, cantos arranques; nos outros, nada. |
| `dropped` | A liña coa que WPR dixo que a traza perdeu eventos, ou nada. |
| `draw_unseen` | Se meiga arrancou con `--draw-unseen`. |
| `processors` e `windows` | Os procesadores lóxicos e a versión de Windows. |

Explicación por partes:

```powershell
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
if (-not $Path) {
    $Path = Join-Path $root 'target\profiling\meiga.exe'
}
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    throw "$Path does not exist. Build it with: cargo build --profile profiling"
}
…
$etl = Join-Path $OutDir "$Label.etl"
$wprp = Join-Path $PSScriptRoot 'meiga.wprp'
$wpr = Join-Path $env:SystemRoot 'System32\wpr.exe'
$bigfile = Join-Path $root '.perf\bigfile.txt'
if ($Scenario -eq 'bigfile' -and -not (Test-Path -LiteralPath $bigfile -PathType Leaf)) {
    throw "$bigfile does not exist. Create it with: pwsh -File $(Join-Path $PSScriptRoot 'gen-bigfile.ps1')"
}
$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'WPR records only from an elevated PowerShell: run this one as administrator.'
}
# Since .NET 8, ProcessStartInfo passes the window style to a process that it
# starts without the shell, as run-scenario.ps1 says.
if ([Environment]::Version.Major -lt 8) {
    throw 'profile.ps1 needs PowerShell 7.4 or later, which runs on .NET 8, to start meiga maximized.'
}
```

- O script empeza coma [`measure.ps1`](#toolsperfmeasureps1): a axuda, os parámetros, coa súa validación, e a comprobación da versión de PowerShell. Os valores por defecto van despois dela, e as rutas resólvense contra o cartafol actual de PowerShell; `-OutDir` créase se non existe.
- **O `meiga.exe` con símbolos**, por defecto o do perfil `profiling` de Cargo: o de *release*, coa mesma optimización, e cos nomes das funcións e os números de liña nun `meiga.pdb` ao seu lado (`debug = "limited"`; ver [Código › configuración do workspace](workspace.md#cargotoml-raíz)). Ao contrario ca [`measure-explorer.ps1`](#toolsperfmeasure-explorerps1), non o compila: di como.
- **`wpr.exe`**, o de `System32`, que trae Windows desde Windows 10, pola súa ruta enteira; e o perfil, `meiga.wprp`, ao lado do script.
- **O arquivo de `bigfile`**: ao contrario ca [`run-scenario.ps1`](escenarios.md#run-scenariops1), non o crea: di como.
- **A elevación.** `IsInRole` mira se o *token* do proceso ten o grupo dos administradores. Co control de contas de usuario (UAC), os programas dun administrador corren cun *token* filtrado, no que ese grupo non conta, salvo os que abre con «Executar como administrador». O script mírao antes de arrancar nada, e sen elevación para coa mensaxe que di que facer.
- **.NET 8**, coma di o comentario: sen o Explorador, `ProcessStartInfo` só lle pasa o estilo da xanela, maximizada, ao proceso que arranca desde .NET 8, o de PowerShell 7.4, coma en `run-scenario.ps1 -Maximized` ([Código › escenarios › Con `-Start`](escenarios.md#con--start)). Cunha PowerShell 7 máis vella, o script para tamén antes de arrancar nada, e di que versión precisa.

```powershell
# The programs of the tabs: the PowerShell 7 that runs this script, without
# its profile, doing nothing or running a scenario.
$pwsh = (Get-Process -Id $PID).Path
$scenarios = Join-Path $PSScriptRoot 'scenarios'
function Get-Program([string]$Script) {
    $program = @($pwsh, '-NoLogo', '-NoProfile')
    if ($Script) {
        $program += '-File', (Join-Path $scenarios $Script)
    }
    , $program
}
# What the first tab runs; the default profile, what the tabs of the group
# run; and how many tabs the group has.
$first, $default, $group = switch ($Scenario) {
    'idle' { (Get-Program), (Get-Program), 4 }
    'spinner' { (Get-Program 'spinner.ps1'), (Get-Program), 4 }
    'spinner-background' { (Get-Program), (Get-Program 'spinner.ps1'), 5 }
    'ai-stream' { (Get-Program 'ai-stream.ps1'), (Get-Program), 4 }
    'bigfile' { (Get-Program 'bigfile.ps1'), (Get-Program), 4 }
    'startup' { (Get-Program), (Get-Program), 0 }
}
# How many copies of a scenario say that they started.
$expected = switch ($Scenario) {
    'spinner-background' { 5 }
    { $_ -in 'spinner', 'ai-stream', 'bigfile' } { 1 }
    default { 0 }
}
```

- **O programa das tabs**, coma di o comentario: a PowerShell 7 que corre o script, pola ruta do seu proceso (`$PID`), e non a que atope meiga; sen os perfís de quen grava (`-NoProfile`) nin a mensaxe do seu arranque (`-NoLogo`). Sen `-File`, a tab agarda no seu *prompt*, sen facer nada, coa integración de meiga, coma unha tab de verdade: meiga cárgaa nas PowerShell sen máis argumentos ca `-NoLogo` e `-NoProfile` ([ADR 0033](../adr/0033-a-integracion-de-powershell.md)). Cun escenario, `-File` corre o seu script, sen a integración.
- `, $program`: a coma devolve a lista coma un só obxecto, sen que PowerShell a desfaga nos seus elementos.
- **O que corre cada tab**: a primeira, `$first`, vai na liña de comandos de meiga; as do grupo, que son `$group`, corren o perfil por defecto, `$default`. En `spinner-background`, a primeira non fai nada, e as cinco do grupo, detrás dela, corren o *spinner*; en `startup`, só hai unha tab.
- **`$expected`**, coma di o comentario: as copias do escenario que teñen que dicir que empezaron, cos seus arquivos `started-…` ([Código › escenarios › Como se coordinan](escenarios.md#como-se-coordinan)): as cinco do *spinner* de fondo, a da primeira tab, ou ningunha, en `idle` e en `startup`.

```powershell
$work = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID"
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$run = Join-Path $work 'run'
$null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga'), $localappdata, $run
$null = New-Item -ItemType File -Path (Join-Path $run 'controller')
# The default profile, with the command line that ProcessStartInfo would
# give, and without saving the session. A basic string of TOML, with its
# escapes: a literal one cannot hold an apostrophe of a path, and meiga
# ignores a config.toml that is not valid.
$line = ($default | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }) -join ' '
$toml = $line.Replace('\', '\\').Replace('"', '\"')
[IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), @"
session = false
default_profile = "Profile"

[[profiles]]
name = "Profile"
command = "$toml"
"@, [Text.UTF8Encoding]::new($false))
```

- **Un cartafol propio**, no cartafol temporal, co número do proceso (`$PID`): o `APPDATA` e o `LOCALAPPDATA` de meiga, coma en [`measure-startup.ps1`](#toolsperfmeasure-startupps1), e o dos escenarios, que meiga lles pasa ás súas tabs, en vez de `.perf\run\`. O cartafol `meiga` do `APPDATA` créase co seu pai, para o `config.toml`.
- **`controller`**: con el, os escenarios din que empezaron, e rematan cando aparece `stop` ([Código › escenarios › Como se coordinan](escenarios.md#como-se-coordinan)).
- **O `config.toml`**: ao contrario ca `measure-startup.ps1`, que arranca meiga sen ningún, este fai un perfil, `Profile`, o perfil por defecto (`default_profile`), cuxa liña de comandos (`command`) é o programa das tabs do grupo: as tabs que abre `--group` corren o perfil por defecto ([Código › meiga › Os grupos da liña de comandos](meiga.md#os-grupos-da-liña-de-comandos-open_groups)). E `session = false`: meiga nin restaura nin garda a súa sesión, así que cada arranque de `startup` empeza coma o primeiro ([Código › meiga-core › `config.rs`](meiga-core.md#cratesmeiga-coresrcconfigrs)).
- **`$line`**, coma di o comentario: os argumentos xuntos, coas comiñas dobres arredor dos que teñen espazos, coma a ruta de `pwsh.exe` en `C:\Program Files\PowerShell\7`, coma os xuntaría `ProcessStartInfo`.
- **`$toml`**, coma di tamén: a liña nun texto básico de TOML, entre comiñas dobres, cos seus escapes: cada barra invertida, dobrada (`\\`), e cada comiña dobre, cunha barra diante (`\"`); primeiro as barras, para non dobrar as que levan diante as comiñas. Un texto literal, entre comiñas simples, levaría as rutas tal cal, pero non podería levar o apóstrofo dunha ruta, coma o dun nome de usuario; e meiga ignoraría un `config.toml` que non fose válido, e seguiría cos seus valores por defecto, sen o perfil nin `session = false`. O arquivo vai en UTF-8 sen BOM.

```powershell
function Start-Meiga {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WindowStyle = [Diagnostics.ProcessWindowStyle]::Maximized
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $info.Environment['MEIGA_PERF_RUN'] = $run
    if ($DrawUnseen) {
        $info.ArgumentList.Add('--draw-unseen')
    }
    if ($group -gt 0) {
        foreach ($argument in '--group', 'profile', 'blue', "$group") {
            $info.ArgumentList.Add($argument)
        }
    }
    $info.ArgumentList.Add('--')
    foreach ($argument in $first) {
        $info.ArgumentList.Add($argument)
    }
    $process = [Diagnostics.Process]::Start($info)
    $opened = $false
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while ($true) {
            $process.Refresh()
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) { break }
            if ($process.HasExited) { throw "meiga.exe ended with exit code $($process.ExitCode) before it opened its window." }
            if ([DateTime]::UtcNow -gt $deadline) { throw "meiga.exe did not open its window within $TimeoutSeconds s." }
            Start-Sleep -Milliseconds 20
        }
        $opened = $true
    }
    finally {
        # Without its window, nothing else would end it. In finally, and not
        # in catch, which Ctrl+C skips.
        if (-not $opened) {
            Stop-Meiga $process
            $process.Dispose()
        }
    }
    $process
}
```

- **Maximizado**, coma se mediu cada terminal na liña base, e coma `run-scenario.ps1 -Maximized`: sen o Explorador (`UseShellExecute = $false`), `WindowStyle` só chega a meiga desde .NET 8, que o script pide ao principio.
- **O contorno**: o `APPDATA` e o `LOCALAPPDATA` propios, e `MEIGA_PERF_RUN`, o cartafol dos escenarios, que herdan os programas das súas tabs: alí atopan `controller`.
- **A liña de comandos**: `--draw-unseen`, con `-DrawUnseen`; `--group profile blue <N>`, as tabs de detrás, despois da primeira, nun grupo azul chamado `profile` ([`options.rs`](meiga.md#cratesmeigasrcoptionsrs)); e `--`, que remata as opcións de meiga: o que vai despois, o programa da primeira tab e os seus argumentos, coma `-NoLogo`, é para ese programa. `ArgumentList` ponlle a cada argumento as comiñas que precise, coma en `run-scenario.ps1`.
- **A xanela**: agarda a que meiga teña a súa xanela principal, a que atopa .NET (`MainWindowHandle`), e mírao cada 20 ms, despois de `Refresh`, que le outra vez o proceso, ata `-TimeoutSeconds`; e para se meiga remata antes. Ao contrario ca `measure-startup.ps1`, que agarda con `WaitForInputIdle` a que estea pintada, eiquí só fai falta saber que xa está.
- **Sen xanela**, coma di o comentario do `finally`: se meiga remata antes de abrila, ou non a abre a tempo, ou se Ctrl+C para o script mentres agarda, `Stop-Meiga` remátao coa súa árbore, se aínda corre, e o erro segue o seu camiño. `$opened` só é certo cando apareceu a xanela. Vai nun `finally`, e non nun `catch`: cando Ctrl+C para o script, PowerShell non corre os `catch`, só os `finally`. Ninguén máis o remataría: `Start-Meiga` aínda non o devolveu, así que o `finally` do script non o coñece.

```powershell
# Ends meiga with the programs of its tabs and their consoles: with several
# tabs, its window would ask before it closes.
function Stop-Meiga($Process) {
    if ($Process -and -not $Process.HasExited) {
        try { $Process.Kill($true) } catch { Write-Host "Could not end meiga.exe: $($_.Exception.Message)" }
        $null = $Process.WaitForExit(10000)
    }
}

function Invoke-Wpr([string[]]$Arguments) {
    $output = & $wpr @Arguments 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw "wpr $($Arguments -join ' ') ended with exit code ${LASTEXITCODE}: $(($output | Out-String).Trim())"
    }
    # WPR says it when the trace lost events: then the profile falls short.
    foreach ($line in $output) {
        if ("$line" -match '(?i)dropped \d+ events') {
            Write-Warning ("$line".Trim())
            $script:dropped = "$line".Trim()
        }
    }
}
```

- **`Stop-Meiga`** remata con `Kill($true)` a árbore enteira do proceso: meiga, as consolas das súas tabs e os seus programas. Coma di o comentario, pechar a xanela non abondaría: con varias tabs, preguntaría antes. Despois agarda ata 10 s a que remate.
- **`Invoke-Wpr`** corre `wpr.exe` cos seus argumentos, e garda tamén os seus erros (`2>&1`): se remata con outro código ca 0, coma cando xa hai outra gravación, o script para co que dixo.
- **Os eventos perdidos**, coma di o comentario: se os búferes non dan abasto, a sesión perde eventos, e WPR dío ao parar, nunha liña con `dropped … events`. O script avisa con ela (`Write-Warning`) e gárdaa en `$dropped`, para o `.json`; `$script:`, porque a asigna dentro dunha función.

```powershell
# The processes below meiga, while it runs: the consoles of its tabs, their
# programs and what they started. Each one has to have started after its
# parent, as Kill(entireProcessTree) checks: a process keeps the PID of its
# parent after the parent ends, and another process can take that PID.
function Get-Below([int]$Root) {
    $all = @(Get-CimInstance -ClassName Win32_Process -Property ProcessId, ParentProcessId, CreationDate, Name)
    $created = @{}
    foreach ($process in $all) {
        $created[[int]$process.ProcessId] = $process.CreationDate
    }
    $known = [Collections.Generic.HashSet[int]]::new()
    $null = $known.Add($Root)
    $below = [Collections.Generic.List[object]]::new()
    do {
        $more = @($all | Where-Object {
                $known.Contains([int]$_.ParentProcessId) -and -not $known.Contains([int]$_.ProcessId) -and
                $_.CreationDate -ge $created[[int]$_.ParentProcessId]
            })
        foreach ($process in $more) {
            $null = $known.Add([int]$process.ProcessId)
            $below.Add([ordered]@{ pid = [int]$process.ProcessId; name = $process.Name })
        }
    } while ($more.Count -gt 0)
    , $below.ToArray()
}
```

- **`Get-Below`**, coma di o comentario: os procesos de debaixo de meiga, para o campo `below` do `.json`, cos que [`profile-report.ps1`](#toolsperfprofile-reportps1) os conta á parte. Le dunha vez todos os procesos con CIM (`Win32_Process`), co PID de cada un, o do seu pai e cando se creou; e despois colle os fillos de meiga, os fillos deses, e así ata que non aparece ningún novo.
- **Cada un, creado despois do seu pai**, coma comproba .NET en `Kill(entireProcessTree)`: un proceso garda o PID do seu pai despois de que o pai remate, e Windows pode darlle ese PID a outro, quizais un de meiga; sen a comprobación, un proceso vello, coma `winlogon.exe`, cuxo pai rematou hai tempo, e o que colgase del, entrarían na lista. Nun *runner*, `winlogon.exe` e `csrss.exe` teñen un pai que xa rematou, cun PID do mesmo rango cós das consolas de meiga.
- Devolve a lista coma un só obxecto (`, `), tamén baleira ou cun elemento, para que PowerShell non a desfaga.

```powershell
try {
    if ($Scenario -ne 'startup') {
        $meiga = Start-Meiga
        $pids.Add($meiga.Id)
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while (@(Get-ChildItem -LiteralPath $run -Filter 'started-*').Count -lt $expected) {
            if ($meiga.HasExited) { throw "meiga.exe ended with exit code $($meiga.ExitCode) before the scenario started." }
            if ([DateTime]::UtcNow -gt $deadline) { throw "The scenario did not start in its $expected tab(s) within $TimeoutSeconds s." }
            Start-Sleep -Milliseconds 100
        }
        Write-Host "meiga.exe (process $($meiga.Id)) runs $Scenario; recording in $Warmup s."
        Start-Sleep -Seconds $Warmup
    }

    Invoke-Wpr '-start', "$wprp!meiga", '-filemode'
    $recording = $true
    $started = Get-Date
```

- Salvo en `startup`: arranca meiga, agarda a que as copias do escenario digan que empezaron, e despois o quecemento, coma en `run-scenario.ps1`: o arranque de meiga, o das súas tabs e o do escenario quedan fóra da gravación.
- **`wpr -start <meiga.wprp>!meiga -filemode`**: o perfil `meiga` do arquivo `meiga.wprp`, a un arquivo: WPR leva os eventos a el mentres grava. Sen `-filemode`, gardaríaos na memoria, nun búfer circular que só conserva os últimos.

```powershell
    switch ($Scenario) {
        'bigfile' {
            # The scenario prints the file once go-1 appears, and writes how
            # long it took into finished-1, 1 s after it.
            $null = New-Item -ItemType File -Path (Join-Path $run 'go-1')
            $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
            $finished = Join-Path $run 'finished-1'
            while (-not (Test-Path -LiteralPath $finished) -and [DateTime]::UtcNow -lt $deadline) {
                Start-Sleep -Milliseconds 100
            }
            $note = if (Test-Path -LiteralPath $finished) {
                "printed in $((Get-Content -LiteralPath $finished -Raw).Trim()) s"
            } else {
                "not printed within $Seconds s"
            }
        }
        'startup' {
            for ($i = 1; $i -le $Runs; $i++) {
                # In $current, so that the finally below also ends it.
                $current = Start-Meiga
                $pids.Add($current.Id)
                # Its first frame, a moment after the window.
                Start-Sleep -Milliseconds 500
                $null = $current.CloseMainWindow()
                if (-not $current.WaitForExit($TimeoutSeconds * 1000)) {
                    throw "meiga.exe was still running $TimeoutSeconds s after its window closed, in the start $i."
                }
                $current.Dispose()
                $current = $null
            }
            $note = "$Runs starts"
        }
        default {
            Start-Sleep -Seconds $Seconds
        }
    }
    $stopped = Get-Date
    Invoke-Wpr '-stop', $etl
    $recording = $false
    if ($meiga) {
        $below = Get-Below $meiga.Id
    }
}
```

- **`bigfile`**, coma di o comentario, e coma `run-scenario.ps1` cos arquivos de `measure.ps1` (`-StartedFile go-1 -StopFile finished-1`; ver [Código › escenarios › `bigfile.ps1`](escenarios.md#bigfileps1-e-bigfilesh)): o escenario imprime o arquivo en canto aparece `go-1`, e 1 s despois escribe en `finished-1` os segundos que levou, que o script mira cada 0,1 s. A gravación leva a impresión e ese segundo, e `-Seconds` como moito; a nota di en canto imprimiu o arquivo, ou que non o imprimiu.
- **`startup`**: `-Runs` veces, un meiga cunha tab, sen grupo, ata a súa xanela, e medio segundo máis, coma di o comentario, para o seu primeiro fotograma; despois péchao coma o seu botón (`CloseMainWindow`), e unha tab sen ningunha orde en marcha non pregunta. Se non remata en `-TimeoutSeconds`, o script para, e o `finally` remátao. Cada meiga vai en `$current`, coma di o outro comentario, ata que remata: así o `finally` remata tamén o que estea aberto cando chega un erro ou Ctrl+C. A gravación leva os arranques, cada un desde que se crea o seu proceso ata que remata, e o tempo entre eles.
- **Os outros escenarios**: dorme `-Seconds`, mentres o escenario corre nas tabs.
- **`wpr -stop`** para a gravación e escribe a traza en `<label>.etl`. `$stopped` vai antes: os segundos do `.json` non inclúen o que tarda WPR en parar.
- **Os procesos de debaixo de meiga**, con `Get-Below`, despois de parar a gravación, para que a consulta non conte nela, e mentres meiga e as súas tabs aínda corren. En `startup`, non: cada meiga xa rematou, e `profile-report.ps1` atopa os seus procesos na traza, que ten cando empezou cada un.

```powershell
finally {
    if ($recording) {
        & $wpr -cancel 2>&1 | Out-Null
    }
    $null = New-Item -ItemType File -Force -Path (Join-Path $run 'stop')
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    while (@(Get-ChildItem -LiteralPath $run -Filter 'started-*').Count -gt 0 -and [DateTime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 250
    }
    foreach ($process in $meiga, $current) {
        Stop-Meiga $process
        if ($process) { $process.Dispose() }
    }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
```

- Tamén despois dun erro ou de Ctrl+C. Se WPR aínda grava, `wpr -cancel` para a gravación sen escribir nada: se non, a sesión do rexistrador do núcleo seguiría gravando despois do script, e a seguinte gravación fallaría.
- `stop` remata os escenarios, que o miran como moito unha vez por segundo, e o script agarda ata 5 s a que borren os seus `started-…`. Despois remata meiga coas súas tabs, o dos escenarios ou o arranque que estea aberto, e borra o cartafol propio, co `APPDATA`, o `LOCALAPPDATA` e o cartafol dos escenarios.

```powershell
$record = [ordered]@{
    scenario = $Scenario
    label = $Label
    meiga = $Path
    pids = @($pids)
    # Without it, as in startup, profile-report.ps1 finds them in the trace.
    below = $below
    tabs = 1 + $group
    # The start-ups record from the first one, without a warm-up.
    warmup_s = if ($Scenario -eq 'startup') { 0 } else { $Warmup }
    seconds = [Math]::Round(($stopped - $started).TotalSeconds, 3)
    started = $started.ToUniversalTime().ToString('o')
    note = $note
    dropped = $dropped
    draw_unseen = [bool]$DrawUnseen
    processors = [Environment]::ProcessorCount
    windows = [Environment]::OSVersion.Version.ToString()
}
$json = Join-Path $OutDir "$Label.json"
[IO.File]::WriteAllText($json, ($record | ConvertTo-Json -Depth 4), [Text.UTF8Encoding]::new($false))
```

O `.json`, cos campos da táboa de enriba, na súa orde (`[ordered]`), en UTF-8 sen BOM; `below`, coma di o primeiro comentario, sen nada en `startup`; e o quecemento, coma di o outro, 0 s en `startup`, que é o que di despois a cabeceira do informe. `-Depth 4`, para que `ConvertTo-Json` escriba enteiros os procesos de `below`, que van un nivel máis dentro ca os outros campos. Só se escribe se a gravación rematou: un erro para o script antes, despois do `finally`. A última liña da consola di a traza e o seu tamaño.

A CI córreo no job [`profiles`](github.md#job-profiles), só cando se lanza a man, cos seis escenarios, con `-Seconds 60 -Runs 10`: 60 s de cada un, coma cada medición da liña base, e 10 arranques. Na sonda da subfase, nun *runner* con 4 procesadores lóxicos, gravar os seis levou 4 min 54 s, e as trazas mediron de 24 a 114 MB, sen ningún evento perdido. E [`check-powershell.ps1`](ferramentas.md#toolscheck-powershellps1) comproba que o script pide PowerShell 7, co escenario que esixe, `idle`.

## `tools/perf/profile-report.ps1`

Desde a subfase 9.1. Resume as trazas que gravou [`profile.ps1`](#toolsperfprofileps1) con xperf, do *Windows Performance Toolkit*, sen elevación e sen meiga ([ADR 0059](../adr/0059-os-perfis.md), decisión 4): para cada `.etl`, co `.json` que deixou `profile.ps1` ao seu lado, escribe tamén ao seu lado `<label>-report.md`, o informe, e `<label>-functions.csv`, as funcións. Nomea as funcións de meiga co seu `meiga.pdb`, o do `meiga.exe` que di o `.json`, e as de Windows cos símbolos de Microsoft, que descarga do seu servidor de símbolos e garda en `.perf\symbols\`: uns 1 GB a primeira vez; despois xa os ten ([Tecnoloxías › Os perfís con WPR](../tecnoloxias.md#95-os-perfís-con-wpr)).

```powershell
.\tools\perf\profile-report.ps1                                        # todas as trazas de .perf\profiles
.\tools\perf\profile-report.ps1 .perf\profiles\ai-stream.etl -Top 40   # unha, con 40 filas en cada táboa
```

O *Windows Performance Toolkit* é unha parte do Windows SDK, que se escolle ao instalalo, e pon `xperf.exe` en `C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\`, onde o busca o script: sen el, para, e di que o instale. Os *runners* de Windows de GitHub tráeno. As trazas do artefacto da CI levan no seu `.json` a ruta do `meiga.exe` no *runner*: para elas, `-Pdb` di onde quedou o `meiga.pdb` do artefacto.

Saída, dúas liñas por traza:

```text
Reading ai-stream.etl...
ai-stream            meiga        … ms,     … % in kernel mode; …\.perf\profiles\ai-stream-report.md
```

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-Path` | `.perf\profiles\` | Unha traza, ou un cartafol, do que resume todas as trazas, pola orde do nome. É o primeiro parámetro. |
| `-Pdb` | o cartafol do `meiga.exe` de cada traza | O cartafol de `meiga.pdb`. Sen `-Pdb` nin `.json`, `target\profiling\`. |
| `-Symbols` | `.perf\symbols\` | O cartafol dos símbolos de Microsoft. |
| `-Top` | 25 | As filas de cada táboa, de 5 a 500. |

O informe, en inglés, coma a saída dos scripts, cos números coma `…`:

```text
# Profile: ai-stream

Scenario `ai-stream`, 5 tab(s), … s recorded after 5 s of warm-up; … logical processors, Windows ….
Trace: ai-stream.etl, … bytes.

## The CPU of the processes

| Process | ms | % of one core |
|---|---:|---:|
| meiga.exe | … | … |
| OpenConsole.exe, below meiga | … | … |
| pwsh.exe, below meiga | … | … |
| dwm.exe | … | … |
| The whole machine | … | … |

## meiga: user mode and kernel mode

meiga.exe: … ms, … in user mode and … in kernel mode (… %), of which … ms are the stack walks and the rest of ETW, which only the recording costs.

| Module | ms | % |
|---|---:|---:|
| … | … | … |

## The functions that ran (exclusive)
…
## The functions of meiga on the stack (inclusive)
…
## The system calls that cost CPU (inclusive)
…
```

| Parte | Que di |
|---|---|
| A cabeceira | Do `.json`: o escenario, as tabs, os segundos gravados e o quecemento, a nota de `profile.ps1`, os procesadores e a versión de Windows. E a traza, co seu tamaño, e se perdeu eventos: entón os números quedan curtos. Se o `.json` non lista os procesos de debaixo de meiga e meiga xa corría antes de gravar, unha liña dío: entón faltan os que xa corrían; e outra, se un PID de meiga foi tamén outro proceso na traza: as súas pilas quedan fóra das táboas inclusivas. |
| *The CPU of the processes* | A CPU durante a gravación, en milisegundos e en % dun núcleo: de `meiga.exe`, o do `.json`; dos procesos de debaixo del, os que listou `profile.ps1` ou, sen a lista, os da traza que empezaron mentres corría o seu pai, as consolas das súas tabs, `OpenConsole.exe` co ConPTY de meiga, ou `conhost.exe` co de Windows, e os seus programas, coma `pwsh.exe`, xuntos polo nome (`<nome>, below meiga`), o que máis gastou primeiro; do DWM, `dwm.exe`; e da máquina enteira, sen o tempo libre dos procesadores. |
| *meiga: user mode and kernel mode* | Os milisegundos de meiga, en modo usuario e en modo núcleo, e deles, os de ETW; e os seus módulos, cos seus milisegundos e a súa parte. |
| *The functions that ran (exclusive)* | As funcións, de calquera módulo, que corrían nas mostras de meiga, coa súa parte: o tempo exclusivo. |
| *The functions of meiga on the stack (inclusive)* | As funcións de `meiga.exe` nas pilas das súas mostras, coas mostras nas que están e a súa parte: o tempo inclusivo, o delas e o das que chaman. |
| *The system calls that cost CPU (inclusive)* | As entradas no núcleo, as funcións `Nt…` e `Zw…` de `ntdll.dll` e `win32u.dll`, nas pilas das mostras de meiga: o que custa cada chamada ao sistema. |

O CSV ten unha fila por función, de calquera módulo, das mostras de meiga, a que corría ou unha da súa pila, coa de máis tempo exclusivo primeiro:

| Columna | Que é |
|---|---|
| `module` | O módulo, coma `meiga.exe` ou `ntoskrnl.exe`. |
| `function` | A función, `módulo!función`. |
| `exclusive_ms` | Os milisegundos nos que corría, co punto decimal. |
| `inclusive_samples` | As mostras nas que estaba na pila. |

**Os límites.** O que hai que ter en conta ao ler os números:

- **Sen o `.json`**, meiga son todos os `meiga.exe` da traza, tamén os que non arrancou `profile.ps1`; e, sen os segundos gravados, as porcentaxes dun núcleo son 0.
- **Os procesos de debaixo de meiga** saen polo seu nome e o seu PID: se, durante a gravación, un remata e outro co mesmo nome colle o seu PID, cóntanse xuntos. Sen a lista do `.json`, só os que empezaron mentres se gravaba.
- **As pilas van por PID:** un PID de meiga que foi tamén outro proceso na traza queda fóra das táboas inclusivas, e o informe dío.
- **O DWM**, `dwm.exe`, compón todas as xanelas da máquina, non só a de meiga.
- **Unha mostra, un milisegundo.** As mostras van a 1 kHz, así que o tempo dunha función con poucas é aproximado; e as porcentaxes inclusivas cóntanas coma milisegundos de meiga.
- **O que custa gravar.** A parte de meiga en modo núcleo inclúe a de ETW, que o informe di, pero non resta.

Explicación por partes:

```powershell
$xperf = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Windows Performance Toolkit\xperf.exe'
if (-not (Test-Path -LiteralPath $xperf -PathType Leaf)) {
    throw "xperf.exe is not in $(Split-Path $xperf). Install the Windows Performance Toolkit, a feature of the Windows SDK."
}
$traces = @(if (Test-Path -LiteralPath $Path -PathType Container) {
        Get-ChildItem -LiteralPath $Path -Filter '*.etl' | Sort-Object Name
    } else {
        Get-Item -LiteralPath $Path
    })
if ($traces.Count -eq 0) {
    throw "There is no trace in $Path. Record one with profile.ps1."
}
```

- O script empeza coma [`profile.ps1`](#toolsperfprofileps1), e resolve `-Path` e `-Symbols` contra o cartafol actual de PowerShell; `-Symbols` créase se non existe.
- **xperf**, onde o pon o Windows SDK; sen el, o script para antes de ler nada.
- **As trazas**: as `.etl` dun cartafol, pola orde do nome, ou a que se lle dea; sen ningunha, para, e di que se grave unha con `profile.ps1`.

```powershell
# The kernel and its drivers: their samples are CPU in kernel mode.
$kernel = '(?i)^(ntoskrnl\.exe|ntkrnlmp\.exe|hal\.dll|cdd\.dll|.+\.sys)$'
# What ETW runs to record the stack of each event, which the profile would
# not have without it: the stack walks, and the rest of ETW in the kernel.
$etw = '(?i)^(ntoskrnl|ntkrnlmp)\.exe!(Rtlp?(Walk|xVirtualUnwind|VirtualUnwind|UnwindPrologue|LookupFunctionEntryForStackWalks|xLookupFunctionTable|LookupUserFunctionTableInverted|LookupFunctionTable|CaptureStackBackTrace)\w*|Etwp\w*|EtwTrace\w*)$'
# The stubs that enter the kernel, in ntdll.dll and win32u.dll.
$syscall = '(?i)^(ntdll|win32u)\.dll!(Nt|Zw)\w+$'
```

- **`$kernel`**, coma di o comentario: os módulos do modo núcleo, o núcleo (`ntoskrnl.exe`, ou `ntkrnlmp.exe`), a HAL (`hal.dll`), o controlador de pantalla canónico (`cdd.dll`) e os controladores (`.sys`), entre eles `win32kfull.sys`, a parte das xanelas e de GDI no núcleo. As mostras de meiga neles son a súa CPU en modo núcleo.
- **`$etw`**, coma di o comentario: o que corre ETW para gravar a pila de cada evento, que o perfil non tería sen el: as funcións do núcleo que percorren as pilas, coma `RtlWalkFrameChain`, `RtlpLookupFunctionEntryForStackWalks` ou `RtlpUnwindPrologue`, e as do propio ETW, `Etwp…` e `EtwTrace…`, coma `EtwpExpandedStackWalk`. Ese tempo só existe mentres se grava, e o informe dío á parte ([ADR 0059](../adr/0059-os-perfis.md), decisión 7).
- **`$syscall`**: as funcións de `ntdll.dll` e `win32u.dll` que entran no núcleo, `Nt…` e `Zw…`, unha por chamada ao sistema; as de `win32u.dll` son as das xanelas e de GDI. As mostras nas que están na pila son o que custa cada chamada.

```powershell
# The weight of some rows, 0 without any: Measure-Object gives nothing then.
function Get-Weight($Rows) {
    [long]$sum = 0
    foreach ($row in $Rows) { $sum += $row.Weight }
    $sum
}
```

**`Get-Weight`**, coma di o comentario, suma os pesos das filas, e dá 0 sen ningunha. `Measure-Object` non dá nada sen filas, e ler o seu `.Sum` é entón un erro, co `Set-StrictMode`: unha traza sen `conhost.exe` parou así o informe nun *runner*, e desde o segundo *commit* da subfase (`8c65476`) o script suma el mesmo.

```powershell
# Runs xperf; with -tle again if the trace lost events, and says so.
function Invoke-Xperf([string]$Trace, [string]$Out, [string[]]$Action) {
    $output = & $xperf -i $Trace -symbols -o $Out @Action 2>&1 | Out-String
    if ($LASTEXITCODE -eq 0) { return $false }
    if ($output -notmatch '(?i)lost') {
        throw "xperf ended with exit code ${LASTEXITCODE}: $($output.Trim())"
    }
    $output = & $xperf -i $Trace -tle -tti -symbols -o $Out @Action 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) {
        throw "xperf ended with exit code ${LASTEXITCODE}: $($output.Trim())"
    }
    $true
}
```

- **xperf**: `-i`, a traza; `-symbols`, que nomee as funcións cos símbolos de `_NT_SYMBOL_PATH`; `-o`, o arquivo da saída; e despois, a acción.
- **Os eventos perdidos**, coma di o comentario: xperf non le unha traza que perdeu eventos, e dío ao fallar. Entón o script corre outra vez a mesma acción con `-tle`, que a le igual, e `-tti`, que a le tamén con tempos que van cara atrás, e devolve `$true`: o informe di que os números quedan curtos. Calquera outro fallo para o script co que dixo xperf.

```powershell
    $label = [IO.Path]::GetFileNameWithoutExtension($trace.Name)
    $folder = $trace.DirectoryName
    $jsonPath = Join-Path $folder "$label.json"
    $info = if (Test-Path -LiteralPath $jsonPath) { Get-Content -LiteralPath $jsonPath -Raw | ConvertFrom-Json } else { $null }
    $pdbFolder = if ($Pdb) { $Pdb } elseif ($info) { Split-Path -Parent $info.meiga } else { Join-Path $root 'target\profiling' }
    $env:_NT_SYMBOL_PATH = "$pdbFolder;srv*$Symbols*https://msdl.microsoft.com/download/symbols"
    Write-Host "Reading $($trace.Name)..."

    # The samples of each process and function, exclusive: the function that
    # ran. Weight is in microseconds.
    $detail = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID-detail.txt"
    $lost = Invoke-Xperf $trace.FullName $detail @('-target', 'machine', '-a', 'profile', '-detail')
    $rows = foreach ($text in [IO.File]::ReadLines($detail)) {
        if ($text -match '^\s*(.+?) \(\s*(\d+)\),\s*(\d+),\s*[\d.]+,\s*(.+?)\s*$') {
            $function = $Matches[4].Trim('"').Replace('"!"', '!')
            [pscustomobject]@{
                Process = $Matches[1].Trim()
                Pid = [int]$Matches[2]
                Weight = [long]$Matches[3]
                Function = $function
                Module = ($function -split '!', 2)[0]
            }
        }
    }
    Remove-Item -LiteralPath $detail -ErrorAction SilentlyContinue
```

- **O `.json`** da traza, se está: del saen a cabeceira do informe, os segundos, os PID de meiga e o cartafol de `meiga.pdb`.
- **Os símbolos**: `_NT_SYMBOL_PATH` di onde buscan os símbolos xperf e os depuradores de Windows: primeiro no cartafol de `meiga.pdb`, e despois `srv*<caché>*<servidor>`, o servidor de símbolos de Microsoft, cunha caché, `-Symbols`, que garda os `.pdb` de Windows que descarga, para non descargalos outra vez. A variábel queda despois na sesión de PowerShell que corre o script.
- **As mostras exclusivas**, coma di o comentario: `xperf -a profile -detail`, cos símbolos, dá as mostras de cada proceso e función, e `-target machine`, na forma para programas, unha por liña: o proceso e o seu PID, o peso en microsegundos, outro número, que o script non usa, e a función, `módulo!función`. A expresión regular colle cada liña, sen as comiñas coas que xperf rodea o módulo e a función. O arquivo vai ao cartafol temporal, e bórrase despois de lelo.

```powershell
    $busy = @($rows | Where-Object Process -ne 'Idle')
    $all = Get-Weight $busy
    $seconds = if ($info) { [double]$info.seconds } else { 0 }

    # The processes of the trace, each one with its parent, and when it
    # started and ended, in µs from the start of the trace: MIN and MAX if it
    # ran before and after the recording. The trace has the whole machine,
    # also other meiga.exe, consoles and PowerShells, as the one that runs
    # profile.ps1; and Windows reuses the PIDs.
    $tree = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID-processes.txt"
    $null = Invoke-Xperf $trace.FullName $tree @('-a', 'process')
    $processes = @(foreach ($text in [IO.File]::ReadLines($tree)) {
            if ($text -match '^\s*(\d+|MIN),\s*(\d+|MAX),\s*Process,\s*\S+,\s*(.+?) \(\s*(\d+)\),\s*(\d+),') {
                [pscustomobject]@{
                    Start = if ($Matches[1] -eq 'MIN') { [long]::MinValue } else { [long]$Matches[1] }
                    End = if ($Matches[2] -eq 'MAX') { [long]::MaxValue } else { [long]$Matches[2] }
                    Name = $Matches[3].Trim()
                    Pid = [int]$Matches[4]
                    Parent = [int]$Matches[5]
                }
            }
        })
    Remove-Item -LiteralPath $tree -ErrorAction SilentlyContinue
    # The meiga of the profile: the one of the .json, by its PIDs.
    $pids = @(if ($info -and $info.pids) { $info.pids | ForEach-Object { [int]$_ } } else {
            $busy | Where-Object Process -eq 'meiga.exe' | ForEach-Object Pid | Sort-Object -Unique
        })
    # The processes below it, by name and PID: the ones that profile.ps1
    # listed while meiga ran; or, without that list, as in startup, the ones
    # of the trace whose parent was meiga, or a process below it, when they
    # started. A process keeps the PID of its parent after the parent ends,
    # and another one can take it: the ones that started before the
    # recording do not count then, because the trace does not say when.
    $below = [Collections.Generic.HashSet[string]]::new()
    $listed = $info -and $info.PSObject.Properties.Name -contains 'below' -and $info.below -is [array]
    if ($listed) {
        foreach ($entry in $info.below) {
            $null = $below.Add("$($entry.name)|$($entry.pid)")
        }
    }
    else {
        $queue = [Collections.Generic.Queue[object]]::new()
        foreach ($process in $processes) {
            if ($process.Name -eq 'meiga.exe' -and $process.Pid -in $pids) { $queue.Enqueue($process) }
        }
        while ($queue.Count -gt 0) {
            $parent = $queue.Dequeue()
            foreach ($process in $processes) {
                if ($process.Parent -eq $parent.Pid -and $process.Start -ne [long]::MinValue -and
                    $process.Start -ge $parent.Start -and $process.Start -le $parent.End -and
                    $below.Add("$($process.Name)|$($process.Pid)")) {
                    $queue.Enqueue($process)
                }
            }
        }
    }
    $partial = -not $listed -and @($processes | Where-Object { $_.Name -eq 'meiga.exe' -and $_.Pid -in $pids -and $_.Start -eq [long]::MinValue }).Count -gt 0
    # The PIDs of meiga that were also another process in the trace: the
    # stacks go by PID alone, so those stay out of the inclusive tables.
    $shared = @($pids | Where-Object { $id = $_; @($processes | Where-Object { $_.Pid -eq $id -and $_.Name -ne 'meiga.exe' }).Count -gt 0 })
    $stackPids = @($pids | Where-Object { $_ -notin $shared })
    $meigaRows = @($busy | Where-Object { $_.Process -eq 'meiga.exe' -and $_.Pid -in $pids })
    $meiga = Get-Weight $meigaRows
    $kernelPart = Get-Weight ($meigaRows | Where-Object { $_.Module -match $kernel })
    $etwPart = Get-Weight ($meigaRows | Where-Object { $_.Function -match $etw })
```

- **`Idle`**, o tempo libre dos procesadores, que non é de ningún programa, queda fóra da máquina enteira.
- **Os procesos da traza**, coma di o comentario: `xperf -a process` dá unha liña por proceso, co seu nome, o seu PID, o PID do seu pai, e cando empezou e rematou, en µs desde o principio da traza, ou `MIN` e `MAX` se xa corría antes de gravar ou seguiu despois. A traza ten a máquina enteira, tamén outros `meiga.exe`, consolas e PowerShell, coma a que corre `profile.ps1`; e Windows reutiliza os PID. O arquivo vai ao cartafol temporal, coma o das mostras.
- **meiga**, o do `.json`, polos seus `pids`: un, ou os dez dos arranques; sen o `.json`, todos os `meiga.exe` da traza. As súas filas son as deses PID que levan tamén o nome `meiga.exe`: noutro momento da traza, o mesmo número pode ser doutro proceso. Delas, a parte en modo núcleo, a dos módulos de `$kernel`, e a de ETW, a das funcións de `$etw`, que vai dentro desa.
- **Os procesos de debaixo de meiga**, `$below`, coma di o comentario, polo seu nome e o seu PID: os que listou `profile.ps1` no campo `below` do `.json`, mentres meiga corría, cada un creado despois do seu pai. Sen esa lista, coma en `startup`, ou nas trazas de antes de que existise, saen da traza: os fillos de cada meiga, que empezaron mentres el corría, despois os fillos deses, e así ata que non aparece ningún novo. Un proceso garda o PID do seu pai despois de que o pai remate, e Windows pode darlle ese PID a outro: un fillo só conta se o seu pai, con ese PID, xa corría cando el empezou. Os que xa corrían antes de gravar non contan entón, porque a traza non di cando empezaron: `$partial` dío, e o informe tamén.
- **`$shared`**, coma di o outro comentario: os PID de meiga que foron tamén outro proceso na traza, coma o dun arranque que, despois de rematar, colle o programa da tab doutro. As pilas da vista en bolboreta van só por PID, así que eses quedan fóra das táboas inclusivas (`$stackPids`), e o informe dío.
- **`$seconds`**, os segundos gravados, do `.json`: sen el, as porcentaxes dun núcleo son 0.

```powershell
    # The samples of meiga with their stacks: the functions on the stack,
    # inclusive. Each hit is a sample.
    $inclusive = @{}
    if ($stackPids.Count -gt 0) {
        $html = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID-butterfly.html"
        $arguments = @('-a', 'stack', '-butterfly', '1', '-event', 'Sample', '-pid') + @($stackPids | ForEach-Object { "$_" })
        $null = Invoke-Xperf $trace.FullName $html $arguments
        $text = [IO.File]::ReadAllText($html)
        Remove-Item -LiteralPath $html -ErrorAction SilentlyContinue
        $start = $text.IndexOf("id='TblSI'")
        $end = $text.IndexOf("id='TblSN'")
        if ($start -ge 0 -and $end -gt $start) {
            foreach ($row in [regex]::Matches($text.Substring($start, $end - $start), '<tr[^>]*>(.*?)</tr>', 'Singleline')) {
                # Only the links: the names keep their generic arguments,
                # which xperf writes with < and > as they are.
                $cells = @([regex]::Matches($row.Groups[1].Value, '<td[^>]*>(.*?)</td>', 'Singleline') | ForEach-Object {
                        [Net.WebUtility]::HtmlDecode([regex]::Replace($_.Groups[1].Value, '</?a(\s[^>]*)?>', '')).Trim()
                    })
                if ($cells.Count -ge 4) {
                    $name = $cells[0] -replace '\s*!\s*', '!' -replace '^ntkrnlmp\.exe!', 'ntoskrnl.exe!'
                    $inclusive[$name] = [long]$inclusive[$name] + [long]$cells[1]
                }
            }
        }
    }
```

- **As mostras inclusivas**, coma di o comentario: `xperf -a stack -butterfly 1` dá a vista das pilas en bolboreta, quen chama a quen, con todas as funcións que están polo menos nunha (por defecto, en 10); `-event Sample`, só as pilas das mostras da CPU, e non as dos cambios de contexto nin as dos fíos listos; e `-pid`, só as dos procesos de meiga, os do `.json` que non foron tamén outro proceso na traza (`$stackPids`). Escribe HTML: a táboa `TblSI` ten unha fila por función, coas mostras nas que está na pila, e o script léa ata a táboa seguinte, `TblSN`, cela a cela, nas filas de catro celas ou máis, as das funcións.
- **Só as ligazóns**, coma di o comentario: de cada cela quita as etiquetas `<a …>` e `</a>`, e `HtmlDecode` le as entidades de HTML. O resto queda, tamén os argumentos xenéricos dos nomes de Rust, entre `<` e `>`, que xperf escribe tal cal: quitar todas as etiquetas borraríaos, e xuntaría nun só nome as instancias distintas dunha función xenérica.
- **O nome**, sen espazos arredor do `!`; e o núcleo, que esta vista pode chamar `ntkrnlmp.exe`, co nome do outro informe, `ntoskrnl.exe`, para que o CSV xunte as dúas cifras de cada función. As filas que dan o mesmo nome suman as súas mostras.

```powershell
    $exclusive = @{}
    foreach ($row in $meigaRows) {
        $exclusive[$row.Function] = [long]$exclusive[$row.Function] + $row.Weight
    }
    $names = @($exclusive.Keys) + @($inclusive.Keys) | Sort-Object -Unique
    $csv = foreach ($name in $names) {
        [pscustomobject]@{
            module = ($name -split '!', 2)[0]
            function = $name
            exclusive_ms = Format-Ms $exclusive[$name]
            inclusive_samples = [long]$inclusive[$name]
        }
    }
    $csv | Sort-Object { [double]$_.exclusive_ms } -Descending | Export-Csv -LiteralPath (Join-Path $folder "$label-functions.csv") -NoTypeInformation -Encoding utf8NoBOM
```

- **O tempo exclusivo** de cada función: a suma das súas filas, de todos os procesos de meiga.
- **O CSV**, coas funcións das dúas listas, a de máis tempo exclusivo primeiro. `Format-Ms` escribe os milisegundos coa cultura invariante, co punto decimal, coma os CSV de [`measure.ps1`](#o-resultado). UTF-8 sen BOM.

```powershell
    $lines.Add("| meiga.exe | $(Format-Ms $meiga) | $(Format-Pct ($meiga / 1000) ($seconds * 1000)) |")
    # Below meiga: its consoles and the programs of its tabs, by name.
    $busy | Where-Object { $below.Contains("$($_.Process)|$($_.Pid)") } | Group-Object Process | ForEach-Object { [pscustomobject]@{ Name = $_.Name; Weight = Get-Weight $_.Group } } |
        Sort-Object Weight -Descending | ForEach-Object {
            $lines.Add("| $($_.Name), below meiga | $(Format-Ms $_.Weight) | $(Format-Pct ($_.Weight / 1000) ($seconds * 1000)) |")
        }
    $dwm = Get-Weight ($busy | Where-Object Process -eq 'dwm.exe')
    $lines.Add("| dwm.exe | $(Format-Ms $dwm) | $(Format-Pct ($dwm / 1000) ($seconds * 1000)) |")
    $lines.Add("| The whole machine | $(Format-Ms $all) | $(Format-Pct ($all / 1000) ($seconds * 1000)) |")
    …
    # Each sample is a millisecond of CPU: the samples of meiga are its
    # milliseconds.
    $samples = [Math]::Max(1, $meiga / 1000)
```

- **A táboa dos procesos**: meiga, sempre; despois, coma di o comentario, os procesos de debaixo del que tiveron mostras, xuntos polo nome, o nome que máis gastou primeiro; o DWM, sempre, aínda que non gastase nada; e a máquina enteira. A % dun núcleo son os seus milisegundos entre os da gravación, por cen.
- **As mostras de meiga**, coma di o comentario: cada mostra é un milisegundo de CPU, así que as mostras de meiga son os seus milisegundos, e as porcentaxes das táboas inclusivas son delas. `Max(1, …)` evita dividir entre 0 sen mostras.
- O informe vai en UTF-8 sen BOM, coas liñas separadas por LF; e a liña da consola di os milisegundos de meiga, a súa parte en modo núcleo e onde quedou o informe.

A CI córreo no job [`profiles`](github.md#job-profiles), despois de gravar os seis escenarios, cos símbolos de Microsoft no cartafol temporal do *runner*. Na sonda da subfase, nun *runner* con 4 procesadores lóxicos e 60 s por escenario, meiga gastou 1,0 ms de CPU en repouso; 197,7 ms co *spinner*, o 79,7 % en modo núcleo; 80,2 ms co *spinner* en 5 tabs de fondo; 394,1 ms co `ai-stream`, o 56,2 % en modo núcleo; 1 446,1 ms co `bigfile`, que imprimiu o arquivo en 1,381 s; e 818,1 ms nos 10 arranques. O informe das seis trazas levou alí 3 min 45 s, coa descarga dos símbolos. E [`check-powershell.ps1`](ferramentas.md#toolscheck-powershellps1) comproba que o script pide PowerShell 7.

## `tools/perf/meiga.wprp`

Desde a subfase 9.1. O perfil de WPR que grava [`profile.ps1`](#toolsperfprofileps1), no formato XML dos perfís de WPR ([Tecnoloxías › Os perfís con WPR](../tecnoloxias.md#95-os-perfís-con-wpr)): só o que precisa un perfil da CPU ([ADR 0059](../adr/0059-os-perfis.md), decisión 2). Os perfís que trae WPR, `CPU` e `GeneralProfile`, gravan moito máis, e perderon eventos nun *runner* de GitHub Actions, cos seus búferes; con este, as trazas da sonda da subfase non perderon ningún.

```xml
<?xml version="1.0" encoding="utf-8"?>
<!--
  The profile of WPR for the profiles of meiga (subphase 9.1, ADR 0059), which
  tools/perf/profile.ps1 records: the CPU samples, at 1 kHz, the context
  switches and the threads made ready, all three with their stacks, and the
  processes, the threads and the images, to name them. Nothing else: the
  profiles CPU and GeneralProfile of WPR lost events on a runner of GitHub
  Actions, with their buffers. To a file, with 128 buffers of 1 MB.
-->
<WindowsPerformanceRecorder Version="1.0" Author="meiga">
  <Profiles>
    <SystemCollector Id="SystemCollector_meiga" Name="NT Kernel Logger">
      <BufferSize Value="1024" />
      <Buffers Value="128" />
    </SystemCollector>
```

- **O comentario** di o que grava, e por que nada máis.
- **O colector** (`SystemCollector`): a sesión do rexistrador do núcleo, *NT Kernel Logger*, a que recibe os eventos do núcleo. Os eventos agardan nos seus búferes da memoria ata que van ao arquivo: 128 (`Buffers`) de 1 MB (`BufferSize`, en KB), 128 MB mentres grava. Cando chegan máis eventos dos que caben neles antes de que se baleiren, a sesión pérdeos.

```xml
    <SystemProvider Id="SystemProvider_meiga">
      <Keywords>
        <Keyword Value="ProcessThread" />
        <Keyword Value="Loader" />
        <Keyword Value="SampledProfile" />
        <Keyword Value="CSwitch" />
        <Keyword Value="ReadyThread" />
      </Keywords>
      <Stacks>
        <Stack Value="SampledProfile" />
        <Stack Value="CSwitch" />
        <Stack Value="ReadyThread" />
      </Stacks>
    </SystemProvider>
```

O provedor do sistema, cos eventos do núcleo que grava, cada un pola súa palabra clave (`Keyword`):

| Palabra clave | Que grava | Para que |
|---|---|---|
| `ProcessThread` | Os procesos e os fíos, cando empezan e cando rematan. | O nome de cada proceso, e de quen é cada fío. |
| `Loader` | As imaxes de cada proceso, o seu `.exe` e as súas DLL, e onde se cargan. | En que módulo cae cada enderezo, e con que `.pdb` se nomea. |
| `SampledProfile` | Unha mostra por procesador cada milisegundo: o fío que corría e onde. | A CPU de cada proceso, módulo e función. |
| `CSwitch` | Cada cambio de contexto: o fío que entra nun procesador, o que sae e por que agardaba. | Cando corre e cando agarda cada fío de meiga. |
| `ReadyThread` | Cada fío que pasa a estar listo para correr, e o que o espertou. | Quen esperta os fíos de meiga. |

- **As pilas** (`Stacks`) dos tres eventos que din o que fai a CPU: as das mostras dan as funcións inclusivas, as que chamaron a que corría; as dos cambios de contexto, onde agarda cada fío; e as dos fíos listos, desde onde se espertou. Cada pila custa: o núcleo percórrea ao gravar o evento, e [`profile-report.ps1`](#toolsperfprofile-reportps1) di á parte canto.
- **A 1 kHz**, coma di o comentario: o ritmo das mostras por defecto, que o perfil non cambia; cada mostra é un milisegundo de CPU.

```xml
    <Profile Id="meiga.Verbose.File" Name="meiga" Description="meiga: the CPU, the waits and the processes" LoggingMode="File" DetailLevel="Verbose">
      <Collectors>
        <SystemCollectorId Value="SystemCollector_meiga">
          <SystemProviderId Value="SystemProvider_meiga" />
        </SystemCollectorId>
      </Collectors>
    </Profile>
  </Profiles>
</WindowsPerformanceRecorder>
```

- **O perfil** `meiga`, o que pide `profile.ps1` con `meiga.wprp!meiga`: o colector, co provedor de enriba. Ten unha soa variante, `Verbose`, a que colle WPR cando non se lle di `.light` nin `.verbose`; e só a un arquivo (`LoggingMode="File"`), coma pide `-filemode`. O `Id` ten a forma dos perfís de WPR, `<nome>.<detalle>.<modo>`.
- **Nada máis**, coma di o comentario: nin os discos, nin a memoria, nin os provedores dos programas.

## `tools/perf/compare.ps1`

Desde a subfase 9.5 ([ADR 0063](../adr/0063-que-se-publica.md)). Compara o que gastan meiga e o Windows Terminal cos escenarios de carga, coma na liña base da subfase 0.8: cada terminal maximizado, con 5 tabs de PowerShell 7 sen o seu perfil, a primeira diante, e o escenario nelas. Mídeos [`run-scenario.ps1`](escenarios.md#run-scenariops1), un detrás doutro, e en cada rolda na orde contraria á de antes: se o ordenador vai máis lento ao final ca ao principio, tócalles aos dous por igual.

| Escenario | Que fan as tabs |
|---|---|
| `idle` | Nada. |
| `spinner` | Un *spinner* a 10 Hz na primeira ([`spinner.ps1`](escenarios.md#spinnerps1-e-spinnersh)). |
| `spinner-5` | Un en cada unha. |
| `ai-stream` | Na primeira, a IA que responde palabra a palabra ([`ai-stream.ps1`](escenarios.md#ai-streamps1-ai-streamsh-e-ai-streamtxt)). |
| `bigfile` | A primeira imprime `.perf\bigfile.txt`, uns 50 MiB, tres veces en cada rolda ([`bigfile.ps1`](escenarios.md#bigfileps1-e-bigfilesh)). |

Desde PowerShell 7:

```powershell
.\tools\perf\compare.ps1 C:\Tools\terminal-1.25.3551.0\WindowsTerminal.exe    # uns 45 minutos
.\tools\perf\compare.ps1 $wt -Scenarios idle, spinner -Rounds 2 -Label proba
```

**O que necesita.** Un `meiga.exe`, por defecto o de `target\release\`, co seu ConPTY ao lado; e un Windows Terminal portátil: o zip das súas versións en GitHub, cun arquivo baleiro `.portable` ao lado de `WindowsTerminal.exe`. Abre e pecha xanelas: mentres corre, non se pode usar o ordenador. Por Escritorio remoto, a sesión ten que quedar conectada, porque desconectada meiga non debuxa nada.

**O que toca.** meiga corre cun `APPDATA` e un `LOCALAPPDATA` propios, no cartafol temporal, e o Windows Terminal portátil garda a súa configuración no seu cartafol: nin a configuración nin a sesión de quen mide se tocan. Sen o arquivo `.portable`, o Windows Terminal usaría a configuración de quen mide, e non a do script, que por iso para antes de abrilo. E se o portátil xa tiña a súa, porque alguén o usa, apártaa e devólvea ao final.

Saída, unha liña por medición e, ao final, a táboa de [`compare-report.ps1`](#toolsperfcompare-reportps1):

```text
09:41:07 spinner   1 meiga              … % of a core,   … MB
```

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-WindowsTerminal` | — | O `WindowsTerminal.exe` portátil. É o primeiro parámetro, e o único obrigatorio. |
| `-Meiga` | `target\release\meiga.exe` | O `meiga.exe`. |
| `-Scenarios` | os cinco | Os escenarios, na orde na que se dan. |
| `-Rounds` | 4 | As roldas de cada escenario, de 1 a 50. |
| `-Seconds` | 40 | Canto dura cada medición, de 5 a 600 s. En `bigfile`, o que tarda en imprimir. |
| `-Label` | `compare` | O nome dos arquivos. Só letras, números, `_`, `.` e `-`, coma en [`measure.ps1`](#toolsperfmeasureps1). |
| `-OutDir` | `.perf\compare\` | O cartafol dos arquivos. |

Garda en `-OutDir` o arquivo `<label>.csv`, unha fila por medición, e, nun cartafol por escenario, rolda e terminal, os CSV de `measure.ps1` e o que escribiu `run-scenario.ps1` (`log.txt`):

| Columna | Que é |
|---|---|
| `scenario`, `round`, `run` e `terminal` | O escenario, a rolda, a medición dentro dela (en `bigfile`, 1 a 3) e `meiga` ou `WindowsTerminal`. |
| `seconds` | O que durou a medición. |
| `print_s` | En `bigfile`, o que tardou en imprimir o arquivo; a medición dura 1 s máis. |
| `private_mb` | A memoria privada máis alta do terminal. |
| `<grupo>_pct` e `<grupo>_mcycles_per_s` | A CPU, en % dun núcleo, e os millóns de ciclos do procesador por segundo de cada grupo: `terminal`, `console` (as consolas das tabs), `dwm` e `termservice`, o servizo do Escritorio remoto ([Os grupos](#os-grupos)). |

Explicación por partes:

```powershell
$portable = Split-Path $WindowsTerminal
if (-not (Test-Path -LiteralPath (Join-Path $portable '.portable'))) {
    throw "$portable has no file .portable: without it, the Windows Terminal would use your settings, and not the ones of this script."
}
```

- O script empeza coma [`measure.ps1`](#toolsperfmeasureps1): a axuda, os parámetros e a comprobación da versión de PowerShell; e as rutas resólvense contra o cartafol actual de PowerShell.
- **O arquivo `.portable`** é o que lle di ao Windows Terminal que garde a súa configuración ao seu lado, en `settings\`.

```powershell
# The command line of a tab that runs a scenario, once run-scenario.ps1 has
# prepared its folder: the terminal opens before.
function Get-ScenarioCommand([string]$Name) {
    $script = Join-Path $PSScriptRoot "scenarios\$Name.ps1"
    $code = "while (-not (Test-Path -LiteralPath '$($controller.Replace("'", "''"))')) { Start-Sleep -Milliseconds 200 }; & '$($script.Replace("'", "''"))'"
    "$shell -EncodedCommand $([Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code)))"
}
```

- **Por que agardan as tabs.** `run-scenario.ps1` mide un terminal que xa está aberto, e pide que se lance o escenario nel despois de preparar o seu cartafol, `.perf\run\`. Eiquí ninguén escribe nas tabs: cada unha agarda polo arquivo `controller`, que é o último que crea, e despois corre o escenario.
- **`-EncodedCommand`** leva o código en base64: así non hai comiñas que escapar, nin no `config.toml` de meiga nin no `settings.json` do Windows Terminal.

```powershell
    $start = [Diagnostics.ProcessStartInfo]::new($Meiga)
    $start.UseShellExecute = $false
    $start.WindowStyle = 'Maximized'
    $start.Environment['APPDATA'] = $appdata
    $start.Environment['LOCALAPPDATA'] = $local
    # As it is: meiga gives the program its command line, with its quotes.
    $start.Arguments = "--group others blue 4 $First"
    [Diagnostics.Process]::Start($start)
```

- **As cinco tabs de meiga**: o programa da liña de comandos, `$First`, na primeira, e un grupo de catro co perfil por defecto, que é `$Others` no `config.toml` que escribe o script ([`--group`](meiga.md#cratesmeigasrcoptionsrs)). `Arguments`, e non `ArgumentList`, porque a orde xa leva as súas comiñas.

```powershell
        startupActions          = 'new-tab -p first' + ' ; new-tab -p others' * 4 + ' ; focus-tab -t 0'
```

- **As do Windows Terminal**, co seu `startupActions`: cinco `new-tab`, e o foco na primeira. Os perfís, `first` e `others`, van no mesmo `settings.json`, que ademais só maximiza a xanela e quita a pregunta ao pechar: o resto queda coma o trae o Windows Terminal. O script borra antes o `state.json`, para que non recorde nada da vez anterior; e ao rematar, o cartafol `settings\` enteiro, e devolve o que había, que apartara en `settings-before-compare\`.

```powershell
    Remove-Item -LiteralPath $controller -ErrorAction Ignore
    $process = if ($Terminal -eq 'meiga') { Start-Meiga $command $others } else { Start-WindowsTerminal $command $others }
    try {
        # Up to its five tabs.
        Start-Sleep -Seconds 4
        & (Join-Path $PSScriptRoot 'run-scenario.ps1') $name @parameters -Id $process.Id *> (Join-Path $folder 'log.txt')
    }
    finally {
        $null = $process.CloseMainWindow()
        if (-not $process.WaitForExit(15000)) { $process.Kill($true) }
    }
```

- **Unha medición** (`Measure-Terminal`): quita o `controller` da vez anterior, abre o terminal, e `run-scenario.ps1` mídeo polo seu PID (`-Id`), con 10 s de quecemento; en `idle`, con 15 s de espera, para que os terminais xa estean quedos: o cursor de meiga deixa de pestanexar aos 5. Cada medición empeza cun terminal novo, que se pecha ao rematar.
- **Se algo sae mal, para**: se `run-scenario.ps1` non deixa ningún CSV, se o terminal remata a media medición, ou se non ten cinco consolas, unha por tab. `run-scenario.ps1` non o pode saber, porque non abriu el o terminal, e unha medición así daría menos CPU da de verdade.

```powershell
            $terminals = @('meiga', 'WindowsTerminal')
            if ($round % 2 -eq 0) { [array]::Reverse($terminals) }
```

- **A orde**: meiga, Windows Terminal, Windows Terminal, meiga… `compare-report.ps1` compara as dúas medicións de cada rolda, que van seguidas.
- As filas gárdanse nun `finally`: se algo falla ou se preme Ctrl+C, quedan as que xa se mediron.

## `tools/perf/compare-report.ps1`

Desde a subfase 9.5. Fai unha táboa en Markdown coas medicións de [`compare.ps1`](#toolsperfcompareps1), que o chama ao rematar; e o *job* da CI, cos arquivos dos dous *runners* de cada sitio ([Código › GitHub](github.md#os-jobs-comparison-e-comparison-table)).

```powershell
.\tools\perf\compare-report.ps1 .\.perf\compare\compare.csv
```

| Columna | Que é |
|---|---|
| `Scenario` | O escenario. |
| `meiga` e `Windows Terminal` | A CPU do terminal, en % dun núcleo; en `bigfile`, o que tarda en imprimir. A mediana de todas as medicións. |
| `The terminal alone` | Cantas veces menos traballa meiga: os ciclos do Windows Terminal entre os de meiga, só do proceso do terminal. A media xeométrica dos pares e, entre parénteses, o máis baixo e o máis alto. |
| `All that paints` | O mesmo, coas consolas das tabs, DWM e o servizo do Escritorio remoto: todo o que traballa para que se vexa. |
| `meiga, MB` e `Windows Terminal, MB` | A memoria privada máis alta de cada medición, tamén a mediana. |
| `Pairs` | Cantos pares se compararon. |

O único parámetro, `-Path`, é un ou máis CSV do mesmo sitio. Cada par é sempre do mesmo arquivo: dous ordenadores distintos non se poden comparar.

Explicación por partes:

```powershell
    $bigfile = @($rows | Where-Object { $_.Scenario -eq 'bigfile' -and $_.Percent -gt 0 })
    if ($bigfile) {
        $core = Get-Median ($bigfile | ForEach-Object { $_.Cycles / $_.Percent })
        foreach ($row in $rows) { $row.Percent = $row.Cycles / $core }
    }
```

- **A CPU, polos ciclos.** Windows conta o tempo de CPU en intervalos de 15,6 ms, e un terminal que gasta 80 ms en 40 s sairía con saltos do 20 %. Os ciclos do procesador son exactos, pero non din canto é iso dun núcleo. Dío `bigfile`, no que o terminal gasta moita CPU: cantos ciclos corresponden a cada 1 %. Con iso convértense os dos outros escenarios. Sen `bigfile`, queda a CPU que conta Windows.

```powershell
function Format-Ratio([double[]]$Ratios) {
    $mean = [math]::Exp(($Ratios | ForEach-Object { [math]::Log($_) } | Measure-Object -Average).Average)
    $range = $Ratios | Measure-Object -Minimum -Maximum
    "$(Format-Number $mean) ($(Format-Number $range.Minimum) to $(Format-Number $range.Maximum))"
}
```

- **Un terminal que non fai nada.** En `idle`, meiga pode gastar menos do que `measure.ps1` pode escribir, 0,01 millóns de ciclos por segundo, e saír 0. O script conta entón ese mínimo: a razón é polo menos esa.
- **A media xeométrica**, a das razóns: un par que gasta o dobre e outro que gasta a metade dan 1, e non 1,25.
- En `bigfile`, o tempo é o de imprimir (`print_s`), e o traballo, os ciclos por segundo polos segundos da medición; nos outros, os ciclos por segundo.
- **`Format-Number`** deixa tres cifras, ata catro decimais: 0,0008 % e 102 %.
- As filas van na orde dos escenarios, e só saen os que se mediron.

## `tools/perf/compare-rdp.ps1`

Desde a subfase 9.5. Corre [`compare.ps1`](#toolsperfcompareps1) nunha sesión do Escritorio remoto, que é o caso para o que se fixo meiga. **Só nun *runner* de GitHub Actions**: para ter esa sesión, cambia a configuración da máquina, que se tira ao rematar, e fóra dun *runner* para sen facer nada.

| Parámetro | Por defecto | Que fai |
|---|---|---|
| `-WindowsTerminal` e `-Meiga` | — | Coma en `compare.ps1`; os dous son obrigatorios. |
| `-Label` e `-OutDir` | `compare-rdp` e `.perf\compare\` | Coma en `compare.ps1`. |
| `-TimeoutMinutes` | 75 | Canto agarda por `compare.ps1`, de 1 a 300 minutos. |

Explicación por partes:

```powershell
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'It only runs on a runner of GitHub, which is thrown away afterwards: it changes the settings of the machine.' }
```

- **`RUNNER_ENVIRONMENT`** é `github-hosted` nos *runners* de GitHub, que se tiran despois de cada job. Nun *runner* propio, onde quedarían o usuario e o Escritorio remoto aberto, é `self-hosted`.

```powershell
# An administrator, so that measure.ps1 sees the processes of Windows.
$user = 'meigardp'
$password = -join (1..32 | ForEach-Object { [char](Get-Random -InputObject ((48..57) + (65..90) + (97..122))) }) + '!aA1'
Write-Host "::add-mask::$password"
```

- **O usuario** só existe no *runner*, cun contrasinal ao chou que non sae do *runner*, e `::add-mask::` fai que GitHub o tape no rexistro. É administrador porque os ciclos de DWM e do servizo do Escritorio remoto, que son de Windows, só os ve un administrador.

```powershell
# The server, and a client that trusts it and gives it the password.
$address = '127.0.0.2'
Set-RegistryValue 'HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server' fDenyTSConnections 0
$delegation = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CredentialsDelegation'
foreach ($name in 'AllowSavedCredentials', 'AllowSavedCredentialsWhenNTLMOnly') {
    Set-RegistryValue $delegation $name 1
    Set-RegistryValue "$delegation\$name" '1' "TERMSRV/$address" String
}
Set-RegistryValue 'HKCU:\Software\Microsoft\Terminal Server Client' AuthenticationLevelOverride 0
Restart-Service TermService -Force
cmdkey "/generic:TERMSRV/$address" "/user:$env:COMPUTERNAME\$user" "/pass:$password" | Out-Null
$client = Start-Process mstsc "/v:$address", '/w:1920', '/h:1080' -PassThru
```

- **O *runner* conéctase a si mesmo**: permite as conexións do Escritorio remoto (`fDenyTSConnections`), garda as credenciais con `cmdkey`, deixa que o cliente as use sen preguntar (`CredentialsDelegation`) e sen avisar do certificado (`AuthenticationLevelOverride`), e abre `mstsc`, o cliente de Windows. `127.0.0.2` é tamén esta máquina: `mstsc` non se conecta a `127.0.0.1`.
- Antes, apaga o que sairía por riba dos terminais no primeiro inicio de sesión: o Administrador do servidor, as preguntas sobre a privacidade e a animación.
- Agarda ata 3 minutos pola sesión, que mira con `query session`, e 25 s máis, mentres arranca o seu escritorio.

```powershell
$action = New-ScheduledTaskAction -Execute (Get-Process -Id $PID).Path -WorkingDirectory $root -Argument "-NoProfile -WindowStyle Minimized -EncodedCommand $([Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code)))"
$principal = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$user" -LogonType Interactive -RunLevel Highest
$null = Register-ScheduledTask -TaskName meiga-compare -Action $action -Principal $principal
Start-ScheduledTask -TaskName meiga-compare
```

- **`compare.ps1`, dentro da sesión**: un programa non pode abrir outro noutra sesión, pero unha tarefa programada si, na do seu usuario (`Interactive`). O que escribe `compare.ps1` vai a `<label>.log`, e ao rematar, `<label>.done` leva `ok` ou o erro. O script agarda por el, ou ata que `mstsc` se peche ou pasen os minutos de `-TimeoutMinutes`; copia o rexistro ao seu, e falla se non rematou ben.
- **`exit 0`**, ao final, coma di o comentario: `query session` remata sempre con código 1, aínda que atope a sesión, e GitHub mira o do último programa do paso.

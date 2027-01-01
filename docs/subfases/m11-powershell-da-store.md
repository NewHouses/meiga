# Mantemento M11 · O PowerShell da Microsoft Store en cada tab

> **Entrega:** [PR #94](https://github.com/NewHouses/meiga/pull/94), despois da subfase 10.4: co PowerShell da Microsoft Store só arrancaba a primeira tab, e as outras dicían `CreateProcessW failed: Access is denied. (os error 5)`. Agora arrancan todas.

## Obxectivo

Que o PowerShell da Microsoft Store arranque en todas as tabs. Atopáchelo ti: ao abrir unha tab nova, meiga dicía que non podía arrancar `pwsh.exe`. Pásalle a calquera que o teña da Store, e desde a 7.7 PowerShell xa non ten MSI ([Tecnoloxías › §57](../tecnoloxias.md#57-os-perfís-e-a-configuración-toml-o-contorno-e-as-shells-de-windows)).

- **Feito cando:** co PowerShell da Microsoft Store, cada tab que se abre arranca o seu, tamén con outro aberto noutro terminal, e as sesións péchanse coma antes.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `crates/meiga-win/src/conpty.rs` | Crear o programa suspendido, metelo no *job* da sesión e deixalo seguir; e unha proba de que non queda suspendido se non pode entrar. | [Código › meiga-win › `start` e `Attributes`](../codigo/meiga-win.md#start-e-attributes) |
| `crates/meiga-win/tests/powershell.rs` | Unha proba cun programa da Microsoft Store de verdade. | [Código › meiga-win › `tests/powershell.rs`](../codigo/meiga-win.md#cratesmeiga-wintestspowershellrs) |
| `docs/adr/0011-fin-e-peche-das-sesions.md` | Cando entra o programa no *job*, e por que. | [ADR 0011](../adr/0011-fin-e-peche-das-sesions.md), decisión 6 |
| `docs/tecnoloxias.md` e `docs/arquitectura.md` | Os *jobs* dos paquetes, e como arranca unha sesión. | [Tecnoloxías › §32](../tecnoloxias.md#32-procesos-tubaxes-e-eventos) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## Por que pasaba

Cada sesión ten un *job*, un grupo de procesos, para poder rematar todos os seus programas se se bloquea ao pecharse ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md)). meiga creaba o programa xa dentro del.

Os programas da Microsoft Store teñen ademais outro, que comparten todos os do mesmo paquete, e no que Windows mete cada un ao final de crealo. Un proceso só pode estar en dous *jobs* se un vai dentro do outro:

- **A primeira tab** creaba o seu PowerShell no *job* da sesión, e o do paquete quedaba dentro deste.
- **A segunda** creaba o seu no dela. Cando Windows o ía meter no do paquete, este xa estaba dentro do da primeira, e non podía estar tamén dentro do da segunda: acceso denegado.

Había outro efecto, que non se vía. O PowerShell da Store que se abría noutro terminal entraba no *job* do paquete e, con el, no da primeira tab: se esa sesión se bloquease ao pecharse, meiga remataríao tamén.

Agora meiga crea o programa suspendido, e méteo no *job* da sesión cando xa está no do paquete. O da sesión queda dentro do do paquete, e só ten os seus programas.

## Decisións e alternativas descartadas

Tomounas a sesión. As tres primeiras están tamén no [ADR 0011](../adr/0011-fin-e-peche-das-sesions.md).

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Crear sempre o programa suspendido | Só se Windows denega o acceso | Arrancaría en todas as tabs, pero o *job* da primeira seguiría recollendo os PowerShell das outras e os doutros terminais. |
| Igual para todos os programas | Mirar antes se o programa é dun paquete | Habería que buscalo coma Windows, co `PATH` e os alias, e crealo suspendido leva o mesmo tempo. |
| Rematar o programa se non pode entrar no *job* | Deixalo correr fóra del | Se a súa sesión se bloquease ao pecharse, non remataría. E non se atopou ningún caso no que non poida entrar. |
| A proba da Store, en `tests/powershell.rs` | En `tests/conpty.rs`, coas outras das sesións | Alí, unha sesión máis á vez facía fallar máis veces a que mide que un peche leva menos de 500 ms. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #94](https://github.com/NewHouses/meiga/pull/94), os cinco *checks* obrigatorios en verde.

   **Resultado esperado**, en **Build and test (Windows)**: unha proba máis ca na 10.4 nas unitarias de `meiga-win`, `143 passed`, e outra despois de `Running tests\powershell.rs`, `17 passed`.

### Na túa máquina

2. **O teu PowerShell é o da Microsoft Store.**

   ```powershell
   (Get-Command pwsh).Source
   ```

   **Resultado esperado:** unha ruta con `WindowsApps`. Se é outra, o teu non é o da Store, e as súas tabs xa arrancaban antes.

3. **As probas novas:**

   ```powershell
   .\tools\fetch-conpty.ps1
   cargo test -p meiga-win --locked of_the_store
   cargo test -p meiga-win --locked cannot_enter_the_job
   ```

   **Resultado esperado:** cada orde de `cargo` corre unha proba, e di `ok`.

4. **Tres tabs á vez.** Compila meiga e ábreo cun cartafol de configuración propio, para non tocar a túa sesión. `--group` abre dúas tabs máis, nun grupo:

   ```powershell
   cargo build --release --locked
   $mine = $env:APPDATA
   $env:APPDATA = "$env:TEMP\meiga-m11"
   $null = New-Item -ItemType Directory -Force "$env:APPDATA\meiga"
   Set-Content "$env:APPDATA\meiga\config.toml" 'session = false'
   .\target\release\meiga.exe --group proba blue 2
   ```

   Preme en cada tab.

   **Resultado esperado:** as tres mostran o *prompt* de PowerShell. Abre outra co +, e tamén. Co meiga da 10.4, polo menos dúas tiñan unha cruz vermella, e dicían `[could not start …: CreateProcessW failed: Access is denied. (os error 5)]`.

5. **Recolle.** Pecha esa xanela, e despois:

   ```powershell
   Remove-Item "$env:TEMP\meiga-m11" -Recurse -Force
   $env:APPDATA = $mine
   ```

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 602 probas e a ignorada (na 10.4, 1 600). |
| As probas novas | Sen o arranxo, a da Store falla sempre, co mesmo erro ca as tabs. Sen rematar o programa que non entra no *job*, falla a outra: queda suspendido. |
| O meiga de verdade | Tres tabs co PowerShell da Store, e outro aberto noutro terminal: no da 10.4 non arrancou ningunha; neste, as tres, e ao pechar a xanela remataron todos. |
| Cada *job*, cos seus | Cun programa da Store en dúas sesións e outro fóra de meiga, cada *job* só ten o da súa. Antes, o de fóra entraba no da primeira. |
| meiga dentro doutro *job* | Nun con restricións de interface, e nun que non deixa saír, coma o de `cargo run`, arrancan os programas da Store e os outros, e `TerminateJobObject` remátaos. |
| O que custa | Nada que se note: arrancar un programa leva o mesmo. |
| Mutantes | `cargo mutants --in-diff` nas liñas que cambian: 7. As probas collen 5, un non compila, e o outro é equivalente: cambia `|` por `^` entre dous *flags* sen ningún bit en común. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- **Os programas que lanza un da Microsoft Store** saen do *job* da sesión, porque Windows córreos fóra do paquete. Se un se bloquea ao conectarse á consola xusto cando se pecha a tab, meiga non o pode rematar. Xa pasaba, e é raro ([ADR 0011](../adr/0011-fin-e-peche-das-sesions.md), consecuencias).
- **A proba da Store na CI:** se o *runner* non ten nin ese PowerShell nin winget, a proba dío e pasa.
- **A proba do peche en menos de 500 ms,** co ConPTY de Windows, falla ás veces cunha máquina moi cargada, tamén sen este cambio.
- O demais segue coma na [10.4](10.4-as-tabs-en-vertical.md#pendente).

## Seguinte paso

Ningún: coma na 10.4, as seguintes melloras, cando queiras.

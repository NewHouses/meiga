# Mantemento M10 · O teclado de kitty

> **Entrega:** [PR #88](https://github.com/NewHouses/meiga/pull/88), despois da subfase 9.5: en Copilot CLI, Maiús+Intro mete un salto de liña en vez de enviar a mensaxe. meiga fala agora o protocolo de teclado de kitty, co que un programa distingue as teclas que nun terminal eran a mesma.

## Obxectivo

Que Maiús+Intro meta un salto de liña ao escribirlle a Copilot CLI. Pedíchelo ti: no Windows Terminal funcionábache, e en meiga a mensaxe saía coma con Intro.

- **Feito cando:** nunha tab de meiga, Maiús+Intro mete un salto de liña en Copilot CLI sen configurar nada, e PowerShell, cmd e bash len as teclas coma antes.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `crates/meiga-core/src/input/kitty.rs` (novo) e `src/input.rs` | Que envía cada tecla co protocolo. | [Código › meiga-core › `input/kitty.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcinputkittyrs) |
| `crates/meiga-core/src/term/keyboard.rs` (novo), `src/term/handler.rs` e `src/term/mod.rs` | As peticións do programa: preguntar se está activo, cambialo, gardalo e devolvelo. | [Código › meiga-core › `term/keyboard.rs`](../codigo/meiga-core.md#cratesmeiga-coresrctermkeyboardrs) |
| `crates/meiga-win/src/keyboard.rs` | O que escribe cada tecla soa, que é o seu código. | [Código › meiga-win › `keyboard.rs`](../codigo/meiga-win.md#cratesmeiga-winsrckeyboardrs) |
| `shell-integration/meiga.ps1`, `shell-integration/meiga.bash` e `crates/meiga-core/src/shell.rs` | Cada *prompt* apaga o protocolo, por se o último programa o deixou activo. | [Código › shell-integration](../codigo/shell-integration.md) e [Código › meiga-core › `shell.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcshellrs) |
| `crates/meiga-win/tests/` | O protocolo a través do ConPTY, e cada shell despois dun programa que o deixou activo. | [Código › meiga-win › `conpty.rs`](../codigo/meiga-win.md#cratesmeiga-wintestsconptyrs) |
| `tools/check-keyboard.ps1`, `tools/check-shell.ps1` e `tools/check-bash.ps1` | As teclas do protocolo, desde a xanela ata un programa; e o que escriben agora os *prompts*. | [Código › ferramentas › `check-keyboard.ps1`](../codigo/ferramentas.md#toolscheck-keyboardps1) |
| `docs/adr/0065-o-protocolo-de-teclado-de-kitty.md` (novo), `docs/tecnoloxias.md`, `docs/arquitectura.md` e os índices | As decisións, e como é o protocolo. | [ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md) e [Tecnoloxías › §99](../tecnoloxias.md#99-o-protocolo-de-teclado-de-kitty) |

## Por que pasaba

Copilot CLI le a súa entrada coma texto, coma os programas feitos para Unix. O ConPTY convértelle cada tecla no que enviaría un terminal de sempre, e nel Maiús+Intro e Intro son o mesmo byte, `\r` ([Tecnoloxías › §42](../tecnoloxias.md#42-as-teclas-no-terminal-win32-input-mode-e-vt)). Para distinguilas, Copilot pregúntalle ao terminal ao arrancar se ten o protocolo de teclado de kitty. meiga non contestaba, así que Copilot daba por feito que non.

O Windows Terminal ten o protocolo desde a 1.25. Antes facía falta un atallo na súa configuración, coma o que engade a orde `/terminal-setup` de Copilot: Maiús+Intro envía entón o mesmo ca Alt+Intro, que tamén mete un salto de liña.

Agora meiga contesta e, cando o programa o activa, Maiús+Intro envía `ESC [ 13 ; 2 u`: a tecla 13, Intro, con Maiús. Os programas que non o piden non notan nada.

## Decisións e alternativas descartadas

As decisións tomounas a sesión. O resto está no [ADR 0065](../adr/0065-o-protocolo-de-teclado-de-kitty.md).

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| O protocolo de kitty | Un atallo que envíe o mesmo ca Alt+Intro | O atallo só arranxa unha tecla, e PSReadLine, que xa distingue Maiús+Intro, deixaría de facelo. |
| Só a mellora que distingue as teclas | As cinco do protocolo | As outras non fan falta para isto. Un programa sabe cales hai, así que poden vir despois. |
| Levalo no código de meiga | O que trae `alacritty_terminal` | Contesta que está apagado xusto despois de que Copilot o active. |
| Apagalo en cada *prompt* | Deixalo coma o deixase o último programa | Se un programa cae sen apagalo, Ctrl+C e Esc non funcionan na shell. |
| O código dunha letra, sempre o da latina | O da distribución do teclado, coma a especificación | Así Ctrl+C funciona tamén nun teclado grego ou cirílico. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #88](https://github.com/NewHouses/meiga/pull/88), os cinco *checks* obrigatorios en verde.

### Na túa máquina

2. **As probas.**

   ```powershell
   .\tools\fetch-conpty.ps1
   cargo test --workspace --locked
   ```

   **Resultado esperado:** todas as liñas `test result:` din `ok` e `0 failed`.

3. **As teclas, desde a xanela ata un programa.**

   ```powershell
   .\tools\package.ps1 -NoPgo
   .\tools\check-keyboard.ps1
   ```

   **Resultado esperado:** tres liñas `OK:`. A segunda di `with the kitty keyboard protocol` e `Shift+Enter with \e[13;2u`. Unha xanela de meiga ábrese e péchase soa: mentres, non escribas.

4. **En Copilot CLI.** Abre o meiga que acabas de compilar e, nunha tab súa, Copilot, coma sempre:

   ```powershell
   .\target\release\meiga.exe
   ```

   Escribe `ola`, preme Maiús+Intro e escribe `que tal`.

   **Resultado esperado:** `que tal` sae noutra liña da mesma mensaxe, e a mensaxe non se envía. Con Intro, si.

5. **En PowerShell, coma antes.** Sae de Copilot. No *prompt*, escribe `1`, preme Maiús+Intro, escribe `2` e preme Intro.

   **Resultado esperado:** Maiús+Intro abre unha segunda liña, e Intro executa as dúas: saen `1` e `2`.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 381 probas e a ignorada (no M9, 1 359). |
| As teclas, desde a xanela | As 28 de antes no teclado estadounidense e as 38 no español; e co protocolo, 20 e 22. Co meiga de antes, a comprobación falla na parte do protocolo. |
| Copilot CLI | Unha sonda abriuno no ConPTY de meiga e escribiulle as teclas do protocolo: con Maiús+Intro e Alt+Intro mete un salto de liña; con Intro, envía; e as frechas, Inicio, Fin, Esc, Ctrl+C e as do teclado numérico fan o de sempre. |
| WSL | Un script de bash pide o protocolo e recibe Maiús+Intro coma `ESC [ 13 ; 2 u`. |
| As shells | PowerShell 7, Windows PowerShell, cmd e bash voltan ler ben as teclas despois dun programa que deixou o protocolo activo. |
| Mutantes | `cargo mutants --in-diff` nas liñas que cambian: 177. As probas collen 169; 5 non compilan; 2 son equivalentes, porque cambian `|` por `^` onde os dous lados nunca teñen un bit en común; e o de `Tab::cancel_line` só corre cunha xanela: cólleo `check-explorer.ps1`, coma antes. |
| Cobertura | Das 534 liñas de Rust que cambian, as probas corren todas menos unha, a de `Tab::cancel_line`. |
| O tamaño de `meiga.exe` | 2,5 KB máis. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- **As outras catro melloras do protocolo,** coma saber cando sobe unha tecla, se algún programa que uses as precisa.
- O demais segue coma na [9.5](9.5-informe.md#pendente).

## Seguinte paso

As outras melloras que pediches o mesmo día: a configuración, cunha roda dentada; escoller o tema, cun tema claro e un botón para cambiar; un sinal na tab mentres un programa traballa; e as tabs en vertical.

# ADR 0065 · O protocolo de teclado de kitty

- **Estado:** Aceptado
- **Data:** 2026-12-31
- **Relacionados:** [ADR 0004](0004-conpty-empaquetado.md), [ADR 0012](0012-fachada-do-terminal.md), [ADR 0014](0014-o-teclado.md), [ADR 0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md), [ADR 0033](0033-a-integracion-de-powershell.md), [ADR 0034](0034-a-integracion-de-cmd.md), [ADR 0035](0035-a-integracion-de-bash.md)

Pedíchelo ti, o 2026-12-31: que Maiús+Intro meta un salto de liña en Copilot CLI, coma no Windows Terminal, en vez de enviar a mensaxe. As decisións son da sesión.

## Contexto

- **Maiús+Intro era o mesmo ca Intro para moitos programas.** meiga dille ao ConPTY que tecla é, co win32-input-mode ([ADR 0014](0014-o-teclado.md)), e PSReadLine, que le os eventos da consola, xa as distingue. Pero Copilot CLI, coma os programas feitos para Unix, le texto: o ConPTY convértelle cada tecla no que enviaría un terminal VT, e nun terminal VT as dúas son `\r`. Medido cunha sonda no ConPTY que leva meiga: Alt+Intro é `ESC \r`, e Ctrl+Intro, `\n`.
- **O protocolo de teclado de kitty resólveo.** Un programa pídelle ao terminal que as teclas que non escriben texto, ou que se premen con Ctrl ou Alt, vaian co seu código e coas súas modificadoras: Maiús+Intro é `CSI 13;2u`. Ten cinco melloras, cada unha un bit, e catro peticións: preguntar cales están activas, cambialas, gardalas e devolvelas. Téñeno Ghostty, WezTerm, foot, Alacritty ou iTerm2, e úsano Vim, Neovim, Helix, Yazi, fish ou nushell.
- **Copilot CLI pregunta por el ao arrancar, e meiga non contestaba.** Sen el, a súa documentación dá outras teclas, coma Alt+Intro, ou a orde `/terminal-setup`, que engade un atallo á configuración dalgúns terminais.
- **O ConPTY non o fala, pero déixao pasar.** O [ADR 0014](0014-o-teclado.md) descartárao porque non o fala. Medido: as peticións do programa chegan a meiga tal cal, as respostas chéganlle en orde, e as teclas que escribe meiga chegan sen cambios a un programa que le texto, tamén a un de WSL. O Windows Terminal faino así desde a 1.25.
- **Un programa que le os eventos da consola non o entende.** Se outro remata sen apagalo, porque fallou ou porque o pecharon, PSReadLine e cmd reciben `ESC [99;5u`, carácter a carácter, en vez de Ctrl+C.
- **`alacritty_terminal` 0.26.0 trae o protocolo, pero con dous fallos.** Despois de `CSI = 1 ; 1 u`, que é o que envía Copilot, contesta que está apagado: a resposta sae das melloras gardadas, e non das activas. E cando se gardan máis das que caben, quita un título gardado en vez dunha delas, e entra en pánico se non hai ningún, coma xa anotara o [ADR 0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md).

## Decisión

1. **O protocolo, para quen o pida.** meiga atende as catro peticións: `CSI ? u` pregunta, `CSI = f ; m u` cambia, `CSI > f u` garda e `CSI < n u` devolve. Mentres ningún programa o pida, as teclas van coma ata agora.
2. **Só a primeira mellora,** *disambiguate escape codes*, a que distingue as teclas. As outras ignóranse, e a resposta a `CSI ? u` só di a que hai: `CSI ? 1 u` ou `CSI ? 0 u`.
3. **Vai antes ca o win32-input-mode,** coma no Windows Terminal: o ConPTY ten ese modo sempre activado, e se fose el diante o protocolo non se usaría nunca.
4. **Que envía cada tecla:**
   - O que escribe unha tecla vai coma texto, tamén con Maiús ou AltGr, cunha tecla morta ou cun IME.
   - Con Ctrl ou Alt, vai `CSI código ; m u`, coas modificadoras en `m` coma no xterm: Ctrl+C é `CSI 99;5u`.
   - Intro, Tab e Retroceso só teñen código con algunha modificadora; soas, envían o de sempre. Esc teno sempre, `CSI 27u`: así, o programa non ten que agardar para saber se empeza unha secuencia.
   - As frechas, F1 e as outras que xa teñen unha secuencia seguen con ela, pero sempre con `CSI`, tamén no modo aplicación. Só cambia F3, `CSI 13~`, porque `CSI R` é tamén como di un terminal onde está o cursor.
   - O teclado numérico, Pausa, Menú e F13–F24 teñen os códigos do protocolo. As modificadoras, as de bloqueo e as de volume, soas, non envían nada.
   - Ctrl+Pausa segue sendo `0x03`: remata un programa aínda que o protocolo estea activo.
5. **O código dunha tecla é o que escribe ela soa.** Dío Windows (`MapVirtualKeyW`), e vai no evento da tecla (`KeyEvent::unshifted`). Nas letras é sempre a latina, así que Ctrl+C funciona tamén nun teclado grego ou cirílico.
6. **As melloras lévaas meiga, e non `alacritty_terminal`:** as da pantalla principal e as da alternativa, cada unha con ata 31 gardadas. As da alternativa bórranse cando o programa sae dela, coma no Windows Terminal; e todas, con `ESC c` e ao reiniciar a tab.
7. **Cada *prompt* apágao.** A integración de PowerShell, a de cmd e a de bash escriben `CSI = 0 u` antes das súas marcas: a shell volta ler as teclas coma sempre aínda que un programa o deixase activo. Só cambia as melloras activas; as gardadas son de quen as gardou.

Isto concreta o [ADR 0012](0012-fachada-do-terminal.md), que deixaba fóra o protocolo (decisión 9); o [ADR 0014](0014-o-teclado.md), que o descartaba, e que enviaba todas as teclas en win32-input-mode (decisión 7); e o [ADR 0033](0033-a-integracion-de-powershell.md), o [ADR 0034](0034-a-integracion-de-cmd.md) e o [ADR 0035](0035-a-integracion-de-bash.md), no que escribe cada *prompt*. No 0034 cambia ademais a decisión 3: un `PROMPT` con todas as marcas, coma a receita completa do Windows Terminal, xa non queda tal cal, porque lle falta `$E[=0u`.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Un atallo, coma o que engade `/terminal-setup`: Maiús+Intro envía `ESC \r` | Só arranxa unha tecla, e para todos os programas: PSReadLine, que xa distingue Maiús+Intro, recibiría Alt+Intro. |
| `modifyOtherKeys`, de xterm, que Copilot tamén pide | Non ten como gardar e devolver o que había. O Windows Terminal 1.25 tampouco o ten. |
| Todas as melloras do protocolo | Non fan falta para distinguir as teclas, e cada unha ten as súas regras. Un programa sabe pola resposta cales hai, así que se poden engadir despois. |
| A implementación de `alacritty_terminal` | Os dous fallos do contexto. |
| Que o terminal o apague ao ver as marcas do *prompt*, sen tocar os scripts | Unha shell que si o usa, coma nushell, actívao ao redor das súas marcas: meiga apagaríallo. |
| O carácter da distribución coma código, coma a especificación e o Windows Terminal | Nun teclado cirílico, Ctrl+C sería `CSI 1089;5u`, e moitos programas só miran o 99. A especificación dá a letra latina noutra mellora, que habería que ter tamén. |
| Dicir en `m` se están activos Bloq Maiús e Bloq Num, coma a especificación | Con Bloq Num, unha frecha sería `CSI 1;129A`, e o `readline` de Node non a entende. Alacritty tampouco o di. |

## Consecuencias

**Positivas:**

- Maiús+Intro mete un salto de liña en Copilot CLI sen configurar nada, e as teclas distínguense en calquera programa que pida o protocolo, de Windows ou de WSL. En Copilot, ademais, Ctrl+Intro pon a mensaxe na cola.
- PowerShell, cmd e bash len as teclas coma antes: non o piden.
- `check-keyboard.ps1` comproba na CI, desde a xanela ata un programa, 22 teclas co protocolo no teclado español e 20 no estadounidense, ademais das que xa miraba.
- `meiga.exe` só medra 2,5 KB, e o protocolo non custa nada mentres non se preme unha tecla.

**Negativas e riscos:**

- Sen a integración da shell, un programa que remata sen apagalo déixao activo, e na shell Ctrl+C e Esc non funcionan. O texto, Intro, Tab e Retroceso si: pódese escribir `reset`, en bash, ou reiniciar a tab.
- Un programa que activou o protocolo e lanza, sen apagalo, outro que le os eventos da consola dálle as teclas coma texto. Pasa igual no Windows Terminal.
- meiga sepárase da especificación en dúas cousas: o código das letras é sempre o latino, e non di se están activos Bloq Maiús e Bloq Num.
- Un programa que pida as outras melloras, coma saber cando sobe unha tecla, non as ten.

## Referencias

- [A especificación do protocolo](https://sw.kovidgoyal.net/kitty/keyboard-protocol/): [as melloras](https://sw.kovidgoyal.net/kitty/keyboard-protocol/#progressive-enhancement), [*Disambiguate escape codes*](https://sw.kovidgoyal.net/kitty/keyboard-protocol/#disambiguate-escape-codes) e [como saber se o terminal o ten](https://sw.kovidgoyal.net/kitty/keyboard-protocol/#detection-of-support-for-this-protocol).
- Windows Terminal v1.25.3551.0, `terminalInput.cpp`: [o protocolo antes ca o win32-input-mode](https://github.com/microsoft/terminal/blob/v1.25.3551.0/src/terminal/input/terminalInput.cpp#L226-L234), [ao saír da pantalla alternativa](https://github.com/microsoft/terminal/blob/v1.25.3551.0/src/terminal/input/terminalInput.cpp#L37-L46) e [F3](https://github.com/microsoft/terminal/blob/v1.25.3551.0/src/terminal/input/terminalInput.cpp#L999-L1005).
- `alacritty_terminal` 0.26.0: [a resposta](https://github.com/alacritty/alacritty/blob/alacritty_terminal_v0.26.0/alacritty_terminal/src/term/mod.rs#L1275-L1285) e [gardar cando non cabe](https://github.com/alacritty/alacritty/blob/alacritty_terminal_v0.26.0/alacritty_terminal/src/term/mod.rs#L1287-L1302).
- Copilot CLI: [os atallos e `/terminal-setup`](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-command-reference).
- Microsoft Learn: [`MapVirtualKeyW`](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-mapvirtualkeyw).
- Tecnoloxías: [As teclas no terminal](../tecnoloxias.md#42-as-teclas-no-terminal-win32-input-mode-e-vt) e [O protocolo de teclado de kitty](../tecnoloxias.md#99-o-protocolo-de-teclado-de-kitty).
- Código › meiga-core: [`input/kitty.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcinputkittyrs) e [`term/keyboard.rs`](../codigo/meiga-core.md#cratesmeiga-coresrctermkeyboardrs).

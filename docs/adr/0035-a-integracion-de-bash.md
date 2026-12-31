# ADR 0035 · A integración de bash

- **Estado:** Aceptado; concretado polos [ADR 0041](0041-as-accions-do-explorador.md), [ADR 0042](0042-as-rutas-de-wsl.md) e [ADR 0065](0065-o-protocolo-de-teclado-de-kitty.md)
- **Data:** 2026-11-30
- **Relacionados:** [ADR 0007](0007-integracion-coa-shell.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0032](0032-o-escaner-osc.md), [ADR 0033](0033-a-integracion-de-powershell.md), [ADR 0034](0034-a-integracion-de-cmd.md)

## Contexto

- **O que pide o plan.** A subfase 4.4 fai a parte de bash en WSL do [ADR 0007](0007-integracion-coa-shell.md): `meiga.bash`, con OSC 7 e 133, e un instalador opcional que engade unha liña ao `~/.bashrc`, só se o usuario o acepta; feito cando o cartafol se actualiza en Ubuntu. A 4.5 necesitará tamén o estado do *prompt* e o código de saída de cada tab.
- **O que había.** O perfil de cada distribución de WSL que atopa meiga ([ADR 0022](0022-os-perfis-e-a-configuracion.md)) lanza `wsl.exe --cd "~" -d <distribución>`; todas as tabs levan o mesmo contorno, con `TERM_PROGRAM`, `TERM_PROGRAM_VERSION` e `COLORTERM` tamén en `WSLENV`. O escáner da 4.1 ([ADR 0032](0032-o-escaner-osc.md)) le OSC 7 de calquera equipo e as marcas de OSC 133, co código de D. A 4.2 escribe `meiga.ps1` en `%LOCALAPPDATA%\meiga` ([ADR 0033](0033-a-integracion-de-powershell.md)), e a clave `shell_integration` apaga a integración de PowerShell e a de cmd ([ADR 0034](0034-a-integracion-de-cmd.md)).
- **O que se atopou,** co bash 5.2 de Ubuntu 24.04 en WSL2, no ConPTY de meiga:
  - `wsl.exe` sen orde arranca a shell do usuario coma shell de *login* (`-bash`), que le o `~/.profile`; e o de Ubuntu le o `~/.bashrc`. Un `~/.bash_profile` ou un `~/.bash_login` leríanse no seu lugar;
  - `WSLENV` con `/p` traduce unha ruta de Windows a unha de Linux, `C:\Users\ana\…` a `/mnt/c/Users/ana/…`, tamén con espazos, comiñas e acentos; se a unidade non está montada, WSL non pasa a variábel;
  - OSC 7 e 133 pasan polo ConPTY tal cal, e o terminal de meiga le o cartafol, tamén con espazos, acentos, `%`, `#`, `?` e caracteres de control codificados, e as marcas;
  - desde bash 5.1, o `PROMPT_COMMAND` pode ser unha lista, e bash dálle a cada elemento o `$?`, o `PIPESTATUS` e o `$_` da última orde, aínda que o elemento anterior os cambie; e o `PS1` tamén ve o `$?` de verdade;
  - `PS0`, desde bash 4.4, sae despois de ler unha orde e antes de executala, e só entón sobe o número de orde, `\#`: nin despois dunha liña baleira, nin dun comentario, nin de Ctrl+C, nin dun erro de sintaxe. En `PS0`, `\[` e `\]` escriben os bytes 0x01 e 0x02;
  - ler o script desde o disco de Windows (`/mnt/c`, por 9p) fai que bash arranque un 11 % máis tarde, e unha tab de WSL enteira, un 3 %; desde o disco de Linux, bash arrancaría só un 3 % máis tarde. Cada *prompt* non lanza ningún proceso;
  - Git Bash é bash 5.3, cos seus cartafoles (`/c/Users/…`), e alí cada `$(…)` crea un proceso, que é lento.
- **O que se atopou despois,** ao probalo e na revisión independente:
  - `sh` (dash) que executa o script sae en silencio co 0 no `return` de fóra dunha función: agora di que se execute con bash;
  - `PS0` remataba coa barra invertida do ESC `\` da marca C, e bash, ao expandilo, escapaba con ela o `$` do que outra ferramenta engade despois, coma o gancho de bash-preexec (o de atuin), que deixaba de funcionar: C remata agora en BEL;
  - en musl, coma en Alpine, `printf` dá os bytes desde 0x80 da súa localización C coma 0xDF80–0xDFFF, e o cartafol saía coma `%DFC3`, que meiga non le: agora colle só o byte;
  - a marca A tamén remataba nesa barra invertida, e sen edición de liña (`bash --noediting`, `set +o emacs` ou a shell de Emacs), onde bash quita `\[` e `\]`, xuntábase co principio do *prompt* do usuario: con `\W`, nun cartafol chamado coma unha orde, `$(…)`, coma pode vir nun repositorio clonado, o `$` que bash escapa deixaba de estar escapado, e a orde corría en cada *prompt*. A e B rematan agora tamén en BEL.
- **As referencias** ([Tecnoloxías › A integración de bash noutros programas](../tecnoloxias.md#71-a-integración-de-bash-noutros-programas)): VS Code inxecta o seu script no bash que lanza el, pero non nos perfís de `wsl.exe` de Windows, e manda o cartafol coa súa propia OSC 633; o Windows Terminal dá unha receita para o `~/.bashrc`, sen o cartafol, e ignora OSC 7; WezTerm, kitty e Ghostty integran bash en Linux, kitty e Ghostty inxectándoo, e cun esquema propio no OSC 7; iTerm2 engade unha liña ao rc despois de «Continue»; starship e oh-my-posh reescriben o `PS1` en cada *prompt*.

## Decisión

1. **A entrega** (decidido contigo): meiga leva `shell-integration/meiga.bash` dentro e escríbeo en `%LOCALAPPDATA%\meiga\meiga.bash` ao arrancar, coma `meiga.ps1`, e pon no contorno das tabs `MEIGA_BASH`, coa súa ruta, e `MEIGA_BASH/p` en `WSLENV`, para que WSL a traduza a Linux. A liña do `~/.bashrc` é `if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga`: fóra de meiga non fai nada, e carga sempre o script da versión de meiga que corre.
2. **O instalador** (decidido contigo): o propio script, executado: nunha tab de WSL de meiga, `bash "$MEIGA_BASH"` mostra a liña e pregunta `Add it? [y/N]`; só cunha resposta que empeza por «y», coma «y» ou «yes», a engade, ao final do `~/.bashrc`, nunha liña propia, e unha vez: se xa está, dio e non fai nada. Avisa se un `~/.bash_profile` ou un `~/.bash_login` non le o `~/.bashrc`, e se bash é máis vello ca o 5.1. A xanela de meiga non cambia.
3. **As marcas** (decidido contigo): OSC 7 e 133 A, B, C e D co código, coma PowerShell. Un elemento ao final do `PROMPT_COMMAND` escribe D co `$?` só se bash executou unha orde, porque subiu o número de orde, e o cartafol, `file://<equipo><cartafol>`, co equipo e o cartafol codificados byte a byte, todo menos as letras e os díxitos de ASCII e `/ . _ ~ -`; e pon A e B arredor do `PS1`, se aínda non as ten, e outra vez cada vez que un tema o reescribe, e C ao final de `PS0`, sen `\[ \]`. Estas tres rematan en BEL, porque bash expande o `PS1` e o `PS0`, e a barra invertida de ST escaparía o que vai detrás; D e o cartafol, que escribe `printf`, en ST. Non lanza ningún proceso.
4. **Git Bash** (decidido contigo): só o bash de Linux, coma di o plan; en Git Bash o script non fai nada, e o instalador non cambia nada.
5. **A versión mínima** (decidido contigo): bash 5.1, co `PROMPT_COMMAND` en lista, onde o elemento de meiga vai ao final sen que os outros perdan o `$?`, o `PIPESTATUS` nin o `$_`. Nun bash máis vello, o script non fai nada.
6. **Que tabs levan `MEIGA_BASH`** (decidido contigo): todas, no contorno común, coma `TERM_PROGRAM`: un `wsl` aberto desde unha tab de PowerShell ou de cmd tamén ten a integración. O de outro meiga, desde cuxa tab se arrancou este, dá paso ao seu, coas súas marcas en `WSLENV`.
7. **Como se apaga** (decidido contigo): `shell_integration = false` en `config.toml`, coma as outras: meiga non escribe os scripts nin pon `MEIGA_BASH`, e quita o que herdou, tamén de `WSLENV`. A liña do `~/.bashrc` non fai nada entón.
8. **As probas** (presentado contigo): as unitarias, do contorno, dos dous scripts e do que fai `Shells`; dúas de integración co bash de WSL de verdade no ConPTY de meiga, que se saltan sen WSL; `tools/check-bash.ps1`, que corre bash interactivas de verdade co script, en WSL en local e no bash de Linux na CI, despois de ShellCheck; e `check-shell.ps1`, co script, o contorno das tabs e, con WSL, unha tab de WSL.

Isto concreta o [ADR 0007](0007-integracion-coa-shell.md) (`meiga.bash`, con OSC 7 e 133, e a liña do `~/.bashrc`) e o [ADR 0022](0022-os-perfis-e-a-configuracion.md) (o contorno das tabs, con `MEIGA_BASH`, e a clave `shell_integration`, que apaga tamén isto).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Copiar o script dentro de Linux, ao instalar | Decidido contigo: bash arrancaría máis cedo, pero cada distribución tería a súa copia, que quedaría vella cando meiga cambie o script, se non se actualiza soa. |
| Lanzar bash co script sen tocar o `~/.bashrc`, coma VS Code (`--init-file`) ou kitty e Ghostty (`ENV` en modo POSIX) | Decidido contigo: cambia a liña de ordes do perfil, ten que imitar o arranque de *login* e forza bash aínda que a shell do usuario sexa outra; e o plan pedía a liña. |
| Unha opción da liña de ordes de meiga, ou unha entrada no menú dunha tab de WSL, para instalar | Decidido contigo: o script xa o fai, sen máis código na xanela, e ve o `~/.bashrc` desde dentro. |
| Ademais, OSC 9;9 coa ruta de Windows (`wslpath -w`) | Decidido contigo: un proceso en cada *prompt*, e meiga xa le OSC 7. |
| Tamén Git Bash, co cartafol coma `file://<equipo>/C:/…` | Decidido contigo: queda para despois; o plan pedía bash en WSL. |
| bash 4.4, cun `PROMPT_COMMAND` de texto | Decidido contigo: meiga tería que ir primeiro e repoñer o `$?` e o `$_`, o `PIPESTATUS` perderíase, e é outro camiño que a CI non proba cun bash de verdade. |
| `MEIGA_BASH` só nas tabs de `wsl.exe`, coma o `PROMPT` de cmd | Decidido contigo: un `wsl` desde outra tab non se integraría. |
| Un interruptor propio para bash | Decidido contigo: un só, para as tres shells. |
| A trampa DEBUG ou bash-preexec para C, coma VS Code e WezTerm | Cambian as trampas e o historial do usuario (bash-preexec quita `ignorespace`); `PS0` chega desde bash 4.4. |
| D en cada *prompt*, coma kitty | Diría que acabou unha orde despois dunha liña baleira ou de Ctrl+C. |
| `\[ \]` arredor de C en `PS0`, coma a receita do Windows Terminal | En `PS0`, bash escríbeos coma 0x01 e 0x02. |

## Consecuencias

**Positivas:**

- bash en WSL di o seu cartafol, onde empeza e remata o seu *prompt*, e o código de cada orde, sen cambiar o seu *prompt* nin a liña de ordes da tab, e co `PROMPT_COMMAND` e os temas do usuario intactos.
- A 4.5 xa ten de bash o cartafol, o estado do *prompt* e o código de saída.
- Fóra de meiga, ou coa integración apagada, a liña do `~/.bashrc` non fai nada.

**Negativas e riscos:**

- bash arranca un 11 % máis tarde, ao ler o script polo disco de Windows: un 3 % dunha tab de WSL.
- A liña instálase en cada distribución, e o usuario ten que executar o instalador nela. Un `~/.bash_profile` que non le o `~/.bashrc` deixa a liña sen efecto nas tabs de WSL (o instalador avísao).
- Un `sudo -i` ou un `su -` borran o contorno, e a shell de root non ten a integración; tampouco unha sesión de SSH.
- O que escriba o `PROMPT_COMMAND` do usuario sae antes do D de meiga, coma parte da saída da orde. Outro programa que escriba as súas propias marcas 133 duplicaríaas.
- Sen bash 5.1, nin en Git Bash, nada: o cartafol do Git Bash queda para despois.
- Todos os programas das tabs levan `MEIGA_BASH` no contorno, aínda que só o usa bash.
- `meiga.exe` medra 8 704 bytes, ata 996 864, co script dentro.

## Referencias

- bash 5.3: [o `PROMPT_COMMAND` en lista](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/NEWS#L468-L471), [cada elemento co seu estado](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/parse.y#L3010-L3023), [`PS0`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/eval.c#L147-L175) e [`\[ \]`](https://github.com/GitMirroring/bash/blob/9c465866b7d849378369ef700cbe2965aa9691e3/lib/readline/readline.h#L906-L909).
- WSL 3.0.5: [a shell de *login*](https://github.com/microsoft/WSL/blob/3.0.5/src/windows/common/WslClient.cpp#L1822-L1857) e [`WSLENV`](https://github.com/microsoft/WSL/blob/3.0.5/src/linux/init/util.cpp#L2219-L2283).
- Ubuntu: [o `~/.profile`](https://git.launchpad.net/ubuntu/+source/bash/tree/debian/skel.profile?id=969bbeea7f844257b90ce15bffec2f6fab7b5465#n1) e [o `~/.bashrc`](https://git.launchpad.net/ubuntu/+source/bash/tree/debian/skel.bashrc?id=969bbeea7f844257b90ce15bffec2f6fab7b5465#n59).
- VS Code 1.148: [a inxección](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/platform/terminal/node/terminalEnvironment.ts#L124-L160) e [o script de bash](https://github.com/microsoft/vscode/blob/1.148.0/src/vs/workbench/contrib/terminal/common/scripts/shellIntegration-bash.sh#L429-L494).
- Windows Terminal: [a receita de bash](https://github.com/MicrosoftDocs/terminal/blob/d70676da9338424cb266b85dff37289373eb04a1/TerminalDocs/tutorials/shell-integration.md#L217-L292) e [OSC 7, ignorado na v1.25](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/terminal/parser/OutputStateMachineEngine.cpp#L867-L870).
- bash-preexec 0.7.0: [o gancho en `PS0` e `ignorespace`](https://github.com/rcaloras/bash-preexec/blob/0.7.0/bash-preexec.sh#L89-L100).
- [Tecnoloxías › A integración de bash noutros programas](../tecnoloxias.md#71-a-integración-de-bash-noutros-programas).
- [Código › `shell-integration`](../codigo/shell-integration.md), [meiga › `integration.rs`](../codigo/meiga.md#cratesmeigasrcintegrationrs) e [meiga-win › `tests/wsl.rs`](../codigo/meiga-win.md#cratesmeiga-wintestswslrs).
- [Subfases › 4.4 · bash en WSL](../subfases/4.4-bash.md).

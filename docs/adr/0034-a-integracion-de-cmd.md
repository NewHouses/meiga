# ADR 0034 · A integración de cmd

- **Estado:** Aceptado; concretado polos [ADR 0041](0041-as-accions-do-explorador.md) e [ADR 0065](0065-o-protocolo-de-teclado-de-kitty.md)
- **Data:** 2026-11-29
- **Relacionados:** [ADR 0007](0007-integracion-coa-shell.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0032](0032-o-escaner-osc.md), [ADR 0033](0033-a-integracion-de-powershell.md)

## Contexto

- **O que pide o plan.** A subfase 4.3 fai a parte de cmd do [ADR 0007](0007-integracion-coa-shell.md): a variábel `PROMPT`, con OSC 9;9; feito cando o cartafol se actualiza ao facer `cd` en cmd. Pero o [ADR 0007](0007-integracion-coa-shell.md) promete tamén o estado do *prompt* nas catro shells, e a 4.5 necesítao: confirmar ao pechar unha tab cun comando en execución, e o `cd` seguro do explorador, só no *prompt*.
- **O que había.** O perfil de cmd que atopa meiga ([ADR 0022](0022-os-perfis-e-a-configuracion.md)) lanza `cmd.exe` só, e todas as tabs levan o mesmo contorno. O escáner da 4.1 ([ADR 0032](0032-o-escaner-osc.md)) xa le o cartafol e as marcas, e a 4.2 trouxo a integración de PowerShell e a clave `shell_integration` ([ADR 0033](0033-a-integracion-de-powershell.md)).
- **O que se atopou,** co cmd de Windows 11 no ConPTY de meiga:
  - cmd colle `PROMPT` do seu contorno ao arrancar, e expande os seus códigos en cada *prompt*: `$E` é o ESC, `$P` o cartafol, `$G` o `>`, `$_` un salto de liña e `$$` un `$`, en maiúsculas ou en minúsculas. Sen `PROMPT`, ou cun baleiro, pon `$P$G`, e defíneo no seu contorno;
  - as secuencias pasan polo ConPTY tal cal, e o terminal de meiga colle o cartafol despois de `cd`, `cd /d`, `pushd` e `popd`, tamén nun cartafol con `‘á’ ; $ % ^ ( ) !`; `chcp` non cambia nada, porque cmd escribe o *prompt* en Unicode;
  - cmd non pode dicir o código de saída dunha orde: expande as variábeis do `PROMPT` ao gardalo, non en cada *prompt*, e `%ERRORLEVEL%` queda tal cal. Tampouco ten onde escribir C: non hai ningún gancho antes de cada orde;
  - un lote con `echo on` mostra o *prompt* antes de cada liña, coas súas marcas: o cartafol segue o lote, pero cada liña parece un *prompt*; e redirixido a un arquivo, as secuencias quedan nel, coa ruta na páxina de códigos OEM. Con `echo off`, non hai ningún *prompt*;
  - `cmd /k <script>` non mostra a cabeceira de cmd («Microsoft Windows [Version…]»), e o título da consola leva un intre o nome do script;
  - mentres corre cada orde, cmd pon o título da consola en «`<título> - <orde>`», que o ConPTY manda coma OSC 0.
- **O que se atopou despois,** documentando o código: un `PROMPT` que só escribe o cartafol, coma a receita do Windows Terminal para el, `$e]9;9;$P$e\$P$G`, que o seu titorial manda gardar para sempre con `setx PROMPT`, quedaba como estaba, sen A nin B; e `$+` e ``, a fondura de `pushd` e o nome remoto da unidade, poden non escribir nada.
- **As referencias** ([Tecnoloxías › A integración de cmd noutros programas](../tecnoloxias.md#70-a-integración-de-cmd-noutros-programas)): o Windows Terminal non inxecta nada en cmd, e dá receitas para que as poña o usuario, `$e]9;9;$P$e\` diante do seu `PROMPT`, e D, A, 9;9 e B, con D sen código; o seu analizador de 9;9 corta a ruta no primeiro `;`, e para as shells sen C pode tomar o Intro coma o principio da saída (`autoMarkPrompts`). ConEmu atopa o cartafol de cmd cunha DLL dentro del. Clink, outra DLL, escribe el o *prompt*: as catro marcas, co código en D, que pide cunha orde agochada, pero só no Windows Terminal ou se o usuario as acende, e escribe o seu D xusto antes do *prompt*. WezTerm pon un `PROMPT` no contorno de todos os programas, con OSC 7. VS Code e Warp non integran cmd.

## Decisión

1. **As marcas** (decidido contigo): A, o cartafol, con OSC 9;9 e `$P` entre comiñas, o *prompt* do usuario e B: `$E]133;A$E\$E]9;9;"$P"$E\`, o *prompt*, e `$E]133;B$E\`. Todas rematan en ST. Sen D nin C: cmd non sabe o código dunha orde nin cando empeza; e un D sen código borraríalle o seu a Clink. Amplía o que pedía o plan, só 9;9, co estado do *prompt* que promete o [ADR 0007](0007-integracion-coa-shell.md).
2. **Onde vai** (decidido contigo): no contorno das tabs cuxo programa é cmd, `cmd` ou `cmd.exe`, en calquera cartafol, en maiúsculas ou en minúsculas, e con calquera argumento, tamén o programa da liña de ordes de meiga, coma `meiga cmd`: cmd só o usa para o seu *prompt*. A liña de ordes non cambia, e as outras tabs non o levan. Os programas que lanza a tab herdano: un cmd dentro dela tamén di o seu cartafol.
3. **O `PROMPT` do usuario** (decidido contigo): o do contorno de meiga, ou `$P$G` se non hai ningún, coas marcas que aínda non escribe, coma fai Clink co seu *prompt*: A, se non escribe `133;A`; o cartafol con 9;9, se non escribe nin 9;9 nin OSC 7; e B, se non escribe `133;B`. Vese igual, e o que xa escribe non se repite. Un que as escribe todas, coma o dun meiga arrancado desde unha tab de cmd ou a receita completa do Windows Terminal, queda como está. Ao principio, calquera que escribise OSC 7, 9;9 ou 133 quedaba como estaba; cambiouse contigo despois de atopar, documentando o código, que así a receita do cartafol do Windows Terminal quedaba sen as marcas do *prompt*. Para saber o que escribe, `$+` e `$M`, que poden non escribir nada, non contan.
4. **Como se apaga** (decidido contigo): `shell_integration = false` en `config.toml`, coma a de PowerShell.
5. **As probas** (presentado contigo): as unitarias, do `PROMPT`, das marcas que lle faltan, de que programas o levan, do que fai `Shells` co do seu contorno e de que dá cada maneira de abrir unha tab; a da sesión, que o pon no contorno de cmd; seis de integración, co cmd de verdade no ConPTY de meiga, tamén coa receita do cartafol do Windows Terminal e cun script que engade texto ao `PROMPT`, coma o dun contorno virtual de Python; e `check-shell.ps1`, con tres arranques de cmd e as tabs de PowerShell sen o `PROMPT`.

Isto concreta o [ADR 0007](0007-integracion-coa-shell.md) (o `PROMPT` de cmd, agora tamén coas marcas do *prompt*) e o [ADR 0022](0022-os-perfis-e-a-configuracion.md) (o contorno das tabs de cmd, e a clave `shell_integration`, que apaga tamén isto).

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Só 9;9, coma dicía o plan | Decidido contigo: a 4.5 necesita o estado do *prompt* de cmd, e as marcas non custan nada. |
| A receita do Windows Terminal: D, A, 9;9 e B | Decidido contigo: D sempre sen código, e borraríalle o código a Clink. |
| O `PROMPT` no contorno de todas as tabs, coma WezTerm | Decidido contigo: un cmd lanzado desde PowerShell tamén diría o seu cartafol, pero todos os programas levarían o `PROMPT`, e un lote con `echo on` lanzado desde calquera tab, as secuencias. |
| `cmd /k` cun script, coma ConEmu e Cmder | Decidido contigo: envolvería tamén o *prompt* que deixa un AutoRun, pero quita a cabeceira de cmd, fai pestanexar o título e só vale para cmd sen argumentos. |
| Substituír o `PROMPT` do usuario por `$P$G` coas marcas | Decidido contigo: perdería o seu *prompt*. |
| Envolver sempre, tamén un `PROMPT` que xa ten marcas | Repetiríanse, e cada meiga arrancado desde unha tab de cmd engadiría outras. |
| Deixar como está calquera `PROMPT` que xa escriba OSC 7, 9;9 ou 133 | Decidido contigo, despois de atopalo documentando o código: a receita do cartafol do Windows Terminal quedaría sen as marcas do *prompt*, que necesita a 4.5. |
| Un interruptor propio para cmd | Decidido contigo: un só, para as dúas shells. |
| O código en D, cun `%ERRORLEVEL%` no `PROMPT` | cmd expande as variábeis ao gardar o `PROMPT`, non en cada *prompt*. |
| Inxectar Clink, coma Cmder | Unha DLL dentro de cmd, que cambia como le as ordes, e un programa máis no paquete. |

## Consecuencias

**Positivas:**

- cmd di o seu cartafol, e onde empeza e remata o seu *prompt*, sen tocar nada do usuario: o seu *prompt* vese igual, e a liña de ordes da tab non cambia.
- A 4.5 xa ten de cmd o cartafol e o estado do *prompt*.
- Non custa nada ao arrancar: nin arquivos nin procesos.

**Negativas e riscos:**

- Sen o código de saída nin C: a 4.5 terá que deducir cando corre unha orde, coma o Windows Terminal co Intro despois de B, ou co título que pon cmd. Con Clink e `clink set terminal.shell_integration on`, Clink dá C e D co código.
- Un AutoRun que cambie o *prompt*, un `prompt` ou un `set PROMPT=` na tab, ou un *prompt* de Clink (oh-my-posh, starship, flexprompt) substitúen o `PROMPT` de meiga: sen as marcas, meiga non sabe o cartafol. Mitigación: o documento da subfase explica como conservalas.
- Un lote con `echo on` fai un *prompt* por liña, e as marcas din que cada liña é un *prompt*; redirixido a un arquivo, as secuencias quedan nel.
- Con `echo off`, cmd non mostra o *prompt*: non hai marcas ata `echo on`.
- Os programas que lanza unha tab de cmd levan o `PROMPT` no contorno, aínda que só o usa cmd.
- `meiga.exe` medra 4 096 bytes, ata 988 160.

## Referencias

- Windows Terminal: [a receita das marcas para cmd](https://github.com/MicrosoftDocs/terminal/blob/c341a6362f9f0346a17ecc5e1e74d2cd9372c8f9/TerminalDocs/tutorials/shell-integration.md#L197-L216), [a do cartafol](https://github.com/MicrosoftDocs/terminal/blob/c341a6362f9f0346a17ecc5e1e74d2cd9372c8f9/TerminalDocs/tutorials/new-tab-same-directory.md#L33-L49), [o perfil de cmd](https://github.com/microsoft/terminal/blob/9a8127f201b7ef2c38e32280b9a72bf35db53d00/src/cascadia/TerminalSettingsModel/defaults.json#L45-L50), [OSC 9;9](https://github.com/microsoft/terminal/blob/9a8127f201b7ef2c38e32280b9a72bf35db53d00/src/terminal/adapter/adaptDispatch.cpp#L3569-L3632) e [`autoMarkPrompts`](https://github.com/microsoft/terminal/blob/9a8127f201b7ef2c38e32280b9a72bf35db53d00/src/cascadia/TerminalCore/Terminal.cpp#L745-L775).
- Clink v1.9.37: [o *prompt*](https://github.com/chrisant996/clink/blob/v1.9.37/clink/app/scripts/prompt.lua#L240-L253), [C e D](https://github.com/chrisant996/clink/blob/v1.9.37/clink/lib/src/rl/rl_module.cpp#L556-L589), [D antes do *prompt*](https://github.com/chrisant996/clink/blob/v1.9.37/clink/lib/src/display_readline.cpp#L3302-L3314), [cando as escribe](https://github.com/chrisant996/clink/blob/v1.9.37/clink/terminal/src/win_screen_buffer.cpp#L148-L217) e [o código, cunha orde agochada](https://github.com/chrisant996/clink/blob/v1.9.37/clink/app/src/host/host.cpp#L768-L827).
- WezTerm: [o `PROMPT` de cmd](https://github.com/wezterm/wezterm/blob/9c3ede5f05ba5db43bd53caeca6d7253a18a8a73/docs/shell-integration.md#L99-L112).
- Microsoft: [os códigos de `prompt`](https://github.com/MicrosoftDocs/windowsserverdocs/blob/b640f2cf0c08a765e9281dca814d7e3f379e5a52/WindowsServerDocs/administration/windows-commands/prompt.md#L29-L58), [`cmd`, o AutoRun e `/d`](https://github.com/MicrosoftDocs/windowsserverdocs/blob/b640f2cf0c08a765e9281dca814d7e3f379e5a52/WindowsServerDocs/administration/windows-commands/cmd.md#L25-L40) e [as variábeis, ao ler a orde](https://github.com/MicrosoftDocs/windowsserverdocs/blob/b640f2cf0c08a765e9281dca814d7e3f379e5a52/WindowsServerDocs/administration/windows-commands/cmd.md#L268-L270).
- [Tecnoloxías › A integración de cmd noutros programas](../tecnoloxias.md#70-a-integración-de-cmd-noutros-programas).
- [Código › meiga-core › `shell.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcshellrs) e [meiga-win › `tests/cmd.rs`](../codigo/meiga-win.md#cratesmeiga-wintestscmdrs).
- [Subfases › 4.3 · cmd](../subfases/4.3-cmd.md).

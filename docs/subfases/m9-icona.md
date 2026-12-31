# Mantemento M9 · A icona

> **Entrega:** [PR #87](https://github.com/NewHouses/meiga/pull/87), despois da subfase 9.5: meiga ten a súa icona, a pota da queimada. Vese na barra de tarefas, en Alt+Tab, no Explorador, no escritorio e no README. O `.exe` leva tamén o seu nome e a súa versión.

## Obxectivo

Que meiga se recoñeza. Non tiña ningunha icona, e Windows mostraba na barra de tarefas a dos programas que non a teñen. Pedíchelo ti, cun acceso directo para abrilo cun clic, sen escribir ningunha orde.

- **Feito cando:** a barra de tarefas, Alt+Tab e o acceso directo mostran a icona de meiga; na barra, nítida a cada escala.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `assets/icon/meiga.svg` e `meiga-small.svg` (novos) | O debuxo, e outro máis simple para os tamaños de ata 28 píxeles. | [Código › meiga › `assets/icon/`](../codigo/meiga.md#assetsicon-os-debuxos-e-o-ico) |
| `assets/icon/meiga.ico` e `tools/make-icon.ps1` (novos) | Os dezaoito tamaños, e o script que os fai. | [Código › ferramentas › `make-icon.ps1`](../codigo/ferramentas.md#toolsmake-iconps1) |
| `crates/meiga/build.rs` | Mete no `.exe` a icona, o nome e a versión. | [Código › meiga › `build.rs`](../codigo/meiga.md#cratesmeigabuildrs) |
| `crates/meiga-win/src/icon.rs` (novo) e `src/window.rs` | A icona da xanela, á escala de cada barra de tarefas que lla pide. | [Código › meiga-win › `icon.rs`](../codigo/meiga-win.md#cratesmeiga-winsrciconrs) |
| `tools/check-icon.ps1` (novo) e `.github/workflows/ci.yml` | A comprobación con xanela número 32, tamén na CI, coa pantalla ao 100 % e ao 175 %. | [Código › ferramentas › `check-icon.ps1`](../codigo/ferramentas.md#toolscheck-iconps1) |
| `README.md` | O logo, e como facer un acceso directo. | [README](../../README.md) |
| `docs/adr/0064-a-icona.md` (novo), `docs/tecnoloxias.md` e os índices | As decisións, e como leva Windows as iconas. | [ADR 0064](../adr/0064-a-icona.md) e [Tecnoloxías › §98](../tecnoloxias.md#98-a-icona-e-os-recursos-dun-executábel) |
| `docs/subfases/m8-memoria.md` | Os arranxos do M8 non se lle propoñen a Alacritty. | [M8 › Pendente](m8-memoria.md#pendente) |

## Decisións e alternativas descartadas

O debuxo escolléchelo ti entre tres. O resto está no [ADR 0064](../adr/0064-a-icona.md).

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| A pota da queimada, co `>_` (decidido contigo) | Un chapeu de meiga, só ou no sitio do cursor dun `>_` | Escolléchela ti. |
| Dous debuxos | Un só | A 16 píxeles, o grande non se lía. |
| Os recursos, escritos por `build.rs` | `rc.exe`, cun crate | Unha dependencia menos. |
| A xanela contesta coa icona da escala de quen pregunta | Darlle unha a Windows, coma o Windows Terminal | Con dous monitores a escalas distintas, unha soa non vale para as dúas barras. |
| A grande, de 24 píxeles ao 100 % | De 32, a que di Windows | A barra de tarefas redúcea, e queda algo borrosa. |
| Sen comprimir, as que carga a xanela ata o 200 % | En PNG | Windows cargaría dúas DLL máis en cada meiga aberto. |
| Que o acceso directo o faga quen usa meiga | Que o cree meiga a primeira vez | Un programa que escribe no escritorio sen preguntar molesta. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **O logo.** Despois de integrar o PR, abre o [README](https://github.com/NewHouses/meiga#readme).

   **Resultado esperado:** a pota da queimada, enriba do título.

2. **A CI pasa.** No [PR #87](https://github.com/NewHouses/meiga/pull/87), os cinco *checks* obrigatorios en verde.

### Na túa máquina

3. **A icona de meiga.**

   ```powershell
   .\tools\package.ps1 -NoPgo
   .\tools\check-icon.ps1
   ```

   **Resultado esperado:** tres liñas `OK:`. Unha xanela de meiga ábrese e péchase soa.

4. **Na barra de tarefas.** Abre `.\target\release\meiga.exe` e preme Alt+Tab.

   **Resultado esperado:** a pota da queimada na barra de tarefas e en Alt+Tab.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 359 probas e a ignorada (no M8, 1 355). |
| A comprobación con copias estragadas | Sete copias de `meiga.exe` cun erro feito a propósito: cada unha falla polo seu motivo. |
| A barra de tarefas | En capturas de dous *runners*, un coa barra de Windows 10 e outro coa de Windows 11, ao 100, 125, 150 e 175 %: a icona é a do `.ico`, píxel a píxel. |
| O cambio de escala | Coa xanela aberta, a barra pide a icona outra vez, e mostra a da escala nova. Na de Windows 11, todas as iconas quedan entón desprazadas unha fracción de píxel, tamén as dos outros programas. |
| Alt+Tab e a vista de tarefas | A icona de meiga, nos dous *runners*. |
| Dous monitores, ao 150 e ao 100 % | Cada barra pide a icona cos seus puntos por polgada, e mostra a que lle dá meiga. Na do segundo, Windows 11 escálaa igual, sexa do tamaño que sexa. |
| O acceso directo no escritorio | A icona de meiga, e abre meiga. |
| O arranque | 38,0 ms sen a icona e 38,5 con ela, de mediana, con 120 arranques de cada un, alternados, nun *runner*: a diferenza non se distingue do ruído. |
| A memoria, os *handles* e as DLL | Iguais. |
| O tamaño de `meiga.exe` | 92 KB máis, un 5,5 %. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- Nada novo: segue o da [9.5](9.5-informe.md#pendente).

## Seguinte paso

Ningún decidido. As melloras futuras do plan seguen aí para cando queiras empezar unha.

# Mantemento M9 · A icona

> **Entrega:** [PR #87](https://github.com/NewHouses/meiga/pull/87), despois da subfase 9.5: meiga ten a súa icona, a pota da queimada. Vese na barra de tarefas, en Alt+Tab, no Explorador, no escritorio e no README. O `.exe` leva tamén o seu nome e a súa versión.

## Obxectivo

Que meiga se recoñeza. Non tiña ningunha icona, e Windows mostraba na barra de tarefas a dos programas que non a teñen. Pedíchelo ti, cun acceso directo para abrilo cun clic, sen escribir ningunha orde.

- **Feito cando:** a barra de tarefas, Alt+Tab e o acceso directo mostran a icona de meiga, nítida a cada escala.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `assets/icon/meiga.svg` e `meiga-small.svg` (novos) | O debuxo, e outro máis simple para os tamaños de ata 28 píxeles. | [Código › meiga › `assets/icon/`](../codigo/meiga.md#assetsicon-os-debuxos-e-o-ico) |
| `assets/icon/meiga.ico` e `tools/make-icon.ps1` (novos) | Os dezaoito tamaños, e o script que os fai. | [Código › ferramentas › `make-icon.ps1`](../codigo/ferramentas.md#toolsmake-iconps1) |
| `crates/meiga/build.rs` | Mete no `.exe` a icona, o nome e a versión. | [Código › meiga › `build.rs`](../codigo/meiga.md#cratesmeigabuildrs) |
| `crates/meiga-win/src/icon.rs` (novo) e `src/window.rs` | As dúas iconas da xanela, á escala do seu monitor, e outra vez cando cambia. | [Código › meiga-win › `icon.rs`](../codigo/meiga-win.md#cratesmeiga-winsrciconrs) e [› `update_icons`](../codigo/meiga-win.md#a-icona-update_icons) |
| `tools/check-icon.ps1` (novo) e `.github/workflows/ci.yml` | A comprobación con xanela número 32, tamén na CI ao 100 % e ao 175 %. | [Código › ferramentas › `check-icon.ps1`](../codigo/ferramentas.md#toolscheck-iconps1) |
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
| As iconas da xanela, sen comprimir | En PNG | Windows cargaría dúas DLL máis en cada meiga aberto. |
| Que o acceso directo o faga quen usa meiga | Que o cree meiga a primeira vez | Un programa que escribe no escritorio sen preguntar molesta. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **O logo.** Abre o [README](https://github.com/NewHouses/meiga#readme).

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
| fmt, clippy e test | {{TESTS}} |
| A comprobación con copias estragadas | Catro copias de `meiga.exe` cun erro feito a propósito: cada unha falla polo seu motivo. |
| O cambio de escala | Cunha pantalla que pasa do 175 ao 150 % coa xanela aberta, as iconas pasan de 28 e 56 píxeles a 24 e 48. |
| A barra de tarefas | Mirada en capturas dun *runner*, ao 100 e ao 150 %, clara e escura; tamén o acceso directo no escritorio. |
| O arranque | 38,1 ms sen a icona e 39,6 con ela, de mediana; con 120 arranques de cada un, alternados, nun *runner*. |
| A memoria, os *handles* e as DLL | Iguais. |
| O tamaño de `meiga.exe` | 107 KB máis, un 6 %. |
| CI | {{CI}} |

## Pendente

- O demais segue coma na [9.5](9.5-informe.md#pendente).

## Seguinte paso

Ningún decidido. As melloras futuras do plan seguen aí para cando queiras empezar unha.

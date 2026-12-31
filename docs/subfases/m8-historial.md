# Mantemento M8 · A memoria do historial ao ensanchar a xanela

> **Entrega:** [PR #85](https://github.com/NewHouses/meiga/pull/85), despois da subfase 9.4: ensanchar a xanela, aínda que fose unha soa columna, facía que o historial de cada tab pasase a ocupar o dobre, ata pechala. Agora ocupa o que lle toca polo seu ancho.

## Obxectivo

Que a memoria dunha tab dependa das súas liñas e do ancho da xanela, e non de se a xanela cambiou de tamaño. Atopouse ao preparar a 9.5, mirando en que se vai a memoria cando as tabs traballan.

- **Feito cando:** despois de ensanchar a xanela, o historial ocupa o mesmo ca se a tab nacese con ese ancho, agás uns poucos MB, e arrastrar o bordo da xanela segue indo fluído.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `crates/meiga-core/src/term/resize.rs` | Antes de ensanchar as filas, dálles o sitio que van precisar, e non o dobre. | [Código › meiga-core › O sitio das filas](../codigo/meiga-core.md#o-sitio-das-filas-room_step-e-room) |
| `crates/meiga-core/src/term/mod.rs` e `term/handler.rs` | Lembrar o sitio que teñen as filas, e esquecelo cando `cls` ou un reinicio baleiran o historial. | [Código › meiga-core › `Terminal`](../codigo/meiga-core.md#terminal) e [› Os métodos de `Handler`](../codigo/meiga-core.md#os-métodos-de-handler) |
| `crates/meiga-core/tests/memory.rs` | Cinco probas que contan a memoria que pide o terminal. | [Código › meiga-core › `tests/memory.rs`](../codigo/meiga-core.md#cratesmeiga-coretestsmemoryrs) |
| `docs/tecnoloxias.md`, `docs/arquitectura.md` e `docs/adr/0016-o-historial-o-tamano-e-o-zoom.md` | Canta memoria ocupan as filas cando a xanela se ensancha. | [Tecnoloxías › §49](../tecnoloxias.md#49-o-historial-de-alacritty_terminal-a-vista-e-o-reflow) e [ADR 0016](../adr/0016-o-historial-o-tamano-e-o-zoom.md) |
| `docs/adr/0062-a-grella-compacta.md` e `docs/subfases/9.4-grella.md` | A memoria de dez tabs cheas, medida. | [ADR 0062](../adr/0062-a-grella-compacta.md) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## O erro

Cada fila do historial é unha lista de celas que pode medrar. Cando a unha lista así se lle acaba o sitio, Rust búscalle polo menos o dobre, para non ter que buscar outra vez en seguida. Ao ensanchar a xanela, `alacritty_terminal`, o núcleo do terminal, engádelle a cada fila as celas que faltan: cada unha quedaba co dobre do sitio, e ese sitio de máis non o usaba ninguén.

Pasaba con calquera cambio que ensanchase a grella: arrastrar o bordo, maximizar, achicar a letra, ou mostrar unha tab que se enchera en segundo plano nunha xanela que cambiou de tamaño. Coa xanela sempre igual, non.

## Canta memoria é

Medido nun *runner* da CI (1920 × 1080 ao 150 %), con historiais cheos, de 10 000 liñas. Memoria privada de meiga, en MB:

| Tabs e xanela | Antes | Agora |
|---|---|---|
| Unha tab, na xanela por defecto | 34 | 34 |
| A mesma, nunha xanela un pouco máis larga | 60 | 38 |
| A mesma, maximizada | 68 | 54 |
| Dez tabs, mostradas todas despois de maximizar | 600 | 458 |

Canto máis larga é a xanela, máis se aforra en cada tab: de 207 a 209 columnas, o historial pasaba de 48 a 98 MB, e agora queda en 51.

O [ADR 0062](../adr/0062-a-grella-compacta.md), a decisión da 9.4 sobre a grella, estimaba uns 360 MB para dez tabs cheas mostradas todas, porque non contaba con este erro. Queda corrixido. A decisión non cambia: saíu da memoria nun día de traballo, no que os historiais non se enchen.

## Decisións e alternativas descartadas

Tomounas a sesión na mañá do 31 de decembro, coa regra desa noite: sen preguntar, coa opción recomendada de cada dúbida.

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Darlles ás filas o seu sitio antes de ensanchalas | Soltar despois o que lles sobra | Habería que copialas igual, e mentres o historial ocuparía o dobre. |
| Sitio para un múltiplo de 16 columnas | Só para as columnas novas | Ao arrastrar o bordo, a xanela medra columna a columna, e cada paso copiaría o historial enteiro: 7,7 ms por paso, fronte a 1,8. A cambio, sobran como moito 3,6 MB por tab. |
| Arranxalo en meiga | Agardar a que o arranxe `alacritty_terminal` | Tamén se podería facer alí, pero habería que agardar por unha versión nova. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #85](https://github.com/NewHouses/meiga/pull/85), os cinco *checks* obrigatorios en verde.

   **Resultado esperado**, en **Build and test (Windows)**: despois de `Running tests\memory.rs`, `5 passed`.

### Na túa máquina

2. **As probas da memoria:**

   ```powershell
   cargo test -p meiga-core --test memory
   ```

   **Resultado esperado:** `test result: ok. 5 passed`.

3. **Coa xanela.** Compila meiga, ábreo sen maximizar e enche o historial nunha tab de PowerShell:

   ```powershell
   1..12000 | ForEach-Object { "liña $_" }
   ```

   Desde outro terminal, mira a súa memoria, ensancha un pouco a xanela de meiga e mírala outra vez:

   ```powershell
   Get-Process meiga | ForEach-Object { [Math]::Round($_.PrivateMemorySize64 / 1MB) }
   ```

   **Resultado esperado:** sobe uns poucos MB. Antes, subía máis de 20.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 353 probas e a ignorada (no M7, 1 348). |
| As probas novas | Sen o arranxo, fallan as cinco. |
| Mutantes | `cargo mutants --in-diff` nas liñas que cambian: 19; 17 collidos, e 2 que non compilan. |
| O tempo dun cambio de tamaño, co historial cheo | De 207 a 209 columnas, 13 ms, fronte a 26 antes: pídese a metade da memoria. |
| Arrastrar o bordo, de 107 a 135 columnas | 1,8 ms por paso, fronte a 1,2 antes. O paso que máis tarda, o mesmo ca antes, uns 15 ms. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- Propoñerlle o arranxo a `alacritty_terminal`: a Alacritty tamén lle pasa.
- O demais segue coma no [M6](m6-comprobacions.md#pendente).

## Seguinte paso

A subfase 9.5 · Informe final: a comparativa de meiga co Warp e co Windows Terminal en todos os escenarios, e a decisión sobre que se publica.

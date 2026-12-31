# Mantemento M8 · A memoria ao agrandar a xanela

> **Entrega:** [PR #85](https://github.com/NewHouses/meiga/pull/85), despois da subfase 9.4: ao agrandar a xanela, cada tab quedaba con moita máis memoria da que precisa, tamén as baleiras. Cinco tabs case baleiras, maximizando meiga e mostrándoas todas, ocupan agora 25 MB no canto de 55. E as cores dunha pantalla borrada xa non quedan despois de ensanchar a xanela.

## Obxectivo

Que a memoria dunha tab dependa das súas liñas e do tamaño da xanela, e non de se a xanela cambiou de tamaño. Atopouse ao preparar a 9.5, mirando en que se vai a memoria cando as tabs traballan.

- **Feito cando:** despois de cambiar o tamaño da xanela, cada tab ocupa o mesmo ca se nacese con ese tamaño, agás uns poucos MB, e arrastrar o bordo da xanela segue indo fluído.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `crates/meiga-core/src/term/resize.rs` | Que cada fila teña o sitio que precisa, e non o dobre; que as pantallas non garden filas de reserva; e que unha fila que cambiou de ancho se borre enteira. | [Código › meiga-core › O sitio das filas](../codigo/meiga-core.md#o-sitio-das-filas-room_step-e-fit_rows) e [› As filas de reserva](../codigo/meiga-core.md#as-filas-de-reserva-drop_spare_rows) |
| `crates/meiga-core/src/term/mod.rs` | O mesmo mentres corre un programa a pantalla completa. | [Código › meiga-core › O tamaño](../codigo/meiga-core.md#o-tamaño-resize) |
| `crates/meiga-core/tests/memory.rs` e `src/term/tests.rs` | Seis probas que contan a memoria que pide o terminal, e unha das cores. | [Código › meiga-core › `tests/memory.rs`](../codigo/meiga-core.md#cratesmeiga-coretestsmemoryrs) |
| `docs/adr/0062-a-grella-compacta.md` e `docs/subfases/9.4-grella.md` | A memoria de dez tabs cheas, medida. | [ADR 0062](../adr/0062-a-grella-compacta.md) |
| `docs/adr/0016-o-historial-o-tamano-e-o-zoom.md`, `docs/arquitectura.md` e `docs/tecnoloxias.md` | Canta memoria ocupan as filas cando a xanela cambia de tamaño. | [ADR 0016](../adr/0016-o-historial-o-tamano-e-o-zoom.md) e [Tecnoloxías › §49](../tecnoloxias.md#49-o-historial-de-alacritty_terminal-a-vista-e-o-reflow) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## O que pasaba

Os tres erros veñen de `alacritty_terminal`, o núcleo do terminal, e pasaban con calquera cambio que agrandase a grella: maximizar, arrastrar o bordo, achicar a letra, ou mostrar unha tab que nacera co tamaño de antes.

- **Filas co dobre do sitio.** Cada fila do historial é unha lista de celas que pode medrar. Cando a unha lista así non lle caben máis, Rust búscalle sitio polo menos para o dobre, para non ter que buscar outra vez en seguida. Ao ensanchar a xanela, aínda que fose unha soa columna, cada fila quedaba co dobre do sitio, e o que sobraba non o usaba ninguén.
- **Filas de reserva.** Cando a xanela é máis alta, `alacritty_terminal` engade 1 000 filas de golpe, para non facelas unha a unha mentres o historial medra. Pero faino nas dúas pantallas que ten cada tab: a normal e a dos programas a pantalla completa, coma vim. Esa non ten historial, e non lle fan falta.
- **Cores que quedaban.** Se unha pantalla se borraba cunha cor de fondo e despois a xanela se ensanchaba, a seguinte vez que se borraba quedaban nela celas coa cor vella: nas liñas novas, ou ao abrir outro programa a pantalla completa.

## Canta memoria é

Medido nun *runner* da CI (1920 × 1080 ao 150 %; execución 52931638599). Memoria privada de meiga, en MB:

| Tabs e xanela | Antes | Agora |
|---|---|---|
| Cinco tabs case baleiras, mostradas todas despois de maximizar | 55 | 25 |
| Unha tab co historial cheo, de 10 000 liñas, na xanela por defecto | 34 | 34 |
| A mesma, nunha xanela un pouco máis larga | 60 | 38 |
| A mesma, maximizada | 68 | 50 |
| Dez cheas, mostradas todas despois de maximizar | 599 | 399 |

O [ADR 0062](../adr/0062-a-grella-compacta.md), a decisión da 9.4 sobre a grella, estimaba uns 360 MB para esas dez tabs cheas, porque non contaba con estes erros. Queda corrixido. A decisión segue en pé: saíu da memoria nun día de traballo, no que os historiais non se enchen.

**E o que tarda** un cambio de tamaño co historial cheo, no mesmo *runner*, en milisegundos:

| Cambio | Liñas curtas, antes | Agora | Liñas longas, antes | Agora |
|---|---|---|---|---|
| De 130 a 135 columnas | 21 | 7 | 26 | 25 |
| De 99 a 135 | 19 | 14 | 8 | 16 |
| De 209 a 135 | 5 | 11 | 11 | 26 |
| Arrastrando de 107 a 135, cada paso | 1,1 | 1,1 | 2,8 | 6,1 |

As liñas longas, que se reparten en varias filas, tardan máis ca antes, porque as súas filas pasan por dúas listas. Aínda así, arrastrando o bordo, un paso cabe ben nun fotograma, que son 16,7 ms.
## Decisións e alternativas descartadas

Tomounas a sesión, a mañá do 31 de decembro.

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Darlles ás filas o seu sitio antes de ensanchalas | Só soltar despois o que lles sobra | Mentres, o historial ocuparía o dobre. |
| Sitio para un múltiplo de 16 columnas | Sitio xusto | Ao arrastrar o bordo, a xanela medra columna a columna, e cada paso copiaría o historial enteiro. A cambio, sobran como moito 3,6 MB por tab chea. |
| Mirar en cada fila o sitio que ten | Lembrar que filas o tiñan | Era a primeira versión deste PR, e as revisións atopáronlle casos nos que se enganaba, coma despois de `cls` ou dun cambio só de alto. |
| Devolver a memoria ao estreitar | Gardala para cando se ensanche outra vez | Restaurar unha xanela maximizada deixaría cada tab chea cuns 6 MB de máis. |
| Arranxalo en meiga | Agardar a que o arranxe `alacritty_terminal` | Tamén se podería facer alí, pero habería que agardar por unha versión nova. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #85](https://github.com/NewHouses/meiga/pull/85), os cinco *checks* obrigatorios en verde.

   **Resultado esperado**, en **Build and test (Windows)**: `685 passed` nas unitarias de `meiga-core` e, despois de `Running tests\memory.rs`, `6 passed`.

### Na túa máquina

2. **As probas da memoria:**

   ```powershell
   cargo test -p meiga-core --test memory
   ```

   **Resultado esperado:** `test result: ok. 6 passed`.

3. **Coa xanela.** Compila meiga, ábreo sen maximizar, abre catro tabs máis e mira a súa memoria desde outro terminal:

   ```powershell
   Get-Process meiga | ForEach-Object { "$($_.Id): $([Math]::Round($_.PrivateMemorySize64 / 1MB)) MB" }
   ```

   Maximiza a xanela, pasa por todas as tabs con Ctrl+Tab e mira outra vez.

   **Resultado esperado:** sobe uns poucos MB. Antes, subía máis de 30. Sae unha liña por cada meiga aberto, tamén o instalado: mira a que sobe.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 355 probas e a ignorada (no M7, 1 348). |
| As probas novas | Sen o arranxo, fallan as sete. |
| Mutantes | `cargo mutants --in-diff` nas liñas que cambian: 10, todos collidos. |
| O terminal mostra o mesmo ca antes | 12 000 sesións ao chou, con 431 298 cambios de tamaño e 746 766 páxinas do historial: iguais cela a cela ca no meiga do M7 cun `alacritty_terminal` sen o erro das cores. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- Os tres erros seguen en `alacritty_terminal`. Non se lle propoñen os arranxos: as súas [normas](https://github.com/alacritty/alacritty/blob/master/CONTRIBUTING.md#llmai-contributions) non admiten contribucións feitas con IA.
- O demais segue coma no [M6](m6-comprobacions.md#pendente).

## Seguinte paso

A subfase 9.5 · Informe final: a comparativa de meiga co Warp e co Windows Terminal en todos os escenarios, e a decisión sobre que se publica.
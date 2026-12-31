# Mantemento M7 · A caída ao preguntar por unha ligazón

> **Entrega:** [PR #84](https://github.com/NewHouses/meiga/pull/84), despois da subfase 9.4: meiga podía caer, con todas as súas tabs, ao facer Ctrl+clic nunha ligazón a un arquivo no mesmo intre en que outra remataba de abrirse. É rarísimo: ninguén o viu pasar en meiga, só nas súas probas.

## Obxectivo

Saber por que as probas de `meiga-win` caían de cando en vez, e arranxalo, porque o erro estaba no código de meiga e non nas probas.

- **Feito cando:** as probas que caían pasan milleiros de veces nos *runners*, nas dúas versións de Windows Server.

## Que se fixo

| Arquivo | Para que | Explicación |
|---|---|---|
| `crates/meiga-win/src/link.rs` | Preguntarlle a Windows se un tipo de arquivo é perigoso, con COM no fío; e unha proba. | [Código › meiga-win › `link.rs`](../codigo/meiga-win.md#se-o-arquivo-executa-un-programa-runs_program-dangerous_type-ask-e-dangerous_function) |
| `crates/meiga-win/src/open.rs` | `with_com`, que colle COM mentres dura un traballo, úsaa agora tamén `link.rs`. | [Código › meiga-win › `open.rs`](../codigo/meiga-win.md#com-mentres-se-traballa-with_com) |
| `docs/adr/0056-as-ligazons-da-saida-e-os-dialogos.md` e `docs/tecnoloxias.md` | Que a pregunta precisa COM. | [ADR 0056](../adr/0056-as-ligazons-da-saida-e-os-dialogos.md), decisión 5, e [Tecnoloxías](../tecnoloxias.md) |
| `docs/subfases/README.md` | Esta fila, na táboa do mantemento. | [Subfases › Mantemento](README.md#mantemento) |

## O erro

Antes de abrir unha ligazón a un arquivo, meiga pregunta se pode executar un programa, e para iso chama a `AssocIsDangerous`, de Windows. Chámaa desde o fío da xanela, que non ten COM, o sistema de compoñentes de Windows ([Tecnoloxías](../tecnoloxias.md)). A documentación da función non di que o precise, e case sempre funciona. Pero por dentro úsao: sen un propio, colle o que teñan os outros fíos do proceso. Se nese intre o último que o tiña o solta, coma o que acaba de abrir outra ligazón ou `config.toml`, Windows queda sen o que estaba a usar, un punteiro nulo ou unha DLL xa descargada, e o proceso cae.

**Como se atopou.** As probas unitarias de `meiga-win` caeron tres veces na noite do 30 ao 31 de decembro, co código `0xC0000005`. O rexistro de eventos de Windows tiña outras catro, do día da [8.6](8.6-contorno.md), que pasaran desapercibidas. Unha sonda repetiu as probas nos *runners* da CI ata que caeron e gardou as pilas: nas oito que se miraron, un fío estaba en `AssocIsDangerous`, sen COM, e en seis delas outro estaba a soltalo, en `CoUninitialize`.

## Decisións e alternativas descartadas

Tomounas a sesión a noite do 30 ao 31 de decembro, coa regra desa noite: sen preguntar, coa opción recomendada de cada dúbida.

| Decisión | Alternativa descartada | Motivo |
|---|---|---|
| Coller COM no fío só mentres dura a pregunta | Darlle COM ao fío da xanela para sempre | COM abriría nese fío unha xanela agochada súa, que habería que atender sempre, por unha pregunta que se fai cun clic. |
| Preguntar no mesmo fío | Preguntar noutro, coma ao abrir | A xanela tería que agardar igual pola resposta, para saber se pregunta ao usuario. E COM non atende as mensaxes da xanela mentres dura a pregunta; se o fixese, meiga perderíaas, porque descarta as que lle chegan mentres traballa con outra. |
| Unha proba que lle dá á pregunta outra función, que mira se o fío ten COM | Unha que provoque a caída | A que máis a provocou caía no 6 % das execucións: case sempre pasaría tamén sen o arranxo. Esta falla sempre sen el. |
| Nun PR propio | No do [M6](m6-comprobacions.md) | É outro erro, e así se pode mirar ou reverter só. |

## Como comprobar que todo está ben

> **Importante: usa PowerShell 7.** Todos os comandos son para PowerShell 7 (`pwsh`), no cartafol do repositorio. Para saber cal tes aberto, executa `$PSVersionTable.PSVersion`: o primeiro número ten que ser 7.

### No navegador

1. **A CI pasa.** No [PR #84](https://github.com/NewHouses/meiga/pull/84), os cinco *checks* obrigatorios en verde.

   **Resultado esperado**, en **Build and test (Windows)**: unha proba máis ca no M6, `134 passed` nas unitarias de `meiga-win`, e as mesmas liñas `OK:` nas comprobacións con xanela, tamén as das ligazóns.

### Na túa máquina

2. **As probas das ligazóns:**

   ```powershell
   cargo test -p meiga-win --lib link
   ```

   **Resultado esperado:** `test result: ok.`, sen ningún fallo.

3. **As ligazóns seguen igual.** Compila meiga, ábreo e escribe nunha tab de PowerShell estas dúas liñas:

   ```powershell
   "`e]8;;file:///C:/Windows/win.ini`e\un texto`e]8;;`e\"
   "`e]8;;file:///C:/Windows/System32/charmap.exe`e\un programa`e]8;;`e\"
   ```

   **Resultado esperado:** Ctrl+clic en «un texto» ábreo no momento. Ctrl+clic en «un programa» pregunta antes, con *Cancel* escollido.

## Resultados

| Comprobación | Resultado |
|---|---|
| fmt, clippy e test | Pasan: 1 348 probas e a ignorada (no M6, 1 347). |
| A proba nova | Sen o arranxo, falla sempre. |
| Mutantes | `cargo mutants --in-diff` nas liñas que cambian: 5, todos collidos. |
| As probas que usan COM ou preguntan por ligazóns, soas, nos *runners* | Sen o arranxo caeron 28 de 1 200 veces: 17 de 600 en Windows Server 2025 e 11 de 600 en 2022. Con el, ningunha de 16 000. |
| As mensaxes da xanela, nos *runners* | Ningunha se perde: en 36 000 preguntas, a metade en cada Windows Server, con teclas, un botón do rato que sobe e avisos na cola, e na metade delas outro fío mandando máis sen parar, ningunha lle chegou á xanela mentres duraba a pregunta, e os 36 000 avisos seguían na cola ao rematar. A pregunta leva 1,3 ms de mediana, e a que máis, 5,2. |
| A caída, provocada | Cun fío que pregunta polo programa dun tipo e solta COM sen parar: sen o arranxo caeu 19 de 300 veces; con el, ningunha de 300. |
| CI | A do PR, cos cinco *jobs* obrigatorios. |

## Pendente

- O demais segue coma no [M6](m6-comprobacions.md#pendente).

## Seguinte paso

A subfase 9.5 · Informe final: a comparativa de meiga co Warp e co Windows Terminal en todos os escenarios, e a decisión sobre que se publica.

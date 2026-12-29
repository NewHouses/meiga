# ADR 0040 · A busca recursiva do explorador

- **Estado:** Aceptado; concretado polos [ADR 0041](0041-as-accions-do-explorador.md), [ADR 0042](0042-as-rutas-de-wsl.md), [ADR 0043](0043-os-orzamentos-do-explorador.md) e [ADR 0055](0055-a-configuracion-completa.md)
- **Data:** 2026-12-03
- **Relacionados:** [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0022](0022-os-perfis-e-a-configuracion.md), [ADR 0036](0036-o-estado-de-cada-tab.md), [ADR 0037](0037-a-listaxe-dos-cartafoles.md), [ADR 0038](0038-o-panel-do-explorador.md), [ADR 0039](0039-o-filtro-do-explorador.md)

## Contexto

- **O que pide o plan.** A 5.4 fai a busca recursiva: buscar en todo o que hai por debaixo do cartafol do panel, nun fío de prioridade baixa, con cartafoles ignorados que se poidan configurar (`.git`, `node_modules`, `target`, `bin`, `obj`, `.vs`…), con límites de profundidade, de entradas e de tempo, cancelado en cada tecla, e cos resultados por partes, mesturados cos do cartafol; feito cando os primeiros resultados en `source\repos` aparecen en menos de 100 ms, e a CPU volta a 0 ao pechar o explorador. Detrás vén a 5.5, que leva a shell da tab ao cartafol escollido.
- **O que había.** O filtro da 5.3 filtra as entradas do cartafol, co algoritmo de `meiga-core::search`, e mostra cantas casan ([ADR 0039](0039-o-filtro-do-explorador.md)). A lectura da 5.1 le un cartafol nun fío propio, en bloques de 32 KiB ([ADR 0037](0037-a-listaxe-dos-cartafoles.md)), e cando meiga remata, agarda como moito un segundo polos fíos que aínda len ([ADR 0036](0036-o-estado-de-cada-tab.md)). O panel da 5.2 debuxa só o que cambia ([ADR 0038](0038-o-panel-do-explorador.md)), e `config.toml` xa configura os perfís e os atallos ([ADR 0022](0022-os-perfis-e-a-configuracion.md)).
- **Noutros programas.** fzf, Helix, Telescope, VS Code e Zed percorren os cartafoles unha vez e filtran o que gardaron con cada tecla; fd, ripgrep e broot percorren outra vez en cada busca. VS Code mostra os 512 mellores, Zed os 100 e Telescope os 250. fzf salta `.git` e `node_modules`, e VS Code, `.git`, `.svn`, `.hg`, `.jj` e `node_modules`. Helix mostra `(running) matched/total` mentres busca, e Zed, un indicador mentres percorre. O Explorador de Windows e Everything buscan nun índice que manteñen sempre ([Tecnoloxías › As buscas recursivas noutros programas](../tecnoloxias.md#76-as-buscas-recursivas-noutros-programas)).
- **O que custa.** Nun prototipo, fóra do repositorio, nun cartafol de repositorios grande: percorrelo todo levou moitas veces os 100 ms con el na caché de Windows, e varias veces máis sen ela; nove de cada dez entradas, polo menos, estaban a 10 cartafoles ou menos de fondo; filtrar outra vez todos os nomes gardados levou menos dos 100 ms, e as rutas enteiras, de 4 a 7 veces máis ca os nomes; e o modo de fondo de Windows foi tan rápido coma a prioridade normal, coa máquina medio ocupada.

## Decisión

1. **Percorrer unha vez e filtrar o gardado** (decidido contigo): coa primeira letra do filtro, un fío percorre os cartafoles de debaixo e garda os nomes das entradas, e a ruta de cada cartafol unha soa vez; con cada tecla, o mesmo fío deixa o filtrado de antes e filtra outra vez o que gardou e o que segue chegando, sen percorrer de novo, coma fzf, Helix, VS Code e Zed. Garda o percorrido mentres o panel está nese cartafol, tamén mentres o filtro non ten letras, e sóltao ao ir a outro, ao lelo outra vez (F5), ao mostrar ou agochar os ocultos e ao pechar o panel: como moito, unhas 100 000 entradas.
2. **Casa o nome** (decidido contigo): co algoritmo do filtro ([ADR 0039](0039-o-filtro-do-explorador.md)); o cartafol de cada entrada só se mostra. Filtrar as rutas enteiras custaría de 4 a 7 veces máis.
3. **Os límites, fixos** (decidido contigo): 10 cartafoles de fondo, 100 000 entradas e 5 segundos. Non se configuran.
4. **Os 1 000 mellores de abaixo** (decidido contigo): o panel garda só os mellores, pero a conta di cantos casan, todos.
5. **Os cartafoles ignorados** (decidido contigo): `.git`, `.hg`, `.jj`, `.svn`, `.vs`, `bin`, `node_modules`, `obj` e `target`, polo nome exacto, sen distinguir maiúsculas, coma Windows compara os nomes, e só cartafoles: nin se mostran nin se entra neles. `ignore = [...]` na táboa `[explorer]` de `config.toml` substitúeos, e `ignore = []` non ignora ningún. É unha táboa nova da configuración do [ADR 0022](0022-os-perfis-e-a-configuracion.md), que concreta: un nome baleiro, cunha barra, ou que non é texto, déixase fóra co seu problema, coma as outras claves.
6. **Os ocultos e as ligazóns** (decidido contigo): os ocultos, coma no panel, só con Ctrl+H. As ligazóns simbólicas e as *junctions* atópanse coma calquera entrada, pero non se entra nelas, para non percorrer un cartafol dúas veces ou sen fin. Tampouco se entra nun cartafol con entradas fóra do disco, coma os de OneDrive que só están na nube, que listar traería da rede, nin nun cartafol cun nome que non é UTF-16 válido, que non ten ruta: atópanse, pero non se percorren.
7. **O modo de fondo de Windows** (decidido contigo): o fío baixa as súas prioridades con `THREAD_MODE_BACKGROUND_BEGIN`, a do procesador, a do disco e a da memoria, coma recomenda Microsoft para o traballo de fondo que le o disco.
8. **Como se ve unha entrada de abaixo** (decidido contigo): a icona e o nome, coas letras que casan resaltadas, e despois de dúas celas, máis apagado, o seu cartafol desde o do panel, coma `src\explorer`, cortado pola esquerda con «…» se non cabe, para que quede á vista a parte máis próxima ao nome. Se o nome enche a fila, non leva cartafol.
9. **A orde** (decidido contigo): mesturadas coas do cartafol pola puntuación; nos empates, primeiro as do cartafol, despois as menos fondas, e despois na orde en que chegaron.
10. **Intro nunha entrada de abaixo** (decidido contigo): nun cartafol, Intro, → e o dobre clic entran nel; nun arquivo, van ao seu cartafol, co arquivo seleccionado, sen filtro.
11. **O estado, na conta** (decidido contigo): «N of M…» mentres busca, onde M conta as entradas que mirou, as do cartafol e as de abaixo; «N of M» ao rematar; e «N of M+» se o parou un límite. Mentres busca sen ningunha entrada que case, o panel di «Searching…», e ao rematar, «No matching entries.».
12. **Empeza coa primeira letra** (decidido contigo), sen agardar outra nin unha pausa.
13. **As partes** (presentado contigo): o fío dá as primeiras entradas que atopa ao momento, e despois cada 50 ms, tamén só coas contas, e a última ao rematar. Mentres non se move a selección, segue na mellor entrada; se se move, queda nesa, aínda que cheguen outras mellores, tamén despois de ler outra vez o cartafol con F5, e as entradas desprázanse para seguila só se cambia de sitio; se esa entrada se vai, coma unha de abaixo ao mostrar ou agochar os ocultos, volta seguir a mellor. Debaixo de This PC non se busca.
14. **Sen letras, o percorrido queda:** o fío segue percorrendo e gardando, pero non filtra nin dá nada, ata a letra seguinte. E a selección, sen filtro, pasa á entrada do cartafol que leva á de abaixo que estaba seleccionada, coma ao subir queda seleccionado o cartafol de onde se ven.
15. **A medida** (do plan): un *benchmark* en `meiga-win`, `cargo bench -p meiga-win --bench search`, busca catro nomes nun cartafol de doce repositorios que fai, e nos cartafoles que se lle dean, de tres xeitos: pegado dunha vez, o peor caso para un nome que só hai fondo; outra vez, co percorrido feito; e tecleado, unha tecla cada 100 ms, coma no panel. A porta é a mediana dos primeiros resultados en `source\repos`, en local; a CI corre o *benchmark* co cartafol que fai, e non xulga. `check-explorer.ps1` mira que o fío remata ao pechar o panel, e que despois meiga case non usa o procesador.
16. **O código:** a busca no modelo do explorador, en `meiga-core::explorer`, que pide unha busca nova para cada filtro, lectura e ocultos, e mestura as partes que chegan; o percorrido, en `meiga-win::walk`, nun fío que le cada cartafol coma a lectura da 5.1, pero sen ordenalo, en anchura, para que cheguen antes as entradas máis próximas; os ignorados, en `meiga-core::config`; e no panel, o lector, que agora tamén busca, pausa e para a busca.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Percorrer outra vez en cada tecla, coma fd e broot | Decidido contigo: cada letra empezaría desde cero, e os resultados fondos chegarían sempre tarde. |
| Un índice que dure, coma o Explorador de Windows e Everything | Decidido contigo: sempre mantido, con máis memoria, e Everything precisa permisos para ler a táboa de NTFS. |
| Casar a ruta enteira, coma fzf e o Quick Open de VS Code | Decidido contigo: de 4 a 7 veces máis caro, e «mod» casaría cos cartafoles de cada entrada. |
| Os límites configurábeis, ou sen límites | Decidido contigo: uns límites fixos dan un custo coñecido; o «+» di cando paran. |
| Todos os resultados de abaixo | Decidido contigo: máis memoria e tempo para filas que ninguén chega a ver. |
| Os `.gitignore` de cada repositorio, coma fd, ripgrep e Helix | Decidido contigo: unha lista de nomes é máis simple e chega para os cartafoles grandes de sempre; e fóra dun repositorio non hai `.gitignore`. |
| Que `ignore` engada nomes aos de meiga, en vez de substituílos | Decidido contigo: substituílos deixa tamén quitar algún, e `[]` buscar en todo. |
| Saltar sempre os ocultos, ou entrar nas ligazóns, coma fzf, mirando os ciclos | Decidido contigo: os ocultos, coma no panel; e unha ligazón pode levar a outro disco ou á rede. |
| A prioridade normal, coma a lectura da 5.1, ou só a do procesador | Decidido contigo: o modo de fondo baixa tamén a do disco, que é o que máis se nota nun percorrido. |
| A ruta enteira coma nome, coma fzf; o cartafol noutra liña; ou cortado pola dereita | Decidido contigo: o nome primeiro, coma no cartafol, e do cartafol, a parte máis próxima ao nome. |
| As do cartafol primeiro, e despois as de abaixo | Decidido contigo: a mellor, arriba, veña de onde veña, coma deixou preparado a 5.3. |
| Que Intro nun arquivo de abaixo non faga nada, coma nun do cartafol | Decidido contigo: levar ao seu cartafol, co arquivo seleccionado, deixa ver onde está. |
| Unha animación ou unha liña de estado | Decidido contigo: a conta xa ten sitio, e unha animación debuxaría sen parar. |
| Empezar coa segunda ou a terceira letra, ou despois dunha pausa | Decidido contigo: coa primeira, o percorrido adianta mentres se escribe. |
| Que unha lista de `ignore` sen ningún nome bo use os nove de meiga, coma un valor que non é unha lista | Decidido contigo, despois da documentación do código: cada nome mal sae só el, coma nas outras claves, e a xanela de avisos dio ao arrancar; os límites acoutan o custo. |
| Ler os cartafoles que deixa o límite da profundidade, só para saber se teñen algo, e non poñer o «+» se están baleiros | Decidido contigo, despois da documentación do código: sería unha lectura máis de cada un, e o «+» di que non os mirou. |

## Consecuencias

**Positivas:**

- Atópase o que hai por debaixo do cartafol escribindo poucas letras, mesturado co do cartafol, coa mellor arriba.
- Mentres se escribe, cada tecla dá os seus primeiros resultados moi por debaixo dos 100 ms, tamén en `source\repos`: o percorrido empeza coa primeira letra, e as seguintes filtran o que xa gardou.
- O percorrido non molesta: vai no modo de fondo, non entra nos cartafoles que case nunca se buscan, e ao pechar o panel remata, sen deixar traballo.
- A memoria vai co cartafol, como moito a de 100 000 nomes, e sóltase ao ir a outro ou ao pechar o panel.
- A conta di se aínda busca e se un límite deixou algo fóra.

**Negativas e riscos:**

- Pegar dunha vez un nome que só hai moi fondo leva case os 100 ms en `source\repos`, porque o percorrido en anchura le antes os cartafoles de enriba; coa máquina moi ocupada, máis, porque o fío de fondo cede a todos.
- Os límites deixan fóra o que hai máis fondo, ou máis aló das 100 000 entradas ou dos 5 segundos: o «+» dio, pero non o que falta; e sae tamén se os cartafoles que deixou o límite da profundidade están baleiros.
- Unha lista de `ignore` na que todos os nomes están mal queda baleira, e a busca non salta ningún cartafol; a xanela de avisos dio ao arrancar.
- O que cambia no disco mentres o panel segue no cartafol non se ve ata F5.
- O que hai detrás dunha ligazón ou dunha *junction* non se atopa desde fóra.
- Dun nome que está en moitos sitios, só se mostran os 1 000 mellores.

## Referencias

- [Tecnoloxías › As buscas recursivas noutros programas](../tecnoloxias.md#76-as-buscas-recursivas-noutros-programas).
- [Código › meiga-core](../codigo/meiga-core.md), [Código › meiga-win](../codigo/meiga-win.md) e [Código › meiga](../codigo/meiga.md).
- [Subfases › 5.4 · Busca recursiva](../subfases/5.4-busca.md).

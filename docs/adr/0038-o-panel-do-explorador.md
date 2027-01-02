# ADR 0038 · O panel do explorador

- **Estado:** Aceptado; concretado polos [ADR 0041](0041-as-accions-do-explorador.md), [ADR 0042](0042-as-rutas-de-wsl.md), [ADR 0043](0043-os-orzamentos-do-explorador.md) e [ADR 0070](0070-as-favoritas-do-explorador.md)
- **Data:** 2026-12-01
- **Relacionados:** [ADR 0005](0005-fios-e-fotogramas.md), [ADR 0021](0021-os-menus-e-o-menu-da-tab.md), [ADR 0023](0023-os-atallos-de-teclado.md), [ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [ADR 0036](0036-o-estado-de-cada-tab.md), [ADR 0037](0037-a-listaxe-dos-cartafoles.md)

## Contexto

- **O que pide o plan.** A 5.2 fai o panel do explorador: un panel superposto, que se abre con Ctrl+Maiús+E ou cun botón da barra no cartafol da tab, coa ruta visíbel e o teclado (↑↓, → ou Intro, ← ou Retroceso, Esc) e o rato; feito cando se navega por calquera cartafol sen escribir. Detrás veñen a 5.3, que filtra escribindo co campo de texto ([ADR 0030](0030-o-campo-de-texto.md)); a 5.4, a busca recursiva, cos resultados mesturados cos do nivel actual; a 5.5, que leva a shell da tab ao cartafol escollido (Intro nun cartafol fai `cd`, Ctrl+Intro abre unha tab nova alí e Intro nun arquivo insire a súa ruta); e a 5.6, as rutas de WSL.
- **O que había.** A 5.1 deixou o modelo puro do explorador, que pide cada cartafol cun número, e a lectura nun fío de cada cartafol, `Readings`, que ao saír agarda polos fíos que aínda len ([ADR 0037](0037-a-listaxe-dos-cartafoles.md)). As raíces non tiñan pai: de `C:\` non se podía ir a `D:\` sen escribir. O menú da 2.4 debúxase dentro da xanela, no mesmo *framebuffer*, sen xanelas, fíos nin temporizadores novos, e xa dicía que valería para o explorador ([ADR 0021](0021-os-menus-e-o-menu-da-tab.md)): mentres está aberto, as teclas que baixan e todo o rato son para el, e un botón que baixa fóra péchao e non fai nada máis. Cada tab garda o último cartafol de Windows que deu a súa shell ([ADR 0036](0036-o-estado-de-cada-tab.md)). Os fíos dos lectores espertan a xanela co número da súa tab, que empezan no 1 ([ADR 0005](0005-fios-e-fotogramas.md)). A barra de tabs é a barra de título, e cada xanela de comprobación replica a súa disposición ([ADR 0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md)).
- **Noutros programas.** Os editores (VS Code e Zed, co mesmo Ctrl+Maiús+E, e Warp) teñen o explorador nunha barra lateral á esquerda; os exploradores de terminal (kitty, yazi, lf, ranger, nnn) ocupan todo o panel; as paletas, coma a de Windows Terminal, son unha caixa arriba no centro. Ningún di que le ao instante: VS Code agarda 800 ms. Far usa Ctrl+H para os ocultos, o Explorador F5 para ler outra vez e Alt+↑ para subir, e o Explorador e Total Commander teñen migas de pan na ruta ([Tecnoloxías › Os paneis de cartafoles noutros programas](../tecnoloxias.md#74-os-paneis-de-cartafoles-noutros-programas)).

## Decisión

1. **Á esquerda, de toda a altura** (decidido contigo): o panel vai debaixo da barra de tabs ata abaixo, por riba do terminal, que non cambia de tamaño nin se move; un terzo do ancho da xanela, entre 240 e 480 píxeles ao 100 %, ou toda a xanela se é máis estreita; cun bordo de 1 á dereita, coma os menús, e sen redimensionar. Ten arriba a ruta, nunha cabeceira de 28 cunha liña debaixo, e as entradas, en filas, coa barra de desprazamento á súa dereita. O terminal segue debaixo: o que cambia nel só se debuxa á dereita do panel, e o panel non se redebuxa por iso.
2. **As filas, con iconas** (decidido contigo): de 24 píxeles, coa fonte da barra; diante do nome, unha icona de 16 debuxada con formas, coma os glifos da barra: un cartafol amarelo suave, coma no Explorador, unha folla gris ou, en This PC, unha unidade; as ligazóns, cunha frecha nunha caixa sobre a icona; as ocultas, máis apagadas; e un nome longo, cortado con «…». A selección ten o seu fondo, e a fila baixo o punteiro un máis suave. A cabeceira mostra a ruta enteira se cabe, ou as últimas partes que caben, despois de «…\».
3. **As teclas** (decidido contigo): ↑ e ↓; RePáx e AvPáx, unha páxina, as filas enteiras menos unha; Inicio e Fin; → e Intro entran no cartafol seleccionado; ←, Retroceso e Alt+↑ soben, seleccionando o cartafol de onde vén; Ctrl+H mostra ou agocha as ocultas, ata que meiga remata; F5 le outra vez o cartafol; e Esc e Ctrl+Maiús+E pechan. Intro nun arquivo e as letras non fan nada aínda: as letras filtrarán na 5.3, e Intro nun cartafol levará a shell alí na 5.5, cando → seguirá entrando.
4. **O rato** (decidido contigo): un clic selecciona; o dobre clic nun cartafol entra; a roda despraza as entradas sen mover a selección, as liñas que diga Windows ou por páxinas; a fila baixo o punteiro acéndese; cada parte da ruta leva ao seu cartafol, seleccionando nel o seguinte do camiño, menos a última, que é o cartafol que se mostra; e a barra de desprazamento é a do terminal, xeneralizada: delgada, máis ancha baixo o punteiro, arrástrase, e un clic fóra do polgar avanza páxinas mentres o botón segue abaixo.
5. **O botón, á esquerda de todo** (decidido contigo): un botón do tamaño do +, cun cartafol debuxado, a un oco da esquerda da barra e outro antes da primeira tab, xusto enriba do panel; acendido mentres o panel está aberto, e premelo pecha. As tabs córrense para a dereita, e a xanela máis estreita é máis ancha.
6. **This PC** (decidido contigo): por riba das raíces (`C:\`, `\\servidor\recurso\`) hai un cartafol, unha ruta baleira, que lista as unidades coas súas letras, tamén as de rede que conectou o usuario, sen lelas nin as súas etiquetas: `GetLogicalDrives`, no fío da lectura coma calquera cartafol. Subir desde unha unidade selecciónaa nel.
7. **Os cartafoles lentos e os erros** (decidido contigo): mentres le, o panel segue mostrando o cartafol que mostraba; se tarda máis de 0,3 segundos, mostra a ruta do novo e «Reading…» no sitio das entradas, sen animación: o fotograma seguinte á petición dille ao bucle cando voltar, sen fíos nin temporizadores novos. Mentres di que le, as teclas que moven a selección ou entran non fan nada, e as que soben si. Un cartafol que non se puido ler mostra por que, coa mensaxe de Windows, sen a función nin o número do erro, nas liñas que faga falta; un baleiro, «This folder is empty.».
8. **Modal coma o menú, pero pechándose menos** (decidido contigo): mentres está aberto, as teclas que baixan e todo o rato son para el, coma no menú: o programa non recibe esas teclas, nin ao subir; unha que xa estaba abaixo non fai nada mentres se repite; os atallos non fan nada, agás o do explorador, que o pecha; e un botón que baixa fóra do panel, no terminal ou na barra, péchao e non fai nada máis. Pero, a diferenza do menú, segue aberto, no seu sitio novo, cando a xanela perde o foco, cambia de tamaño ou de escala, se move, se maximiza ou se minimiza: a barra segue arrastrando a xanela. Pecha cando se pecha a súa tab.
9. **Abre no cartafol da tab** (decidido contigo): o último de Windows que deu a súa shell; sen el, coma nunha tab sen integración ou de WSL ata a 5.6, onde empezou o seu programa: o cartafol do seu perfil, o persoal de Windows nas de WSL, ou o de meiga para o programa da liña de ordes. Se se abre outra vez no cartafol que mostraba, le o cartafol de novo e conserva a selección e o desprazamento; noutro, non mostra entradas ata que chegan as del. As ocultas empezan agochadas.
10. **O código** (presentado contigo): a disposición, pura, en `meiga-core::ui::explorer` (onde vai cada parte, que hai baixo un punto, que entradas mostran as filas e que mostra a cabeceira da ruta); This PC, no modelo (`path::THIS_PC`) e na lectura de `meiga-win::folders`; o panel en `meiga::explorer`, cun lector de cartafoles que se pode substituír nas probas; a acción `explorer` dos atallos, con Ctrl+Maiús+E; e o botón, na barra. Cada lectura esperta a xanela co número 0, que ningunha tab ten. Ao saír, o panel agarda un segundo como moito polos fíos que aínda len. Os textos do panel van en inglés, coma o resto da interface.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| O panel á dereita | Decidido contigo: á esquerda. Taparía menos texto, que vai á esquerda, pero ningún dos outros programas o pon aí. |
| Unha caixa arriba no centro, coma unha paleta | Decidido contigo: cadraría co filtro e a busca, pero mostra menos filas e tapa o medio do terminal. |
| Todo o terminal, coma kitty ou yazi | Decidido contigo: tapa o terminal enteiro. |
| Redimensionar o terminal no canto de tapalo | O programa redebuxaría todo cada vez que se abre ou se pecha. |
| Só texto, cun `\` ao final dos cartafoles, ou filas de 28 coma o menú | Decidido contigo: iconas, en filas de 24. |
| Só as teclas do plan, ou tamén Tab e Maiús+Tab, coma kitty | Decidido contigo: as do plan, as do Explorador e as de Far. |
| Sen barra de desprazamento, ou un clic que xa entra nos cartafoles | Decidido contigo: a barra do terminal, e o dobre clic, coma o Explorador. |
| O botón despois do ▾, ou á dereita, antes dos botóns da xanela | Decidido contigo: á esquerda, enriba do panel. |
| Sen This PC, ou coas etiquetas das unidades | Decidido contigo: sen el non se chega a outra unidade sen escribir; e ler as etiquetas pode atrasar a lista enteira por unha unidade de rede que non responde. |
| «Reading…» ao instante, ou aos 0,8 segundos, coma VS Code | Decidido contigo: escintilaría en cada cartafol rápido, ou parecería parado nun lento. |
| Pecharse coma o menú, ao perder o foco ou ao cambiar o tamaño, ou non ser modal, coma a barra lateral de VS Code | Decidido contigo: perderíase a navegación; e sen ser modal, as teclas e o foco irían e virían entre o panel e o terminal. |
| Que cada tab lembre onde se deixou o explorador, ou unha opción para mostrar sempre as ocultas | Decidido contigo: sempre no cartafol da tab; e as ocultas, coa tecla. |

## Consecuencias

**Positivas:**

- Navégase por calquera cartafol, tamén doutra unidade, sen escribir: co teclado por todos, e co rato polos da mesma unidade.
- O panel non engade fíos en repouso nin temporizadores: cada cartafol lese no seu fío, que remata con el, e o aviso de que le chega co bucle de fotogramas.
- Abrir, pechar e mover a selección debuxan só o que cambia; e o terminal, debaixo, só á dereita do panel.
- A disposición, a cabeceira, o desprazamento e o panel próbanse sen xanela, este cun lector de cartafoles falso; e a nova comprobación con xanela, na CI.

**Negativas e riscos:**

- O panel tapa a esquerda do terminal, onde están o *prompt* e as ordes.
- Co rato non se chega a This PC, nin a outra unidade: só co teclado. Decidido contigo, despois da documentación do código: na 5.3, que volta tocar a cabeceira co campo do filtro.
- Desde un recurso de rede (`\\servidor\recurso\`) ou desde a raíz dunha distribución de WSL (`\\wsl.localhost\Ubuntu\`), subir leva a This PC, que só ten as letras das unidades: non se volta ao recurso navegando, só abrindo outra vez o panel no cartafol da tab. Decidido contigo, despois da documentación do código: na 5.6, que adapta as rutas de WSL.
- As tabs córrense para a dereita, a xanela máis estreita é máis ancha, e todas as comprobacións con xanela que replican a barra tiveron que cambiar.
- O panel non lembra onde se deixou, se a tab cambia de cartafol, e as ocultas voltan agochadas cada vez que meiga empeza.

## Referencias

- [Tecnoloxías › Os paneis de cartafoles noutros programas](../tecnoloxias.md#74-os-paneis-de-cartafoles-noutros-programas).
- [Código › meiga-core](../codigo/meiga-core.md) e [Código › meiga](../codigo/meiga.md).
- [Subfases › 5.2 · Panel do explorador](../subfases/5.2-panel.md).

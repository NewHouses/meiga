# ADR 0039 · O filtro do explorador

- **Estado:** Aceptado; concretado polo [ADR 0043](0043-os-orzamentos-do-explorador.md)
- **Data:** 2026-12-02
- **Relacionados:** [ADR 0014](0014-o-teclado.md), [ADR 0030](0030-o-campo-de-texto.md), [ADR 0031](0031-o-nome-das-tabs.md), [ADR 0037](0037-a-listaxe-dos-cartafoles.md), [ADR 0038](0038-o-panel-do-explorador.md)

## Contexto

- **O que pide o plan.** A 5.3 fai o filtro do explorador: atopar o que buscas escribindo poucas letras, cun algoritmo propio que non distinga maiúsculas nin acentos («cancion» atopa «canción»), que resalte as letras que coinciden, con probas e un *benchmark*; feito cando filtrar 5 000 entradas leve menos de 16 ms por tecla. Detrás veñen a 5.4, a busca recursiva, cos seus resultados mesturados cos do cartafol, e a 5.5, que leva a shell da tab ao cartafol escollido.
- **O que había.** O modelo do explorador xa tiña as entradas que mostra, sen as ocultas ou con elas, e a seleccionada ([ADR 0037](0037-a-listaxe-dos-cartafoles.md)). No panel, as letras non facían nada, e Retroceso subía ao cartafol de arriba ([ADR 0038](0038-o-panel-do-explorador.md)). O campo de texto da 3.2 xa dicía que o usaría o filtro, que se movería pola lista con ↑ e ↓ ([ADR 0030](0030-o-campo-de-texto.md)). E na 5.2 deixouse para esta subfase o rato, que non chegaba a This PC nin a outra unidade.
- **Noutros programas.** Os buscadores difusos, coma fzf, a paleta de ordes do Windows Terminal, Zed e Helix, buscan as letras en orde, con ocos entre elas, e ordenan polo mellor xeito de casalas; os exploradores de arquivos, coma o de VS Code, yazi, lf, ranger e Total Commander, deixan a orde do cartafol. fzf e Helix só ignoran os acentos dunha letra do filtro que non o leva, lf ignóraos sempre, cunha táboa latina, e o Windows Terminal e VS Code non os ignoran. A paleta do Windows Terminal borra o texto co primeiro Esc e pecha co segundo; nnn borra o filtro ao cambiar de cartafol, e yazi e lf lembran o de cada un ([Tecnoloxías › Os filtros difusos noutros programas](../tecnoloxias.md#75-os-filtros-difusos-noutros-programas)).
- **O que custa.** Nun prototipo, fóra do repositorio, filtrar e ordenar 5 000 nomes levou na peor tecla menos dun 8 % dos 16 ms co mellor xeito de casar as letras, e arredor dun 3 % co primeiro xeito que atopa ou só mirando se as letras van en orde: os tres, moi por debaixo dos 16 ms.

## Decisión

1. **O algoritmo** (decidido contigo): un nome casa co filtro se ten as súas letras en orde, con calquera cousa entre elas. Cada letra suma puntos, e máis ao principio do nome ou dunha palabra, despois dun signo coma `.`, `_` ou `-`, nunha maiúscula despois dunha minúscula (*camelCase*), nun díxito despois dunha letra e nas letras seguidas, que levan polo menos a bonificación máis alta da súa racha; a primeira letra do filtro conta a súa bonificación dúas veces, e cada oco resta. Son as regras e os números de fzf, agás nas rachas, onde fzf mantén a bonificación da súa primeira letra. A puntuación é a do mellor de todos os xeitos de casar as letras, por programación dinámica, coma fzf na súa versión 2, a paleta do Windows Terminal, Zed e Helix: cada letra do filtro, en cada letra do nome onde pode ir, e coa bonificación máis alta da racha que remata alí, garda a mellor puntuación ata ela. Antes, un paso só comproba que o nome ten as letras en orde.
2. **As maiúsculas e os acentos, igual no filtro e nos nomes** (decidido contigo): cada letra pásase primeiro a minúscula, coas táboas de Unicode de Rust, e despois, unha letra latina con marcas, á súa letra base, cunha táboa propia, de 656 bytes: á, ñ, ç, ü ou ố, e tamén as que levan un trazo ou un gancho, coma ø, ł ou đ, que Unicode non descompón; e dez minúsculas que quedan fóra dela, coma ɓ, a de Ɓ, que a táboa ten. As marcas que van soltas despois da súa letra, coma nos nomes escritos en NFD, non contan. Así, «cancion» atopa «canción», e «canción» atopa «cancion».
3. **O espazo, unha letra máis** (decidido contigo): «foto 1» atopa «Foto 1 (copia).png», e os signos poden saltarse: «informefinal» atopa «informe_final.docx».
4. **A orde, pola puntuación** (decidido contigo): despois de cada tecla, a mellor entrada vai arriba, seleccionada; as que puntúan igual, na orde do panel, cos cartafoles primeiro. Sen filtro, outra vez todas, coa mesma entrada seleccionada.
5. **O resaltado, de cor e en negra** (decidido contigo): as letras que casan, coma no Quick Open de VS Code, no seu azul (`#2AAAFF`), tamén na fila seleccionada, e máis apagadas nas entradas ocultas. Só se calculan onde van nas filas que se debuxan.
6. **Unha fila para o filtro, só mentres ten texto** (decidido contigo): entre a cabeceira e as entradas, de 28 píxeles e cunha liña debaixo, coma a cabeceira. Leva unha lupa e o filtro onde as filas teñen a súa icona e o seu nome, co cursor, que pestanexa coma o do nome dunha tab, e á dereita cantas entradas casan («12 of 340»). Se non casa ningunha, no sitio das entradas di «No matching entries.».
7. **As teclas escriben no filtro, e o resto fai o mesmo ca antes** (decidido contigo): as letras, os díxitos, os signos e o espazo escriben, tamén con AltGr, co código de Alt e o teclado numérico e coas teclas mortas. Retroceso borra o último carácter, e Ctrl+Retroceso a última palabra; co filtro baleiro, Retroceso sobe, coma antes, pero o que o baleirou non sobe mentres se repite, ata que se solta. Ctrl+V e Maiús+Insert pegan nel. Alt+Retroceso e Alt+Maiús+Retroceso, que desfán e refán nun campo de texto, non fan nada co filtro, que non ten historial, coma Ctrl+Z; sen filtro, soben, coma Retroceso (decidido contigo despois da documentación do código). Esc borra o filtro e, sen filtro, pecha o panel, coma a paleta do Windows Terminal. ← → Inicio Fin ↑ ↓ RePáx AvPáx Intro Alt+↑ Ctrl+H e F5 fan o mesmo ca na 5.2: o cursor do filtro vai sempre ao seu final.
8. **O filtro bórrase ao cambiar de cartafol e ao pechar o panel** (decidido contigo): entrar, subir, ir a unha parte da ruta ou a This PC, co teclado ou co rato, empeza sen filtro, coma nnn; F5 e Ctrl+H consérvano. Mentres se le o cartafol seguinte, o panel segue mostrando o de antes, e as letras que se escriben filtran o novo cando chega, e seleccionan a súa mellor entrada.
9. **This PC, unha icona á esquerda da ruta** (decidido contigo): a da unidade das filas de This PC. Leva a This PC e selecciona alí a unidade onde estaba; acéndese baixo o punteiro e cando se preme coma as partes da ruta, e en This PC non leva a ningures. Ocupa unhas dúas celas da cabeceira.
10. **A medida** (decidido contigo): un *benchmark* en `meiga-core`, `cargo bench -p meiga-core --bench filter`, filtra os 5 000 nomes do da listaxe da 5.1, os de System32 e os dos cartafoles que se lle dean, tecla a tecla, coma o filtro do panel, e coas letras de 60 filas resaltadas; a porta é a mediana da tecla máis lenta, menos de 16 ms. A CI córreo despois do da listaxe, e non xulga. E, en local, da tecla ao fotograma na xanela, cun cartafol de 5 000 entradas.
11. **O código** (presentado contigo): o algoritmo, puro, nun módulo novo, `meiga-core::search`, coa táboa en `search/fold.rs`, e unha proba de `meiga-win` que a compara coa normalización de Windows; o filtro, no modelo do explorador, que filtra o cartafol onde vai; a fila do filtro e This PC, na disposición de `meiga-core::ui::explorer`; e no panel, o campo da 3.2 e as teclas, que a xanela lle pasa tamén ao soltalas, para Retroceso e para o código de Alt, e o portapapeis, que le ela para o pegado.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| O primeiro xeito de casar as letras, coma fzf na versión 1 e nnn | Decidido contigo: un pouco máis rápido, pero resalta peor e puntúa menos ben: «rs» en «readers.rs» resalta `reade[r][s]` e non `.[r][s]`. |
| Só letras seguidas, coma lf, Total Commander e VS Code sen o modo difuso | Decidido contigo: non sería difuso, e «cnc» xa non atoparía «canción». |
| Os acentos coma fzf e Helix: un acento no filtro só se atopa a si mesmo | Decidido contigo: igual nos dous lados, e «canción» atopa tamén «cancion». |
| Tamén os acentos do grego e do cirílico | Decidido contigo: unha táboa máis grande, e en ruso й e и son letras distintas. |
| A normalización de Windows | Non sería un algoritmo propio, e chamaríase para cada nome en cada tecla, ou habería que gardar outra copia dos nomes. |
| O espazo separa palabras, que casan en calquera orde, coma fzf e a paleta do Windows Terminal | Decidido contigo: un espazo, coma unha letra máis. |
| A orde do panel, ou os cartafoles primeiro e logo a puntuación, coma nnn | Decidido contigo: a mellor entrada, arriba e seleccionada, e cos resultados da 5.4 mesturados pola puntuación. |
| Só de cor, só en negra, ou un fondo detrás das letras, coma o explorador de VS Code | Decidido contigo: de cor e en negra, coma o seu Quick Open. |
| A fila sempre á vista, abaixo de todo, ou no sitio da ruta | Decidido contigo: quitaría unha fila ás entradas, levaría a vista lonxe da ruta, ou agocharía a ruta mentres se filtra. |
| O campo enteiro da 3.2, coas frechas para o cursor, ou unha tecla que abra o filtro | Decidido contigo: → xa non entraría nos cartafoles co filtro, e as letras non farían nada sen esa tecla. |
| Que Alt+Retroceso desfaga e Alt+Maiús+Retroceso refaga, coma no nome dunha tab, ou que fagan o mesmo ca Retroceso | Decidido contigo: o filtro non ten historial, e Ctrl+Z tampouco fai nada. |
| Xuntar as formas da mesma letra que non son maiúsculas, coma ς e σ, ſ e s ou µ e μ | Decidido contigo: coma fzf e VS Code, que tamén pasan as letras a minúscula e nada máis. |
| Compoñer as letras gregas e cirílicas coas súas marcas, nos nomes escritos descompostos | Decidido contigo: só pasa con eses nomes, raros en Windows, e faría falta outra táboa. |
| Que cada cartafol lembre o seu filtro, coma yazi e lf, ou un filtro que dure | Decidido contigo: empeza sen filtro en cada cartafol. |
| This PC coma a primeira parte da ruta, ou un botón de subir | Decidido contigo: a icona ocupa menos da cabeceira, e a ruta segue sendo unha ruta. |
| A medida da xanela tamén na CI, xulgando | Decidido contigo: os *runners* varían moito. |

## Consecuencias

**Positivas:**

- Atópase unha entrada escribindo poucas letras, sen acentos nin maiúsculas, nos cartafoles grandes tamén: a tecla máis lenta, con 5 000 entradas, leva moito menos dos 16 ms.
- A mellor entrada queda arriba e seleccionada: as letras e Intro levan a ela.
- O panel non engade fíos, e o cursor só pestanexa mentres hai filtro e a xanela ten o foco, ata o tempo de Windows.
- Co rato chégase a This PC e, por el, a outra unidade.
- O algoritmo próbase contra unha busca de todos os xeitos de casar as letras en nomes curtos, e a táboa contra Windows.

**Negativas e riscos:**

- A orde cambia mentres se escribe, e as entradas que puntúan pouco poden casar por letras soltas: o resaltado mostra por onde.
- Algúns pares non se atopan: ß non é ss, nin æ ae; as formas da mesma letra que non son maiúsculas, coma ς e σ, ſ e s ou µ e μ, tampouco; e as letras doutras escrituras, coma o grego ou o cirílico, conservan os seus acentos, agás nos nomes escritos descompostos, onde as marcas soltas non contan despois de ningunha letra: «и» atopa un «й» descomposto, pero non o normal.
- Un filtro moi longo nun nome moi longo precisa máis memoria para atopar as súas letras, que se devolve despois.
- As letras xa non poden ser atallos do panel.

## Referencias

- [Tecnoloxías › Os filtros difusos noutros programas](../tecnoloxias.md#75-os-filtros-difusos-noutros-programas).
- [Código › meiga-core](../codigo/meiga-core.md) e [Código › meiga](../codigo/meiga.md).
- [Subfases › 5.3 · Filtro difuso](../subfases/5.3-filtro.md).

# ADR 0062 · A grella compacta

- **Estado:** Aceptado
- **Data:** 2026-12-30
- **Relacionados:** [ADR 0003](0003-nucleo-vt-alacritty-terminal.md), [ADR 0016](0016-o-historial-o-tamano-e-o-zoom.md), [ADR 0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), [ADR 0057](0057-a-robustez-do-contorno.md)

A decisión 1 tomáchela ti nun formulario, o 2026-12-31, cos números de eiquí e coa opción recomendada. As outras tres son da sesión, e van con ela.

## Contexto

- **O que pide o plan.** Entre as melloras futuras está a F4: unha grella propia, duns 8 bytes por cela fronte aos 24 da de `alacritty_terminal`, «se a memoria o pide». O [ADR 0003](0003-nucleo-vt-alacritty-terminal.md) deixou a decisión para a 9.4, con datos.
- **En que se vai a memoria.** Cada cela garda o seu carácter, as súas dúas cores, os seus atributos e un punteiro para o que non cabe, coma os acentos combinados e as ligazóns: 24 bytes, tamén as baleiras. O historial medra segundo se enche, ata 10 000 liñas por defecto, e cada liña ocupa todo o ancho da grella: cheo, a 135 columnas, son 31 MB por tab. Unha tab baleira suma 2,3 MB, case todos o búfer de `vte`, que non ocupa RAM ([ADR 0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), decisión 14).
- **Medido nun *runner* da CI** (52829117484; 1920 × 1080 ao 150 %; MB; o Windows Terminal, coas súas 9 001 liñas de historial por defecto):

  | Tabs, e liñas que escribiu cada unha | meiga, privada | Windows Terminal, privada | meiga, RAM | Windows Terminal, RAM |
  |---|---|---|---|---|
  | 1, ningunha | 19,3 | 17,9 | 37,8 | 97,1 |
  | 1, 12 000 | 53,3 | 24,4 | 70,4 | 102,2 |
  | 10, ningunha | 39,9 | 65,0 | 39,4 | 294,6 |
  | 10, 1 000 | 62,1 | 79,4 | 61,2 | 314,2 |
  | 10, 12 000 | 296,6 | 134,3 | 288,4 | 369,1 |

  Cos historiais curtos, cunha soa tab os dous gastan case o mesmo de memoria privada, e con cinco ou máis, meiga gasta menos; cheos, máis do dobre, e máis con dez se se mostrasen todas: as que non se mostraran seguían a 99 columnas. Estimáronse uns 360 MB, pero, medidos no [mantemento M8](../subfases/m8-memoria.md), eran 599, porque ao agrandar a xanela cada tab quedaba con memoria de máis; desde o M8, son 399. De RAM, meiga gastou menos en todos os casos.
- **No uso real, os historiais non se enchen.** No día de traballo da [2.10](../subfases/2.10-porta.md), con ata 8 tabs, a maioría con Copilot CLI, meiga usou de media menos memoria privada ca unha soa tab co historial cheo: as ferramentas a pantalla enteira, e as que escriben no mesmo sitio, case non botan liñas ao historial. No pico do día, chegou ao que ocuparían arredor de dous historiais cheos.
- **O texto só ocupa unha parte de cada fila.** Cun historial de 10 000 liñas a 135 columnas, calculado sen xanela coas celas de verdade (MB):

  | Saída | O texto ocupa | Agora | 8 bytes por cela, a F4 | Agora, coas filas cortadas onde remata o seu texto | Texto e tramos de atributos |
  |---|---|---|---|---|---|
  | `git log -p` | 30 % | 31,2 | 10,6 | 9,7 | 1,0 |
  | Código fonte | 31 % | 31,3 | 10,6 | 9,9 | 1,0 |
  | A saída masiva | 59 % | 31,3 | 10,6 | 18,7 | 2,5 |
  | Código fonte, a 209 columnas | 20 % | 48,3 | 16,3 | 9,9 | 1,0 |

## Decisión

1. **A F4 non se fai** (decidido contigo): meiga segue coa grella de `alacritty_terminal`. No uso real aforraría, de media, menos de 20 MB; e unha grella propia sería escribir outra vez o núcleo do terminal, que o [ADR 0003](0003-nucleo-vt-alacritty-terminal.md) escolleu porque é correcto e está probado.
2. **Se a memoria o pide algún día, o que hai que cambiar é o historial, e non a cela.** Cortar cada fila onde remata o seu texto aforra o mesmo ca as celas de 8 bytes cun texto normal, sen tocar ningunha cela, e deixa de depender do ancho da xanela; e gardala coma texto e tramos de atributos, coma o Windows Terminal, ocupa dez veces menos: aforraría 30 dos 31 MB, fronte a 21. Serían un cambio na `Storage` de `alacritty_terminal`, proposto no seu proxecto ou nunha copia nosa.
3. **Cando miralo outra vez:** se nun día de traballo meiga pasa de media dos 200 MB privados, o que darían entre cinco e sete tabs co historial cheo, ou se o normal pasa a ser traballar con saídas longas en moitas tabs á vez.
4. **Mentres, abonda con `history_size`,** en `config.toml`, desde a 8.6 ([ADR 0057](0057-a-robustez-do-contorno.md), decisión 3): con 2 000 liñas, o historial dunha tab chea ocupa a quinta parte.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| A F4, unha grella propia de 8 bytes por cela | Escribir outra vez o núcleo do terminal, os meses que o ADR 0003 quixo aforrar, para gañar o mesmo ca cortando as filas. |
| Cortar agora as filas do historial, cunha copia de `alacritty_terminal` | Manter unha copia do núcleo, e xuntala outra vez con cada versión nova, para uns MB que no uso real non se notan. |
| Un historial por defecto máis curto, coma 5 000 liñas | Aforra a metade nas tabs cheas, pero quítalle a todos o que se decidiu na 1.9; quen queira, xa o pode poñer. |
| Comprimir o historial que ninguén mira | Windows xa comprime as páxinas que levan tempo sen usarse, cando fai falta RAM. |

## Consecuencias

**Positivas:**

- O núcleo segue sendo o de Alacritty, coas súas correccións.
- A F4 queda pechada con números, e co camiño bo apuntado para se algún día fai falta.

**Negativas e riscos:**

- Quen encha o historial de moitas tabs verá meiga con máis memoria privada ca o Windows Terminal: 297 MB fronte a 134 con 10 tabs cheas, e 399 se se mostran todas despois de maximizar a xanela (599 ata o M8). Mitigación: `history_size`.

## Referencias

- `Cell`, en [`cell.rs`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/cell.rs), e `Storage`, en [`storage.rs`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/grid/storage.rs), de `alacritty_terminal` 0.26.0.
- As filas do Windows Terminal, texto e tramos de atributos: [`Row.hpp`](https://github.com/microsoft/terminal/blob/v1.25.3131.0/src/buffer/out/Row.hpp).

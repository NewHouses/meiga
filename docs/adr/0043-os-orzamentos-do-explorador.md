# ADR 0043 · Os orzamentos do explorador

- **Estado:** Aceptado
- **Data:** 2026-12-05
- **Relacionados:** [ADR 0017](0017-os-fotogramas-por-escritorio-remoto.md), [ADR 0037](0037-a-listaxe-dos-cartafoles.md), [ADR 0038](0038-o-panel-do-explorador.md), [ADR 0039](0039-o-filtro-do-explorador.md), [ADR 0040](0040-a-busca-recursiva-do-explorador.md), [ADR 0042](0042-as-rutas-de-wsl.md)

## Contexto

- **O que pide o plan.** A 5.7 é a porta de rendemento da fase 5, a do explorador: validar a fase completa, cos escenarios e os orzamentos do explorador. Feito cando se cumpren os tempos das subfases 5.1–5.4 e non queda traballo en segundo plano.
- **Os orzamentos que había.** Listar 5 000 entradas en menos de 50 ms ([ADR 0037](0037-a-listaxe-dos-cartafoles.md)), filtralas en menos de 16 ms por tecla ([ADR 0039](0039-o-filtro-do-explorador.md)) e os primeiros resultados da busca en `source\repos` en menos de 100 ms ([ADR 0040](0040-a-busca-recursiva-do-explorador.md)). Medíanos os *benchmarks*, dentro do proceso e sen a xanela; a CI corríaos, pero non os xulgaba. O panel non tiña orzamento ([ADR 0038](0038-o-panel-do-explorador.md)); o do 9P quedara para esta porta ([ADR 0042](0042-as-rutas-de-wsl.md), decisión 13); e a memoria da busca vai co cartafol, como moito a de 100 000 nomes ([ADR 0040](0040-a-busca-recursiva-do-explorador.md)).
- **A xanela.** meiga debuxa como moito un fotograma por intervalo, 60 por segundo nunha sesión local e 30 no Escritorio remoto, e un cambio que non debuxa nada tamén conta ([ADR 0017](0017-os-fotogramas-por-escritorio-remoto.md)): o que vén menos dun intervalo despois doutro fotograma agarda polo seguinte. O rexistro dos fotogramas (`--trace-frames`) di cando empezou cada un e que zonas presentou. A porta da 2.10 mandaba as teclas coma mensaxes á xanela, coa sesión desconectada, e medía da tecla ao fotograma.
- **Os fíos.** O lector dos cartafoles é un fío por lectura, que remata só; a busca, un fío por panel, que agarda outro filtro cando o percorreu todo, e que pechar o panel remata ([ADR 0040](0040-a-busca-recursiva-do-explorador.md)). Ningún temporizador esperta a xanela co panel quedo, despois de que o cursor do filtro deixe de pestanexar. E Windows retira uns segundos despois os traballadores do seu *thread pool* que xa non usa: espertan, e rematan.

## Decisión

1. **Da tecla ao fotograma** (decidido contigo): un script do repositorio, `tools/perf/measure-explorer.ps1`, mide o `meiga.exe` de verdade, da tecla ao fotograma que mostra o seu resultado, coma a porta da 2.10: as teclas van coma mensaxes á xanela, coa sesión desconectada ou bloqueada (`-Away`), e cada unidade corre nun meiga novo, cun `APPDATA` e un `LOCALAPPDATA` seus, e cunha PowerShell que só lle di o cartafol. De cada medida, despois dunha rolda que non conta, 11 roldas: a mediana vai contra o orzamento, e o percentil 95 tamén se mira. Os tempos ata ler a liña do fotograma son unha cota alta.
2. **Os orzamentos de antes, medidos así** (decidido contigo): abrir o panel noutro cartafol ata ver as súas 5 000 entradas, e F5 ata velas lidas outra vez, menos de 50 ms; cada tecla do filtro, menos de 16 ms; e os primeiros resultados da busca en `source\repos`, pegada ou tecleada, menos de 100 ms. Concreta os [ADR 0037](0037-a-listaxe-dos-cartafoles.md), [ADR 0039](0039-o-filtro-do-explorador.md) e [ADR 0040](0040-a-busca-recursiva-do-explorador.md).
3. **Voltar abrir o panel** (decidido contigo): coas entradas que gardou, menos de 16 ms ata o seu fotograma, coma unha tecla do filtro. Concreta o [ADR 0038](0038-o-panel-do-explorador.md).
4. **O 9P** (decidido contigo): os mesmos orzamentos ca en Windows, coa distribución arrancada: abrir en 5 000 entradas e F5, menos de 50 ms; cada tecla do filtro, menos de 16 ms; e na busca, os primeiros resultados cando hai algún preto do cartafol, menos de 100 ms. Os que están fondo, que levan segundos polo 9P, e os que non existen, quedan sen orzamento: acóutaos o límite de 5 s do percorrido. Abrir o panel nunha distribución parada arráncaa, e leva segundos, sen orzamento: «Reading…» sae aos 0,3 s. Concreta o [ADR 0042](0042-as-rutas-de-wsl.md), decisión 13.
5. **O repouso** (decidido contigo): co panel aberto e quedo, despois dunha busca e de que o cursor deixe de pestanexar, e co panel pechado: ningún espertar da xanela nin dos fíos do explorador, `folder reader` e `folder search`; ningún fotograma; e 0,0 % dun núcleo. 5 s despois de pechar o panel, ningún fío do explorador. Os espertares dos fíos de Windows, coma os do seu *thread pool*, cóntanse á parte, coma na porta da 1.10, sen orzamento.
6. **A memoria** (decidido contigo): a privada, sobre a de antes de abrir o panel: menos de 1 MB máis co panel aberto en 5 000 entradas; menos de 20 MB despois dunha busca que chega ao seu límite de 100 000 nomes; e menos de 3 MB 5 s despois de pechalo, coa listaxe que garda a tab ([ADR 0038](0038-o-panel-do-explorador.md)). O total segue co orzamento de sempre: o repouso con 5 tabs, menos de 40 MB.
7. **Os *benchmarks* fallan** (decidido contigo): os da listaxe, do filtro e da busca saen co código 1 cando pasan o seu orzamento, tamén na CI, que antes só mostraba os números; e os do 9P, a listaxe en `/var/tmp` e a busca do nome de preto debaixo de `/usr`, nunha máquina con WSL: a CI non ten. Fallan tamén cando non atopan nada, que é rápido: a listaxe, se o cartafol non ten as súas 5 000 entradas, e a busca, se non atopa nada no cartafol que inventa (atopado ao documentar o código).
8. **Os escenarios de sempre** (decidido contigo): o arranque e o repouso con 5 tabs, fronte á 4.5, a última antes do explorador, para ver que o explorador, sen usalo, non engade nada.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Xulgar os orzamentos só cos *benchmarks*, dentro do proceso | Decidido contigo: non ven a xanela, nin o ritmo dos fotogramas, que é o que nota quen usa o panel. |
| Medir coa sesión conectada | Decidido contigo: coma na 2.10, sen ninguén diante, que o rato e as teclas de verdade non se metan polo medio. |
| Menos de 30 ms para voltar abrir o panel, coma abrir unha tab, ou ningún orzamento | Decidido contigo: é unha tecla coma as do filtro, e mostra o que xa ten. |
| Menos de 100 ms para listar polo 9P, ou ningún orzamento | Decidido contigo: coa distribución arrancada, o 9P vai coma Windows. |
| Un orzamento tamén para os resultados fondos polo 9P | Decidido contigo: levan segundos, porque o 9P le cada cartafol máis amodo; pediría outra forma de percorrer. |
| Ningún espertar de meiga, tamén dos fíos de Windows | Decidido contigo: habería que evitar o *thread pool*, que crea Windows; os seus traballadores rematan sós. |
| Só o total da memoria, o repouso con 5 tabs | Decidido contigo: non vería o que gasta o explorador, nin se o solta ao pechar o panel. |
| Que os *benchmarks* só mostren os números, coma ata agora | Decidido contigo: na CI van moi por baixo dos seus orzamentos, e un fallo avisaría dun cambio que os pasa. |
| Sen ADR, coma a porta da 2.10 | Decidido contigo: o [ADR 0042](0042-as-rutas-de-wsl.md) deixou o orzamento do 9P para esta porta. |

## Consecuencias

**Positivas:**

- A fase 5 pasa a súa porta: todos os tempos, dentro dos seus orzamentos, tamén polo 9P.
- O explorador, sen usalo, non engade nada: o arranque e o repouso con 5 tabs dan o mesmo ca na 4.5.
- Co panel quedo, e despois de pechalo, non queda traballo: nin fíos do explorador, nin espertares, nin fotogramas.
- A CI avisa cando un *benchmark* do explorador pasa o seu orzamento.

**Negativas e riscos:**

- No Escritorio remoto, as entradas chegan un intervalo despois do fotograma da tecla: abrir o panel e F5 dan arredor dun 70 % dos 50 ms. Nunha sesión local, o intervalo é a metade.
- O tempo dunha busca tecleada é unha cota alta: o fotograma dunha tecla pode chegar co temporizador do ritmo, xa coas súas entradas, e o script conta entón o seguinte.
- Polo 9P, os primeiros resultados de preto van máis cerca do seu orzamento ca en Windows; e unha distribución parada leva segundos en abrir.
- Na sesión activa, a memoria co panel aberto vai máis cerca do seu orzamento ca coa sesión desconectada.
- Os orzamentos do 9P só se xulgan nunha máquina con WSL. E o *benchmark* da busca supón que `readme` está preto de `/usr`, coma en Ubuntu: nunha distribución onde só estea fondo, fallaría; e onde non estea, dío, e non xulga nada.
- Os fíos de Windows seguen espertando uns segundos despois dunha busca.

## Referencias

- [Subfases › 5.7 · Porta do explorador](../subfases/5.7-porta.md).
- [Código › medición](../codigo/perf.md) e [Código › meiga-win](../codigo/meiga-win.md).

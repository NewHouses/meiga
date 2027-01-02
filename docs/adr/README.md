# ADR: rexistros de decisións de arquitectura

Un **ADR** (*Architecture Decision Record*) é un documento curto que garda unha decisión importante do proxecto: o contexto no que se tomou, a decisión, as alternativas descartadas e as súas consecuencias. Serve para entender, meses despois, por que o código é como é, e para cambiar unha decisión de forma consciente, sabendo que se perde e que se gaña.

## Regras

- Un ADR por decisión, cun número de catro cifras (`0001`, `0002`…) que nunca se reutiliza.
- Cada ADR segue o [modelo](0000-modelo.md): contexto, decisión, alternativas, consecuencias e referencias.
- Un ADR acéptase ao integrar o PR que o introduce.
- Un ADR aceptado non se reescribe. Se a decisión cambia, escríbese un ADR novo que a substitúe, e o antigo pasa ao estado *Substituído polo ADR NNNN*. Só se corrixen erratas e ligazóns.
- Se un ADR novo só precisa ou cambia unha parte dun anterior, normalmente ao implementalo, o anterior segue vixente e pasa ao estado *Aceptado; concretado polo ADR NNNN*. O ADR novo explica que parte concreta e por que.
- Estados posíbeis: *Proposto*, *Aceptado*, *Aceptado; concretado polo ADR NNNN*, *Substituído polo ADR NNNN* e *Descartado*.

## Índice

| ADR | Decisión | Estado |
|---|---|---|
| [0001](0001-rust.md) | Rust como linguaxe | Aceptado |
| [0002](0002-windows-e-renderizado-cpu.md) | Só Windows, con renderizado por CPU | Aceptado; concretado polos [0009](0009-xanela-que-non-se-ve.md) e [0010](0010-texto-con-directwrite.md) |
| [0003](0003-nucleo-vt-alacritty-terminal.md) | `alacritty_terminal` como núcleo, detrás dunha fachada | Aceptado; concretado polos [0012](0012-fachada-do-terminal.md) e [0062](0062-a-grella-compacta.md) |
| [0004](0004-conpty-empaquetado.md) | ConPTY empaquetado con meiga | Aceptado; concretado polos [0011](0011-fin-e-peche-das-sesions.md), [0014](0014-o-teclado.md) e [0052](0052-os-grafemas-e-os-emoji-en-cor.md) |
| [0005](0005-fios-e-fotogramas.md) | Modelo de fíos e fotogramas | Aceptado; concretado polos [0008](0008-temporizador-dos-fotogramas.md), [0011](0011-fin-e-peche-das-sesions.md), [0013](0013-da-saida-a-pantalla.md), [0017](0017-os-fotogramas-por-escritorio-remoto.md), [0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), [0020](0020-a-barra-de-tabs.md), [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0025](0025-moitas-tabs-e-os-indicadores.md), [0028](0028-as-sesions-fora-do-fio-da-xanela.md), [0060](0060-o-desprazamento-eficiente.md) e [0068](0068-o-anel-das-tabs-que-traballan.md) |
| [0006](0006-licenzas-e-dependencias.md) | Licenzas e dependencias | Aceptado |
| [0007](0007-integracion-coa-shell.md) | Integración coa shell | Aceptado; concretado polos [0032](0032-o-escaner-osc.md), [0033](0033-a-integracion-de-powershell.md), [0034](0034-a-integracion-de-cmd.md), [0035](0035-a-integracion-de-bash.md) e [0036](0036-o-estado-de-cada-tab.md) |
| [0008](0008-temporizador-dos-fotogramas.md) | Temporizador dos fotogramas | Aceptado |
| [0009](0009-xanela-que-non-se-ve.md) | Que se debuxa cando a xanela non se ve | Aceptado; concretado polo [0057](0057-a-robustez-do-contorno.md) |
| [0010](0010-texto-con-directwrite.md) | Texto con DirectWrite e unha caché de glifos | Aceptado; concretado polos [0016](0016-o-historial-o-tamano-e-o-zoom.md), [0052](0052-os-grafemas-e-os-emoji-en-cor.md), [0053](0053-os-caracteres-de-caixa-debuxados-por-meiga.md), [0054](0054-os-temas-e-a-aparencia.md), [0055](0055-a-configuracion-completa.md) e [0060](0060-o-desprazamento-eficiente.md) |
| [0011](0011-fin-e-peche-das-sesions.md) | Fin e peche das sesións de ConPTY | Aceptado; concretado polos [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0026](0026-o-peche-das-sesions-ao-sair.md) e [0028](0028-as-sesions-fora-do-fio-da-xanela.md) |
| [0012](0012-fachada-do-terminal.md) | A fachada do terminal | Aceptado; concretado polos [0013](0013-da-saida-a-pantalla.md), [0015](0015-o-rato-a-seleccion-e-o-portapapeis.md), [0016](0016-o-historial-o-tamano-e-o-zoom.md), [0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md), [0032](0032-o-escaner-osc.md), [0057](0057-a-robustez-do-contorno.md) e [0065](0065-o-protocolo-de-teclado-de-kitty.md) |
| [0013](0013-da-saida-a-pantalla.md) | Da saída á pantalla | Aceptado; concretado polos [0016](0016-o-historial-o-tamano-e-o-zoom.md), [0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0028](0028-as-sesions-fora-do-fio-da-xanela.md), [0054](0054-os-temas-e-a-aparencia.md) e [0056](0056-as-ligazons-da-saida-e-os-dialogos.md) |
| [0014](0014-o-teclado.md) | O teclado | Aceptado; concretado polos [0023](0023-os-atallos-de-teclado.md), [0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [0033](0033-a-integracion-de-powershell.md) e [0065](0065-o-protocolo-de-teclado-de-kitty.md) |
| [0015](0015-o-rato-a-seleccion-e-o-portapapeis.md) | O rato, a selección e o portapapeis | Aceptado; concretado polos [0016](0016-o-historial-o-tamano-e-o-zoom.md), [0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), [0023](0023-os-atallos-de-teclado.md), [0054](0054-os-temas-e-a-aparencia.md), [0056](0056-as-ligazons-da-saida-e-os-dialogos.md), [0058](0058-a-seguridade-fronte-a-saida-e-ao-pegado.md) e [0071](0071-as-caixas-de-mensaxe.md) |
| [0016](0016-o-historial-o-tamano-e-o-zoom.md) | O historial, o tamaño e o zoom | Aceptado; concretado polos [0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), [0023](0023-os-atallos-de-teclado.md), [0055](0055-a-configuracion-completa.md) e [0057](0057-a-robustez-do-contorno.md) |
| [0017](0017-os-fotogramas-por-escritorio-remoto.md) | 30 fotogramas por segundo por Escritorio remoto e 60 en local | Aceptado; concretado polos [0055](0055-a-configuracion-completa.md) e [0060](0060-o-desprazamento-eficiente.md) |
| [0018](0018-o-modelo-das-tabs.md) | O modelo das tabs | Aceptado; concretado polos [0019](0019-varias-sesions-e-tabs-en-segundo-plano.md), [0020](0020-a-barra-de-tabs.md), [0021](0021-os-menus-e-o-menu-da-tab.md), [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0044](0044-o-modelo-dos-grupos.md), [0049](0049-o-gardado-da-sesion.md) e [0050](0050-a-restauracion-preguiceira.md) |
| [0019](0019-varias-sesions-e-tabs-en-segundo-plano.md) | Varias sesións e as tabs en segundo plano | Aceptado; concretado polos [0020](0020-a-barra-de-tabs.md), [0021](0021-os-menus-e-o-menu-da-tab.md), [0022](0022-os-perfis-e-a-configuracion.md), [0023](0023-os-atallos-de-teclado.md), [0024](0024-o-fin-do-programa-e-o-reinicio.md) e [0025](0025-moitas-tabs-e-os-indicadores.md) |
| [0020](0020-a-barra-de-tabs.md) | A barra de tabs | Aceptado; concretado polos [0021](0021-os-menus-e-o-menu-da-tab.md), [0022](0022-os-perfis-e-a-configuracion.md), [0025](0025-moitas-tabs-e-os-indicadores.md), [0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [0031](0031-o-nome-das-tabs.md), [0045](0045-a-visualizacion-dos-grupos.md), [0047](0047-o-arrastre-das-tabs.md), [0054](0054-os-temas-e-a-aparencia.md) e [0069](0069-as-tabs-en-vertical.md) |
| [0021](0021-os-menus-e-o-menu-da-tab.md) | Os menús e o menú da tab | Aceptado; concretado polos [0022](0022-os-perfis-e-a-configuracion.md), [0023](0023-os-atallos-de-teclado.md), [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0025](0025-moitas-tabs-e-os-indicadores.md), [0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [0031](0031-o-nome-das-tabs.md), [0036](0036-o-estado-de-cada-tab.md), [0044](0044-o-modelo-dos-grupos.md), [0046](0046-a-xestion-dos-grupos.md), [0054](0054-os-temas-e-a-aparencia.md), [0066](0066-a-paxina-de-configuracion.md) e [0070](0070-as-favoritas-do-explorador.md) |
| [0022](0022-os-perfis-e-a-configuracion.md) | Os perfís e a configuración | Aceptado; concretado polos [0023](0023-os-atallos-de-teclado.md), [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0033](0033-a-integracion-de-powershell.md), [0034](0034-a-integracion-de-cmd.md), [0035](0035-a-integracion-de-bash.md), [0036](0036-o-estado-de-cada-tab.md), [0040](0040-a-busca-recursiva-do-explorador.md), [0050](0050-a-restauracion-preguiceira.md), [0054](0054-os-temas-e-a-aparencia.md), [0055](0055-a-configuracion-completa.md) e [0070](0070-as-favoritas-do-explorador.md) |
| [0023](0023-os-atallos-de-teclado.md) | Os atallos de teclado | Aceptado; concretado polos [0024](0024-o-fin-do-programa-e-o-reinicio.md), [0031](0031-o-nome-das-tabs.md), [0045](0045-a-visualizacion-dos-grupos.md), [0046](0046-a-xestion-dos-grupos.md), [0054](0054-os-temas-e-a-aparencia.md), [0055](0055-a-configuracion-completa.md), [0066](0066-a-paxina-de-configuracion.md) e [0067](0067-o-tema-claro-e-o-modo.md) |
| [0024](0024-o-fin-do-programa-e-o-reinicio.md) | O fin do programa e o reinicio | Aceptado; concretado polos [0025](0025-moitas-tabs-e-os-indicadores.md), [0028](0028-as-sesions-fora-do-fio-da-xanela.md), [0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md), [0036](0036-o-estado-de-cada-tab.md), [0050](0050-a-restauracion-preguiceira.md), [0055](0055-a-configuracion-completa.md), [0056](0056-as-ligazons-da-saida-e-os-dialogos.md) e [0057](0057-a-robustez-do-contorno.md) |
| [0025](0025-moitas-tabs-e-os-indicadores.md) | Moitas tabs: o ancho mínimo, o desprazamento da barra e os indicadores | Aceptado; concretado polos [0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md), [0045](0045-a-visualizacion-dos-grupos.md), [0047](0047-o-arrastre-das-tabs.md), [0048](0048-o-arrastre-cos-grupos.md), [0055](0055-a-configuracion-completa.md), [0068](0068-o-anel-das-tabs-que-traballan.md), que cambia a súa decisión 7, e [0069](0069-as-tabs-en-vertical.md), que cambia as súas decisións 1, 2 e 3 coas tabs en vertical |
| [0026](0026-o-peche-das-sesions-ao-sair.md) | O peche das sesións ao saír | Aceptado; concretado polos [0028](0028-as-sesions-fora-do-fio-da-xanela.md) e [0036](0036-o-estado-de-cada-tab.md) |
| [0027](0027-a-barra-de-tabs-coma-barra-de-titulo.md) | A barra de tabs coma barra de título | Aceptado; concretado polos [0031](0031-o-nome-das-tabs.md), [0054](0054-os-temas-e-a-aparencia.md), [0057](0057-a-robustez-do-contorno.md), [0066](0066-a-paxina-de-configuracion.md), [0067](0067-o-tema-claro-e-o-modo.md) e [0069](0069-as-tabs-en-vertical.md) |
| [0028](0028-as-sesions-fora-do-fio-da-xanela.md) | As sesións fóra do fío da xanela | Aceptado; concretado polos [0056](0056-as-ligazons-da-saida-e-os-dialogos.md) e [0057](0057-a-robustez-do-contorno.md) |
| [0029](0029-o-titulo-da-tab-e-os-titulos-gardados.md) | O título da tab e os títulos gardados | Aceptado; concretado polo [0032](0032-o-escaner-osc.md) |
| [0030](0030-o-campo-de-texto.md) | O campo de texto | Aceptado; concretado polo [0031](0031-o-nome-das-tabs.md) |
| [0031](0031-o-nome-das-tabs.md) | O nome das tabs | Aceptado; concretado polos [0046](0046-a-xestion-dos-grupos.md) e [0049](0049-o-gardado-da-sesion.md) |
| [0032](0032-o-escaner-osc.md) | O escáner OSC | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md), [0042](0042-as-rutas-de-wsl.md), [0058](0058-a-seguridade-fronte-a-saida-e-ao-pegado.md), que cambia a súa decisión 3, e [0068](0068-o-anel-das-tabs-que-traballan.md), que cambia as súas decisións 1 e 4 |
| [0033](0033-a-integracion-de-powershell.md) | A integración de PowerShell | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md) e [0065](0065-o-protocolo-de-teclado-de-kitty.md) |
| [0034](0034-a-integracion-de-cmd.md) | A integración de cmd | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md) e [0065](0065-o-protocolo-de-teclado-de-kitty.md) |
| [0035](0035-a-integracion-de-bash.md) | A integración de bash | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md), [0042](0042-as-rutas-de-wsl.md) e [0065](0065-o-protocolo-de-teclado-de-kitty.md) |
| [0036](0036-o-estado-de-cada-tab.md) | O estado de cada tab | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md), [0042](0042-as-rutas-de-wsl.md), [0046](0046-a-xestion-dos-grupos.md) e [0068](0068-o-anel-das-tabs-que-traballan.md), que cambia a súa decisión 3 |
| [0037](0037-a-listaxe-dos-cartafoles.md) | A listaxe dos cartafoles | Aceptado; concretado polos [0042](0042-as-rutas-de-wsl.md) e [0043](0043-os-orzamentos-do-explorador.md) |
| [0038](0038-o-panel-do-explorador.md) | O panel do explorador | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md), [0042](0042-as-rutas-de-wsl.md), [0043](0043-os-orzamentos-do-explorador.md) e [0070](0070-as-favoritas-do-explorador.md) |
| [0039](0039-o-filtro-do-explorador.md) | O filtro do explorador | Aceptado; concretado polo [0043](0043-os-orzamentos-do-explorador.md) |
| [0040](0040-a-busca-recursiva-do-explorador.md) | A busca recursiva do explorador | Aceptado; concretado polos [0041](0041-as-accions-do-explorador.md), [0042](0042-as-rutas-de-wsl.md), [0043](0043-os-orzamentos-do-explorador.md) e [0055](0055-a-configuracion-completa.md) |
| [0041](0041-as-accions-do-explorador.md) | As accións do explorador | Aceptado; concretado polos [0042](0042-as-rutas-de-wsl.md), [0044](0044-o-modelo-dos-grupos.md) e [0070](0070-as-favoritas-do-explorador.md) |
| [0042](0042-as-rutas-de-wsl.md) | As rutas de WSL | Aceptado; concretado polo [0043](0043-os-orzamentos-do-explorador.md) |
| [0043](0043-os-orzamentos-do-explorador.md) | Os orzamentos do explorador | Aceptado |
| [0044](0044-o-modelo-dos-grupos.md) | O modelo dos grupos | Aceptado; concretado polos [0045](0045-a-visualizacion-dos-grupos.md), [0046](0046-a-xestion-dos-grupos.md), [0047](0047-o-arrastre-das-tabs.md), [0048](0048-o-arrastre-cos-grupos.md), [0049](0049-o-gardado-da-sesion.md) e [0050](0050-a-restauracion-preguiceira.md) |
| [0045](0045-a-visualizacion-dos-grupos.md) | A visualización dos grupos | Aceptado; concretado polos [0046](0046-a-xestion-dos-grupos.md), [0047](0047-o-arrastre-das-tabs.md), [0048](0048-o-arrastre-cos-grupos.md), [0067](0067-o-tema-claro-e-o-modo.md), [0068](0068-o-anel-das-tabs-que-traballan.md) e [0069](0069-as-tabs-en-vertical.md), que cambia a súa decisión 5 coas tabs en vertical |
| [0046](0046-a-xestion-dos-grupos.md) | A xestión dos grupos | Aceptado; concretado polo [0048](0048-o-arrastre-cos-grupos.md) |
| [0047](0047-o-arrastre-das-tabs.md) | O arrastre das tabs | Aceptado; concretado polos [0048](0048-o-arrastre-cos-grupos.md) e [0069](0069-as-tabs-en-vertical.md) |
| [0048](0048-o-arrastre-cos-grupos.md) | O arrastre cos grupos | Aceptado; concretado polo [0069](0069-as-tabs-en-vertical.md) |
| [0049](0049-o-gardado-da-sesion.md) | O gardado da sesión | Aceptado; concretado polos [0050](0050-a-restauracion-preguiceira.md) e [0051](0051-a-recuperacion-ante-erros.md) |
| [0050](0050-a-restauracion-preguiceira.md) | A restauración preguiceira | Aceptado; concretado polos [0051](0051-a-recuperacion-ante-erros.md) e [0055](0055-a-configuracion-completa.md) |
| [0051](0051-a-recuperacion-ante-erros.md) | A recuperación ante erros | Aceptado |
| [0052](0052-os-grafemas-e-os-emoji-en-cor.md) | Os grafemas e os emoji en cor | Aceptado |
| [0053](0053-os-caracteres-de-caixa-debuxados-por-meiga.md) | Os caracteres de caixa, os bloques e powerline, debuxados por meiga | Aceptado; concretado polo [0055](0055-a-configuracion-completa.md) |
| [0054](0054-os-temas-e-a-aparencia.md) | Os temas de meiga e a súa aparencia | Aceptado; concretado polos [0055](0055-a-configuracion-completa.md), [0056](0056-as-ligazons-da-saida-e-os-dialogos.md), [0066](0066-a-paxina-de-configuracion.md) e [0067](0067-o-tema-claro-e-o-modo.md) |
| [0055](0055-a-configuracion-completa.md) | A configuración completa e a súa relectura | Aceptado; concretado polos [0056](0056-as-ligazons-da-saida-e-os-dialogos.md), [0057](0057-a-robustez-do-contorno.md), [0066](0066-a-paxina-de-configuracion.md), [0067](0067-o-tema-claro-e-o-modo.md), [0068](0068-o-anel-das-tabs-que-traballan.md), [0069](0069-as-tabs-en-vertical.md), [0070](0070-as-favoritas-do-explorador.md) e [0072](0072-o-idioma.md) |
| [0056](0056-as-ligazons-da-saida-e-os-dialogos.md) | As ligazóns da saída e os diálogos dos programas | Aceptado |
| [0057](0057-a-robustez-do-contorno.md) | A robustez do contorno | Aceptado |
| [0058](0058-a-seguridade-fronte-a-saida-e-ao-pegado.md) | A seguridade fronte á saída e ao pegado | Aceptado; concretado polo [0067](0067-o-tema-claro-e-o-modo.md) |
| [0059](0059-os-perfis.md) | Os perfís | Aceptado |
| [0060](0060-o-desprazamento-eficiente.md) | O desprazamento eficiente | Aceptado; concretado polo [0069](0069-as-tabs-en-vertical.md) |
| [0061](0061-a-compilacion-optimizada.md) | A compilación optimizada | Aceptado |
| [0062](0062-a-grella-compacta.md) | A grella compacta | Aceptado |
| [0063](0063-que-se-publica.md) | Que se publica | Aceptado |
| [0064](0064-a-icona.md) | A icona | Aceptado |
| [0065](0065-o-protocolo-de-teclado-de-kitty.md) | O protocolo de teclado de kitty | Aceptado |
| [0066](0066-a-paxina-de-configuracion.md) | A páxina de configuración | Aceptado; concretado polos [0067](0067-o-tema-claro-e-o-modo.md), [0068](0068-o-anel-das-tabs-que-traballan.md), [0069](0069-as-tabs-en-vertical.md), [0070](0070-as-favoritas-do-explorador.md) e [0072](0072-o-idioma.md) |
| [0067](0067-o-tema-claro-e-o-modo.md) | O tema claro e o modo | Aceptado |
| [0068](0068-o-anel-das-tabs-que-traballan.md) | O anel das tabs que traballan | Aceptado; concretado polo [0069](0069-as-tabs-en-vertical.md), que move a súa opción de sección |
| [0069](0069-as-tabs-en-vertical.md) | As tabs en vertical | Aceptado |
| [0070](0070-as-favoritas-do-explorador.md) | Un terminal nun cartafol co rato, e as favoritas | Aceptado |
| [0071](0071-as-caixas-de-mensaxe.md) | As caixas de mensaxe coas cores do tema | Aceptado; concretado polo [0072](0072-o-idioma.md) |
| [0072](0072-o-idioma.md) | O idioma: o inglés e o galego | Aceptado |

## Como se relacionan

```mermaid
graph TD
    A1["0001 Rust"] --> A3["0003 alacritty_terminal"]
    A1 --> A6["0006 Licenzas"]
    A2["0002 Windows e CPU"] --> A4["0004 ConPTY"]
    A2 --> A5["0005 Fíos e fotogramas"]
    A2 --> A9["0009 Xanela que non se ve"]
    A2 --> A10["0010 Texto con DirectWrite"]
    A3 --> A7["0007 Integración coa shell"]
    A3 --> A10
    A3 --> A12["0012 Fachada do terminal"]
    A4 --> A5
    A4 --> A11["0011 Fin e peche das sesións"]
    A5 --> A8["0008 Temporizador dos fotogramas"]
    A5 --> A9
    A5 --> A11
    A5 --> A12
    A6 --> A3
    A6 --> A4
    A6 --> A10
    A7 --> A12
    A5 --> A13["0013 Da saída á pantalla"]
    A8 --> A13
    A10 --> A13
    A11 --> A13
    A12 --> A13
    A4 --> A14["0014 O teclado"]
    A12 --> A14
    A13 --> A14
    A4 --> A15["0015 O rato, a selección e o portapapeis"]
    A12 --> A15
    A13 --> A15
    A14 --> A15
    A4 --> A16["0016 O historial, o tamaño e o zoom"]
    A5 --> A16
    A10 --> A16
    A12 --> A16
    A13 --> A16
    A15 --> A16
    A2 --> A17["0017 Os fotogramas por Escritorio remoto"]
    A5 --> A17
    A8 --> A17
    A5 --> A18["0018 O modelo das tabs"]
    A11 --> A18
    A5 --> A19["0019 Varias sesións e as tabs en segundo plano"]
    A11 --> A19
    A13 --> A19
    A15 --> A19
    A16 --> A19
    A18 --> A19
    A2 --> A20["0020 A barra de tabs"]
    A5 --> A20
    A10 --> A20
    A13 --> A20
    A15 --> A20
    A18 --> A20
    A19 --> A20
    A2 --> A21["0021 Os menús e o menú da tab"]
    A8 --> A21
    A14 --> A21
    A15 --> A21
    A18 --> A21
    A19 --> A21
    A20 --> A21
    A4 --> A22["0022 Os perfís e a configuración"]
    A6 --> A22
    A14 --> A22
    A15 --> A22
    A19 --> A22
    A20 --> A22
    A21 --> A22
    A14 --> A23["0023 Os atallos de teclado"]
    A15 --> A23
    A16 --> A23
    A19 --> A23
    A21 --> A23
    A22 --> A23
    A5 --> A24["0024 O fin do programa e o reinicio"]
    A11 --> A24
    A13 --> A24
    A18 --> A24
    A19 --> A24
    A21 --> A24
    A22 --> A24
    A23 --> A24
    A5 --> A25["0025 Moitas tabs e os indicadores"]
    A8 --> A25
    A16 --> A25
    A19 --> A25
    A20 --> A25
    A21 --> A25
    A24 --> A25
    A5 --> A26["0026 O peche das sesións ao saír"]
    A11 --> A26
    A19 --> A26
    A24 --> A26
    A2 --> A27["0027 A barra de tabs coma barra de título"]
    A5 --> A27
    A8 --> A27
    A14 --> A27
    A20 --> A27
    A21 --> A27
    A23 --> A27
    A25 --> A27
    A4 --> A28["0028 As sesións fóra do fío da xanela"]
    A5 --> A28
    A11 --> A28
    A13 --> A28
    A19 --> A28
    A24 --> A28
    A26 --> A28
    A3 --> A29["0029 O título da tab e os títulos gardados"]
    A4 --> A29
    A12 --> A29
    A13 --> A29
    A20 --> A29
    A22 --> A29
    A24 --> A29
    A2 --> A30["0030 O campo de texto"]
    A6 --> A30
    A10 --> A30
    A14 --> A30
    A15 --> A30
    A20 --> A30
    A21 --> A30
    A23 --> A30
    A29 --> A30
    A14 --> A31["0031 O nome das tabs"]
    A15 --> A31
    A20 --> A31
    A21 --> A31
    A23 --> A31
    A24 --> A31
    A27 --> A31
    A29 --> A31
    A30 --> A31
    A7 --> A32["0032 O escáner OSC"]
    A12 --> A32
    A29 --> A32
    A7 --> A33["0033 A integración de PowerShell"]
    A14 --> A33
    A22 --> A33
    A24 --> A33
    A32 --> A33
    A7 --> A34["0034 A integración de cmd"]
    A22 --> A34
    A32 --> A34
    A33 --> A34
    A7 --> A35["0035 A integración de bash"]
    A22 --> A35
    A32 --> A35
    A33 --> A35
    A34 --> A35
    A7 --> A36["0036 O estado de cada tab"]
    A21 --> A36
    A22 --> A36
    A24 --> A36
    A26 --> A36
    A32 --> A36
    A35 --> A36
    A2 --> A37["0037 A listaxe dos cartafoles"]
    A5 --> A37
    A36 --> A37
    A5 --> A38["0038 O panel do explorador"]
    A21 --> A38
    A23 --> A38
    A27 --> A38
    A36 --> A38
    A37 --> A38
    A14 --> A39["0039 O filtro do explorador"]
    A30 --> A39
    A31 --> A39
    A37 --> A39
    A38 --> A39
    A5 --> A40["0040 A busca recursiva do explorador"]
    A22 --> A40
    A36 --> A40
    A37 --> A40
    A38 --> A40
    A39 --> A40
    A14 --> A41["0041 As accións do explorador"]
    A15 --> A41
    A22 --> A41
    A32 --> A41
    A33 --> A41
    A34 --> A41
    A35 --> A41
    A36 --> A41
    A38 --> A41
    A40 --> A41
    A7 --> A42["0042 As rutas de WSL"]
    A22 --> A42
    A32 --> A42
    A35 --> A42
    A36 --> A42
    A37 --> A42
    A38 --> A42
    A40 --> A42
    A41 --> A42
    A17 --> A43["0043 Os orzamentos do explorador"]
    A37 --> A43
    A38 --> A43
    A39 --> A43
    A40 --> A43
    A42 --> A43
    A18 --> A44["0044 O modelo dos grupos"]
    A21 --> A44
    A41 --> A44
    A2 --> A45["0045 A visualización dos grupos"]
    A20 --> A45
    A23 --> A45
    A25 --> A45
    A44 --> A45
    A21 --> A46["0046 A xestión dos grupos"]
    A23 --> A46
    A31 --> A46
    A36 --> A46
    A44 --> A46
    A45 --> A46
    A20 --> A47["0047 O arrastre das tabs"]
    A25 --> A47
    A27 --> A47
    A44 --> A47
    A45 --> A47
    A25 --> A48["0048 O arrastre cos grupos"]
    A44 --> A48
    A45 --> A48
    A46 --> A48
    A47 --> A48
    A5 --> A49["0049 O gardado da sesión"]
    A8 --> A49
    A18 --> A49
    A22 --> A49
    A24 --> A49
    A26 --> A49
    A31 --> A49
    A36 --> A49
    A42 --> A49
    A44 --> A49
    A45 --> A49
    A5 --> A50["0050 A restauración preguiceira"]
    A18 --> A50
    A21 --> A50
    A22 --> A50
    A24 --> A50
    A25 --> A50
    A36 --> A50
    A42 --> A50
    A44 --> A50
    A49 --> A50
    A16 --> A51["0051 A recuperación ante erros"]
    A22 --> A51
    A27 --> A51
    A36 --> A51
    A42 --> A51
    A49 --> A51
    A50 --> A51
    A2 --> A52["0052 Os grafemas e os emoji en cor"]
    A4 --> A52
    A10 --> A52
    A12 --> A52
    A13 --> A52
    A30 --> A52
    A46 --> A52
    A2 --> A53["0053 Os caracteres de caixa debuxados por meiga"]
    A10 --> A53
    A52 --> A53
    A10 --> A54["0054 Os temas e a aparencia"]
    A13 --> A54
    A15 --> A54
    A20 --> A54
    A21 --> A54
    A22 --> A54
    A23 --> A54
    A27 --> A54
    A45 --> A54
    A46 --> A54
    A10 --> A55["0055 A configuración completa"]
    A16 --> A55
    A17 --> A55
    A22 --> A55
    A23 --> A55
    A24 --> A55
    A25 --> A55
    A40 --> A55
    A50 --> A55
    A53 --> A55
    A54 --> A55
    A11 --> A56["0056 As ligazóns e os diálogos"]
    A13 --> A56
    A15 --> A56
    A24 --> A56
    A28 --> A56
    A54 --> A56
    A55 --> A56
    A2 --> A57["0057 A robustez do contorno"]
    A4 --> A57
    A5 --> A57
    A9 --> A57
    A12 --> A57
    A16 --> A57
    A24 --> A57
    A27 --> A57
    A28 --> A57
    A55 --> A57
    A3 --> A58["0058 A seguridade fronte á saída e ao pegado"]
    A12 --> A58
    A15 --> A58
    A32 --> A58
    A56 --> A58
    A2 --> A59["0059 Os perfís"]
    A5 --> A59
    A10 --> A59
    A2 --> A60["0060 O desprazamento eficiente"]
    A5 --> A60
    A10 --> A60
    A17 --> A60
    A59 --> A60
    A1 --> A61["0061 A compilación optimizada"]
    A6 --> A61
    A59 --> A61
    A60 --> A61
    A3 --> A62["0062 A grella compacta"]
    A16 --> A62
    A57 --> A62
    A6 --> A63["0063 Que se publica"]
    A59 --> A63
    A6 --> A64["0064 A icona"]
    A54 --> A64
    A12 --> A65["0065 O protocolo de teclado de kitty"]
    A14 --> A65
    A33 --> A65
    A34 --> A65
    A35 --> A65
    A10 --> A66["0066 A páxina de configuración"]
    A21 --> A66
    A22 --> A66
    A23 --> A66
    A27 --> A66
    A38 --> A66
    A49 --> A66
    A54 --> A66
    A55 --> A66
    A23 --> A67["0067 O tema claro e o modo"]
    A27 --> A67
    A45 --> A67
    A54 --> A67
    A55 --> A67
    A58 --> A67
    A66 --> A67
    A5 --> A68["0068 O anel das tabs que traballan"]
    A25 --> A68
    A32 --> A68
    A36 --> A68
    A45 --> A68
    A55 --> A68
    A66 --> A68
    A20 --> A69["0069 As tabs en vertical"]
    A25 --> A69
    A27 --> A69
    A45 --> A69
    A47 --> A69
    A48 --> A69
    A55 --> A69
    A60 --> A69
    A66 --> A69
    A68 --> A69
    A21 --> A70["0070 Un terminal nun cartafol co rato, e as favoritas"]
    A22 --> A70
    A38 --> A70
    A41 --> A70
    A42 --> A70
    A55 --> A70
    A66 --> A70
    A69 --> A70
    A15 --> A71["0071 As caixas de mensaxe coas cores do tema"]
    A54 --> A71
    A67 --> A71
    A55 --> A72["0072 O idioma: o inglés e o galego"]
    A66 --> A72
    A71 --> A72
```

Cada frecha significa «condiciona»: por exemplo, a política de licenzas (0006) limita que núcleo de terminal (0003) e que ConPTY (0004) se poden usar.

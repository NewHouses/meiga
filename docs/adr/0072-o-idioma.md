# ADR 0072 · O idioma: o inglés e o galego

- **Estado:** Aceptado
- **Data:** 2027-01-02
- **Relacionados:** [ADR 0021](0021-os-menus-e-o-menu-da-tab.md), [ADR 0023](0023-os-atallos-de-teclado.md), [ADR 0038](0038-o-panel-do-explorador.md), [ADR 0055](0055-a-configuracion-completa.md), [ADR 0066](0066-a-paxina-de-configuracion.md), [ADR 0071](0071-as-caixas-de-mensaxe.md)

Pedíchelo ti, o 2027-01-02: «mete que se poda cambiar o idioma (os idiomas dispinhibeis deben ser galego e ingles) en galego usar as fromas por en lugares de ponher, terminacions en -abel e -abeis, usar voltar en lugares de vovler, eiqui en lugares de aqui». O resto é da sesión.

## Contexto

- **Todos os textos estaban en inglés**, escritos no código onde se usan. Decidírano así, entre outros, os ADR 0021, 0038, 0066 e 0071.
- **Non todos os escribe o fío da xanela.** Tamén os escriben os fíos das sesións, os que len cartafoles e o que abre ligazóns.
- **A configuración reléese sen reiniciar** ([ADR 0055](0055-a-configuracion-completa.md)), e a páxina aplica cada cambio no momento ([ADR 0066](0066-a-paxina-de-configuracion.md)). O idioma ten que facer o mesmo.

## Decisión

1. **Dous idiomas, o inglés e o galego.** Por defecto, o inglés, para que nada cambie a quen xa usa meiga.
2. **A clave é `language`, na raíz de `config.toml`**, con `"english"` ou `"galician"`. Un valor que non é ningún dos dous é un problema, coma nas outras claves, e queda o inglés.
3. **Na páxina é a primeira fila de *Appearance*.** As opcións son «English» e «Galego», cada unha no seu idioma.
4. **O cambio vale no momento**, en todas as tabs. O que xa está escrito nun terminal queda coma estaba.
5. **Os dous textos van xuntos no código**, onde se usan, con `pick` ou `phrase!`. Así non se pode engadir un texto nun só idioma.
6. **O idioma é do proceso**, nunha variábel atómica, e non un parámetro que pase por todas as funcións.
7. **Os problemas de `config.toml` saen no idioma que pide o propio arquivo**, aínda que a clave vaia despois deles.
8. **A norma do galego:** *pór* e non *poñer*, *-ábel* e *-ábeis*, *voltar* e non *volver*, e *eiquí* e non *aquí*.
9. **Os nomes das teclas que se mostran tamén se traducen**, coma «Maiús» e «Supr». Os que se escriben en `config.toml` non: o mesmo arquivo serve nos dous idiomas.
10. **Seguen en inglés** a axuda da liña de comandos, os rexistros, os erros de sintaxe do *crate* `toml` e o exemplo de `config.toml`. Os erros de Windows veñen no idioma de Windows.

Isto cambia o que din do inglés os ADR [0021](0021-os-menus-e-o-menu-da-tab.md), [0038](0038-o-panel-do-explorador.md) (decisión 10), [0066](0066-a-paxina-de-configuracion.md) (decisión 3) e [0071](0071-as-caixas-de-mensaxe.md) (decisión 6): agora van en inglés ou en galego, segundo `language`.

## Alternativas consideradas

| Alternativa | Por que se descarta |
|---|---|
| Arquivos de traducións, coma os de Fluent ou gettext | Unha dependencia e un formato máis para dous idiomas. Un texto que falta só se vería ao executar. |
| Os recursos de textos de Windows (`STRINGTABLE`) | `meiga-core` non depende de Windows, e escribe moitos dos textos. |
| Coller por defecto o idioma de Windows | Cambiaría os textos a quen xa usa meiga sen que o pedise. Pódese engadir máis adiante cun valor `"auto"`. |
| Pasar o idioma coma parámetro | Habería que levalo por case todas as funcións que escriben textos, tamén polos `Display` dos erros, que non admiten parámetros. |
| Aplicalo ao reiniciar | O resto da configuración cambia no momento. |

## Consecuencias

**Positivas:**

- O compilador comproba que cada texto ten os dous idiomas e os mesmos valores.
- Sen dependencias novas.

**Negativas e riscos:**

- Un terceiro idioma obrigaría a tocar cada texto.
- O executábel leva sempre os textos dos dous idiomas.
- As comprobacións de `tools/` len os textos en inglés, o idioma por defecto. O galego compróbano as probas de Rust.

## Referencias

- Código › meiga-core: [`language.rs`](../codigo/meiga-core.md#cratesmeiga-coresrclanguagers), [`config.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcconfigrs) e [`settings.rs`](../codigo/meiga-core.md#cratesmeiga-coresrcsettingsrs).
- Arquitectura: [O idioma](../arquitectura.md#o-idioma).

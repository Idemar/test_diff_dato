# Test program for diff. mellom to datoer

Lære hvordan dato fungerer i **rust**.
Jeg bruker **Chrono** crate. Fant ut at **NativeDate** kan brukes om du ikke trenger tidsoner, bare dato.

Programmet er inspirert av å finne dager mellom to datoer.

I dette eksempelet om et produkt er innenfor garanti eller reklamasjon. Ut i fra kjøpsdato og når produktet ble rapportet for feil eller mangler.

Flere måter og beregne dette på. Jeg valgte å sjekke antall dager mellom kjøpsdato og rapportdato.

Eksempelet jeg bruker her er en fast garanti på 2 år.

```rust
const GARANTI: u32 = 365 * 2;
```
Og reklamasjon på 5 år.

```rust
const REKLAMASJON: u32 = 365 * 5;
```

*Dette er bare et eksempel, kan også skrive om koden så disse kan overskrives. Så du kan legge inn annen garantitid eller reklamasjon*

Programmet ber bruker om å legger inn **kjøpsdato** og **rapportdato**

Programmet bergner diff. mellom datoene.

Skriver ut om:
- Produktet er innenfor garantitiden på 2 år.
- Garantitiden er utgått, men er innenfor reklamasjonstiden på 5 år.
- Både garanti og reklamasjonstiden er utgått

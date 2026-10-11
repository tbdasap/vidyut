# Lisp expressions for `evaluate_lisp_expression`

`examples/evaluate_lisp_expression.rs` derives Sanskrit words from a short Lisp-style expression
and prints the full *prakriyā* (step-by-step derivation) for each result.

```sh
cargo run --example evaluate_lisp_expression -- "(tiN (:dhatu (BU BvAdi)) (Lat Kartari Prathama eka))"
```

Debug builds also print debug information. Use `--release` to leave it out.

All Sanskrit text is in **SLP1** (`kf` = कृ, `A` = ा, `S` = श, `zW` = ष्ठ).

## Contents

1. [Expression types](#expression-types)
2. [Values and quoting](#values-and-quoting)
3. [`tiN`: verbs](#tin-verbs)
4. [`krt`: kṛdantas](#krt-kṛdantas)
5. [`taddhita`: taddhitāntas](#taddhita-taddhitāntas)
6. [`sup`: subantas](#sup-subantas)
7. [`samasa`: compounds](#samasa-compounds)
8. [`stri`: feminine stems](#stri-feminine-stems)
9. [Chaining](#chaining)
10. [Errors and limits](#errors-and-limits)

## Expression types

```text
(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]))
(krt DHATU KRT KRT_OPTION*)
(taddhita PRATIPADIKA TADDHITA TADDHITA_OPTION*)
(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA])
(sup PRATIPADIKA)                        ; PRATIPADIKA is an avyaya
(samasa SAMASA_TYPE SUP SUP+ [stri(true)])
(stri PRATIPADIKA)
```

Building blocks:

```text
DHATU       := (:dhatu (UPADESHA GANA) OPTION*)
             | (:namadhatu (PRATIPADIKA [NAMA_SANADI]) OPTION*)

OPTION      := sanadi(SANADI+)         ; e.g. sanadi(Ric san)
             | prefixes(PREFIX+)       ; e.g. prefixes(pra upa)
             | antargana(ANTARGANA)    ; :dhatu only, e.g. antargana(Kutadi)

PRATIPADIKA := (:pratipadika TEXT)
             | (:avyaya TEXT)
             | (:krdanta DHATU KRT KRT_OPTION*)
             | (:taddhitanta PRATIPADIKA TADDHITA TADDHITA_OPTION*)

KRT_OPTION      := artha(KRT_ARTHA)    ; e.g. artha(Karta)
                 | lakara(LAKARA)      ; Satf and SAnac only
                 | prayoga(PRAYOGA)    ; Satf and SAnac only
                 | upapada(TEXT)       ; a basic pratipadika used as puM prathama ekavacana
                 | upapada(SUP)        ; a full (:sup ...) component
TADDHITA_OPTION := artha(TADDHITA_ARTHA)   ; e.g. artha(TasyaApatyam)

SUP         := (:sup PRATIPADIKA LINGA VIBHAKTI VACANA)   ; every slot is required
             | (:sup PRATIPADIKA)                         ; PRATIPADIKA is an avyaya
LINGA       := puM | strI | napuMsaka
VIBHAKTI    := praTamA | dvitIyA | tftIyA | caturTI | paYcamI | zazWI | saptamI | samboDanam
SAMASA_TYPE := Avyayibhava | Tatpurusha | Karmadharaya | Dvigu | Ekadeshin | Bahuvrihi
             | Dvandva | SamaharaDvandva
```

Options can be written `name(value ...)` or `(name value ...)`.

## Values and quoting

- **Enum values** (gana, lakara, prayoga, purusha, vacana, sanadi, antargana, krt, taddhita) can be
  an SLP1 label (`BvAdi`, `praTama`, `eka`) or the Rust variant name (`Bhvadi`, `Prathama`, `Eka`).
  Variant names are case-insensitive.
- **Artha values** are Rust variant names and must match exactly (`TasyaApatyam`, `Karta`).
- **`UPADESHA`** must be the dhātu's aupadeśika form exactly as in `dhatupatha.tsv`, including the
  accent marks: `jYA\`, not `jYA`.
- **Shell quoting.** Wrap the whole expression in double quotes, as above. Inside double quotes the
  shell keeps a `\` as it is, unless it comes before `$`, `` ` ``, `"` or another `\`. Use single
  quotes if your expression needs one of those.
- **`PURUSHA` and `VACANA` are optional.** An omitted slot expands to all of its values, and
  they are told apart by value: `(Lat Kartari Prathama)` gives 3 forms, `(Lat Kartari dvi)` gives
  the dual in every purusha, and `(Lat Kartari)` gives 9.
- **Result count.** If an expression derives 50 or more results, the tool prints a warning on
  stderr before the output.
- **Several results.** The output lists every derivation the rules allow. Optional rules and
  both padas give more than one result, and the same form can appear twice when two derivation
  paths lead to it.

## `tiN`: verbs

The examples below come from, or are checked against, the integration tests named on each line.

### Basic dhātu

| Expression | Forms |
|---|---|
| `(tiN (:dhatu (BU BvAdi)) (Lat Kartari Prathama eka))` | `Bavati` |
| `(tiN (:dhatu (BU BvAdi)) (Lat Kartari Prathama))` | `Bavati`, `BavataH`, `Bavanti` |
| `(tiN (:dhatu (BU BvAdi)) (Lat Kartari dvi))` | `BavataH`, `BavaTaH`, `BavAvaH` |
| `(tiN (:dhatu (BU BvAdi)) (Lat Karmani Prathama eka))` | `BUyate` |
| `(tiN (:dhatu (BU BvAdi) prefixes(pra)) (Lat Kartari Prathama eka))` | `praBavati` |
| `(tiN (:dhatu (qukf\Y tanAdi)) (Lit Kartari Prathama eka))` | `cakAra`, `cakre` |

### Sanādi pratyayas

| Expression | Forms |
|---|---|
| `(tiN (:dhatu (qukf\Y tanAdi) sanadi(Ric)) (Lat Kartari Prathama eka))` | `kArayati`, `kArayate` |
| `(tiN (:dhatu (jYA\ kryAdi) sanadi(san)) (Lat Kartari Prathama eka))` | `jijYAsate` |

More than one sanādi can be given in order, e.g. `sanadi(Ric san)`.

### Nāma-dhātus

A `:namadhatu` makes a verb from a pratipādika. Give the pratyaya explicitly (`kyac`, `kyaN`,
`kAmyac` or `Ric`), or leave it out and the rules in 3.1 choose it.
(Tests: `kashika_3_1.rs`, `kashika_1_3.rs`, `kaumudi_57.rs`.)

| Expression | Forms |
|---|---|
| `(tiN (:namadhatu (putra kyac)) (Lat Kartari Prathama eka))` | `putrIyati` |
| `(tiN (:namadhatu (putra kAmyac)) (Lat Kartari Prathama eka))` | `putrakAmyati` |
| `(tiN (:namadhatu (lohita)) (Lat Kartari Prathama eka))` | `lohitAyati`, `lohitAyate` (3.1.13) |
| `(tiN (:namadhatu (muRqa)) (Lat Kartari Prathama eka))` | `muRqayati`, `muRqayate` (3.1.21) |
| `(tiN (:namadhatu (senA) prefixes(aBi)) (Lat Kartari Prathama eka))` | `aBizeRayati`, `aBizeRayate` (3.1.25, 8.3.65) |

`NAMA_SANADI` is only for the pratyaya the nāma-dhātu is made with. To add a sanādi *after* it,
use `sanadi(...)`. The library does not yet apply a further sanādi after a nāma-dhātu's own
pratyaya, so such options currently have no effect on the forms.

### `Ric` on a pratipādika (ṇāv iṣṭhavat)

With `Ric`, the pratipādika behaves as if `izWan` follows (vārttika 6.4.155.1). Selected examples
from `regressions.rs` (`test_nama_dhatu_Ric`, `kaumudi_2677__test`) and `kaumudi_52.rs`
(`sk_2573`):

| Expression | Forms |
|---|---|
| `(tiN (:namadhatu (priya Ric)) (Lat Kartari Prathama eka))` | `prApayati`, `prApayate` |
| `(tiN (:namadhatu (yuvan Ric)) (Lat Kartari Prathama eka))` | `yavayati`, `kanayati` (and `-te`) |
| `(tiN (:namadhatu (bahu Ric)) (Lat Kartari Prathama eka))` | `bahayati`, `BAvayati` (and `-te`) |
| `(tiN (:namadhatu (bahu Ric) prefixes(pra)) (Lat Kartari Prathama eka))` | `prabahayati`, `praBAvayati` |
| `(tiN (:namadhatu (pawu Ric)) (Lun Kartari Prathama eka))` | `apapawat`, `apIpawat` (and variants) |

## `krt`: kṛdantas

```text
(krt DHATU KRT [artha(..)] [lakara(..)] [prayoga(..)] [upapada(TEXT)])
```

`KRT` is the SLP1 label of a kṛt pratyaya. Base kṛts are tried first, then uṇādi pratyayas.
(Tests: `kashika_1_1.rs`, `kashika_3_2.rs`.)

| Expression | Forms |
|---|---|
| `(krt (:dhatu (BU BvAdi)) tavya)` | `Bavitavya` |
| `(krt (:dhatu (BU BvAdi)) kta)` | `BUta` |
| `(krt (:dhatu (BU BvAdi)) lyuw)` | `Bavana` |
| `(krt (:dhatu (qukf\Y tanAdi)) tfc)` | `kartf` |
| `(krt (:dhatu (BU BvAdi)) Satf lakara(Lat) prayoga(Kartari))` | `Bavat` |
| `(krt (:dhatu (qukf\Y tanAdi)) aR upapada(kumBa))` | `kumBakAra` |
| `(krt (:dhatu (qukf\Y tanAdi)) wa upapada(kumBa))` | `kumBakara` |

`lakara` and `prayoga` apply only to `Satf` and `SAnac`; they default to `Lat` and `Kartari`.

An `upapada` is given as plain text, which is used as a masculine, prathamā, singular subanta.
To choose the linga, vibhakti and vacana, give a full `(:sup ...)` component instead:

| Expression | Forms |
|---|---|
| `(krt (:dhatu (qukf\Y tanAdi)) aR upapada((:sup (:pratipadika kumBa) puM dvitIyA eka)))` | `kumBakAra` |

## `taddhita`: taddhitāntas

```text
(taddhita PRATIPADIKA TADDHITA [artha(..)])
```

(Tests: `kashika_1_1.rs`, `kashika_3_4.rs`, `kashika_5_3.rs`, `kashika_6_4.rs`.)

| Expression | Forms |
|---|---|
| `(taddhita (:pratipadika upagu) aR)` | `Opagava` |
| `(taddhita (:pratipadika upagu) aR artha(TasyaApatyam))` | `Opagava` |
| `(taddhita (:pratipadika dUra) izWan)` | `davizWa` |
| `(taddhita (:pratipadika dUra) Iyasun)` | `davIyas` |
| `(taddhita (:pratipadika yuvan) izWan)` | `yavizWa`, `kanizWa` (5.3.64) |
| `(taddhita (:pratipadika vfkza) tva)` | `vfkzatva` |
| `(taddhita (:pratipadika vfkza) tal)` | `vfkzatA` |

`artha(...)` restricts the derivation to rules that apply in that sense. Without it, every
sense is allowed.

## `sup`: subantas

```text
(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA])
```

`LINGA` is required. `VIBHAKTI` and `VACANA` are optional, and an omitted slot expands to all of
its values, so you can ask for one form, one vibhakti, one vacana, or the whole paradigm. They
are told apart by value, and the vibhakti comes first if both are given.
(Tests: `kashika_1_1.rs`, `kashika_2_3.rs`, `kashika_7_3.rs`.)

| Expression | Forms |
|---|---|
| `(sup (:pratipadika bahu) puM praTamA bahu)` | `bahavaH` |
| `(sup (:pratipadika pawu) puM samboDanam eka)` | `pawo` |
| `(sup (:pratipadika vfkza) puM tftIyA dvi)` | `vfkzAByAm` |
| `(sup (:pratipadika paTin) puM praTamA eka)` | `panTAH` |
| `(sup (:pratipadika rAma) puM praTamA)` | `rAmaH`, `rAmO`, `rAmAH` (the three vacanas) |
| `(sup (:pratipadika rAma) puM dvi)` | the dual in all 8 vibhaktis |
| `(sup (:pratipadika rAma) puM)` | the full paradigm, 24 forms in vibhakti order |

When there is more than one result, each is printed under a header such as
`===== praTamA eka =====`.

### Avyayas

An avyaya takes no linga, vibhakti or vacana. Mark a plain word with `(:avyaya TEXT)`. A
krdanta whose pratyaya makes avyayas (such as `ktvA`) is detected automatically.

| Expression | Forms |
|---|---|
| `(sup (:avyaya ca))` | `ca` |
| `(sup (:krdanta (:dhatu (BU BvAdi)) ktvA))` | `BUtvA` |

## `samasa`: compounds

```text
(samasa SAMASA_TYPE SUP SUP+ [stri(true)])
```

Each pada is a full `(:sup ...)` component. For an avyaya first member (as in an avyayībhāva),
use `(:sup (:avyaya TEXT))`. The type is a Rust variant name, matched case-insensitively.
(Tests: `kashika_1_1.rs`, `kashika_2_2.rs`.)

| Expression | Forms |
|---|---|
| `(samasa Tatpurusha (:sup (:pratipadika rAjan) puM zazWI eka) (:sup (:pratipadika puruza) puM praTamA eka))` | `rAjapuruza` |
| `(samasa Avyayibhava (:sup (:avyaya upa)) (:sup (:pratipadika agni) puM praTamA eka))` | `upAgni` |
| `(samasa Bahuvrihi (:sup (:pratipadika UQa) puM praTamA eka) (:sup (:pratipadika raTa) puM praTamA eka))` | `UQaraTa` |

## `stri`: feminine stems

```text
(stri PRATIPADIKA)
```

Derives the feminine stem (the strī-pratyaya step). (Tests: `kashika_4_1.rs`.)

| Expression | Forms |
|---|---|
| `(stri (:pratipadika nara))` | `narA` |
| `(stri (:pratipadika bahu))` | `bahvI`, `bahu` |

## Chaining

A kṛdanta or taddhitānta can be the base of another derivation. Use `(:krdanta ...)` or
`(:taddhitanta ...)` where a pratipādika is expected.
(See `create_krdanta` and `create_taddhitanta` in `test_utils`, used by `kashika_1_2.rs`.)

| Expression | Forms |
|---|---|
| `(taddhita (:taddhitanta (:pratipadika upagu) aR) tva)` | `Opagavatva` |
| `(taddhita (:krdanta (:dhatu (qukf\Y tanAdi)) tfc) tva)` | `kartftva` |
| `(tiN (:namadhatu ((:krdanta (:dhatu (aSa~ BvAdi)) lyuw) kyac)) (Lat Kartari Prathama eka))` | `aSanIyati`, `aSanAyati` |

If a nested `:taddhitanta` derives several forms, the outer derivation is applied to **each** of
them and every result is printed:

| Expression | Forms |
|---|---|
| `(taddhita (:taddhitanta (:pratipadika yuvan) izWan) tva)` | `yavizWatva`, `kanizWatva` |
| `(sup (:taddhitanta (:pratipadika yuvan) izWan) puM praTamA eka)` | `yavizWaH`, `kanizWaH` |

A subanta can be a base for a kṛdanta's upapada, and for the padas of a samasa, through the
`(:sup ...)` component (see above). It cannot be the base of a `krt` or `taddhita`, since a subanta
is a finished pada.

Chains that work through `sup`:

| Expression | Forms |
|---|---|
| `(sup (:krdanta (:dhatu (qukf\Y tanAdi)) tfc) puM praTamA eka)` | `kartA` |
| `(sup (:taddhitanta (:pratipadika upagu) aR) puM praTamA eka)` | `OpagavaH` |

## Errors and limits

- An unknown enum value, option or head is an error and exits with status 1, e.g.
  `error: invalid krt value: nosuch`.
- If a derivation produces nothing, the tool prints `warning: no forms were derived.` and exits 0.
- A `:namadhatu` base must be a plain pratipadika or a `:krdanta`. A `:taddhitanta` base is not
  supported by the library, and the tool reports an error instead of passing it on.
- There is no `require` option. Results are never filtered.
- `krt` and `taddhita` take no `sanadi` or `prefixes`. Put them on the `(:dhatu ...)` inside.
- `sup` needs a linga unless the base is an avyaya. In `samasa` and nested `(:sup ...)`, the
  vibhakti and vacana are required too.
- A `samasa` needs at least two padas. `stri(true)` marks the samasa as feminine.
- `(:dhatu ...)` always needs a gana. `antargana(...)` is only for `:dhatu`.

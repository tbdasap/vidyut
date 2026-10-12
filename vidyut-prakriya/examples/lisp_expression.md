# Lisp expressions for `vidyut_cli`

`examples/vidyut_cli.rs` derives Sanskrit words from a short Lisp-style expression
and prints the full *prakriyā* (step-by-step derivation) for each result.

```sh
cargo run --example vidyut_cli -- "(tiN (:dhatu (BU BvAdi)) (Lat Kartari Prathama eka))"
```

## Interactive mode

With no arguments, the tool starts a prompt with line editing and history (saved in
`~/.vidyut_lisp_history`):

```sh
cargo run --example vidyut_cli
```

- `help` prints example expressions, and `help krt` (or any other head) prints only that head.
- `quit`, `exit` and Ctrl-D leave. Ctrl-C discards the current line.
- An expression with unbalanced parentheses continues on the next line.
- Errors are reported and the prompt continues. Piped input works too, without a prompt.

## Scripts: Devanagari and SLP1

**Input** can be SLP1, Devanagari, or a mix. Any atom with a Devanagari character is converted to
SLP1 before it is read, so this works:

```text
(sup (:pratipadika राम) puM तृतीया ३)
(tiN (:dhatu (भू भ्वादि)) (Lat Kartari))
(krt (:dhatu (डुकृञ् तनादि)) ण्वुल्)
```

Devanagari digits `१`-`७` work as the numeric vibhakti and vacana aliases. Option names and Rust
variant names (`sanadi`, `artha`, `Lat`, `TasyaApatyam`) stay ASCII.

A dhatu's upadesha may leave out its svara and anunasika markers (`\`, `^`, `~`). If the text is
not in the dhatupatha for that gana, it is compared with the markers removed, and a single match is
used: `(:dhatu (ज्ञा क्र्यादि))` finds `jYA\`. If several dhatus match, the tool lists them and asks
for the full upadesha. If none match, the text is used as written. Other it-markers (`Y`, `w`,
`q`, ...) are not ignored, so write `डुकृञ्` (`qukfY`) in full.

**Output** is SLP1 by default. In the interactive prompt:

```text
vidyut> output devanagari
vidyut> output slp1
vidyut> output
output: slp1
```

For a single expression, set `VIDYUT_OUTPUT=devanagari` in the environment. Only forms, terms and
table labels are converted. Rule codes, debug annotations and messages stay in ASCII. Tables are
aligned by display width, which can still look uneven in terminals that render conjuncts as one
cell.

Debug builds also print debug information. Use `--release` to leave it out.

The grammar and the evaluation are in the library module `vidyut_prakriya::vyakarana_lisp_wrap`
(`src/vyakarana_lisp_wrap.rs`), which returns the results as plain data (`Evaluation`) and does no
printing. `examples/vidyut_cli.rs` is the command line front end: it reads input, transliterates,
and prints. To use expressions from your own program:

```rust
use vidyut_prakriya::vyakarana_lisp_wrap::*;
use vidyut_prakriya::{Dhatupatha, Vyakarana};

let v = Vyakarana::new();
let dhatupatha = Dhatupatha::from_path("data/dhatupatha.tsv")?;
let lisp = LispEvaluator::new(&v, &dhatupatha);
let result = lisp.evaluate_str("(sup (:pratipadika rAma) puM tftIyA eka)")?;
```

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
             | 1 | 2 | 3 | 4 | 5 | 6 | 7  ; numeric aliases for praTamA ... saptamI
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
  Numbers work too: `1`-`3` for praTama, maDyama, uttama in the first slot and `1`-`3` for eka,
  dvi, bahu in the second, so `(Lat Kartari 2 3)` is `maDyama bahu`. A lone number is a purusha;
  to ask for one vacana, use its name (`dvi`).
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

### Uṇādi pratyayas

An uṇādi pratyaya is written in the same slot as any other `KRT`. There is no separate head. Base
kṛts are tried first, so a label that is both a base kṛt and an uṇādi pratyaya always means the
base kṛt.

| Expression | Forms |
|---|---|
| `(krt (:dhatu (qukf\Y tanAdi)) uR)` | `kAru` |
| `(krt (:dhatu (jIva~ BvAdi)) radAnuk)` | `jIradAnu` |
| `(krt (:dhatu (ava~ BvAdi)) wizac)` | `aviza` |
| `(krt (:dhatu (maha~ BvAdi)) wizac)` | `mahiza` |

(Tests: `kashika_1_1.rs`, `kashika_1_3.rs`.)

A valid label that does not apply to the dhatu derives nothing and prints `warning: no forms were
derived.` For example, `uR` with `kf\Y` (rather than `qukf\Y`) gives no forms, because the dhatu is
not the one the sutra names. A misspelled label is an error (`invalid krt value`).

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
are told apart by value, and the vibhakti comes first if both are given. Numbers work in both
slots: `1`-`7` for the vibhakti and `1`, `2`, `3` for eka, dvi, bahu. A number is read by position
(first slot vibhakti, second slot vacana), so a lone number is a vibhakti. To ask for one vacana in
all vibhaktis, use its name (`dvi`).
(Tests: `kashika_1_1.rs`, `kashika_2_3.rs`, `kashika_7_3.rs`.)

| Expression | Forms |
|---|---|
| `(sup (:pratipadika bahu) puM praTamA bahu)` | `bahavaH` |
| `(sup (:pratipadika pawu) puM samboDanam eka)` | `pawo` |
| `(sup (:pratipadika vfkza) puM tftIyA dvi)` | `vfkzAByAm` |
| `(sup (:pratipadika paTin) puM praTamA eka)` | `panTAH` |
| `(sup (:pratipadika rAma) puM praTamA)` | `rAmaH`, `rAmO`, `rAmAH` (the three vacanas) |
| `(sup (:pratipadika rAma) puM 3 eka)` | same as `tftIyA eka`: `rAmeRa` |
| `(sup (:pratipadika rAma) puM 3 1)` | the same: numbers are `VIBHAKTI` then `VACANA` (`1` eka, `2` dvi, `3` bahu) |
| `(sup (:pratipadika rAma) puM dvi)` | the dual in all 8 vibhaktis |
| `(sup (:pratipadika rAma) puM)` | the full paradigm, as an 8 by 3 table |

### Output shape

`sup` and `tiN` print the full prakriyā history only when both the vibhakti (or purusha) and the
vacana are given. Otherwise they print a table of just the forms, with vacanas as columns:

```text
(sup (:pratipadika rAma) puM 3)                 (sup (:pratipadika rAma) puM)
          eka     dvi       bahu                              eka     dvi    bahu
3 tftIyA  rAmeRa  rAmAByAm  rAmEH               1 praTamA     rAmaH   ...    ...
                                                ...
                                                8 samboDanam  rAma    ...    ...
```

- No vibhakti: 8 rows, one per vibhakti. A sarvanāma (`tad`, `yuzmad`, `asmad`, `sarva`, ...) has
  no samboDanam, so its table has 7 rows. (It is detected by rule 1.1.27 in the derivation.)
- A vibhakti but no vacana: one row.
- A vacana but no vibhakti: one column, with all rows.
- Several forms in one cell (variants) are joined with ` / `, and an empty cell is `-`.
- A nested base that derives several forms (such as a `:taddhitanta`) prints one table per form,
  under a `===== FORM =====` title.
- The same holds for `tiN`, with the three purushas (praTama, maDyama, uttama) as the rows.
- `tiN` derives each pada separately. A dhatu that takes both padas gets two tables, parasmaipada
  first, under `===== parasmEpadam =====` and `===== Atmanepadam =====`. A dhatu with one pada
  (including every karmani and bhAve derivation, which is Atmanepada) gets one table and no
  heading. With a single purusha and vacana, each pada's prakriya is printed under its heading.

```text
(tiN (:dhatu (ci\Y svAdi)) (Lat Kartari))
===== parasmEpadam =====
         eka     dvi               bahu
praTama  cinoti  cinutaH           cinvanti
maDyama  cinozi  cinuTaH           cinuTa
uttama   cinomi  cinvaH / cinuvaH  cinmaH / cinumaH

===== Atmanepadam =====
         eka     dvi                 bahu
praTama  cinute  cinvAte             cinvate
maDyama  cinuze  cinvATe             cinuDve
uttama   cinve   cinvahe / cinuvahe  cinmahe / cinumahe
```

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

`(:stri PRATIPADIKA)` is the feminine stem derived by `stri`, usable where a pratipādika is
expected (`PRATIPADIKA := ... | (:stri PRATIPADIKA)`). The library has no stryanta pratipādika, so
the example derives the feminine form and passes its text as a stem that already ends in a
nyāp-pratyaya. Each distinct feminine form becomes one base:

| Expression | Forms |
|---|---|
| `(sup (:stri (:pratipadika nara)) strI tftIyA eka)` | `narayA` |
| `(sup (:stri (:pratipadika deva)) strI saptamI eka)` | `devAyAm` |
| `(sup (:stri (:krdanta (:dhatu (BU BvAdi)) tavya)) strI zazWI eka)` | `BavitavyAyAH` |
| `(samasa Karmadharaya (:sup (:pratipadika mahat) strI praTamA eka) (:sup (:stri (:pratipadika nara)) strI praTamA eka))` | `mahAnarA` |

Only `sup` and `samasa` were checked with this base. Use `strI` as the linga.

A subanta can be a base for a kṛdanta's upapada, and for the padas of a samasa, through the
`(:sup ...)` component (see above). It cannot be the base of a `krt` or `taddhita`, since a subanta
is a finished pada.

Chains that work through `sup`:

| Expression | Forms |
|---|---|
| `(sup (:krdanta (:dhatu (qukf\Y tanAdi)) tfc) puM praTamA eka)` | `kartA` |
| `(sup (:taddhitanta (:pratipadika upagu) aR) puM praTamA eka)` | `OpagavaH` |

### Using a derived text as a plain stem

`(:pratipadika EXPRESSION)` derives any `tiN`, `krt`, `taddhita`, `sup`, `samasa` or `stri`
expression and uses each distinct resulting text as a basic stem. This differs from `:krdanta`
and `:taddhitanta`, which keep the derivation history, so later rules still see a krdanta:

| Expression | Forms |
|---|---|
| `(taddhita (:krdanta (:dhatu (dfha~ BvAdi)) kta) izWan)` | `dfhitezWa`, `dfQezWa` |
| `(taddhita (:pratipadika (krt (:dhatu (dfha~ BvAdi)) kta)) izWan)` | `dfhitizWa`, `draQizWa` |
| `(sup (:pratipadika (krt (:dhatu (BU BvAdi)) tavya)) puM 1 eka)` | `BavitavyaH` |

An expression with several results becomes several stems, and each is derived in turn. Prefer
`:krdanta` and `:taddhitanta` when the base's own derivation matters.

When a prakriyā is printed with its history, the derivation of the stem comes first, then a marker
line, then the derivation built on it:

```text
dfhitizWa
---------------------------
3.2.102    | dfh + kta
...
1.2.46     | dfh + i + ta
1.2.45     | dfhita
           | ==== base derived: dfhita ====
1.2.45     | dfhita
5.3.55     | dfhita + izWan
...
```

The history is only expanded in the printed output, so the stem is matched by its text. Tables
(which show only forms) are unaffected.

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

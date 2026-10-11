//! Evaluates a Lisp-style expression passed on the command line and prints the resulting
//! prakriyas. Usage:
//!
//!     cargo run --example evaluate_lisp_expression -- \
//!         "(tiN (:dhatu (jYA\\ kryAdi) sanadi(san)) (Lat Kartari Prathama eka))"
//!
//!     cargo run --example evaluate_lisp_expression -- \
//!         "(tiN (:namadhatu (putra kyac)) (Lat Kartari Prathama eka))"
//!
//! In debug mode, prakriyas will also include debug information. To exclude this debug
//! information, build with `--release` instead.
//!
//!     cargo run --example evaluate_lisp_expression -- "(krt (:dhatu (BU BvAdi)) tavya)"
//!
//!     cargo run --example evaluate_lisp_expression -- \
//!         "(taddhita (:pratipadika upagu) aR artha(TasyaApatyam))"
//!
//!     cargo run --example evaluate_lisp_expression -- \
//!         "(sup (:pratipadika rAma) puM tftIyA eka)"
//!
//!     cargo run --example evaluate_lisp_expression -- \
//!         "(samasa Tatpurusha (:sup (:pratipadika rAjan) puM zazWI eka) \
//!                             (:sup (:pratipadika puruza) puM praTamA eka))"
//!
//!     cargo run --example evaluate_lisp_expression -- "(stri (:pratipadika nara))"
//!
//! ### Grammar
//!
//! ```text
//! (tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]))
//! (krt DHATU KRT KRT_OPTION*)
//! (taddhita PRATIPADIKA TADDHITA TADDHITA_OPTION*)
//! (sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA])
//! (sup PRATIPADIKA)                          ; PRATIPADIKA is an avyaya
//! (samasa SAMASA_TYPE SUP SUP+ [stri(true)])
//! (stri PRATIPADIKA)
//!
//! SUP := (:sup PRATIPADIKA LINGA VIBHAKTI VACANA)   ; all slots required
//!      | (:sup PRATIPADIKA)                         ; PRATIPADIKA is an avyaya
//! LINGA := puM | strI | napuMsaka
//! VIBHAKTI := praTamA | dvitIyA | tftIyA | caturTI | paYcamI | zazWI | saptamI | samboDanam
//! SAMASA_TYPE := Avyayibhava | Tatpurusha | Karmadharaya | Dvigu | Ekadeshin | Bahuvrihi
//!              | Dvandva | SamaharaDvandva
//!
//! DHATU := (:dhatu (UPADESHA GANA) OPTION*)
//!        | (:namadhatu (PRATIPADIKA [NAMA_SANADI]) OPTION*)
//! OPTION := sanadi(SANADI+)          ; e.g. sanadi(Ric san)
//!         | prefixes(PREFIX+)        ; e.g. prefixes(pra upa)
//!         | antargana(ANTARGANA)     ; :dhatu only, e.g. antargana(Kutadi)
//!
//! PRATIPADIKA := (:pratipadika TEXT)
//!              | (:avyaya TEXT)
//!              | (:krdanta DHATU KRT KRT_OPTION*)                    ; a krdanta as a base
//!              | (:taddhitanta PRATIPADIKA TADDHITA TADDHITA_OPTION*) ; a taddhitanta as a base
//! KRT_OPTION := artha(KRT_ARTHA)     ; e.g. artha(Karta)
//!             | lakara(LAKARA)       ; Satf and SAnac only
//!             | prayoga(PRAYOGA)     ; Satf and SAnac only
//!             | upapada(TEXT)        ; a basic pratipadika, used as puM prathama ekavacana
//!             | upapada(SUP)         ; a full (:sup ...) component
//! TADDHITA_OPTION := artha(TADDHITA_ARTHA)  ; e.g. artha(TasyaApatyam)
//! ```
//!
//! `KRT` is an SLP1 label or variant name of a kRt pratyaya. `BaseKrt` is tried before `Unadi`.
//! `TADDHITA` is the same for taddhita pratyayas. `KRT_ARTHA` and `TADDHITA_ARTHA` are Rust variant
//! names (`Karta`, `TasyaApatyam`), matched exactly.
//!
//! Chaining: a krdanta or taddhitanta can be the base of another derivation, e.g.
//! `(taddhita (:taddhitanta (:pratipadika upagu) aR) tva)`. A `:namadhatu` base may be either a
//! bare text (`putra`) or a pratipadika expression, e.g.
//! `(:namadhatu ((:krdanta (:dhatu (aSa~ BvAdi)) lyuw) kyac))`.
//!
//! In `sup`, an omitted `VIBHAKTI` and/or `VACANA` expands to all of its values, so
//! `(sup (:pratipadika rAma) puM)` prints the whole paradigm (24 forms). They are told apart by
//! value, and the vibhakti must come first. An avyaya (`(:avyaya TEXT)`, or a krdanta such as
//! `ktvA`) takes no linga, vibhakti or vacana.
//!
//! The tool warns on stderr if an expression derives 50 or more results.
//!
//! A nested `:taddhitanta` can derive several forms. The outer derivation is applied to each
//! distinct form, and every result is printed (nothing is filtered).
//!
//! Options may also be written in the fully parenthesized form, e.g. `(sanadi san)`.
//!
//! `PURUSHA` and `VACANA` are both optional. Any slot that is omitted expands to all of its values
//! (praTama, maDyama, uttama; eka, dvi, bahu), so `(Lat Kartari Prathama)` derives three forms and
//! `(Lat Kartari)` derives nine. The two are told apart by value, so `(Lat Kartari dvi)` derives
//! the dual in every purusha. If both are given, the purusha must come first.
//!
//! For `:namadhatu`, `NAMA_SANADI` must be one of `kAmyac`, `kyaN`, `kyac` or `Ric`. If it is omitted,
//! the derivation picks the pratyaya using the rules in 3.1 (for example, `(:namadhatu (lohita))`
//! gets `kyaN` from 3.1.13). Any `sanadi(...)` option is applied *after* the nama-sanadi.
//!
//! Enum values (gana, lakara, prayoga, purusha, vacana, sanadi, antargana) may be written either
//! as their SLP1 label (`kryAdi`, `la~w`, `praTama`, `eka`) or as their Rust variant name
//! (`Kryadi`, `Lat`, `Prathama`, `Eka`). Variant names are case-insensitive.
//!
//! `UPADESHA` must be the dhatu's aupadeshika form exactly as it appears in `dhatupatha.tsv`,
//! including svaras (e.g. `jYA\`, not `jYA`). Mind your shell's quoting rules for `\`.
use std::process;
use vidyut_prakriya::args::*;
use vidyut_prakriya::{Prakriya, Vyakarana};

/// Prints the `prakriyas` provided.
fn print_prakriyas(prakriyas: &[Prakriya]) {
    for p in prakriyas {
        println!("{}", p.text());
        println!("---------------------------");
        for step in p.history() {
            let code = step.rule().code();
            let terms: Vec<_> = step
                .result()
                .iter()
                .map(|x| x.text())
                .filter(|x| !x.is_empty())
                .collect();
            let result = terms.join(" + ");
            println!("{:<10} | {}", code, result);
        }
        println!("---------------------------");
        println!("\n");
    }
}

/// The number of results at or above which we warn that the output is large.
const MANY_RESULTS: usize = 50;

/// Prints groups of prakriyas, each with an optional header.
///
/// Warns on stderr if there are no results, or if there are `MANY_RESULTS` or more.
fn print_groups(groups: &[(Option<String>, Vec<Prakriya>)]) {
    let total: usize = groups.iter().map(|(_, p)| p.len()).sum();
    if total == 0 {
        eprintln!("warning: no forms were derived.");
        return;
    }
    if total >= MANY_RESULTS {
        eprintln!(
            "warning: {} results were derived (at least {}). Consider narrowing the expression.",
            total, MANY_RESULTS
        );
    }
    for (header, prakriyas) in groups {
        if let Some(header) = header {
            println!("===== {} =====", header);
        }
        print_prakriyas(prakriyas);
    }
}

/// Prints `prakriyas`, or a warning if there are none.
fn print_prakriyas_or_warn(prakriyas: Vec<Prakriya>) {
    print_groups(&[(None, prakriyas)]);
}

/// A parsed Lisp expression.
#[derive(Debug)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}

impl Sexp {
    fn as_atom(&self) -> Result<&str, String> {
        match self {
            Sexp::Atom(s) => Ok(s),
            Sexp::List(_) => Err(format!("expected an atom but found a list: {:?}", self)),
        }
    }

    fn as_list(&self) -> Result<&[Sexp], String> {
        match self {
            Sexp::List(items) => Ok(items),
            Sexp::Atom(s) => Err(format!("expected a list but found `{}`", s)),
        }
    }
}

/// Splits `input` into `(`, `)`, and atom tokens.
fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for c in input.chars() {
        match c {
            '(' | ')' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
                tokens.push(c.to_string());
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Parses a single expression starting at `*pos`.
fn parse_sexp(tokens: &[String], pos: &mut usize) -> Result<Sexp, String> {
    let token = tokens
        .get(*pos)
        .ok_or_else(|| "unexpected end of input".to_string())?;
    *pos += 1;
    match token.as_str() {
        "(" => {
            let mut items = Vec::new();
            loop {
                match tokens.get(*pos).map(|s| s.as_str()) {
                    None => return Err("missing closing `)`".to_string()),
                    Some(")") => {
                        *pos += 1;
                        return Ok(Sexp::List(items));
                    }
                    Some(_) => items.push(parse_sexp(tokens, pos)?),
                }
            }
        }
        ")" => Err("unexpected `)`".to_string()),
        atom => Ok(Sexp::Atom(atom.to_string())),
    }
}

fn parse(input: &str) -> Result<Sexp, String> {
    let tokens = tokenize(input);
    let mut pos = 0;
    let sexp = parse_sexp(&tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err(format!("unexpected trailing input starting at `{}`", tokens[pos]));
    }
    Ok(sexp)
}

/// Parses an enum value from either its SLP1 label or its (case-insensitive) variant name.
macro_rules! parse_enum {
    ($T:ident, $s:expr) => {{
        let s: &str = $s;
        $T::iter()
            .find(|x| x.as_str() == s)
            .or_else(|| $T::iter().find(|x| format!("{:?}", x).eq_ignore_ascii_case(s)))
            .ok_or_else(|| format!("invalid {} value: `{}`", stringify!($T), s))
    }};
}

/// Options shared by `:dhatu` and `:namadhatu`.
#[derive(Default)]
struct DhatuOptions {
    sanadi: Vec<Sanadi>,
    prefixes: Vec<String>,
    antargana: Option<Antargana>,
}

/// Normalizes trailing options into `(name, values)` pairs, keeping each value as an expression.
///
/// Both `name(v1 v2)` and `(name v1 v2)` are accepted.
fn collect_raw_options(items: &[Sexp]) -> Result<Vec<(&str, Vec<&Sexp>)>, String> {
    let mut options: Vec<(&str, Vec<&Sexp>)> = Vec::new();
    let mut i = 0;
    while i < items.len() {
        match &items[i] {
            Sexp::Atom(name) => {
                let values = items
                    .get(i + 1)
                    .ok_or_else(|| format!("option `{}` is missing its values", name))?
                    .as_list()?;
                options.push((name, values.iter().collect()));
                i += 2;
            }
            Sexp::List(list) => {
                let name = list
                    .first()
                    .ok_or_else(|| "empty option list".to_string())?
                    .as_atom()?;
                options.push((name, list[1..].iter().collect()));
                i += 1;
            }
        }
    }
    Ok(options)
}

/// Like `collect_raw_options`, but every value must be an atom.
fn collect_options(items: &[Sexp]) -> Result<Vec<(&str, Vec<&str>)>, String> {
    collect_raw_options(items)?
        .into_iter()
        .map(|(name, values)| {
            let values: Result<Vec<_>, _> = values.into_iter().map(|v| v.as_atom()).collect();
            Ok((name, values?))
        })
        .collect()
}

/// Returns the single value of an option, or an error if it has none or several.
fn single_value<'a>(name: &str, values: &[&'a str]) -> Result<&'a str, String> {
    match values {
        [v] => Ok(v),
        _ => Err(format!("`{}` takes exactly one value", name)),
    }
}

/// Returns the single value of an option as an expression.
fn single_expr<'a>(name: &str, values: &[&'a Sexp]) -> Result<&'a Sexp, String> {
    match values {
        [v] => Ok(v),
        _ => Err(format!("`{}` takes exactly one value", name)),
    }
}

/// Parses the trailing options of a dhatu expression.
fn parse_options(items: &[Sexp]) -> Result<DhatuOptions, String> {
    let options = collect_options(items)?;

    let mut sanadi = Vec::new();
    let mut prefixes = Vec::new();
    let mut antargana = None;
    for (name, values) in options {
        match name {
            "sanadi" => {
                for v in values {
                    sanadi.push(parse_enum!(Sanadi, v)?);
                }
            }
            "prefixes" => prefixes.extend(values.iter().map(|x| x.to_string())),
            "antargana" => match values.as_slice() {
                [v] => antargana = Some(parse_enum!(Antargana, v)?),
                _ => return Err("`antargana` takes exactly one value".to_string()),
            },
            other => return Err(format!("unknown dhatu option: `{}`", other)),
        }
    }

    Ok(DhatuOptions {
        sanadi,
        prefixes,
        antargana,
    })
}

/// Checks that `items` starts with the atom `head`.
fn expect_head(items: &[Sexp], head: &str) -> Result<(), String> {
    match items.first().map(|x| x.as_atom()) {
        Some(Ok(h)) if h == head => Ok(()),
        _ => Err(format!("expected `({} ...)`", head)),
    }
}

/// Evaluates `(:dhatu (UPADESHA GANA) OPTION*)`.
fn eval_dhatu(sexp: &Sexp) -> Result<Dhatu, String> {
    let items = sexp.as_list()?;
    expect_head(items, ":dhatu")?;

    let base = items
        .get(1)
        .ok_or_else(|| "`:dhatu` is missing `(UPADESHA GANA)`".to_string())?
        .as_list()?;
    if base.len() != 2 {
        return Err("expected `(UPADESHA GANA)` after `:dhatu`".to_string());
    }
    let upadesha = Slp1String::from(base[0].as_atom()?).map_err(|e| format!("{:?}", e))?;
    let gana = parse_enum!(Gana, base[1].as_atom()?)?;

    let options = parse_options(&items[2..])?;
    let dhatu = match options.antargana {
        Some(a) => Dhatu::mula_with_antargana(upadesha, gana, a),
        None => Dhatu::mula(upadesha, gana),
    };
    Ok(dhatu
        .with_sanadi(&options.sanadi)
        .with_prefixes(&options.prefixes))
}

/// Evaluates `(:namadhatu (PRATIPADIKA [NAMA_SANADI]) OPTION*)`.
///
/// Returns one `Dhatu` per variant of the base (a `:taddhitanta` base can have several forms).
fn eval_namadhatu(sexp: &Sexp) -> Result<Vec<Dhatu>, String> {
    let items = sexp.as_list()?;
    expect_head(items, ":namadhatu")?;

    let base = items
        .get(1)
        .ok_or_else(|| "`:namadhatu` is missing `(PRATIPADIKA [NAMA_SANADI])`".to_string())?
        .as_list()?;
    let (text, nama_sanadi) = match base {
        [text] => (text, None),
        [text, sanadi] => {
            let sanadi = parse_enum!(Sanadi, sanadi.as_atom()?)?;
            // `Ric` is allowed too: a pratipadika can take it directly (e.g. `bahu` + `Ric`).
            if !(sanadi.is_namadhatu() || sanadi == Sanadi::Ric) {
                return Err(format!(
                    "`{}` cannot be a nama-sanadi (expected kAmyac, kyaN, kyac or Ric). \
                     To add it after the nama-dhatu, use `sanadi({})` instead.",
                    sanadi, sanadi
                ));
            }
            (text, Some(sanadi))
        }
        _ => return Err("expected `(PRATIPADIKA [NAMA_SANADI])` after `:namadhatu`".to_string()),
    };
    // A bare atom is a basic pratipadika. A list is a pratipadika expression (for chaining).
    let pratipadikas = match text {
        Sexp::Atom(text) => vec![parse_basic_pratipadika(text)?],
        list => eval_pratipadika(list)?,
    };
    // The library supports only these two kinds of nama-dhatu bases (and panics otherwise).
    if pratipadikas
        .iter()
        .any(|p| !matches!(p, Pratipadika::Basic(_) | Pratipadika::Krdanta(_)))
    {
        return Err(
            "a `:namadhatu` base must be a plain pratipadika or a `:krdanta`; \
             a `:taddhitanta` base is not supported"
                .to_string(),
        );
    }

    let options = parse_options(&items[2..])?;
    if options.antargana.is_some() {
        return Err("`antargana` is not supported on `:namadhatu`".to_string());
    }
    Ok(pratipadikas
        .into_iter()
        .map(|pratipadika| {
            Dhatu::nama(pratipadika, nama_sanadi)
                .with_sanadi(&options.sanadi)
                .with_prefixes(&options.prefixes)
        })
        .collect())
}

/// Evaluates either kind of dhatu expression.
fn eval_any_dhatu(sexp: &Sexp) -> Result<Vec<Dhatu>, String> {
    let head = sexp
        .as_list()?
        .first()
        .ok_or_else(|| "empty dhatu expression".to_string())?
        .as_atom()?;
    match head {
        ":dhatu" => Ok(vec![eval_dhatu(sexp)?]),
        ":namadhatu" => eval_namadhatu(sexp),
        other => Err(format!(
            "unknown dhatu type: `{}` (expected `:dhatu` or `:namadhatu`)",
            other
        )),
    }
}

/// Parses an `Artha` enum from its Rust variant name (e.g. `TasyaApatyam`).
///
/// The artha enums have no SLP1 labels and no `iter()`, so we go through serde instead.
fn parse_artha<'a, T: serde::Deserialize<'a>>(name: &str, value: &'a str) -> Result<T, String> {
    use serde::de::IntoDeserializer;
    let de: serde::de::value::StrDeserializer<'a, serde::de::value::Error> =
        value.into_deserializer();
    T::deserialize(de).map_err(|_| format!("invalid value for `{}`: `{}`", name, value))
}

/// Parses a krt-pratyaya from its SLP1 label or variant name.
///
/// `BaseKrt` is tried first, then `Unadi`. A few labels are in both, and `BaseKrt` wins.
fn parse_krt(s: &str) -> Result<Krt, String> {
    if let Ok(k) = parse_enum!(BaseKrt, s) {
        return Ok(Krt::from(k));
    }
    if let Ok(unadi) = parse_enum!(Unadi, s) {
        return Ok(Krt::from(unadi));
    }
    Err(format!("invalid krt value: `{}`", s))
}

fn parse_basic_pratipadika(text: &str) -> Result<Pratipadika, String> {
    Ok(Pratipadika::basic(
        Slp1String::from(text).map_err(|e| format!("{:?}", e))?,
    ))
}

/// Returns one copy of `taddhitanta` per distinct form it derives, each pinned to that form.
///
/// A nested taddhitanta must be pinned (with `require`) so that the library uses its finished
/// form as the base of the outer derivation. We do this for the user, once per derived form, so
/// that the outer derivation sees every possible base and nothing is filtered out.
fn pin_each_form(taddhitanta: Taddhitanta) -> Vec<Taddhitanta> {
    let v = Vyakarana::new();
    let mut forms: Vec<String> = Vec::new();
    for p in v.derive_taddhitantas(&taddhitanta) {
        let text = p.text();
        if !forms.contains(&text) {
            forms.push(text);
        }
    }
    forms
        .into_iter()
        .map(|form| taddhitanta.clone().with_require(form))
        .collect()
}

/// Evaluates a pratipadika expression.
///
/// ```text
/// PRATIPADIKA := (:pratipadika TEXT)
///              | (:avyaya TEXT)
///              | (:krdanta DHATU KRT OPTION*)
///              | (:taddhitanta PRATIPADIKA TADDHITA OPTION*)
/// ```
///
/// Returns one pratipadika per possible form of the base. A `:taddhitanta` can derive several
/// forms (e.g. `kanizWa` and `yavizWa`), and the outer derivation is applied to each of them.
fn eval_pratipadika(sexp: &Sexp) -> Result<Vec<Pratipadika>, String> {
    let items = sexp.as_list()?;
    let head = items
        .first()
        .ok_or_else(|| "empty pratipadika expression".to_string())?
        .as_atom()?;
    match head {
        ":pratipadika" => match items {
            [_, text] => Ok(vec![parse_basic_pratipadika(text.as_atom()?)?]),
            _ => Err("expected `(:pratipadika TEXT)`".to_string()),
        },
        ":avyaya" => match items {
            [_, text] => Ok(vec![Pratipadika::avyaya(
                Slp1String::from(text.as_atom()?).map_err(|e| format!("{:?}", e))?,
            )]),
            _ => Err("expected `(:avyaya TEXT)`".to_string()),
        },
        ":krdanta" => Ok(eval_krdanta(sexp)?
            .into_iter()
            .map(|k| Pratipadika::Krdanta(Box::new(k)))
            .collect()),
        ":taddhitanta" => Ok(eval_taddhitanta(sexp)?
            .into_iter()
            .flat_map(pin_each_form)
            .map(|t| Pratipadika::Taddhitanta(Box::new(t)))
            .collect()),
        other => Err(format!(
            "unknown pratipadika type: `{}` (expected `:pratipadika`, `:avyaya`, `:krdanta` or \
             `:taddhitanta`)",
            other
        )),
    }
}

/// Evaluates `(krt DHATU KRT OPTION*)` or `(:krdanta DHATU KRT OPTION*)`.
///
/// Returns one `Krdanta` per variant of the dhatu.
fn eval_krdanta(sexp: &Sexp) -> Result<Vec<Krdanta>, String> {
    let items = sexp.as_list()?;
    match items.first().map(|x| x.as_atom()) {
        Some(Ok("krt")) | Some(Ok(":krdanta")) => {}
        _ => return Err("expected `(krt DHATU KRT OPTION*)`".to_string()),
    }
    if items.len() < 3 {
        return Err("expected `(krt DHATU KRT OPTION*)`".to_string());
    }

    let dhatus = eval_any_dhatu(&items[1])?;
    let krt = parse_krt(items[2].as_atom()?)?;

    let mut artha = None;
    let mut lakara = None;
    let mut prayoga = None;
    let mut upapada = None;
    for (name, values) in collect_raw_options(&items[3..])? {
        let v = single_expr(name, &values)?;
        match name {
            "artha" => artha = Some(parse_artha::<KrtArtha>(name, v.as_atom()?)?),
            "lakara" => lakara = Some(parse_enum!(Lakara, v.as_atom()?)?),
            "prayoga" => prayoga = Some(parse_enum!(Prayoga, v.as_atom()?)?),
            "upapada" => upapada = Some(eval_upapada(v)?),
            other => return Err(format!("unknown krt option: `{}`", other)),
        }
    }

    let mut ret = Vec::new();
    for dhatu in dhatus {
        let mut builder = Krdanta::builder().dhatu(dhatu).krt(krt);
        if let Some(artha) = artha {
            builder = builder.artha(artha);
        }
        if let Some(lakara) = lakara {
            builder = builder.lakara(lakara);
        }
        if let Some(prayoga) = prayoga {
            builder = builder.prayoga(prayoga);
        }
        if let Some(upapada) = &upapada {
            builder = builder.upapada(upapada.clone());
        }
        ret.push(builder.build().map_err(|e| format!("{:?}", e))?);
    }
    Ok(ret)
}

/// Evaluates `(taddhita PRATIPADIKA TADDHITA OPTION*)` or `(:taddhitanta ...)`.
///
/// Returns one `Taddhitanta` per variant of the base.
fn eval_taddhitanta(sexp: &Sexp) -> Result<Vec<Taddhitanta>, String> {
    let items = sexp.as_list()?;
    match items.first().map(|x| x.as_atom()) {
        Some(Ok("taddhita")) | Some(Ok(":taddhitanta")) => {}
        _ => return Err("expected `(taddhita PRATIPADIKA TADDHITA OPTION*)`".to_string()),
    }
    if items.len() < 3 {
        return Err("expected `(taddhita PRATIPADIKA TADDHITA OPTION*)`".to_string());
    }

    let pratipadikas = eval_pratipadika(&items[1])?;
    let taddhita = parse_enum!(Taddhita, items[2].as_atom()?)?;

    let mut artha = None;
    for (name, values) in collect_options(&items[3..])? {
        let v = single_value(name, &values)?;
        match name {
            "artha" => artha = Some(parse_artha::<TaddhitaArtha>(name, v)?),
            other => return Err(format!("unknown taddhita option: `{}`", other)),
        }
    }

    let mut ret = Vec::new();
    for pratipadika in pratipadikas {
        let mut builder = Taddhitanta::builder();
        builder.pratipadika(pratipadika).taddhita(taddhita);
        if let Some(artha) = artha {
            builder.artha(artha);
        }
        ret.push(builder.build().map_err(|e| format!("{:?}", e))?);
    }
    Ok(ret)
}

/// Splits the optional `[VIBHAKTI] [VACANA]` atoms of a subanta expression.
///
/// The atoms are classified by value, not by position. If both are given, the vibhakti must come
/// first. A slot that is omitted is returned as `None`.
fn eval_vibhakti_vacana(atoms: &[&str]) -> Result<(Option<Vibhakti>, Option<Vacana>), String> {
    if atoms.len() > 2 {
        return Err("expected `[VIBHAKTI] [VACANA]` after the linga".to_string());
    }
    let mut vibhakti = None;
    let mut vacana = None;
    for text in atoms {
        if let Ok(v) = parse_enum!(Vibhakti, text) {
            if vibhakti.is_some() {
                return Err(format!("vibhakti given more than once (at `{}`)", text));
            }
            if vacana.is_some() {
                return Err(format!("vibhakti `{}` must come before the vacana", text));
            }
            vibhakti = Some(v);
        } else if let Ok(v) = parse_enum!(Vacana, text) {
            if vacana.is_some() {
                return Err(format!("vacana given more than once (at `{}`)", text));
            }
            vacana = Some(v);
        } else {
            return Err(format!(
                "`{}` is neither a vibhakti (praTamA ... samboDanam) nor a vacana (eka, dvi, bahu)",
                text
            ));
        }
    }
    Ok((vibhakti, vacana))
}

/// Evaluates `(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA])` or, if `nested`, the component
/// `(:sup PRATIPADIKA LINGA VIBHAKTI VACANA)`.
///
/// If the pratipadika is an avyaya, no other atoms are allowed and the result is an avyaya
/// subanta. Otherwise an omitted vibhakti or vacana expands to all of its values, and the result
/// is in paradigm order (vibhakti-major).
fn eval_sup(sexp: &Sexp, nested: bool) -> Result<Vec<Subanta>, String> {
    let items = sexp.as_list()?;
    let head = if nested { ":sup" } else { "sup" };
    if items.len() < 2 || items[0].as_atom()? != head {
        return Err(format!("expected `({} PRATIPADIKA LINGA [VIBHAKTI] [VACANA])`", head));
    }

    let pratipadikas = eval_pratipadika(&items[1])?;
    let atoms: Result<Vec<&str>, String> = items[2..].iter().map(|x| x.as_atom()).collect();
    let atoms = atoms?;

    let mut ret = Vec::new();
    for pratipadika in pratipadikas {
        if pratipadika.is_avyaya() {
            if !atoms.is_empty() {
                return Err("an avyaya takes no linga, vibhakti or vacana".to_string());
            }
            ret.push(Subanta::avyaya(pratipadika));
            continue;
        }

        let (linga, rest) = atoms
            .split_first()
            .ok_or_else(|| "a subanta needs a linga (puM, strI or napuMsaka)".to_string())?;
        let linga = parse_enum!(Linga, linga)?;
        let (vibhakti, vacana) = eval_vibhakti_vacana(rest)?;
        if nested && (vibhakti.is_none() || vacana.is_none()) {
            return Err("a `:sup` component needs a linga, vibhakti and vacana".to_string());
        }

        let vibhaktis: Vec<_> = vibhakti.map_or_else(|| Vibhakti::iter().collect(), |v| vec![v]);
        let vacanas: Vec<_> = vacana.map_or_else(|| Vacana::iter().collect(), |v| vec![v]);
        for &vibhakti in &vibhaktis {
            for &vacana in &vacanas {
                ret.push(Subanta::new(pratipadika.clone(), linga, vibhakti, vacana));
            }
        }
    }
    Ok(ret)
}

/// Evaluates the value of `upapada(...)`: either plain text or a `(:sup ...)` component.
///
/// Plain text is a basic pratipadika used as a masculine, prathama, singular subanta.
fn eval_upapada(sexp: &Sexp) -> Result<Subanta, String> {
    match sexp {
        Sexp::Atom(text) => Ok(Subanta::new(
            parse_basic_pratipadika(text)?,
            Linga::Pum,
            Vibhakti::Prathama,
            Vacana::Eka,
        )),
        Sexp::List(_) => {
            let mut subantas = eval_sup(sexp, true)?;
            if subantas.len() != 1 {
                return Err(format!(
                    "`upapada` needs exactly one subanta, but its base has {} forms",
                    subantas.len()
                ));
            }
            Ok(subantas.remove(0))
        }
    }
}

/// Parses a samasa type from its variant name (case-insensitive).
fn parse_samasa_type(s: &str) -> Result<SamasaType, String> {
    use SamasaType::*;
    const ALL: [SamasaType; 8] = [
        Avyayibhava,
        Tatpurusha,
        Karmadharaya,
        Dvigu,
        Ekadeshin,
        Bahuvrihi,
        Dvandva,
        SamaharaDvandva,
    ];
    ALL.iter()
        .copied()
        .find(|t| format!("{:?}", t).eq_ignore_ascii_case(s))
        .ok_or_else(|| {
            format!(
                "invalid samasa type: `{}` (expected one of {})",
                s,
                ALL.iter()
                    .map(|t| format!("{:?}", t))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

/// Returns whether `sexp` is a `(:sup ...)` component.
fn is_sup_component(sexp: &Sexp) -> bool {
    matches!(sexp, Sexp::List(items)
        if matches!(items.first(), Some(Sexp::Atom(head)) if head == ":sup"))
}

/// Evaluates `(samasa TYPE (:sup ...) (:sup ...)+ [stri(true)])`.
///
/// Returns one `Samasa` per combination of the forms of its padas.
fn eval_samasa(sexp: &Sexp) -> Result<Vec<Samasa>, String> {
    let items = sexp.as_list()?;
    if items.len() < 4 || items[0].as_atom()? != "samasa" {
        return Err("expected `(samasa TYPE (:sup ...) (:sup ...) ...)`".to_string());
    }
    let samasa_type = parse_samasa_type(items[1].as_atom()?)?;

    let n_padas = items[2..].iter().take_while(|x| is_sup_component(x)).count();
    if n_padas < 2 {
        return Err("a samasa needs at least two `(:sup ...)` padas".to_string());
    }

    // The cross product of the forms of each pada, in order.
    let mut combinations: Vec<Vec<Subanta>> = vec![Vec::new()];
    for pada in &items[2..2 + n_padas] {
        let forms = eval_sup(pada, true)?;
        combinations = combinations
            .into_iter()
            .flat_map(|prefix| {
                forms.iter().map(move |form| {
                    let mut next = prefix.clone();
                    next.push(form.clone());
                    next
                })
            })
            .collect();
    }

    let mut stri = false;
    for (name, values) in collect_options(&items[2 + n_padas..])? {
        match (name, values.as_slice()) {
            ("stri", ["true"]) => stri = true,
            ("stri", ["false"]) => stri = false,
            ("stri", _) => return Err("`stri` must be `stri(true)` or `stri(false)`".to_string()),
            (other, _) => return Err(format!("unknown samasa option: `{}`", other)),
        }
    }

    combinations
        .into_iter()
        .map(|padas| {
            Samasa::builder()
                .padas(padas)
                .samasa_type(samasa_type)
                .build()
                .map(|s| s.with_stri(stri))
                .map_err(|e| format!("{:?}", e))
        })
        .collect()
}

/// Evaluates `(stri PRATIPADIKA)`.
fn eval_stri(sexp: &Sexp) -> Result<Vec<Pratipadika>, String> {
    let items = sexp.as_list()?;
    match items {
        [head, pratipadika] if head.as_atom()? == "stri" => eval_pratipadika(pratipadika),
        _ => Err("expected `(stri PRATIPADIKA)`".to_string()),
    }
}

/// Evaluates `(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]))`.
///
/// Returns one `Tinanta` per (purusha, vacana) combination, purusha-major.
fn eval_tinanta(sexp: &Sexp) -> Result<Vec<Tinanta>, String> {
    let items = sexp.as_list()?;
    if items.len() != 3 {
        return Err(
            "expected `(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]))`".to_string()
        );
    }

    let dhatus = eval_any_dhatu(&items[1])?;
    let (lakara, prayoga, purushas, vacanas) = eval_params(&items[2])?;

    let mut all_args = Vec::new();
    for dhatu in &dhatus {
        for &purusha in &purushas {
            for &vacana in &vacanas {
                let args = Tinanta::builder()
                    .dhatu(dhatu.clone())
                    .lakara(lakara)
                    .prayoga(prayoga)
                    .purusha(purusha)
                    .vacana(vacana)
                    .build()
                    .map_err(|e| format!("{:?}", e))?;
                all_args.push(args);
            }
        }
    }
    Ok(all_args)
}

/// Evaluates `(LAKARA PRAYOGA [PURUSHA] [VACANA])`.
///
/// The optional trailing atoms are classified by value, not by position: an atom that names a
/// purusha fills the purusha slot, and one that names a vacana fills the vacana slot. If given,
/// the purusha must come before the vacana. Any slot that is omitted expands to all of its values
/// (praTama, maDyama, uttama; eka, dvi, bahu) in order.
#[allow(clippy::type_complexity)]
fn eval_params(sexp: &Sexp) -> Result<(Lakara, Prayoga, Vec<Purusha>, Vec<Vacana>), String> {
    let params = sexp.as_list()?;
    if params.len() < 2 || params.len() > 4 {
        return Err("expected `(LAKARA PRAYOGA [PURUSHA] [VACANA])`".to_string());
    }
    let lakara = parse_enum!(Lakara, params[0].as_atom()?)?;
    let prayoga = parse_enum!(Prayoga, params[1].as_atom()?)?;

    let mut purusha = None;
    let mut vacana = None;
    for param in &params[2..] {
        let text = param.as_atom()?;
        if let Ok(p) = parse_enum!(Purusha, text) {
            if purusha.is_some() {
                return Err(format!("purusha given more than once (at `{}`)", text));
            }
            if vacana.is_some() {
                return Err(format!(
                    "purusha `{}` must come before the vacana",
                    text
                ));
            }
            purusha = Some(p);
        } else if let Ok(v) = parse_enum!(Vacana, text) {
            if vacana.is_some() {
                return Err(format!("vacana given more than once (at `{}`)", text));
            }
            vacana = Some(v);
        } else {
            return Err(format!(
                "`{}` is neither a purusha (praTama, maDyama, uttama) nor a vacana (eka, dvi, bahu)",
                text
            ));
        }
    }

    let purushas = match purusha {
        Some(p) => vec![p],
        None => Purusha::iter().collect(),
    };
    let vacanas = match vacana {
        Some(v) => vec![v],
        None => Vacana::iter().collect(),
    };
    Ok((lakara, prayoga, purushas, vacanas))
}

/// Evaluates the full expression and prints the resulting prakriyas.
fn evaluate(input: &str) -> Result<(), String> {
    let sexp = parse(input)?;
    let head = sexp
        .as_list()?
        .first()
        .ok_or_else(|| "empty expression".to_string())?
        .as_atom()?;
    let v = Vyakarana::new();

    match head {
        "tiN" | "tin" => {
            let all_args = eval_tinanta(&sexp)?;
            let show_headers = all_args.len() > 1;
            let groups: Vec<_> = all_args
                .iter()
                .map(|args| {
                    let header = show_headers
                        .then(|| format!("{} {}", args.purusha().as_str(), args.vacana().as_str()));
                    (header, v.derive_tinantas(args))
                })
                .collect();
            print_groups(&groups);
        }
        "krt" => {
            let prakriyas = eval_krdanta(&sexp)?
                .iter()
                .flat_map(|args| v.derive_krdantas(args))
                .collect();
            print_prakriyas_or_warn(prakriyas);
        }
        "taddhita" => {
            let prakriyas = eval_taddhitanta(&sexp)?
                .iter()
                .flat_map(|args| v.derive_taddhitantas(args))
                .collect();
            print_prakriyas_or_warn(prakriyas);
        }
        "sup" => {
            let all_args = eval_sup(&sexp, false)?;
            let show_headers = all_args.len() > 1;
            let groups: Vec<_> = all_args
                .iter()
                .map(|args| {
                    let header = show_headers.then(|| {
                        format!("{} {}", args.vibhakti().as_str(), args.vacana().as_str())
                    });
                    (header, v.derive_subantas(args))
                })
                .collect();
            print_groups(&groups);
        }
        "samasa" => {
            let prakriyas = eval_samasa(&sexp)?
                .iter()
                .flat_map(|args| v.derive_samasas(args))
                .collect();
            print_prakriyas_or_warn(prakriyas);
        }
        "stri" => {
            let prakriyas = eval_stri(&sexp)?
                .iter()
                .flat_map(|pratipadika| v.derive_stryantas(pratipadika))
                .collect();
            print_prakriyas_or_warn(prakriyas);
        }
        other => {
            return Err(format!(
                "unsupported expression type: `{}` (try `tiN`, `krt`, `taddhita`, `sup`, `samasa` \
                 or `stri`)",
                other
            ))
        }
    }
    Ok(())
}

fn main() {
    let input = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if input.trim().is_empty() {
        eprintln!("Usage: evaluate_lisp_expression \"<expression>\"");
        eprintln!(
            "Example: evaluate_lisp_expression \"(tiN (:dhatu (BU BvAdi)) (Lat Kartari Prathama eka))\""
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(tiN (:namadhatu (putra kyac)) (Lat Kartari Prathama eka))\""
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(tiN (:dhatu (BU BvAdi)) (Lat Kartari Prathama))\"  (all vacanas)"
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(tiN (:dhatu (BU BvAdi)) (Lat Kartari))\"  (all purushas and vacanas)"
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(krt (:dhatu (BU BvAdi)) tavya)\""
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(sup (:pratipadika rAma) puM tftIyA eka)\""
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(stri (:pratipadika nara))\""
        );
        eprintln!(
            "Example: evaluate_lisp_expression \"(taddhita (:pratipadika upagu) aR artha(TasyaApatyam))\""
        );
        process::exit(1);
    }

    if let Err(e) = evaluate(&input) {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the only element of `items`, or an error.
    fn only<T>(mut items: Vec<T>) -> Result<T, String> {
        if items.len() == 1 {
            Ok(items.remove(0))
        } else {
            Err(format!("expected exactly one value, got {}", items.len()))
        }
    }

    fn dhatu(input: &str) -> Result<Dhatu, String> {
        only(eval_any_dhatu(&parse(input)?)?)
    }

    #[test]
    fn tokenizes_parens_without_spaces() {
        assert_eq!(
            tokenize("(a sanadi(san))"),
            vec!["(", "a", "sanadi", "(", "san", ")", ")"]
        );
    }

    #[test]
    fn parse_rejects_unbalanced_input() {
        assert!(parse("(a (b)").is_err());
        assert!(parse("a)").is_err());
        assert!(parse("(a) (b)").is_err());
    }

    #[test]
    fn parses_mula_dhatu_with_options() {
        for input in [
            "(:dhatu (jYA\\ kryAdi) sanadi(san))",
            "(:dhatu (jYA\\ kryAdi) (sanadi san))",
        ] {
            let d = dhatu(input).expect("ok");
            assert_eq!(d.aupadeshika(), Some("jYA\\"));
            assert_eq!(d.gana(), Some(Gana::Kryadi));
            assert_eq!(d.sanadi(), &[Sanadi::san]);
        }
    }

    #[test]
    fn parses_namadhatu_with_explicit_sanadi() {
        match dhatu("(:namadhatu (putra kyac))").expect("ok") {
            Dhatu::Nama(n) => assert_eq!(n.nama_sanadi(), &Some(Sanadi::kyac)),
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn parses_namadhatu_with_implicit_sanadi() {
        match dhatu("(:namadhatu (lohita))").expect("ok") {
            Dhatu::Nama(n) => assert_eq!(n.nama_sanadi(), &None),
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn parses_namadhatu_with_extra_options() {
        let d = dhatu("(:namadhatu (putra kyac) sanadi(san) prefixes(pra))").expect("ok");
        assert_eq!(d.sanadi(), &[Sanadi::san]);
        assert_eq!(d.prefixes(), &["pra".to_string()]);
    }

    #[test]
    fn rejects_non_nama_sanadi_in_nama_slot() {
        assert!(dhatu("(:namadhatu (putra san))").is_err());
        assert!(dhatu("(:namadhatu (putra yaN))").is_err());
        assert!(dhatu("(:namadhatu (putra yaNluk))").is_err());
    }

    #[test]
    fn accepts_ric_as_nama_sanadi() {
        match dhatu("(:namadhatu (bahu Ric))").expect("ok") {
            Dhatu::Nama(n) => assert_eq!(n.nama_sanadi(), &Some(Sanadi::Ric)),
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn rejects_taddhitanta_base_for_namadhatu() {
        assert!(dhatu("(:namadhatu ((:taddhitanta (:pratipadika upagu) aR) kyac))").is_err());
    }

    #[test]
    fn rejects_antargana_on_namadhatu() {
        assert!(dhatu("(:namadhatu (putra kyac) antargana(Kutadi))").is_err());
    }

    /// Returns just the (purushas, vacanas) from `eval_params`.
    fn params(input: &str) -> Result<(Vec<Purusha>, Vec<Vacana>), String> {
        let (_, _, purushas, vacanas) = eval_params(&parse(input)?)?;
        Ok((purushas, vacanas))
    }

    const ALL_PURUSHAS: [Purusha; 3] = [Purusha::Prathama, Purusha::Madhyama, Purusha::Uttama];
    const ALL_VACANAS: [Vacana; 3] = [Vacana::Eka, Vacana::Dvi, Vacana::Bahu];

    #[test]
    fn omitted_purusha_and_vacana_mean_all() {
        let (p, v) = params("(Lat Kartari)").expect("ok");
        assert_eq!(p, ALL_PURUSHAS);
        assert_eq!(v, ALL_VACANAS);
    }

    #[test]
    fn omitted_vacana_means_all_vacanas() {
        let (p, v) = params("(Lat Kartari Prathama)").expect("ok");
        assert_eq!(p, vec![Purusha::Prathama]);
        assert_eq!(v, ALL_VACANAS);
    }

    #[test]
    fn lone_vacana_is_classified_by_value() {
        let (p, v) = params("(Lat Kartari dvi)").expect("ok");
        assert_eq!(p, ALL_PURUSHAS);
        assert_eq!(v, vec![Vacana::Dvi]);
    }

    #[test]
    fn explicit_purusha_and_vacana_mean_one_form() {
        let (p, v) = params("(Lat Kartari Prathama dvi)").expect("ok");
        assert_eq!(p, vec![Purusha::Prathama]);
        assert_eq!(v, vec![Vacana::Dvi]);
    }

    #[test]
    fn accepts_slp1_labels_for_purusha_and_vacana() {
        let (p, v) = params("(Lat Kartari maDyama bahu)").expect("ok");
        assert_eq!(p, vec![Purusha::Madhyama]);
        assert_eq!(v, vec![Vacana::Bahu]);
    }

    #[test]
    fn rejects_bad_params() {
        // Too few and too many atoms.
        assert!(params("(Lat)").is_err());
        assert!(params("(Lat Kartari Prathama eka dvi)").is_err());
        // Duplicates.
        assert!(params("(Lat Kartari Prathama Madhyama)").is_err());
        assert!(params("(Lat Kartari eka dvi)").is_err());
        // Wrong order.
        assert!(params("(Lat Kartari dvi Prathama)").is_err());
        // Neither a purusha nor a vacana.
        assert!(params("(Lat Kartari xyz)").is_err());
        assert!(params("(Lat Kartari Prathama xyz)").is_err());
    }

    #[test]
    fn tinanta_cross_product_is_purusha_major() {
        let sexp = parse("(tiN (:dhatu (BU BvAdi)) (Lat Kartari))").expect("ok");
        let all = eval_tinanta(&sexp).expect("ok");
        assert_eq!(all.len(), 9);
        let got: Vec<_> = all.iter().map(|a| (a.purusha(), a.vacana())).collect();
        let mut expected = Vec::new();
        for p in ALL_PURUSHAS {
            for v in ALL_VACANAS {
                expected.push((p, v));
            }
        }
        assert_eq!(got, expected);
    }

    fn krdanta(input: &str) -> Result<Krdanta, String> {
        only(eval_krdanta(&parse(input)?)?)
    }

    fn taddhitanta(input: &str) -> Result<Taddhitanta, String> {
        only(eval_taddhitanta(&parse(input)?)?)
    }

    #[test]
    fn parses_simple_krdanta() {
        let k = krdanta("(krt (:dhatu (BU BvAdi)) tavya)").expect("ok");
        assert_eq!(k.krt(), Krt::from(BaseKrt::tavya));
        assert_eq!(k.dhatu().aupadeshika(), Some("BU"));
    }

    #[test]
    fn parses_krdanta_options() {
        let k = krdanta(
            "(krt (:dhatu (BU BvAdi)) Satf lakara(Lat) prayoga(Kartari))",
        )
        .expect("ok");
        assert_eq!(k.lakara(), Some(Lakara::Lat));
        assert_eq!(k.prayoga(), Some(Prayoga::Kartari));
    }

    #[test]
    fn parses_krdanta_upapada() {
        let k = krdanta("(krt (:dhatu (qukf\\Y tanAdi)) wa upapada(kumBa))").expect("ok");
        assert!(k.upapada().is_some());
    }

    #[test]
    fn krdanta_accepts_unadi_labels() {
        assert!(parse_krt("kvip").is_ok());
        assert!(parse_krt("nosuch").is_err());
    }

    #[test]
    fn rejects_bad_krdanta() {
        assert!(krdanta("(krt (:dhatu (BU BvAdi)) nosuch)").is_err());
        assert!(krdanta("(krt (:dhatu (BU BvAdi)))").is_err());
        assert!(krdanta("(krt (:dhatu (BU BvAdi)) tavya bogus(x))").is_err());
        assert!(krdanta("(kft (:dhatu (BU BvAdi)) tavya)").is_err());
        // `artha` takes exactly one value.
        assert!(krdanta("(krt (:dhatu (BU BvAdi)) tavya artha(Karta Karma))").is_err());
    }

    #[test]
    fn parses_simple_taddhitanta() {
        let t = taddhitanta("(taddhita (:pratipadika upagu) aR artha(TasyaApatyam))").expect("ok");
        assert_eq!(t.taddhita(), Taddhita::aR);
        assert_eq!(t.artha(), Some(TaddhitaArtha::TasyaApatyam));
        assert!(matches!(t.pratipadika(), Pratipadika::Basic(_)));
    }

    #[test]
    fn rejects_require_option() {
        // `require` is not part of the grammar.
        assert!(taddhitanta("(taddhita (:pratipadika dUra) izWan require(davizWa))").is_err());
        assert!(krdanta("(krt (:dhatu (BU BvAdi)) Satf require(Bavat))").is_err());
    }

    /// Returns the texts of every form derived from `taddhitantas`.
    fn forms(taddhitantas: &[Taddhitanta]) -> Vec<String> {
        let v = Vyakarana::new();
        taddhitantas
            .iter()
            .flat_map(|t| v.derive_taddhitantas(t))
            .map(|p| p.text())
            .collect()
    }

    #[test]
    fn nested_taddhitanta_derives_without_require() {
        let ts = eval_taddhitanta(
            &parse("(taddhita (:taddhitanta (:pratipadika upagu) aR) tva)").expect("ok"),
        )
        .expect("ok");
        assert!(forms(&ts).contains(&"Opagavatva".to_string()));
    }

    #[test]
    fn nested_taddhitanta_is_expanded_once_per_form() {
        // `yuvan` + `izWan` has two forms (yavizWa, kanizWa), so the outer derivation must be
        // applied to both.
        let ts = eval_taddhitanta(
            &parse("(taddhita (:taddhitanta (:pratipadika yuvan) izWan) tva)").expect("ok"),
        )
        .expect("ok");
        assert_eq!(ts.len(), 2);
        let forms = forms(&ts);
        assert!(forms.contains(&"yavizWatva".to_string()));
        assert!(forms.contains(&"kanizWatva".to_string()));
    }

    #[test]
    fn parses_chained_bases() {
        let t = taddhitanta("(taddhita (:taddhitanta (:pratipadika upagu) aR) tva)").expect("ok");
        assert!(matches!(t.pratipadika(), Pratipadika::Taddhitanta(_)));

        let t = taddhitanta("(taddhita (:krdanta (:dhatu (kf\\Y tanAdi)) tfc) tva)").expect("ok");
        assert!(matches!(t.pratipadika(), Pratipadika::Krdanta(_)));
    }

    #[test]
    fn namadhatu_accepts_pratipadika_expression() {
        let input = "(:namadhatu ((:krdanta (:dhatu (aSa~ BvAdi)) lyuw) kyac))";
        match dhatu(input).expect("ok") {
            Dhatu::Nama(n) => {
                assert!(matches!(n.pratipadika(), Pratipadika::Krdanta(_)));
                assert_eq!(n.nama_sanadi(), &Some(Sanadi::kyac));
            }
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn rejects_bad_taddhitanta() {
        assert!(taddhitanta("(taddhita (:pratipadika upagu) nosuch)").is_err());
        assert!(taddhitanta("(taddhita (:pratipadika upagu) aR artha(Nope))").is_err());
        assert!(taddhitanta("(taddhita (:pratipadika upagu) aR lakara(Lat))").is_err());
        assert!(taddhitanta("(taddhita upagu aR)").is_err());
        assert!(taddhitanta("(taddhita (:bogus upagu) aR)").is_err());
    }

    fn subantas(input: &str) -> Result<Vec<Subanta>, String> {
        eval_sup(&parse(input)?, false)
    }

    /// Returns the texts of every form derived from `subantas`.
    fn sup_forms(subantas: &[Subanta]) -> Vec<String> {
        let v = Vyakarana::new();
        subantas
            .iter()
            .flat_map(|s| v.derive_subantas(s))
            .map(|p| p.text())
            .collect()
    }

    #[test]
    fn sup_single_form() {
        let s = subantas("(sup (:pratipadika bahu) puM praTamA bahu)").expect("ok");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].linga(), Linga::Pum);
        assert_eq!(s[0].vibhakti(), Vibhakti::Prathama);
        assert_eq!(s[0].vacana(), Vacana::Bahu);
        assert_eq!(sup_forms(&s), vec!["bahavaH".to_string()]);
    }

    #[test]
    fn sup_omitted_vibhakti_prints_the_paradigm() {
        let s = subantas("(sup (:pratipadika rAma) puM)").expect("ok");
        assert_eq!(s.len(), 24);
        // Vibhakti-major, in order.
        assert_eq!(s[0].vibhakti(), Vibhakti::Prathama);
        assert_eq!(s[0].vacana(), Vacana::Eka);
        assert_eq!(s[1].vacana(), Vacana::Dvi);
        assert_eq!(s[23].vibhakti(), Vibhakti::Sambodhana);
        assert_eq!(s[23].vacana(), Vacana::Bahu);
    }

    #[test]
    fn sup_lone_vacana_is_classified_by_value() {
        let s = subantas("(sup (:pratipadika rAma) puM dvi)").expect("ok");
        assert_eq!(s.len(), 8);
        assert!(s.iter().all(|x| x.vacana() == Vacana::Dvi));
    }

    #[test]
    fn sup_accepts_variant_names() {
        let s = subantas("(sup (:pratipadika rAma) Pum Trtiya Eka)").expect("ok");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].vibhakti(), Vibhakti::Trtiya);
    }

    #[test]
    fn sup_rejects_bad_input() {
        assert!(subantas("(sup (:pratipadika rAma))").is_err()); // no linga
        assert!(subantas("(sup (:pratipadika rAma) xyz)").is_err());
        assert!(subantas("(sup (:pratipadika rAma) puM eka praTamA)").is_err()); // wrong order
        assert!(subantas("(sup (:pratipadika rAma) puM praTamA dvitIyA)").is_err());
        assert!(subantas("(sup (:pratipadika rAma) puM eka dvi)").is_err());
        assert!(subantas("(sup (:pratipadika rAma) puM praTamA eka bahu)").is_err());
        assert!(subantas("(subanta (:pratipadika rAma) puM)").is_err());
    }

    #[test]
    fn sup_chains_from_krdanta_and_taddhitanta() {
        let s = subantas("(sup (:krdanta (:dhatu (qukf\\Y tanAdi)) tfc) puM praTamA eka)").expect("ok");
        assert_eq!(sup_forms(&s), vec!["kartA".to_string()]);

        let s = subantas("(sup (:taddhitanta (:pratipadika upagu) aR) puM praTamA eka)").expect("ok");
        assert_eq!(sup_forms(&s), vec!["OpagavaH".to_string()]);
    }

    #[test]
    fn sup_expands_each_form_of_a_nested_base() {
        let s = subantas("(sup (:taddhitanta (:pratipadika yuvan) izWan) puM praTamA eka)")
            .expect("ok");
        assert_eq!(s.len(), 2);
        let forms = sup_forms(&s);
        assert!(forms.contains(&"yavizWaH".to_string()));
        assert!(forms.contains(&"kanizWaH".to_string()));
    }

    #[test]
    fn sup_avyaya() {
        let s = subantas("(sup (:avyaya ca))").expect("ok");
        assert_eq!(s.len(), 1);
        assert!(s[0].is_avyaya());
        assert_eq!(sup_forms(&s), vec!["ca".to_string()]);

        // An avyaya krdanta.
        let s = subantas("(sup (:krdanta (:dhatu (BU BvAdi)) ktvA))").expect("ok");
        assert_eq!(sup_forms(&s), vec!["BUtvA".to_string()]);

        // An avyaya takes no further atoms.
        assert!(subantas("(sup (:avyaya ca) puM)").is_err());
    }

    #[test]
    fn upapada_accepts_a_sup_component() {
        let k = krdanta(
            "(krt (:dhatu (qukf\\Y tanAdi)) aR upapada((:sup (:pratipadika kumBa) puM dvitIyA eka)))",
        )
        .expect("ok");
        let upapada = k.upapada().expect("present");
        assert_eq!(upapada.vibhakti(), Vibhakti::Dvitiya);

        // A bare `(:sup ...)` component must have every slot.
        assert!(krdanta(
            "(krt (:dhatu (qukf\\Y tanAdi)) aR upapada((:sup (:pratipadika kumBa) puM)))"
        )
        .is_err());
    }

    fn samasas(input: &str) -> Result<Vec<Samasa>, String> {
        eval_samasa(&parse(input)?)
    }

    #[test]
    fn samasa_parses_type_and_padas() {
        let s = samasas(
            "(samasa Tatpurusha (:sup (:pratipadika rAjan) puM zazWI eka) \
             (:sup (:pratipadika puruza) puM praTamA eka))",
        )
        .expect("ok");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].samasa_type(), SamasaType::Tatpurusha);
        assert_eq!(s[0].padas().len(), 2);
        assert!(!s[0].stri());
    }

    #[test]
    fn samasa_derives() {
        let s = samasas(
            "(samasa Bahuvrihi (:sup (:pratipadika UQa) puM praTamA eka) \
             (:sup (:pratipadika raTa) puM praTamA eka))",
        )
        .expect("ok");
        let v = Vyakarana::new();
        let forms: Vec<_> = s.iter().flat_map(|x| v.derive_samasas(x)).map(|p| p.text()).collect();
        assert!(forms.contains(&"UQaraTa".to_string()));
    }

    #[test]
    fn samasa_with_avyaya_pada_and_stri_option() {
        let s = samasas(
            "(samasa avyayibhava (:sup (:avyaya upa)) \
             (:sup (:pratipadika agni) puM praTamA eka) stri(true))",
        )
        .expect("ok");
        assert!(s[0].padas()[0].is_avyaya());
        assert!(s[0].stri());
    }

    #[test]
    fn samasa_rejects_bad_input() {
        let rama = "(:sup (:pratipadika rAma) puM praTamA eka)";
        assert!(samasas(&format!("(samasa Nope {rama} {rama})")).is_err());
        assert!(samasas(&format!("(samasa Dvandva {rama})")).is_err());
        assert!(samasas(&format!("(samasa Dvandva {rama} {rama} bogus(x))")).is_err());
        assert!(samasas(&format!("(samasa Dvandva {rama} {rama} stri(maybe))")).is_err());
        // A pada needs every slot.
        assert!(samasas(&format!(
            "(samasa Dvandva {rama} (:sup (:pratipadika kfzRa) puM))"
        ))
        .is_err());
    }

    #[test]
    fn stri_derives() {
        let ps = eval_stri(&parse("(stri (:pratipadika nara))").expect("ok")).expect("ok");
        assert_eq!(ps.len(), 1);
        let v = Vyakarana::new();
        let forms: Vec<_> = v.derive_stryantas(&ps[0]).iter().map(|p| p.text()).collect();
        assert_eq!(forms, vec!["narA".to_string()]);

        assert!(eval_stri(&parse("(stri)").expect("ok")).is_err());
        assert!(eval_stri(&parse("(stri nara)").expect("ok")).is_err());
    }

    #[test]
    fn rejects_old_dhatu_heads() {
        assert!(dhatu("(dhatu (BU BvAdi))").is_err());
        assert!(dhatu("(namadhatu (putra kyac))").is_err());
    }
}

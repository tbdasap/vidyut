//! Generates the *vigraha-vākya* (the analytical paraphrase) of a *samāsa*, such as
//! `rAjYaH puruzaH` for `rAjapuruza`.
//!
//! The vigraha is written from the padas of the `Samasa`, each in the vibhakti and vacana that it
//! was given with, so it needs no information that the `Samasa` does not already have. Words are
//! written separately, with no sandhi between them.
//!
//! Supported so far: tatpurusha (including *naY* and the other gati/avyaya first members),
//! kevala, karmadharaya, bahuvrihi, dvandva, the dvigu and the samahara dvigu, and the avyayibhava whose avyaya
//! is in `AVYAYIBHAVA_VIGRAHAS`. Every other type has no vigraha yet.

use crate::args::{
    Pratipadika, Samasa, SamasaType, Slp1String, Subanta, Vacana, Vibhakti, VigrahaStep,
};
use crate::Vyakarana;

/// The word that follows each member of a dvandva (`rAmaH ca kfzRaH ca`).
const CA: &str = "ca";

/// Returns the texts of every form of `pada`, without duplicates.
///
/// A nañ is written as `na`: the `Y` of `naY` is an anubandha, not part of the word.
fn pada_forms(v: &Vyakarana, pada: &Subanta) -> Vec<String> {
    if pada.is_avyaya() {
        if let Pratipadika::Basic(basic) = pada.pratipadika() {
            if basic.text() == "naY" {
                return vec!["na".to_string()];
            }
        }
    }

    let mut ret: Vec<String> = v.derive_subantas(pada).iter().map(|p| p.text()).collect();
    ret.sort();
    ret.dedup();
    ret
}

/// Returns the cross product of the forms of each pada, with each form on its own.
fn pada_combinations(v: &Vyakarana, padas: &[Subanta]) -> Vec<Vec<String>> {
    let mut combinations: Vec<Vec<String>> = vec![Vec::new()];
    for pada in padas {
        let forms = pada_forms(v, pada);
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
    combinations
}

/// Returns `pada` with a different vibhakti and vacana.
fn with_vibhakti_vacana(pada: &Subanta, vibhakti: Vibhakti, vacana: Vacana) -> Subanta {
    if pada.is_avyaya() {
        return pada.clone();
    }
    Subanta::new(pada.pratipadika().clone(), pada.linga(), vibhakti, vacana)
}

/// Returns a pronoun (`tad`, `yad`) that agrees with `pada` in linga, vibhakti and vacana.
fn pronoun_like(text: &str, pada: &Subanta) -> Subanta {
    let basic = Pratipadika::basic(Slp1String::from(text).expect("ok"));
    Subanta::new(basic, pada.linga(), pada.vibhakti(), pada.vacana())
}

/// How the vigraha of an avyayibhava is written, by its avyaya: the vibhakti (and, if it is set,
/// the vacana) of the noun, and the template of the vigraha. In the template, each `{}` is the noun
/// and each `{yad}` is the form of `yad` that agrees with the noun. An avyaya with several senses
/// has one entry for each sense.
///
/// The senses and wording are from the Kashika on 2.1.6 - 2.1.15. TODO: the rest of the senses
/// (`ati` of *asamprati*, `sa` of *sAdfSya* and *sampatti*, `iti`, `yAvat`, ...).
const AVYAYIBHAVA_VIGRAHAS: &[(&str, Vibhakti, Option<Vacana>, &str)] = &[
    // 2.1.6 vibhakti: strISu aDikftya
    ("aDi", Vibhakti::Saptami, None, "{} aDikftya"),
    // 2.1.6 samIpa: kumBasya samIpam
    ("upa", Vibhakti::Sasthi, None, "{} samIpam"),
    // 2.1.6 samfdDi: madrARAm samfdDiH
    ("su", Vibhakti::Sasthi, None, "{} samfdDiH"),
    // 2.1.6 vyfdDi: gavadikAnAm fdDeH aBAvaH
    ("dur", Vibhakti::Sasthi, None, "{} fdDeH aBAvaH"),
    // 2.1.6 arTABAva: makzikARAm aBAvaH
    ("nir", Vibhakti::Sasthi, None, "{} aBAvaH"),
    // 2.1.6 atyaya: himasya atyayaH
    ("ati", Vibhakti::Sasthi, None, "{} atyayaH"),
    // 2.1.6 paScAt: raTAnAm paScAt
    ("anu", Vibhakti::Sasthi, None, "{} paScAt"),
    // 2.1.6 AnupUrvya: jyezWAnAm AnupUrvyeRa
    ("anu", Vibhakti::Sasthi, None, "{} AnupUrvyeRa"),
    // 2.1.6 vIpsA: arTam arTam prati
    ("prati", Vibhakti::Dvitiya, None, "{} {} prati"),
    // 2.1.6 padArTAnativfttiH: SaktiM anatikramya
    ("yaTA", Vibhakti::Dvitiya, None, "{} anatikramya"),
    // 2.1.7 yaTAvfdDam: ye ye vfdDAH
    (
        "yaTA",
        Vibhakti::Prathama,
        Some(Vacana::Bahu),
        "{yad} {yad} {}",
    ),
    // 2.1.6 yaugapadya: yugapat cakram
    ("sa", Vibhakti::Dvitiya, None, "yugapat {}"),
    // 2.1.6 sAkalya: tfRam api aparityajya
    ("sa", Vibhakti::Dvitiya, None, "{} api aparityajya"),
    // 2.1.12 apatrigartam: apa trigartebhyaH
    ("apa", Vibhakti::Panchami, None, "apa {}"),
    ("pari", Vibhakti::Panchami, None, "pari {}"),
    ("bahis", Vibhakti::Panchami, None, "bahiH {}"),
    ("prAk", Vibhakti::Panchami, None, "prAk {}"),
    // 2.1.13 ApATaliputram: A pATaliputrAt
    ("A", Vibhakti::Panchami, None, "A {}"),
    // 2.1.14 abyagni: agnim aBi
    ("aBi", Vibhakti::Dvitiya, None, "{} aBi"),
    ("prati", Vibhakti::Dvitiya, None, "{} prati"),
    // 2.1.15 - 2.1.16 anuvanam: vanam anu
    ("anu", Vibhakti::Dvitiya, None, "{} anu"),
];

/// Returns the vigraha-vakyas of an avyayibhava of an avyaya and a noun, or `None` if it has a
/// different shape or its avyaya is not in `AVYAYIBHAVA_VIGRAHAS`.
fn avyayibhava_vigrahas(v: &Vyakarana, padas: &[Subanta]) -> Option<Vec<String>> {
    let [purva, uttara] = padas else {
        return None;
    };
    if !purva.is_avyaya() {
        return None;
    }
    let Pratipadika::Basic(basic) = purva.pratipadika() else {
        return None;
    };

    let mut ret = Vec::new();
    for (avyaya, vibhakti, vacana, template) in AVYAYIBHAVA_VIGRAHAS {
        if basic.text() != *avyaya {
            continue;
        }
        let vacana = vacana.unwrap_or_else(|| uttara.vacana());
        let noun = with_vibhakti_vacana(uttara, *vibhakti, vacana);
        // The yad (if any) agrees with the noun.
        let yad_forms = if template.contains("{yad}") {
            pada_forms(v, &pronoun_like("yad", &noun))
        } else {
            vec![String::new()]
        };
        for form in pada_forms(v, &noun) {
            for yad in &yad_forms {
                ret.push(template.replace("{yad}", yad).replace("{}", &form));
            }
        }
    }
    if ret.is_empty() {
        None
    } else {
        Some(ret)
    }
}

/// Returns the word that says that a samahara dvandva is a group of `n` members.
fn samahara_phrase(n: usize) -> &'static str {
    if n == 2 {
        "anayoH samAhAraH"
    } else {
        "eteSAM samAhAraH"
    }
}

/// Returns the vigraha-vakyas of `samasa`, or `None` if its type has no vigraha yet.
///
/// A pada with several forms gives one vigraha per form.
pub(crate) fn derive_vigrahas(v: &Vyakarana, samasa: &Samasa) -> Option<Vec<String>> {
    let padas = samasa.padas();
    let combinations = pada_combinations(v, padas);

    let join = |words: &[String]| words.join(" ");
    let ret = match samasa.samasa_type() {
        // kazwam SritaH, rAjYaH puruzaH, na brAhmaRaH, na ekaH
        // A dvigu that is not a group has the numeral and the noun in the same vibhakti (paYca
        // gAvaH, paYca gAvaH DanaM). It has no word for the group, unlike the samahara dvigu.
        SamasaType::Tatpurusha | SamasaType::Kevala | SamasaType::Dvigu => {
            combinations.iter().map(|words| join(words)).collect()
        }
        // rAmaH ca kfzRaH ca
        SamasaType::Dvandva => combinations
            .iter()
            .map(|words| {
                let with_ca: Vec<String> = words
                    .iter()
                    .flat_map(|w| [w.clone(), CA.to_string()])
                    .collect();
                join(&with_ca)
            })
            .collect(),
        // pARiH ca pAdaH ca anayoH samAhAraH
        SamasaType::SamaharaDvandva => combinations
            .iter()
            .map(|words| {
                let mut with_ca: Vec<String> = words
                    .iter()
                    .flat_map(|w| [w.clone(), CA.to_string()])
                    .collect();
                with_ca.push(samahara_phrase(words.len()).to_string());
                join(&with_ca)
            })
            .collect(),
        // mahAn ca saH rAjA ca
        SamasaType::Karmadharaya => {
            let [purva, uttara] = padas else {
                return None;
            };
            // The "tad" agrees with the second pada (nIlam ca tat utpalam ca).
            let tad = pronoun_like("tad", uttara);
            pada_combinations(v, &[purva.clone(), tad, uttara.clone()])
                .iter()
                .map(|words| format!("{} {} {} {} {}", words[0], CA, words[1], words[2], CA))
                .collect()
        }
        // padmam nABiH yasya saH
        SamasaType::Bahuvrihi => {
            // `(vigraha-pada ...)` chooses another form of "yad": prAptam udakam yam saH.
            if let Some(yad) = samasa.vigraha_pada() {
                let mut padas = padas.to_vec();
                padas.push(pronoun_like("yad", yad));
                // The "tad" is in the first vibhakti and agrees with the "yad".
                let tad = with_vibhakti_vacana(
                    &pronoun_like("tad", yad),
                    Vibhakti::Prathama,
                    yad.vacana(),
                );
                padas.push(tad);
                return Some(
                    pada_combinations(v, &padas)
                        .iter()
                        .map(|words| join(words))
                        .collect(),
                );
            }

            // A feminine bahuvrihi is "yasyAH sA".
            let tail = if samasa.stri() {
                "yasyAH sA"
            } else {
                "yasya saH"
            };
            combinations
                .iter()
                .map(|words| format!("{} {}", join(words), tail))
                .collect()
        }
        // paYcAnAm pAtrANAm samAhAraH
        SamasaType::SamaharaDvigu => {
            // The group of a numeral and a noun: both are in the genitive plural, or the genitive
            // dual if the numeral is "dvi" (dvayoH pAtrayoH samAhAraH).
            let is_dvi = matches!(
                padas.first().map(|p| p.pratipadika()),
                Some(Pratipadika::Basic(b)) if b.text() == "dvi"
            );
            let vacana = if is_dvi { Vacana::Dvi } else { Vacana::Bahu };
            let genitives: Vec<Subanta> = padas
                .iter()
                .map(|p| with_vibhakti_vacana(p, Vibhakti::Sasthi, vacana))
                .collect();
            pada_combinations(v, &genitives)
                .iter()
                .map(|words| format!("{} samAhAraH", join(words)))
                .collect()
        }
        SamasaType::Avyayibhava => return avyayibhava_vigrahas(v, padas),
        _ => return None,
    };
    Some(ret)
}

/// Returns the vigraha of `samasa` and of every samasa that is one of its padas, in order, or `None`
/// if the type of `samasa` itself has no vigraha yet.
///
/// A nested samasa whose type has no vigraha yet is left out of the result.
pub(crate) fn derive_vigraha_steps(v: &Vyakarana, samasa: &Samasa) -> Option<Vec<VigrahaStep>> {
    fn collect(v: &Vyakarana, samasa: &Samasa, steps: &mut Vec<VigrahaStep>) -> Option<()> {
        let mut vigrahas = derive_vigrahas(v, samasa)?;
        vigrahas.sort();
        vigrahas.dedup();

        let mut texts: Vec<String> = v.derive_samasas(samasa).iter().map(|p| p.text()).collect();
        texts.sort();
        texts.dedup();

        steps.push(VigrahaStep {
            samasa: texts,
            vigrahas,
        });
        for pada in samasa.padas() {
            if let Pratipadika::Samasa(inner) = pada.pratipadika() {
                // A nested samasa without a vigraha is skipped.
                let _ = collect(v, inner, steps);
            }
        }
        Some(())
    }

    let mut steps = Vec::new();
    collect(v, samasa, &mut steps)?;
    Some(steps)
}

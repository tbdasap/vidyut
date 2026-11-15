use crate::args::Artha;
use crate::args::Taddhita::*;
use crate::args::TaddhitaArtha;
use crate::args::TaddhitaArtha::*;
use crate::ganapatha as gana;
use crate::taddhita::utils::TaddhitaPrakriya;

/// Words that denote a color (*varṇa*), which take `zyaY` and `imanic` by 5.1.123.
///
/// This list is open-ended: add more color words here as needed.
const VARNA: &[&str] = &[
    "Sukla", "kfzRa", "nIla", "pIta", "lohita", "SyAma", "aruRa", "hari", "pANqu", "Sveta",
];

/// Returns whether the user has explicitly marked the base as a *guṇavacana*.
fn is_marked_gunavacana(tp: &TaddhitaPrakriya) -> bool {
    matches!(
        tp.p.artha(),
        Some(Artha::Taddhita(
            TaddhitaArtha::GunavacanaBhava | TaddhitaArtha::GunavacanaKarman
        ))
    )
}

/// Adds `zyaY` by 5.1.124 for *brāhmaṇādi* words and for *guṇavacana*s.
fn try_add_zyan_5_1_124(tp: &mut TaddhitaPrakriya) {
    let prati = tp.prati();
    if prati.has_text_in(gana::BRAHMANADI) || prati.has_text_in(gana::CATURVEDADI) {
        // brAhmaRya, cOrya, ...
        tp.try_add("5.1.124", zyaY);
    }
}

pub fn run(tp: &mut TaddhitaPrakriya) {
    tp.with_context(TasyaBhava, |tp| {
        let prati = tp.prati();
        if prati.has_text_in(gana::PRTHVADI) {
            tp.try_add("5.1.122", imanic);
        } else if prati.has_text_in(&["mitrayu"]) {
            tp.try_add("5.1.134", vuY);
        } else if prati.has_text_in(gana::MANOJNADI) {
            // mAnojYaka, AmuzyaputrikA, ...
            //
            // TODO: dvandva bases (the first half of 5.1.133).
            tp.try_add("5.1.133", vuY);
        }

        let prati = tp.prati();
        if prati.has_text_in(gana::VARNADRDHADI) || prati.has_text_in(VARNA) {
            // SOklya, dArQya, ... `imanic` is added by the "ca" of this sutra.
            tp.try_add("5.1.123", zyaY);
            tp.try_add("5.1.123", imanic);
        }
        try_add_zyan_5_1_124(tp);

        let code = "5.1.119";
        tp.try_add(code, tva);
        tp.try_add(code, tal);
    });

    tp.with_context(TasyaKarman, |tp| {
        try_add_zyan_5_1_124(tp);
    });

    // A guṇavacana is not a property of the text, so it must be marked with an artha.
    tp.with_context(GunavacanaBhava, |tp| {
        if is_marked_gunavacana(tp) {
            tp.try_add("5.1.124", zyaY);
        }
    });
    tp.with_context(GunavacanaKarman, |tp| {
        if is_marked_gunavacana(tp) {
            tp.try_add("5.1.124", zyaY);
        }
    });
}

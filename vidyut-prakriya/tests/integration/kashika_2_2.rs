extern crate test_utils;
use test_utils::*;
use vidyut_prakriya::args::BaseKrt as Krt;
use vidyut_prakriya::args::Gana::*;
use vidyut_prakriya::args::Taddhita as T;
use vidyut_prakriya::args::{Samasa, SamasaType, Subanta};

#[test]
fn sutra_2_2_6() {
    assert_has_avyaya_tatpurusha("naY", "brAhmaRa", &["abrAhmaRa"]);
    assert_has_avyaya_tatpurusha("naY", "vfzala", &["avfzala"]);
}

#[test]
fn sutra_2_2_8() {
    assert_has_sasthi_tatpurusha("rAjan", "puruza", &["rAjapuruza"]);
    assert_has_sasthi_tatpurusha("brAhmaRa", "kambala", &["brAhmaRakambala"]);
}

#[test]
fn sasthi_tatpurusha_deletes_n_before_vowel_sandhi() {
    // 8.2.7 deletes the `n` before the vowel sandhi (6.1.87, 6.1.101) can apply.
    assert_has_sasthi_tatpurusha("rAjan", "indra", &["rAjendra"]);
    assert_has_sasthi_tatpurusha("rAjan", "fzi", &["rAjarzi"]);
    assert_has_sasthi_tatpurusha("yogin", "ISvara", &["yogISvara"]);
    assert_has_sasthi_tatpurusha("yogin", "indra", &["yogIndra"]);
    // No vowel follows, so only 8.2.7 applies.
    assert_has_sasthi_tatpurusha("rAjan", "puruza", &["rAjapuruza"]);
}

#[ignore]
#[test]
fn sutra_2_2_24() {
    assert_has_bahuvrihi("UQa", "raTa", &["UQaraTa"]);
    assert_has_bahuvrihi("upagfta", "paSu", &["upagftapaSu"]);
    assert_has_bahuvrihi("udDfta", "odana", &["udDftOdana"]);
    assert_has_bahuvrihi("citra", "go", &["citragu"]);
}

#[test]
fn sutra_2_2_29() {
    assert_has_dvandva(&["plakza", "nyagroDa"], &["plakzanyagroDa"]);
    assert_has_dvandva(&["Dava", "Kadira", "palASa"], &["DavaKadirapalASa"]);
    assert_has_samahara_dvandva(&["vAc", "tvac"], &["vAktvaca"]);
    assert_has_samahara_dvandva(&["vAc", "dfzad"], &["vAgdfzada"]);
}

/// Returns a tatpurusha of an avyaya pratipadika and a krdanta in `ktvA`.
fn gati_samasa(first: impl Into<SafePratipadika>, dhatu: &vidyut_prakriya::args::Dhatu) -> Samasa {
    Samasa::builder()
        .padas(vec![
            Subanta::avyaya(first.into().0),
            Subanta::avyaya(krdanta(&[], dhatu, Krt::ktvA)),
        ])
        .samasa_type(SamasaType::Tatpurusha)
        .build()
        .unwrap()
}

#[test]
fn sutra_2_2_18_with_gati_from_1_4_61() {
    let kr = d("qukf\\Y", Tanadi);
    let bhu = d("BU", Bhvadi);

    // cvi-anta
    let sukli = taddhitanta("Sukla", T::cvi);
    assert_has_samasas(&gati_samasa(&sukli, &kr), &["SuklIkftya"]);
    assert_has_samasas(&gati_samasa(&sukli, &bhu), &["SuklIBUya"]);

    // UryAdi
    let urikftya = gati_samasa(
        vidyut_prakriya::args::Pratipadika::avyaya("UrI".try_into().unwrap()),
        &kr,
    );
    assert_has_samasas(&urikftya, &["UrIkftya"]);

    // Upasargas are unchanged.
    let prakftya = gati_samasa(
        vidyut_prakriya::args::Pratipadika::avyaya("pra".try_into().unwrap()),
        &kr,
    );
    assert_has_samasas(&prakftya, &["prakftya"]);

    // Not a gati: no cvi.
    let shukla = vidyut_prakriya::args::Pratipadika::avyaya("Sukla".try_into().unwrap());
    assert_has_samasas(&gati_samasa(shukla, &bhu), &[]);
}

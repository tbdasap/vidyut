import { describe, expect, it } from "vitest";
import {
  Vidyut,
  Gana,
  Lakara,
  Prayoga,
  Purusha,
  Vacana,
  DhatuPada,
  Krt,
  Sanadi,
  createWasmKrdanta,
} from "/static/vidyut-prakriya.js";

describe("real WASM in Node", () => {
  it("derives Bavati", () => {
    const vidyut = new Vidyut;

    const results = vidyut.deriveTinantas({
      dhatu: {
        aupadeshika: "BU",
        gana: Gana.Bhvadi,
        antargana: null,
        sanadi: [],
        prefixes: [],
      },
      lakara: Lakara.Lat,
      prayoga: Prayoga.Kartari,
      purusha: Purusha.Prathama,
      vacana: Vacana.Eka,
      pada: DhatuPada.Parasmaipada,
      skip_at_agama: false,
    });

    // console.log(vidyut.logPrakriya(results));
    expect(results.map((x) => x.text)).toContain("Bavati");


  });

  it("derives dhatu kanduya", () => {
    const vidyut = new Vidyut;

    const results = vidyut.deriveDhatus({
      aupadeshika: "kaRqUY",
      gana: Gana.Kandvadi,
      antargana: null,
      sanadi: [],
      prefixes: [],
    });

    // console.log(vidyut.logPrakriya(results));
    expect(results.map((x) => x.text).sort()).toEqual(["kaRqUya"].sort());

  });


  it("derives dhatu aSanAyati from aSa~ + lyuw", () => {
    const vidyut = new Vidyut;
    const results = vidyut.deriveTinantas({
      dhatu: {
        // nAma dhAtu
        pratipadika: {
          // basic: "aSana",
          krdanta: createWasmKrdanta({
            dhatu: {
              aupadeshika: "aSa~",
              gana: Gana.Kryadi,
              antargana: null,
              sanadi: [],
              prefixes: [],
            },
            krt: Krt.lyuw,
          })
        },
        // Without an explicit sanadi, the rules in 3.1 would choose one (and find none here).
        namaSanadi: Sanadi.kyac,
        sanadi: [],
        prefixes: [],
      },
      lakara: Lakara.Lat,
      prayoga: Prayoga.Kartari,
      purusha: Purusha.Prathama,
      vacana: Vacana.Eka,
      pada: DhatuPada.Parasmaipada,
      skip_at_agama: false,
    });

    console.log(vidyut.logPrakriya(results));
    expect(results.map((x) => x.text).sort()).toEqual(["aSanAyati", "aSanIyati"].sort());

  });
});

describe("nama-dhatus in Node", () => {
  const vidyut = new Vidyut;

  // Derives the Lat prathama eka forms of a nama-dhatu.
  function lat(dhatu) {
    const results = vidyut.deriveTinantas({
      dhatu: { sanadi: [], prefixes: [], ...dhatu },
      lakara: Lakara.Lat,
      prayoga: Prayoga.Kartari,
      purusha: Purusha.Prathama,
      vacana: Vacana.Eka,
      pada: null,
      skip_at_agama: false,
    });
    return results.map((x) => x.text).sort();
  }

  it("derives a nama-dhatu with an explicit sanadi", () => {
    expect(lat({ pratipadika: { basic: "putra" }, namaSanadi: Sanadi.kyac })).toEqual(["putrIyati"]);
    expect(lat({ pratipadika: { basic: "putra" }, namaSanadi: Sanadi.kAmyac })).toEqual(["putrakAmyati"]);
  });

  it("lets the rules in 3.1 choose the sanadi if none is given", () => {
    // 3.1.13 (kyaN, which is atmanepada) -- the library also allows parasmaipada here.
    expect(lat({ pratipadika: { basic: "lohita" } })).toEqual(["lohitAyate", "lohitAyati"]);
    // 3.1.21 (Ric)
    expect(lat({ pratipadika: { basic: "muRqa" } })).toEqual(["muRqayate", "muRqayati"]);
  });

  it("supports Ric and prefixes on a nama-dhatu", () => {
    expect(
      lat({ pratipadika: { basic: "bahu" }, namaSanadi: Sanadi.Ric, prefixes: ["pra"] })
    ).toContain("prabahayati");
  });

  it("derives the nama-dhatu itself", () => {
    const results = vidyut.deriveDhatus({
      pratipadika: { basic: "putra" },
      namaSanadi: Sanadi.kAmyac,
    });
    expect(results.map((x) => x.text)).toEqual(["putrakAmya"]);
  });
});

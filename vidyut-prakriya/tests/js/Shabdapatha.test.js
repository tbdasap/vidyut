import { describe, expect, it } from "vitest";
import { filterShabdas, parseShabdas } from "../../www/static/shabdapatha.js";

const TSV = [
  "shabda\tlinga\tarTa\tlisp",
  "rAma\tpuM\tपरशुरामः\t(sup (:prAtipadika rAma) puM)",
  "latA\tstrI\t\t(sup (:nyAp latA) strI)",
  "",
  "Pala\tnapuMsaka\tवृक्षफलम्\t(sup (:prAtipadika Pala) napuMsaka)",
].join("\n");

describe("parseShabdas", () => {
  it("reads the four columns, and skips the header and blank lines", () => {
    const { entries, warnings } = parseShabdas(TSV);
    expect(warnings).toEqual([]);
    expect(entries.map((e) => [e.shabda, e.linga, e.artha, e.lisp])).toEqual([
      ["rAma", "puM", "परशुरामः", "(sup (:prAtipadika rAma) puM)"],
      ["latA", "strI", "", "(sup (:nyAp latA) strI)"],
      ["Pala", "napuMsaka", "वृक्षफलम्", "(sup (:prAtipadika Pala) napuMsaka)"],
    ]);
    expect(entries.map((e) => e.key)).toEqual(["rAma", "latA", "Pala"]);
  });

  it("reads a file without a header and one with CRLF line ends", () => {
    const { entries } = parseShabdas(TSV.split("\n").slice(1).join("\r\n"));
    expect(entries.map((e) => e.shabda)).toEqual(["rAma", "latA", "Pala"]);
  });

  it("skips a short line and says which", () => {
    const { entries, warnings } = parseShabdas("shabda\tlinga\tarTa\tlisp\nrAma\tpuM\tx\nhari\tpuM\t\t(sup (:prAtipadika hari) puM)");
    expect(entries.map((e) => e.shabda)).toEqual(["hari"]);
    expect(entries[0].artha).toBe("");
    expect(warnings).toEqual(["shabdapatha.tsv line 2: expected 4 columns (word, linga, arTa, expression)."]);
  });

  it("does not take a line of the old three-column layout", () => {
    const { entries, warnings } = parseShabdas("shabda\tlinga\tlisp\nrAma\tpuM\t(sup (:prAtipadika rAma) puM)");
    expect(entries).toEqual([]);
    expect(warnings[0]).toContain("expression is in the third column");
  });

  it("names a word that has several lingas by word:linga", () => {
    const { entries } = parseShabdas("guru\tpuM\t\t(a)\nguru\tstrI\t\t(b)\nrAma\tpuM\t\t(c)");
    expect(entries.map((e) => e.key)).toEqual(["guru:puM", "guru:strI", "rAma"]);
  });

  it("skips a repeated word and linga", () => {
    const { entries, warnings } = parseShabdas("rAma\tpuM\t\t(a)\nrAma\tpuM\t\t(b)");
    expect(entries.length).toBe(1);
    expect(entries[0].lisp).toBe("(a)");
    expect(warnings[0]).toContain("already listed");
  });

  it("gives an empty list for an empty file", () => {
    expect(parseShabdas("")).toEqual({ entries: [], warnings: [] });
  });
});

describe("filterShabdas", () => {
  const { entries } = parseShabdas(TSV);
  const names = (query, forms) => filterShabdas(entries, query, forms).map((e) => e.shabda);

  it("matches everything for no query", () => {
    expect(names(null)).toEqual(["rAma", "latA", "Pala"]);
    expect(names("")).toEqual(["rAma", "latA", "Pala"]);
    expect(names("  ")).toEqual(["rAma", "latA", "Pala"]);
  });

  it("matches part of a word", () => {
    expect(names("Am")).toEqual(["rAma"]);
    expect(names("a")).toEqual(["rAma", "latA", "Pala"]);
    expect(names("xyz")).toEqual([]);
  });

  it("matches the linga, without regard to case", () => {
    expect(names("strI")).toEqual(["latA"]);
    expect(names("STRI")).toEqual(["latA"]);
    expect(names("napuM")).toEqual(["Pala"]);
  });

  it("tries the other spellings of the query", () => {
    // Devanagari `राम` is `rAma`.
    expect(names("राम", (q) => (q === "राम" ? ["rAma"] : []))).toEqual(["rAma"]);
  });

  it("also searches the arTa, as typed or in the spellings that devaForms gives", () => {
    const withArtha = parseShabdas("rAma\tpuM\tश्रीरामचन्द्रः, बलभद्रः\t(a)\nlatA\tstrI\t\t(b)\nPala\tnapuMsaka\tवृक्षफलम्\t(c)").entries;
    const names = (q, d) => filterShabdas(withArtha, q, (x) => [x], d).map((e) => e.shabda);
    expect(names("बलभद्र")).toEqual(["rAma"]);
    expect(names("फलम्")).toEqual(["Pala"]);
    expect(names("balaBadra", (q) => (q === "balaBadra" ? ["बलभद्र"] : []))).toEqual(["rAma"]);
    expect(names("xyz")).toEqual([]);
  });

  it("searches the arTa only for a query of three characters or more", () => {
    const withArtha = parseShabdas("rAma\tpuM\tबलभद्रः\t(a)").entries;
    const names = (q) => filterShabdas(withArtha, q).map((e) => e.shabda);
    expect(names("ब")).toEqual([]);
    expect(names("बल")).toEqual([]);
    expect(names("बलभ")).toEqual(["rAma"]);
    expect(names("rAma")).toEqual(["rAma"]);
    expect(names("rA")).toEqual(["rAma"]); // the word is still found by one or two characters
  });

  it("keeps a word that has the linga sarva, and finds it by that name", () => {
    const { entries } = parseShabdas("yuzmad\tsarva\tत्वम्\t(sup (:prAtipadika yuzmad) puM)\nrAma\tpuM\t\t(c)");
    expect(entries[0]).toMatchObject({ shabda: "yuzmad", linga: "sarva", artha: "त्वम्", key: "yuzmad" });
    expect(filterShabdas(entries, "sarva").map((e) => e.shabda)).toEqual(["yuzmad"]);
    expect(filterShabdas(entries, "puM").map((e) => e.shabda)).toEqual(["rAma"]);
  });
});

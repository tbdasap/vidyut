import { describe, expect, it } from "vitest";
import { filterShabdas, parseShabdas } from "../../www/static/shabdapatha.js";

const TSV = [
  "shabda\tlinga\tlisp",
  "rAma\tpuM\t(sup (:prAtipadika rAma) puM)",
  "latA\tstrI\t(sup (:nyAp latA) strI)",
  "",
  "Pala\tnapuMsaka\t(sup (:prAtipadika Pala) napuMsaka)",
].join("\n");

describe("parseShabdas", () => {
  it("reads the three columns, and skips the header and blank lines", () => {
    const { entries, warnings } = parseShabdas(TSV);
    expect(warnings).toEqual([]);
    expect(entries.map((e) => [e.shabda, e.linga, e.lisp])).toEqual([
      ["rAma", "puM", "(sup (:prAtipadika rAma) puM)"],
      ["latA", "strI", "(sup (:nyAp latA) strI)"],
      ["Pala", "napuMsaka", "(sup (:prAtipadika Pala) napuMsaka)"],
    ]);
    expect(entries.map((e) => e.key)).toEqual(["rAma", "latA", "Pala"]);
  });

  it("reads a file without a header and one with CRLF line ends", () => {
    const { entries } = parseShabdas(TSV.split("\n").slice(1).join("\r\n"));
    expect(entries.map((e) => e.shabda)).toEqual(["rAma", "latA", "Pala"]);
  });

  it("skips a short line and says which", () => {
    const { entries, warnings } = parseShabdas("shabda\tlinga\tlisp\nrAma\tpuM\nhari\tpuM\t(sup (:prAtipadika hari) puM)");
    expect(entries.map((e) => e.shabda)).toEqual(["hari"]);
    expect(warnings).toEqual(["shabdapatha.tsv line 2: expected 3 columns (word, linga, expression)."]);
  });

  it("names a word that has several lingas by word:linga", () => {
    const { entries } = parseShabdas("guru\tpuM\t(a)\nguru\tstrI\t(b)\nrAma\tpuM\t(c)");
    expect(entries.map((e) => e.key)).toEqual(["guru:puM", "guru:strI", "rAma"]);
  });

  it("skips a repeated word and linga", () => {
    const { entries, warnings } = parseShabdas("rAma\tpuM\t(a)\nrAma\tpuM\t(b)");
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
});

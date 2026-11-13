// The list of words of the Subantani tab, from `data/shabdapatha.tsv`.
//
// The file is tab-separated and has four columns: the word (SLP1), its linga (`puM`, `strI` or
// `napuMsaka`), its arTa (Devanagari, may be empty) and the Lisp expression that the widget shows
// for it. The Lisp expression is last. The first line is a header. Blank lines are skipped.

/**
 * Parses the text of `shabdapatha.tsv`.
 *
 * Returns `{ entries, warnings }`. Each entry is `{ shabda, linga, artha, lisp, key }`. `artha` is
 * "" if the column is empty. `key` names the entry in a link: the word, or `word:linga` if another
 * line has the same word. A line that has no word, linga or expression is left out and named in
 * `warnings`; so is a line in the old layout of three columns (the expression in the third). A
 * line that repeats a word and a linga that an earlier line has is left out too.
 */
export function parseShabdas(tsv) {
    const warnings = [];
    const rows = [];
    tsv.split(/\r?\n/).forEach((line, n) => {
        if (line.trim() === "") return;
        const cols = line.split("\t").map((x) => x.trim());
        const [shabda, linga, artha = "", lisp = ""] = cols;
        if (n === 0 && shabda === "shabda") return;
        if (cols.length === 3 && artha.startsWith("(")) {
            warnings.push(`shabdapatha.tsv line ${n + 1}: the expression is in the third column. The columns are now word, linga, arTa, expression.`);
            return;
        }
        if (!shabda || !linga || !lisp) {
            warnings.push(`shabdapatha.tsv line ${n + 1}: expected 4 columns (word, linga, arTa, expression).`);
            return;
        }
        if (rows.some((r) => r.shabda === shabda && r.linga === linga)) {
            warnings.push(`shabdapatha.tsv line ${n + 1}: ${shabda} (${linga}) is already listed.`);
            return;
        }
        rows.push({ shabda, linga, artha, lisp });
    });
    const count = new Map();
    rows.forEach((r) => count.set(r.shabda, (count.get(r.shabda) || 0) + 1));
    const entries = rows.map((r) => ({ ...r, key: count.get(r.shabda) > 1 ? `${r.shabda}:${r.linga}` : r.shabda }));
    return { entries, warnings };
}

// The arTa is searched only for a query of at least this many characters, so that one or two
// letters do not match nearly every arTa.
export const MIN_ARTHA_QUERY = 3;

/**
 * Returns the entries that match `query`: those whose word contains it, whose linga does, or (if
 * the query has at least `MIN_ARTHA_QUERY` characters) whose arTa does. `forms` turns the query into the spellings (SLP1) to look for in the word; the page
 * reads Devanagari and Harvard-Kyoto as well as SLP1. `devaForms` does the same for the arTa, which
 * is in Devanagari; the query itself is always tried there. An empty or missing query matches
 * everything.
 */
export function filterShabdas(entries, query, forms = (q) => [q], devaForms = () => []) {
    if (query === null || query === undefined || query.trim() === "") return entries;
    const q = query.trim();
    const spellings = [q, ...forms(q)].filter((x) => x !== "");
    const arthaSpellings = [...q].length >= MIN_ARTHA_QUERY ? [q, ...devaForms(q)].filter((x) => x !== "") : [];
    return entries.filter(
        (e) =>
            spellings.some((s) => e.shabda.includes(s)) ||
            e.linga.toLowerCase().includes(q.toLowerCase()) ||
            (e.artha !== "" && arthaSpellings.some((s) => e.artha.includes(s))),
    );
}

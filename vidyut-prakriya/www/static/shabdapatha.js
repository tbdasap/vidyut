// The list of words of the Subantani tab, from `data/shabdapatha.tsv`.
//
// The file is tab-separated and has three columns: the word (SLP1), its linga (`puM`, `strI` or
// `napuMsaka`) and the Lisp expression that the widget shows for it. The first line is a header.
// Blank lines are skipped.

/**
 * Parses the text of `shabdapatha.tsv`.
 *
 * Returns `{ entries, warnings }`. Each entry is `{ shabda, linga, lisp, key }`. `key` names the
 * entry in a link: the word, or `word:linga` if another line has the same word. A line that has
 * fewer than three columns is left out and named in `warnings`. A line that repeats a word and a
 * linga that an earlier line has is left out too.
 */
export function parseShabdas(tsv) {
    const warnings = [];
    const rows = [];
    tsv.split(/\r?\n/).forEach((line, n) => {
        if (line.trim() === "") return;
        const [shabda, linga, lisp] = line.split("\t").map((x) => x.trim());
        if (n === 0 && shabda === "shabda") return;
        if (!shabda || !linga || !lisp) {
            warnings.push(`shabdapatha.tsv line ${n + 1}: expected 3 columns (word, linga, expression).`);
            return;
        }
        if (rows.some((r) => r.shabda === shabda && r.linga === linga)) {
            warnings.push(`shabdapatha.tsv line ${n + 1}: ${shabda} (${linga}) is already listed.`);
            return;
        }
        rows.push({ shabda, linga, lisp });
    });
    const count = new Map();
    rows.forEach((r) => count.set(r.shabda, (count.get(r.shabda) || 0) + 1));
    const entries = rows.map((r) => ({ ...r, key: count.get(r.shabda) > 1 ? `${r.shabda}:${r.linga}` : r.shabda }));
    return { entries, warnings };
}

/**
 * Returns the entries that match `query`: those whose word contains it, or whose linga does. `forms`
 * turns the query into the spellings to look for (the page reads Devanagari and Harvard-Kyoto as
 * well as SLP1). An empty or missing query matches everything.
 */
export function filterShabdas(entries, query, forms = (q) => [q]) {
    if (query === null || query === undefined || query.trim() === "") return entries;
    const q = query.trim();
    const spellings = [q, ...forms(q)].filter((x) => x !== "");
    return entries.filter(
        (e) => spellings.some((s) => e.shabda.includes(s)) || e.linga.toLowerCase().includes(q.toLowerCase()),
    );
}

//! AGDT 9-position postag: short and long renderings.

const POS: &[(char, &str, &str)] = &[
    ('n', "n", "noun"), ('v', "v", "verb"), ('a', "adj", "adjective"), ('d', "adv", "adverb"),
    ('l', "art", "article"), ('g', "ptcl", "particle"), ('c', "conj", "conjunction"),
    ('r', "prep", "preposition"), ('p', "pron", "pronoun"), ('m', "num", "numeral"),
    ('i', "interj", "interjection"), ('e', "excl", "exclamation"), ('u', "punct", "punctuation"),
    ('x', "?", "irregular"),
];
const PERSON: &[(char, &str, &str)] = &[('1', "1", "1st person"), ('2', "2", "2nd person"), ('3', "3", "3rd person")];
const NUMBER: &[(char, &str, &str)] = &[('s', "sg", "singular"), ('p', "pl", "plural"), ('d', "du", "dual")];
const TENSE: &[(char, &str, &str)] = &[
    ('p', "pres", "present"), ('i', "impf", "imperfect"), ('r', "perf", "perfect"),
    ('l', "plpf", "pluperfect"), ('t', "futpf", "future perfect"), ('f', "fut", "future"), ('a', "aor", "aorist"),
];
const MOOD: &[(char, &str, &str)] = &[
    ('i', "ind", "indicative"), ('s', "subj", "subjunctive"), ('o', "opt", "optative"),
    ('n', "inf", "infinitive"), ('m', "imp", "imperative"), ('p', "ptcp", "participle"),
];
const VOICE: &[(char, &str, &str)] = &[
    ('a', "act", "active"), ('p', "pass", "passive"), ('m', "mid", "middle"), ('e', "m/p", "medio-passive"),
];
const GENDER: &[(char, &str, &str)] = &[('m', "m", "masculine"), ('f', "f", "feminine"), ('n', "n", "neuter"), ('c', "c", "common")];
const CASE: &[(char, &str, &str)] = &[
    ('n', "nom", "nominative"), ('g', "gen", "genitive"), ('d', "dat", "dative"),
    ('a', "acc", "accusative"), ('v', "voc", "vocative"), ('l', "loc", "locative"),
];
const DEGREE: &[(char, &str, &str)] = &[('c', "comp", "comparative"), ('s', "sup", "superlative")];

fn look(t: &[(char, &'static str, &'static str)], c: char, long: bool) -> Option<&'static str> {
    t.iter().find(|x| x.0 == c).map(|x| if long { x.2 } else { x.1 })
}

fn render(tag: &str, long: bool) -> String {
    let c: Vec<char> = tag.chars().chain(std::iter::repeat('-')).take(9).collect();
    let tables = [PERSON, NUMBER, TENSE, MOOD, VOICE, GENDER, CASE, DEGREE];
    // Order for display: verbs person number tense mood voice; nominals case number gender.
    let order: &[usize] = if c[0] == 'v' { &[0, 1, 2, 3, 4, 5, 6] } else { &[6, 1, 5, 7] };
    let mut parts: Vec<&str> = Vec::new();
    if long || !matches!(c[0], 'n' | 'v' | 'a') {
        if let Some(p) = look(POS, c[0], long) {
            parts.push(p);
        }
    }
    for &k in order {
        if let Some(v) = look(tables[k], c[k + 1], long) {
            parts.push(v);
        }
    }
    parts.join(if long { ", " } else { " " })
}

pub fn short(tag: &str) -> String {
    render(tag, false)
}
pub fn long(tag: &str) -> String {
    render(tag, true)
}

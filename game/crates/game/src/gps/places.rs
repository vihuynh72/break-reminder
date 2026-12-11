//! Places to drive to: streets, intersections, named buildings and grounds,
//! and neighborhoods, found by what a driver types. Matching forgives case,
//! accents and punctuation, word order, unfinished words, a wrong letter or
//! two, "St" for "Street", "N" for "North" and "first" for "1st".

/// Words as places are compared: lower case, without accents or
/// punctuation, with street words, directions and ordinals spelled one way.
pub fn words(text: &str) -> Vec<String> {
    let mut clean = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match fold(c) {
            '\'' | '’' | '.' => {}
            '&' | '@' | '/' => clean.push_str(" and "),
            c if c.is_alphanumeric() => clean.push(c),
            _ => clean.push(' '),
        }
    }
    let mut out: Vec<String> = Vec::new();
    for word in clean.split_whitespace() {
        let word = canonical(word);
        // "twenty first" is 21.
        let tens = out.last().and_then(|w| match w.as_str() {
            "twenty" => Some(20),
            "thirty" => Some(30),
            "forty" => Some(40),
            _ => None,
        });
        match (tens, word.parse::<u32>()) {
            (Some(t), Ok(n)) if n < 10 => *out.last_mut().unwrap() = (t + n).to_string(),
            _ => out.push(word),
        }
    }
    out
}

fn fold(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c => c,
    }
}

const ORDINALS: &str = "first second third fourth fifth sixth seventh eighth ninth tenth \
    eleventh twelfth thirteenth fourteenth fifteenth sixteenth seventeenth eighteenth nineteenth";

fn canonical(word: &str) -> String {
    // "1st", "22nd", "3rd", "4th" are numbers.
    let digits = word.trim_end_matches(char::is_alphabetic);
    if !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && ["", "st", "nd", "rd", "th"].contains(&&word[digits.len()..])
    {
        return digits.trim_start_matches('0').to_string();
    }
    if let Some(n) = ORDINALS.split_whitespace().position(|o| o == word) {
        return (n + 1).to_string();
    }
    match word {
        "street" | "saint" => "st",
        "avenue" | "av" => "ave",
        "boulevard" => "blvd",
        "road" => "rd",
        "drive" => "dr",
        "lane" => "ln",
        "court" => "ct",
        "place" => "pl",
        "parkway" => "pkwy",
        "expressway" => "expy",
        "freeway" => "fwy",
        "highway" => "hwy",
        "circle" => "cir",
        "terrace" => "ter",
        "square" => "sq",
        "alley" => "aly",
        "plaza" => "plz",
        "north" => "n",
        "south" => "s",
        "east" => "e",
        "west" => "w",
        "mount" => "mt",
        "centre" => "center",
        "twentieth" => "20",
        "thirtieth" => "30",
        "fortieth" => "40",
        other => other,
    }
    .to_string()
}

/// Words a name can do without: directions, street types and small words.
const WEAK: &str = "the of and at de la el del n s e w st ave blvd rd dr ln ct pl way pkwy \
    expy fwy hwy cir ter aly";

fn weak(word: &str) -> bool {
    WEAK.split_whitespace().any(|w| w == word)
}

/// How well a typed word matches a word of a name, 0 to 1. `typing` marks
/// the last word while it may be unfinished.
fn likeness(typed: &str, word: &str, typing: bool) -> f32 {
    if typed == word {
        return 1.0;
    }
    let number = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if number(typed) || number(word) {
        return 0.0;
    }
    let (n, m) = (typed.chars().count(), word.chars().count());
    if word.starts_with(typed) && (typing || n >= 3) {
        return 0.6 + 0.3 * n as f32 / m as f32;
    }
    // Short words allow one slip but must start right.
    let allowed = match n {
        0..=2 => 0,
        3..=4 if typed.chars().next() != word.chars().next() => 0,
        3..=6 => 1,
        _ => 2,
    };
    if allowed > 0 {
        if typos(typed, word) <= allowed {
            return 0.7;
        }
        if typing && m > n && typos(typed, &word.chars().take(n).collect::<String>()) <= allowed {
            return 0.55;
        }
    }
    0.0
}

/// Letters to add, drop, change or swap with a neighbor to turn `a` into `b`.
fn typos(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        rows[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + change);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = d;
        }
    }
    rows[a.len()][b.len()]
}

/// How well typed words match a name's words, or `None` when a word that
/// matters is missing. Each word of the name matches one typed word.
fn score(terms: &[(&str, bool)], words: &[String]) -> Option<f32> {
    let mut used = vec![false; words.len()];
    let (mut sum, mut strong, mut extra) = (0.0, 0, 0.0);
    for &(typed, typing) in terms {
        let best = words
            .iter()
            .enumerate()
            .filter(|(i, _)| !used[*i])
            .map(|(i, w)| (i, likeness(typed, w, typing)))
            .filter(|(_, s)| *s > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match (best, weak(typed)) {
            (Some((i, s)), true) => {
                used[i] = true;
                extra += 0.05 * s;
            }
            (Some((i, s)), false) => {
                used[i] = true;
                sum += s;
                strong += 1;
            }
            (None, true) => extra -= 0.15,
            (None, false) => return None,
        }
    }
    if strong == 0 {
        return None;
    }
    let missed = words
        .iter()
        .zip(&used)
        .filter(|(w, u)| !**u && !weak(w))
        .count();
    Some(sum / strong as f32 + extra - 0.06 * missed as f32)
}

type Terms<'a> = &'a [(&'a str, bool)];

/// Ways to read the typed words as two streets: around "and" or "at" if
/// there is one, joined, or else at every gap between words.
fn splits<'a>(terms: Terms<'a>) -> Vec<(Terms<'a>, Terms<'a>, bool)> {
    if terms.len() < 2 {
        return Vec::new();
    }
    let at = terms[1..terms.len() - 1]
        .iter()
        .position(|(w, _)| matches!(*w, "and" | "at"))
        .map(|k| k + 1);
    match at {
        Some(k) => vec![(&terms[..k], &terms[k + 1..], true)],
        None => (1..terms.len())
            .map(|k| (&terms[..k], &terms[k..], false))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_spelled_one_way() {
        assert_eq!(words("North First Street"), ["n", "1", "st"]);
        assert_eq!(words("N 1st St."), ["n", "1", "st"]);
        assert_eq!(words("Twenty-First Ave"), ["21", "ave"]);
        assert_eq!(
            words("Plaza de César Chávez"),
            ["plz", "de", "cesar", "chavez"]
        );
        assert_eq!(words("Children's  Museum"), ["childrens", "museum"]);
        assert_eq!(words("1st & Santa Clara"), ["1", "and", "santa", "clara"]);
        assert_eq!(typos("japantwon", "japantown"), 1);
        assert_eq!(typos("pedor", "pedro"), 1);
        assert_eq!(typos("clara", "clark"), 1);
    }
}

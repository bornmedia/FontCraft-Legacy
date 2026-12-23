//! Search with "formulas": `260256-arial-lato` finds everything matching 260256 except Arial and
//! Lato; `260256+arial+lato` finds only the Arial and Lato fonts among the 260256 results.
//!
//! The text before the first `+`/`-` is the normal search (every word must match). Each `+part`
//! adds a choice – at least one of them must match; each `-part` must not match. (A `-` is always
//! read this way, so "arial-bold" means "Arial, but not Bold".)

/// A parsed search: (normal words, + parts, - parts); each part is a list of words that all match.
#[derive(Debug, PartialEq, Default)]
pub struct Query {
    pub base: Vec<String>,
    pub plus: Vec<Vec<String>>,
    pub minus: Vec<Vec<String>>,
}

impl Query {
    pub fn is_empty(&self) -> bool {
        self.base.is_empty() && self.plus.is_empty() && self.minus.is_empty()
    }

    /// Does a font match? `has(word)` says whether a single (lower-case) word is found in it.
    pub fn matches(&self, has: &dyn Fn(&str) -> bool) -> bool {
        let all = |ws: &Vec<String>| !ws.is_empty() && ws.iter().all(|w| has(w));
        self.base.iter().all(|w| has(w)) && (self.plus.is_empty() || self.plus.iter().any(all)) && !self.minus.iter().any(all)
    }
}

/// Read a search text (already lower case).
pub fn parse(q: &str) -> Query {
    let mut out = Query::default();
    let mut part = String::new();
    // 0 = base, 1 = plus, 2 = minus
    let mut kind = 0u8;
    let push = |out: &mut Query, kind: u8, part: &str| {
        let words: Vec<String> = part.split_whitespace().map(String::from).collect();
        if words.is_empty() {
            return;
        }
        match kind {
            0 => out.base.extend(words),
            1 => out.plus.push(words),
            _ => out.minus.push(words),
        }
    };
    for c in q.chars() {
        let op = match c {
            '+' => Some(1u8),
            '-' => Some(2u8),
            _ => None,
        };
        match op {
            Some(o) => {
                push(&mut out, kind, &part);
                part.clear();
                kind = o;
            }
            None => part.push(c),
        }
    }
    push(&mut out, kind, &part);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn formulas() {
        assert_eq!(parse("260256"), Query { base: v(&["260256"]), ..Default::default() });
        let q = parse("260256-arial-lato");
        assert_eq!(q.base, v(&["260256"]));
        assert_eq!(q.minus, vec![v(&["arial"]), v(&["lato"])]);
        let q = parse("260256+arial+lato");
        assert_eq!(q.plus, vec![v(&["arial"]), v(&["lato"])]);
        let q = parse("helvetica neue - condensed");
        assert_eq!(q.base, v(&["helvetica", "neue"]));
        assert_eq!(q.minus, vec![v(&["condensed"])]);
        // matching
        let font = |text: &'static str| move |w: &str| text.contains(w);
        let q = parse("260256-arial");
        assert!(q.matches(&font("lato regular 260256")));
        assert!(!q.matches(&font("arial mt pro 260256")));
        assert!(!q.matches(&font("lato regular 999")));
        let q = parse("260256+arial+lato");
        assert!(q.matches(&font("arial 260256")));
        assert!(q.matches(&font("lato 260256")));
        assert!(!q.matches(&font("inter 260256")));
        assert!(parse("").is_empty());
        assert!(parse("-arial").matches(&font("lato")));
    }
}

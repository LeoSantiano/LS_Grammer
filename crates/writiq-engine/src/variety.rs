//! Detects when a text consistently follows another variety's spelling, so surfaces can offer
//! to switch instead of flagging every "colour" as a misspelling of "color".

use crate::text::{self, TokKind};
use crate::types::Variety;

/// (British/Commonwealth form, American form)
const PAIRS: &[(&str, &str)] = &[
    ("colour", "color"), ("colours", "colors"), ("coloured", "colored"), ("favour", "favor"),
    ("favourite", "favorite"), ("honour", "honor"), ("behaviour", "behavior"), ("labour", "labor"),
    ("neighbour", "neighbor"), ("neighbourhood", "neighborhood"), ("humour", "humor"),
    ("flavour", "flavor"), ("rumour", "rumor"), ("harbour", "harbor"), ("endeavour", "endeavor"),
    ("centre", "center"), ("centres", "centers"), ("centred", "centered"), ("theatre", "theater"),
    ("metre", "meter"), ("litre", "liter"), ("fibre", "fiber"), ("travelled", "traveled"),
    ("travelling", "traveling"), ("cancelled", "canceled"), ("cancelling", "canceling"),
    ("modelling", "modeling"), ("labelled", "labeled"), ("programme", "program"),
    ("analyse", "analyze"), ("analysed", "analyzed"), ("catalogue", "catalog"),
    ("dialogue", "dialog"), ("defence", "defense"), ("offence", "offense"), ("licence", "license"),
    ("grey", "gray"), ("cheque", "check"), ("jewellery", "jewelry"), ("tyre", "tire"),
    ("aluminium", "aluminum"), ("mum", "mom"), ("organisation", "organization"),
    ("organise", "organize"), ("organised", "organized"), ("realise", "realize"),
    ("realised", "realized"), ("recognise", "recognize"), ("apologise", "apologize"),
    ("enquiry", "inquiry"), ("practise", "practice"), ("judgement", "judgment"),
];

fn is_british_family(v: Variety) -> bool {
    !matches!(v, Variety::American)
}

/// Returns a suggested variety when at least three spelling markers point the other way and
/// they make up at least 80% of all markers.
pub fn hint(chars: &[char], current: Variety) -> Option<Variety> {
    let toks = text::tokenize(chars);
    let (mut british, mut american) = (0usize, 0usize);
    for t in toks.iter().filter(|t| t.kind == TokKind::Word) {
        if PAIRS.iter().any(|(b, _)| *b == t.lower) {
            british += 1;
        } else if PAIRS.iter().any(|(_, a)| *a == t.lower) {
            // "check", "program", "meter", "license", "practice" are also British words in some senses.
            if !matches!(t.lower.as_str(), "check" | "program" | "meter" | "license" | "practice" | "tire" | "mom") {
                american += 1;
            }
        }
    }
    let total = british + american;
    if total < 3 {
        return None;
    }
    if is_british_family(current) && american >= 3 && american * 100 >= total * 80 {
        return Some(Variety::American);
    }
    if !is_british_family(current) && british >= 3 && british * 100 >= total * 80 {
        return Some(Variety::British);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_british() {
        let c: Vec<char> = "The colour of the theatre and the neighbourhood we travelled through.".chars().collect();
        assert_eq!(hint(&c, Variety::American), Some(Variety::British));
        assert_eq!(hint(&c, Variety::Indian), None);
    }
}

//! The pictures that the library has no part for, as markup that `web/main.ts` puts in the page: a range on a scale,
//! and a drawing. Their look is `web/trial.css`, in the tokens of the library's look.

use viewtree::Node;
use viewtree::node::foreign;

use crate::sheet::Reach;

/// What a picture is called in the markup of the page.
const KIND: &str = "desk-picture";

/// `markup`, and what it shows to a person who does not see it.
pub fn picture<M>(markup: String, shows: impl Into<String>) -> Node<M> {
    foreign(KIND, markup, shows)
}

fn hundred(share: f64) -> String {
    format!("{:.1}%", 100.0 * share)
}

/// The belief now, and where a test leaves it if it fails and if it holds.
pub fn either<M>(now: f64, failed: f64, held: f64) -> Node<M> {
    let end = |share: f64, word: &str| format!("<b style='left:{}'>{word} {:.0}%</b>", hundred(share), 100.0 * share);
    let markup = format!(
        "<div class='either'><i class='span' style='left:{};width:{}'></i><i class='now' style='left:{}'></i>{}{}</div>",
        hundred(failed),
        hundred(held - failed),
        hundred(now),
        end(failed, "no"),
        end(held, "yes")
    );
    picture(markup, format!("{:.0}% if it fails, and {:.0}% if it holds.", 100.0 * failed, 100.0 * held))
}

/// Where a goal stands, what the open experiments could make of it, and the rest, which none of them reaches.
pub fn reach<M>(reach: Reach) -> Node<M> {
    scale(reach, "", "")
}

/// The same, with its numbers and what each stretch is.
pub fn reach_said<M>(reach: Reach) -> Node<M> {
    let Reach { low, now, high } = reach;
    let words = format!(
        "<b class='at' style='left:{}'>{:.0}%</b>\
         <small style='right:calc(100% - {})'>what we have open: {:.0}% to {:.0}%</small>\
         <small class='rest'>no experiment</small>",
        hundred(now),
        100.0 * now,
        hundred(high),
        100.0 * low,
        100.0 * high,
    );
    scale(reach, " said", &words)
}

fn scale<M>(Reach { low, now, high }: Reach, class: &str, words: &str) -> Node<M> {
    let markup = format!(
        "<div class='reach{class}'><i class='span' style='left:{};width:{}'></i><i class='unknown' style='left:{}'></i>\
         <i class='now' style='left:{}'></i>{words}</div>",
        hundred(low),
        hundred(high - low),
        hundred(high),
        hundred(now)
    );
    let shows = format!(
        "It stands at {:.0}%. What we have open could leave it between {:.0}% and {:.0}%. No experiment reaches the rest.",
        100.0 * now,
        100.0 * low,
        100.0 * high
    );
    picture(markup, shows)
}

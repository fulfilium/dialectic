//! Another program puts the claims beside its own page: pressing the name of a belief in the text opens the claim in a
//! window of its own, and the text stays in view, on a phone and on a screen.

use neighbour::{Desk, NAMED, Notebook, Screen};
use tiles::{Address, Px, Size};
use tileshost::{Desk as _, Followed, HomeStands};

#[test]
fn a_belief_named_in_a_text_opens_beside_it() {
    for (w, h) in [(412, 820), (1440, 850)] {
        let mut desk = Desk::open(None, "/");
        desk.stage.room(Size { w: Px(w), h: Px(h) }, HomeStands::Nowhere);
        let text = desk.stage.arrives("/", None, tileshost::Front::Windows);
        let notes = Screen::from(Notebook).print();
        let link = tileshost::mention(&dialectic_app::Page::belief(NAMED));
        let Followed::Leads { press, .. } = desk.stage.followed(&notes, &link[1..]) else {
            panic!("{w}: the link leads nowhere, from {text}");
        };
        desk.stage.pressed(&press).expect("a window opens");
        let drawing = desk.stage.drawing();
        let drawn: Vec<&str> =
            drawing.windows.iter().flat_map(|window| &window.pages).map(|page| page.page.as_str()).collect();
        assert_eq!(drawing.windows.len(), 2, "{w}: {drawn:?}");
        assert!(drawn.contains(&notes.as_str()), "{w}: the text is not in view, but {drawn:?}");
        assert!(drawn.contains(&"/dialectic/beliefs/few_real_days"), "{w}: {drawn:?}");
    }
}

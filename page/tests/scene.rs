//! The page as a browser drives it, over the worked example: the store in `example/store`, which the commands of
//! `../examples/heat_pump.console` wrote. The page's numbers must be the ones that file shows the command line printing.

use std::path::{Path, PathBuf};

use dialectic::words::TOO_MUCH;
use dialectic_app::{Came, Fetched, Found, Look, Page, Part, Posted, Reader, Row, Shown, To, Until};
use dialectic_page::Desk;
use serde_json::Value;
use tiles::{Address, Px, Size};
use tileshost::{Beside, Desk as _, Followed, Front, HomeStands, Press};
use viewtree::dom::{Dom, Shape};
use viewtree::host::Host;
use viewtree::patch::{self, ROOT};

fn here(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// What a fetch of the example store gives.
fn fetched() -> Posted {
    let objects = std::fs::read_dir(here("example/store/objects")).expect("the store");
    let objects = objects.map(|entry| {
        let path = entry.expect("an entry").path();
        let name = path.file_stem().and_then(|name| name.to_str()).expect("a name").to_owned();
        (name, std::fs::read_to_string(&path).expect("an object"))
    });
    Posted::Fetched(Fetched { store: None, came: Came::Objects { objects: objects.collect(), missing: 0 } })
}

/// The desktop of a document opened at `address`, in a window of this size, with the store read.
fn open(address: &str, (w, h): (u32, u32)) -> Desk {
    let mut desk = Desk::open(None, address);
    desk.stage.room(Size { w: Px(w), h: Px(h) }, HomeStands::Nowhere);
    desk.stage.arrives(address, None, Front::Windows);
    assert_eq!(desk.wanted(), [None], "{address}: the store beside the page");
    desk.posted(fetched());
    desk
}

/// One page as it is drawn.
struct Drawn {
    dom: Dom,
}

impl Drawn {
    fn of(desk: &Desk, address: &str) -> Drawn {
        let flags = serde_json::to_string(&desk.told(&Page::parse(address).expect(address))).expect("JSON");
        let (_, first) = Host::<Shown>::start(&flags).expect("flags");
        let mut dom = Dom::default();
        dom.apply(&patch::decode(&first).expect("patches read back"));
        Drawn { dom }
    }

    fn text(&self, id: u32) -> String {
        match &self.dom.nodes[&id] {
            Shape::Text(words) => words.clone(),
            _ => self.dom.kids.get(&id).into_iter().flatten().map(|kid| self.text(*kid) + "\n").collect(),
        }
    }

    fn page(&self) -> String {
        self.dom.kids[&ROOT].iter().map(|id| self.text(*id)).collect()
    }

    /// Where each item of a list leads, in page order.
    fn links(&self) -> Vec<String> {
        let mut ids = Vec::new();
        self.dom.ids(ROOT, &mut ids);
        let to = |id: u32| match &self.dom.nodes[&id] {
            Shape::Element { attrs, .. }
                if attrs.get("class").is_some_and(|c| c.split(' ').any(|word| word == "prosopon-item-open")) =>
            {
                attrs.get("href").cloned()
            }
            _ => None,
        };
        ids.into_iter().filter_map(to).collect()
    }

    /// The words under each element of this class, in page order.
    fn all(&self, class: &str) -> Vec<String> {
        let mut ids = Vec::new();
        self.dom.ids(ROOT, &mut ids);
        let has = |id: &u32| {
            matches!(&self.dom.nodes[id], Shape::Element { attrs, .. }
            if attrs.get("class").is_some_and(|c| c.split(' ').any(|word| word == class)))
        };
        ids.into_iter().filter(has).map(|id| self.text(id).trim().to_owned()).collect()
    }
}

/// The rows of the last table that `dialectic show` prints in the example: each claim with its belief, where it is one number.
fn golden() -> Vec<(String, f64)> {
    let example = std::fs::read_to_string(here("../examples/heat_pump.console")).expect("the example");
    let (_, last) = example.rsplit_once("\nclaim    ").expect("a table");
    let rows = last.lines().skip(1).take_while(|line| !line.starts_with("goal:"));
    rows.filter_map(|row| {
        let mut words = row.split_whitespace();
        Some((words.next()?.to_owned(), words.next()?.parse().ok()?))
    })
    .collect()
}

/// The rows of a page, those of its sections too.
fn rows<'a>(parts: &'a [Part]) -> Vec<&'a Row> {
    let of = |part: &'a Part| match part {
        Part::Rows { rows, .. } => rows.iter().collect(),
        Part::Search { lists, .. } => {
            lists.iter().flat_map(|list: &Found| list.rows.iter().map(|sought| &sought.row)).collect()
        }
        Part::Chapter { parts, .. } => rows(parts),
        Part::Sentence { .. }
        | Part::Note { .. }
        | Part::Belief { .. }
        | Part::Seen { .. }
        | Part::Named { .. }
        | Part::Quoted { .. }
        | Part::Film { .. } => Vec::new(),
    };
    parts.iter().flat_map(of).collect()
}

fn seen(desk: &mut Desk, at: &str) {
    let at = Until::try_from(at.to_owned()).expect("an instant");
    desk.posted(Posted::Seen { look: Look { store: None, at } });
}

#[test]
fn the_page_says_what_the_command_line_prints() {
    let desk = open("/", (412, 870));
    let sheet = desk.told(&Page::parse("/beliefs").expect("the list"));
    let every = rows(&sheet.parts);
    assert_eq!(every.len(), 11, "each claim stands once");
    let golden = golden();
    assert_eq!(golden.len(), 10, "one claim of the eleven is composed, and its belief is an interval");
    for (name, belief) in golden {
        let href = format!("#/beliefs/{name}");
        let row = every.iter().find(|row| matches!(&row.to, To::Page { href: to } if *to == href));
        let row = row.unwrap_or_else(|| panic!("{name} is not listed"));
        let value = row.value.as_ref().expect("a belief has a number");
        assert!(
            (value.place - belief).abs() < 6e-4,
            "{name}: the page has {} and the command line {belief}",
            value.place
        );
        assert_eq!(value.words, format!("{:.0}%", 100.0 * value.place), "{name}");
        let tested = row.facts.last().expect("a fact");
        assert!(tested.contains(" confidence, tested in "), "{name}: {tested}");
    }

    let page = |address: &str| Drawn::of(&desk, address);
    let claim = page("/beliefs/saves_energy");
    assert!(claim.links().contains(&"#/beliefs/saves_energy/A".to_owned()), "a claim leads to its evidence");
    let evidence = page("/beliefs/saves_energy/A");
    for words in ["came out for the claim: from 30% to 46%", "it should hold 8 times in 10", "by engineer"] {
        assert!(evidence.page().contains(words), "{words} is not in\n{}", evidence.page());
    }
    assert_eq!(evidence.links(), ["#/beliefs/saves_energy", "#/runs/mild-1", "#/runs/stock-mild", "#/runs/mild-2"]);
    let open = page("/beliefs/few_real_days");
    assert!(open.page().contains("no 23%, yes 88%"), "an open test says both ends\n{}", open.page());

    // The same objects read at another instant, and without a writer: the numbers of the example's earlier tables.
    for (address, words) in [
        ("/beliefs/saves_energy?at=2026-09-11T00:00:00", "About as likely as not, 46%."),
        ("/beliefs/trains_in_an_hour?at=2026-09-21T00:00:00", "Likely, 77%."),
        ("/beliefs/trains_in_an_hour?at=2026-09-21T00:00:00&without=assistant", "About as likely as not, 40%."),
        ("/beliefs/none", "This store holds no claim none"),
        ("/beliefs/attic/none", "This store holds no evidence none on the claim attic"),
        ("/beliefs/attic/A", "This store holds no evidence A on the claim attic"),
        ("/micropapers/none", "This store holds no micropaper none"),
        ("/runs/none", "This store holds no run none"),
    ] {
        let said = page(address).all("prosopon-sentence");
        assert!(said[0].starts_with(words), "{address}: {said:?}");
    }
}

/// The first page is the difference of two readings: what came after the last look, and only that. A look at an older
/// instant that comes later, from another tab, changes nothing.
#[test]
fn today_says_what_is_new_since_the_person_looked() {
    let papers = |desk: &Desk| -> Vec<String> {
        let sheet = desk.told(&Page::parse("/").expect("the first page"));
        let told = rows(&sheet.parts).into_iter().filter_map(|row| match &row.to {
            To::Page { href } => href.strip_prefix("#/micropapers/").map(str::to_owned),
            To::Nowhere | To::Open { .. } => None,
        });
        told.collect()
    };
    let title = |desk: &Desk| desk.told(&Page::parse("/").expect("the first page")).title;
    let mut desk = open("/", (390, 844));
    assert_eq!(title(&desk), "New to you");
    assert_eq!(papers(&desk), ["controller_saves", "towns_agree", "an_hour_is_enough"]);
    seen(&mut desk, "2026-11-08T00:00:00");
    assert_eq!(papers(&desk), ["controller_saves", "towns_agree"]);
    let sheet = desk.told(&Page::parse("/").expect("the first page"));
    let moved: Vec<&Row> =
        rows(&sheet.parts).into_iter().filter(|row| row.facts.contains(&"It was 50%".to_owned())).collect();
    assert_eq!(moved.len(), 1, "the one claim that moved since, with what it was");

    let Some(Part::Seen { look }) = sheet.parts.iter().find(|part| matches!(part, Part::Seen { .. })) else {
        panic!("a page with news takes a look")
    };
    desk.posted(Posted::Seen { look: look.clone() });
    assert_eq!(title(&desk), "Nothing new");
    let older = Look { store: None, at: Until::try_from("2026-09-01T09:00:00".to_owned()).expect("an instant") };
    desk.posted(Posted::Kept { looks: [older].into() });
    assert_eq!(title(&desk), "Nothing new", "a set of looks only grows");
    let mut again = Desk::open(desk.kept().as_deref(), "/");
    again.posted(fetched());
    assert_eq!(title(&again), "Nothing new", "the device keeps the looks");
}

/// Where a belief has fallen since the words were written, the sign stands at that finding and at no other, and the top
/// counts it.
#[test]
fn a_fallen_belief_is_signed_at_its_finding() {
    let desk = open("/", (390, 844));
    let sheet = desk.told(&Page::parse("/micropapers/towns_agree").expect("a micropaper"));
    let notes = |parts: &[Part]| -> Vec<String> {
        let notes = parts.iter().filter_map(|part| match part {
            Part::Note { words } => Some(words.clone()),
            _ => None,
        });
        notes.collect()
    };
    assert_eq!(notes(&sheet.parts), ["Since this was written, a belief under 1 of its 2 findings has fallen."]);
    let signed: Vec<&str> = sheet
        .parts
        .iter()
        .filter_map(|part| match part {
            Part::Chapter { heading, parts } if notes(parts).iter().any(|words| words == TOO_MUCH) => {
                Some(heading.as_str())
            }
            _ => None,
        })
        .collect();
    assert_eq!(signed, ["Four of the first five towns used less energy."]);
    let then = rows(&sheet.parts).into_iter().filter(|row| row.facts[0] == "It was 99% when this was written");
    assert_eq!(then.count(), 1);
}

/// A store with nothing in it draws no list, and the bar names none.
#[test]
fn an_empty_list_has_no_name() {
    let mut desk = Desk::open(None, "/");
    desk.posted(Posted::Fetched(Fetched { store: None, came: Came::Objects { objects: Vec::new(), missing: 0 } }));
    let sheet = desk.told(&Page::parse("/").expect("the first page"));
    assert!(sheet.parts.iter().all(|part| matches!(part, Part::Note { .. })), "{:?}", sheet.parts);
    let names: Vec<String> = desk.applications().into_iter().map(|application| application.name).collect();
    assert_eq!(names, ["Today"]);
}

/// A claim's address that somebody kept opens that claim, with the list over its window, and another reading of one store
/// fetches nothing.
#[test]
fn a_kept_address_of_a_claim_opens_it() {
    for address in ["/beliefs/saves_energy", "/beliefs/saves_energy?at=2026-09-11T00:00:00&without=assistant"] {
        for size in [(412, 870), (1440, 900)] {
            let mut desk = open(address, size);
            assert_eq!(desk.stage.desktop().focused().print(), address);
            let drawing = desk.stage.drawing();
            let claim = drawing.windows.iter().find(|window| window.names.iter().any(|name| name.page == address));
            assert_eq!(claim.expect(address).names.len(), 2, "{address}: the list is over the claim's window");
            assert!(desk.wanted().is_empty(), "{address}: the store is read once");
            let again = desk.stage.arrives(address, None, Front::Windows);
            let mut reopened = open(&again, size);
            assert_eq!(reopened.stage.arrives(&again, None, Front::Windows), again, "the desktop's address reads back");
        }
    }
}

/// A row that names another claim opens it in a window of its own, and the list marks what is open.
#[test]
fn a_claim_named_by_a_claim_opens_beside_it() {
    let mut desk = open("/beliefs/one_number", (1440, 900));
    let from = "/beliefs/one_number".to_owned();
    let Followed::Leads { press, .. } = desk.stage.followed(&from, "/beliefs/attic") else { panic!("no link") };
    desk.stage.pressed(&press).expect("a window opens");
    assert_eq!(desk.stage.drawing().windows.len(), 3, "the first page, the claim, and the one it names");
    let list = desk.told(&Page::parse("/beliefs").expect("the list"));
    let marked = rows(&list.parts).iter().any(|row| matches!(&row.to, To::Open { href } if href == "#/beliefs/attic"));
    assert!(marked);
    // ↓ turns the claim to the next one that is not open.
    let turns = serde_json::to_value(Beside::of(&desk).line.turn).expect("JSON");
    assert_eq!(turns["type"], "Among", "{turns}");
    let next: Press = serde_json::from_value(turns["next"].clone()).expect("a claim after it");
    desk.stage.pressed(&next).expect("it turns");
    assert_eq!(
        Value::from(desk.stage.desktop().focused().print()).as_str().map(|a| a.starts_with("/beliefs/")),
        Some(true)
    );
}

/// An address that names no place leaves the desktop as it was, and the first window reads the store that it names.
#[test]
fn an_address_is_read_as_it_is_written() {
    for address in [
        "/",
        "/?without=a",
        "/beliefs/warm?store=gh:owner/repo/dir&at=2026-09-11T00:00:00&without=a&without=b",
        "/beliefs/a%2Fb%3F%7Ec%20d/%C3%A9",
        "/beliefs/warm?store=https://example.org/a%7Eb%26c/",
    ] {
        assert_eq!(Page::parse(address).expect(address).print(), address);
    }
    for address in ["/claims", "/beliefs/", "/beliefs/a/b/c", "/runs", "/?at=yesterday", "/?colour=red", "beliefs/warm"]
    {
        assert!(Page::parse(address).is_none(), "{address}");
    }
    assert_eq!(Reader::of("/nowhere?store=gh:owner/repo").store.as_deref(), Some("gh:owner/repo"));
    // An instant that does not read leaves the named store, and not the one beside the page.
    let address = "/beliefs/warm?store=gh:owner/repo&at=yesterday";
    let desk = Desk::open(None, address);
    let first = desk.stage.desktop().focused();
    assert_eq!((first.print().as_str(), first.reader.at), ("/?store=gh:owner/repo", None), "{address}");
    let mut desk = open("/beliefs/attic", (412, 870));
    for nowhere in ["/nowhere", "/?at=yesterday"] {
        assert_eq!(
            desk.stage.arrives(nowhere, None, Front::Windows),
            desk.stage.arrives("/beliefs/attic", None, Front::Windows)
        );
    }
}

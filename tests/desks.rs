//! Every page on every desktop of Hale: where the places are, that all of it can be reached, and that no word breaks.
//! The pictures are kept in `HALE_CENTER_OUT` when it is set.

mod world;

use hale_center::{
    app::{Msg, Page},
    design::Restyle,
    pages::look::HOLD,
    work::Deed,
};
use hale_ui::{Code, Id, Lang, Mood, Style};
use world::{Play, World};

const LOOKS: [(Style, &str); 3] = [
    (Style::Tan, include_str!("looks/tan.json")),
    (Style::Ada, include_str!("looks/ada.json")),
    (Style::Pano, include_str!("looks/pano.json")),
];

type Make = fn() -> World;

fn trying() -> World {
    World { design: Ok(world::trying()), ..World::ordinary() }
}

/// Width, height and scale of the window, and how large the person wants the letters.
const SCREENS: [(u32, u32, f32, &str); 7] = [
    (760, 520, 1.0, "1"),
    (1000, 720, 1.0, "1"),
    (1366, 768, 1.0, "1"),
    (1920, 1080, 1.0, "1"),
    (2560, 1440, 2.0, "1"),
    (683, 316, 1.0, "1"),
    (1280, 740, 1.0, "1.5"),
];

fn play(world: World, page: Page, look: &str, screen: (u32, u32, f32, &str), lang: Lang, mood: Mood) -> Play {
    let look = look.replace("\"scale\": 1,", &format!("\"scale\": {},", screen.3));
    let mut play = Play::new(world, page, (screen.0, screen.1), screen.2, lang, mood);
    play.stage.follow(&look, (760, 520));
    play.stage.advance(700.0);
    play
}

/// Paths and names from outside have no better place to break.
fn has_to_break(words: &str) -> bool {
    words.split_whitespace().any(|w| w.contains('/') || w.chars().count() > 24)
}

fn draw(style: Style, look: &str) {
    let worlds: [(&str, Make); 5] = [
        ("ordinary", World::ordinary),
        ("trying", trying),
        ("long", World::long),
        ("empty", World::empty),
        ("broken", World::broken),
    ];
    for (name, world) in worlds {
        for page in Page::ALL {
            for screen in SCREENS {
                for (lang, mood) in
                    [(Lang::Tr, Mood::Night), (Lang::En, Mood::Day), (Lang::Tr, Mood::Day), (Lang::En, Mood::Night)]
                {
                    let usual = (lang == Lang::Tr) == (mood == Mood::Night);
                    if !usual && (name != "ordinary" || screen.0 != 1000) {
                        continue;
                    }
                    let mut play = play(world(), page, look, screen, lang, mood);
                    let size = format!("{}x{}-{}", screen.0, screen.1, screen.3);
                    let file = format!("desks/{}/{}-{name}-{size}-{}-{mood:?}", style.name(), page.code(), lang.code());
                    play.keep(&file);
                    assert!(play.stage.is_consistent(), "partial drawing left something behind in {file}");
                    let broken: Vec<_> = play.stage.broken().iter().filter(|w| !has_to_break(w)).cloned().collect();
                    assert!(broken.is_empty(), "{file}: {broken:?}");
                    let all = play.stage.reach();
                    for p in Page::ALL {
                        let id = Id::from(&*format!("page {}", p.code()));
                        assert!(all.iter().any(|r| r.id == id), "{p:?} is not in {file}");
                    }
                }
            }
        }
    }
}

#[test]
fn every_page_looks_right_on_every_desktop() {
    std::thread::scope(|all| {
        LOOKS.map(|(style, look)| all.spawn(move || draw(style, look))).map(|t| t.join().unwrap())
    });
}

#[test]
fn whole_pages_can_be_seen() {
    for (style, look) in LOOKS {
        for page in Page::ALL {
            for (mood, lang) in [(Mood::Night, Lang::Tr), (Mood::Day, Lang::En)] {
                let play = play(World::ordinary(), page, look, (1100, 2600, 1.0, "1"), lang, mood);
                play.keep(&format!("desks/{}/whole-{}-{mood:?}", style.name(), page.code()));
            }
        }
        let mut play = play(World::ordinary(), Page::Help, look, (1000, 720, 1.0, "1"), Lang::Tr, Mood::Night);
        play.stage.engine().send(Msg::Collect);
        play.stage.advance(700.0);
        play.keep(&format!("desks/{}/report", style.name()));
    }
}

#[test]
fn the_way_back_to_the_default_is_as_long_on_every_desktop() {
    for (style, look) in LOOKS {
        let mut play = play(World::ordinary(), Page::Look, look, (1000, 3600, 1.0, "1"), Lang::Tr, Mood::Night);
        play.asked();
        for _ in 0..5 {
            for id in ["reset", "reset", "go on", "go on", "reset for good", "reset for good"] {
                play.stage.click(id);
                play.stage.advance(20.0);
            }
        }
        play.stage.advance(400.0);
        play.keep(&format!("desks/{}/last-step", style.name()));
        assert_eq!(play.deeds(), []);
        assert!(play.stage.click("reset for good"));
        play.stage.hold(Code::Enter);
        play.stage.advance(f64::from(HOLD) * 1.2);
        play.stage.release(Code::Enter);
        play.stage.advance(100.0);
        assert_eq!(play.deeds().remove(0).1, Deed::Restyle(Restyle::Reset), "{style:?}");
    }
}

/// What the names of the parts say has to be true where the person looks.
#[test]
fn the_place_of_the_apps_is_named_as_it_is() {
    for (style, words) in [
        ("line", "Uygulamaların durduğu çizgi"),
        ("tan", "Soldaki sütun"),
        ("ada", "Üstteki çubuk ve alttaki sıra"),
        ("pano", "Görev çubuğu"),
    ] {
        let show = format!(r#"{{"style":"{style}","design":{{"style":"{style}","strip":{{"opacity":1}}}}}}"#);
        let design = hale_center::model::Design::read(&show, world::LOOKS, "", "").unwrap();
        let world = World { design: Ok(design), ..World::ordinary() };
        let mut play = Play::new(world, Page::Look, (1000, 3600), 1.0, Lang::Tr, Mood::Night);
        assert!(play.stage.click("reset"));
        play.stage.advance(400.0);
        play.shows(words);
    }
}

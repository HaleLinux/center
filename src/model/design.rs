//! The look of the desktop, as `hale-design` tells it.

use super::{cut, list, one_line, shorten, title};
use hale_ui::{Desk, Mood, Style, Words, same, t};
use serde::Deserialize;
use serde_json::{Map, Value};

/// How many of the last changes are shown.
const CHANGES: usize = 6;
/// More designs than anybody looks through.
const DESIGNS: usize = 60;

/// Night, day, or by the time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hours {
    /// Always night.
    Night,
    /// Always day.
    Day,
    /// As the sun has it.
    Auto,
}

impl Hours {
    /// All of them, in the order they are shown.
    pub const ALL: [Hours; 3] = [Hours::Night, Hours::Day, Hours::Auto];

    /// Its name in a design.
    pub fn code(self) -> &'static str {
        match self {
            Hours::Night => "night",
            Hours::Day => "day",
            Hours::Auto => "auto",
        }
    }
}

/// Whose a design is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The person saved it.
    Own,
    /// One of the desktops of Hale.
    Theme,
    /// Other colours, also from Hale.
    Colors,
}

/// A design that can be taken.
#[derive(Clone, Debug, PartialEq)]
pub struct Ready {
    /// Names it.
    pub name: String,
    /// What people call it.
    pub title: Words,
    /// What it is like.
    pub about: Words,
    /// Whose it is.
    pub kind: Kind,
    /// It is the one in use.
    pub present: bool,
    /// What its picture is drawn from.
    pub desk: Desk,
    /// Whether that is its night or its day.
    pub mood: Mood,
}

/// A design that is not decided yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Trying {
    /// Names it.
    pub name: String,
    /// What people call it.
    pub title: Words,
    /// Names the one that comes back when the person does not want it.
    pub from: String,
    /// What people call that one.
    pub from_title: Words,
}

/// A change that can be taken back.
#[derive(Clone, Debug, PartialEq)]
pub struct Restyled {
    /// Names it.
    pub id: String,
    /// When it was, in milliseconds since 1970.
    pub time: i64,
    /// What changed.
    pub text: Words,
}

/// Everything about the look.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    /// What the person calls it, may be empty.
    pub name: String,
    /// The desktop it stands on. `None` when this system knows only one, and nothing can be tried.
    pub style: Option<Style>,
    /// What its picture is drawn from.
    pub desk: Desk,
    /// Whether it is night on this desktop.
    pub mood: Mood,
    /// Night, day, or by the time.
    pub hours: Option<Hours>,
    /// What the person has made their own; empty when everything is as Hale came.
    pub own: Vec<Words>,
    /// How it looks was changed, not only when it is night or what the keys do.
    pub made: bool,
    /// The designs that can be taken.
    pub ready: Vec<Ready>,
    /// The one that is being tried.
    pub trying: Option<Trying>,
    /// The desktops that came with an update and that the person has not been told of.
    pub news: Vec<Words>,
    /// The last changes, newest first.
    pub changes: Vec<Restyled>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Shown {
    choice: String,
    mood: String,
    design: Map<String, Value>,
    result: Value,
    style: Option<String>,
    trying: Option<Tried>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Called {
    name: String,
    title: Words,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Tried {
    name: String,
    title: Words,
    from: Called,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Listed {
    name: String,
    title: Words,
    about: Words,
    present: bool,
    mood: String,
    preview: Value,
    kind: String,
    source: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Entry {
    id: String,
    time: String,
    text: Words,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Lists {
    designs: Option<Vec<Value>>,
    history: Option<Vec<Value>>,
    themes: Option<Vec<Value>>,
}

/// What the picture is drawn from. What cannot be read is Hale's own.
fn desk(look: &Value) -> Desk {
    Desk::read(&look.to_string()).unwrap_or_else(|| Desk::of(Style::Line))
}

fn mood(name: &str) -> Mood {
    if name == "day" { Mood::Day } else { Mood::Night }
}

/// The parts of a design, in the words of a person who has this desktop in front of them.
fn part(name: &str, style: Style) -> Option<Words> {
    Some(match name {
        "colors" => t("Renkler", "Colours"),
        "wallpaper" => t("Duvar kağıdı", "Wallpaper"),
        "strip" => match style {
            Style::Line => t("Uygulamaların durduğu çizgi", "The strip with your apps"),
            Style::Tan => t("Soldaki sütun", "The column on the left"),
            Style::Ada => t("Üstteki çubuk ve alttaki sıra", "The bar at the top and the row at the bottom"),
            Style::Pano => t("Görev çubuğu", "The taskbar"),
        },
        "fonts" => t("Yazı tipi ve yazıların boyu", "Fonts and the size of text"),
        "windows" => t("Pencerelerin biçimi", "The shape of windows"),
        "terminal" => t("Komut penceresi", "The window for commands"),
        "icons" => t("Simgeler", "Icons"),
        "cursor" => t("İmleç", "The pointer"),
        "motion" => t("Hareketlerin hızı", "How fast things move"),
        "keys" => t("Kısayolların", "Your shortcuts"),
        "look" => t("Gece ve gündüz seçimin", "Your choice of night or day"),
        _ => return None,
    })
}

const PARTS: [&str; 11] =
    ["colors", "wallpaper", "strip", "fonts", "windows", "terminal", "icons", "cursor", "motion", "keys", "look"];

impl Design {
    /// Reads the answers to `show`, `list`, `history` and `news`.
    pub fn read(show: &str, designs: &str, history: &str, news: &str) -> Result<Self, super::Trouble> {
        let shown: Shown = super::read(show)?;
        let style = shown.style.as_deref().map(Style::from_name);
        // Without these the page still shows the look and the way back.
        let lists = |json: &str| {
            if json.is_empty() {
                return Lists::default();
            }
            super::read::<Lists>(json)
                .inspect_err(|e| eprintln!("hale-center: a list of the look: {e:?}"))
                .unwrap_or_default()
        };
        let mut name = shown.design.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
        one_line(&mut name, 60);
        let ready = list::<Listed>(lists(designs).designs).into_iter().filter(|l| is_plain(&l.name)).take(DESIGNS);
        let ready = ready.map(|mut l| {
            title(&mut l.title, 60);
            shorten(&mut l.about, 160);
            let kind = match (l.kind.as_str(), l.source.as_str()) {
                ("own", _) | ("", "own") => Kind::Own,
                ("theme", _) => Kind::Theme,
                _ => Kind::Colors,
            };
            Ready {
                kind,
                desk: desk(&l.preview),
                mood: mood(&l.mood),
                title: if l.title.is_empty() { same(l.name.clone()) } else { l.title },
                name: l.name,
                about: l.about,
                present: l.present,
            }
        });
        let changes = list::<Entry>(lists(history).history).into_iter().filter(|e| is_plain(&e.id)).take(CHANGES);
        let changes = changes.map(|mut e| {
            shorten(&mut e.text, 300);
            Restyled { time: crate::time::parse(&e.time).unwrap_or_default(), id: e.id, text: e.text }
        });
        let trying = shown.trying.filter(|t| is_plain(&t.name)).map(|mut t| {
            title(&mut t.title, 60);
            title(&mut t.from.title, 60);
            Trying { name: t.name, title: t.title, from: t.from.name, from_title: t.from.title }
        });
        let news = list::<Called>(lists(news).themes).into_iter().take(6).map(|mut n| {
            title(&mut n.title, 60);
            n.title
        });
        let has = |p: &&str| shown.design.contains_key(*p);
        let line = style.unwrap_or_default();
        Ok(Design {
            style,
            desk: desk(&shown.result),
            mood: mood(&shown.mood),
            made: PARTS.iter().any(|p| has(p) && !["look", "keys"].contains(p)),
            trying,
            news: news.collect(),
            hours: Hours::ALL.into_iter().find(|h| h.code() == shown.choice),
            own: PARTS.into_iter().filter(has).filter_map(|p| part(p, line)).collect(),
            ready: ready.collect(),
            changes: changes.collect(),
            name,
        })
    }

    /// Nothing was chosen: this is what Hale came with.
    pub fn is_default(&self) -> bool {
        self.own.is_empty()
    }

    /// How it looks was made by the person and is not kept under a name yet.
    pub fn is_unsaved(&self) -> bool {
        self.made && self.trying.is_none() && !self.ready.iter().any(|r| r.present)
    }

    /// Whether a saved design has this name, whatever its letters look like.
    pub fn is_taken(&self, name: &str) -> bool {
        let name = name.trim().to_lowercase();
        let called = |r: &Ready| {
            r.name.to_lowercase() == name
                || r.kind != Kind::Own && [&r.title.tr, &r.title.en].iter().any(|t| t.to_lowercase() == name)
        };
        self.ready.iter().any(called)
    }

    /// A name for the design in use that nothing else has: the one it was given, or `usual`, with a number if need be.
    pub fn free_name(&self, usual: &str) -> String {
        if is_name(&self.name) && !self.is_taken(&self.name) {
            return self.name.clone();
        }
        let numbered = (2..).map(|n| format!("{usual} {n}"));
        std::iter::once(usual.to_owned()).chain(numbered).find(|n| !self.is_taken(n)).unwrap_or_default()
    }
}

/// Whether a design can be saved under this name: the same rule as in `hale-design`.
pub fn is_name(name: &str) -> bool {
    is_plain(name) && name.chars().count() <= 60 && !name.ends_with(' ')
}

/// Whether a name can be handed to the program again: never something that it could take for an option.
fn is_plain(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_alphanumeric())
        && name.len() <= 200
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ' | '(' | ')'))
}

/// What came of a change.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Outcome {
    ok: bool,
    id: String,
    text: Words,
    errors: Vec<Value>,
}

/// Reads the answer to a change: what was done, and what takes it back.
pub fn restyled(json: &str) -> Result<(Words, String), super::Trouble> {
    let mut o: Outcome = super::read(json)?;
    if !o.ok {
        // These sentences are for the assistant, not for the person.
        let mut why = Value::from(o.errors).to_string();
        cut(&mut why, 2000);
        return Err(super::Trouble::Failed(why));
    }
    shorten(&mut o.text, 300);
    Ok((o.text, if is_plain(&o.id) { o.id } else { String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_is_missing_or_wrong_the_page_has_something_to_show() {
        let d = Design::read("{}", "nothing", r#"{"history":null}"#, "").unwrap();
        assert!(d.is_default() && d.ready.is_empty() && d.changes.is_empty() && d.hours.is_none());
        assert!(d.style.is_none() && d.trying.is_none() && d.news.is_empty() && !d.is_unsaved());
        assert_eq!(d.desk, Desk::of(Style::Line));
        assert!(Design::read("half {", "{}", "{}", "{}").is_err());
        let list = r##"{"designs":[{"name":"--help"},{"name":"../x"},{"name":""},5,
            {"name":"a b","mood":"day","preview":{"style":"tan","strip":{"height":9000}}}]}"##;
        let d = Design::read("{}", list, r#"{"history":[{"id":"-x"},{"id":"1-a","time":"?"}]}"#, "{}").unwrap();
        assert_eq!(d.ready.iter().map(|r| r.title.tr.as_ref()).collect::<Vec<_>>(), ["a b"]);
        assert_eq!((d.ready[0].desk.design().style(), d.ready[0].mood), (Style::Tan, Mood::Day));
        assert_eq!((d.changes.len(), d.changes[0].time), (1, 0));
    }

    #[test]
    fn whose_a_design_is() {
        let list = r#"{"designs":[{"name":"a","source":"own"},{"name":"b","source":"hale"},{"name":"c","kind":"own"},
            {"name":"tan","title":{"tr":"Tan","en":"Tan"},"kind":"theme","source":"hale"},{"name":"d","kind":"colors"}]}"#;
        let d = Design::read("{}", list, "{}", "{}").unwrap();
        use Kind::{Colors, Own, Theme};
        assert_eq!(d.ready.iter().map(|r| r.kind).collect::<Vec<_>>(), [Own, Colors, Own, Theme, Colors]);
    }

    #[test]
    fn what_is_being_tried_and_what_is_new() {
        let show = r#"{"style":"tan","design":{"style":"tan"},"trying":{"name":"tan","title":{"tr":"Tan","en":"Tan"},
            "from":{"name":"Kendi tasarımım","title":{"tr":"Kendi tasarımım","en":"Kendi tasarımım"}}}}"#;
        let news = r#"{"ok":true,"themes":[{"name":"ada","title":{"tr":"Ada","en":"Ada"}}]}"#;
        let d = Design::read(show, "{}", "{}", news).unwrap();
        let t = d.trying.unwrap();
        assert_eq!((t.name.as_str(), t.from.as_str()), ("tan", "Kendi tasarımım"));
        assert_eq!((d.style, d.news), (Some(Style::Tan), vec![same("Ada")]));
        assert!(Design::read(r#"{"trying":{"name":"--x"}}"#, "", "", "").unwrap().trying.is_none());
    }

    #[test]
    fn a_name_for_a_design_is_free_and_understood() {
        let list = r#"{"designs":[{"name":"Kendi tasarımım","kind":"own"},{"name":"Mavi","kind":"own"},
            {"name":"tan","title":{"tr":"Tan","en":"Tan"},"kind":"theme"}]}"#;
        let named =
            |n: &str| Design::read(&format!(r#"{{"design":{{"name":"{n}","colors":{{}}}}}}"#), list, "", "").unwrap();
        assert_eq!(named("Akşam").free_name("Kendi tasarımım"), "Akşam");
        for taken in ["", "mavi", "TAN", "-x"] {
            assert_eq!(named(taken).free_name("Kendi tasarımım"), "Kendi tasarımım 2", "{taken:?}");
        }
        assert!(named("").is_unsaved());
        for good in ["a", "Mavi gece (2)", "Şömine_1.a-b", &"ş".repeat(60)] {
            assert!(is_name(good), "{good:?}");
        }
        for bad in ["", " a", "a ", "-a", "(a", "a/b", "a\nb", &"a".repeat(61)] {
            assert!(!is_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn every_part_that_the_person_chose_is_named() {
        let d =
            Design::read(r#"{"choice":"auto","design":{"version":1,"name":"x","keys":{},"colors":{}}}"#, "", "", "");
        let d = d.unwrap();
        assert_eq!(d.own.iter().map(|w| w.en.as_ref()).collect::<Vec<_>>(), ["Colours", "Your shortcuts"]);
        assert_eq!((d.name.as_str(), d.hours), ("x", Some(Hours::Auto)));
        assert!(Design::read(r#"{"design":{"version":1,"name":"x"}}"#, "", "", "").unwrap().is_default());
        // The thing with the apps is called what it is on this desktop.
        let named = |style: &str| {
            let show = format!(r#"{{"style":"{style}","design":{{"style":"{style}","strip":{{}}}}}}"#);
            Design::read(&show, "", "", "").unwrap().own[0].en.to_string()
        };
        assert_eq!(
            [named("line"), named("tan"), named("pano")],
            ["The strip with your apps", "The column on the left", "The taskbar"]
        );
    }

    #[test]
    fn a_refusal_is_no_sentence_for_the_person() {
        let no = restyled(r#"{"ok":false,"errors":[{"field":"name","text":"there is no design"}]}"#);
        assert!(matches!(no, Err(crate::model::Trouble::Failed(why)) if why.contains("there is no design")));
        let (text, id) = restyled(r#"{"ok":true,"id":"2026-a","text":{"tr":"a","en":"b"}}"#).unwrap();
        assert_eq!((text, id.as_str()), (t("a", "b"), "2026-a"));
        assert_eq!(restyled(r#"{"ok":true,"id":"--x"}"#).unwrap().1, "");
    }
}

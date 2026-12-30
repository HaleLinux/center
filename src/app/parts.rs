//! What the pages are made of.

use super::{Center, Msg, Page};
use crate::pages;
use hale_ui::{
    Color, Corner, Hue, REACH, ROUNDED, Rail, Words, icon,
    prelude::*,
    tokens::{LINE_FOCUS, LINE_HAIRLINE},
};

/// Text beside a list never gets wider than this: longer lines are hard to read.
pub const READABLE: f32 = 640.0;
/// The content of a very large window is not wider than this.
pub const WIDEST: f32 = 1080.0;
/// The width of the names in a list of facts.
pub const NAMES: f32 = 148.0;

/// The width of the list at the left. The longest word of both languages fits in the font of Hale. A wider
/// one takes from the distance to the content, so that the content of every page begins at the same place.
pub const LIST: f32 = 116.0;
/// What always stays of that distance. The grounds of rows reach into it.
pub const AIR: f32 = 16.0;

/// A window near its smallest size.
pub fn is_narrow(env: &Env) -> bool {
    env.width < 900.0
}

/// The distance to the edge of the window, and that between the list and the content. Both grow with the
/// window, so that the content of a large one does not stick to its edge.
pub fn margins(env: &Env) -> (f32, f32) {
    ((env.width * 0.06).clamp(32.0, 120.0), (env.width * 0.05).clamp(32.0, 88.0))
}

/// The distance around the content in a window with surfaces.
pub fn padding(env: &Env) -> f32 {
    match (env.style, is_narrow(env)) {
        (Style::Tan, false) => 36.0,
        (_, false) => 28.0,
        (_, true) => 20.0,
    }
}

/// How much of the window is left for the content.
pub fn room(env: &Env) -> f32 {
    if env.style.has_surfaces() {
        // What Ada leaves free around the ground of the content.
        let around = if env.style == Style::Ada { 8.0 } else { 0.0 };
        return (env.width - Rail::<Msg>::usual_width(env) - 2.0 * padding(env) - around).min(WIDEST);
    }
    let (side, gap) = margins(env);
    env.width - 2.0 * side - LIST - gap
}

/// The one sentence a page begins with.
pub fn title(env: &Env, words: impl Into<Words>) -> Node<Msg> {
    heading(words).size(if is_narrow(env) { 26.0 } else { 32.0 }).max_width(760.0)
}

/// What there is to know about it.
pub fn lead(words: impl Into<Words>) -> Node<Msg> {
    text(words).ink(Ink::Text2).max_width(READABLE)
}

/// The title with the text under it.
pub fn opening(env: &Env, words: impl Into<Words>, more: impl Into<Words>) -> Node<Msg> {
    let more = more.into();
    let mut rows = vec![title(env, words)];
    if !more.is_empty() {
        rows.push(lead(more));
    }
    column(rows).gap(12.0).width(FILL)
}

/// How good or bad the answer of a page is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// Nothing has to be done.
    Good,
    /// Something can or should be done.
    Care,
    /// Something is wrong.
    Bad,
    /// Something is going on.
    Busy(RingState),
    /// The page only says what it is about.
    About(Icon, Hue),
}

impl Mark {
    fn node(self) -> Node<Msg> {
        let round = |icon_: Icon, ink: Ink| {
            hale_ui::part(move |look| {
                let ground = Ink::Raw(ink.of(look.env.palette()).fade(0.18));
                let sign = icon(icon_, 28.0, 2.0, ink).at(Align::Center, Align::Center);
                stack([sign]).width(56.0).height(56.0).radius(28.0).back(ground)
            })
        };
        match self {
            Mark::Good => round(Icon::Check, Ink::Green),
            Mark::Care => round(Icon::Bell, Ink::Orange),
            Mark::Bad => round(Icon::Close, Ink::Red),
            Mark::Busy(state) => ring(state).size(52.0).stroke(4.0).node().pad(2.0),
            Mark::About(icon, hue) => sign(icon, hue),
        }
    }

    fn tone(self) -> Option<Ink> {
        match self {
            Mark::Good => Some(Ink::Green),
            Mark::Care => Some(Ink::Orange),
            Mark::Bad => Some(Ink::Red),
            _ => None,
        }
    }
}

/// The answer a page begins with. Where there are surfaces it is a card that carries the buttons of the page as well;
/// on the line they stand at the foot of the window.
pub fn answer(app: &Center, env: &Env, mark: Mark, words: Words, more: Words, extra: Option<Node<Msg>>) -> Node<Msg> {
    if !env.style.has_surfaces() {
        return column([Some(opening(env, words, more)), extra].into_iter().flatten()).gap(4.0).width(FILL);
    }
    let buttons = pages::actions(app, env);
    let wide = room(env) >= 620.0;
    let alone = more.is_empty() && extra.is_none() && buttons.is_empty();
    let mut all = vec![heading(words).size(22.0).width(FILL)];
    if !more.is_empty() {
        all.push(text(more).ink(Ink::Text2).max_width(READABLE));
    }
    all.extend(extra);
    let mut below = Vec::new();
    let mut line = vec![mark.node()];
    if !buttons.is_empty() {
        let buttons = row(buttons).gap(10.0);
        // Two buttons beside the words leave too little for them.
        if wide { below.push(buttons.pad_each(0.0, 8.0, 0.0, 0.0)) } else { below.push(buttons) }
    }
    if wide {
        all.append(&mut below);
    }
    line.push(column(all).gap(6.0).width(FILL));
    let line = row(line).gap(20.0).items(if wide && !alone { Align::Start } else { Align::Center }).width(FILL);
    let body = card([line].into_iter().chain(below)).gap(14.0).pad(if wide { 24.0 } else { 18.0 }, 22.0);
    match mark.tone() {
        Some(ink) => body.tone(ink).into(),
        None => body.into(),
    }
}

/// A name and what belongs to it.
pub fn fact(name: impl Into<Words>, value: impl Into<Words>) -> Node<Msg> {
    fact_with(name, vec![text(value).width(FILL)])
}

/// A name, and more than words beside it.
pub fn fact_with(name: impl Into<Words>, value: Vec<Node<Msg>>) -> Node<Msg> {
    let name = text(name).size(15.0).ink(Ink::Text3).width(NAMES);
    let mut all = vec![name];
    all.extend(value);
    row(all).gap(20.0).items(Align::Baseline).width(FILL)
}

/// Facts one below the other.
pub fn facts(rows: Vec<Node<Msg>>) -> Node<Msg> {
    facts_apart(rows, 14.0)
}

/// Facts with so much between them where they have no common ground.
pub fn facts_apart(rows: Vec<Node<Msg>>, gap: f32) -> Node<Msg> {
    hale_ui::part(move |look| {
        if look.env.style.has_surfaces() {
            return hale_ui::group(rows.into_iter().map(|r| r.pad_xy(REACH, 11.0)));
        }
        column(rows).gap(gap).width(FILL)
    })
    .width(FILL)
}

/// A part of a page with a name.
pub fn section(name: impl Into<Words>, body: Node<Msg>) -> Node<Msg> {
    column([group(name), body]).gap(14.0).width(FILL)
}

/// Something on a ground of its own, where the style has such grounds.
pub fn on_card(body: Node<Msg>) -> Node<Msg> {
    hale_ui::part(move |look| if look.env.style.has_surfaces() { card([body]).into() } else { body }).width(FILL)
}

/// A small quiet title above a group.
pub fn group(words: impl Into<Words>) -> Node<Msg> {
    let words = words.into();
    hale_ui::part(move |look| {
        if look.env.style.has_surfaces() {
            return text(words).size(18.0).strong().node();
        }
        text(words).size(14.0).medium().ink(Ink::Text2).node()
    })
}

/// What did not go as asked, if this is the page where it was asked for.
pub fn news(app: &Center) -> Option<Node<Msg>> {
    let n = app.news.as_ref().filter(|n| n.page == app.page)?;
    let mut all = vec![note(n.tone, &n.title, &n.detail)];
    if n.locked {
        let way = link(t("Memo’nun yetkisine bak", "See what Memo may do"), Msg::Go(Page::Memo)).framed().id("unlock");
        all.push(behind(way.node()));
    }
    Some(column(all).gap(8.0).width(FILL).max_width(READABLE))
}

/// Something in line with the words of a note above it, behind its bar.
pub fn behind(node: Node<Msg>) -> Node<Msg> {
    hale_ui::part(move |look| {
        let bar = if look.env.style.has_surfaces() { 0.0 } else { LINE_FOCUS + 14.0 };
        node.pad_each(bar, 0.0, 0.0, 0.0)
    })
}

/// A row to choose: its words, and the ground of its style around them. `more` rows follow.
pub fn choosable(look: &hale_ui::Look<'_>, words: Node<Msg>, chosen: bool, more: bool) -> Node<Msg> {
    let env = look.env;
    let clear = Ink::Raw(Color::CLEAR);
    let words = words.width(FILL).pad_xy(REACH, 12.0);
    if env.style.has_surfaces() {
        let back = match (chosen, look.hovered) {
            (true, _) => env.tint(),
            (_, true) => env.faint(),
            _ => clear,
        };
        let edge = if look.focused { Ink::Accent } else { clear };
        let ground = space().fill().back(back).edge(edge, [2.0; 4]).radius(env.corner(Corner::Row));
        let mark = icon(Icon::Check, 20.0, 2.0, Ink::Accent).align(Align::Center);
        let words = if chosen { row([words, mark]).width(FILL).pad_each(0.0, 0.0, REACH, 0.0) } else { words };
        return stack([ground, words]).width(FILL);
    }
    let back = match (look.focused || chosen, look.hovered) {
        (true, _) => Ink::Selection,
        (_, true) => Ink::Hairline,
        _ => clear,
    };
    let mut layers = vec![space().fill().back(back).radius(ROUNDED), words];
    if more {
        let line = space().width(FILL).height(LINE_HAIRLINE).back(Ink::Hairline);
        layers.push(stack([line]).width(FILL).pad_xy(REACH, 0.0).at(Align::Start, Align::End));
    }
    stack(layers).width(FILL)
}

/// Such rows one below the other. On the line their words are in line with everything else and their grounds reach out.
pub fn choosables(rows: impl IntoIterator<Item = Node<Msg>>) -> Node<Msg> {
    let rows: Vec<Node<Msg>> = rows.into_iter().collect();
    hale_ui::part(move |look| {
        if look.env.style.has_surfaces() {
            return card([column(rows).gap(2.0).width(FILL)]).pad(6.0, 6.0).into();
        }
        column(rows).width(FILL).pad_each(-REACH, 0.0, -REACH, 0.0).max_width(READABLE)
    })
    .width(FILL)
}

/// The parts of a page, one below the other, with the distances of its style.
pub fn page(parts: impl IntoIterator<Item = Option<Node<Msg>>>) -> Node<Msg> {
    let parts: Vec<Node<Msg>> = parts.into_iter().flatten().collect();
    hale_ui::part(move |look| column(parts).gap(if look.env.style.has_surfaces() { 24.0 } else { 32.0 }).width(FILL))
        .width(FILL)
}

/// On or off, as a word.
pub fn on_off(on: bool) -> Words {
    if on { t("Açık", "On") } else { t("Kapalı", "Off") }
}

/// A word for something nobody could tell.
pub fn unknown() -> Words {
    t("Bilinmiyor", "Unknown")
}

/// A number with its thousands apart: `12.480` in Turkish, `12,480` in English.
pub fn number(n: usize) -> Words {
    let digits = n.to_string();
    let apart = |sign: char| {
        let mut all = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                all.push(sign);
            }
            all.push(c);
        }
        all
    };
    t(apart('.'), apart(','))
}

/// Joins two texts with a comma.
pub fn both(a: Words, b: Words) -> Words {
    if b.is_empty() {
        return a;
    }
    if a.is_empty() {
        return b;
    }
    t(format!("{}, {}", a.tr, b.tr), format!("{}, {}", a.en, b.en))
}

/// A title as a sentence of its own.
pub fn sentence(title: &Words) -> Words {
    let end = |s: &str| if s.ends_with(['.', '?', '…']) || s.is_empty() { s.to_owned() } else { format!("{s}.") };
    t(end(title.tr.trim_end()), end(title.en.trim_end()))
}

/// Puts a word of either language into a sentence: `with("{} hazır.", "{} is ready.", name)`.
pub fn with(tr: &str, en: &str, words: &Words) -> Words {
    t(tr.replace("{}", words.get(Lang::Tr)), en.replace("{}", words.get(Lang::En)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_sentences_follow_each_language() {
        assert_eq!(number(12_480), t("12.480", "12,480"));
        assert_eq!((number(7), number(1_000_000)), (same("7"), t("1.000.000", "1,000,000")));
        assert_eq!(both(same("a"), Words::default()), same("a"));
        assert_eq!(with("{} hazır.", "{} is ready.", &t("Yeni", "New")), t("Yeni hazır.", "New is ready."));
        assert_eq!(sentence(&t("İndiriliyor", "Downloading… ")), t("İndiriliyor.", "Downloading…"));
    }
}

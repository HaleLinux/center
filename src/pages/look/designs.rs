//! The designs to choose from, each drawn as the desktop it makes.

use super::{is_busy, restyle, small};
use crate::{
    app::{Center, Msg, parts},
    design::Restyle,
    model::{Design, Ready, Whose},
    pages::look::Asking,
};
use hale_ui::{Corner, Desk, Mood, Words, desktop, prelude::*, pressable, tokens::LINE_FOCUS, tokens::LINE_REST};

/// The distance between pictures.
const GAP: f32 = 24.0;
/// How far the frame around a picture stands away from it.
const FRAME: f32 = 4.0;

/// So many of the things that somebody changed are named, the others are counted.
const NAMED: usize = 3;

/// So many pictures side by side, and how wide each of them is.
fn across(room: f32, least: f32, most: usize) -> (usize, f32) {
    let many = (((room + GAP) / (least + GAP)).floor() as usize).clamp(1, most);
    (many, ((room + GAP) / many as f32 - GAP).floor().min(560.0))
}

fn grid(tiles: Vec<Node<Msg>>, across: usize) -> Node<Msg> {
    let mut rows: Vec<Vec<Node<Msg>>> = Vec::new();
    for tile in tiles {
        match rows.last_mut() {
            Some(row) if row.len() < across => row.push(tile),
            _ => rows.push(vec![tile]),
        }
    }
    column(rows.into_iter().map(|r| row(r).gap(GAP).items(Align::Start))).gap(GAP)
}

/// What the person saved, above it the present design while it has no name.
pub(super) fn own(app: &Center, d: &Design, env: &Env) -> Option<Node<Msg>> {
    let saved: Vec<&Ready> = d.ready.iter().filter(|r| r.kind == Whose::Own).collect();
    let can_save = d.style.is_some();
    if saved.is_empty() && !can_save && !d.made {
        return None;
    }
    let (many, width) = across(parts::room(env), 250.0, 3);
    let mut tiles: Vec<Node<Msg>> = Vec::new();
    if d.is_unsaved() {
        tiles.push(unsaved(app, d, env, width));
    }
    tiles.extend(saved.iter().map(|r| {
        let free = !is_busy(app);
        let press = |words: Words, what: &str, asking: Asking| {
            link(words, Msg::Asking(Some(asking))).id(&*format!("{what} {}", r.name)).size(14.0).enabled(free).node()
        };
        let old = r.name.clone();
        let change = can_save.then(|| {
            row([
                press(t("Adını değiştir", "Rename"), "rename", Asking::Rename(old.clone(), old)),
                press(t("Sil", "Delete"), "forget", Asking::Forget(r.name.clone())),
            ])
            .gap(18.0)
        });
        column([Some(tile(app, d, r, width)), change].into_iter().flatten()).gap(2.0).width(width)
    }));
    let body = if tiles.is_empty() {
        let words = t(
            "Kaydettiğin tasarımlar burada durur. Memo’ya nasıl bir masaüstü istediğini anlatabilir, beğendiğin birinin resmini de gösterebilirsin.",
            "Designs that you save are kept here. You can tell Memo what desktop you would like, or show it a picture of one.",
        );
        parts::on_card(text(words).size(15.0).ink(Ink::Text2).max_width(parts::READABLE))
    } else {
        grid(tiles, many)
    };
    Some(parts::section(t("Senin tasarımların", "Your designs"), body))
}

/// The present design, which nobody has saved.
fn unsaved(app: &Center, d: &Design, env: &Env, width: f32) -> Node<Msg> {
    let name = if d.name.is_empty() { t("Şu anki tasarımın", "Your present design") } else { same(d.name.clone()) };
    let usual = t("Kendi tasarımım", "My own design");
    let ask = Msg::Asking(Some(Asking::Save(d.free_name(&env.say(&usual)))));
    let mut all = vec![
        text(name).size(16.0).strong().lines(1).node(),
        text(changed(d)).size(14.0).ink(Ink::Text2).lines(3).node(),
    ];
    if d.style.is_some() {
        let save = link(t("Bu tasarımı kaydet", "Save this design"), ask).framed().id("save").size(15.0);
        all.push(save.enabled(!is_busy(app)).node().pad_each(0.0, 6.0, 0.0, 0.0));
    }
    let picture = framed(&d.desk, d.mood, width, true, false);
    column([picture, column(all).gap(2.0).width(width)]).gap(8.0).width(width)
}

/// What the person chose in it.
fn changed(d: &Design) -> Words {
    let mut all = d.own.iter().cloned().map(small);
    let first = all.by_ref().take(NAMED).reduce(parts::both).unwrap_or_default();
    let all = match all.count() {
        0 => first,
        n => t(format!("{} ve {n} şey daha", first.tr), format!("{} and {n} more", first.en)),
    };
    parts::with("Senin seçtiklerin: {}.", "What you chose: {}.", &all)
}

/// The desktops of Hale, large.
pub(super) fn themes(app: &Center, d: &Design, env: &Env) -> Option<Node<Msg>> {
    let all: Vec<&Ready> = d.ready.iter().filter(|r| r.kind == Whose::Theme).collect();
    let (many, width) = across(parts::room(env), 290.0, 2);
    let tiles: Vec<Node<Msg>> = all.iter().map(|r| tile(app, d, r, width)).collect();
    (!tiles.is_empty()).then(|| parts::section(t("Hale’nin temaları", "The themes of Hale"), grid(tiles, many)))
}

/// Other colours, small.
pub(super) fn colors(app: &Center, d: &Design, env: &Env) -> Option<Node<Msg>> {
    let all: Vec<&Ready> = d.ready.iter().filter(|r| r.kind == Whose::Colors).collect();
    let (many, width) = across(parts::room(env), 190.0, 4);
    let tiles: Vec<Node<Msg>> = all.iter().map(|r| tile(app, d, r, width)).collect();
    // An older system has only these, and they are whole looks there.
    let name =
        if d.style.is_some() { t("Renk seç", "Choose colours") } else { t("Hazır görünümler", "Ready looks") };
    // Taking one leaves Tan, Ada and Pano, and nobody should be surprised by that.
    let from = d.style.filter(|s| s.has_surfaces()).map(|_| {
        text(t("Bunlar Ufuk masaüstünün renkleri.", "These are colours of the Horizon desktop."))
            .size(14.0)
            .ink(Ink::Text2)
            .node()
    });
    let body = column([from, Some(grid(tiles, many))].into_iter().flatten()).gap(12.0).width(FILL);
    (!all.is_empty()).then(|| parts::section(name, body))
}

/// One design. A tap shows it on the desktop at once.
fn tile(app: &Center, d: &Design, r: &Ready, width: f32) -> Node<Msg> {
    let tried = d.trying.as_ref().is_some_and(|t| t.name == r.name);
    let change = match &d.trying {
        Some(t) if t.from == r.name => Restyle::Back,
        _ if d.style.is_some() => Restyle::Try(r.name.clone()),
        _ => Restyle::Load(r.name.clone()),
    };
    let on = (!r.present && !tried && !is_busy(app)).then(|| restyle(change));
    let r = r.clone();
    pressable(&*format!("design {}", r.name), on, move |look| {
        let here = r.present || tried;
        let title = text(&r.title).size(16.0).lines(1);
        let title = if here { title.strong() } else { title.medium() };
        let mut words = vec![title.node()];
        if here {
            let state = if tried { t("Deniyorsun", "You are trying it") } else { t("Kullanılıyor", "In use") };
            words.push(text(state).size(14.0).ink(Ink::AccentText).node());
        } else if !r.about.is_empty() {
            words.push(text(&r.about).size(14.0).ink(Ink::Text2).lines(3).node());
        }
        let picture = framed(&r.desk, r.mood, width, here, look.focused || look.hovered);
        column([picture, column(words).gap(2.0).width(width)]).gap(8.0).width(width)
    })
}

/// The picture of a desktop with a frame around it that tells whether it is the one in use.
fn framed(desk: &Desk, mood: Mood, width: f32, here: bool, near: bool) -> Node<Msg> {
    let picture = desktop(desk, mood, width - 2.0 * FRAME);
    hale_ui::part(move |look| {
        let round = look.env.corner(Corner::Row).clamp(4.0, 12.0);
        let (ink, line) = match (near, here) {
            (true, _) => (Ink::Accent, LINE_FOCUS),
            (_, true) => (Ink::Accent, LINE_REST),
            _ => (Ink::Hairline, 1.0),
        };
        let picture = stack([picture]).radius(round).clip();
        stack([picture.pad(FRAME)]).width(width).edge(ink, [line; 4]).radius(round + FRAME)
    })
}

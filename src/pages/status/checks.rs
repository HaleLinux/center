//! The five things that make a computer a safe place, each with one word on how it is. A tap leads to where more can
//! be done about it.

use super::{assistant, free};
use crate::{
    app::{Center, Msg, Page, parts},
    facts::Backup,
    model::Known,
    pages::updates::{Situation, Way, situation},
    time,
    work::{Deed, Tool},
};
use hale_ui::{Color, Corner, Hue, REACH, Words, group, icon, prelude::*, pressable, sign};

/// How one thing is.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Good,
    Care,
    /// Nobody can tell, or it does not matter.
    Open,
}

struct Check {
    id: &'static str,
    icon: Icon,
    hue: Hue,
    name: Words,
    words: Words,
    state: State,
    /// Where it leads.
    on: Option<Msg>,
}

/// When the last backup was made.
pub(super) fn last(backup: Backup, app: &Center) -> Words {
    match backup {
        Backup::Never => t("Henüz yok", "None yet"),
        Backup::At(at) => time::when(at, app.now()),
    }
}

/// The version of the system, in a few words.
fn system(app: &Center) -> (Words, State) {
    match situation(app) {
        Situation::Fine if app.looked.is_some() => (t("Güncel", "Up to date"), State::Good),
        Situation::Fine => (t("Bilinen yeni sürüm yok", "No new version is known"), State::Good),
        Situation::Available(name) => (t(format!("Yeni sürüm: {}", name.tr), format!("New: {}", name.en)), State::Care),
        Situation::Ready(_) | Situation::FromMenu(_) => {
            (t("Yeniden başlayınca yenilenir", "New with the next restart"), State::Care)
        }
        Situation::GoesBack(_) => (t("Önceki sürüme dönülecek", "Going back to the previous version"), State::Care),
        Situation::Failed(_) => (t("Son güncelleme olmadı", "The last update did not work"), State::Care),
        Situation::Waiting(Way::Up | Way::Back | Way::Stay) => (state_word(RingState::Waiting), State::Care),
        Situation::Looking => (t("Yeni sürüm aranıyor", "Looking for a new version"), State::Open),
        Situation::Busy(_) | Situation::Returning | Situation::Staying => (t("Sürüyor", "In progress"), State::Open),
        Situation::Asking => (Words::default(), State::Open),
        Situation::Unknown(_) => (parts::unknown(), State::Open),
    }
}

fn all(app: &Center) -> Vec<Check> {
    let facts = app.facts.as_ref();
    let (words, state) = system(app);
    let mut all = vec![Check {
        id: "check system",
        icon: Icon::Download,
        hue: Hue::Blue,
        name: t("Sistem", "System"),
        words,
        state,
        on: Some(Msg::Go(Page::Updates)),
    }];
    let (words, state) = match app.firewall {
        Known::Yes(true) => (t("Güvenlik duvarı açık", "The firewall is on"), State::Good),
        Known::Yes(false) => (t("Güvenlik duvarı kapalı", "The firewall is off"), State::Care),
        Known::Asked if !app.late => (Words::default(), State::Open),
        _ => (parts::unknown(), State::Open),
    };
    all.push(Check {
        id: "check protection",
        icon: Icon::Shield,
        hue: Hue::Green,
        name: t("Koruma", "Protection"),
        words,
        state,
        on: None,
    });
    let disk = facts.and_then(|f| f.disk);
    all.push(Check {
        id: "check storage",
        icon: Icon::Folder,
        hue: Hue::Yellow,
        name: t("Depolama", "Storage"),
        words: disk.map(free).unwrap_or_default(),
        state: disk.map_or(State::Open, |s| if s.is_scarce() { State::Care } else { State::Good }),
        on: facts.filter(|f| f.can_clean).map(|_| Msg::Do(Deed::Open(Tool::Space))),
    });
    if let Some(backup) = facts.and_then(|f| f.backup) {
        all.push(Check {
            id: "check backup",
            icon: Icon::History,
            hue: Hue::Purple,
            name: t("Yedek", "Backup"),
            words: last(backup, app),
            state: match backup {
                Backup::Never => State::Open,
                at if at.is_old(app.now()) => State::Care,
                Backup::At(_) => State::Good,
            },
            on: Some(Msg::Do(Deed::Open(Tool::Backup))),
        });
    }
    let there = app.assistant.get().is_some_and(|a| a.configured);
    all.push(Check {
        id: "check memo",
        icon: Icon::Hale,
        hue: Hue::Hale,
        name: same("Memo"),
        words: assistant(&app.assistant),
        state: if there { State::Good } else { State::Open },
        on: Some(Msg::Go(Page::Memo)),
    });
    all
}

/// All of them, one below the other.
pub(super) fn draw(app: &Center) -> Node<Msg> {
    group(all(app).into_iter().map(line))
}

fn line(c: Check) -> Node<Msg> {
    let leads = c.on.is_some();
    pressable(c.id, c.on, move |look| {
        let env = look.env;
        let words =
            column([text(c.name).medium().lines(1).node(), text(c.words).size(14.0).ink(Ink::Text2).lines(2).node()]);
        let mark = match c.state {
            State::Good => icon(Icon::Check, 20.0, 2.0, Ink::Green),
            State::Care => icon(Icon::Bell, 20.0, 1.8, Ink::Orange),
            State::Open => space().width(20.0),
        };
        let on = if leads { icon(Icon::Right, 16.0, 1.8, Ink::Text3) } else { space().width(16.0) };
        let line = row([sign(c.icon, c.hue), words.gap(1.0).width(FILL), mark, on]).gap(14.0).items(Align::Center);
        let clear = Ink::Raw(Color::CLEAR);
        let back = if leads && look.hovered { env.faint() } else { clear };
        let edge = if look.focused { Ink::Accent } else { clear };
        stack([line.width(FILL).pad_xy(REACH, 10.0)])
            .width(FILL)
            .back(back)
            .edge(edge, [2.0; 4])
            .radius(env.corner(Corner::Row))
    })
    .width(FILL)
}

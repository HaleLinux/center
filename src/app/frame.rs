//! What every page has: the places at the left, what is being tried above it, and on the line a foot with what is going
//! on and the buttons.

use super::{Center, Msg, Page, Step, parts};
use crate::pages::{self, look};
use hale_ui::{Face, Words, icon, prelude::*, pressable, tokens::LINE_FOCUS, tokens::LINE_REST};

/// The whole window.
pub(super) fn window(app: &Center, env: &Env) -> Node<Msg> {
    let page = if env.style.has_surfaces() { on_surfaces(app, env) } else { on_line(app, env) };
    match look::question(app, env) {
        Some(question) => stack([page, question]).fill(),
        None => page,
    }
}

/// As the desktops with surfaces have it: the places at the left on the ground of their rail, the page beside them.
fn on_surfaces(app: &Center, env: &Env) -> Node<Msg> {
    let places = Page::ALL.map(|p| {
        let (icon, hue) = p.sign();
        entry(&*p.id(), icon, hue, p.title(), Msg::Go(p)).chosen(app.page == p).marked(pages::is_marked(app, p))
    });
    let mut places = rail(places);
    // In a low window the places need all the room.
    if let Some(now) = going_on(app).filter(|_| env.height >= 460.0) {
        places = places.foot(now);
    }
    let pad = parts::padding(env);
    let content = column([title(app.page, env), pages::draw(app, env)]).gap(18.0).width(FILL).max_width(parts::WIDEST);
    let content = stack([content]).width(FILL).pad_each(pad, pad - 4.0, pad, pad);
    let bar = look::trial(app, env).map(|b| b.width(FILL).pad_each(pad, 16.0, pad, 4.0));
    board(places, column(bar.into_iter().chain([scroll("page", content)])).fill())
}

/// The name of the page. Pano also says where it is.
fn title(page: Page, env: &Env) -> Node<Msg> {
    let size = if env.style == Style::Tan { 32.0 } else { 26.0 };
    let name = heading(page.title()).size(size).lines(1).node();
    if env.style != Style::Pano {
        return name;
    }
    let above = heading(t("Hale Merkezi", "Hale Center")).size(size).ink(Ink::Text3).lines(1).node();
    row([above, icon(Icon::Right, 18.0, 2.0, Ink::Text3), name]).gap(10.0)
}

/// What is going on, small, below the places.
fn going_on(app: &Center) -> Option<Node<Msg>> {
    let (state, word, detail) = activity(app);
    if state == RingState::Idle {
        return None;
    }
    let word = if word.is_empty() { state_word(state) } else { word };
    let mut words = vec![text(word).size(14.0).medium().lines(2).node()];
    if !detail.is_empty() {
        words.push(text(detail).size(13.0).ink(Ink::Text2).lines(2).node());
    }
    let ring = ring(state).size(24.0).stroke(2.5).node();
    Some(row([ring, column(words).gap(1.0).width(FILL)]).gap(12.0).items(Align::Center).width(FILL).pad_xy(12.0, 6.0))
}

/// As it is on the line: words at the left, and the buttons at the foot.
fn on_line(app: &Center, env: &Env) -> Node<Msg> {
    let (side, gap) = parts::margins(env);
    // Above the content, between it and the foot, and below the foot. A quarter of a small screen is lower than
    // the smallest window, and the list has to fit there as well.
    let (top, between, under) = match env.height {
        h if h < 400.0 => (12.0, 10.0, 12.0),
        h if h < 640.0 => (28.0, 16.0, 24.0),
        _ => (44.0, 20.0, 32.0),
    };
    // The first word stands on the same line as the title of the page.
    let first = top + if parts::is_narrow(env) { 1.0 } else { 7.0 };
    let content = pages::draw(app, env).pad_each(parts::AIR, top, side, 28.0);
    let list = column(Page::ALL.map(|p| word(app, p))).gap(if env.height < 400.0 { 0.0 } else { 4.0 });
    let list = list.width(side + parts::LIST + gap - parts::AIR);
    let upper = row([list.pad_each(side, first, 0.0, 0.0).align(Align::Start), scroll("page", content)]).fill();
    let bar = look::trial(app, env).map(|b| b.width(FILL).pad_each(side, 16.0, side, 0.0));
    let lower = foot(app, env).map(|f| f.width(FILL).pad_each(side, between, side, under));
    column(bar.into_iter().chain([upper]).chain(lower)).fill().back(Ink::Panel)
}

/// A page in the list. The open one stands on its line, the one with the focus on a heavier one.
fn word(app: &Center, page: Page) -> Node<Msg> {
    let open = app.page == page;
    pressable(&*page.id(), Some(Msg::Go(page)), move |look| {
        let ink = if open || look.hovered || look.focused { Ink::Text } else { Ink::Text2 };
        let words = text(page.title()).lines(1).ink(ink);
        let words = if open { words.strong() } else { words.medium() };
        let (weight, line) = match (look.focused, open) {
            (true, _) => (LINE_FOCUS, Ink::Accent),
            (false, true) => (LINE_REST, Ink::Accent),
            _ => (0.0, Ink::Accent),
        };
        stack([
            words.pad_each(0.0, 6.0, 0.0, 8.0),
            space().width(FILL).height(weight).back(line).at(Align::Start, Align::End),
        ])
    })
}

/// At the bottom: what is going on at the left, the buttons of the page at the right. Nothing when there is
/// neither.
fn foot(app: &Center, env: &Env) -> Option<Node<Msg>> {
    let (state, word, detail) = activity(app);
    let right = pages::actions(app, env);
    let mut left = Vec::new();
    if state != RingState::Idle {
        let word = if word.is_empty() { state_word(state) } else { word };
        let mut words = text(word).medium();
        if !detail.is_empty() {
            words = words.span("  ", None, None).span(detail, Some(Face::Text), Some(Ink::Text2));
        }
        left.push(ring(state).size(26.0).stroke(2.5).into());
        left.push(words.lines(1).into());
    } else if right.is_empty() {
        return None;
    }
    let left = row(left).gap(12.0).items(Align::Center).width(FILL);
    let right = row(right).gap(12.0).items(Align::Center);
    Some(stack([row([left, right]).gap(20.0).items(Align::Center).width(FILL)]))
}

/// What is going on, the most important first.
fn activity(app: &Center) -> (RingState, Words, Words) {
    let quiet = Words::default;
    let waiting = app.pending.get().and_then(|p| p.first());
    if let Some(job) = app.going_on().next() {
        return match (job.step, waiting) {
            (Step::Waiting, Some(p)) => (RingState::Waiting, quiet(), p.title.clone()),
            (Step::Waiting, None) => (RingState::Waiting, quiet(), job.deed.doing()),
            _ => (RingState::Working, quiet(), title_of(app, &job.event).unwrap_or_else(|| job.deed.doing())),
        };
    }
    if let Some(p) = waiting {
        return (RingState::Waiting, quiet(), p.title.clone());
    }
    if let Some(e) = app.image_work() {
        return (RingState::Working, quiet(), e.title.clone());
    }
    if app.news.as_ref().is_some_and(|n| n.page == app.page && n.tone == Tone::Bad) {
        return (RingState::Failed, quiet(), quiet());
    }
    if app.no_system().is_some() || app.late {
        return (RingState::Failed, t("Sistem yanıt vermiyor", "The system is not answering"), quiet());
    }
    if let Some(own) = pages::activity(app) {
        return own;
    }
    (RingState::Idle, quiet(), quiet())
}

fn title_of(app: &Center, event: &str) -> Option<Words> {
    let events = app.events.get()?;
    events.iter().find(|e| !event.is_empty() && e.id == event).map(|e| e.title.clone())
}

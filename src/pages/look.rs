//! Temalar: how the desktop looks, the designs to choose from, and the way back to the one Hale came with.

mod designs;
mod trial;

pub use trial::{Asking, question, trial};

use crate::{
    app::{Center, Msg, parts},
    design::Restyle,
    model::{Design, Hours, Known, Restyled, Trouble},
    time,
    work::Deed,
};
use hale_ui::{Words, prelude::*, segmented};

/// How far the person is on the way back to the default. It takes two confirmations of different kinds: reading what
/// is lost and pressing, then holding a button at another place. No number of quick clicks gets there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sure {
    /// Nobody has asked for it.
    #[default]
    No,
    /// The page says what is lost.
    Told,
    /// The person has read it. The last button is there.
    Read,
}

/// How long the last button has to be held, in milliseconds.
pub const HOLD: f32 = 1200.0;
fn restyle(change: Restyle) -> Msg {
    Msg::Do(Deed::Restyle(change))
}

fn is_busy(app: &Center) -> bool {
    app.jobs.iter().any(|j| matches!(j.deed, Deed::Restyle(_)))
}

/// Draws the page.
pub fn draw(app: &Center, env: &Env) -> Node<Msg> {
    // Where there are surfaces the name of the page stands above it already.
    let named = !env.style.has_surfaces();
    let title = t("Temalar", "Themes");
    let d = match &app.look.design {
        Known::Yes(d) => d,
        Known::Asked => return parts::page([named.then(|| parts::title(env, title)), parts::news(app)]),
        Known::No(why) => {
            let why = match why {
                Trouble::Missing => t(
                    "Sistemin bu sürümünde görünümü değiştiren parça yok.",
                    "This version of the system cannot change the look.",
                ),
                other => other.words(),
            };
            let title = t("Görünüm şu an gösterilemiyor.", "The look cannot be shown right now.");
            return parts::page([Some(parts::answer(app, env, parts::Mark::Care, title, why, None)), parts::news(app)]);
        }
    };
    let more = if d.style.is_some() {
        t(
            "Birine dokun, masaüstün hemen değişsin. Beğenirsen kalır, beğenmezsen tek tuşla geri dönersin.",
            "Tap one and your desktop changes at once. Keep it if you like it, or go back with one button.",
        )
    } else {
        t(
            "Buradan bir görünüm seç ya da Memo’ya nasıl olsun istediğini anlat. Beğendiğin bir masaüstünün resmini de gösterebilirsin.",
            "Choose a look here, or tell Memo how you would like it. You can also show a picture of a desktop you like.",
        )
    };
    let busy = is_busy(app);
    let head = if named { parts::opening(env, title, more) } else { parts::lead(more) };
    parts::page([
        trial::news(app, d),
        Some(head),
        parts::news(app),
        done(app),
        Some(hours(d, busy)),
        designs::own(app, d, env),
        designs::themes(app, d, env),
        designs::colors(app, d, env),
        (!d.changes.is_empty()).then(|| changes(app, d, busy)),
        Some(way_back(app, d, busy, env)),
    ])
}

/// What was just done, and at once the way to take it back.
fn done(app: &Center) -> Option<Node<Msg>> {
    let (words, id) = app.look.done.as_ref()?;
    let mut all = vec![note(Tone::Good, words, Words::default())];
    if !id.is_empty() {
        let back = link(t("Geri al", "Take it back"), restyle(Restyle::Undo(id.clone()))).framed().id("take back");
        all.push(parts::behind(back.enabled(!is_busy(app)).node()));
    }
    Some(column(all).gap(8.0).width(FILL).max_width(parts::READABLE))
}

/// The same words inside a sentence.
fn small(words: Words) -> Words {
    let first = |s: &str, tr: bool| {
        let mut chars = s.chars();
        let Some(c) = chars.next() else { return String::new() };
        // Turkish has two letters i.
        let low = match (tr, c) {
            (true, 'I') => "ı".to_owned(),
            (true, 'İ') => "i".to_owned(),
            _ => c.to_lowercase().collect(),
        };
        low + chars.as_str()
    };
    t(first(&words.tr, true), first(&words.en, false))
}

/// Night, day, or by the time.
fn hours(d: &Design, busy: bool) -> Node<Msg> {
    let chosen = Hours::ALL.iter().position(|h| d.hours == Some(*h));
    let all = Hours::ALL.into_iter().fold(segmented("hours", chosen), |all, h| {
        let (icon, words) = match h {
            Hours::Night => (Icon::Moon, t("Gece", "Night")),
            Hours::Day => (Icon::Sun, t("Gündüz", "Day")),
            Hours::Auto => (Icon::Clock, t("Saate göre", "By the time of day")),
        };
        all.or_sign(icon, words, (d.hours != Some(h) && !busy).then(|| restyle(Restyle::Hours(h))))
    });
    parts::section(t("Gece mi, gündüz mü?", "Night or day?"), row([all.into()]))
}

/// The last changes. The newest is taken back alone; an older one takes those after it along.
fn changes(app: &Center, d: &Design, busy: bool) -> Node<Msg> {
    let line = |(i, c): (usize, &Restyled)| {
        let words =
            if i == 0 { t("Geri al", "Take it back") } else { t("Bundan öncesine dön", "Go back to before this") };
        let back = link(words, restyle(Restyle::Undo(c.id.clone()))).framed().id(&*format!("undo {}", c.id)).size(15.0);
        let when = text(time::when(c.time, app.now())).size(14.0).ink(Ink::Text3).lines(1).node();
        let what = column([text(&c.text).lines(3).node(), when]).gap(3.0).width(FILL);
        row([what, back.enabled(!busy).node()]).gap(24.0).items(Align::Baseline).width(FILL)
    };
    let rows = d.changes.iter().enumerate().map(line);
    let rows = column(rows).gap(16.0).width(FILL).max_width(860.0);
    parts::section(t("Son değişiklikler", "The last changes"), parts::on_card(rows))
}

/// The way back to the default, in two steps.
fn way_back(app: &Center, d: &Design, busy: bool, env: &Env) -> Node<Msg> {
    let quiet = |words: Words| text(words).size(15.0).ink(Ink::Text2).max_width(parts::READABLE);
    let stop = || link(t("Vazgeç", "Leave it as it is"), Msg::Sure(Sure::No)).framed().id("keep");
    let body = match app.look.sure {
        _ if d.is_default() => {
            quiet(t("Her şey zaten Hale’nin geldiği gibi.", "Everything is already the way Hale came."))
        }
        Sure::No => column([
            quiet(t(
                "Masaüstünü Hale’nin ilk günkü haline getirir. Dosyaların ve uygulamaların yerinde kalır.",
                "Makes the desktop look as it did on the first day. Your files and apps stay where they are.",
            )),
            link(t("Varsayılana dön…", "Back to the default…"), Msg::Sure(Sure::Told))
                .framed()
                .id("reset")
                .enabled(!busy)
                .node(),
        ])
        .gap(10.0),
        Sure::Told => {
            let lost = d.own.iter().map(|w| row([text("·").ink(Ink::Text3).node(), text(w).node()]).gap(10.0));
            let steps = row([
                stop().node(),
                link(t("Okudum, devam et", "I have read it, go on"), Msg::Sure(Sure::Read)).framed().id("go on").node(),
            ]);
            column([
                text(t("Şu seçimlerin gidecek:", "These choices of yours will be gone:")).strong().node(),
                column(lost).gap(4.0),
                quiet(t(
                    "Dosyaların, uygulamaların ve Memo’nun hatırladıkları kalır. Kaydettiğin görünümler de silinmez.",
                    "Your files, your apps and what Memo remembers stay. Looks that you saved are not deleted either.",
                )),
                steps.gap(12.0),
            ])
            .gap(12.0)
        }
        Sure::Read => column([
            text(t("Son adım", "The last step")).strong().node(),
            quiet(t(
                "Emin isen sağdaki düğmeyi kısa bir süre basılı tut. Sonra yine geri alabilirsin.",
                "If you are sure, hold the button on the right for a moment. You can still take it back afterwards.",
            )),
            // The last button stands far from the others: here at the other end, on the line in the foot.
            if env.style.has_surfaces() {
                let first = stack([stop().node()]).width(FILL);
                row(std::iter::once(first).chain(last(app))).gap(12.0).width(FILL)
            } else {
                stop().node()
            },
        ])
        .gap(12.0),
    };
    parts::section(t("Varsayılan", "The default"), parts::on_card(body))
}

/// Where the page has a foot, the last button stands in it.
pub fn actions(app: &Center) -> Vec<Node<Msg>> {
    last(app).into_iter().collect()
}

/// The button that goes back to the default, once everything was read.
fn last(app: &Center) -> Option<Node<Msg>> {
    let there = app.look.design.get().is_some_and(|d| !d.is_default());
    if app.look.sure != Sure::Read || !there || is_busy(app) {
        return None;
    }
    let words = t("Basılı tut: varsayılana dön", "Hold: back to the default");
    Some(action(words, restyle(Restyle::Reset)).whole().id("reset for good").hold(HOLD).into())
}

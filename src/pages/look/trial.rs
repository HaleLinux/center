//! What stands over the page: the design that is being tried, and the small questions about a saved one.

use super::{is_busy, restyle};
use crate::{
    app::{Center, Msg, Page, parts},
    design::Restyle,
    model::{Design, Trying, Whose, is_name},
    pages::look::Sure,
};
use hale_ui::{Hue, Words, prelude::*, question as asked, sign};

/// What the person is asked about a design.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asking {
    /// Under which name the present one is kept.
    Save(String),
    /// Which name this one gets, and what was written so far.
    Rename(String, String),
    /// Whether this one is really deleted.
    Forget(String),
}

impl Asking {
    /// What is done when the person agrees, or nothing as long as the name does not fit.
    pub fn answer(&self, d: &Design) -> Option<Restyle> {
        let fits = |name: &str| is_name(name.trim()) && !d.is_taken(name);
        match self {
            Asking::Save(name) if fits(name) => Some(Restyle::Save(name.trim().to_owned())),
            // The same name with other capitals is still its own.
            Asking::Rename(old, new) if is_name(new.trim()) && new.trim() != old => {
                let own = new.trim().to_lowercase() == old.to_lowercase();
                (own || !d.is_taken(new)).then(|| Restyle::Rename(old.clone(), new.trim().to_owned()))
            }
            Asking::Forget(name) => Some(Restyle::Forget(name.clone())),
            _ => None,
        }
    }

    /// What is wrong with the name.
    fn trouble(&self, d: &Design) -> Words {
        let (Asking::Save(name) | Asking::Rename(_, name)) = self else { return Words::default() };
        let same_one = matches!(self, Asking::Rename(old, _) if old.to_lowercase() == name.trim().to_lowercase());
        if name.trim().is_empty() || same_one || self.answer(d).is_some() {
            return Words::default();
        }
        if is_name(name.trim()) {
            return t("Bu adda bir tasarım zaten var.", "There is already a design with this name.");
        }
        t(
            "Adda yalnızca harf, rakam, boşluk, nokta, tire ve parantez olabilir. Harfle ya da rakamla başlar.",
            "A name can have letters, digits, spaces, dots, hyphens and brackets. It begins with a letter or a digit.",
        )
    }
}

/// The question that lies over the window, if there is one.
pub fn question(app: &Center, _env: &Env) -> Option<Node<Msg>> {
    let d = app.look.design.get()?;
    let asking = app.look.asking.as_ref().filter(|_| app.page == Page::Look)?;
    let free = asking.answer(d).is_some() && !is_busy(app);
    let stop = link(t("Vazgeç", "Cancel"), Msg::Asking(None)).framed().id("leave").node();
    let agree = |words: Words| action(words, Msg::Answer).whole().id("agree").enabled(free).node();
    let name = |name: &String| {
        field("name", t("Adı", "Name"), name.clone(), Msg::Name)
            .limit(60)
            .error(asking.trouble(d))
            .on_submit(Msg::Answer)
            .node()
            .autofocus()
    };
    Some(match asking {
        Asking::Save(new) => asked(t("Bu tasarımı kaydet", "Save this design"))
            .detail(t(
                "Bu adla “Senin tasarımların” arasında durur. İstediğin zaman tek dokunuşla geri gelir.",
                "It is kept under this name among “Your designs”. One tap brings it back at any time.",
            ))
            .with(name(new))
            .button(stop)
            .button(agree(t("Kaydet", "Save")))
            .into(),
        Asking::Rename(_, new) => asked(t("Adını değiştir", "Rename"))
            .with(name(new))
            .button(stop)
            .button(agree(t("Değiştir", "Rename")))
            .into(),
        Asking::Forget(old) => asked(parts::with("“{}” silinsin mi?", "Delete “{}”?", &same(old.clone())))
            .detail(t(
                "Tasarım listeden kalkar ve geri gelmez. Masaüstün şu anki haliyle kalır.",
                "The design leaves the list and does not come back. Your desktop stays as it is now.",
            ))
            .button(stop)
            .button(agree(t("Sil", "Delete")))
            .into(),
    })
}

/// The ending of a name that something is done to: Tan’ı, Ada’yı, Pano’yu, Gül’ü.
fn done_to(name: &str) -> String {
    let small = |c: char| if c == 'I' { 'ı' } else { c.to_lowercase().next().unwrap_or(c) };
    let is_vowel = |c: char| "aeıioöuü".contains(c);
    let last = name.chars().map(small).rfind(|c| is_vowel(*c));
    let vowel = match last {
        Some('a' | 'ı') => 'ı',
        Some('o' | 'u') => 'u',
        Some('ö' | 'ü') => 'ü',
        _ => 'i',
    };
    let between = if name.chars().last().map(small).is_some_and(is_vowel) { "y" } else { "" };
    format!("{name}’{between}{vowel}")
}

/// What the person is trying, in a sentence.
fn sentence(d: &Design, t_: &Trying) -> Words {
    let own = d.ready.iter().any(|r| r.name == t_.name && r.kind == Whose::Own);
    if own {
        return parts::with("“{}” tasarımını deniyorsun", "You are trying “{}”", &t_.title);
    }
    t(format!("{} deniyorsun", done_to(&t_.title.tr)), format!("You are trying {}", t_.title.en))
}

/// The bar that stands above every page while something is being tried.
pub fn trial(app: &Center, env: &Env) -> Option<Node<Msg>> {
    let d = app.look.design.get()?;
    let now = d.trying.as_ref()?;
    let free = !is_busy(app);
    let more = if app.look.kept {
        parts::with("Kendi tasarımın “{}” adıyla saklandı.", "Your own design is kept as “{}”.", &now.from_title)
    } else {
        let own = d.ready.iter().any(|r| r.name == now.from && r.kind == Whose::Own);
        let from = if own { parts::with("“{}”", "“{}”", &now.from_title) } else { now.from_title.clone() };
        parts::with("Geri dönersen {} gelir.", "Going back brings {}.", &from)
    };
    let words = column([
        text(sentence(d, now)).strong().lines(2).node(),
        text(more).size(14.0).ink(Ink::Text2).lines(3).node(),
    ]);
    // Enter belongs to the page wherever that has a main button of its own.
    let keep = t("Bunu kullan", "Keep it");
    let main = match app.page {
        Page::Look => app.look.sure != Sure::Read,
        page => env.style.has_surfaces() && page == Page::Status && crate::pages::actions(app, env).is_empty(),
    };
    let keep = if main {
        action(keep, restyle(Restyle::Keep)).whole().id("keep it").enabled(free).node()
    } else {
        link(keep, restyle(Restyle::Keep)).framed().id("keep it").enabled(free).node()
    };
    let back = link(t("Geri dön", "Go back"), restyle(Restyle::Back)).framed().id("back").enabled(free).node();
    let buttons = row([back, keep]).gap(10.0);
    let head = row([sign(Icon::Palette, Hue::Pink), words.gap(1.0).width(FILL)]).gap(14.0).items(Align::Center);
    let bar = if parts::is_narrow(env) {
        column([head.width(FILL), buttons]).gap(12.0).width(FILL)
    } else {
        row([head.width(FILL), buttons]).gap(20.0).items(Align::Center).width(FILL)
    };
    Some(card([bar]).pad(16.0, 12.0).tone(Ink::Accent).into())
}

/// The quiet line for whoever has not seen the new desktops yet.
pub(super) fn news(app: &Center, d: &Design) -> Option<Node<Msg>> {
    let names = d.news.iter().cloned().reduce(parts::both)?;
    let seen = link(t("Tamam", "All right"), restyle(Restyle::Seen)).framed().id("seen").size(15.0);
    let words = text(parts::with(
        "Yeni masaüstleri geldi: {}. Sen birini seçene kadar hiçbir şey değişmez. Dokunduğunu denersin, beğenmezsen tek tuşla geri dönersin.",
        "There are new desktops: {}. Nothing changes until you choose one. A tap lets you try it, and one button brings back what you have now.",
        &names,
    ));
    let line = row([words.size(15.0).width(FILL), seen.enabled(!is_busy(app)).node()]);
    Some(card([line.gap(20.0).items(Align::Center).width(FILL)]).pad(18.0, 14.0).into())
}

#[cfg(test)]
mod tests {
    use super::done_to;

    #[test]
    fn names_get_the_ending_that_fits_them() {
        for (name, whole) in [
            ("Tan", "Tan’ı"),
            ("Ada", "Ada’yı"),
            ("Pano", "Pano’yu"),
            ("Ufuk", "Ufuk’u"),
            ("Kâğıt", "Kâğıt’ı"),
            ("Lavanta", "Lavanta’yı"),
            ("Gül", "Gül’ü"),
            ("Işık", "Işık’ı"),
            ("Deniz", "Deniz’i"),
        ] {
            assert_eq!(done_to(name), whole);
        }
    }
}

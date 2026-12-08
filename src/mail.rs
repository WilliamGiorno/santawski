//! Email content for each giver, in the language the organizer used.

use crate::model::Lang;

const TEMPLATE: &str = include_str!("mail.html");

pub struct Mail {
    pub subject: String,
    pub html: String,
    pub text: String,
}

/// `link` is the giver's personal gift page.
pub fn compose(lang: Lang, site: &str, giver: &str, organizer: &str, budget: &str, link: &str) -> Mail {
    let (g, o, b) = (escape(giver), escape(organizer), escape(budget));
    let strong = |s: &str| format!(r#"<strong style="color:#ffffff;">{s}</strong>"#);
    let budget_row = |label: &str| {
        if budget.is_empty() {
            String::new()
        } else {
            format!(
                r#"<p style="margin:0 0 24px; font-size:16px; color:#ffffff;">{label} {}</p>"#,
                strong(&b)
            )
        }
    };

    let (subject, texts, text) = match lang {
        Lang::En => (
            format!("{organizer} invited you to Secret Santa 🎅"),
            [
                ("preheader", format!("{o} organized a Secret Santa: find out who you are giving a gift to")),
                ("alt", "Gift".into()),
                ("greeting", format!("Hi {},<br>{o} added you to the Christmas draw.", strong(&g))),
                ("intro", "You are someone's Secret Santa 🎁<br>Find out who gets your gift and your category:".into()),
                ("button", "See who gets your gift".into()),
                ("budget", budget_row("Max budget:")),
                ("note", "Keep it secret 🤫 Write the receiver and the category on the package, and put a riddle inside so they can guess who you are.".into()),
                ("fallback", "If the button does not work, open this link:".into()),
                ("footer", format!("You got this email because {o} organized a Secret Santa on")),
            ],
            format!("Hi {giver},\n{organizer} added you to the Christmas Secret Santa.\nSee who gets your gift: {link}\n"),
        ),
        Lang::It => (
            format!("{organizer} ti ha invitato al Secret Santa 🎅"),
            [
                ("preheader", format!("{o} ha organizzato il Secret Santa: scopri a chi fare il regalo")),
                ("alt", "Regalo".into()),
                ("greeting", format!("Ciao {},<br>{o} ti ha messo nel sorteggio di Natale.", strong(&g))),
                ("intro", "Sei il Babbo Natale segreto di qualcuno 🎁<br>Scopri a chi fare il regalo e la tua categoria:".into()),
                ("button", "Scopri a chi fare il regalo".into()),
                ("budget", budget_row("Budget massimo:")),
                ("note", "Non dirlo a nessuno 🤫 Sul pacchetto scrivi il nome di chi lo riceve e la categoria, dentro un indovinello per far capire chi sei.".into()),
                ("fallback", "Se il pulsante non funziona, apri questo link:".into()),
                ("footer", format!("Ricevi questa mail perché {o} ha organizzato un Secret Santa su")),
            ],
            format!("Ciao {giver},\n{organizer} ti ha messo nel Secret Santa di Natale.\nScopri a chi fare il regalo: {link}\n"),
        ),
    };

    let mut html = TEMPLATE
        .replace("{{lang}}", lang.code())
        .replace("{{site}}", site)
        .replace("{{link}}", &escape(link));
    for (key, value) in texts {
        html = html.replace(&format!("{{{{{key}}}}}"), &value);
    }
    Mail { subject, html, text }
}

/// Minimal HTML escaping for user text placed inside the template.
fn escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            '\'' => "&#39;".into(),
            c => c.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_every_placeholder_in_both_languages() {
        for lang in [Lang::En, Lang::It] {
            let m = compose(lang, "https://site", "Anna", "Bruno", "20€", "https://site/gift/?t=x");
            assert!(!m.html.contains("{{"), "unfilled placeholder in {lang:?}");
            assert!(m.html.contains("Anna") && m.html.contains("Bruno") && m.html.contains("20€"));
            assert!(m.html.contains("https://site/assets/img/mail-gift.png"));
            assert!(m.html.contains(&format!(r#"lang="{}""#, lang.code())));
        }
    }

    #[test]
    fn subject_follows_the_language() {
        assert_eq!(
            compose(Lang::It, "s", "A", "Bruno", "", "l").subject,
            "Bruno ti ha invitato al Secret Santa 🎅"
        );
        assert_eq!(
            compose(Lang::En, "s", "A", "Bruno", "", "l").subject,
            "Bruno invited you to Secret Santa 🎅"
        );
    }

    #[test]
    fn omits_the_budget_row_when_empty() {
        assert!(!compose(Lang::En, "s", "A", "B", "", "l").html.contains("Max budget"));
    }

    #[test]
    fn escapes_names() {
        let m = compose(Lang::En, "s", "<script>", "B", "", "l");
        assert!(m.html.contains("&lt;script&gt;") && !m.html.contains("<script>"));
    }
}

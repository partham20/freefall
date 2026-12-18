//! The words of the Yes/No box that asks the user about one step (a
//! `confirm.request`), pure and tested on any OS. The box itself is
//! `win::confirm`. The brain's summary is data: it is shown, cleaned and
//! cut, never interpreted.

/// The box's title.
pub const TITLE: &str = "Freefall: allow this step?";

/// The most characters of the brain's summary the box shows.
pub const MAX_SUMMARY: usize = 300;

/// Characters that change how text around them is drawn without showing
/// themselves (direction overrides and isolates, zero-width marks): a
/// summary could use them to make the step look like another one.
fn invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// The summary as shown: control and invisible formatting characters become
/// spaces, the ends are trimmed, and anything past [`MAX_SUMMARY`]
/// characters is cut with "...".
pub fn clean(summary: &str) -> String {
    let shown: String = summary
        .chars()
        .map(|c| if c.is_control() || invisible(c) { ' ' } else { c })
        .collect();
    let shown = shown.trim();
    if shown.chars().count() <= MAX_SUMMARY {
        return shown.to_string();
    }
    let cut: String = shown.chars().take(MAX_SUMMARY - 3).collect();
    format!("{}...", cut.trim_end())
}

/// The box's text: the step, how long the question stays open, and how to
/// stop everything. Yes is never the default button (`win::confirm`).
pub fn box_text(summary: &str, seconds: u64) -> String {
    format!(
        "Freefall wants to do this step:\n\n{}\n\nAllow it? No answer in {seconds} seconds means No.\n\
         Esc twice stops everything.",
        clean(summary)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_names_the_step_the_time_left_and_how_to_stop() {
        let text = box_text("type \"hello\" (field \"Name\")", 55);
        assert!(text.contains("type \"hello\" (field \"Name\")"), "{text}");
        assert!(text.contains("55 seconds means No"), "{text}");
        assert!(text.contains("Esc twice"), "{text}");
        // The words around the summary are plain ASCII.
        assert!(box_text("", 5).is_ascii());
        assert!(TITLE.is_ascii());
    }

    #[test]
    fn control_and_invisible_characters_are_shown_as_spaces() {
        assert_eq!(clean("press return\r\n\tthen\u{7}go"), "press return   then go");
        assert_eq!(clean("  type x  "), "type x");
        // A right-to-left override cannot turn the text around.
        assert_eq!(clean("click \u{202E}evil\u{202C} ok\u{200B}"), "click  evil  ok");
        assert_eq!(clean("caf\u{e9}"), "caf\u{e9}", "ordinary non-ASCII stays");
    }

    #[test]
    fn a_long_summary_is_cut() {
        let long = "x".repeat(2000);
        let shown = clean(&long);
        assert_eq!(shown.chars().count(), MAX_SUMMARY);
        assert!(shown.ends_with("..."));
        let exact = "y".repeat(MAX_SUMMARY);
        assert_eq!(clean(&exact), exact, "300 characters fit");
        // Cut on characters, never inside one.
        let wide = "\u{e9}".repeat(400);
        assert_eq!(clean(&wide).chars().count(), MAX_SUMMARY);
    }
}

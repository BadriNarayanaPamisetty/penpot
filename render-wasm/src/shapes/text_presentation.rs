//! Text vs emoji presentation for Skia font fallbacks.
//!
//! Unicode chooses monochrome vs color emoji via default presentation and
//! variation selectors U+FE0E (text) / U+FE0F (emoji). Each run gets a matching
//! `font_families` stack.

use std::collections::HashSet;

use unicode_segmentation::UnicodeSegmentation;

const VS15_TEXT: char = '\u{FE0E}';
const VS16_EMOJI: char = '\u{FE0F}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentation {
    Text,
    Emoji,
}

/// Build the Skia family list for a presentation run.
///
/// Text runs omit color emoji so symbol fallbacks win. Emoji runs put color
/// emoji first so a primary face that maps the base codepoint cannot shadow
/// emoji presentation.
pub fn font_families_for(
    kind: Presentation,
    primary: String,
    default: String,
    emoji: &str,
    fallbacks: &HashSet<String>,
) -> Vec<String> {
    let mut families = match kind {
        Presentation::Text => vec![primary, default],
        Presentation::Emoji => vec![emoji.to_string(), primary, default],
    };
    families.extend(fallbacks.iter().cloned());
    families
}

pub fn presentation_of_cluster(cluster: &str) -> Presentation {
    if cluster.contains(VS15_TEXT) {
        return Presentation::Text;
    }
    if cluster.contains(VS16_EMOJI) {
        return Presentation::Emoji;
    }
    for c in cluster.chars() {
        if c == '\u{200D}' {
            continue;
        }
        if is_default_emoji_presentation(c) || is_emoji_smp(c) {
            return Presentation::Emoji;
        }
    }
    Presentation::Text
}

/// Merge consecutive grapheme clusters that share the same presentation.
pub fn split_presentation_runs(text: &str) -> Vec<(Presentation, String)> {
    let mut runs: Vec<(Presentation, String)> = Vec::new();
    for cluster in text.graphemes(true) {
        let kind = presentation_of_cluster(cluster);
        match runs.last_mut() {
            Some((prev_kind, buf)) if *prev_kind == kind => buf.push_str(cluster),
            _ => runs.push((kind, cluster.to_string())),
        }
    }
    runs
}

/// BMP code points with Unicode `Emoji_Presentation=Yes`.
fn is_default_emoji_presentation(c: char) -> bool {
    matches!(
        c,
        '\u{231A}'
            | '\u{231B}'
            | '\u{23E9}'..='\u{23EC}'
            | '\u{23F0}'
            | '\u{23F3}'
            | '\u{25FD}'
            | '\u{25FE}'
            | '\u{2614}'
            | '\u{2615}'
            | '\u{2648}'..='\u{2653}'
            | '\u{267F}'
            | '\u{2693}'
            | '\u{26A1}'
            | '\u{26AA}'
            | '\u{26AB}'
            | '\u{26BD}'
            | '\u{26BE}'
            | '\u{26C4}'
            | '\u{26C5}'
            | '\u{26CE}'
            | '\u{26D4}'
            | '\u{26EA}'
            | '\u{26F2}'
            | '\u{26F3}'
            | '\u{26F5}'
            | '\u{26FA}'
            | '\u{26FD}'
            | '\u{2705}'
            | '\u{270A}'
            | '\u{270B}'
            | '\u{2728}'
            | '\u{274C}'
            | '\u{274E}'
            | '\u{2753}'..='\u{2755}'
            | '\u{2757}'
            | '\u{2764}'
            | '\u{2795}'..='\u{2797}'
            | '\u{27B0}'
            | '\u{27BF}'
            | '\u{2B1B}'
            | '\u{2B1C}'
            | '\u{2B50}'
            | '\u{2B55}'
    )
}

fn is_emoji_smp(c: char) -> bool {
    let cp = c as u32;
    (0x1F1E6..=0x1F1FF).contains(&cp)
        || (0x1F000..=0x1FAFF).contains(&cp)
        || (0x1FC00..=0x1FFFD).contains(&cp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_text_default_symbols() {
        for s in ["♥", "☀", "✔", "★", "A", " ", ","] {
            assert_eq!(presentation_of_cluster(s), Presentation::Text, "{s}");
        }
    }

    #[test]
    fn classifies_variation_selectors() {
        assert_eq!(presentation_of_cluster("⚡\u{FE0E}"), Presentation::Text);
        assert_eq!(presentation_of_cluster("❤\u{FE0E}"), Presentation::Text);
        assert_eq!(presentation_of_cluster("♥\u{FE0F}"), Presentation::Emoji);
        assert_eq!(presentation_of_cluster("❤\u{FE0F}"), Presentation::Emoji);
        assert_eq!(presentation_of_cluster("⚡\u{FE0F}"), Presentation::Emoji);
    }

    #[test]
    fn classifies_default_emoji_presentation() {
        for s in ["✅", "❤", "⚡", "😀"] {
            assert_eq!(presentation_of_cluster(s), Presentation::Emoji, "{s}");
        }
    }

    #[test]
    fn split_merges_adjacent_same_presentation() {
        let runs = split_presentation_runs("A♥B❤️C");
        assert_eq!(
            runs,
            vec![
                (Presentation::Text, "A♥B".to_string()),
                (Presentation::Emoji, "❤️".to_string()),
                (Presentation::Text, "C".to_string()),
            ]
        );
    }

    #[test]
    fn font_stacks_match_presentation() {
        let mut fallbacks = HashSet::new();
        fallbacks.insert("symbols".to_string());

        assert_eq!(
            font_families_for(
                Presentation::Text,
                "jost".into(),
                "sourcesanspro".into(),
                "noto-color-emoji",
                &fallbacks,
            ),
            vec!["jost", "sourcesanspro", "symbols"]
        );

        let emoji = font_families_for(
            Presentation::Emoji,
            "jost".into(),
            "sourcesanspro".into(),
            "noto-color-emoji",
            &fallbacks,
        );
        assert_eq!(emoji[0], "noto-color-emoji");
        assert_eq!(emoji[1], "jost");
    }
}

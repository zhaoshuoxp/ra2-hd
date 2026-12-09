//! RA2 HD fork: the offline trainer's text in English, Simplified and
//! Traditional Chinese (topic 29), merged into the language file of the same
//! tag. Upstream's own files stay as they are; a label a language file
//! already has keeps its text there, and the other languages show English.

const FILES: [(&str, &str); 3] = [
    ("en", include_str!("ra2hd_trainer.en.ini")),
    ("zh-CN", include_str!("ra2hd_trainer.zh-CN.ini")),
    ("zh-TW", include_str!("ra2hd_trainer.zh-TW.ini")),
];

/// Add the trainer's labels for `tag` that `strings` lacks.
pub(super) fn merge(tag: &str, strings: &mut std::collections::HashMap<String, String>) {
    let Some((_, text)) = FILES.iter().find(|(file_tag, _)| *file_tag == tag) else {
        return;
    };
    for entry in super::parse(text).entries {
        strings.entry(entry.key()).or_insert(entry.text);
    }
}

#[cfg(all(test, tests_root))]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_english_label() {
        let english: std::collections::BTreeSet<_> = super::super::parse(FILES[0].1)
            .entries
            .into_iter()
            .map(|e| e.key())
            .collect();
        for (tag, text) in &FILES[1..] {
            let labels: std::collections::BTreeSet<_> = super::super::parse(text)
                .entries
                .into_iter()
                .map(|e| e.key())
                .collect();
            assert_eq!(labels, english, "{tag}");
        }
    }
}

//! The list of validation rules: what each one checks and how to fix it.

use std::sync::LazyLock;

use super::context::{OutputContext, SourceContext};
use super::{attributes, output, source, spam, support, Diagnostic, Severity};

/// Where a rule looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum Stage {
    /// The template as written. Findings can carry a line and column.
    Source,
    /// The transformed email. Findings have no position in the template.
    Output,
}

/// One validation rule.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct RuleInfo {
    /// The id used in diagnostics and to turn the rule off.
    pub id: &'static str,
    /// The highest severity the rule reports.
    pub severity: Severity,
    pub stage: Stage,
    /// What the rule checks.
    pub summary: &'static str,
    /// How to fix a finding. Empty when the fix depends on the finding.
    pub fix: &'static str,
    /// True when the rule only makes sense for a whole email. These rules
    /// are skipped for a fragment.
    pub whole_email: bool,
}

/// A check of the template as written.
pub(crate) type SourceCheck = fn(&SourceContext) -> Vec<Diagnostic>;
/// A check of the built email.
pub(crate) type OutputCheck = fn(&OutputContext) -> Vec<Diagnostic>;

/// The code that looks for the findings of one rule.
#[derive(Clone, Copy)]
pub(crate) enum Check {
    Source(SourceCheck),
    Output(OutputCheck),
    /// A check of the built email that `inky spam-check` also runs.
    Spam(OutputCheck),
}

/// A rule with its check. A rule is in the list only together with the code
/// that reports it, and that code reports no other rule.
pub(crate) struct Rule {
    pub info: RuleInfo,
    pub check: Check,
}

const fn rule(
    id: &'static str,
    severity: Severity,
    summary: &'static str,
    fix: &'static str,
    check: Check,
) -> Rule {
    let stage = match check {
        Check::Source(_) => Stage::Source,
        Check::Output(_) | Check::Spam(_) => Stage::Output,
    };
    Rule {
        info: RuleInfo {
            id,
            severity,
            stage,
            summary,
            fix,
            whole_email: false,
        },
        check,
    }
}

const fn source_rule(
    id: &'static str,
    severity: Severity,
    summary: &'static str,
    fix: &'static str,
    check: SourceCheck,
) -> Rule {
    rule(id, severity, summary, fix, Check::Source(check))
}

const fn output_rule(
    id: &'static str,
    severity: Severity,
    summary: &'static str,
    fix: &'static str,
    check: OutputCheck,
) -> Rule {
    rule(id, severity, summary, fix, Check::Output(check))
}

const fn spam_rule(
    id: &'static str,
    severity: Severity,
    summary: &'static str,
    fix: &'static str,
    check: OutputCheck,
) -> Rule {
    rule(id, severity, summary, fix, Check::Spam(check))
}

const fn whole_email(mut rule: Rule) -> Rule {
    rule.info.whole_email = true;
    rule
}

use Severity::{Error, Warning};

static RULES: &[Rule] = &[
    source_rule(
        "v1-syntax",
        Warning,
        "A tag or attribute uses Inky v1 syntax. It still works, but v2 has a new name for it.",
        "",
        source::check_v1_syntax,
    ),
    source_rule(
        "unknown-tag",
        Warning,
        "A tag is neither an HTML element nor an Inky component, so it is passed through unchanged. Usually a misspelled component.",
        "",
        source::check_unknown_tag,
    ),
    source_rule(
        "unknown-attribute",
        Warning,
        "A component has an attribute that it does not read, so the attribute is copied to the output and does nothing. Usually a misspelled attribute, or one that does not exist.",
        "",
        attributes::check_unknown_attribute,
    ),
    source_rule(
        "unknown-value",
        Warning,
        "An attribute that takes one of a few words, such as the size or the color of a button, has another word. The component writes a class for it that the stylesheet does not have, so the email is built without that look.",
        "",
        attributes::check_unknown_value,
    ),
    source_rule(
        "unsupported-css",
        Warning,
        "A style attribute or a <style> block of the template uses CSS that major email clients do not support. The finding names the clients, from the data of caniemail.com.",
        "Use CSS that those clients support, or check that the email still works in them.",
        support::check_unsupported_css,
    ),
    source_rule(
        "unsupported-html",
        Warning,
        "The template has an element or an image format that major email clients do not show. The finding names the clients, from the data of caniemail.com.",
        "Use markup that those clients show.",
        support::check_unsupported_html,
    ),
    source_rule(
        "column-size",
        Warning,
        "A column size is not a whole number between 1 and the number of grid columns.",
        "Use a whole number between 1 and the number of grid columns (12 by default).",
        source::check_column_size,
    ),
    whole_email(source_rule(
        "missing-container",
        Warning,
        "The email has no <container> and no layout table of its own, so its content is as wide as the window and is not centered.",
        "Wrap the content in <container>, or validate the template as a fragment.",
        source::check_missing_container,
    )),
    whole_email(source_rule(
        "missing-lang",
        Warning,
        "The <html> tag has no lang attribute, so a screen reader cannot tell which language to read the email in.",
        "Add the language of the email to the tag: <html lang=\"en\">.",
        source::check_missing_lang,
    )),
    source_rule(
        "button-no-href",
        Error,
        "A <button> has no href, so it links nowhere.",
        "Add an href attribute to the button.",
        source::check_button_no_href,
    ),
    source_rule(
        "missing-alt",
        Warning,
        "An image has no alt attribute. Screen readers cannot describe it, and it shows a broken icon when images are blocked.",
        "Add an alt attribute. Use alt=\"\" for a decorative image.",
        source::check_missing_alt,
    ),
    whole_email(source_rule(
        "missing-preheader",
        Warning,
        "The email has no preheader, so the inbox preview shows the first visible content.",
        "Add <preheader>Your preview text</preheader>, or validate the template as a fragment.",
        source::check_missing_preheader,
    )),
    source_rule(
        "video-no-src",
        Error,
        "A <video> has no src, so there is nothing to play.",
        "Add a src attribute to the video.",
        source::check_video_no_src,
    ),
    source_rule(
        "hero-no-background",
        Warning,
        "A <hero> has no background, so the section has no background image.",
        "Add a background attribute to the hero.",
        source::check_hero_no_background,
    ),
    source_rule(
        "invalid-color",
        Warning,
        "A color attribute of a component has a value that is not a CSS color, so no client shows the color.",
        "Use a CSS color such as #1a73b5 or rgb(26, 115, 181).",
        source::check_invalid_color,
    ),
    source_rule(
        "social-link-no-platform",
        Warning,
        "A <social-link> has no platform, so it gets no icon or color.",
        "Add a platform attribute, for example platform=\"facebook\".",
        source::check_social_link_no_platform,
    ),
    source_rule(
        "generic-link-text",
        Warning,
        "A link's text is generic, such as \"click here\". This hurts accessibility and spam scoring.",
        "Use link text that says where the link goes.",
        source::check_generic_link_text,
    ),
    source_rule(
        "insecure-link",
        Warning,
        "A link uses http://, which hurts security and deliverability.",
        "Use https://.",
        source::check_insecure_link,
    ),
    source_rule(
        "empty-link",
        Error,
        "A link has an empty href (error) or a placeholder href of # (warning).",
        "Set the href to the real address.",
        source::check_empty_link,
    ),
    source_rule(
        "bad-shortlink",
        Warning,
        "A link uses a URL shortener. Short links hurt deliverability and are often flagged as spam.",
        "Link to the full address.",
        source::check_bad_shortlink,
    ),
    source_rule(
        "mailto-in-button",
        Warning,
        "A <button> uses a mailto: link, which does not work well as a button in every email client.",
        "Use a plain text link for the email address.",
        source::check_mailto_in_button,
    ),
    source_rule(
        "generic-alt",
        Warning,
        "An image's alt text is generic, such as \"image\", or a single character.",
        "Describe what the image shows.",
        source::check_generic_alt,
    ),
    source_rule(
        "img-no-width",
        Warning,
        "An image has no width attribute, which can break the layout in Outlook.",
        "Add a width attribute in pixels.",
        source::check_img_no_width,
    ),
    output_rule(
        "gmail-clipping",
        Error,
        "The email is close to or over 102 KB, the size at which Gmail clips it.",
        "Shorten the email or remove unused CSS.",
        output::check_gmail_clipping,
    ),
    output_rule(
        "style-block-too-large",
        Warning,
        "A <style> block is over 16 KB. Gmail removes a style block that large.",
        "Remove unused CSS or inline it.",
        output::check_style_block_too_large,
    ),
    output_rule(
        "deep-nesting",
        Warning,
        "Tables are nested more than 8 levels deep, which some email clients render badly.",
        "Use fewer nested rows and columns.",
        output::check_deep_nesting,
    ),
    output_rule(
        "low-contrast",
        Warning,
        "Text has a low contrast ratio against its background.",
        "Use a text color with a contrast ratio of at least 4.5:1 (3:1 for large text).",
        output::low_contrast,
    ),
    output_rule(
        "gmail-strips-class",
        Warning,
        "The email uses a class name that Gmail removes.",
        "Rename the class.",
        output::check_gmail_strips_class,
    ),
    spam_rule(
        "spam-all-caps",
        Warning,
        "More than 20% of the text is in capital letters, which spam filters penalize.",
        "Use sentence case.",
        spam::check_spam_all_caps,
    ),
    spam_rule(
        "spam-exclamation",
        Warning,
        "The text has three or more exclamation marks in a row, which spam filters penalize.",
        "Use one exclamation mark at most.",
        spam::check_spam_exclamation,
    ),
    whole_email(spam_rule(
        "spam-image-heavy",
        Warning,
        "The email has little text for its number of images, which spam filters penalize.",
        "Add text, or use fewer images.",
        spam::check_spam_image_heavy,
    )),
    whole_email(spam_rule(
        "spam-missing-unsubscribe",
        Warning,
        "The email has no unsubscribe link. Spam filters expect one and many jurisdictions require it for marketing email.",
        "Add an unsubscribe link, or turn this rule off for transactional email.",
        spam::check_spam_missing_unsubscribe,
    )),
    spam_rule(
        "spam-suspicious-phrases",
        Warning,
        "The text uses phrases that spam filters look for.",
        "Reword the phrases named in the message.",
        spam::check_spam_suspicious_phrases,
    ),
];

static INFOS: LazyLock<Vec<RuleInfo>> =
    LazyLock::new(|| RULES.iter().map(|rule| rule.info).collect());

/// Every validation rule, in the order the checks run.
pub fn rules() -> &'static [RuleInfo] {
    &INFOS
}

/// Look up one rule by its id.
pub fn rule_info(id: &str) -> Option<&'static RuleInfo> {
    RULES.iter().map(|rule| &rule.info).find(|r| r.id == id)
}

/// Every rule with its check, in the order the checks run.
pub(crate) fn all() -> &'static [Rule] {
    RULES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::validate::context::{OutputContext, SourceContext};

    /// A template (for a source rule) or an email (for an output rule) that
    /// breaks the rule.
    fn sample(id: &str) -> Option<String> {
        let sample = match id {
            "v1-syntax" => "<columns large=\"6\">Hi</columns>".to_string(),
            "unknown-tag" => "<buton href=\"https://example.com\">Hi</buton>".to_string(),
            "unknown-attribute" => "<column colour=\"red\">Hi</column>".to_string(),
            "unknown-value" => {
                "<button size=\"huge\" href=\"https://example.com\">Hi</button>".to_string()
            }
            "unsupported-css" => "<div style=\"display: flex\">Hi</div>".to_string(),
            "unsupported-html" => "<picture><img src=\"a.png\"></picture>".to_string(),
            "column-size" => "<column lg=\"13\">Hi</column>".to_string(),
            "missing-container" => "<row></row>".to_string(),
            "missing-lang" => "<html><body><p>Hi</p></body></html>".to_string(),
            "button-no-href" => "<button>Go</button>".to_string(),
            "missing-alt" => "<img src=\"a.png\" width=\"10\">".to_string(),
            "missing-preheader" => "<p>Hi</p>".to_string(),
            "video-no-src" => "<video></video>".to_string(),
            "hero-no-background" => "<hero></hero>".to_string(),
            "invalid-color" => "<badge color=\"success\">New</badge>".to_string(),
            "social-link-no-platform" => {
                "<social-link href=\"https://example.com\"></social-link>".to_string()
            }
            "generic-link-text" => "<a href=\"https://example.com\">click here</a>".to_string(),
            "insecure-link" => "<a href=\"http://example.com\">Our site</a>".to_string(),
            "empty-link" => "<a href=\"#\">Our site</a>".to_string(),
            "bad-shortlink" => "<a href=\"https://bit.ly/abc\">Our site</a>".to_string(),
            "mailto-in-button" => {
                "<button href=\"mailto:a@example.com\">Write</button>".to_string()
            }
            "generic-alt" => "<img alt=\"image\" width=\"10\">".to_string(),
            "img-no-width" => "<img alt=\"A red bicycle\">".to_string(),
            "gmail-clipping" => "x".repeat(80 * 1024),
            "style-block-too-large" => format!("<style>{}</style>", "a{}".repeat(6 * 1024)),
            "deep-nesting" => format!(
                "{}Hi{}",
                "<table><tr><td>".repeat(9),
                "</td></tr></table>".repeat(9)
            ),
            "low-contrast" => {
                "<p style=\"color: #777777; background-color: #888888\">Hi</p>".to_string()
            }
            "gmail-strips-class" => "<p class=\"sm:hidden\">Hi</p>".to_string(),
            "spam-all-caps" => format!("<p>{}</p>", "BUY ".repeat(30)),
            "spam-exclamation" => "<p>Wow!!!</p>".to_string(),
            "spam-image-heavy" => "<img src=\"a.png\">".to_string(),
            "spam-missing-unsubscribe" => "<p>Hi</p>".to_string(),
            "spam-suspicious-phrases" => "<p>Act now, winner: it is free</p>".to_string(),
            _ => return None,
        };
        Some(sample)
    }

    fn run(rule: &Rule, sample: &str) -> Vec<Diagnostic> {
        let config = Config::default();
        match rule.check {
            Check::Source(check) => check(&SourceContext::new(sample, None, &config)),
            Check::Output(check) | Check::Spam(check) => check(&OutputContext::new(sample)),
        }
    }

    /// A rule that no check reports is never found, and a check that reports
    /// another rule's id would still run when its own rule is turned off.
    #[test]
    fn the_check_of_each_rule_reports_that_rule_and_no_other() {
        for rule in RULES {
            let id = rule.info.id;
            let sample = sample(id).unwrap_or_else(|| panic!("no sample breaks the rule {id}"));
            let found = run(rule, &sample);
            assert!(!found.is_empty(), "the check of {id} found nothing");
            for diagnostic in found {
                assert_eq!(diagnostic.rule, id, "{}", diagnostic.message);
            }
        }
    }

    #[test]
    fn a_rule_about_the_template_has_a_check_of_the_template() {
        for rule in RULES {
            let stage = match rule.check {
                Check::Source(_) => Stage::Source,
                Check::Output(_) | Check::Spam(_) => Stage::Output,
            };
            assert_eq!(rule.info.stage, stage, "{}", rule.info.id);
        }
    }

    #[test]
    fn the_public_list_has_every_rule_in_the_order_the_checks_run() {
        let listed: Vec<&str> = rules().iter().map(|r| r.id).collect();
        let table: Vec<&str> = RULES.iter().map(|r| r.info.id).collect();
        assert_eq!(listed, table);
        assert_eq!(listed.len(), 33);
    }

    #[test]
    fn the_spam_rules_are_the_ones_named_spam() {
        for rule in RULES {
            let spam = matches!(rule.check, Check::Spam(_));
            assert_eq!(spam, rule.info.id.starts_with("spam-"), "{}", rule.info.id);
        }
    }
}

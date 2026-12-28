//! The list of validation rules: what each one checks and how to fix it.

use super::Severity;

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

const fn rule(
    id: &'static str,
    severity: Severity,
    stage: Stage,
    summary: &'static str,
    fix: &'static str,
) -> RuleInfo {
    RuleInfo {
        id,
        severity,
        stage,
        summary,
        fix,
        whole_email: false,
    }
}

const fn whole_email(mut info: RuleInfo) -> RuleInfo {
    info.whole_email = true;
    info
}

use Severity::{Error, Warning};
use Stage::{Output, Source};

static RULES: &[RuleInfo] = &[
    rule(
        "v1-syntax",
        Warning,
        Source,
        "A tag or attribute uses Inky v1 syntax. It still works, but v2 has a new name for it.",
        "",
    ),
    rule(
        "unknown-tag",
        Warning,
        Source,
        "A tag is neither an HTML element nor an Inky component, so it is passed through unchanged. Usually a misspelled component.",
        "",
    ),
    rule(
        "column-size",
        Warning,
        Source,
        "A column size is not a whole number between 1 and the number of grid columns.",
        "Use a whole number between 1 and the number of grid columns (12 by default).",
    ),
    whole_email(rule(
        "missing-container",
        Warning,
        Source,
        "The email has no <container>, so its content is not centered.",
        "Wrap the content in <container>, or validate the template as a fragment.",
    )),
    rule(
        "button-no-href",
        Error,
        Source,
        "A <button> has no href, so it links nowhere.",
        "Add an href attribute to the button.",
    ),
    rule(
        "missing-alt",
        Warning,
        Source,
        "An image has no alt attribute. Screen readers cannot describe it, and it shows a broken icon when images are blocked.",
        "Add an alt attribute. Use alt=\"\" for a decorative image.",
    ),
    whole_email(rule(
        "missing-preheader",
        Warning,
        Source,
        "The email has no preheader, so the inbox preview shows the first visible content.",
        "Add <preheader>Your preview text</preheader>, or validate the template as a fragment.",
    )),
    rule(
        "video-no-src",
        Error,
        Source,
        "A <video> has no src, so there is nothing to play.",
        "Add a src attribute to the video.",
    ),
    rule(
        "hero-no-background",
        Warning,
        Source,
        "A <hero> has no background, so the section has no background image.",
        "Add a background attribute to the hero.",
    ),
    rule(
        "social-link-no-platform",
        Warning,
        Source,
        "A <social-link> has no platform, so it gets no icon or color.",
        "Add a platform attribute, for example platform=\"facebook\".",
    ),
    rule(
        "generic-link-text",
        Warning,
        Source,
        "A link's text is generic, such as \"click here\". This hurts accessibility and spam scoring.",
        "Use link text that says where the link goes.",
    ),
    rule(
        "insecure-link",
        Warning,
        Source,
        "A link uses http://, which hurts security and deliverability.",
        "Use https://.",
    ),
    rule(
        "empty-link",
        Error,
        Source,
        "A link has an empty href (error) or a placeholder href of # (warning).",
        "Set the href to the real address.",
    ),
    rule(
        "bad-shortlink",
        Warning,
        Source,
        "A link uses a URL shortener. Short links hurt deliverability and are often flagged as spam.",
        "Link to the full address.",
    ),
    rule(
        "mailto-in-button",
        Warning,
        Source,
        "A <button> uses a mailto: link, which does not work well as a button in every email client.",
        "Use a plain text link for the email address.",
    ),
    rule(
        "generic-alt",
        Warning,
        Source,
        "An image's alt text is generic, such as \"image\", or a single character.",
        "Describe what the image shows.",
    ),
    rule(
        "img-no-width",
        Warning,
        Source,
        "An image has no width attribute, which can break the layout in Outlook.",
        "Add a width attribute in pixels.",
    ),
    rule(
        "gmail-clipping",
        Error,
        Output,
        "The email is close to or over 102 KB, the size at which Gmail clips it.",
        "Shorten the email or remove unused CSS.",
    ),
    rule(
        "style-block-too-large",
        Warning,
        Output,
        "A <style> block is over 8 KB. Gmail removes a style block that large.",
        "Remove unused CSS or inline it.",
    ),
    rule(
        "deep-nesting",
        Warning,
        Output,
        "Tables are nested more than 8 levels deep, which some email clients render badly.",
        "Use fewer nested rows and columns.",
    ),
    rule(
        "low-contrast",
        Warning,
        Output,
        "Text has a low contrast ratio against its background.",
        "Use a text color with a contrast ratio of at least 4.5:1 (3:1 for large text).",
    ),
    rule(
        "outlook-unsupported-css",
        Warning,
        Output,
        "The email uses CSS properties that Outlook ignores.",
        "Check that the email still works without those properties.",
    ),
    rule(
        "gmail-strips-class",
        Warning,
        Output,
        "The email uses a class name that Gmail removes.",
        "Rename the class.",
    ),
    rule(
        "spam-all-caps",
        Warning,
        Output,
        "More than 20% of the text is in capital letters, which spam filters penalize.",
        "Use sentence case.",
    ),
    rule(
        "spam-exclamation",
        Warning,
        Output,
        "The text has three or more exclamation marks in a row, which spam filters penalize.",
        "Use one exclamation mark at most.",
    ),
    whole_email(rule(
        "spam-image-heavy",
        Warning,
        Output,
        "The email has little text for its number of images, which spam filters penalize.",
        "Add text, or use fewer images.",
    )),
    whole_email(rule(
        "spam-missing-unsubscribe",
        Warning,
        Output,
        "The email has no unsubscribe link. Spam filters expect one and many jurisdictions require it for marketing email.",
        "Add an unsubscribe link, or turn this rule off for transactional email.",
    )),
    rule(
        "spam-suspicious-phrases",
        Warning,
        Output,
        "The text uses phrases that spam filters look for.",
        "Reword the phrases named in the message.",
    ),
];

/// Every validation rule, in the order the checks run.
pub fn rules() -> &'static [RuleInfo] {
    RULES
}

/// Look up one rule by its id.
pub fn rule_info(id: &str) -> Option<&'static RuleInfo> {
    RULES.iter().find(|r| r.id == id)
}

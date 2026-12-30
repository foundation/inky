mod attributes;
mod context;
pub(crate) mod locate;
mod output;
mod rules;
mod source;
mod spam;
mod support;
mod support_data;

use crate::config::Config;
use crate::Inky;
use context::{OutputContext, SourceContext};
use locate::{Anchor, SourceIndex, Target};
use rules::Check;

pub use rules::{rules, RuleInfo, Stage};
pub(crate) use source::is_html_element;

/// Look up one validation rule by its id.
pub fn rule(id: &str) -> Option<&'static RuleInfo> {
    rules::rule_info(id)
}

/// Severity of a validation finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "serialize", serde(rename_all = "lowercase"))]
pub enum Severity {
    Warning,
    Error,
}

/// A single validation finding.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
pub struct Diagnostic {
    pub severity: Severity,
    pub rule: &'static str,
    pub message: String,
    /// 1-based line of the element in the validated template. Only set for
    /// findings about one element of the source.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub line: Option<u32>,
    /// 1-based column (in characters) of the element's `<`.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub column: Option<u32>,
    /// The element's opening tag as written.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub element: Option<String>,
    /// How to fix the finding.
    #[cfg_attr(feature = "serialize", serde(skip_serializing_if = "Option::is_none"))]
    pub fix: Option<String>,
    #[cfg_attr(feature = "serialize", serde(skip))]
    pub(crate) anchor: Option<Anchor>,
}

impl Diagnostic {
    fn new(severity: Severity, rule: &'static str, message: String) -> Self {
        debug_assert!(
            rules::rule_info(rule).is_some(),
            "validation rule {rule} is missing from the rule list"
        );
        Self {
            severity,
            rule,
            message,
            line: None,
            column: None,
            element: None,
            fix: None,
            anchor: None,
        }
    }

    pub fn warning(rule: &'static str, message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, rule, message.into())
    }

    pub fn error(rule: &'static str, message: impl Into<String>) -> Self {
        Self::new(Severity::Error, rule, message.into())
    }

    /// Give the finding its own fix in place of the rule's general one.
    pub fn with_fix(mut self, fix: impl Into<String>) -> Self {
        self.fix = Some(fix.into());
        self
    }

    /// Name the element the finding is about, for the position lookup.
    pub(crate) fn at(mut self, target: Target, index: usize, total: usize) -> Self {
        self.anchor = Some(Anchor {
            target,
            index,
            total,
            outside_raw: false,
        });
        self
    }

    /// Give the finding the position of a source tag.
    pub(crate) fn at_tag(mut self, index: &SourceIndex, tag: &locate::SourceTag) -> Self {
        let (line, column) = index.position(tag.span.start);
        self.line = Some(line);
        self.column = Some(column);
        self.element = Some(index.snippet(tag));
        self
    }

    /// Say where in the template the finding is, for one that is not about
    /// a tag. `text` is what is there.
    pub(crate) fn at_offset(mut self, index: &SourceIndex, offset: usize, text: &str) -> Self {
        let (line, column) = index.position(offset);
        self.line = Some(line);
        self.column = Some(column);
        self.element = Some(truncate_snippet(text, 160));
        self
    }
}

/// What to check.
#[derive(Debug, Clone, Default)]
pub struct ValidateOptions {
    /// Ids of rules to leave out. See [`rules`] for the list.
    pub disabled: Vec<String>,
    /// The template is a part of an email, not a whole one. Rules that only
    /// make sense for a whole email are left out (a container, a preheader,
    /// an unsubscribe link).
    pub fragment: bool,
}

impl ValidateOptions {
    /// Refuse the id of a rule that does not exist: a typo must not leave a
    /// rule on without a word.
    pub fn check(&self) -> Result<(), String> {
        match self.disabled.iter().find(|id| rule(id).is_none()) {
            Some(unknown) => Err(format!("Unknown validation rule '{unknown}'")),
            None => Ok(()),
        }
    }
}

impl ValidateOptions {
    /// True when the rule is checked: it is not turned off, and it is not a
    /// rule about a whole email while the template is a fragment.
    fn runs(&self, rule: &RuleInfo) -> bool {
        let turned_off = self.disabled.iter().any(|id| id == rule.id);
        let for_a_whole_email_only = self.fragment && rule.whole_email;
        !turned_off && !for_a_whole_email_only
    }
}

/// Run all validation checks: source-level on the input, output-level on the transformed result.
/// For best results, pass the fully assembled HTML (after layout/include/component resolution).
pub fn validate(html: &str, config: &Config) -> Vec<Diagnostic> {
    validate_with(html, config, &ValidateOptions::default())
}

/// [`validate`] with rules turned off or a fragment profile.
pub fn validate_with(html: &str, config: &Config, options: &ValidateOptions) -> Vec<Diagnostic> {
    let mut diags = validate_source_with(html, config, options);
    let transformed = Inky::with_config(config.clone()).transform(html);
    diags.extend(validate_output_with(&transformed, options));
    diags
}

/// Validate an Inky source template (pre-transform).
pub fn validate_source(html: &str, config: &Config) -> Vec<Diagnostic> {
    validate_source_with(html, config, &ValidateOptions::default())
}

/// [`validate_source`] with rules turned off or a fragment profile.
pub fn validate_source_with(
    html: &str,
    config: &Config,
    options: &ValidateOptions,
) -> Vec<Diagnostic> {
    source_checks(html, None, config, options)
}

/// [`validate_source_with`] for a template that a layout, includes or custom
/// components complete. `assembled` is the template with those resolved.
///
/// A finding about one element is reported in `html`, the template as
/// written, so it has a line and a column there. The rules about the whole
/// email (a container, a preheader) look at `assembled`: the layout may be
/// what holds them.
pub fn validate_source_assembled(
    html: &str,
    assembled: &str,
    config: &Config,
    options: &ValidateOptions,
) -> Vec<Diagnostic> {
    source_checks(html, Some(assembled), config, options)
}

fn source_checks(
    html: &str,
    assembled: Option<&str>,
    config: &Config,
    options: &ValidateOptions,
) -> Vec<Diagnostic> {
    let ctx = SourceContext::new(html, assembled, config);
    let mut diags = Vec::new();
    for rule in rules::all().iter().filter(|rule| options.runs(&rule.info)) {
        if let Check::Source(check) = rule.check {
            diags.extend(check(&ctx));
        }
    }
    for diagnostic in &mut diags {
        locate(diagnostic, ctx.template.index());
    }
    finish(diags)
}

/// Turn a finding's anchor into a line, column and element.
fn locate(diagnostic: &mut Diagnostic, index: &SourceIndex) {
    let Some(anchor) = diagnostic.anchor.take() else {
        return;
    };
    if let Some(tag) = index.resolve(&anchor) {
        let (line, column) = index.position(tag.span.start);
        diagnostic.line = Some(line);
        diagnostic.column = Some(column);
        diagnostic.element = Some(index.snippet(tag));
    }
}

/// Give each finding its rule's general fix unless it has its own.
fn finish(mut diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    for diagnostic in &mut diagnostics {
        if diagnostic.fix.is_none() {
            diagnostic.fix = rules::rule_info(diagnostic.rule)
                .map(|r| r.fix)
                .filter(|fix| !fix.is_empty())
                .map(str::to_string);
        }
    }
    diagnostics
}

/// Validate transformed/final HTML (post-transform).
pub fn validate_output(html: &str) -> Vec<Diagnostic> {
    validate_output_with(html, &ValidateOptions::default())
}

/// [`validate_output`] with rules turned off or a fragment profile.
pub fn validate_output_with(html: &str, options: &ValidateOptions) -> Vec<Diagnostic> {
    let ctx = OutputContext::new(html);
    let mut diags = Vec::new();
    for rule in rules::all().iter().filter(|rule| options.runs(&rule.info)) {
        if let Check::Output(check) | Check::Spam(check) = rule.check {
            diags.extend(check(&ctx));
        }
    }
    finish(diags)
}

/// Run only spam-related checks on the given HTML.
pub fn validate_spam(html: &str) -> Vec<Diagnostic> {
    let ctx = OutputContext::new(html);
    let mut diags = Vec::new();
    for rule in rules::all() {
        if let Check::Spam(check) = rule.check {
            diags.extend(check(&ctx));
        }
    }
    finish(diags)
}

// Re-export check_low_contrast for direct use
pub use output::check_low_contrast;

/// Trim and truncate to at most `max_chars` characters (not bytes),
/// appending "..." when truncated. Safe for multi-byte UTF-8 content.
pub(crate) fn truncate_snippet(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() > max_chars {
        let cut: String = trimmed.chars().take(max_chars).collect();
        format!("{}...", cut)
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod snippet_tests {
    use super::truncate_snippet;

    #[test]
    fn truncates_by_chars_not_bytes() {
        let s = "ü".repeat(50); // 100 bytes, 50 chars
        let out = truncate_snippet(&s, 40);
        assert_eq!(out.chars().count(), 43); // 40 chars + "..."
        assert!(out.ends_with("..."));
    }

    #[test]
    fn short_text_untouched() {
        assert_eq!(truncate_snippet("  hi  ", 40), "hi");
    }
}

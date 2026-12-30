<?php

declare(strict_types=1);

namespace Inky;

/**
 * Result of a full pipeline build.
 */
final class BuildResult
{
    /**
     * @param string[] $warnings Non-fatal notes (e.g. an unreadable linked SCSS file,
     *        or a build option that Inky does not know).
     * @param array<array{tag: string, count: int, html_element: bool}> $components
     *        The components the template used, in the order they first appear.
     *        `html_element` marks a tag that is also a standard HTML element
     *        (button, blockquote, video...), which Inky took over.
     * @param string|null $css The CSS that inlining left over (media queries,
     *        dark mode), when the option `separate_css` is on. The HTML then
     *        has no `<style>` block.
     */
    public function __construct(
        public readonly string $html,
        public readonly ?string $text,
        public readonly array $warnings,
        public readonly array $components = [],
        public readonly ?string $css = null,
    ) {
    }
}

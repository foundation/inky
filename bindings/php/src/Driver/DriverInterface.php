<?php

declare(strict_types=1);

namespace Inky\Driver;

interface DriverInterface
{
    public static function isAvailable(): bool;

    public function transform(string $html): string;

    public function transformWithColumns(string $html, int $columns): string;

    public function transformInline(string $html): string;

    /**
     * @param string $dataJson Merge data as a JSON object
     *
     * @throws \RuntimeException when the data is not valid JSON, or the template cannot be parsed or rendered
     */
    public function transformWithData(string $html, string $dataJson): string;

    public function transformHybrid(string $html): string;

    public function toPlainText(string $html): string;

    public function migrate(string $html): string;

    public function migrateWithDetails(string $html): array;

    public function validate(string $html): array;

    /**
     * Validate with options. Returns the decoded JSON envelope.
     *
     * @param string $optionsJson A JSON object: disable, fragment, columns
     * @return array{ok: bool, diagnostics?: array<array<string, mixed>>, error?: string}
     */
    public function validateWithOptions(string $html, string $optionsJson): array;

    /**
     * The Inky components, with their attributes and an example each.
     *
     * @return array<array<string, mixed>>
     */
    public function components(): array;

    /**
     * The validation rules.
     *
     * @return array<array<string, mixed>>
     */
    public function rules(): array;

    /**
     * The variables of the stylesheet.
     *
     * @return array<array<string, mixed>>
     */
    public function variables(): array;

    public function version(): string;

    /**
     * Run the full build pipeline. Returns the decoded JSON envelope.
     *
     * @return array{ok: bool, html?: string, text?: string, error?: string, warnings: string[], components?: array<array{tag: string, count: int, html_element: bool}>}
     */
    public function build(string $html, ?string $basePath, string $optionsJson): array;
}

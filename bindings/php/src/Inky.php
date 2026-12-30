<?php

declare(strict_types=1);

namespace Inky;

use Inky\Driver\DriverInterface;
use Inky\Driver\FfiDriver;
use RuntimeException;

/**
 * Inky — Transform email templates into email-safe HTML.
 *
 * Calls the Inky engine (libinky, bundled with the package) through PHP's
 * FFI extension. FFI must be enabled: set ffi.enable=true in php.ini, or
 * keep the default ffi.enable=preload and point opcache.preload at the
 * package's preload.php. The command line needs neither.
 */
class Inky
{
    private static ?DriverInterface $driver = null;

    /**
     * Transform Inky HTML into email-safe table markup.
     */
    public static function transform(string $html, int $columns = 12): string
    {
        $driver = self::getDriver();
        if ($columns !== 12) {
            return $driver->transformWithColumns($html, $columns);
        }
        return $driver->transform($html);
    }

    /**
     * Transform Inky HTML and inline CSS from <style> blocks.
     */
    public static function transformInline(string $html): string
    {
        return self::getDriver()->transformInline($html);
    }

    /**
     * Merge data into the template, then transform it and inline CSS from
     * <style> blocks. For layouts, includes and the framework CSS, use build().
     *
     * @param array<string, mixed>|string $data Merge variables, or a JSON object as a string
     *
     * @throws \RuntimeException when the data is not valid JSON, or the template cannot be parsed or rendered
     */
    public static function transformWithData(string $html, array|string $data): string
    {
        if (is_array($data)) {
            $data = $data === [] ? '{}' : json_encode($data, JSON_THROW_ON_ERROR);
        }

        return self::getDriver()->transformWithData($html, $data);
    }

    /**
     * Transform Inky HTML into hybrid output: fluid divs, with ghost tables
     * for Outlook.
     */
    public static function transformHybrid(string $html): string
    {
        return self::getDriver()->transformHybrid($html);
    }

    /**
     * Convert HTML to plain text, for the text part of a multipart email.
     */
    public static function toPlainText(string $html): string
    {
        return self::getDriver()->toPlainText($html);
    }

    /**
     * Migrate v1 Inky syntax to v2.
     */
    public static function migrate(string $html): string
    {
        return self::getDriver()->migrate($html);
    }

    /**
     * Migrate v1 syntax and return detailed results.
     *
     * A note is something migrate left for you to look at, such as a plain
     * <blockquote>, which is a component in v2.
     *
     * @return array{html: string, changes: string[], notes: string[]}
     */
    public static function migrateWithDetails(string $html): array
    {
        return self::getDriver()->migrateWithDetails($html);
    }

    /**
     * Validate an Inky template and return diagnostics.
     *
     * Options: disable (list of rule ids to turn off, see rules()), fragment
     * (true when the template is a part of an email: the rules for a whole
     * email are skipped), columns (12).
     *
     * @param array{disable?: string[], fragment?: bool, columns?: int} $options
     * @return array<array{severity: string, rule: string, message: string, line?: int, column?: int, element?: string, fix?: string}>
     * @throws \InvalidArgumentException when an option is not valid (an unknown rule id)
     */
    public static function validate(string $html, array $options = []): array
    {
        if ($options === []) {
            return self::getDriver()->validate($html);
        }

        $envelope = self::getDriver()->validateWithOptions($html, json_encode([
            'disable' => array_values($options['disable'] ?? []),
            'fragment' => (bool) ($options['fragment'] ?? false),
            'columns' => (int) ($options['columns'] ?? 12),
        ], JSON_THROW_ON_ERROR));

        if (($envelope['ok'] ?? false) !== true) {
            throw new \InvalidArgumentException($envelope['error'] ?? 'invalid validate options');
        }

        return $envelope['diagnostics'];
    }

    /**
     * The Inky components: what each is for, its attributes and an example.
     *
     * `since` is "v2" for a tag Inky v1 does not have; `html_element` is true
     * for a tag that is also a standard HTML element (wrap a plain one in
     * <raw>); `aliases` are other names Inky accepts for the tag.
     *
     * @return array<array{tag: string, summary: string, since: string, aliases: string[], html_element: bool, attributes: array<array{name: string, default?: string, description: string}>, example: string}>
     */
    public static function components(): array
    {
        return self::getDriver()->components();
    }

    /**
     * The validation rules: what each checks and how to fix it.
     *
     * @return array<array{id: string, severity: string, stage: string, summary: string, fix: string, whole_email: bool}>
     */
    public static function rules(): array
    {
        return self::getDriver()->rules();
    }

    /**
     * The variables of the stylesheet that the `variables` option of build()
     * can set, in the order of the stylesheet. `default` is a value, or an
     * expression that names other variables.
     *
     * @return array<array{name: string, default: string, group: string, description?: string}>
     */
    public static function variables(): array
    {
        return self::getDriver()->variables();
    }

    /**
     * Get the Inky engine version.
     */
    public static function version(): string
    {
        return self::getDriver()->version();
    }

    /**
     * Run the full build pipeline: layouts, includes, custom components,
     * data merge, framework SCSS, component transform, CSS inlining, and
     * output cleanup — identical to `inky build`.
     *
     * Options: inline_css (true), framework_css (true, or "components" for
     * the component styles without the page and typography rules, or false),
     * variables (theme variables for the stylesheet, such as
     * ['primary-color' => '#F97318']), fragment (false; true when the template
     * is a part of an email, so the result has no page around it),
     * components_dir ("components"), columns (12), hybrid (false),
     * bulletproof_buttons (false), plain_text (false), data (array of merge
     * variables).
     *
     * @param array<string, mixed> $options
     * @throws BuildException on pipeline failure (warnings attached)
     */
    public static function build(string $html, ?string $basePath = null, array $options = []): BuildResult
    {
        if (($options['data'] ?? null) === []) {
            $options['data'] = new \stdClass();
        }

        $envelope = self::getDriver()->build(
            $html,
            $basePath,
            $options === [] ? '{}' : json_encode($options, JSON_THROW_ON_ERROR),
        );

        $warnings = $envelope['warnings'] ?? [];
        if (($envelope['ok'] ?? false) !== true) {
            throw new BuildException($envelope['error'] ?? 'unknown build error', $warnings);
        }

        return new BuildResult(
            $envelope['html'],
            $envelope['text'] ?? null,
            $warnings,
            $envelope['components'] ?? [],
            $envelope['css'] ?? null,
        );
    }

    /**
     * Get the active driver, auto-detecting if needed.
     */
    public static function getDriver(): DriverInterface
    {
        if (self::$driver !== null) {
            return self::$driver;
        }

        $reason = FfiDriver::whyUnavailable();
        if ($reason !== null) {
            throw new RuntimeException(
                $reason . ' See https://www.foundationcss.com/inky for setup instructions.'
            );
        }

        self::$driver = new FfiDriver();

        return self::$driver;
    }

    /**
     * Set a custom driver instance.
     */
    public static function setDriver(DriverInterface $driver): void
    {
        self::$driver = $driver;
    }

    /**
     * Reset the driver (useful for testing).
     */
    public static function resetDriver(): void
    {
        self::$driver = null;
    }
}

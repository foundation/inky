# frozen_string_literal: true

require "fiddle"
require "fiddle/import"
require "json"

# Inky — Transform email templates into email-safe HTML.
#
# Powered by Rust via Fiddle FFI.
module Inky
  VERSION = "2.0.0-beta.13"

  # Raised when the native inky library reports an error.
  class Error < StandardError; end

  # Raised when the full build pipeline fails.
  class BuildError < Error
    # @return [Array<String>] Non-fatal notes collected before the failure.
    attr_reader :warnings

    def initialize(message, warnings = [])
      super(message)
      @warnings = warnings
    end
  end

  # Result of a full pipeline build.
  # +components+ lists the components the template used, in the order they
  # first appear: hashes with :tag, :count and :html_element (the tag is also
  # a standard HTML element, which Inky took over).
  # +css+ is the CSS that inlining left over (media queries, dark mode), when
  # the option separate_css is on; the HTML then has no <style> block.
  BuildResult = Struct.new(:html, :text, :warnings, :components, :css, keyword_init: true)

  module Native
    extend Fiddle::Importer

    LIB_NAMES = case RUBY_PLATFORM
                when /darwin/  then ["libinky.dylib"]
                when /mingw|mswin/ then ["inky.dll"]
                else ["libinky.so"]
                end

    def self.find_library
      name = LIB_NAMES.first
      candidates = [
        # Development: cargo build output
        File.join(__dir__, "..", "..", "..", "target", "release", name),
        File.join(__dir__, "..", "..", "..", "target", "debug", name),
        # Bundled with gem
        File.join(__dir__, name),
        # System paths
        File.join("/usr/local/lib", name),
        File.join("/usr/lib", name),
      ]

      candidates.each do |path|
        resolved = File.expand_path(path)
        return resolved if File.exist?(resolved)
      end

      nil
    end

    lib_path = find_library
    raise "Could not find libinky shared library. Build it with: cargo build -p inky-ffi --release" unless lib_path

    dlload lib_path

    extern "char* inky_transform(const char*)"
    extern "char* inky_transform_with_columns(const char*, unsigned int)"
    extern "char* inky_transform_inline(const char*)"
    extern "char* inky_transform_with_data(const char*, const char*)"
    extern "char* inky_transform_hybrid(const char*)"
    extern "char* inky_to_plain_text(const char*)"
    extern "char* inky_migrate(const char*)"
    extern "char* inky_migrate_with_details(const char*)"
    extern "char* inky_validate(const char*)"
    extern "char* inky_validate_with_options(const char*, const char*)"
    extern "char* inky_components()"
    extern "char* inky_rules()"
    extern "char* inky_variables()"
    extern "char* inky_version()"
    extern "char* inky_build(const char*, const char*, const char*)"
    extern "char* inky_last_error()"
    extern "void inky_free(char*)"
  end

  # Copy and free a char* from libinky. nil for a null pointer.
  def self.take_string(ptr)
    return nil if ptr.null?

    begin
      ptr.to_s.force_encoding(Encoding::UTF_8)
    ensure
      Native.inky_free(ptr)
    end
  end
  private_class_method :take_string

  # Copy and free a char* result from libinky. A null pointer is a failure:
  # the error has the reason the library gives.
  def self.string_result(ptr)
    result = take_string(ptr)
    return result unless result.nil?

    raise Error, take_string(Native.inky_last_error) || "inky native call failed (null result)"
  end
  private_class_method :string_result

  def self.check_html!(html)
    raise TypeError, "html must be a String, got #{html.class}" unless html.is_a?(String)
  end
  private_class_method :check_html!

  # Transform Inky HTML into email-safe table markup.
  #
  # @param html [String] Inky template HTML
  # @param columns [Integer] Number of grid columns (default: 12)
  # @return [String] Transformed HTML
  def self.transform(html, columns: 12)
    check_html!(html)
    ptr = if columns != 12
            Native.inky_transform_with_columns(html, columns)
          else
            Native.inky_transform(html)
          end
    string_result(ptr)
  end

  # Transform Inky HTML and inline CSS from <style> blocks.
  #
  # @param html [String] Inky template HTML with <style> blocks
  # @return [String] Transformed HTML with CSS inlined
  def self.transform_inline(html)
    check_html!(html)
    string_result(Native.inky_transform_inline(html))
  end

  # Merge JSON data into a template, transform it and inline its CSS.
  #
  # @param html [String] Inky template HTML with MiniJinja tags such as {{ name }}
  # @param data_json [String] The data as a JSON string
  # @return [String] Transformed HTML with the data merged in and CSS inlined
  # @raise [Inky::Error] The data is not valid JSON, or the template has a
  #   syntax error. The message is the reason.
  def self.transform_with_data(html, data_json)
    check_html!(html)
    raise TypeError, "data_json must be a String, got #{data_json.class}" unless data_json.is_a?(String)

    string_result(Native.inky_transform_with_data(html, data_json))
  end

  # Transform Inky HTML into hybrid output (divs, with ghost tables for Outlook).
  #
  # @param html [String] Inky template HTML
  # @return [String] Transformed HTML
  def self.transform_hybrid(html)
    check_html!(html)
    string_result(Native.inky_transform_hybrid(html))
  end

  # Convert HTML to plain text, for the text part of a multipart email.
  #
  # @param html [String] Inky template HTML, or HTML that is already transformed
  # @return [String] Plain text
  def self.to_plain_text(html)
    check_html!(html)
    string_result(Native.inky_to_plain_text(html))
  end

  # Migrate v1 Inky syntax to v2.
  #
  # @param html [String] v1 Inky template HTML
  # @return [String] Migrated v2 HTML
  def self.migrate(html)
    check_html!(html)
    string_result(Native.inky_migrate(html))
  end

  # Migrate v1 syntax and return detailed results.
  #
  # @param html [String] v1 Inky template HTML
  # @return [Hash] Hash with :html, :changes and :notes keys. A note is
  #   something migrate left for you to look at, such as a plain
  #   <blockquote>, which is a component in v2.
  def self.migrate_with_details(html)
    check_html!(html)
    json = string_result(Native.inky_migrate_with_details(html))
    JSON.parse(json, symbolize_names: true)
  end

  # Validate an Inky template and return diagnostics.
  #
  # @param html [String] Inky template HTML
  # @param disable [Array<String>] Rule ids to turn off (see Inky.rules)
  # @param fragment [Boolean] The template is a part of an email: the rules
  #   for a whole email are skipped
  # @param columns [Integer] Number of grid columns (default: 12)
  # @return [Array<Hash>] Array of hashes with :severity, :rule and :message,
  #   and where they are known :line, :column, :element and :fix
  # @raise [ArgumentError] if an option is not valid (an unknown rule id)
  def self.validate(html, disable: [], fragment: false, columns: 12)
    check_html!(html)
    options = JSON.generate(disable: Array(disable), fragment: fragment ? true : false, columns: columns)
    json = string_result(Native.inky_validate_with_options(html, options))
    envelope = JSON.parse(json, symbolize_names: true)
    raise ArgumentError, envelope[:error] || "invalid validate options" unless envelope[:ok]

    envelope[:diagnostics]
  end

  # The Inky components: what each is for, its attributes and an example.
  #
  # @return [Array<Hash>] Array of hashes with :tag, :summary, :since ("v1"
  #   or "v2"), :aliases, :html_element (the tag is also a standard HTML
  #   element; wrap a plain one in <raw>), :attributes and :example
  def self.components
    JSON.parse(string_result(Native.inky_components()), symbolize_names: true)
  end

  # The validation rules: what each checks and how to fix it.
  #
  # @return [Array<Hash>] Array of hashes with :id, :severity, :stage,
  #   :summary, :fix and :whole_email (skipped for a fragment)
  def self.rules
    JSON.parse(string_result(Native.inky_rules()), symbolize_names: true)
  end

  # The variables of the stylesheet that the variables option of Inky.build
  # can set.
  #
  # @return [Array<Hash>] Array of hashes with :name, :default (a value, or
  #   an expression that names other variables), :group and, for some,
  #   :description
  def self.variables
    JSON.parse(string_result(Native.inky_variables()), symbolize_names: true)
  end

  # Get the Inky engine version.
  #
  # @return [String] Version string
  def self.version
    string_result(Native.inky_version())
  end

  # Run the full build pipeline: layouts, includes, custom components,
  # data merge, framework SCSS, component transform, CSS inlining, and
  # output cleanup — identical to `inky build`.
  #
  # @param html [String] Inky template HTML
  # @param base_path [String, nil] Directory used to resolve layouts,
  #   includes, custom components, and linked SCSS/CSS
  # @param options [Hash] inline_css, framework_css (true, false, or
  #   "components" for the component styles without the page and typography
  #   rules), variables (Hash of theme variables for the stylesheet, such as
  #   { "primary-color" => "#F97318" }), fragment (the template is a part of
  #   an email, so the result has no page around it), components_dir,
  #   columns, hybrid, bulletproof_buttons, plain_text, separate_css (give
  #   the leftover CSS as BuildResult#css, not in the HTML), trim_css (leave
  #   out the rules for classes the email does not use), data (Hash of
  #   merge variables). An option that Inky does not know is a warning.
  # @return [BuildResult]
  # @raise [BuildError] if the pipeline fails; carries #warnings
  def self.build(html, base_path: nil, **options)
    check_html!(html)
    options_json = JSON.generate(options)

    json = string_result(Native.inky_build(html, base_path, options_json))
    envelope = JSON.parse(json, symbolize_names: true)

    warnings = envelope[:warnings] || []
    unless envelope[:ok]
      raise BuildError.new(envelope[:error] || "unknown build error", warnings)
    end

    BuildResult.new(
      html: envelope[:html],
      text: envelope[:text],
      warnings: warnings,
      components: envelope[:components] || [],
      css: envelope[:css]
    )
  end
end

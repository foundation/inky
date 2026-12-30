# Tests for the Inky Ruby gem.
# Run: ruby test.rb (after building libinky with `cargo build -p inky-ffi --release`)

require_relative "lib/inky"

$passed = 0
$failed = 0

def assert_true(name, condition, detail = nil)
  if condition
    $passed += 1
  else
    $failed += 1
    puts "  FAIL: #{name}"
    puts "        #{detail}" if detail
  end
end

def assert_equal(name, actual, expected)
  if actual == expected
    $passed += 1
  else
    $failed += 1
    puts "  FAIL: #{name}"
    puts "    expected: #{expected}"
    puts "    got:      #{actual}"
  end
end

# --- transform ---

puts "transform:"

result = Inky.transform('<button href="#">Click</button>')
assert_true "button produces table", result.include?('class="button"')
assert_true "button has href", result.include?('href="#"')
assert_true "button has role=presentation", result.include?('role="presentation"')

result = Inky.transform("<container><row><column>Content</column></row></container>")
assert_true "full layout transforms", result.include?('class="container"')
assert_true "row transforms", result.include?('class="row"')
assert_true "column transforms", result.include?("columns")

result = Inky.transform('<button href="#" size="small" color="alert">Click</button>')
assert_true "v2 size attribute becomes class", result.include?("small")
assert_true "v2 color attribute becomes class", result.include?("alert")

result = Inky.transform('<spacer height="20"></spacer>')
assert_true "spacer with v2 height", result.include?('height="20"')

result = Inky.transform("<divider></divider>")
assert_true "divider transforms", result.include?('class="divider"')

result = Inky.transform('<image src="hero.jpg" alt="Hero" width="600">')
assert_true "image transforms to img", result.include?("<img")
assert_true "image has width", result.include?('width="600"')

result = Inky.transform("<outlook><p>MSO only</p></outlook>")
assert_true "outlook conditional", result.include?("<!--[if mso]>")

result = Inky.transform("<not-outlook><p>Modern</p></not-outlook>")
assert_true "not-outlook conditional", result.include?("<!--[if !mso]><!-->")

# --- transform_inline ---

puts "transform_inline:"

result = Inky.transform_inline(
  '<html><head><style>.button { background: red; }</style></head>' \
  '<body><button href="#">Click</button></body></html>'
)
assert_true "inlines CSS", result.include?("background")
assert_true "transforms components", result.include?('role="presentation"')

# --- transform with columns ---

puts "transform with columns:"

result = Inky.transform("<column>Content</column>", columns: 16)
assert_true "custom column count", result.include?("small-16") || result.include?("large-16")

# --- migrate ---

puts "migrate:"

result = Inky.migrate('<columns large="6" small="12">Content</columns>')
assert_equal "columns to column", result, '<column lg="6" sm="12">Content</column>'

result = Inky.migrate("<h-line></h-line>")
assert_equal "h-line to divider", result, "<divider></divider>"

result = Inky.migrate('<spacer size="16"></spacer>')
assert_equal "spacer size to height", result, '<spacer height="16"></spacer>'

# --- migrate_with_details ---

puts "migrate_with_details:"

result = Inky.migrate_with_details('<columns large="6">Content</columns>')
assert_true "returns hash", result.is_a?(Hash)
assert_true "has html field", result.key?(:html)
assert_true "has changes array", result.key?(:changes) && result[:changes].is_a?(Array)
assert_true "reports changes", result[:changes].length > 0
assert_true "html is migrated", result[:html].include?("<column")

# --- validate ---

puts "validate:"

result = Inky.validate("<button>No href</button>")
assert_true "returns array", result.is_a?(Array)
rules = result.map { |d| d[:rule] }
assert_true "finds button href issue", rules.include?("button-no-href")

result = Inky.validate('<img src="test.jpg">')
rules = result.map { |d| d[:rule] }
assert_true "finds missing alt", rules.include?("missing-alt")

result = Inky.validate('<container><button href="#">OK</button></container>')
errors = result.select { |d| d[:severity] == "error" }
assert_true "valid template has no errors", errors.length == 0

# --- version ---

puts "version:"

v = Inky.version
assert_true "returns a string", v.is_a?(String)
assert_true "looks like semver", v.count(".") >= 2
assert_true "is 2.x", v.start_with?("2.")

# --- build (full pipeline) ---
require "json"
require "tmpdir"

result = Inky.build('<button href="https://x.dev">Go</button>', framework_css: false, inline_css: false)
raise "html missing button class" unless result.html.include?('class="button"')
raise "warnings not empty" unless result.warnings == []
raise "text should be nil" unless result.text.nil?
puts "build basic ok"

result = Inky.build('<p>Hi {{ name }}</p>', framework_css: false, inline_css: false,
                    plain_text: true, data: { name: "Joe" })
raise "merge failed" unless result.html.include?("Hi Joe")
raise "text merge failed" unless result.text.include?("Hi Joe")
puts "build data+text ok"

Dir.mktmpdir("inky-rb-build-") do |tmp|
  File.write(File.join(tmp, "layout.html"), "<html><body><yield /></body></html>")
  result = Inky.build('<layout src="layout.html"><p>inner</p></layout>', base_path: tmp,
                      framework_css: false, inline_css: false)
  raise "layout not applied" unless result.html.include?("<p>inner</p>") && result.html.include?("<body>")
  puts "build layout ok"

  begin
    Inky.build('<layout src="nope.html"><p>x</p></layout>', base_path: tmp, framework_css: false)
    raise "FAIL: expected Inky::BuildError"
  rescue Inky::BuildError => e
    raise "wrong message: #{e.message}" unless e.message.start_with?("Failed to load layout 'nope.html'")
    raise "warnings missing" unless e.warnings.is_a?(Array)
    puts "build error ok"
  end
end

assert_true "BuildError inherits Error", Inky::BuildError.ancestors.include?(Inky::Error)

result = Inky.build("<callout>A</callout><callout>B</callout><blockquote>Q</blockquote>",
                    framework_css: false, inline_css: false)
assert_equal "build: counts the components used", result.components[0],
             { tag: "callout", count: 2, html_element: false }
assert_true "build: marks a taken-over HTML tag",
            result.components[1][:tag] == "blockquote" && result.components[1][:html_element]

result = Inky.build('<p>Hi</p><button href="https://x.dev">Go</button>',
                    framework_css: "components", fragment: true,
                    variables: { "primary-color" => "#F97318" })
assert_true "build fragment: no page around it", !result.html.include?("<html") && !result.html.include?("<body")
assert_true "build fragment: plain HTML stays as written", result.html.start_with?("<p>Hi</p>")
assert_true "build fragment: theme variable is used", result.html.downcase.include?("background:#f97318")

# --- validate options, components, rules ---

puts "validate options:"

alt = Inky.validate(%(<container>\n<img src="a.jpg" width="10">\n</container>)).find { |d| d[:rule] == "missing-alt" }
assert_true "validate gives the place", alt[:line] == 2 && alt[:column] == 1, alt.inspect
assert_true "validate gives the element and the fix", alt[:element].start_with?("<img") && alt[:fix].include?("alt")

html = '<callout><img src="a.jpg" width="10"></callout>'
rules = Inky.validate(html).map { |d| d[:rule] }
assert_true "a whole email needs a container", rules.include?("missing-container")
rules = Inky.validate(html, fragment: true, disable: ["missing-alt"]).map { |d| d[:rule] }
assert_true "fragment skips the whole-email rules", !rules.include?("missing-container")
assert_true "disable turns a rule off", !rules.include?("missing-alt")

begin
  Inky.validate("<p>x</p>", disable: ["nope"])
  assert_true "an unknown rule is an error", false
rescue ArgumentError => e
  assert_true "an unknown rule is an error", e.message.include?("nope")
end

by_tag = Inky.components.to_h { |c| [c[:tag], c] }
assert_true "lists the components", by_tag.size > 20
assert_true "marks a tag that is also HTML", by_tag["button"][:html_element] == true
assert_true "lists other names", by_tag["preheader"][:aliases].include?("preview")

by_id = Inky.rules.to_h { |r| [r[:id], r] }
assert_true "lists the rules", by_id["missing-alt"][:severity] == "warning"

by_name = Inky.variables.to_h { |v| [v[:name], v] }
assert_true "lists the variables", by_name["primary-color"][:default] == "#1a73b5" && by_name["primary-color"][:group] == "Global"
assert_true "says what a dark variable colors", by_name["dark-font-color"][:description] == "The color of text."

badge = '<p>Hello <badge color="#136933">ok</badge></p>'
together = Inky.build(badge, fragment: true, framework_css: "components")
assert_true "a build has no css unless asked", together.css.nil? && together.html.include?("<style")
apart = Inky.build(badge, fragment: true, framework_css: "components", separate_css: true)
assert_true "separate_css gives the CSS apart from the HTML", !apart.html.include?("<style") && apart.css.include?("@media")
trimmed = Inky.build(badge, fragment: true, framework_css: "components", separate_css: true, trim_css: true)
assert_true "trim_css leaves out the unused rules", trimmed.css == "" && trimmed.html == apart.html
typo = Inky.build(badge, fragment: true, framework_css: "components", framwork_css: "none", dark_mode: false)
assert_true "an unknown build option is a warning", typo.warnings.size == 2 &&
  typo.warnings.include?("Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored.")
own = Inky.build('<callout>Note</callout><table class="details"><tr><td>Total</td></tr></table>',
                 fragment: true, framework_css: "components")
assert_true "the author's own table gets no component styles", own.html.include?('<table class="details">')
found = Inky.validate('<badge color="success">ok</badge>', fragment: true).map { |d| d[:rule] }
assert_true "a color that is not a color is reported", found.include?("invalid-color")

details = Inky.migrate_with_details("<columns><blockquote>Q</blockquote></columns>")
assert_true "migrate notes a taken-over tag", details[:notes].size == 1 && details[:notes][0].include?("<blockquote>")

begin
  raise Inky::BuildError, "x"
rescue Inky::BuildError => e
  assert_true "BuildError two-arg raise message", e.message == "x"
end

# --- transform_with_data, transform_hybrid, to_plain_text ---

puts "data merge, hybrid and plain text:"

result = Inky.transform_with_data(
  '<button href="{{ url }}">{{ text }}</button>',
  '{"url": "https://example.com", "text": "Click"}'
)
assert_true "data merge fills the link", result.include?('href="https://example.com"')
assert_true "data merge fills the text", result.include?("Click")
assert_true "data merge leaves no blanks", !result.include?("{{")

[
  ["bad data is an error with the reason", "<p>{{ name }}</p>", "{not json", "Invalid data JSON:"],
  ["a bad template is an error with the reason", "<p>{% if %}</p>", "{}", "Template parse error:"],
].each do |name, html, data, reason|
  begin
    Inky.transform_with_data(html, data)
    assert_true name, false
  rescue Inky::Error => e
    assert_true name, e.message.start_with?(reason), e.message
  end
end

result = Inky.transform_hybrid("<container><row><column>Content</column></row></container>")
assert_true "hybrid has ghost tables for Outlook", result.include?("<!--[if mso]>")
assert_true "hybrid keeps the content", result.include?("Content")

result = Inky.to_plain_text('<h1>Welcome</h1><p>Hello <a href="https://example.com">there</a></p>')
assert_true "plain text keeps the words and the link", result.include?("Hello there (https://example.com)")
assert_true "plain text has no tags", !result.include?("<")

# --- text encoding ---

puts "encoding:"

result = Inky.transform("<p>Caf\u00e9</p>")
assert_equal "a result is UTF-8 text", result.encoding, Encoding::UTF_8
assert_true "a result joins with other text", ("\u00fc " + result).include?("Caf\u00e9")

# --- Summary ---

puts
if $failed == 0
  puts "All #{$passed} tests passed."
else
  puts "#{$passed} passed, #{$failed} failed."
  exit 1
end

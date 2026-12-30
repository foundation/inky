"""
Tests for the Inky Python package.
Run: python3 test.py (after building libinky with `cargo build -p inky-ffi --release`)
"""

import sys
import os

# Add src to path for development
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "src"))

from inky import transform, transform_inline, migrate, migrate_with_details, validate, version

passed = 0
failed = 0


def assert_true(name, condition, detail=""):
    global passed, failed
    if condition:
        passed += 1
    else:
        failed += 1
        print(f"  FAIL: {name}")
        if detail:
            print(f"        {detail}")


def assert_equal(name, actual, expected):
    global passed, failed
    if actual == expected:
        passed += 1
    else:
        failed += 1
        print(f"  FAIL: {name}")
        print(f"    expected: {expected}")
        print(f"    got:      {actual}")


# --- transform ---

print("transform:")

result = transform('<button href="#">Click</button>')
assert_true("button produces table", 'class="button"' in result)
assert_true("button has href", 'href="#"' in result)
assert_true("button has role=presentation", 'role="presentation"' in result)

result = transform("<container><row><column>Content</column></row></container>")
assert_true("full layout transforms", 'class="container"' in result)
assert_true("row transforms", 'class="row"' in result)
assert_true("column transforms", "columns" in result)

result = transform('<button href="#" size="small" color="alert">Click</button>')
assert_true("v2 size attribute becomes class", "small" in result)
assert_true("v2 color attribute becomes class", "alert" in result)

result = transform('<spacer height="20"></spacer>')
assert_true("spacer with v2 height", 'height="20"' in result)

result = transform("<divider></divider>")
assert_true("divider transforms", 'class="divider"' in result)

result = transform('<image src="hero.jpg" alt="Hero" width="600">')
assert_true("image transforms to img", "<img" in result)
assert_true("image has width", 'width="600"' in result)

result = transform("<outlook><p>MSO only</p></outlook>")
assert_true("outlook conditional", "<!--[if mso]>" in result)

result = transform("<not-outlook><p>Modern</p></not-outlook>")
assert_true("not-outlook conditional", "<!--[if !mso]><!-->" in result)

# --- transformInline ---

print("transformInline:")

result = transform_inline(
    '<html><head><style>.button { background: red; }</style></head>'
    '<body><button href="#">Click</button></body></html>'
)
assert_true("inlines CSS", "background" in result)
assert_true("transforms components", 'role="presentation"' in result)

# --- transform with columns ---

print("transform with columns:")

result = transform("<column>Content</column>", columns=16)
assert_true("custom column count", "small-16" in result or "large-16" in result)

# --- migrate ---

print("migrate:")

result = migrate('<columns large="6" small="12">Content</columns>')
assert_equal("columns to column", result, '<column lg="6" sm="12">Content</column>')

result = migrate("<h-line></h-line>")
assert_equal("h-line to divider", result, "<divider></divider>")

result = migrate('<spacer size="16"></spacer>')
assert_equal("spacer size to height", result, '<spacer height="16"></spacer>')

# --- migrate_with_details ---

print("migrate_with_details:")

result = migrate_with_details('<columns large="6">Content</columns>')
assert_true("returns dict", isinstance(result, dict))
assert_true("has html field", "html" in result)
assert_true("has changes list", "changes" in result and isinstance(result["changes"], list))
assert_true("reports changes", len(result["changes"]) > 0)
assert_true("html is migrated", "<column" in result["html"])

# --- validate ---

print("validate:")

result = validate("<button>No href</button>")
assert_true("returns list", isinstance(result, list))
rules = [d["rule"] for d in result]
assert_true("finds button href issue", "button-no-href" in rules)

result = validate('<img src="test.jpg">')
rules = [d["rule"] for d in result]
assert_true("finds missing alt", "missing-alt" in rules)

result = validate('<container><button href="#">OK</button></container>')
errors = [d for d in result if d["severity"] == "error"]
assert_true("valid template has no errors", len(errors) == 0)

# --- version ---

print("version:")

v = version()
assert_true("returns a string", isinstance(v, str))
assert_true("looks like semver", v.count(".") >= 2)
assert_true("is 2.x", v.startswith("2."))

# --- build (full pipeline) ---
import json, os, tempfile
import inky

result = inky.build('<button href="https://x.dev">Go</button>', framework_css=False, inline_css=False)
assert_true("build basic: html has button class", 'class="button"' in result.html)
assert_true("build basic: warnings empty", result.warnings == [])
assert_true("build basic: text is None", result.text is None)
print("build basic ok")

result = inky.build('<p>Hi {{ name }}</p>', framework_css=False, inline_css=False,
                    plain_text=True, data={"name": "Joe"})
assert_true("build data+text: html merged", 'Hi Joe' in result.html)
assert_true("build data+text: text merged", 'Hi Joe' in result.text)
print("build data+text ok")

tmp = tempfile.mkdtemp(prefix="inky-py-build-")
with open(os.path.join(tmp, "layout.html"), "w") as f:
    f.write("<html><body><yield /></body></html>")
result = inky.build('<layout src="layout.html"><p>inner</p></layout>', base_path=tmp,
                    framework_css=False, inline_css=False)
assert_true("build layout: inner content and body present",
            '<p>inner</p>' in result.html and '<body>' in result.html)
print("build layout ok")

try:
    inky.build('<layout src="nope.html"><p>x</p></layout>', base_path=tmp, framework_css=False)
    raise SystemExit("FAIL: expected InkyBuildError")
except inky.InkyBuildError as e:
    assert_true("build error: message", str(e).startswith("Failed to load layout 'nope.html'"))
    assert_true("build error: warnings is list", isinstance(e.warnings, list))
    print("build error ok")

assert_true("InkyBuildError inherits InkyError", issubclass(inky.InkyBuildError, inky.InkyError))

result = inky.build('<callout>A</callout><callout>B</callout><blockquote>Q</blockquote>',
                    framework_css=False, inline_css=False)
assert_equal("build: counts the components used", result.components[0],
             {"tag": "callout", "count": 2, "html_element": False})
assert_true("build: marks a taken-over HTML tag",
            result.components[1]["tag"] == "blockquote" and result.components[1]["html_element"])

result = inky.build('<p>Hi</p><button href="https://x.dev">Go</button>',
                    framework_css="components", fragment=True,
                    variables={"primary-color": "#F97318"})
assert_true("build fragment: no page around it", "<html" not in result.html and "<body" not in result.html)
assert_true("build fragment: plain HTML stays as written", result.html.startswith("<p>Hi</p>"))
assert_true("build fragment: theme variable is used", "background:#f97318" in result.html.lower())

# --- validate options, components, rules ---

print("validate options:")

alt = next(d for d in inky.validate('<container>\n<img src="a.jpg" width="10">\n</container>')
           if d["rule"] == "missing-alt")
assert_true("validate gives the place", alt["line"] == 2 and alt["column"] == 1, str(alt))
assert_true("validate gives the element and the fix", alt["element"].startswith("<img") and "alt" in alt["fix"])

html = '<callout><img src="a.jpg" width="10"></callout>'
rules = [d["rule"] for d in inky.validate(html)]
assert_true("a whole email needs a container", "missing-container" in rules)
rules = [d["rule"] for d in inky.validate(html, fragment=True, disable=["missing-alt"])]
assert_true("fragment skips the whole-email rules", "missing-container" not in rules)
assert_true("disable turns a rule off", "missing-alt" not in rules)

try:
    inky.validate("<p>x</p>", disable=["nope"])
    assert_true("an unknown rule is an error", False)
except ValueError as e:
    assert_true("an unknown rule is an error", "nope" in str(e))

by_tag = {c["tag"]: c for c in inky.components()}
assert_true("lists the components", len(by_tag) > 20)
assert_true("marks a tag that is also HTML", by_tag["button"]["html_element"] is True)
assert_true("lists other names", "preview" in by_tag["preheader"]["aliases"])

by_id = {r["id"]: r for r in inky.rules()}
assert_true("lists the rules", by_id["missing-alt"]["severity"] == "warning")

by_name = {v["name"]: v for v in inky.variables()}
assert_true("lists the variables", by_name["primary-color"]["default"] == "#1a73b5" and by_name["primary-color"]["group"] == "Global")
assert_true("says what a dark variable colors", by_name["dark-font-color"].get("description") == "The color of text.")

badge = '<p>Hello <badge color="#136933">ok</badge></p>'
together = inky.build(badge, fragment=True, framework_css="components")
assert_true("a build has no css unless asked", together.css is None and "<style" in together.html)
apart = inky.build(badge, fragment=True, framework_css="components", separate_css=True)
assert_true("separate_css gives the CSS apart from the HTML", "<style" not in apart.html and "@media" in apart.css)
trimmed = inky.build(badge, fragment=True, framework_css="components", separate_css=True, trim_css=True)
assert_true("trim_css leaves out the unused rules", trimmed.css == "" and trimmed.html == apart.html)
typo = inky.build(badge, fragment=True, framework_css="components", framwork_css="none", dark_mode=False)
assert_true("an unknown build option is a warning", len(typo.warnings) == 2
            and "Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored." in typo.warnings)
own = inky.build('<callout>Note</callout><table class="details"><tr><td>Total</td></tr></table>',
                 fragment=True, framework_css="components")
assert_true("the author's own table gets no component styles", '<table class="details">' in own.html)
found = [d["rule"] for d in inky.validate('<badge color="success">ok</badge>', fragment=True)]
assert_true("a color that is not a color is reported", "invalid-color" in found)

details = inky.migrate_with_details("<columns><blockquote>Q</blockquote></columns>")
assert_true("migrate notes a taken-over tag", len(details["notes"]) == 1 and "<blockquote>" in details["notes"][0])

# --- transform_with_data, transform_hybrid, to_plain_text ---

print("data merge, hybrid and plain text:")

result = inky.transform_with_data(
    '<button href="{{ url }}">{{ text }}</button>',
    '{"url": "https://example.com", "text": "Click"}',
)
assert_true("data merge fills the link", 'href="https://example.com"' in result)
assert_true("data merge fills the text", "Click" in result)
assert_true("data merge leaves no blanks", "{{" not in result)

for name, html, data, reason in [
    ("bad data is an error with the reason", "<p>{{ name }}</p>", "{not json", "Invalid data JSON:"),
    ("a bad template is an error with the reason", "<p>{% if %}</p>", "{}", "Template parse error:"),
]:
    try:
        inky.transform_with_data(html, data)
        assert_true(name, False)
    except inky.InkyError as e:
        assert_true(name, str(e).startswith(reason), str(e))

result = inky.transform_hybrid("<container><row><column>Content</column></row></container>")
assert_true("hybrid has ghost tables for Outlook", "<!--[if mso]>" in result)
assert_true("hybrid keeps the content", "Content" in result)

result = inky.to_plain_text('<h1>Welcome</h1><p>Hello <a href="https://example.com">there</a></p>')
assert_true("plain text keeps the words and the link", "Hello there (https://example.com)" in result)
assert_true("plain text has no tags", "<" not in result)

# --- Summary ---

print()
if failed == 0:
    print(f"All {passed} tests passed.")
else:
    print(f"{passed} passed, {failed} failed.")
    sys.exit(1)

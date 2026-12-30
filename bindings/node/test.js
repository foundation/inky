/**
 * Tests for the Inky Node.js package.
 * Run: node test.js (after building the WASM module with bin/build-node.sh)
 */

const {
  transform,
  transformInline,
  transformWithData,
  transformHybrid,
  toPlainText,
  migrate,
  migrateWithDetails,
  validate,
  components,
  componentsUsed,
  rules,
  variables,
  version,
  build,
} = require("./index");

let passed = 0;
let failed = 0;

function assert(name, condition, detail) {
  if (condition) {
    passed++;
  } else {
    failed++;
    console.error(`  FAIL: ${name}`);
    if (detail) console.error(`        ${detail}`);
  }
}

function assertEqual(name, actual, expected) {
  if (actual === expected) {
    passed++;
  } else {
    failed++;
    console.error(`  FAIL: ${name}`);
    console.error(`    expected: ${expected}`);
    console.error(`    got:      ${actual}`);
  }
}

// --- transform ---

console.log("transform:");

{
  const result = transform('<button href="#">Click</button>');
  assert("button produces table", result.includes('class="button"'));
  assert("button has href", result.includes('href="#"'));
  assert("button has role=presentation", result.includes('role="presentation"'));
}

{
  const result = transform("<container><row><column>Content</column></row></container>");
  assert("full layout transforms", result.includes('class="container"'));
  assert("row transforms", result.includes('class="row"'));
  assert("column transforms", result.includes("columns"));
}

{
  const result = transform('<button href="#" size="small" color="alert">Click</button>');
  assert("v2 size attribute becomes class", result.includes("small"));
  assert("v2 color attribute becomes class", result.includes("alert"));
}

{
  const result = transform("<spacer height=\"20\"></spacer>");
  assert("spacer with v2 height", result.includes('height="20"'));
}

{
  const result = transform("<divider></divider>");
  assert("divider transforms", result.includes('class="divider"'));
}

{
  const result = transform('<image src="hero.jpg" alt="Hero" width="600">');
  assert("image transforms to img", result.includes("<img"));
  assert("image has width", result.includes('width="600"'));
}

{
  const result = transform("<outlook><p>MSO only</p></outlook>");
  assert("outlook conditional", result.includes("<!--[if mso]>"));
}

{
  const result = transform("<not-outlook><p>Modern</p></not-outlook>");
  assert("not-outlook conditional", result.includes("<!--[if !mso]><!-->"));
}

// --- transformInline ---

console.log("transformInline:");

{
  const result = transformInline('<html><head><style>.button { background: red; }</style></head><body><button href="#">Click</button></body></html>');
  assert("inlines CSS", result.includes("background"));
  assert("transforms components", result.includes('role="presentation"'));
}

// --- transformWithData ---

console.log("transformWithData:");

{
  const template = '<button href="{{ url }}">{{ text }}</button>';
  const data = { url: "https://example.com", text: "Click" };

  const fromJson = transformWithData(template, JSON.stringify(data));
  assert("merges data from a JSON string", fromJson.includes('<a href="https://example.com">Click</a>'));

  const fromObject = transformWithData(template, data);
  assertEqual("accepts a plain object", fromObject, fromJson);
}

{
  // An email with its blanks not filled in must not come back as if it
  // were finished.
  const thrown = (fn) => {
    try {
      fn();
    } catch (e) {
      return e;
    }
    return null;
  };

  const badData = thrown(() => transformWithData("<p>Hi {{ name }}</p>", "{not json"));
  assert("data that is not JSON throws", badData instanceof Error, String(badData));
  assert("the error says the data is not JSON", /Invalid data JSON/.test(String(badData && badData.message)));

  const badTemplate = thrown(() => transformWithData("<p>{% if %}</p>", {}));
  assert("a template that does not parse throws", badTemplate instanceof Error, String(badTemplate));
}

// --- transformHybrid ---

console.log("transformHybrid:");

{
  const result = transformHybrid("<container><row><column>Hello</column></row></container>");
  assert("hybrid output uses divs", result.includes('<div class="container"'));
  assert("hybrid output has MSO ghost tables", result.includes("<!--[if mso]>"));
}

// --- toPlainText ---

console.log("toPlainText:");

{
  const result = toPlainText('<p>Hello <a href="https://example.com">world</a></p>');
  assertEqual("converts HTML to plain text", result, "Hello world (https://example.com)\n");
}

// --- package entry point ---

console.log("package entry point:");

{
  const pkg = require("./package.json");
  const entry = require(".");
  assertEqual("package is published under the foundation scope", pkg.name, "@foundation/inky");
  assert("main resolves to the documented API", typeof entry.transformInline === "function");
  for (const file of [pkg.main, pkg.types]) {
    assert(`${file} is in the published files`, pkg.files.includes(file));
  }
}

// --- transform with options ---

console.log("transform with options:");

{
  const result = transform("<column>Content</column>", { columns: 16 });
  assert("custom column count", result.includes("small-16") || result.includes("large-16"));
}

// --- migrate ---

console.log("migrate:");

{
  const result = migrate('<columns large="6" small="12">Content</columns>');
  assertEqual("columns to column", result, '<column lg="6" sm="12">Content</column>');
}

{
  const result = migrate("<h-line></h-line>");
  assertEqual("h-line to divider", result, "<divider></divider>");
}

{
  const result = migrate('<spacer size="16"></spacer>');
  assertEqual("spacer size to height", result, '<spacer height="16"></spacer>');
}

// --- migrateWithDetails ---

console.log("migrateWithDetails:");

{
  const result = migrateWithDetails('<columns large="6">Content</columns>');
  assert("returns object", typeof result === "object");
  assert("has html field", typeof result.html === "string");
  assert("has changes array", Array.isArray(result.changes));
  assert("reports changes", result.changes.length > 0);
  assert("html is migrated", result.html.includes("<column"));
}

// --- validate ---

console.log("validate:");

{
  const result = validate('<button>No href</button>');
  assert("returns array", Array.isArray(result));
  assert("finds button href issue", result.some(d => d.rule === "button-no-href"));
}

{
  const result = validate('<img src="test.jpg">');
  assert("finds missing alt", result.some(d => d.rule === "missing-alt"));
}

{
  const result = validate('<container><button href="#">OK</button></container>');
  const errors = result.filter(d => d.severity === "error");
  assert("valid template has no errors", errors.length === 0);
}

{
  const result = validate('<container>\n<img src="test.jpg" width="10">\n</container>');
  const alt = result.find(d => d.rule === "missing-alt");
  assert("gives the line", alt.line === 2, JSON.stringify(alt));
  assert("gives the column", alt.column === 1);
  assert("gives the element", alt.element.startsWith("<img"));
  assert("gives the fix", alt.fix.includes("alt"));
}

{
  const html = '<callout><img src="test.jpg" width="10"></callout>';
  const all = validate(html).map(d => d.rule);
  assert("a whole email needs a container", all.includes("missing-container"));
  const some = validate(html, { fragment: true, disable: ["missing-alt"] }).map(d => d.rule);
  assert("fragment skips the whole-email rules", !some.includes("missing-container"));
  assert("disable turns a rule off", !some.includes("missing-alt"));
}

{
  let message = "";
  try {
    validate("<p>x</p>", { disable: ["nope"] });
  } catch (e) {
    message = e.message;
  }
  assert("an unknown rule is an error", message.includes("nope"), message);
}

{
  const result = validate('<calout>Hi</calout>', { fragment: true });
  const unknown = result.find(d => d.rule === "unknown-tag");
  assert("finds a misspelled tag", unknown && unknown.fix === "Did you mean <callout>?");
}

// --- components and rules ---

console.log("components:");

{
  const list = components();
  const button = list.find(c => c.tag === "button");
  assert("lists the components", list.length > 20);
  assert("marks a tag that is also HTML", button.html_element === true);
  assert("lists attributes", button.attributes.some(a => a.name === "href"));
  assert("has an example", button.example.includes("<button"));
  const preheader = list.find(c => c.tag === "preheader");
  assert("lists other names", preheader.aliases.includes("preview"));
}

{
  // An option of the wrong type must not be ignored: the rule would stay on
  for (const [name, options] of [
    ["disable as a string", { disable: "missing-alt" }],
    ["disable with a number", { disable: [1] }],
    ["columns as text", { columns: "wide" }],
  ]) {
    let message = null;
    try {
      validate("<p>x</p>", options);
    } catch (e) {
      message = e.message;
    }
    assert(`validate refuses ${name}`, message !== null);
  }
}

{
  const used = componentsUsed('<callout>A</callout><callout>B</callout><blockquote>Q</blockquote>');
  assert("counts the components used", used[0].tag === "callout" && used[0].count === 2);
  assert("marks a taken-over HTML tag", used[1].tag === "blockquote" && used[1].html_element);
}

{
  const list = rules();
  const alt = list.find(r => r.id === "missing-alt");
  assert("lists the rules", alt && alt.severity === "warning" && alt.fix.length > 0);
}

{
  const byName = Object.fromEntries(variables().map(v => [v.name, v]));
  assert("lists the variables", byName["primary-color"].default === "#1a73b5" && byName["primary-color"].group === "Global");
  assert("says what a dark variable colors", byName["dark-font-color"].description === "The color of text.");
}

{
  const badge = '<p>Hello <badge color="#136933">ok</badge></p>';
  const options = { fragment: true, framework_css: "components" };
  const together = build(badge, options);
  assert("a build has no css field unless asked", together.css === undefined && together.html.includes("<style"));
  const apart = build(badge, { ...options, separate_css: true });
  assert("separate_css gives the CSS apart from the HTML", !apart.html.includes("<style") && apart.css.includes("@media"));
  const trimmed = build(badge, { ...options, separate_css: true, trim_css: true });
  assert("trim_css leaves out the unused rules", trimmed.css === "" && trimmed.html === apart.html);
  const typo = build(badge, { ...options, framwork_css: "none", dark_mode: false });
  assert("an unknown build option is a warning", typo.warnings.length === 2
    && typo.warnings[1] === "Unknown build option 'framwork_css'. Did you mean 'framework_css'? It was ignored.");
  const own = build('<callout>Note</callout><table class="details"><tr><td>Total</td></tr></table>', options);
  assert("the author's own table gets no component styles", own.html.includes('<table class="details">'));
  const found = validate('<badge color="success">ok</badge>', { fragment: true });
  assert("a color that is not a color is reported", found.some(d => d.rule === "invalid-color"));
}

{
  const result = migrateWithDetails('<columns><blockquote>Q</blockquote></columns>');
  assert("migrate notes a taken-over tag", result.notes.length === 1 && result.notes[0].includes("<blockquote>"));
}

// --- version ---

console.log("version:");

{
  const v = version();
  assert("returns a string", typeof v === "string");
  assert("looks like semver", /^\d+\.\d+\.\d+/.test(v));
  assert("is 2.x", v.startsWith("2."));
}

// --- build ---

console.log("build:");

{
  const fs = require("node:fs");
  const os = require("node:os");
  const path = require("node:path");

  const shell =
    '<html><head><link rel="stylesheet" href="theme.scss"><link rel="stylesheet" href="extra.css"></head><body><yield></body></html>';
  const files = {
    "shell.inky": shell,
    "partials/header.inky": '<h1>$title$</h1><include src="nav.inky">',
    "partials/nav.inky": "<p>Menu</p>",
    "components/note.inky": '<p class="note"><yield></p>',
    "theme.scss": "$primary-color: #aa0000;\n",
    "extra.css": ".note { letter-spacing: 3px; }",
  };
  const template = [
    '<layout src="shell.inky">',
    "<container>",
    '<include src="partials/header.inky" title="Hello {{ name }}">',
    "<ink-note>Read this</ink-note>",
    '<button href="https://example.com">Go</button>',
    "</container>",
  ].join("\n");

  const check = (label, result) => {
    assert(`${label}: no warnings`, result.warnings.length === 0, result.warnings.join("; "));
    assert(`${label}: layout`, result.html.includes("<body"));
    assert(`${label}: include with a variable and data`, result.html.includes("Hello Ada"));
    assert(`${label}: include inside an include`, result.html.includes("Menu"));
    assert(`${label}: custom component`, result.html.includes("Read this"));
    assert(`${label}: linked SCSS`, result.html.includes("background:#a00"));
    assert(`${label}: linked CSS`, result.html.includes("letter-spacing:3px"));
    assert(`${label}: plain text`, typeof result.text === "string" && result.text.includes("Read this"));
    assert(
      `${label}: components used`,
      result.components.some((c) => c.tag === "button" && c.count === 1 && c.html_element === true)
    );
  };

  const options = { data: { name: "Ada" }, plain_text: true };

  // Files from memory
  const fromMemory = build(template, { ...options, files });
  check("files", fromMemory);

  // Files from a directory
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "inky-node-build-"));
  for (const [name, content] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(dir, name)), { recursive: true });
    fs.writeFileSync(path.join(dir, name), content);
  }
  const fromDisk = build(template, { ...options, basePath: dir });
  check("basePath", fromDisk);
  assertEqual("files and basePath give the same email", fromMemory.html, fromDisk.html);

  // No files at all
  const plain = build('<button href="https://example.com">Go</button>', { framework_css: false });
  assert("a build without files transforms", plain.html.includes('class="button"'));
  assert("text is left out unless asked for", plain.text === undefined);

  // Errors
  const failure = (label, run, pattern) => {
    try {
      run();
      assert(label, false, "no error");
    } catch (e) {
      assert(label, e instanceof Error && pattern.test(e.message), e.message);
      return e;
    }
  };
  const missing = '<layout src="nope.inky"><p>x</p>';
  failure("a layout that is not in files is an error", () => build(missing, { files: {} }), /^Failed to load layout 'nope\.inky'/);
  const onDisk = failure(
    "a layout that is not on disk is an error",
    () => build(missing, { basePath: dir }),
    /^Failed to load layout 'nope\.inky'/
  );
  assert("a build error has the warnings", onDisk && Array.isArray(onDisk.warnings));
  failure("an option of the wrong kind is an error", () => build("<p>x</p>", { framework_css: "tiny" }), /tiny/);
  failure(
    "files and basePath together are refused",
    () => build("<p>x</p>", { files: {}, basePath: dir }),
    /files.*basePath|basePath.*files/
  );

  const unreadable = build('<html><head><link rel="stylesheet" href="gone.scss"></head><body><p>x</p></body></html>', {
    files: {},
  });
  assert(
    "a linked SCSS file that is missing is a warning",
    unreadable.warnings.length === 1 && unreadable.warnings[0].startsWith("Failed to read SCSS file 'gone.scss'"),
    unreadable.warnings.join("; ")
  );

  const fromBuffer = build('<include src="a.inky">', {
    files: { "a.inky": new Uint8Array(Buffer.from("<p>From a buffer</p>")) },
    framework_css: false,
  });
  assert("bytes in files are read as text", fromBuffer.html.includes("From a buffer"));

  fs.rmSync(dir, { recursive: true, force: true });
}

// --- Summary ---

console.log("");
if (failed === 0) {
  console.log(`All ${passed} tests passed.`);
} else {
  console.log(`${passed} passed, ${failed} failed.`);
  process.exit(1);
}

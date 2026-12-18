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
  version,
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

// --- version ---

console.log("version:");

{
  const v = version();
  assert("returns a string", typeof v === "string");
  assert("looks like semver", /^\d+\.\d+\.\d+/.test(v));
  assert("is 2.x", v.startsWith("2."));
}

// --- Summary ---

console.log("");
if (failed === 0) {
  console.log(`All ${passed} tests passed.`);
} else {
  console.log(`${passed} passed, ${failed} failed.`);
  process.exit(1);
}

# Inky for Node.js

Inky turns simple HTML into email-safe table markup. This package is the Inky 2 engine, written in Rust and compiled to WASM, with a small JavaScript wrapper and TypeScript definitions.

```bash
npm install @foundation/inky@beta
```

Inky 2 is in beta. npm keeps the newest beta under the tag `beta`, so `@beta` always installs it. Until 2.0 is final, a plain `npm install @foundation/inky` installs the newest beta too.

```js
const inky = require("@foundation/inky");

// Transform Inky markup
const html = inky.transform('<button href="https://example.com">Click</button>');

// Transform and inline CSS from <style> blocks
const inlined = inky.transformInline(`
  <style>.button { background: blue; }</style>
  <button href="https://example.com">Click</button>
`);

// Merge data, transform and inline CSS
const merged = inky.transformWithData(
  '<button href="{{ url }}">{{ text }}</button>',
  { url: "https://example.com", text: "Click" }
);
```

Also available: `transformHybrid`, `toPlainText`, `migrate`, `migrateWithDetails`, `validate`, `components`, `componentsUsed`, `rules` and `version`.

`validate(html, { fragment: true, disable: ["insecure-link"] })` checks a part of an email and turns rules off. Each diagnostic has a `rule`, a `severity`, a `message`, and where they are known the `line`, `column`, `element` and a `fix`.

If an AI agent writes your templates, point it at `AGENTS.md` in this package.

This package is the library only. It has no filesystem access, so it does not resolve layouts, includes or linked stylesheets, and it does not install the `inky` command. For the full build pipeline, install the [Inky CLI](https://www.foundationcss.com/inky/getting-started/).

- Documentation: https://www.foundationcss.com/inky
- API reference: https://www.foundationcss.com/inky/bindings/#nodejs
- Source and issues: https://github.com/foundation/inky

The unscoped [`inky`](https://www.npmjs.com/package/inky) package on npm is Inky v1.

## License

MIT

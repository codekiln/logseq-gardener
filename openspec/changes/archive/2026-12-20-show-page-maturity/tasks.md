## 1. Fixture and failing tests

- [x] 1.1 Add a synthetic fixture garden with `:lsg/plugins [:page-maturity]`, one page per stage (plain, capitalised and page-link forms), a journal with a stage, an unlabelled page, an unknown value, a multi-value page, a `public:: false` page and a second garden that hides `maturity`
- [x] 1.2 Add publisher tests in `crates/logseq-gardener-sdk/tests/` that build the fixture through the normal publish entry point and check entries, withheld pages and the hidden-property case
- [x] 1.3 Add a test that the unlabelled page's `<main>` matches the build with the plugin off

## 2. Plugin

- [x] 2.1 Add `page-maturity` to `first_party.rs`: id, manifest, page selection by `maturity::`, value matching and the entry `{stage}`
- [x] 2.2 Add `plugins/page-maturity/` with `lsg-plugin.json`, a module that draws the label under the page title with accessible description and follows navigation, and a stylesheet
- [x] 2.3 Add budget rows for the module and the build step
- [x] 2.4 Add a browser test like `tests/sequence-header.test.cjs` for the label, the description and navigation

## 3. Documentation

- [x] 3.1 Add a `page-maturity` section to `lsg/Ref/First-Party Plugins` with the property, the three values, a short example and a link to Maggie Appleton's description of the stages
- [x] 3.2 Add a journal entry in `logseq-gardener-docs/journals/` linking Issue #1178

## 4. Check

- [x] 4.1 Run `mise run ci` and `openspec validate show-page-maturity --strict`

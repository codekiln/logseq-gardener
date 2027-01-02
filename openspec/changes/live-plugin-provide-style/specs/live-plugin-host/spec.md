## ADDED Requirements

### Requirement: A plugin's styles

In the live web view, the host passed to `setup` SHALL provide `provideStyle(style)`, as Logseq 0.10.15's `logseq.provideStyle` adds a plugin's CSS to the page ([LSPlugin.core.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L289-L306), [helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L264-L289)). `style` SHALL be a CSS string or an object with `key` and `style`. The host SHALL add the CSS in a `<style>` element that names the plugin, and SHALL insert each new element just before the page's link to the garden's `custom.css`, after the styles already provided, or at the end of the head when the page links no `custom.css`. A call whose `key` matches a style the same plugin provided earlier SHALL replace that style's text in place and add no element. A call whose CSS is not a string or holds only white space SHALL add nothing. `provideStyle` SHALL return the host. The styles SHALL stay across changes to the page, and the host SHALL remove a plugin's styles when it removes the plugin's regions: when `setup` throws and when the page unloads. A published site's host SHALL NOT provide `provideStyle`, so the published host module keeps its size budget. The host's `apiVersion` SHALL stay `1`.

#### Scenario: Finished tasks without a line through

- **WHEN** a plugin's `setup` calls `host.provideStyle('.done { text-decoration: none; }')` on a page with a finished task
- **THEN** the task's text shows without a line through, and the page's head holds a `<style>` element naming the plugin with that CSS

#### Scenario: The person's custom.css wins a tie

- **WHEN** the garden's `custom.css` sets a rule and a plugin provides a rule with the same selector and a different value
- **THEN** the plugin's `<style>` element comes after `lsg-site.css` and before the `custom.css` link, and the page shows the value from `custom.css`

#### Scenario: A keyed style is replaced

- **WHEN** a plugin calls `host.provideStyle({ key: 'theme', style: 'a { color: red; }' })` and then `host.provideStyle({ key: 'theme', style: 'a { color: blue; }' })`
- **THEN** the head holds one `<style>` element for that key, with the second CSS, in the place of the first

#### Scenario: Two plugins use the same key

- **WHEN** two plugins each provide a style with the key `theme`
- **THEN** each plugin's style stays, because a key names a style within its own plugin only

#### Scenario: Styles without a key add up

- **WHEN** a plugin calls `host.provideStyle` twice with CSS strings
- **THEN** the head holds both elements, in the order of the calls

#### Scenario: Calls chain

- **WHEN** a plugin calls `host.provideStyle('a {}').provideStyle({ key: 'k', style: 'b {}' })`
- **THEN** both styles are added

#### Scenario: Empty style

- **WHEN** a plugin calls `host.provideStyle('  ')` or `host.provideStyle({ key: 'k', style: '' })`
- **THEN** the head holds no new element

#### Scenario: Styles stay across a change from Neovim

- **WHEN** a plugin provides a style and the person changes a block in Neovim
- **THEN** the style stays in its place before the `custom.css` link

#### Scenario: Setup fails after providing a style

- **WHEN** a plugin's `setup` provides a style and then throws
- **THEN** the host removes the plugin's style elements and logs the error, and other plugins' styles stay

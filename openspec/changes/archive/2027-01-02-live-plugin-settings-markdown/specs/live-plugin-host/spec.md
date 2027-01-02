## MODIFIED Requirements

### Requirement: A plugin's settings form

In the live web view, a person SHALL be able to change a plugin's settings in a form drawn from the schema the plugin gave `host.useSettingsSchema`, as Logseq 0.10.15's plugin settings panel does ([`plugins_settings.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L28-L141)). The form SHALL be a dialog named `Settings: <plugin id>`, SHALL name the plugin's settings file, `~/.logseq/settings/<plugin id>.json`, and SHALL draw one row for each schema item, in the schema's order:

- each row but a heading SHALL start with the item's `key` and `title`, followed by its `description`;
- a `string` or `number` item SHALL get an input of the type `inputAs` names, such as `color`, `date` or `range`, a text box when `inputAs` is missing, or a text area when `inputAs` is `textarea`, holding the item's value or its `default`;
- a `boolean` item SHALL get a switch, checked when the value is `true`, or when the value is not a boolean and the `default` is truthy;
- an `enum` item SHALL get a list of its `enumChoices`, or radio buttons when `enumPicker` is `radio`, or checkboxes when `enumPicker` is `checkbox`, with the value's choice or choices chosen;
- an `object` item SHALL show its value as JSON indented by two spaces, and the settings file's place;
- a `heading` item SHALL show its `title` as a heading and its `description`, with no value;
- an item of any other type SHALL show `#Not Handled#<key>`, and a plugin with no schema items SHALL show `No Settings Schema!`.

Each change SHALL save its key as `host.updateSettings({ [key]: value })` does, so the file, `host.settings`, `onSettingsChanged` listeners and other tabs see it: a switch saves `true` or `false`, a list or radio button the chosen text, checkboxes the list of checked choices in the order of `enumChoices`, and an input the text it holds, one second after the last change, as Logseq saves it. Closing the form SHALL send any save still waiting. When a save settles with `{ saved: false }`, the view SHALL show an error notice that names the key and the file. While the form is open, a change to the plugin's settings from anywhere else SHALL show in each row except an input the person is typing in.

The command palette SHALL list `Settings: <plugin id>` for each plugin whose schema has an item, and running it SHALL open the form. `host.showSettingsUI()` SHALL open the plugin's form, and `host.hideSettingsUI()` SHALL close the form when it shows the plugin's settings, as Logseq's calls do ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L1059-L1061)). Escape SHALL close the form, Tab SHALL keep the focus inside it, and the page's keys SHALL wait while it has the focus. A published site SHALL have neither call.

Each `description` SHALL be drawn as Markdown, as Logseq turns it into HTML with `marked` and cleans it with DOMPurify ([`plugin.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L42-L48), [`plugins_settings.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L9-L19)): paragraphs, headings, lists, quotes, code blocks, rules, inline code, bold, italics, strikethrough, links, images, autolinks, hard line breaks and the description's own inline HTML SHALL draw as formatted elements, and other Markdown SHALL show as its text. The drawn description SHALL hold only elements that show text, links, images, lists, quotes, code and tables, and no script, style, form, frame, event handler attribute or `style` attribute. A link or image address SHALL be `http:`, `https:`, `mailto:` or relative, and any other address SHALL be left off. A link SHALL open in a new tab. A description that is not a string SHALL be drawn as the string JavaScript makes of it.

Settings name no page, so the page cases of the Logseq parity rule don't apply.

#### Scenario: The palette opens the form

- **WHEN** the plugin `kanban` called `host.useSettingsSchema` with an item, and the person runs `Settings: kanban` from the command palette
- **THEN** the form for `kanban` opens with a row for each schema item, and the focus is in its first input

#### Scenario: Each kind of item draws as Logseq's panel draws it

- **WHEN** the schema holds a `string` item `tag` titled `Tag`, a `number` item, a `heading`, a `boolean`, an `enum` with no `enumPicker`, an `enum` with `enumPicker` `checkbox`, an `object`, a `string` with `inputAs` `textarea` and an item of the type `date-range`
- **THEN** the form shows `tag › Tag` over a text box, a number input, a heading, a switch, a list, checkboxes, the object's JSON with the file's place, a text area and `#Not Handled#<key>`, each holding the setting's value or its default

#### Scenario: A description draws its Markdown

- **WHEN** the `tag` item's description is ``The tag of a **board**. See [boards](https://example.com/boards).``
- **THEN** the row shows `board` in bold and `boards` as a link to `https://example.com/boards` that opens in a new tab

#### Scenario: A description can't run code

- **WHEN** an item's description holds ``Edit `colors` by hand.``, a `<script>` element and an `<img>` with a `javascript:` address and an `onerror` attribute
- **THEN** the row shows `colors` as code, holds no script, no `onerror` attribute and no `javascript:` address, and neither script runs

#### Scenario: A change saves its key

- **WHEN** the person types `projects` in the `tag` box, types `5` in a `number` box, turns on a switch, picks `dark` in a list and checks `done` among checkboxes that had `todo` checked
- **THEN** the file holds `tag: "projects"` a second after the typing stops, `"5"` as text, `true`, `"dark"` and `["todo", "done"]`, and every other key stays

#### Scenario: A change made elsewhere shows in the form

- **WHEN** the form is open and another program saves the file with the switch's key `false`
- **THEN** the switch turns off

#### Scenario: A save that fails

- **WHEN** the file holds text that is not a JSON object and the person turns on a switch
- **THEN** an error notice names the key and the file, and the file keeps its text

#### Scenario: The plugin opens and closes the form

- **WHEN** the plugin calls `host.showSettingsUI()` and then `host.hideSettingsUI()`
- **THEN** the form opens and then closes

#### Scenario: A published site

- **WHEN** a plugin runs on a site `lsg publish` built
- **THEN** its host has no `showSettingsUI` or `hideSettingsUI`

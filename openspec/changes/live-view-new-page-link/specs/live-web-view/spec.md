## MODIFIED Requirements

### Requirement: Wait for a save when the garden must be prepared again

When `render_text` answers `PrepareAgain` for a change, the browser SHALL keep the last page it drew from the buffer for as long as the change waits, and SHALL show a notice that names the reason and says the change shows after the page is saved. After a file of the garden changes on disk, the view SHALL prepare the garden again, render each page that a browser shows from the text of the latest change any editor made to it, send each browser its page and remove the notice when the render succeeds. A browser SHALL never be offered a reload because the garden was prepared again.

#### Scenario: A link to a new page

- **WHEN** the person types `[[Plum]]`, no page is named `Plum`, and no other file writes `Plum`
- **THEN** the browser shows the block with the link to `Plum` at once, with no notice that the change waits for a save

#### Scenario: A change that waits for a save

- **WHEN** the person adds `alias:: Pomme` to the page's leading properties
- **THEN** the browser keeps the previous page and shows a notice that the change shows after a save

#### Scenario: The save shows the change

- **WHEN** the person then saves the page
- **THEN** the browser shows the page with the alias and the notice goes away

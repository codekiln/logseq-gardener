## ADDED Requirements

### Requirement: Offer the date's weekday as a quick fix

The `initialize` response SHALL list `quickfix` among `codeActionProvider.codeActionKinds`. For `textDocument/codeAction`, for each `wrong-weekday` problem whose range touches the requested range, the server SHALL answer with one preferred action of the kind `quickfix`, titled `Write the weekday <day>`, whose workspace edit replaces the weekday with the date's own, ahead of the other actions. The request SHALL follow unsaved edits of the document. The quick fix SHALL need no `create` resource operation from the client.

#### Scenario: Fix a weekday

- **WHEN** a client that lists no `create` operation asks for code actions with the cursor in `Mon` of `  SCHEDULED: <2026-12-04 Mon 10:00 .+1w>` and applies the action
- **THEN** the answer holds one action, `Write the weekday Fri`, of the kind `quickfix`, and the line reads `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`

#### Scenario: Another kind or place

- **WHEN** the client asks on `Mon` with `only` set to `refactor`, or with the cursor in `Sow` on the block's first line
- **THEN** the answer is empty

## MODIFIED Requirements

### Requirement: Requests that get no action

The server SHALL answer `textDocument/codeAction` with no action that creates a file for a client that does not list `create` in `workspace.workspaceEdit.resourceOperations`, and with no action of a kind that the request's `only` list leaves out. It SHALL answer with an empty list for a document outside the garden, and with no action for a page when a file that holds text is at the path Logseq would create.

#### Scenario: An editor that creates no files

- **WHEN** a client that lists only `rename` and `delete` asks for the whole of `pages/Recipes.md`
- **THEN** the answer is empty

#### Scenario: A request for quick fixes

- **WHEN** a client asks with `only` set to `quickfix`
- **THEN** the answer is empty, and with `only` set to `refactor` it holds the actions

#### Scenario: A file the server has not read

- **WHEN** another program writes text to `pages/Fruit___Quince.md` and the client asks before it reports the change
- **THEN** the answer on `[[Fruit/Quince]]` is empty

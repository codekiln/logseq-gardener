## ADDED Requirements

### Requirement: Answer completion of the link slash commands

After a `/`, the server SHALL offer `Link` and `Image link` after `Block embed` and before `Underline`, in Logseq 0.10.15's order ([`commands-map` in `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L229-L230)). Logseq asks for a URL and then a label and writes `[label](url)` or `![label](url)` ([`link-steps`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L55-L73), [`handle-command-input`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1798-L1823)). `Link` SHALL write `[]()` and `Image link` SHALL write `![]()`, each as a command that writes text. For a client that takes snippets, the item SHALL put the cursor at the URL first, then at the label, then after the link: `[$2]($1)$0`. For a client that takes no snippets, the cursor SHALL go at the URL. These commands write a link to a web page or a file and decide no page that `lsg` knows, so the page cases of Logseq parity do not apply.

#### Scenario: A link asks for the URL and then the label

- **WHEN** a client that takes snippets asks for completion after `- see /link`
- **THEN** the item `Link` has `detail` `[]()` and inserts the snippet `[$2]($1)$0`

#### Scenario: An image link

- **WHEN** a client that takes snippets asks for completion after `- /image`
- **THEN** the item `Image link` inserts the snippet `![$2]($1)$0`

#### Scenario: A link without snippets

- **WHEN** a client that takes no snippets applies the item `Link` in `- see /link` with the cursor after `/link`
- **THEN** the line reads `- see []()`

#### Scenario: Logseq's order after a bare slash

- **WHEN** a buffer holds `- pears /` with the cursor at its end and the client asks for completion
- **THEN** `Link` and `Image link` follow `Block embed`, and `Underline` follows `Image link`

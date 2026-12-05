## ADDED Requirements

### Requirement: YouTube timestamps after an embedded video

For `textDocument/documentLink`, the server SHALL treat a `{{embed [[…]]}}` or `{{embed ((…))}}` on the page as the last YouTube video the embed shows: in the one page with a file that the name leads to, or in the block that writes the id and its nested blocks, counting the embeds inside it. A timestamp after the embed SHALL link to that video as it would to a video written at the embed. An embed that shows no YouTube video SHALL change no link.

#### Scenario: A timestamp under an embedded page

- **WHEN** the page `Talk` holds `- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}`, and another page holds `- {{embed [[Talk]]}}` with a nested block `- {{youtube-timestamp 99}}`
- **THEN** the timestamp links to `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s` with the tooltip `Play the video from 01:39`

#### Scenario: A timestamp under an embedded block

- **WHEN** a block that writes `id:: 6a0f…` holds a YouTube video in a nested block, and another page holds `{{embed ((6a0f…))}}` followed by `{{youtube-timestamp 5}}`
- **THEN** the timestamp links to that video with `t=5s`, and a video in a later sibling of the embedded block plays no part

#### Scenario: A video through two embeds

- **WHEN** a page embeds `Notes`, and `Notes` holds only `{{embed [[Talk]]}}`
- **THEN** a timestamp after the embed links to the video in `Talk`

#### Scenario: An embed without a YouTube video

- **WHEN** a page holds a YouTube video, then `{{embed [[Fruit]]}}` of a page with no video, then a timestamp
- **THEN** the timestamp links to the page's own video

#### Scenario: An embed that leads back to its page

- **WHEN** the page `Loop` holds `{{embed [[Loop]]}}` and a timestamp, and no YouTube video
- **THEN** the server answers with no link and does not loop

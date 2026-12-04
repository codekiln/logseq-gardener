## ADDED Requirements

### Requirement: Document links from YouTube timestamps

The server SHALL advertise a document link provider without resolve. For `textDocument/documentLink` it SHALL answer one link for each `{{youtube-timestamp …}}` macro whose argument Logseq reads as a time and that follows a YouTube `{{video …}}` or `{{youtube …}}` macro on the same page. The link SHALL cover the macro from `{{` through `}}`, target the watch URL of the last such video before it with `t=<seconds>s`, and have the tooltip `Play the video from <time>`.

#### Scenario: A timestamp under a video

- **WHEN** a page holds `- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}` with a nested block `- {{youtube-timestamp 99}} hello`, and a client asks for document links
- **THEN** one link covers `{{youtube-timestamp 99}}` with the target `https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s` and the tooltip `Play the video from 01:39`

#### Scenario: A timestamp in hours, minutes and seconds

- **WHEN** the nested block holds `{{youtube-timestamp 1:02:03}}`
- **THEN** its link targets `t=3723s` with the tooltip `Play the video from 01:02:03`

#### Scenario: Two videos on a page

- **WHEN** a page holds `{{youtube MAicJ6KKccU}}`, then `{{video https://youtu.be/6cqVzgVQJfE}}`, then `{{youtube-timestamp 5}}`
- **THEN** the timestamp's link targets `https://www.youtube.com/watch?v=6cqVzgVQJfE&t=5s`

#### Scenario: No video before the timestamp

- **WHEN** a timestamp comes before every YouTube video on its page, follows only a Vimeo video, or writes an argument such as `soon` or `1:75`
- **THEN** the timestamp has no link

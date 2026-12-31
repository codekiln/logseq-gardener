//! End-to-end tests of document links in `lsg lsp`: each `{{youtube-timestamp …}}` links to
//! its YouTube video at that time, for Neovim's `gx`, including a video an embed shows.

#[path = "lsp/client.rs"]
mod client;

use client::{Client, Garden, Options};
use serde_json::{Value, json};

fn links(client: &mut Client, uri: &str) -> Vec<(Value, String, String)> {
    let answer = client.request(
        "textDocument/documentLink",
        json!({"textDocument": {"uri": uri}}),
    );
    answer
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|link| {
            (
                link["range"].clone(),
                link["target"].as_str().unwrap().to_owned(),
                link["tooltip"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_server_advertises_document_links() {
    let garden = Garden::copy();
    let client = Client::start(&garden, Options::default());
    let capabilities = &client.initialize_result["capabilities"];
    assert_eq!(
        capabilities["documentLinkProvider"],
        json!({"resolveProvider": false})
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_youtube_timestamp_links_to_its_video_at_that_time() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Talk.md");
    let text = "- {{youtube-timestamp 3}} before any video\n- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}\n\t- {{youtube-timestamp 99}} hello [[Pear]]\n\t- {{youtube-timestamp 1:02:03}}\n";
    client.open(&uri, text);
    let found = links(&mut client, &uri);
    let start = client.at(&uri, text, "{{youtube-timestamp 99}}", 0)["position"].clone();
    let end = client.at(&uri, text, " hello", 0)["position"].clone();
    assert_eq!(
        found,
        [
            (
                json!({"start": start, "end": end}),
                "https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s".to_owned(),
                "Play the video from 01:39".to_owned(),
            ),
            (
                found[1].0.clone(),
                "https://www.youtube.com/watch?v=MAicJ6KKccU&t=3723s".to_owned(),
                "Play the video from 01:02:03".to_owned(),
            ),
        ]
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_youtube_timestamp_links_to_the_video_an_embedded_page_shows() {
    let garden = Garden::copy();
    garden.write(
        "pages/Talk.md",
        "- {{video https://www.youtube.com/watch?v=MAicJ6KKccU}}\n",
    );
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Notes.md");
    let text = "- {{embed [[Talk]]}}\n\t- {{youtube-timestamp 99}} the part about parsing\n";
    client.open(&uri, text);
    let found = links(&mut client, &uri);
    let start = client.at(&uri, text, "{{youtube-timestamp 99}}", 0)["position"].clone();
    let end = client.at(&uri, text, " the part", 0)["position"].clone();
    assert_eq!(
        found,
        [(
            json!({"start": start, "end": end}),
            "https://www.youtube.com/watch?v=MAicJ6KKccU&t=99s".to_owned(),
            "Play the video from 01:39".to_owned(),
        )]
    );

    // An unsaved edit to the embedded page changes the video.
    let talk = garden.uri("pages/Talk.md");
    client.open(&talk, "- {{youtube 6cqVzgVQJfE}}\n");
    assert_eq!(
        links(&mut client, &uri)[0].1,
        "https://www.youtube.com/watch?v=6cqVzgVQJfE&t=99s"
    );
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_page_without_youtube_timestamps_has_no_links() {
    let garden = Garden::copy();
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Recipes.md");
    let text = garden.read("pages/Recipes.md");
    client.open(&uri, &text);
    assert!(links(&mut client, &uri).is_empty());
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_link_to_a_file_in_assets_links_to_that_file() {
    let garden = Garden::copy();
    garden.write("assets/report.pdf", "pdf");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Files.md");
    let text = "- Read [the report](../assets/report.pdf) and ![](../assets/report.pdf)\n- Missing [file](../assets/gone.pdf)\n";
    client.open(&uri, text);
    let found = links(&mut client, &uri);
    let targets: Vec<&str> = found.iter().map(|(_, target, _)| target.as_str()).collect();
    let want = garden.uri("assets/report.pdf");
    assert_eq!(targets, [want.as_str(), want.as_str()]);
    assert_eq!(found[0].2, "Open assets/report.pdf");
    let start = client.at(&uri, text, "[the report]", 0)["position"].clone();
    assert_eq!(found[0].0["start"], start);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_relative_link_to_a_file_links_to_that_file_in_the_garden() {
    let garden = Garden::copy();
    garden.write("notes/plan.txt", "plan");
    let mut client = Client::start(&garden, Options::default());
    let uri = garden.uri("pages/Files.md");
    let text = "- Read [the plan](../notes/plan.txt) or [again](file:./notes/plan.txt)\n- Missing [file](../notes/gone.txt)\n";
    client.open(&uri, text);
    let found = links(&mut client, &uri);
    let targets: Vec<&str> = found.iter().map(|(_, target, _)| target.as_str()).collect();
    let want = garden.uri("notes/plan.txt");
    assert_eq!(targets, [want.as_str(), want.as_str()]);
    assert_eq!(found[0].2, "Open notes/plan.txt");
    let start = client.at(&uri, text, "[the plan]", 0)["position"].clone();
    assert_eq!(found[0].0["start"], start);
    assert_eq!(client.shutdown().code(), Some(0));
}

#[test]
fn a_pdf_highlight_and_a_reference_to_it_link_to_its_page() {
    let id = "6a3f6744-5403-429d-ad4a-4391e01224ea";
    let garden = Garden::copy();
    garden.write("assets/paper_1700000000000_0.pdf", "pdf");
    garden.write(
        "pages/hls__paper_1700000000000_0.md",
        &format!(
            "file:: [paper.pdf](../assets/paper_1700000000000_0.pdf)\nfile-path:: ../assets/paper_1700000000000_0.pdf\n\n- The key sentence\n  ls-type:: annotation\n  hl-page:: 3\n  id:: {id}\n"
        ),
    );
    let mut client = Client::start(&garden, Options::default());
    let want = format!("{}#page=3", garden.uri("assets/paper_1700000000000_0.pdf"));

    let page = garden.uri("pages/hls__paper_1700000000000_0.md");
    let text = garden.read("pages/hls__paper_1700000000000_0.md");
    client.open(&page, &text);
    // The `file::` link to the PDF is an asset link, at its first page.
    let found: Vec<_> = links(&mut client, &page)
        .into_iter()
        .filter(|(_, target, _)| target.contains("#page="))
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, want);
    assert_eq!(found[0].2, "Open paper_1700000000000_0.pdf at page 3");
    let start = client.at(&page, &text, "The key sentence", 0)["position"].clone();
    assert_eq!(found[0].0["start"], start);

    let journal = garden.uri("journals/2026_01_02.md");
    let text = format!("- see (({id}))\n");
    client.open(&journal, &text);
    let found = links(&mut client, &journal);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, want);
    assert_eq!(client.shutdown().code(), Some(0));
}

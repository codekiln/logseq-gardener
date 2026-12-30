//! What `--redirect-old-urls` adds to a site: a file at each page's old `p-<digest>.html` name
//! that opens its readable URL, and a script in `index.html` that opens the page a Logseq
//! `#/page/<name>` link names. With readable URLs it also writes a file at the readable URL of
//! each old page name that the garden's `:lsg/redirects` key lists, and at the readable URL of
//! each alias that names one published page.

use std::collections::{BTreeMap, BTreeSet};

use crate::garden_settings::{REDIRECTS_KEY, RedirectsError};
use crate::page_names::lookup_key;
use crate::page_urls::{folded, readable_url, reserved_root};
use crate::search::digest;

use super::SiteError;
use super::render::escape;

/// The name map that the `index.html` script fetches: page name to route.
pub(super) const MAP_ROUTE: &str = "lsg-old-urls.json";

/// The redirects of a build: generated files by route, and the script for `index.html`.
pub(super) struct Redirects {
    pub(super) files: BTreeMap<String, String>,
    pub(super) script: String,
}

/// Plan the redirects for `pages`, the `(title, route)` of every published page, journal and
/// namespace page, `earlier`, the `(title, route)` of each page whose file name or `title::`
/// gives a title spelled otherwise, `aliases`, alias names with the routes they name, and
/// `listed`, the checked `:lsg/redirects` entries, and `alias_files`, the alias redirects
/// [`alias_redirects`] gives; the caller passes both only with readable URLs. Digest files are
/// written only for pages that do not already live at theirs, and only with readable URLs. An
/// alias redirect whose route a generated file or another redirect already holds is left out.
///
/// # Errors
///
/// Returns [`SiteError::Collision`] when a digest file or a listed redirect would share its
/// name with a generated file in `generated`, or two redirects would share one.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan<'a>(
    pages: impl IntoIterator<Item = (&'a str, &'a str)>,
    earlier: impl IntoIterator<Item = (&'a str, &'a str)>,
    aliases: impl IntoIterator<Item = (String, &'a [String])>,
    listed: &[Listed],
    alias_files: &[Listed],
    readable: bool,
    all_pages: &str,
    graph: &str,
    generated: impl Fn(&str) -> bool,
) -> Result<Redirects, SiteError> {
    let mut files = BTreeMap::new();
    let mut names = BTreeMap::new();
    for (title, route) in pages.into_iter().chain(earlier) {
        names
            .entry(lookup_key(title))
            .or_insert_with(|| route.to_owned());
        let old = format!("p-{}.html", digest(title));
        if !readable || old == route {
            continue;
        }
        if generated(&old) || files.insert(old.clone(), page(title, route)).is_some() {
            return Err(SiteError::Collision {
                title: format!("{title} (redirect file {old})"),
                files: Vec::new(),
            });
        }
    }
    for (alias, routes) in aliases {
        if let [route] = routes {
            names.entry(alias).or_insert_with(|| route.clone());
        }
    }
    for entry in listed {
        names
            .entry(lookup_key(&entry.old))
            .or_insert_with(|| entry.route.clone());
        if generated(&entry.old_route)
            || files
                .insert(entry.old_route.clone(), page(&entry.old, &entry.route))
                .is_some()
        {
            return Err(SiteError::Collision {
                title: format!("{} (redirect from {REDIRECTS_KEY})", entry.old),
                files: Vec::new(),
            });
        }
    }
    for entry in alias_files {
        if !generated(&entry.old_route) && !files.contains_key(&entry.old_route) {
            files.insert(entry.old_route.clone(), page(&entry.old, &entry.route));
        }
    }
    let json = |value: &str| serde_json::to_string(value).expect("a string serializes");
    let script = super::references::minify(include_str!("old-urls.js"))
        .replace("__ALL_PAGES__", &json(all_pages))
        .replace("__GRAPH__", &json(graph))
        .replace("__MAP__", &json(MAP_ROUTE));
    files.insert(
        MAP_ROUTE.to_owned(),
        serde_json::to_string(&names).expect("a map of strings serializes"),
    );
    Ok(Redirects {
        files,
        script: format!("<script data-lsg-old-urls>{script}</script>"),
    })
}

/// A `:lsg/redirects` entry checked against the build: the old name, the readable route it
/// had, and the route of the page it now names.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Listed {
    pub(super) old: String,
    pub(super) old_route: String,
    pub(super) route: String,
}

/// Check each `(old name, current title)` entry of `:lsg/redirects` against `published`, the
/// `(title, route)` of every page the build gives a readable URL, and return where each
/// redirect goes.
///
/// # Errors
///
/// Returns a [`RedirectsError`] naming the entry when its title is not a published page,
/// its old name cannot have a readable URL, its old route is a published page's route or a
/// file or folder the build writes at the output root, or two old names share one route.
/// Routes are compared as a case-insensitive file system compares them.
pub(super) fn check_listed<'a>(
    entries: &[(String, String)],
    published: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<Vec<Listed>, RedirectsError> {
    let mut by_name: BTreeMap<String, &str> = BTreeMap::new();
    let mut by_route: BTreeMap<String, &str> = BTreeMap::new();
    for (title, route) in published {
        by_name.entry(lookup_key(title)).or_insert(route);
        by_route.entry(folded(route)).or_insert(title);
    }
    let mut old_routes: BTreeMap<String, &str> = BTreeMap::new();
    let mut listed = Vec::with_capacity(entries.len());
    for (old, current) in entries {
        let fail = |problem: String| RedirectsError {
            problem: format!("entry {old:?} {current:?}: {problem}"),
        };
        let Some(route) = by_name.get(&lookup_key(current)) else {
            return Err(fail(format!(
                "{current:?} is not the title of a published page"
            )));
        };
        let old_route = readable_url(old).map_err(|error| match error {
            crate::page_urls::PageUrlError::Unsafe { problem, .. } => {
                fail(format!("{old:?} cannot have a readable URL: {problem}"))
            }
            other => fail(other.to_string()),
        })?;
        let first = old.split('/').next().unwrap_or(old);
        let last = old.rsplit('/').next().unwrap_or(old);
        if let Some(name) = reserved_root(first) {
            return Err(fail(format!(
                "the build writes {name} at the output root, where {old:?} would redirect"
            )));
        }
        if folded(last) == "index.html" {
            return Err(fail(format!(
                "{old:?} ends in index.html, which a readable URL cannot redirect from"
            )));
        }
        let key = folded(&old_route);
        if let Some(title) = by_route.get(&key) {
            return Err(fail(format!(
                "{old:?} has the URL of the published page {title:?}"
            )));
        }
        if let Some(other) = old_routes.insert(key, old) {
            return Err(fail(format!(
                "{old:?} has the same URL as the old name {other:?}"
            )));
        }
        listed.push(Listed {
            old: old.clone(),
            old_route,
            route: (*route).to_owned(),
        });
    }
    Ok(listed)
}

/// Where each alias redirects with readable URLs. `aliases` gives each alias of a published
/// page in its first authored spelling, with the routes of the pages it names, and
/// `published` gives the route of every page the build publishes.
///
/// An alias gets a redirect when it names one page, as the `#/page/<name>` script resolves
/// it. Logseq 0.10.15 opens the source page of an alias that has no page of its own, and
/// picks one of several when an alias names more than one page; the build cannot tell which,
/// so such an alias gets none. An alias also gets none when its URL is a published page's,
/// a file or folder the build writes at the output root, an `index.html`, or the URL of an
/// earlier alias, compared as a case-insensitive file system compares them. A folder that a
/// published route already has keeps that route's spelling, so an alias spelled `notes/Old`
/// redirects from `Notes/Old/` when `Notes/` holds pages.
pub(super) fn alias_redirects<'a>(
    aliases: impl IntoIterator<Item = (&'a str, &'a [String])>,
    published: impl IntoIterator<Item = &'a str>,
) -> Vec<Listed> {
    let mut taken = BTreeSet::new();
    let mut folders = BTreeMap::new();
    for route in published {
        taken.insert(folded(route));
        for (end, _) in route.match_indices('/') {
            let folder = &route[..=end];
            folders
                .entry(folded(folder))
                .or_insert_with(|| folder.to_owned());
        }
    }
    let mut redirects = Vec::new();
    for (alias, routes) in aliases {
        let [route] = routes else { continue };
        let Ok(mut old_route) = readable_url(alias) else {
            continue;
        };
        let first = alias.split('/').next().unwrap_or(alias);
        let last = alias.rsplit('/').next().unwrap_or(alias);
        if reserved_root(first).is_some() || folded(last) == "index.html" {
            continue;
        }
        let trimmed = old_route.strip_suffix('/').unwrap_or(&old_route);
        if let Some((end, folder)) = trimmed.rmatch_indices('/').find_map(|(end, _)| {
            folders
                .get(&folded(&old_route[..=end]))
                .map(|folder| (end, folder))
        }) {
            old_route = format!("{folder}{}", &old_route[end + 1..]);
        }
        if !taken.insert(folded(&old_route)) {
            continue;
        }
        redirects.push(Listed {
            old: alias.to_owned(),
            old_route,
            route: route.clone(),
        });
    }
    redirects
}

/// A file that opens `route` and keeps the fragment, and without JavaScript opens `route`.
fn page(title: &str, route: &str) -> String {
    let href = escape(route);
    let target = serde_json::to_string(route)
        .expect("a string serializes")
        .replace('<', "\\u003c");
    let title = escape(title);
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{title}</title><meta name=\"robots\" content=\"noindex\"><link rel=\"canonical\" href=\"{href}\"><meta http-equiv=\"refresh\" content=\"0; url={href}\"><script>location.replace({target} + location.hash)</script></head><body><a href=\"{href}\">{title}</a></body></html>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str) -> bool {
        false
    }

    #[test]
    fn digest_file_for_each_readable_page() {
        let redirects = plan(
            [("GitP/A/Session", "GitP/A/Session/")],
            [],
            [],
            &[],
            &[],
            true,
            "pages.html",
            "graph.html",
            none,
        )
        .unwrap();
        let old = format!("p-{}.html", digest("GitP/A/Session"));
        let file = &redirects.files[&old];
        assert!(file.contains("location.replace(\"GitP/A/Session/\" + location.hash)"));
        assert!(file.contains("<link rel=\"canonical\" href=\"GitP/A/Session/\">"));
        assert!(file.contains("content=\"0; url=GitP/A/Session/\""));
        assert!(file.contains("noindex"));
        assert_eq!(
            redirects.files[MAP_ROUTE],
            r#"{"gitp/a/session":"GitP/A/Session/"}"#
        );
    }

    #[test]
    fn no_digest_files_without_readable_urls_or_at_the_digest_file() {
        let title = "Notes/Rename with /rename";
        let route = format!("p-{}.html", digest(title));
        let readable = plan(
            [(title, route.as_str())],
            [],
            [],
            &[],
            &[],
            true,
            "a",
            "b",
            none,
        )
        .unwrap();
        assert_eq!(readable.files.len(), 1);
        let default = plan([("A", "p-1.html")], [], [], &[], &[], false, "a", "b", none).unwrap();
        assert_eq!(default.files.len(), 1);
    }

    #[test]
    fn earlier_title_spelling_gets_its_digest_file() {
        let redirects = plan(
            [("SolveSpace", "SolveSpace/")],
            [("Solvespace", "SolveSpace/")],
            [],
            &[],
            &[],
            true,
            "a",
            "b",
            none,
        )
        .unwrap();
        for title in ["SolveSpace", "Solvespace"] {
            let file = &redirects.files[&format!("p-{}.html", digest(title))];
            assert!(file.contains("location.replace(\"SolveSpace/\""), "{title}");
        }
        assert_eq!(
            redirects.files[MAP_ROUTE],
            r#"{"solvespace":"SolveSpace/"}"#
        );
    }

    #[test]
    fn aliases_naming_one_page() {
        let one = vec!["A/".to_owned()];
        let two = vec!["A/".to_owned(), "B/".to_owned()];
        let redirects = plan(
            [("A", "A/"), ("B", "B/")],
            [],
            [
                ("first".to_owned(), one.as_slice()),
                ("both".to_owned(), two.as_slice()),
                ("b".to_owned(), one.as_slice()),
            ],
            &[],
            &[],
            true,
            "a",
            "b",
            none,
        )
        .unwrap();
        assert_eq!(
            redirects.files[MAP_ROUTE],
            r#"{"a":"A/","b":"B/","first":"A/"}"#
        );
    }

    #[test]
    fn collision_with_a_generated_file() {
        let old = format!("p-{}.html", digest("A"));
        let error = plan([("A", "A/")], [], [], &[], &[], true, "a", "b", |route| {
            route == old
        })
        .err()
        .unwrap();
        assert!(error.to_string().contains(&old), "{error}");
    }

    #[test]
    fn script_names_lists_and_map() {
        let redirects = plan([], [], [], &[], &[], true, "pages.html", "graph.html", none).unwrap();
        assert!(
            redirects
                .script
                .contains("location.replace(\"pages.html\")")
        );
        assert!(
            redirects
                .script
                .contains("location.replace(\"graph.html\")")
        );
        assert!(redirects.script.contains("fetch(\"lsg-old-urls.json\")"));
        assert!(!redirects.script.contains("__"));
    }

    fn entries(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(old, current)| ((*old).to_owned(), (*current).to_owned()))
            .collect()
    }

    const PUBLISHED: [(&str, &str); 2] = [
        (
            "lsg/How-To/Install-with-mise",
            "lsg/How-To/Install-with-mise/",
        ),
        ("Pear-tart", "Pear-tart/"),
    ];

    #[test]
    fn listed_old_name_gets_a_file_at_its_readable_route() {
        let listed = check_listed(
            &entries(&[(
                "lsg/How To/Install with mise",
                "lsg/how-to/install-with-MISE",
            )]),
            PUBLISHED,
        )
        .unwrap();
        assert_eq!(
            listed,
            [Listed {
                old: "lsg/How To/Install with mise".into(),
                old_route: "lsg/How%20To/Install%20with%20mise/".into(),
                route: "lsg/How-To/Install-with-mise/".into(),
            }]
        );
        let redirects = plan(PUBLISHED, [], [], &listed, &[], true, "a", "b", none).unwrap();
        let file = &redirects.files["lsg/How%20To/Install%20with%20mise/"];
        assert!(
            file.contains("location.replace(\"lsg/How-To/Install-with-mise/\" + location.hash)")
        );
        assert!(
            redirects.files[MAP_ROUTE]
                .contains(r#""lsg/how to/install with mise":"lsg/How-To/Install-with-mise/""#)
        );
    }

    #[test]
    fn listed_entries_the_build_cannot_publish() {
        let error = |pairs: &[(&str, &str)]| {
            check_listed(&entries(pairs), PUBLISHED)
                .unwrap_err()
                .to_string()
        };
        let cases = [
            (
                vec![("Old", "Missing")],
                r#"entry "Old" "Missing": "Missing" is not the title of a published page"#,
            ),
            (
                vec![("pear-TART", "Pear-tart")],
                r#"entry "pear-TART" "Pear-tart": "pear-TART" has the URL of the published page "Pear-tart""#,
            ),
            (
                vec![("Pear tart", "Pear-tart"), ("pear tart", "Pear-tart")],
                r#"entry "pear tart" "Pear-tart": "pear tart" has the same URL as the old name "Pear tart""#,
            ),
            (
                vec![("a//b", "Pear-tart")],
                r#"entry "a//b" "Pear-tart": "a//b" cannot have a readable URL: it has an empty segment"#,
            ),
            (
                vec![("assets/pear", "Pear-tart")],
                "the build writes assets at the output root",
            ),
            (vec![("Pear/index.html", "Pear-tart")], "ends in index.html"),
        ];
        for (pairs, expected) in cases {
            let message = error(&pairs);
            assert!(
                message.starts_with("logseq/config.edn: :lsg/redirects "),
                "{message}"
            );
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn a_chained_entry_names_the_target_that_is_not_published() {
        let error = check_listed(
            &entries(&[("Pear tart", "Pear-Tarte"), ("Pear-Tarte", "Pear-tart")]),
            PUBLISHED,
        )
        .unwrap_err();
        assert!(
            error
                .problem
                .starts_with(r#"entry "Pear tart" "Pear-Tarte":"#),
            "{error}"
        );
    }

    fn routes(routes: &[&str]) -> Vec<String> {
        routes.iter().map(|route| (*route).to_owned()).collect()
    }

    #[test]
    fn alias_naming_one_page_redirects_from_its_readable_url() {
        let renamed = routes(&["lsg/How-To/Edit-a-Logseq-Graph/"]);
        let redirects = alias_redirects(
            [("lsg/How To/Edit a Garden", renamed.as_slice())],
            ["lsg/How-To/Edit-a-Logseq-Graph/"],
        );
        assert_eq!(
            redirects,
            [Listed {
                old: "lsg/How To/Edit a Garden".into(),
                old_route: "lsg/How%20To/Edit%20a%20Garden/".into(),
                route: "lsg/How-To/Edit-a-Logseq-Graph/".into(),
            }]
        );
        let files = plan([], [], [], &[], &redirects, true, "a", "b", none)
            .unwrap()
            .files;
        assert!(
            files["lsg/How%20To/Edit%20a%20Garden/"]
                .contains("location.replace(\"lsg/How-To/Edit-a-Logseq-Graph/\" + location.hash)")
        );
    }

    #[test]
    fn aliases_that_get_no_redirect() {
        let one = routes(&["A/"]);
        let two = routes(&["A/", "B/"]);
        let redirects = alias_redirects(
            [
                ("Both", two.as_slice()),
                ("b", one.as_slice()),
                ("assets/pear", one.as_slice()),
                ("Pear/index.html", one.as_slice()),
                ("a//b", one.as_slice()),
                ("Kept", one.as_slice()),
                ("KEPT", one.as_slice()),
            ],
            ["A/", "B/"],
        );
        let olds: Vec<&str> = redirects.iter().map(|entry| entry.old.as_str()).collect();
        assert_eq!(olds, ["Kept"]);
    }

    #[test]
    fn alias_folder_keeps_the_published_spelling() {
        let one = routes(&["Notes/Renamed/"]);
        let redirects = alias_redirects(
            [
                ("notes/Old Name", one.as_slice()),
                ("NOTES", one.as_slice()),
            ],
            ["Notes/Renamed/"],
        );
        let olds: Vec<&str> = redirects
            .iter()
            .map(|entry| entry.old_route.as_str())
            .collect();
        assert_eq!(olds, ["Notes/Old%20Name/", "NOTES/"]);
    }

    #[test]
    fn alias_redirect_leaves_a_generated_file_or_listed_redirect_in_place() {
        let listed = [Listed {
            old: "Old".into(),
            old_route: "Old/".into(),
            route: "A/".into(),
        }];
        let alias = |old_route: &str| Listed {
            old: "x".into(),
            old_route: old_route.into(),
            route: "B/".into(),
        };
        let files = plan(
            [("A", "A/"), ("B", "B/")],
            [],
            [],
            &listed,
            &[alias("Old/"), alias("graph.html")],
            true,
            "a",
            "b",
            |route| route == "graph.html",
        )
        .unwrap()
        .files;
        assert!(files["Old/"].contains("location.replace(\"A/\""));
        assert!(!files.contains_key("graph.html"));
    }
}

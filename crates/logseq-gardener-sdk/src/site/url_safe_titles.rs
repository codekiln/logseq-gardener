//! Diagnostics for published page titles that are not URL-safe, in a garden whose
//! `logseq/config.edn` sets `:lsg/url-safe-page-names true`.
//!
//! The check covers each page the build writes at its own address: a page with a file, a
//! namespace page the build generates, and a page that exists only because published blocks
//! name it. It skips journals, whose names come from `:journal/page-title-format`, and
//! aliases, because the build links an alias to the page it belongs to. The check only
//! reports: every route and every output file stays as it was.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::garden::{DocumentKind, GardenDocument};
use crate::page_names::lookup_key;
use crate::reference_only::ReferenceOnlyPage;
use crate::url_safe_names::{describe_parts, unsafe_parts, url_safe_name};

use super::SiteDiagnostic;

/// The diagnostic for `title`, or `None` when the title is URL-safe.
fn diagnostic(title: &str, source: PathBuf) -> Option<SiteDiagnostic> {
    let parts = unsafe_parts(title);
    if parts.is_empty() {
        return None;
    }
    let advice = url_safe_name(title).map_or_else(
        || "lsg suggests no name; choose one with only letters, digits, -, ., _ and ~".to_owned(),
        |name| format!("rename it to {name}"),
    );
    Some(SiteDiagnostic {
        source,
        message: format!(
            "The page name {title} is not URL-safe: it has {}; {advice}",
            describe_parts(&parts)
        ),
    })
}

/// One diagnostic for each published page, generated namespace page and reference-only page
/// whose title is not URL-safe, journals aside. A page with a file is reported on its file; a
/// namespace page on the first published file under it; a reference-only page on the first
/// file that names it.
pub(super) fn diagnostics(
    selected: &[(String, String, &GardenDocument)],
    namespaces: &BTreeMap<String, (String, String)>,
    reference_only: &BTreeMap<String, ReferenceOnlyPage>,
) -> Vec<SiteDiagnostic> {
    let mut found = Vec::new();
    for (title, _, document) in selected {
        if document.kind == DocumentKind::Page {
            found.extend(diagnostic(title, document.relative_path.clone()));
        }
    }
    for (key, (title, _)) in namespaces {
        let prefix = format!("{key}/");
        let source = selected
            .iter()
            .find(|(child, _, _)| lookup_key(child).starts_with(&prefix))
            .map(|(_, _, document)| document.relative_path.clone())
            .unwrap_or_default();
        found.extend(diagnostic(title, source));
    }
    for page in reference_only.values() {
        if page.journal.is_none() {
            found.extend(diagnostic(&page.title, page.source.clone()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_page_what_makes_it_unsafe_and_the_suggestion() {
        let message = |title: &str| diagnostic(title, PathBuf::new()).map(|found| found.message);
        assert_eq!(
            message("Pear tart").as_deref(),
            Some("The page name Pear tart is not URL-safe: it has a space; rename it to Pear-tart")
        );
        assert_eq!(
            message("Plan *draft*").as_deref(),
            Some(
                "The page name Plan *draft* is not URL-safe: it has a space and *; lsg suggests no name; choose one with only letters, digits, -, ., _ and ~"
            )
        );
        assert_eq!(message("Pear-tart"), None);
    }
}

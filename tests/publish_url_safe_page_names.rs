//! `lsg publish` reports page names that are not URL-safe when `logseq/config.edn` sets
//! `:lsg/url-safe-page-names true`. Each test follows a scenario of the
//! `local-static-publishing` requirement "Report page names that are not URL-safe".

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const ON: &str = "{:lsg/url-safe-page-names true :publishing/all-pages-public? true}\n";

struct Garden(PathBuf);

impl Garden {
    fn new(config: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-publish-url-safe-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let garden = Self(root);
        garden.write("logseq/config.edn", config);
        garden
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join("garden").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// The URL-safe diagnostics of a build with journals and readable URLs, as
    /// `source: message` lines in the order `lsg publish` reports them.
    fn url_safe_diagnostics(&self) -> Vec<String> {
        let output = Command::new(env!("CARGO_BIN_EXE_lsg"))
            .arg("publish")
            .arg("--graph")
            .arg(self.0.join("garden"))
            .arg("--output")
            .arg(self.0.join("site"))
            .args([
                "--filename-format",
                "triple-lowbar",
                "--include-all",
                "--journals",
                "--readable-urls",
            ])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stderr}");
        stderr
            .lines()
            .filter(|line| line.contains("is not URL-safe"))
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Garden {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn a_page_with_a_file() {
    let garden = Garden::new(ON);
    garden.write("pages/Pear tart.md", "- Bake at 180\n");
    assert_eq!(
        garden.url_safe_diagnostics(),
        [
            "pages/Pear tart.md: The page name Pear tart is not URL-safe: it has a space; rename it to Pear-tart"
        ]
    );
}

#[test]
fn a_name_with_no_suggestion_says_so() {
    let garden = Garden::new(ON);
    garden.write(
        "pages/Plan %2Adraft%2A.md",
        "title:: Plan *draft*\n\n- Later\n",
    );
    assert_eq!(
        garden.url_safe_diagnostics(),
        [
            "pages/Plan %2Adraft%2A.md: The page name Plan *draft* is not URL-safe: it has a space and *; lsg suggests no name; choose one with only letters, digits, -, ., _ and ~"
        ]
    );
}

#[test]
fn a_comma_that_the_url_encodes() {
    let garden = Garden::new(ON);
    garden.write("pages/Link-a-Page,-Follow-It.md", "- Steps\n");
    assert_eq!(
        garden.url_safe_diagnostics(),
        [
            "pages/Link-a-Page,-Follow-It.md: The page name Link-a-Page,-Follow-It is not URL-safe: it has ,; rename it to Link-a-Page-Follow-It"
        ]
    );
}

#[test]
fn pages_that_a_link_a_tag_or_a_property_value_names_with_no_file() {
    let garden = Garden::new(ON);
    garden.write(
        "pages/Recipes.md",
        "- Try [[Pear tart]] #[[Plum cake]]\n  related:: [[Fig roll]]\n",
    );
    let mut found = garden.url_safe_diagnostics();
    found.sort();
    assert_eq!(
        found,
        [
            "pages/Recipes.md: The page name Fig roll is not URL-safe: it has a space; rename it to Fig-roll",
            "pages/Recipes.md: The page name Pear tart is not URL-safe: it has a space; rename it to Pear-tart",
            "pages/Recipes.md: The page name Plum cake is not URL-safe: it has a space; rename it to Plum-cake",
        ]
    );
}

#[test]
fn a_namespace_parent_with_no_file() {
    let garden = Garden::new(ON);
    garden.write("pages/Fruit Notes___Apple.md", "- Crisp\n");
    let mut found = garden.url_safe_diagnostics();
    found.sort();
    assert_eq!(
        found,
        [
            "pages/Fruit Notes___Apple.md: The page name Fruit Notes is not URL-safe: it has a space; rename it to Fruit-Notes",
            "pages/Fruit Notes___Apple.md: The page name Fruit Notes/Apple is not URL-safe: it has a space; rename it to Fruit-Notes/Apple",
        ]
    );
}

#[test]
fn an_alias_gets_no_route_and_no_diagnostic() {
    let garden = Garden::new(ON);
    garden.write("pages/Pear-tart.md", "alias:: [[Pear tart]]\n\n- Bake\n");
    garden.write("pages/Recipes.md", "- [[Pear tart]]\n");
    assert!(garden.url_safe_diagnostics().is_empty());
}

#[test]
fn journals_with_and_without_a_file() {
    let garden = Garden::new(ON);
    garden.write("journals/2026_12_05.md", "- See [[Dec 6th, 2026]]\n");
    assert!(garden.url_safe_diagnostics().is_empty());
}

#[test]
fn a_name_written_in_another_letter_case() {
    let garden = Garden::new(ON);
    garden.write("pages/Pear-tart.md", "- Bake\n");
    garden.write("pages/Recipes.md", "- [[pear-tart]]\n");
    assert!(garden.url_safe_diagnostics().is_empty());
}

#[test]
fn hidden_pages_get_no_route_and_no_diagnostic() {
    let hidden = |config: &str| {
        let garden = Garden::new(config);
        garden.write("pages/Pear tart.md", "public:: false\n\n- Secret\n");
        garden.write("pages/private/Plum cake.md", "- Secret\n");
        garden.write("pages/Fig-roll.md", "- Public\n");
        garden.url_safe_diagnostics()
    };
    assert!(
        hidden(
            "{:lsg/url-safe-page-names true :publishing/all-pages-public? true :hidden [\"/pages/private\"]}\n"
        )
        .is_empty()
    );
    // Without `:hidden`, the page in the folder is published and reported.
    assert_eq!(
        hidden(ON),
        [
            "pages/private/Plum cake.md: The page name Plum cake is not URL-safe: it has a space; rename it to Plum-cake"
        ]
    );
}

#[test]
fn pages_logseq_creates_have_safe_names() {
    let garden = Garden::new(ON);
    garden.write(
        "pages/Recipes.md",
        "- TODO bake [[Contents]] #card\n  rating:: 5\n",
    );
    assert!(garden.url_safe_diagnostics().is_empty());
}

#[test]
fn a_garden_without_the_key() {
    for config in [
        "{:publishing/all-pages-public? true}\n",
        "{:lsg/url-safe-page-names false :publishing/all-pages-public? true}\n",
    ] {
        let garden = Garden::new(config);
        garden.write("pages/Pear tart.md", "- Bake\n");
        assert!(garden.url_safe_diagnostics().is_empty(), "{config}");
    }
}

#[test]
fn the_check_changes_no_output_file() {
    let read_site = |config: &str| {
        let garden = Garden::new(config);
        garden.write("pages/Pear tart.md", "- Bake\n");
        garden.write("pages/Recipes.md", "- [[Plum cake]]\n");
        garden.url_safe_diagnostics();
        let mut files = Vec::new();
        let mut folders = vec![garden.0.join("site")];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let relative = path.strip_prefix(garden.0.join("site")).unwrap();
                    files.push((relative.to_owned(), fs::read(&path).unwrap()));
                }
            }
        }
        files.sort();
        files
    };
    let on = read_site(ON);
    let off = read_site("{:publishing/all-pages-public? true}\n");
    let names =
        |files: &[(PathBuf, Vec<u8>)]| files.iter().map(|f| f.0.clone()).collect::<Vec<_>>();
    assert_eq!(names(&on), names(&off));
}

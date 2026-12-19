## ADDED Requirements

### Requirement: Redirects from listed old page names

A garden's `logseq/config.edn` MAY set `:lsg/redirects` to a map from an old page name to a current page title, both strings. With readable URLs and the option, the publisher SHALL write a redirect at the readable route of each old name that opens the current page's route, keeps the URL's fragment, and has the contents a digest file redirect has. The `#/page/<name>` script SHALL also accept each old name. Logseq ignores the key. Without the option, the key SHALL change no output.

#### Scenario: A renamed page

- **WHEN** `:lsg/redirects {"lsg/How To/Install with mise" "lsg/How-To/Install-with-mise"}` is set and the garden is published with readable URLs and the option
- **THEN** opening `lsg/How%20To/Install%20with%20mise/#ls-block-1` takes the browser to `lsg/How-To/Install-with-mise/#ls-block-1`

#### Scenario: Without readable URLs

- **WHEN** the key is set and the garden is published with the option and without readable URLs
- **THEN** the output has no redirect for the listed names

### Requirement: Redirect list checked before output

The publisher SHALL fail before it creates the output directory, with an error naming `logseq/config.edn`, the key and the entry, when `:lsg/redirects` is not a map of strings to strings, when an entry's target is not a title the build publishes, when an old name's route is the route of a published page, or when two old names share one route.

#### Scenario: A target that is not published

- **WHEN** `:lsg/redirects {"Old" "Missing"}` is set and no published page is titled `Missing`
- **THEN** publication fails, the error names the entry, and no output directory exists

#### Scenario: An old name that is still a page

- **WHEN** `:lsg/redirects {"Pear-tart" "Plum-cake"}` is set and `Pear-tart` is a published page
- **THEN** publication fails and the error names the entry

#### Scenario: A chained entry

- **WHEN** `:lsg/redirects {"Pear tart" "Pear-tart" "Pear-tart" "Pear-Tart"}` is set and only `Pear-Tart` is published
- **THEN** publication fails and the error names the entry `"Pear tart" "Pear-tart"`, whose target is not published

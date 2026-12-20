# page-maturity-plugin Specification

## Purpose

Show a published page's growth stage, Seedling, Budding or Evergreen, as a label beside its title, from the page's maturity property.

## Requirements

### Requirement: Stage label from the maturity property

When a garden turns on `page-maturity`, the plugin SHALL give an entry to each published page whose first property block holds a `maturity::` value of `seedling`, `budding` or `evergreen`, matched without regard to letter case or surrounding spaces, written either as plain text or as a single page link such as `[[budding]]`. The module SHALL show the stage as a label right under the page title, reading Seedling, Budding or Evergreen, with accessible text that describes the stage: Seedling as an early, rough note; Budding as a note that has been revised and clarified; Evergreen as a reasonably complete note that may still change. The plugin SHALL take the stage only from the property, never from file dates, Git history, edit counts or page age.

#### Scenario: Each stage

- **WHEN** the fixture garden publishes pages carrying `maturity:: seedling`, `maturity:: Budding` and `maturity:: [[evergreen]]`
- **THEN** each page shows the Seedling, Budding or Evergreen label under its title with that stage's description

#### Scenario: Journal page

- **WHEN** a published journal page carries `maturity:: seedling`
- **THEN** the page shows the Seedling label under its title as any other page would

### Requirement: Label a page only for a recognised stage

The plugin SHALL give no entry to a page with no `maturity::` property, with a value other than the three stages, with more than one value, or with `maturity` listed in `:block-hidden-properties`. Such a page's content SHALL be what it is with the plugin off, the build SHALL succeed, and no generated file SHALL hold a hidden `maturity` value. The plugin SHALL give no entry to a page withheld by `public:: false` or excluded by namespace selection.

#### Scenario: Unlabelled page

- **WHEN** a reader opens a fixture page without `maturity::` on a site with the plugin on
- **THEN** the page shows no stage label under its title, the browser requests no file under `plugins/page-maturity/`, and the page's `<main>` is identical to the same build with the plugin off. The page's head holds the plugin host loader, as it does on every page of a site with any plugin turned on

#### Scenario: Unknown value

- **WHEN** a page carries `maturity:: ripe` or `maturity:: seedling, budding`
- **THEN** the build succeeds and the page shows no stage label

#### Scenario: Hidden property

- **WHEN** a garden lists `:maturity` in `:block-hidden-properties` and a page carries `maturity:: evergreen`
- **THEN** the page shows no stage label and no generated file holds the value `evergreen` for that page

#### Scenario: Withheld page

- **WHEN** a page with `maturity:: budding` is withheld by `public:: false`
- **THEN** no generated file holds the page's title, URL or stage

### Requirement: Label follows navigation

After a same-document navigation, the page SHALL show the label of the adopted page under its title, or none when that page has no entry.

#### Scenario: Navigate to an unlabelled page

- **WHEN** a reader opens a Budding page and follows a link to a page without `maturity::`
- **THEN** the page shows no stage label under its title, and Back shows the Budding label again

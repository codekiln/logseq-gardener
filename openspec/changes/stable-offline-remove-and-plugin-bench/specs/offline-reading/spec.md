## MODIFIED Requirements

### Requirement: Register and store nothing before the reader chooses

Every full page of a site with `:lsg/offline true` SHALL contain a Save pages for offline reading item and a Remove offline copies item in the More menu, both as native buttons, and one `<script defer src="lsg-offline.js">`. Until the reader activates Save, the page SHALL register no service worker, open no cache, write no browser storage and send no request that a site without the key does not send. Activating Save SHALL register `lsg-sw.js` once, then show a status message that says saving is on and that pages opened from now on are kept. Activating Remove SHALL stop the garden's worker from saving pages, delete the garden's cache once the saves the worker already started have ended, unregister the garden's worker and show a status message. After Save, the page SHALL show Remove; before it, the page SHALL show Save. A page opened from disk, or from any address that is not HTTPS or localhost, SHALL show neither item.

#### Scenario: First visit
- **WHEN** a reader opens three pages of an offline-enabled garden and never opens the More menu
- **THEN** the browser has no service worker, no cache entry and no storage entry for the garden

#### Scenario: Choosing Save
- **WHEN** the reader activates Save pages for offline reading
- **THEN** one worker is registered at the garden's folder, the menu shows Remove offline copies in place of Save, and a status message says saving is on

#### Scenario: Choosing Remove
- **WHEN** the reader activates Remove offline copies
- **THEN** the garden's cache is gone, the garden's worker is unregistered and the menu shows Save again

#### Scenario: Choosing Remove while a page is being saved
- **WHEN** the reader activates Remove offline copies while the worker is still saving the page just opened
- **THEN** the garden's cache is gone once that save has ended, and the worker saves no page afterwards

#### Scenario: Choosing Save again after Remove
- **WHEN** the reader activates Remove offline copies, then Save pages for offline reading in the same tab, then opens a page
- **THEN** that page is kept

#### Scenario: Opened from disk
- **WHEN** the site is opened with a `file:` address
- **THEN** neither item is shown and no script error is raised

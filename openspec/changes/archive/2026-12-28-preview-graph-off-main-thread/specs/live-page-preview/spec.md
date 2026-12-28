## MODIFIED Requirements

### Requirement: Render a page once, when it is asked for

The preview SHALL read and index the garden once per preparation, render a page the first time a client asks for it, and answer later requests for that route from memory until the garden is prepared again. It SHALL report on stderr how long each preparation took, by phase. While the graph view's layout or a page's graph data is still being computed, only the requests for those files SHALL wait for it; the preview SHALL answer every other request meanwhile, and SHALL compute each graph file at most once per preparation.

#### Scenario: A second page

- **WHEN** a client has opened one page of a prepared garden and then opens another
- **THEN** the second page is rendered without reading the garden again

#### Scenario: A page while the graph is laid out

- **WHEN** a client has asked for `/_graph/default.bin` and the layout has not finished, and a client then asks for a page's route
- **THEN** the page is answered before the layout finishes, and `/_graph/default.bin` is answered once the layout is done

#### Scenario: Two requests for the layout

- **WHEN** two clients ask for `/_graph/default.bin` before the layout has finished
- **THEN** both receive the same bytes, and the layout ran once

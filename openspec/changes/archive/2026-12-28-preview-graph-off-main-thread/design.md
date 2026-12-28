## Context

`src/preview.rs` runs one main thread that owns the prepared garden, a `PreviewSite`. Connection threads send it `Event::Get(route, reply)` and wait for the reply. In `build_site`'s render closure, the first request for a graph file starts `graph::Pending`, which lays the graph out and writes each page's graph data on its own threads. A request for a layout file then calls `Pending::finish`, which joins those threads on the main thread, so the main thread answers nothing else until the layout is done. A request for a page's graph data joins the neighbourhood thread the same way.

## Decision

The main thread never waits for a graph thread. The waiting moves to the connection that asked.

1. `graph::Pending` keeps each result in a slot that any thread can wait on: a `Mutex<Option<…>>` with a `Condvar`, shared through an `Arc`. The worker thread fills the slot. `Pending::finish` and `Pending::neighbourhoods` keep their signatures for `lsg publish` and wait on the slots.
2. `PreviewSite::get` returns an answer that is either ready bytes or a `Later` handle: a `Send` closure that waits on the slot and returns the bytes. The render closure returns `Later` for a layout file or a page's graph data whose slot is not yet filled, and ready bytes once it is.
3. `src/preview.rs` sends the answer back to the connection thread unchanged. The connection thread runs a `Later` handle, which waits there, then stores the bytes in the shared cache as it does for ready bytes.

A request that arrives while a `Later` is outstanding for the same file gets a handle to the same slot, so the layout runs once per preparation.

## Alternatives considered

- Render on a pool of threads that share the prepared garden. The garden borrows from `build_site`'s stack and the render closure is `FnMut`, so this needs a much larger change for no gain beyond the graph files.
- Start the layout when the garden is prepared, not when the graph is first asked for. Every preparation would then pay for a layout most people never look at, and the main thread would still join on the first request.

## Risks

- A connection thread holds its socket open while it waits. The browser opens a few connections per host, so other pages still load; the reload script's polling is unaffected.
- If the garden changes while a `Later` waits, the handle returns the old layout. The reload script then reloads the graph view, which asks the new preparation, as for any page served from the old revision.

## Testing

A test in `src/preview.rs`'s integration tests starts `lsg preview` on a synthetic garden large enough that its layout takes visibly longer than a page, asks for `/_graph/default.bin`, and while that request is open asks for a page, which must answer before the layout does. The test uses a fixture built in the test, never a personal garden.

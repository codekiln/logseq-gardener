## 1. References

- [x] 1.1 `GardenSettings::property_key_page` decides which keys make a page
- [x] 1.2 The reference index adds each written key's page to the block's references
- [x] 1.3 `reference_only::find` makes a page for each such key with no file

## 2. Fix

- [x] 2.1 Leave reference-only pages out of `Hierarchy::entries`, so the site writes and lists each once

## 3. Tests and checks

- [x] 3.1 Publisher tests for a key page, the stored form, built-in and excluded keys, and a reference-only page under a namespace
- [x] 3.2 Update the tests whose fixtures write property keys
- [x] 3.3 Publish the encode garden and check the reference-only budgets

## 4. Docs

- [x] 4.1 Move the parity doc's property-key bullet into its gap list
- [x] 4.2 Published Pages and the journal

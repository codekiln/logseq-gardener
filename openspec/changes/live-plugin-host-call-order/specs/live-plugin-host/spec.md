## ADDED Requirements

### Requirement: The live view's calls in alphabetical order

So that two pull requests that each add a plugin call change different lines, each list of calls that a new call extends SHALL hold one name to a line, in alphabetical order: the calls the live host module returns, the properties its `extend` adds to a plugin's host object, and the live view's calls in the published host's host object. The live host module's header SHALL name no call, and SHALL tell the next worker to add a call in its alphabetical place. A test SHALL fail when any of these lists is out of alphabetical order.

#### Scenario: A worker adds a call

- **WHEN** a worker adds a call to the live view's plugin host
- **THEN** the worker adds one line in each list the call belongs to, in its alphabetical place, and changes no comment that lists calls

#### Scenario: Two calls added side by side

- **WHEN** two pull requests each add a different call, at least one existing name sorts between the two new names, and one of the pull requests merges first
- **THEN** the other still merges into `main` without a conflict in the plugin host

#### Scenario: A call out of order

- **WHEN** a list of the live view's calls has a name before one that sorts ahead of it
- **THEN** the node tests fail, and the failing test's title names the list

# Raw Fact Inventory

This is the first actual research artifact for the concept work.

It does not define the concept system.
It does not classify items into a final ontology.
It only records the raw facts that can be directly obtained at the current analysis entry.

## Rule

Only include facts that can be directly observed, directly configured, or directly recorded there.

Do not include:

- ownership
- purpose
- business justification
- retirement decision
- higher-level explanation

Those may matter later, but they are not raw facts here.

## Raw Facts About What Is Externally Presented

- a public host can be observed
- a domain can be observed
- a listener can be observed
- a route can be observed
- a path rule can be observed
- a protocol-facing entry can be observed
- a target/upstream binding can be observed
- a certificate presence state can be observed
- a certificate binding can be observed
- a path rewrite or preserve setting can be observed
- a response profile can be observed where response shaping exists

## Raw Facts About Current Control

- an allow / deny decision can be observed
- an auth gate can be observed
- a policy application can be observed
- a trust requirement can be observed
- a route-level restriction can be observed
- a status such as draft / ready / disabled can be observed

## Raw Facts About Contact

- a source can be observed
- a request can be observed
- a request attempt can be observed
- a sequence of requests can be observed
- a source IP can be observed
- a request path can be observed
- a request method can be observed
- a request timing pattern can be observed
- an allow / deny outcome for a contact can be observed

## Raw Facts About Runtime Behavior

- response status can be observed
- response failure can be observed
- latency can be observed
- retry behavior can be observed
- abnormal burst behavior can be observed
- error concentration on one path can be observed

## Raw Facts About Feedback

- an event can be recorded
- an anomaly can be recorded
- suspicious contact can be recorded
- an incident-triggering condition can be recorded
- an incident queue linkage can be recorded

## Raw Facts About Direct Recordability

Some facts are not just observable.
They can also be directly persisted as first-order records:

- public entry identity
- target binding
- applied policy state
- certificate state
- response shaping state
- recorded event
- recorded incident

## Raw Facts About What Is Not Native Here

The following are not raw facts at this stage:

- why an exposure exists
- who should own it
- whether it is business-correct
- whether it should be retired
- whether a summary is the right interpretation

These require a second step beyond raw fact capture.

## Immediate Use

This note should be used as the reference floor for the next concept step:

- if a candidate concept cannot be grounded in one or more raw facts from this inventory, it is probably too early
- if a candidate concept depends mostly on explanation rather than raw fact, it should not be treated as a first-layer concept

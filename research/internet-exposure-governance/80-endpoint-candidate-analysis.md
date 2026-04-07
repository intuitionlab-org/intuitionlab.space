# Endpoint Candidate Analysis

This note does not define the final concept system.

It records the candidate items that appear near the endpoint starting point and tests what kind of thing they are.

## Candidate Groups

At the current starting point, the following candidates repeatedly appear:

- host / domain / listener / route / path
- upstream / target service / exposed capability
- request / session / contact attempt / caller
- policy / auth gate / certificate / response profile
- event / incident / anomaly
- summary / insight / evidence note

The task here is not to name a final taxonomy.
The task is to decide what kind of item each one is.

## Current Working Judgements

### Likely Independent Things

Strong candidates:

- host / domain
- route / path entry
- upstream target

Reason:

- they have stable identity
- they persist over time
- they can be configured and referenced repeatedly

### Likely Relations

Strong candidates:

- entry points to target
- caller reaches entry
- policy applies to entry
- signal attaches to entry contact

Reason:

- these do not stand alone well
- they mainly express how two or more things are connected

### Likely Events

Strong candidates:

- request
- suspicious contact
- event
- incident trigger

Reason:

- they happen
- they do not persist in the same way a host or route persists

### Likely Applied Constraints

Strong candidates:

- auth gate
- allow / deny rule
- certificate requirement
- response shaping rule
- path rewrite mode

Reason:

- these are not neutral objects
- they exist as something the system imposes on another thing

### Likely Derived Interpretations

Strong candidates:

- summary
- insight
- evidence narrative

Reason:

- they are not endpoint-native raw facts
- they are produced by organizing and explaining other facts

## Immediate Boundary Conclusion

At the current stage, the strongest mistake would be to mix:

- independent things
- events
- applied constraints
- derived interpretations

into one flat concept layer.

That would hide the real boundaries we are trying to discover.

## Current Safe Position

The safest current position is:

- do not over-name yet
- keep the candidate list explicit
- keep item-kind judgement explicit
- only stabilize names after the boundaries hold across multiple examples

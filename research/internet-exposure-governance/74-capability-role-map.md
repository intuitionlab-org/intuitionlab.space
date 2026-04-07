# Capability Role Map

This note records the role boundaries of the major capability areas inside the higher-level product frame.

## Top-Level Product Frame

The top-level product is:

- internet exposure governance

Everything below should be interpreted inside that frame.

## Capability Roles

### ACG

Role:

- control method
- entry-definition method
- restriction and routing method

ACG answers:

- how exposure is technically presented
- how access is shaped
- how entry behavior is constrained

ACG is not:

- the whole product
- the only governance object

### DDP

Role:

- feedback method
- adversarial interaction method
- suspicious-contact surfacing method

DDP answers:

- what suspicious interaction is happening
- how contact is made visible
- what operational signal the platform can collect around an exposed entry

DDP is not:

- the sole product shell
- a disconnected specialty module

### Insights

Role:

- evidence synthesis method
- interpretation layer
- operator-readable narrative layer

Insights answers:

- what the current evidence means
- what changed
- what the user should understand before acting

Insights is not:

- only decorative content
- only a secondary reporting screen

## Product-Surface Interpretation

At the formal web level:

- Services explains the methods
- Insights explains the evidence
- Console explains the live state

This keeps one clean distinction:

- capability role
- evidence role
- operator action role

## Current Architectural Reading

This role map is consistent with the current formal architecture:

- `core` holds governance logic and domain capability
- `api` holds the shared contract
- `http(axum)` carries the formal runtime
- `web` renders the product surfaces
- `desktop` packages `web`
- `ffi` adapts host-local integration

The missing work is therefore no longer "what layers do we use".
The missing work is "how explicitly do we model the governed object and bind these capability roles to it".

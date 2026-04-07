# Market Language Map

This file maps public market language to our current working frame.

It is not a final naming decision.
It is a translation aid.

## How To Read This

- `public term`: the language used in public docs or product categories
- `what it usually points to`: how that term is typically used
- `how we should translate it`: how we should interpret it inside our current working frame
- `risk if we copy it blindly`: what can go wrong if we adopt the term without translation

| Public term | What it usually points to | How we should translate it in our frame | Risk if we copy it blindly |
| --- | --- | --- | --- |
| external attack surface management | externally visible assets, discovery, visibility | supports the broader problem domain, but does not automatically give us the right governance object | may pull us toward inventory-first positioning |
| exposure management | continuous management of exposure across contexts | close to our top-level frame; supports “continuous governance” | can become too broad and lose the internet-facing focus |
| gateway / ingress / control plane | route, listener, service, policy, upstream control | maps to control technology and entry-oriented implementation | may collapse the whole product into “better gateway config” |
| public entrypoint / route / listener | externally reachable control object | strong candidate for first primary entity | may become too technical if we ignore purpose/owner/risk |
| deception / active defense | making suspicious contact visible, luring and observing | maps to a governance method or method family | may incorrectly become the whole product frame |
| threat warning / attack analysis | downstream signal and feedback layer | maps to runtime feedback and risk interpretation | may pull us into SIEM/SOC expectations |
| public-facing asset | visible thing on the internet | useful generic wording during interviews | too static if treated as the whole governance object |
| owner / purpose / retirement | governance semantics around continued existence | this is where our frame is stronger than many current product categories | may be absent from public tooling, so we must validate it with users |

## Working Translation Rules

1. Use market language to enter the conversation.
2. Translate it into our own frame before drawing product conclusions.
3. Do not assume the market term gives us the right object model.

## Current Best Internal Translation

- problem domain:
  - internet exposure governance
- governance object:
  - outward exposure entity
- likely first primary entity:
  - entry-type outward exposure entity
- method families:
  - access control
  - deception defense
  - exposure operations
  - risk feedback

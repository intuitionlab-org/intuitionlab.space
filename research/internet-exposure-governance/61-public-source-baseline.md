# Public Source Baseline

This file broadens the reference set beyond Gartner.
Only primary or official public sources are used here.

## Microsoft Defender EASM

Public Microsoft documentation describes discovery as building visibility into internet-exposed assets such as domains, IP blocks, hosts, pages and SSL certificates.

Why it matters:

- supports the idea that the managed problem is multi-object, not just gateway config
- supports an internet-facing exposure frame

Source:

- https://learn.microsoft.com/en-us/azure/external-attack-surface-management/what-is-discovery

## Microsoft Security Exposure Management

Microsoft publicly frames exposure management as a broad, continuous security effort across attack surfaces and exposures.

Why it matters:

- supports a governance-oriented frame over a one-time config frame

Source:

- https://learn.microsoft.com/en-us/security-exposure-management/microsoft-security-exposure-management

## Kong Gateway

Kong public docs center routes and services as externally reachable control objects.

Why it matters:

- supports the idea that entry-type objects are stable first-order control objects
- supports the “entrypoint first” MVP hypothesis, though not yet as a business conclusion

Sources:

- https://developer.konghq.com/gateway/entities/route/
- https://docs.konghq.com/gateway/latest/get-started/services-and-routes/

## Azure Application Gateway

Azure public docs center listeners, routing and path-based control for internet-facing application delivery.

Why it matters:

- supports entry-centric governance and validation around externally reachable paths

Sources:

- https://learn.microsoft.com/en-us/azure/application-gateway/overview
- https://learn.microsoft.com/en-us/azure/application-gateway/url-route-overview

## MITRE Engage

MITRE Engage frames deception as an intentional planning-and-learning method.

Why it matters:

- supports the idea that deception is a governance method or method family, not just a standalone tool label

Source:

- https://engage.mitre.org/wp-content/uploads/2022/04/EngageHandbook-v1.0.pdf

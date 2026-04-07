# Case Brief: Entry Objects And Control Planes

## Core Sources

- Kong Gateway official routes/services docs
- Azure Application Gateway overview and URL routing docs

## Key Facts

- Kong publicly centers route and service objects as externally reachable control-plane units.
- Azure Application Gateway publicly centers listeners, path-based routing and application delivery control around internet-facing traffic entry.
- Across both product families, the operational object is closest to an entrypoint or externally reachable route boundary, not to an abstract business feature list.

## Why This Matters

This brief supports two current conclusions:

1. Entry-type objects are a strong candidate for the first primary governance entity
2. Pre-release validation and control are naturally anchored around entrypoint-level objects

## What It Still Cannot Prove

- That target users themselves also think in entry-type objects first
- That entry-type objects should remain the long-term primary object, not just the MVP primary object

## Sources

- https://developer.konghq.com/gateway/entities/route/
- https://docs.konghq.com/gateway/latest/get-started/services-and-routes/
- https://learn.microsoft.com/en-us/azure/application-gateway/overview
- https://learn.microsoft.com/en-us/azure/application-gateway/url-route-overview

# API Stability

FastUI is currently a prototype. APIs are not stable and may change between phases or commits.

## Stability categories

- **Experimental**: parser syntax, DOM instructions, runtime internals and optional modules.
- **Stable within prototype**: static HTML CLI behavior and explicit build artifact shapes.
- **Unimplemented**: hypothetical APIs must not appear in documentation.

## Breaking changes

Breaking changes should include:

- A direct architectural reason.
- Migration documentation.
- Updated tests/examples.
- An implementation-status entry.

No semver or LTS stability promise exists until a release candidate passes clean-checkout,
browser integration, compatibility, performance and documentation validation.

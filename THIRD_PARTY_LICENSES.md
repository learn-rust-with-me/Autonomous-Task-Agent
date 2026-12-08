# Third-party license review

## webpki-roots 1.0.12

Security Gate runs 48098832815 and 48098846886 rejected this transitive dependency solely because the declared CDLA-Permissive-2.0 data license was missing from the allowlist. The upstream crate provides Mozilla trusted root CA certificate data from CCADB; it is used via reqwest and hyper-rustls for HTTPS trust validation.

- Proposed scope: only webpki-roots =1.0.12. No general CDLA allowance, advisory ignores, source exceptions, or disabled checks.
- Rationale: CDLA-Permissive-2.0 permits use, modification and redistribution of data subject to its terms. When distributing the data, make the agreement text available with it. Preserve upstream applicable notices and license texts in any binary or data distribution; review this before release.
- Upstream: https://github.com/rustls/webpki-roots
- License: https://spdx.org/licenses/CDLA-Permissive-2.0.html
- Policy syntax: https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html

This scoped policy proposal requires owner review in PR #1. Upgrades require a new review. It is not an authorization to merge or release and is not legal advice.

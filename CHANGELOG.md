# Changelog

All notable changes to the `shieldz` crate are documented here. This project
follows [Semantic Versioning](https://semver.org).

## [0.2.0] — 2026-10-18

### Added
- Catalog, following Stripe's model: `shieldz.products()`, `shieldz.prices()`
  and `shieldz.payment_links()` (create, retrieve, update, list). Prices never
  change; a new product price archives the old one and moves payment links to it.
- `line_items` on `invoices().create`: catalog prices (`price`) or inline
  `price_data`, summed by Shieldz instead of `amount_usd_cents`. Also
  `client_reference_id` and `return_url`.
- `examples/catalog.rs`: products, prices, a payment link and a line-item
  invoice end to end.

### Fixed
- IDs are percent-encoded in request paths: a `/` in an ID no longer reaches
  another endpoint.

## [0.1.0] — 2026-06-26

- First release: invoices (create, retrieve, list, auto-pagination), webhook
  signature verification, retries with backoff.

# Conformance

PHP is the oracle. The pinned Composer project in `php/` runs every case in `cases/` through
`lorisleiva/cron-translator` v0.5.2 and writes the self-contained fixture files under `fixtures/`.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
├── php/         the Composer project that pins lorisleiva/cron-translator v0.5.2
├── fixtures/    PHP's output, generated and committed, with provenance and manifest.json
└── generate.sh  the regeneration command named in parity.toml
```

## Fixture format and count rule

Each file in `fixtures/` (`core.json`, `locales.json`, `pluralize.json`, `errors.json`) is self-contained:
every entry under `cases` carries its stable `id`, `fn`, input parameters, and PHP's `out` object so ports in
any language can assert exact outputs without reading `cases/`.

The fixture `count` in `parity.toml` equals `total_cases` in `fixtures/manifest.json`: the sum of
all entries across every `cases` array in `fixtures/*.json`.

## Regenerating and checking

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check
```

Never edit files in `fixtures/` by hand.

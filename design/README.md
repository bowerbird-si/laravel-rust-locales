# Design

Internal notes for maintainers: the decisions. Not published on the docs site.

- `decisions/`: one file per decision (`NNNN-<slug>.md`): context, decision, consequences.

The coverage matrix and the plan are in `parity.toml` and in the Linear document "Locales: plan".
The package is not security-sensitive: it reads directory names and no file, and it handles no
secret and no untrusted input beyond locale codes, which it only compares.

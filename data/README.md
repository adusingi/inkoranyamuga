---
type: Readme
title: Dictionary data folder
description: The dictionary entries as JSON, parsed from the RCHA publication.
---

# Dictionary data

Maintained by adusingi. AI tools wrote much of the code.

`dictionary.json` holds the 1,356 entries of *Inkoranyamuga y'ikoranabuhanga*
(2026), which the Rwanda Cultural Heritage Academy (RCHA) published as a PDF.
The scripts in [pipeline/](../pipeline/README.md) parsed the entries from that
PDF.

The seed script (`scripts/seed.ts`) and the Rust crate `ink-core` read this
file. The Apache License of this repository covers the code, not the
dictionary content.

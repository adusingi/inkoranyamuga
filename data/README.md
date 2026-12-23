---
type: Readme
title: Dictionary data folder
description: The dictionary entries as JSON, parsed from the RCHA publication.
---

# Dictionary data

Maintained by adusingi. AI tools wrote much of the code.

`dictionary.json` holds the entries of *Inkoranyamuga y'ikoranabuhanga*
(2026), which the Rwanda Cultural Heritage Academy (RCHA) published as a PDF:
every complete entry of the book, once. The scripts in
[pipeline/](../pipeline/README.md) parsed the entries from that PDF. The
entries that are not complete in the book are in
[pipeline/short_list.json](../pipeline/short_list.json).

The Rust crate `ink-core` reads this file, and `cargo xtask seed` writes
it into the D1 database of the Worker. The Apache License of this repository covers the code, not the
dictionary content.

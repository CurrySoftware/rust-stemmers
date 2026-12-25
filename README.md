# Rust Stemmers

This crate implements some stemmer algorithms found in the [snowball project](http://snowballstem.org/) which are compiled to rust using the rust-backend of the [snowball compiler](https://github.com/snowballstem/snowball).

# Supported Algorithms

Generated from Snowball 3.2.1:

-   Arabic
-   Armenian
-   Basque
-   Catalan
-   Czech
-   Danish
-   Dutch
-   `DutchPorter` (the `Dutch` of 1.x)
-   Early Modern English
-   English
-   Esperanto
-   Estonian
-   Finnish
-   French
-   German
-   Greek
-   Hindi
-   Hungarian
-   Indonesian
-   Irish
-   Italian
-   Lithuanian
-   Nepali
-   Norwegian
-   Persian
-   Polish
-   `Porter` (the original English stemmer; prefer `English`)
-   Portuguese
-   Romanian
-   Russian
-   Serbian
-   Sesotho
-   Spanish
-   Swedish
-   Tamil
-   Turkish
-   Ukrainian
-   Yiddish

# Upgrading from 1.x

**Version 2.0 stems some words differently.** If you store stems, for example in a search index, searches for those words can miss documents until you rebuild it. How much this matters depends on the language:

-   **Dutch, Romanian:** rebuild when you upgrade. For Dutch, you can use `Algorithm::DutchPorter` until then.
-   **German, Swedish:** rebuilding is recommended.
-   **French, Italian, Turkish:** rebuilding is recommended if your tokenizer keeps apostrophes inside words, as in `d'altronde`. Otherwise few or no words change.
-   **Russian:** rebuilding is recommended if your text uses `ё`. Other words do not change.
-   **Other languages:** few or no words change, so rebuild when convenient.

Share of distinct words with a different stem, measured on Snowball's test vocabularies:

| Language | Changed | Mostly affects |
| --- | ---: | --- |
| Dutch | 45.8% | all kinds of words (new algorithm) |
| Romanian | 15.2% | words with `ş`, `ţ`, `ș` or `ț` |
| Turkish | 9.6% | words with an apostrophe |
| Italian | 5.0% | words with an apostrophe |
| French | 4.2% | words with an apostrophe |
| German | 3.6% | verb forms like `bedeutet` |
| Swedish | 1.8% | |
| Norwegian | 0.7% | |
| Danish, English, Finnish, Russian, Spanish | below 0.3% | |
| Arabic, Greek, Hungarian, Portuguese, Tamil | none found | |

These numbers do not say how much of a typical text changes: every word counts once, no matter how common it is. Snowball also adds words to these lists to test its changes, which makes some numbers higher.

Other changes:

-   Snowball replaced its Dutch stemmer. To keep the old one, use `Algorithm::DutchPorter`.
-   `Algorithm` is now `#[non_exhaustive]`, so a `match` on it needs a `_` arm. In return, new languages can be added without another breaking release.

# Usage

```rust
use rust_stemmers::{Algorithm, Stemmer};

// Create a stemmer for the english language
let en_stemmer = Stemmer::create(Algorithm::English);

// Stem the word "fruitlessly"
// Please be aware that all algorithms expect their input to only contain lowercase characters.
assert_eq!(en_stemmer.stem("fruitlessly"), "fruitless");
```

# Related Projects

-   The [stemmer](https://github.com/lise-henry/stemmer-rs) crate provides bindings to the C Snowball implementation.

# Updating Snowball

`./update-snowball.sh <release tag>` regenerates all stemmers from a Snowball release. Do not edit the generated files in `src/snowball` by hand. The complete official vocabularies are checked in CI; see `tests/snowball_data.rs` to run that locally.

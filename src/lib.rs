//! This library provides rust implementations for some stemmer algorithms
//! written in the [snowball language](https://snowballstem.org/).
//!
//!
//! All algorithms expect the input to already be lowercased.
//!
//! # Usage
//! ```toml
//! [dependencies]
//! rust-stemmers = "2"
//! ```
//!
//! ```rust
//! extern crate rust_stemmers;
//!
//! use rust_stemmers::{Algorithm, Stemmer};
//!
//! fn main() {
//!    let en_stemmer = Stemmer::create(Algorithm::English);
//!    assert_eq!(en_stemmer.stem("fruitlessly"), "fruitless");
//! }
//! ```
#[cfg(feature="serde")]
extern crate serde;

#[cfg(feature="serde")]
#[macro_use]
extern crate serde_derive;

use std::borrow::Cow;

#[allow(dead_code, unused_assignments)] // generated code
mod snowball;

use snowball::SnowballEnv;
use snowball::algorithms;

/// Enum of all supported algorithms.
/// Check the [Snowball-Website](https://snowballstem.org/) for details.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
#[non_exhaustive]
pub enum Algorithm {
    Arabic,
    Danish,
    /// The Kraaij-Pohlmann stemmer. See `DutchPorter` for the one used before 2.0.
    Dutch,
    English,
    Finnish,
    French,
    German,
    Greek,
    Hungarian,
    Italian,
    Norwegian,
    Portuguese,
    Romanian,
    Russian,
    Spanish,
    Swedish,
    Tamil,
    Turkish,
    // Append new algorithms at the end instead of sorting them in: binary serde formats
    // store the position of the variant, so reordering breaks persisted data.
    Armenian,
    Basque,
    Catalan,
    Czech,
    /// The Dutch stemmer that `Dutch` referred to before 2.0
    DutchPorter,
    EarlyModernEnglish,
    Esperanto,
    Estonian,
    Hindi,
    Indonesian,
    Irish,
    Lithuanian,
    Nepali,
    Persian,
    Polish,
    /// The original English stemmer by Martin Porter. Prefer `English` for new projects.
    Porter,
    Serbian,
    Sesotho,
    Ukrainian,
    Yiddish,
}

/// Wrapps a usable interface around the actual stemmer implementation
#[derive(Clone)]
pub struct Stemmer {
    stemmer: fn(&mut SnowballEnv) -> bool,
}

impl Stemmer {
    /// Create a new stemmer from an algorithm
    pub fn create(lang: Algorithm) -> Self {
        let stemmer = match lang {
            Algorithm::Arabic => algorithms::arabic::stem,
            Algorithm::Danish => algorithms::danish::stem,
            Algorithm::Dutch => algorithms::dutch::stem,
            Algorithm::English => algorithms::english::stem,
            Algorithm::Finnish => algorithms::finnish::stem,
            Algorithm::French => algorithms::french::stem,
            Algorithm::German => algorithms::german::stem,
            Algorithm::Greek => algorithms::greek::stem,
            Algorithm::Hungarian => algorithms::hungarian::stem,
            Algorithm::Italian => algorithms::italian::stem,
            Algorithm::Norwegian => algorithms::norwegian::stem,
            Algorithm::Portuguese => algorithms::portuguese::stem,
            Algorithm::Romanian => algorithms::romanian::stem,
            Algorithm::Russian => algorithms::russian::stem,
            Algorithm::Spanish => algorithms::spanish::stem,
            Algorithm::Swedish => algorithms::swedish::stem,
            Algorithm::Tamil => algorithms::tamil::stem,
            Algorithm::Turkish => algorithms::turkish::stem,
            Algorithm::Armenian => algorithms::armenian::stem,
            Algorithm::Basque => algorithms::basque::stem,
            Algorithm::Catalan => algorithms::catalan::stem,
            Algorithm::Czech => algorithms::czech::stem,
            Algorithm::DutchPorter => algorithms::dutch_porter::stem,
            Algorithm::EarlyModernEnglish => algorithms::earlymodernenglish::stem,
            Algorithm::Esperanto => algorithms::esperanto::stem,
            Algorithm::Estonian => algorithms::estonian::stem,
            Algorithm::Hindi => algorithms::hindi::stem,
            Algorithm::Indonesian => algorithms::indonesian::stem,
            Algorithm::Irish => algorithms::irish::stem,
            Algorithm::Lithuanian => algorithms::lithuanian::stem,
            Algorithm::Nepali => algorithms::nepali::stem,
            Algorithm::Persian => algorithms::persian::stem,
            Algorithm::Polish => algorithms::polish::stem,
            Algorithm::Porter => algorithms::porter::stem,
            Algorithm::Serbian => algorithms::serbian::stem,
            Algorithm::Sesotho => algorithms::sesotho::stem,
            Algorithm::Ukrainian => algorithms::ukrainian::stem,
            Algorithm::Yiddish => algorithms::yiddish::stem,
        };
        Stemmer { stemmer }
    }

    /// Stem a single word
    /// Please note, that the input is expected to be all lowercase (if that is applicable).
    pub fn stem<'a>(&self, input: &'a str) -> Cow<'a, str> {
        let mut env = SnowballEnv::create(input);
        (self.stemmer)(&mut env);
        env.get_current()
    }
}

#[cfg(test)]
mod tests {
    use super::{Algorithm, Stemmer};
    use std::fs;

    /// Compares against stems from the reference implementation, see test_data/README
    fn check_vocabulary(name: &str, algorithm: Algorithm) {
        let vocabulary = fs::read_to_string(format!("test_data/voc_{}.txt", name)).unwrap();
        let expected = fs::read_to_string(format!("test_data/res_{}.txt", name)).unwrap();
        assert_eq!(vocabulary.lines().count(), expected.lines().count());

        let stemmer = Stemmer::create(algorithm);
        for (word, stem) in vocabulary.lines().zip(expected.lines()) {
            assert_eq!(stemmer.stem(word), stem, "stem of {:?}", word);
        }
    }

    macro_rules! vocabulary_tests {
        ($($test:ident: $name:expr, $algorithm:ident;)*) => {
            $(#[test]
            fn $test() {
                check_vocabulary($name, Algorithm::$algorithm);
            })*
        };
    }

    vocabulary_tests! {
        arabic_test: "ar", Arabic;
        english_test: "en", English;
        finnish_test: "fi", Finnish;
        french_test: "fr", French;
        german_test: "ger", German;
        greek_test: "el", Greek;
        italian_test: "it", Italian;
        norwegian_test: "no", Norwegian;
        portuguese_test: "pt", Portuguese;
        romanian_test: "ro", Romanian;
        russian_test: "ru", Russian;
        spanish_test: "es", Spanish;
    }

    #[test]
    fn greek_does_not_panic_test() {
        // https://github.com/CurrySoftware/rust-stemmers/issues/28
        let stemmer = Stemmer::create(Algorithm::Greek);
        for word in &["ανευρετε", "ισαισα", "αντίθετε"] {
            assert!(!stemmer.stem(word).is_empty());
        }
    }

    #[test]
    fn algorithm_positions_are_stable_test() {
        // See the comment in `Algorithm`
        assert_eq!(Algorithm::Arabic as u32, 0);
        assert_eq!(Algorithm::Turkish as u32, 17);
        assert_eq!(Algorithm::Armenian as u32, 18);
        assert_eq!(Algorithm::Yiddish as u32, 37);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_test() {
        fn check<T: ::serde::Serialize + ::serde::de::DeserializeOwned>(_: T) {}
        check(Algorithm::English);
    }
}

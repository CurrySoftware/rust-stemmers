//! Checks every stemmer against the complete official vocabularies.
//!
//! They are too large for this repository, so this test is ignored by default. To run it:
//!
//! ```sh
//! git clone https://github.com/snowballstem/snowball-data.git
//! gunzip snowball-data/*/*.gz
//! SNOWBALL_DATA=$PWD/snowball-data cargo test --release --test snowball_data -- --ignored
//! ```
//!
//! See .github/workflows/rust.yml for the commit that matches our Snowball version.

extern crate rust_stemmers;

use rust_stemmers::{Algorithm, Stemmer};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

const ALGORITHMS: &[(&str, Algorithm)] = &[
    ("arabic", Algorithm::Arabic),
    ("danish", Algorithm::Danish),
    ("dutch", Algorithm::Dutch),
    ("english", Algorithm::English),
    ("finnish", Algorithm::Finnish),
    ("french", Algorithm::French),
    ("german", Algorithm::German),
    ("greek", Algorithm::Greek),
    ("hungarian", Algorithm::Hungarian),
    ("italian", Algorithm::Italian),
    ("norwegian", Algorithm::Norwegian),
    ("portuguese", Algorithm::Portuguese),
    ("romanian", Algorithm::Romanian),
    ("russian", Algorithm::Russian),
    ("spanish", Algorithm::Spanish),
    ("swedish", Algorithm::Swedish),
    ("tamil", Algorithm::Tamil),
    ("turkish", Algorithm::Turkish),
    ("armenian", Algorithm::Armenian),
    ("basque", Algorithm::Basque),
    ("catalan", Algorithm::Catalan),
    ("czech", Algorithm::Czech),
    ("dutch_porter", Algorithm::DutchPorter),
    ("earlymodernenglish", Algorithm::EarlyModernEnglish),
    ("esperanto", Algorithm::Esperanto),
    ("estonian", Algorithm::Estonian),
    ("hindi", Algorithm::Hindi),
    ("indonesian", Algorithm::Indonesian),
    ("irish", Algorithm::Irish),
    ("lithuanian", Algorithm::Lithuanian),
    ("nepali", Algorithm::Nepali),
    ("persian", Algorithm::Persian),
    ("polish", Algorithm::Polish),
    ("porter", Algorithm::Porter),
    ("serbian", Algorithm::Serbian),
    ("sesotho", Algorithm::Sesotho),
    ("ukrainian", Algorithm::Ukrainian),
    ("yiddish", Algorithm::Yiddish),
];

fn lines(path: PathBuf) -> impl Iterator<Item = String> {
    let file = File::open(&path).unwrap_or_else(|e| panic!("{}: {}", path.display(), e));
    BufReader::new(file).lines().map(|line| line.unwrap())
}

#[test]
#[ignore]
fn official_vocabularies() {
    let data = std::env::var("SNOWBALL_DATA").expect("SNOWBALL_DATA must point to snowball-data");

    for &(name, algorithm) in ALGORITHMS {
        let dir = Path::new(&data).join(name);
        let stemmer = Stemmer::create(algorithm);
        let mut words = lines(dir.join("voc.txt"));
        let mut stems = lines(dir.join("output.txt"));
        let mut checked = 0;
        loop {
            match (words.next(), stems.next()) {
                (Some(word), Some(stem)) => {
                    assert_eq!(stemmer.stem(&word), stem, "{} stem of {:?}", name, word)
                }
                (None, None) => break,
                _ => panic!("{}: voc.txt and output.txt differ in length", name),
            }
            checked += 1;
        }
        println!("{}: {} words", name, checked);
        assert!(checked > 0);
    }
}

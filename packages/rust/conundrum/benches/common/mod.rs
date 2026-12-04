//! Benchmark content from the Fluster repo (`FLUSTER_IOS_ROOT`). Kept here rather than in
//! `fluster_core_utilities`, which depends on conundrum_lang: a dependency back on it made a cycle
//! that stopped conundrum_lang from publishing.
#![allow(dead_code)]

use std::path::PathBuf;

fn fluster_root() -> PathBuf {
    std::env::var("FLUSTER_IOS_ROOT").expect("Set FLUSTER_IOS_ROOT to the Fluster repo to run the benchmarks.")
                                     .into()
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Couldn't read {}: {}", path.display(), e))
}

/// The note in the Fluster repo that uses every syntax.
pub fn test_note_with_everything() -> String {
    read(fluster_root().join("docs/development/test_content/main_test_content.mdx"))
}

/// The date of the latest generated benchmark content.
pub const BENCHMARK_DATE: &str = "2_16_2026";

/// Sizes of the generated benchmark content.
pub const BENCHMARK_MAGNITUDES: [u32; 4] = [5, 10, 20, 50];

pub fn benchmark_file_name(magnitude: u32) -> String {
    format!("benchmark_{}_{}.mdx", BENCHMARK_DATE, magnitude)
}

pub fn benchmark_content(magnitude: u32) -> String {
    read(fluster_root().join("docs/development/generated_benchmark_content").join(benchmark_file_name(magnitude)))
}

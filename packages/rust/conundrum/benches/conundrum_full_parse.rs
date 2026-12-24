//! Compiles the notes in `benches/fixtures` and saves the results (see `common/record.rs`).
//!
//! `just benchmark`, or `cargo bench -p conundrum_lang --bench conundrum_full_parse`. Add a name to
//! run only some, e.g. `just benchmark plots`.

mod common;

use std::path::{Path, PathBuf};

use common::{
    fixtures::{FIXTURES, clear_caches},
    record::BenchmarkLog,
};
use conundrum_lang::lang::runtime::{queries::get_title::get_title_group, run_conundrum::run_conundrum};
use criterion::{BatchSize, Criterion, Throughput, criterion_group};

const FULL_PARSE: &str = "full_parse";
const GET_TITLE: &str = "get_title";

/// Named here, instead of left to Criterion, so the results can be read back from it.
fn criterion_dir() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).with_file_name("criterion")
}

// Both use `BatchSize::PerIteration` because the caches must be cleared before every compile. Any
// other size does the setup for a whole batch first, so only its first compile would start cold.

fn full_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group(FULL_PARSE);
    for fixture in &FIXTURES {
        fixture.compile();
        group.throughput(Throughput::Bytes(fixture.content.len() as u64));
        group.bench_function(fixture.id, |b| {
                 b.iter_batched(|| {
                                    clear_caches();
                                    fixture.options()
                                },
                                run_conundrum,
                                BatchSize::PerIteration);
             });
    }
    group.finish();
}

fn get_title(c: &mut Criterion) {
    let mut group = c.benchmark_group(GET_TITLE);
    for fixture in &FIXTURES {
        fixture.title();
        group.throughput(Throughput::Bytes(fixture.content.len() as u64));
        group.bench_function(fixture.id, |b| {
                 b.iter_batched(|| {
                                    clear_caches();
                                    fixture.title_input()
                                },
                                |(content, modifiers, target)| get_title_group(content, modifiers, target),
                                BatchSize::PerIteration);
             });
    }
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default().output_directory(&criterion_dir());
    targets = full_parse, get_title
}

fn main() {
    for fixture in &FIXTURES {
        fixture.assert_unchanged();
    }
    let log = BenchmarkLog::in_fluster_repo();
    benches();
    Criterion::default().output_directory(&criterion_dir()).configure_from_args().final_summary();
    log.append(&criterion_dir(), &[FULL_PARSE, GET_TITLE], &FIXTURES);
}

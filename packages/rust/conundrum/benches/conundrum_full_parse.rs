mod common;

use conundrum_lang::lang::runtime::{
    queries::get_title::get_title_group,
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::parse_state::{ConundrumModifier, ConundrumCompileTarget},
};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use tokio::runtime::Runtime;

pub fn conundrum_get_title(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    c.bench_function("conundrum_get_title", |b| {
         b.to_async(&rt).iter_batched(common::test_note_with_everything,
                                      |file_content| async move {
                                          get_title_group(file_content,
                                                          vec![ConundrumModifier::PreferInlineMarkdownSyntax],
                                                          ConundrumCompileTarget::Html
                                                          )
                                      },
                                      BatchSize::LargeInput);
     });
}

fn conundrum_full_parse_benchmark(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    common::BENCHMARK_MAGNITUDES.into_iter().for_each(|mag| {
                                  c.bench_function(
                                                   // docs/development/generated_benchmark_content/
                                                   &common::benchmark_file_name(mag),
                                                   |b| {
                                                       b.to_async(&rt).iter_batched(
                    // 1. SETUP: This runs before the timer starts
                    || common::benchmark_content(mag),
                    // 2. MEASUREMENT: This is what is timed
                    |file_content| async move {
                        run_conundrum(ParseConundrumOptions {
                            note_id: None,
                            content: file_content,
                            modifiers: Vec::new(),
                            ..Default::default()
                        })
                    },
                    // 3. BATCH SIZE: Controls how many setups happen at once
                    BatchSize::LargeInput,
                );
                                                   },
        );
                              });
}

criterion_group!(benches, conundrum_full_parse_benchmark, conundrum_get_title);
criterion_main!(benches);

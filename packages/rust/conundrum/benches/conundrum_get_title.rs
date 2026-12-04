mod common;

use conundrum_lang::lang::runtime::{
    queries::get_title::get_title_group,
    state::parse_state::{ConundrumCompileTarget, ConundrumModifier},
};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use tokio::runtime::Runtime;

fn conundrum_get_title(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    c.bench_function("conundrum_get_title", |b| {
         b.to_async(&rt).iter_batched(common::test_note_with_everything,
                                      |file_content| async move {
                                          get_title_group(file_content,
                                                          vec![ConundrumModifier::PreferInlineMarkdownSyntax],
                                                          ConundrumCompileTarget::Html)
                                      },
                                      BatchSize::LargeInput);
     });
}

criterion_group!(benches, conundrum_get_title);
criterion_main!(benches);

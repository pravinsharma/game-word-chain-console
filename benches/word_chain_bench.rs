//! Benchmarks

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use word_chain::game::{Chain, Dictionary, Scorer};

fn bench_chain_operations(c: &mut Criterion) {
    let dict = Dictionary::load(None).unwrap();
    let scorer = Scorer::new(&Default::default());

    c.bench_function("chain_add_word", |b| {
        let mut chain = Chain::new("START".to_string());
        b.iter(|| {
            let _ = chain.try_add(
                black_box("TAIL".to_string()),
                black_box(word_chain::game::Placement::Right),
            );
        })
    });

    c.bench_function("scorer_score", |b| {
        let chain = Chain::new("START".to_string());
        b.iter(|| {
            scorer.score(
                black_box("TAIL"),
                black_box(&chain),
                black_box(word_chain::game::Placement::Right),
            )
        })
    });

    c.bench_function("dictionary_contains", |b| {
        b.iter(|| dict.contains(black_box("START")))
    });

    c.bench_function("dictionary_find_matching", |b| {
        b.iter(|| dict.find_matching(black_box('S'), black_box(&[])))
    });
}

criterion_group!(benches, bench_chain_operations);
criterion_main!(benches);
